use spin::Once;

pub struct Plic {
    base: usize,
}

impl Plic {
    pub const fn new(base: usize) -> Self {
        Self { base }
    }

    pub fn init(&self) {
        // Initialize PLIC using self.base.
        unsafe {
            // UART IRQ 10 priority = 5
            core::ptr::write_volatile(
                (self.base + (4 * 10)) as *mut u32,
                5,
            );

            // Enable UART IRQ 10 for hart 0 S-mode
            core::ptr::write_volatile(
                (self.base + 0x2080) as *mut u32,
                1 << 10,
            );

            // Set S-mode priority threshold to 0
            core::ptr::write_volatile(
                (self.base + 0x201000) as *mut u32,
                0,
            );
        }
    }

    pub fn claim(&self) -> u32 {
        // Example: S-mode context for hart 0 on QEMU virt.
        unsafe {
            core::ptr::read_volatile(
                (self.base + 0x201004) as *const u32
            )
        }
    }

    pub fn complete(&self, irq: u32) {
        unsafe {
            core::ptr::write_volatile(
                (self.base + 0x201004) as *mut u32,
                irq,
            );
        }
    }
}

static PLIC: Once<Plic> = Once::new();

pub fn set_base(base: usize) {
    let plic = PLIC.call_once(|| Plic::new(base));
}

#[unsafe(no_mangle)]
pub extern "C" fn plic_init(base: usize) {
    get().init();
}

pub fn get() -> &'static Plic {
    PLIC.get().expect("PLIC not initialized")
}
