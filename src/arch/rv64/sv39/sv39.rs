use crate::uart;
use crate::println;
use crate::Spinlock;

use core::arch::asm;
use core::ptr::read_volatile;

pub static MAP_LOCK: Spinlock = Spinlock::new();

const PPN_MASK: usize = (1 << 44) - 1;

pub const PTE_V: usize = 1 << 0;
pub const PTE_R: usize = 1 << 1;
pub const PTE_W: usize = 1 << 2;
pub const PTE_X: usize = 1 << 3;
pub const PTE_U: usize = 1 << 4;
pub const PTE_G: usize = 1 << 5;
pub const PTE_A: usize = 1 << 6;
pub const PTE_D: usize = 1 << 7;

pub const KERNEL_RW: usize = PTE_R | PTE_W | PTE_A | PTE_D;
pub const KERNEL_RX: usize = PTE_R | PTE_X | PTE_A;
pub const KERNEL_RO: usize = PTE_R | PTE_A;

const HIGHER_HALF_MASK: u64 = 0xFFFF800000000000;

pub static mut stats: pm_stats = pm_stats::new();

static mut pages4k: *mut u8 = 0x0 as *mut u8;
static mut pages2m: *mut u8 = 0x0 as *mut u8;

const MEGAPAGE_SIZE: u64 = 0x200000;
pub const PAGE_SIZE: u64 = 4096;

#[inline]
pub fn memory_barrier() {
    unsafe {
        core::arch::asm!(
            "fence iorw, iorw",
            options(nostack)
        );
    }
}

unsafe extern "C" {
    pub fn map_page(rpt: *mut u64, va: usize, pa: usize, perm: usize) -> isize;
    pub fn map_megapage(rpt: *mut u64, va: usize, pa: usize, perm: usize) -> isize;
    pub static mut root_page_table: u64;
    static mut page_pool_ptr: u64;
    static mut PAGE_POOL_END: u64;
    static mut LAST_ALLOC_END: u64;
}

pub struct DmaBuffer {
    pub virt_addr: *mut u8,
    pub phys_addr: usize,
    pub size: usize,
}

impl DmaBuffer {
    pub fn new(va: *mut u8, pa: usize, size: usize) -> Self {
        Self { virt_addr: va, phys_addr: pa, size }
    }
}

pub fn dma_alloc(size: usize, align: u64) -> DmaBuffer {
    MAP_LOCK.lock();
    let mut dmb_size = size / 0x100000;
    let mut vaddr = 0;
    if dmb_size >= 1 {
        unsafe {
            LAST_ALLOC_END = (LAST_ALLOC_END + align - 1) & !(align - 1);
            vaddr = LAST_ALLOC_END;
        };
        dmb_size = div_up(size, 0x200000);
        for i in 0..dmb_size {
            unsafe {
                    map_megapage(core::ptr::addr_of_mut!(root_page_table), LAST_ALLOC_END as usize, LAST_ALLOC_END as usize, KERNEL_RW);
                    LAST_ALLOC_END += 0x200000;
            }
        }
    } else {
        unsafe {
            LAST_ALLOC_END = (LAST_ALLOC_END + align - 1) & !(align - 1);
            vaddr = LAST_ALLOC_END;
        };
        let mut fkb_size = size / 4096;
        fkb_size = div_up(size, 4096);
        for i in 0..fkb_size {
            unsafe {
                    map_page(core::ptr::addr_of_mut!(root_page_table), LAST_ALLOC_END as usize, LAST_ALLOC_END as usize, KERNEL_RW);
                    LAST_ALLOC_END += 4096;
            }
        }
    }
    
    unsafe {
        let ptr = vaddr as *mut u8;
        ptr.write_bytes(0, size);
    }
    
    MAP_LOCK.unlock();
    
    DmaBuffer::new(vaddr as *mut u8, vaddr as usize, size)
}

pub fn map(size: usize) -> *mut u8 {
    MAP_LOCK.lock();

    let vaddr;

    unsafe {
        let rpt = core::ptr::addr_of_mut!(root_page_table);

        if size >= 0x100000 {
            LAST_ALLOC_END =
                (LAST_ALLOC_END + MEGAPAGE_SIZE - 1)
                & !(MEGAPAGE_SIZE - 1);

            vaddr = LAST_ALLOC_END;

            let needed = div_up(size, MEGAPAGE_SIZE as usize);
            let available = next2mfreelist();
            let reuse = available.min(needed);

            for i in (available - reuse..available).rev() {
                let entry = pages2m.cast::<u64>().add(i);
                let pa = entry.read_volatile();

                map_megapage(
                    rpt,
                    LAST_ALLOC_END as usize,
                    pa as usize,
                    KERNEL_RW
                );

                entry.write_volatile(0);
                LAST_ALLOC_END += MEGAPAGE_SIZE;
            }

            for _ in reuse..needed {
                map_megapage(
                    rpt,
                    LAST_ALLOC_END as usize,
                    LAST_ALLOC_END as usize,
                    KERNEL_RW
                );

                LAST_ALLOC_END += MEGAPAGE_SIZE;
            }
        } else {
            LAST_ALLOC_END =
                (LAST_ALLOC_END + PAGE_SIZE - 1)
                & !(PAGE_SIZE - 1);

            vaddr = LAST_ALLOC_END;

            let needed = div_up(size, PAGE_SIZE as usize);
            let available = next4kfreelist();
            let reuse = available.min(needed);

            for i in (available - reuse..available).rev() {
                let entry = pages4k.cast::<u64>().add(i);
                let pa = entry.read_volatile();

                map_page(
                    rpt,
                    LAST_ALLOC_END as usize,
                    pa as usize,
                    KERNEL_RW
                );

                entry.write_volatile(0);
                LAST_ALLOC_END += PAGE_SIZE;
            }

            for _ in reuse..needed {
                map_page(
                    rpt,
                    LAST_ALLOC_END as usize,
                    LAST_ALLOC_END as usize,
                    KERNEL_RW
                );

                LAST_ALLOC_END += PAGE_SIZE;
            }
        }

        core::arch::asm!("sfence.vma");
    }

    MAP_LOCK.unlock();

    vaddr as *mut u8
}

/* Utility functions */
fn div_up(xx: usize, yy: usize) -> usize
{
    let zz = xx / yy;
    if zz * yy == xx {
        zz
    } else {
        zz + 1
    }
}

fn next4kfreelist() -> usize
{
    let mut i: usize = 0;
    unsafe {
        if pages4k.is_null() {
            return 0;
        }
        
        while pages4k.add(i * core::mem::size_of::<u64>()).cast::<u64>().read_volatile() != 0x0 {
            i += 1;
        }
    }
    return i;
}

fn push4k(ptr: usize)
{
    let k = next4kfreelist();
    unsafe {
        pages4k.add(k * core::mem::size_of::<usize>()).cast::<u64>().write_volatile(ptr as u64);
    }
}

fn next2mfreelist() -> usize
{
    let mut i: usize = 0;
    unsafe {
        if pages2m.is_null() {
            return 0;
        }
        
        while pages2m.add(i * core::mem::size_of::<u64>()).cast::<u64>().read_volatile() != 0x0 {
            i += 1;
        }
    }
    return i;
}

fn push2m(ptr: usize)
{
    let k = next2mfreelist();
    unsafe {
        pages2m.add(k * core::mem::size_of::<usize>()).cast::<u64>().write_volatile(ptr as u64);
    }
}

pub fn get_root_page_table() -> usize {
    let satp: usize;

    unsafe {
        asm!("csrr {}, satp", out(reg) satp);
    }

    let mode = satp >> 60;

    if mode == 0 {
        return core::ptr::addr_of_mut!(
            root_page_table
        ) as usize;
    }

    (satp & PPN_MASK) << 12
}

pub unsafe fn get_pte(va: usize) -> Option<*mut u64>
{
    let root_pt = get_root_page_table();
    let vpn = [
        (va >> 12) & 0x1ff,
        (va >> 21) & 0x1ff,
        (va >> 30) & 0x1ff,
    ];

    let mut table = root_pt as *mut u64;

    for level in (0..3).rev() {
        let pte_ptr = unsafe {
            table.add(vpn[level])
        };

        let pte = unsafe {
            read_volatile(pte_ptr) as usize
        };

        // Invalid PTE
        if pte & PTE_V == 0 {
            return None;
        }

        // Reserved permission combination
        if pte & PTE_R == 0 && pte & PTE_W != 0 {
            return None;
        }

        // Extract physical page number
        let ppn = (pte >> 10) & PPN_MASK;

        // Leaf PTE
        if pte & (PTE_R | PTE_X) != 0 {
            // Reject misaligned superpages
            let mask = ((1u64 << (level * 9)) - 1) as usize;

            if ppn & mask != 0 {
                return None;
            }

            return Some(pte_ptr);
        }

        // Next-level page table
        table = (ppn << 12) as *mut u64;
    }

    None
}

pub fn unmap(va: usize) {
    MAP_LOCK.lock();
    unsafe {
    let pte_opt = get_pte(va);
    if pte_opt.is_none() {
        MAP_LOCK.unlock();
        return;
    }
    
    let pte = pte_opt.unwrap();
    
    /* Unmap Page */
    *pte = 0;
    core::arch::asm!("sfence.vma");
    }
    MAP_LOCK.unlock();
}

pub fn big_malloc(size: usize) -> *mut u8
{
    let mut pages_needed = 0;
    if size >= 0x100000 {
        pages_needed = div_up(size, 0x200000);
    } else {
        pages_needed = div_up(size, 4096);
    }
    let new_block = unsafe {
        map(size) as *mut u8
    };
    
    unsafe {
        MAP_LOCK.lock();
        stats.pages_mapped += pages_needed as u64;
        stats.chunks_allocated += 1;
    
        new_block.cast::<u64>().write(size as u64);
        MAP_LOCK.unlock();
        
        new_block.add(1 * core::mem::size_of::<usize>())
    }
}

pub fn big_free(ptr: *mut u8)
{
    let mut zz = 0;
    let mut page_size = 0;
    unsafe {
        let size = ptr.cast::<u64>().read_volatile();
        let mut offset = 0;
        if size >= 0x100000 {
            zz = div_up(size as usize, 0x200000);
            page_size = 0x200000;
        } else {
            zz = div_up(size as usize, 4096);
            page_size = 4096;
        }
        
        stats.chunks_freed += 1;
        stats.pages_unmapped+=zz as u64;
        
        for i in 0..zz {
            let pte_opt = get_pte(ptr.add(i * page_size) as usize);
            if pte_opt.is_some() {
                let pte = pte_opt.unwrap();
                
                /* Get PA to push into re-claim pool */
                let ppn = (*pte >> 10) & ((1u64 << 44) - 1);
                let pa = ppn << 12;;
                
                if size >= 0x100000 {
                    MAP_LOCK.lock();
                    push2m(pa as usize);
                    MAP_LOCK.unlock();
                } else {
                    MAP_LOCK.lock();
                    push4k(pa as usize);
                    MAP_LOCK.unlock();
                }
            }
            unmap(ptr.add(i * page_size) as usize)
        }
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn mem_init(dtb_ptr: *const u8) {
    unsafe {
        LAST_ALLOC_END =
            (LAST_ALLOC_END + MEGAPAGE_SIZE - 1)
            & !(MEGAPAGE_SIZE - 1);
        let mut ptr = LAST_ALLOC_END as *mut u8;
        unsafe {
            map_megapage(core::ptr::addr_of_mut!(root_page_table), LAST_ALLOC_END as usize, LAST_ALLOC_END as usize, KERNEL_RW);
            LAST_ALLOC_END += 0x200000;
        }
        pages4k = ptr;
        pages4k.write_bytes(0x0, 0x200000);
        ptr = LAST_ALLOC_END as *mut u8;
        unsafe {
            map_megapage(core::ptr::addr_of_mut!(root_page_table), LAST_ALLOC_END as usize, LAST_ALLOC_END as usize, KERNEL_RW);
            LAST_ALLOC_END += 0x200000;
        }
        pages2m = ptr as *mut u8;
        pages2m.write_bytes(0x0, 0x200000);
    }
}

pub fn pgetstats()
{
    unsafe {
        stats.free_length = next4kfreelist() as u64;
        stats.free_length += next2mfreelist() as u64;
    }
}

pub struct pm_stats {
    pub pages_mapped: u64,
    pub pages_unmapped: u64,
    pub chunks_allocated: u64,
    pub chunks_freed: u64,
    pub free_length: u64,
}

impl pm_stats {
    pub const fn new() -> Self {
        Self {
            pages_mapped: 0,
            pages_unmapped: 0,
            chunks_allocated: 0,
            chunks_freed: 0,
            free_length: 0,
        }
    }
}
