use crate::block::*;
use crate::virtio::*;
use crate::get_device_features;
use core::mem::size_of;
use core::sync::atomic::{Ordering, AtomicBool};
use alloc::vec;

#[repr(C)]
pub struct VirtioBlkReq {
    pub req_type: u32,
    pub reserved: u32,
    pub sector: u64,
}

pub const VIRTIO_BLK_T_IN: u32 = 0;
pub const VIRTIO_BLK_T_OUT: u32 = 1;

pub const VIRTIO_BLK_S_OK: u8 = 0;
pub const VIRTIO_BLK_S_IOERR: u8 = 1;
pub const VIRTIO_BLK_S_UNSUPP: u8 = 2;

pub struct VIO_BLK {
    dev_num: usize,
    features: u64,
    
    dma: DmaBuffer,
    request_dma: DmaBuffer,

    desc: *mut VirtqDesc,
    avail: *mut VirtqAvail,
    used: *mut VirtqUsed,

    last_used_idx: u16,
    
    request_completed: AtomicBool,
}

impl VIO_BLK {
    pub fn new(dev_num: usize) -> Self {
        get().virtio_write((dev_num * VIRTIO_STRIDE) + VIRTIO_STATUS_REG, STATUS_RESET);
        
        let mut status = STATUS_ACKNOWLEDGE;
        get().virtio_write((dev_num * VIRTIO_STRIDE) + VIRTIO_STATUS_REG, status);
        
        status |= STATUS_DRIVER;
        get().virtio_write((dev_num * VIRTIO_STRIDE) + VIRTIO_STATUS_REG, status);
        
        let features = get_device_features(dev_num);
        set_device_features(dev_num, VIRTIO_F_VERSION_1);
        
        status |= STATUS_FEATURES_OK;
        get().virtio_write((dev_num * VIRTIO_STRIDE) + VIRTIO_STATUS_REG, status);
        
        let features_status = get().virtio_read((dev_num * VIRTIO_STRIDE) + VIRTIO_STATUS_REG) & STATUS_FEATURES_OK;
        
        if features_status != 0 {
            println!("VIO_BLK: Features accepted!");
        }
        
        let dma = dma_alloc(4096, 4096);
        
        let request_dma = dma_alloc(4096, 4096);
        
        let desc_offset = 0;

        let avail_offset = size_of::<VirtqDesc>() * QUEUE_SIZE;

        let used_offset = (avail_offset + size_of::<VirtqAvail>() + 3) & !3;
            
        let desc_phys = dma.phys_addr + desc_offset;
        let avail_phys = dma.phys_addr + avail_offset;
        let used_phys = dma.phys_addr + used_offset;
            
        let offset = dev_num * VIRTIO_STRIDE;

        get().virtio_write(offset + QUEUE_SEL, 0);
        get().virtio_write(offset + QUEUE_NUM, 8);
        
        let num_max = get().virtio_read(offset + QUEUE_NUM_MAX);
        if num_max >= 8 {
            println!("VIO_BLK: NumMax sufficient!");
        }

        // Descriptor table
        get().virtio_write(offset + QUEUE_DESC_LOW, desc_phys as u32);
        get().virtio_write(offset + QUEUE_DESC_HIGH, (desc_phys >> 32) as u32);

        // Available ring
        get().virtio_write(offset + QUEUE_DRIVER_LOW, avail_phys as u32);
        get().virtio_write(offset + QUEUE_DRIVER_HIGH, (avail_phys >> 32) as u32);

        // Used ring
        get().virtio_write(offset + QUEUE_DEVICE_LOW, used_phys as u32);
        get().virtio_write(offset + QUEUE_DEVICE_HIGH, (used_phys >> 32) as u32);
            
        let desc = unsafe {
            dma.virt_addr.add(desc_offset) as *mut VirtqDesc
        };

        let avail = unsafe {
            dma.virt_addr.add(avail_offset) as *mut VirtqAvail
        };

        let used = unsafe {
            dma.virt_addr.add(used_offset) as *mut VirtqUsed
        };
        
        get().virtio_write(offset + QUEUE_READY, 1);
        
        status |= STATUS_DRIVER_OK;
        get().virtio_write((dev_num * VIRTIO_STRIDE) + VIRTIO_STATUS_REG, status);
        
        println!("VIO_BLK: Driver and device initialized!");
        
        Self { dev_num, features, dma, request_dma, desc, avail, used, last_used_idx: 0, request_completed: AtomicBool::new(false) }
    }
}

impl IRQHandler for VIO_BLK {
    fn handle_interrupt(&mut self) {
        unsafe {
            let status = get().virtio_read((self.dev_num * VIRTIO_STRIDE) + VIRTIO_INTERRUPT_STATUS);

            get().virtio_write((self.dev_num * VIRTIO_STRIDE) + VIRTIO_INTERRUPT_ACK, status);

            if status & VIRTIO_IRQ_USED_BUFFER != 0 {
                // Process completed virtqueue requests.
                memory_barrier();

                self.request_completed.store(
                    true,
                    Ordering::Release
                );
            }

            if status & VIRTIO_IRQ_CONFIG_CHANGE != 0 {
                // Handle device configuration changes.
            }
        }
    }
}

impl BlockDevice for VIO_BLK {
    fn read(&mut self, offset: usize, size: usize) -> Option<Sector> {
        self.request_completed.store(false, Ordering::Relaxed);
        
        let header = self.request_dma.virt_addr as *mut VirtioBlkReq;

        let data = unsafe {
            self.request_dma.virt_addr.add(16)
        };

        let status = unsafe {
            self.request_dma.virt_addr.add(528)
        };
        
        let header_phys = self.request_dma.phys_addr;

        let data_phys = self.request_dma.phys_addr + 16;

        let status_phys = self.request_dma.phys_addr + 528;
        
        unsafe {
            header.write_volatile(VirtioBlkReq {
                req_type: VIRTIO_BLK_T_IN,
                reserved: 0,
                sector: offset as u64,
            });

            status.write_volatile(0xFF);
        }
        
        unsafe {
            // Descriptor 0: Request header
            self.desc.add(0).write_volatile(VirtqDesc {
                addr: header_phys as u64,
                len: 16,
                flags: VIRTQ_DESC_F_NEXT,
                next: 1,
            });

            // Descriptor 1: Sector data
            self.desc.add(1).write_volatile(VirtqDesc {
                addr: data_phys as u64,
                len: size as u32,
                flags: VIRTQ_DESC_F_NEXT | VIRTQ_DESC_F_WRITE,
                next: 2,
            });

            // Descriptor 2: Completion status
            self.desc.add(2).write_volatile(VirtqDesc {
                addr: status_phys as u64,
                len: 1,
                flags: VIRTQ_DESC_F_WRITE,
                next: 0,
            });
        }
        
        unsafe {
            let idx = (&raw const (*self.avail).idx).read_volatile();

            let slot = (idx as usize) % QUEUE_SIZE;

            (&raw mut (*self.avail).ring[slot]).write_volatile(0);

            // Ensure descriptors and ring entry are visible.
            memory_barrier();

            (&raw mut (*self.avail).idx).write_volatile(idx.wrapping_add(1));

            memory_barrier();
        }
        
        get().virtio_write((self.dev_num * VIRTIO_STRIDE) + QUEUE_NOTIFY, 0);
        
        loop {
            if self.request_completed.swap(false, Ordering::Acquire) {
                memory_barrier();

                let used_idx = unsafe {
                    (&raw const (*self.used).idx).read_volatile()
                };

                if used_idx != self.last_used_idx {
                    break;
                }
            }

            core::hint::spin_loop();
        }
        
        let slot = (self.last_used_idx as usize) % QUEUE_SIZE;

        let completed = unsafe {
            (&raw const (*self.used).ring[slot]).read_volatile()
        };
        
        self.last_used_idx = self.last_used_idx.wrapping_add(1);
        
        unsafe {
            if status.read_volatile() != 0 {
                return None;
            }
        }
        
        let mut buf: Box<[u8]> = vec![0; size].into_boxed_slice();
        
        unsafe { core::ptr::copy_nonoverlapping(data, buf.as_mut_ptr(), size); };
        
        Some(Sector::new(buf))
    }
    
    fn write(&mut self, offset: usize, size: usize, sector: &mut Sector) {
        self.request_completed.store(false, Ordering::Relaxed);
        
        let header = self.request_dma.virt_addr as *mut VirtioBlkReq;

        let data = unsafe {
            self.request_dma.virt_addr.add(16)
        };

        let status = unsafe {
            self.request_dma.virt_addr.add(528)
        };
        
        let header_phys = self.request_dma.phys_addr;

        let data_phys = self.request_dma.phys_addr + 16;

        let status_phys = self.request_dma.phys_addr + 528;
        
        unsafe {
            header.write_volatile(VirtioBlkReq {
                req_type: VIRTIO_BLK_T_OUT,
                reserved: 0,
                sector: offset as u64,
            });

            status.write_volatile(0xFF);
            
            core::ptr::copy_nonoverlapping(sector.data.as_mut_ptr(), data, size);
        }
        
        unsafe {
            // Descriptor 0: Request header
            self.desc.add(0).write_volatile(VirtqDesc {
                addr: header_phys as u64,
                len: 16,
                flags: VIRTQ_DESC_F_NEXT,
                next: 1,
            });

            // Descriptor 1: Sector data
            self.desc.add(1).write_volatile(VirtqDesc {
                addr: data_phys as u64,
                len: size as u32,
                flags: VIRTQ_DESC_F_NEXT,
                next: 2,
            });

            // Descriptor 2: Completion status
            self.desc.add(2).write_volatile(VirtqDesc {
                addr: status_phys as u64,
                len: 1,
                flags: VIRTQ_DESC_F_WRITE,
                next: 0,
            });
        }
        
        unsafe {
            let idx = (&raw const (*self.avail).idx).read_volatile();

            let slot = (idx as usize) % QUEUE_SIZE;

            (&raw mut (*self.avail).ring[slot]).write_volatile(0);

            // Ensure descriptors and ring entry are visible.
            memory_barrier();

            (&raw mut (*self.avail).idx).write_volatile(idx.wrapping_add(1));

            memory_barrier();
        }
        
        get().virtio_write((self.dev_num * VIRTIO_STRIDE) + QUEUE_NOTIFY, 0);
        
        loop {
            if self.request_completed.swap(false, Ordering::Acquire) {
                memory_barrier();

                let used_idx = unsafe {
                    (&raw const (*self.used).idx).read_volatile()
                };

                if used_idx != self.last_used_idx {
                    break;
                }
            }

            core::hint::spin_loop();
        }
        
        let slot = (self.last_used_idx as usize) % QUEUE_SIZE;

        let completed = unsafe {
            (&raw const (*self.used).ring[slot]).read_volatile()
        };
        
        self.last_used_idx = self.last_used_idx.wrapping_add(1);
        
        unsafe {
            if status.read_volatile() != 0 {
                return;
            }
        }
    }
    
    fn sector_count(&self) -> u64 {
        let offset = self.dev_num * VIRTIO_STRIDE;

        let low = get().virtio_read(offset + 0x100) as u64;
        let high = get().virtio_read(offset + 0x104) as u64;

        low | (high << 32)
    }
}

unsafe impl Send for VIO_BLK {}
unsafe impl Sync for VIO_BLK {}

