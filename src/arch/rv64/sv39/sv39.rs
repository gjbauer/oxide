use crate::uart;
use crate::println;

pub const PAGE_SIZE: usize = 4096;

pub const PTE_V: usize = 1 << 0;
pub const PTE_R: usize = 1 << 1;
pub const PTE_W: usize = 1 << 2;
pub const PTE_X: usize = 1 << 3;
pub const PTE_U: usize = 1 << 4;
pub const PTE_G: usize = 1 << 5;
pub const PTE_A: usize = 1 << 6;
pub const PTE_D: usize = 1 << 7;

pub const KERNEL_RW: usize = (PTE_R | PTE_W | PTE_A | PTE_D);

const RESERVED_PAGES: u64 = 2;

const HIGHER_HALF_MASK: u64 = 0xFFFF800000000000;

unsafe extern "C" {
    pub fn map_page(rpt: *mut u64, va: usize, pa: usize, perm: usize);
    pub fn map_megapage(rpt: *mut u64, va: usize, pa: usize, perm: usize);
    pub static mut root_page_table: u64;
    static mut page_pool_ptr: u64;
    static mut PAGE_POOL_END: u64;
    static mut LAST_ALLOC_END: u64;
}

fn page_table_check()
{
    unsafe {
        let remaining_pages = (PAGE_POOL_END - page_pool_ptr) as usize / PAGE_SIZE as usize;

        if remaining_pages <= RESERVED_PAGES as usize {
            println!("Page pool exhausted! Allocating new pool...");
            // Replenish the pool before ordinary allocations continue.
            map_megapage(core::ptr::addr_of_mut!(root_page_table), LAST_ALLOC_END as usize, LAST_ALLOC_END as usize, KERNEL_RW);
            LAST_ALLOC_END += 0x200000;
            PAGE_POOL_END = LAST_ALLOC_END;
        }
    }
}

pub fn kalloc(size: usize)
{
    page_table_check();
    let dmb_size = size / 0x200000;
    if dmb_size >= 1 {
        for i in 0..dmb_size {
            unsafe {
                    map_megapage(core::ptr::addr_of_mut!(root_page_table), LAST_ALLOC_END as usize, LAST_ALLOC_END as usize, KERNEL_RW);
                        LAST_ALLOC_END += 0x200000;
            }
        }
    } else {
        let fkb_size = size / 4096;
        for i in 0..fkb_size {
            unsafe {
                    map_page(core::ptr::addr_of_mut!(root_page_table), LAST_ALLOC_END as usize, LAST_ALLOC_END as usize, KERNEL_RW);
                    LAST_ALLOC_END += 4096;
            }
        }
    }
}
