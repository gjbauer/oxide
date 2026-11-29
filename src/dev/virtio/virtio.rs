use crate::arch::*;
use crate::println;
use crate::map_page;
use crate::KERNEL_RW;
use spin::Once;
use crate::Spinlock;

enum DeviceID {
    VIRTIO_UNOCCUPIED   = 0,
    VIRTIO_NETWORK      = 1,
    VIRTIO_BLOCK        = 2,
    VIRTIO_CONSOLE      = 3,
    VIRTIO_ENTROPY      = 4,
    VIRTIO_GPU          = 16,
    VIRTIO_INPUT        = 18,
}

const STATUS_ACKNOWLEDGE: u32 = 1;
const STATUS_DRIVER: u32 = 2;
const STATUS_DRIVER_OK: u32 = 4;
const STATUS_FEATURES_OK: u32 = 8;
const STATUS_NEEDS_RESET: u32 = 64;
const STATUS_FAILED: u32 = 128;

pub struct VirtIO {
    base: usize,
}

impl VirtIO {
    pub const fn new(base: usize) -> Self {
        Self { base }
    }
    
    pub fn init(&self) {
    }
    
    #[inline]
    pub unsafe fn virtio_read(&self, offset: usize) -> u32 {
        unsafe {
            core::ptr::read_volatile(
                (self.base + offset) as *const u32
            )
        }
    }

    #[inline]
    pub unsafe fn virtio_write(&self, offset: usize, val: u32) {
        unsafe {
            core::ptr::write_volatile(
                (self.base + offset) as *mut u32,
                val
            );
        }
    }
    
    pub unsafe fn get_device_features(base: usize) -> u64 {
        unsafe {
            virtio_write(base, 0x014, 0);
            let low = virtioio_read(base, 0x010) as u64;

            virtio_write(base, 0x014, 1);
            let high = virtioio_read(base, 0x010) as u64;

            low | (high << 32)
        }
    }
}

static VIRTIO: Once<VirtIO> = Once::new();
pub static VIO_LOCK: Spinlock = Spinlock::new();

pub fn virtio_init(base: usize) {
    VIRTIO.call_once(|| VirtIO::new(base));
    let ptr = base as *const u32;
    let val: u32 = unsafe { ptr.read_volatile() };
    
    println!("Virt MMIO Base Value = {:X}", val);
    
    if val == 0x74726976 {
        println!("VirtIO Magic Number matches!!");
    }
}

pub fn get() -> &'static VirtIO {
    VIRTIO.get().expect("VirtIO not initialized")
}

/*
#[unsafe(no_mangle)]
pub extern "C" fn virtio_hw_init() {
    get().init();
}*/
