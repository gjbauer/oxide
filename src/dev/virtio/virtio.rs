use crate::arch::*;
use crate::println;
use crate::map_page;
use crate::KERNEL_RW;
use spin::{Once, Mutex};
use crate::Spinlock;

use alloc::vec::Vec;
use alloc::boxed::Box;
use core::any::Any;
use alloc::sync::Arc;
use core::sync::atomic::{Ordering, AtomicBool};

pub mod virtio_blk;
use crate::virtio::virtio_blk::VIO_BLK;
mod virtio_unoccupied;
use crate::virtio::virtio_unoccupied::VIO_NON;
use crate::devfs::*;
use crate::VnodeType::*;
use crate::BlockDevice;

pub const VIRTIO_UNOCCUPIED: u32 = 0;
pub const VIRTIO_NETWORK: u32 = 1;
pub const VIRTIO_BLOCK: u32 = 2;
pub const VIRTIO_CONSOLE: u32 = 3;
pub const VIRTIO_ENTROPY: u32 = 4;
pub const VIRTIO_GPU: u32 = 16;
pub const VIRTIO_INPUT: u32 = 18;

pub const STATUS_RESET: u32 = 0;
pub const STATUS_ACKNOWLEDGE: u32 = 1;
pub const STATUS_DRIVER: u32 = 2;
pub const STATUS_DRIVER_OK: u32 = 4;
pub const STATUS_FEATURES_OK: u32 = 8;
pub const STATUS_NEEDS_RESET: u32 = 64;
pub const STATUS_FAILED: u32 = 128;

pub const VIRTQ_DESC_F_NEXT: u16 = 1;
pub const VIRTQ_DESC_F_WRITE: u16 = 2;
pub const VIRTQ_DESC_F_INDIRECT: u16 = 4;

pub const VIRTIO_INTERRUPT_STATUS: usize = 0x060;
pub const VIRTIO_INTERRUPT_ACK: usize = 0x064;
pub const VIRTIO_STATUS_REG: usize = 0x070;

pub const VIRTIO_IRQ_USED_BUFFER: u32 = 1 << 0;
pub const VIRTIO_IRQ_CONFIG_CHANGE: u32 = 1 << 1;

pub const VIRTIO_F_VERSION_1: u64 = 1 << 32;

pub const QUEUE_SIZE: usize = 8;

pub const QUEUE_SEL: usize = 0x030;
pub const QUEUE_NUM_MAX: usize = 0x034;
pub const QUEUE_NUM: usize = 0x038;
pub const QUEUE_READY: usize = 0x044;
pub const QUEUE_NOTIFY: usize = 0x050;
pub const QUEUE_DESC_LOW: usize = 0x080;
pub const QUEUE_DESC_HIGH: usize = 0x084;
pub const QUEUE_DRIVER_LOW: usize = 0x090;
pub const QUEUE_DRIVER_HIGH: usize = 0x094;
pub const QUEUE_DEVICE_LOW: usize = 0x0A0;
pub const QUEUE_DEVICE_HIGH: usize = 0x0A4;

pub const VIRTIO_COUNT: usize = 8;

pub static VIRTIO_COMPLETED: [AtomicBool; VIRTIO_COUNT] =
    [const { AtomicBool::new(false) }; VIRTIO_COUNT];

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VirtqDesc {
    pub addr: u64,
    pub len: u32,
    pub flags: u16,
    pub next: u16,
}

#[repr(C)]
pub struct VirtqAvail {
    pub flags: u16,
    pub idx: u16,
    pub ring: [u16; QUEUE_SIZE],
    pub used_event: u16,
}

#[repr(C)]
pub struct VirtqUsedElem {
    pub id: u32,
    pub len: u32,
}

#[repr(C)]
pub struct VirtqUsed {
    pub flags: u16,
    pub idx: u16,
    pub ring: [VirtqUsedElem; QUEUE_SIZE],
    pub avail_event: u16,
}

pub struct VirtIO {
    base: usize,
    pub devices: Mutex<Vec<Arc<Mutex<Box<dyn Any + Send + Sync>>>>>
}

impl VirtIO {
    pub const fn new(base: usize) -> Self {
        Self { base, devices: Mutex::new(Vec::new()) }
    }
    
    pub fn init(&self) {
    }
    
    #[inline]
    pub fn virtio_read(&self, offset: usize) -> u32 {
        unsafe {
            core::ptr::read_volatile(
                (self.base + offset) as *const u32
            )
        }
    }

    #[inline]
    pub fn virtio_write(&self, offset: usize, val: u32) {
        unsafe {
            core::ptr::write_volatile(
                (self.base + offset) as *mut u32,
                val
            );
        }
    }
    
    pub fn virtio_probe(&self) {
        let mut devices = self.devices.lock();
        
        const VIRTIO_COUNT: usize = 8;

        for i in (0..VIRTIO_COUNT).rev() {
            let base = self.base + i * VIRTIO_STRIDE;

            unsafe {
                let magic = (base as *const u32)
                    .read_volatile();

                if magic != 0x74726976 {
                    continue;
                }

                let version = ((base + 0x004) as *const u32)
                    .read_volatile();

                let device_id = ((base + 0x008) as *const u32)
                .read_volatile();
                
                match device_id {
                        VIRTIO_NETWORK => {
                            devices.push(Arc::new(Mutex::new(Box::new(VIO_NON::new(i)))));
                        }
                        VIRTIO_BLOCK => {
                            let dev_id = alloc_device_id();
                            let boxed_dev: Box<dyn BlockDevice> = Box::new(VIO_BLK::new(dev_id, i));
                            let dev = Arc::new(Mutex::new(boxed_dev));
                            //devices.push(Arc::new(Mutex::new(dev)));
                            enable_irq(i as u32 + 1);
                            getdevfs().make_dev("disk", dev_id, DeviceNode::Block(dev), VBlk);
                        }
                        VIRTIO_CONSOLE => {
                            devices.push(Arc::new(Mutex::new(Box::new(VIO_NON::new(i)))));
                        }
                        VIRTIO_ENTROPY => {
                            devices.push(Arc::new(Mutex::new(Box::new(VIO_NON::new(i)))));
                        }
                        VIRTIO_GPU => {
                            devices.push(Arc::new(Mutex::new(Box::new(VIO_NON::new(i)))));
                        }
                        VIRTIO_INPUT => {
                            devices.push(Arc::new(Mutex::new(Box::new(VIO_NON::new(i)))));
                        }
                        _ => {
                            devices.push(Arc::new(Mutex::new(Box::new(VIO_NON::new(i)))));
                        }
                }

                println!(
                    "VirtIO [{}]: base={:#x}, version={}, device={}",
                    i, base, version, device_id
                );
            }
        }
    }
}

static VIRTIO: Once<VirtIO> = Once::new();

pub fn virtio_init(base: usize) {
    VIRTIO.call_once(|| VirtIO::new(base));
    
    get().virtio_probe();
}

pub fn get() -> &'static VirtIO {
    VIRTIO.get().expect("VirtIO not initialized")
}

pub fn get_device_features(dev_num: usize) -> u64 {
    unsafe {
        get().virtio_write((dev_num * 0x1000) + 0x014, 0);
        let low = get().virtio_read((dev_num * 0x1000) + 0x010) as u64;

        get().virtio_write((dev_num * 0x1000) + 0x014, 1);
        let high = get().virtio_read((dev_num * 0x1000) + 0x010) as u64;

        low | (high << 32)
    }
}

pub fn get_device_type(dev_num: usize) -> u32 {
    unsafe {
        get().virtio_read((dev_num * 0x1000) + 0x008) as u32
    }
}

pub fn set_device_features(dev_num: usize, features: u64) {
    unsafe {
        get().virtio_write((dev_num * 0x1000) + 0x024, 0);
        get().virtio_write((dev_num * 0x1000) + 0x020, features as u32);

        get().virtio_write((dev_num * 0x1000) + 0x024, 1);
        get().virtio_write((dev_num * 0x1000) + 0x020, (features >> 32) as u32);
    }
}

pub fn virtio_handle_interrupt(dev_num: usize) {
    let offset = dev_num * VIRTIO_STRIDE;

    let status = get().virtio_read(
        offset + VIRTIO_INTERRUPT_STATUS
    );

    get().virtio_write(
        offset + VIRTIO_INTERRUPT_ACK,
        status
    );

    if status & VIRTIO_IRQ_USED_BUFFER != 0 {
        memory_barrier();

        VIRTIO_COMPLETED[dev_num].store(
            true,
            Ordering::Release
        );
    }

    if status & VIRTIO_IRQ_CONFIG_CHANGE != 0 {
        // Handle configuration changes later.
    }
}
