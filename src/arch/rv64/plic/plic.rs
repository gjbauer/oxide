use crate::lock::*;

use spin::Once;

pub struct Plic {
    base: usize,
}

impl Plic {
    pub const fn new(base: usize) -> Self {
        Self { base }
    }

    const fn context(hart_id: usize) -> usize {
        2 * hart_id + 1
    }

    fn enable_addr(&self, hart_id: usize, irq: u32) -> usize {
        let context = Self::context(hart_id);
        self.base + 0x2000
            + 0x80 * context
            + 4 * (irq as usize / 32)
    }

    fn threshold_addr(&self, hart_id: usize) -> usize {
        let context = Self::context(hart_id);
        self.base + 0x200000 + 0x1000 * context
    }

    fn claim_addr(&self, hart_id: usize) -> usize {
        self.threshold_addr(hart_id) + 4
    }

    pub fn init(&self, hart_id: usize) {
        unsafe {
            // UART IRQ 10 priority = 5
            core::ptr::write_volatile(
                (self.base + 4 * 10) as *mut u32,
                5,
            );

            // Enable UART IRQ 10 for this hart
            let enable = self.enable_addr(hart_id, 10);
            let current =
                core::ptr::read_volatile(enable as *const u32);

            core::ptr::write_volatile(
                enable as *mut u32,
                current | (1 << 10),
            );

            // Allow interrupts with priority > 0
            core::ptr::write_volatile(
                self.threshold_addr(hart_id) as *mut u32,
                0,
            );
            
            core::arch::asm!(
            "li t0, 0x200",
            "csrs sie, t0",
            "csrsi sstatus, 2",
            out("t0") _,
            );
        }
    }

    pub fn claim(&self, hart_id: usize) -> u32 {
        unsafe {
            core::ptr::read_volatile(
                self.claim_addr(hart_id) as *const u32,
            )
        }
    }

    pub fn complete(&self, hart_id: usize, irq: u32) {
        unsafe {
            core::ptr::write_volatile(
                self.claim_addr(hart_id) as *mut u32,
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
pub extern "C" fn plic_init(hart_id: usize) {
    get().init(hart_id);
}

pub fn get() -> &'static Plic {
    PLIC.get().expect("PLIC not initialized")
}

pub fn enable_irq(irq: u32) {
    let plic = get();
    // UART IRQ priority = 5
    unsafe {
        core::ptr::write_volatile(
            (plic.base + 4 * irq as usize) as *mut u32,
            5,
        );
    }
    // Enable UART IRQ for this hart
    let enable = plic.enable_addr(0, irq);
    unsafe {
        let current = core::ptr::read_volatile(enable as *const u32);

        core::ptr::write_volatile(
            enable as *mut u32,
            current | (1 << irq % 32),
        );
    }
}
