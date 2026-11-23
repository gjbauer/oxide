use crate::uart;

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

unsafe extern "C" {
    pub fn map_page(rpt: *mut u64, va: usize, pa: usize, perm: usize);
    pub fn map_megapage(rpt: *mut u64, va: usize, pa: usize, perm: usize);
    pub static mut root_page_table: u64;
}

pub fn test_mapped_page(va: usize) {
    unsafe {
        let ptr = va as *mut u64;

        core::ptr::write_volatile(ptr, 0xDEADBEEF);

        let value = core::ptr::read_volatile(ptr);

        assert_eq!(value, 0xDEADBEEF);
    }

    crate::println!("Page mapping test passed!");
}
