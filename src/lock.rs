use core::sync::atomic::{AtomicBool, Ordering};

pub struct Spinlock {
    held: AtomicBool,
}

impl Spinlock {
    pub const fn new() -> Self {
        Self {
            held: AtomicBool::new(false),
        }
    }

    pub fn lock(&self) {
        while self.held.compare_exchange_weak(
            false,
            true,
            Ordering::Acquire,
            Ordering::Relaxed,
        ).is_err() {
            core::hint::spin_loop();
        }
    }

    pub fn unlock(&self) {
        self.held.store(false, Ordering::Release);
    }
}
