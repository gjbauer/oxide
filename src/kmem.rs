use crate::print;
use crate::Spinlock;

extern crate alloc;

use core::alloc::{GlobalAlloc, Layout};
use crate::arch::*;

pub use crate::arch::*;

pub static ALLOC_LOCK: Spinlock = Spinlock::new();

pub struct PantherAllocator;

static mut size24s: *mut u8 = 0x0 as *mut u8;
static mut size32s: *mut u8 = 0x0 as *mut u8;
static mut size40s: *mut u8 = 0x0 as *mut u8;
static mut size64s: *mut u8 = 0x0 as *mut u8;
static mut size72s: *mut u8 = 0x0 as *mut u8;
static mut size136s: *mut u8 = 0x0 as *mut u8;
static mut size264s: *mut u8 = 0x0 as *mut u8;
static mut size520s: *mut u8 = 0x0 as *mut u8;
static mut size1032s: *mut u8 = 0x0 as *mut u8;
static mut size2056s: *mut u8 = 0x0 as *mut u8;

unsafe impl GlobalAlloc for PantherAllocator {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        unsafe { pmalloc(layout.size()) }
    }

    unsafe fn dealloc(&self, ptr: *mut u8, _layout: Layout) {
        unsafe { pfree(ptr) };
    }
}

#[global_allocator]
static ALLOCATOR: PantherAllocator = PantherAllocator;

#[unsafe(no_mangle)]
#[allow(static_mut_refs)]
pub extern "C" fn pprintstats()
{
    pgetstats();
    unsafe {
        if stats.pages_unmapped > 600 { stats.pages_unmapped/=2; }
        print!("\n== Panther Malloc Stats ==\n");
        print!("Mapped:     {}\n", stats.pages_mapped);
        print!("Unmapped:     {}\n", stats.pages_unmapped);
        print!("Allocs:     {}\n", stats.chunks_allocated);
        print!("Frees:     {}\n", stats.chunks_freed);
        print!("Freelen:     {}\n", stats.free_length);
    }
}

/* - Size Specific Allocs and Frees - */
fn size24_free(ptr: *mut u8) {
    let block: *mut size24_block = ptr.cast::<size24_block>();
    unsafe {
        (*block).size = 24;
        
        (*block).next = size24s;
        size24s = block.cast::<u8>();
    }
}

fn size24_setup() {
    unsafe {
        let ptr = map(4096);
        stats.pages_mapped += 1;
        
        for i in 0..170 {
            let ptr_slice = ptr.add(i * 24);
            size24_free(ptr_slice);
        }
    };
}

fn size24_malloc() -> *mut u8
{
    unsafe {
        if size24s == 0x0 as *mut u8 {
            size24_setup();
        }
    
        let mut ptr = size24s;
    
        let struct_ptr: &mut size24_block = &mut *ptr.cast::<size24_block>();
        size24s = struct_ptr.next;
        ALLOC_LOCK.unlock();
        ptr.add(core::mem::size_of::<usize>())
    }
}

fn size32_free(ptr: *mut u8) {
    let block: *mut size32_block = ptr.cast::<size32_block>();
    unsafe {
        (*block).size = 32;
        
        (*block).next = size32s;
        size32s = block.cast::<u8>();
    }
}

fn size32_setup() {
    unsafe {
        let ptr = map(4096);
        stats.pages_mapped += 1;
        
        for i in 0..128 {
            let ptr_slice = ptr.add(i * 32);
            size32_free(ptr_slice);
        }
    };
}

fn size32_malloc() -> *mut u8
{
    unsafe {
        if size32s == 0x0 as *mut u8 {
            size32_setup();
        }
    
        let mut ptr = size32s;
    
        let struct_ptr: &mut size32_block = &mut *ptr.cast::<size32_block>();
        size32s = struct_ptr.next;
        ALLOC_LOCK.unlock();
        ptr.add(core::mem::size_of::<usize>())
    }
}

fn size40_free(ptr: *mut u8) {
    let block: *mut size40_block = ptr.cast::<size40_block>();
    unsafe {
        (*block).size = 40;
        
        (*block).next = size40s;
        size40s = block.cast::<u8>();
    }
}

fn size40_setup() {
    unsafe {
        let ptr = map(4096);
        stats.pages_mapped += 1;
        
        for i in 0..100 {
            let ptr_slice = ptr.add(i * 40);
            size40_free(ptr_slice);
        }
    };
}

fn size40_malloc() -> *mut u8
{
    unsafe {
        if size40s == 0x0 as *mut u8 {
            size40_setup();
        }
    
        let mut ptr = size40s;
    
        let struct_ptr: &mut size40_block = &mut *ptr.cast::<size40_block>();
        size40s = struct_ptr.next;
        ALLOC_LOCK.unlock();
        ptr.add(core::mem::size_of::<usize>())
    }
}

fn size64_free(ptr: *mut u8) {
    let block: *mut size64_block = ptr.cast::<size64_block>();
    unsafe {
        (*block).size = 64;
        
        (*block).next = size64s;
        size64s = block.cast::<u8>();
    }
}

fn size64_setup() {
    unsafe {
        let ptr = map(4096);
        stats.pages_mapped += 1;
        
        for i in 0..64 {
            let ptr_slice = ptr.add(i * 64);
            size64_free(ptr_slice);
        }
    };
}

fn size64_malloc() -> *mut u8
{
    unsafe {
        if size64s == 0x0 as *mut u8 {
            size64_setup();
        }
    
        let mut ptr = size64s;
    
        let struct_ptr: &mut size64_block = &mut *ptr.cast::<size64_block>();
        size64s = struct_ptr.next;
        ALLOC_LOCK.unlock();
        ptr.add(core::mem::size_of::<usize>())
    }
}

fn size72_free(ptr: *mut u8) {
    let block: *mut size72_block = ptr.cast::<size72_block>();
    unsafe {
        (*block).size = 72;
        
        (*block).next = size72s;
        size72s = block.cast::<u8>();
    }
}

fn size72_setup() {
    unsafe {
        let ptr = map(4096);
        stats.pages_mapped += 1;
        
        for i in 0..56 {
            let ptr_slice = ptr.add(i * 72);
            size72_free(ptr_slice);
        }
    };
}

fn size72_malloc() -> *mut u8
{
    unsafe {
        if size72s == 0x0 as *mut u8 {
            size72_setup();
        }
    
        let mut ptr = size72s;
    
        let struct_ptr: &mut size72_block = &mut *ptr.cast::<size72_block>();
        size72s = struct_ptr.next;
        ALLOC_LOCK.unlock();
        ptr.add(core::mem::size_of::<usize>())
    }
}

fn size136_free(ptr: *mut u8) {
    let block: *mut size136_block = ptr.cast::<size136_block>();
    unsafe {
        (*block).size = 136;
        
        (*block).next = size136s;
        size136s = block.cast::<u8>();
    }
}

fn size136_setup() {
    unsafe {
        let ptr = map(4096);
        stats.pages_mapped += 1;
        
        for i in 0..30 {
            let ptr_slice = ptr.add(i * 136);
            size136_free(ptr_slice);
        }
    };
}

fn size136_malloc() -> *mut u8
{
    unsafe {
        if size136s == 0x0 as *mut u8 {
            size136_setup();
        }
    
        let mut ptr = size136s;
    
        let struct_ptr: &mut size136_block = &mut *ptr.cast::<size136_block>();
        size136s = struct_ptr.next;
        ALLOC_LOCK.unlock();
        ptr.add(core::mem::size_of::<usize>())
    }
}

fn size264_free(ptr: *mut u8) {
    let block: *mut size264_block = ptr.cast::<size264_block>();
    unsafe {
        (*block).size = 264;
        
        (*block).next = size264s;
        size264s = block.cast::<u8>();
    }
}

fn size264_setup() {
    unsafe {
        let ptr = map(4096);
        stats.pages_mapped += 1;
        
        for i in 0..15 {
            let ptr_slice = ptr.add(i * 264);
            size264_free(ptr_slice);
        }
    };
}

fn size264_malloc() -> *mut u8
{
    unsafe {
        if size264s == 0x0 as *mut u8 {
            size264_setup();
        }
    
        let mut ptr = size264s;
    
        let struct_ptr: &mut size264_block = &mut *ptr.cast::<size264_block>();
        size264s = struct_ptr.next;
        ALLOC_LOCK.unlock();
        ptr.add(core::mem::size_of::<usize>())
    }
}

fn size520_free(ptr: *mut u8) {
    let block: *mut size520_block = ptr.cast::<size520_block>();
    unsafe {
        (*block).size = 520;
        
        (*block).next = size520s;
        size520s = block.cast::<u8>();
    }
}

fn size520_setup() {
    unsafe {
        let ptr = map(4096);
        stats.pages_mapped += 1;
        
        for i in 0..7 {
            let ptr_slice = ptr.add(i * 520);
            size520_free(ptr_slice);
        }
    };
}

fn size520_malloc() -> *mut u8
{
    unsafe {
        if size520s == 0x0 as *mut u8 {
            size520_setup();
        }
    
        let mut ptr = size520s;
    
        let struct_ptr: &mut size520_block = &mut *ptr.cast::<size520_block>();
        size520s = struct_ptr.next;
        ALLOC_LOCK.unlock();
        ptr.add(core::mem::size_of::<usize>())
    }
}

fn size1032_free(ptr: *mut u8) {
    let block: *mut size1032_block = ptr.cast::<size1032_block>();
    unsafe {
        (*block).size = 1032;
        
        (*block).next = size1032s;
        size1032s = block.cast::<u8>();
    }
}

fn size1032_setup() {
    unsafe {
        let ptr = map(4096);
        stats.pages_mapped += 1;
        
        for i in 0..3 {
            let ptr_slice = ptr.add(i * 1032);
            size1032_free(ptr_slice);
        }
    };
}

fn size1032_malloc() -> *mut u8
{
    unsafe {
        if size1032s == 0x0 as *mut u8 {
            size1032_setup();
        }
    
        let mut ptr = size1032s;
    
        let struct_ptr: &mut size1032_block = &mut *ptr.cast::<size1032_block>();
        size1032s = struct_ptr.next;
        ALLOC_LOCK.unlock();
        ptr.add(core::mem::size_of::<usize>())
    }
}

fn size2056_free(ptr: *mut u8) {
    let block: *mut size2056_block = ptr.cast::<size2056_block>();
    unsafe {
        (*block).size = 2056;
        
        (*block).next = size2056s;
        size2056s = block.cast::<u8>();
    }
}

fn size2056_setup() {
    unsafe {
        let ptr = map(4096);
        stats.pages_mapped += 1;
        
        for i in 0..1 {
            let ptr_slice = ptr.add(i * 2056);
            size2056_free(ptr_slice);
        }
    };
}

fn size2056_malloc() -> *mut u8
{
    unsafe {
        if size2056s == 0x0 as *mut u8 {
            size2056_setup();
        }
    
        let mut ptr = size2056s;
    
        let struct_ptr: &mut size2056_block = &mut *ptr.cast::<size2056_block>();
        size2056s = struct_ptr.next;
        ALLOC_LOCK.unlock();
        ptr.add(core::mem::size_of::<usize>())
    }
}

/* Main functions */

#[unsafe(no_mangle)]
pub unsafe extern "C" fn pfree(ptr: *mut u8)
{
    ALLOC_LOCK.lock();
    let block = ptr.sub(1 * core::mem::size_of::<usize>());
    let size = block.cast::<u64>().read_volatile();
    match size {
        24 => {
            stats.chunks_freed += 1;
            size24_free(block);},
        32 => {
            stats.chunks_freed += 1;
            size32_free(block);},
        40 => {
            stats.chunks_freed += 1;
            size40_free(block);},
        64 => {
            stats.chunks_freed += 1;
            size64_free(block);},
        72 => {
            stats.chunks_freed += 1;
            size72_free(block);},
        136 => {
            stats.chunks_freed += 1;
            size136_free(block);},
        264 => {
            stats.chunks_freed += 1;
            size264_free(block);},
        520 => {
            stats.chunks_freed += 1;
            size520_free(block);},
        1032 => {
            stats.chunks_freed += 1;
            size1032_free(block);},
        2056 => {
            stats.chunks_freed += 1;
            size2056_free(block);},
        _ => big_free(block),
    }
    ALLOC_LOCK.unlock();
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn pmalloc(mut size: usize) -> *mut u8
{
    size += core::mem::size_of::<usize>();
    
    if size < 24 { size = 24 }
    
    match size {
        24 => {
            ALLOC_LOCK.lock();
            stats.chunks_allocated += 1;
            return size24_malloc()},
        32 => {
            ALLOC_LOCK.lock();
            stats.chunks_allocated += 1;
            return size32_malloc()},
        40 => {
            ALLOC_LOCK.lock();
            stats.chunks_allocated += 1;
            return size40_malloc()},
        64 => {
            ALLOC_LOCK.lock();
            stats.chunks_allocated += 1;
            return size64_malloc()},
        72 => {
            ALLOC_LOCK.lock();
            stats.chunks_allocated += 1;
            return size72_malloc()},
        136 => {
            ALLOC_LOCK.lock();
            stats.chunks_allocated += 1;
            return size136_malloc()},
        264 => {
            ALLOC_LOCK.lock();
            stats.chunks_allocated += 1;
            return size264_malloc()},
        520 => {
            ALLOC_LOCK.lock();
            stats.chunks_allocated += 1;
            return size520_malloc()},
        1032 => {
            ALLOC_LOCK.lock();
            stats.chunks_allocated += 1;
            return size1032_malloc()},
        2056 => {
            ALLOC_LOCK.lock();
            stats.chunks_allocated += 1;
            return size2056_malloc()},
        _ => {
            return big_malloc(size)},
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn prealloc(ptr: *mut u8, mut nn: usize) -> *mut u8
{
    let new = unsafe { pmalloc(nn) };
    
    unsafe {
        core::ptr::copy(ptr, new, nn);
    
        pfree(ptr);
    }
    
    new
}

#[macro_export]
macro_rules! map_page {
    ($va:expr, $pa:expr, $perm:expr) => {
        sv39::map_page(
            core::ptr::addr_of_mut!(sv39::root_page_table),
            $va as usize,
            $pa as usize,
            $perm as usize,
        )
    };
}

/* Structs */
#[repr(C)]
struct size24_block {
    size: usize,
    next: *mut u8,
    _unused: [usize; 1],
}

#[repr(C)]
struct size32_block {
    size: usize,
    next: *mut u8,
    _unused: [usize; 2],
}

#[repr(C)]
struct size40_block {
    size: usize,
    next: *mut u8,
    _unused: [usize; 3],
}

#[repr(C)]
struct size64_block {
    size: usize,
    next: *mut u8,
    _unused: [usize; 6],
}

#[repr(C)]
struct size72_block {
    size: usize,
    next: *mut u8,
    _unused: [usize; 7],
}

#[repr(C)]
struct size136_block {
    size: usize,
    next: *mut u8,
    _unused: [usize; 15],
}

#[repr(C)]
struct size264_block {
    size: usize,
    next: *mut u8,
    _unused: [usize; 31],
}

#[repr(C)]
struct size520_block {
    size: usize,
    next: *mut u8,
    _unused: [usize; 63],
}

#[repr(C)]
struct size1032_block {
    size: usize,
    next: *mut u8,
    _unused: [usize; 127],
}

#[repr(C)]
struct size2056_block {
    size: usize,
    next: *mut u8,
    _unused: [usize; 255],
}
