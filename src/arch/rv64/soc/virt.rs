use crate::plic;
use crate::virtio::*;
use crate::uart;

pub fn virt_interrupt(irq: u32) {
    match irq {
        (1..=8) => {
            virtio_handle_interrupt(irq as usize - 1);
        }
        10 => {
            uart::get().putchar(
                uart::get().getchar()
            );
        }
        _ => {}
    }
}

pub fn virt_uart_irq_init(hart_id: usize) {
    unsafe {
        // UART IRQ 10 priority = 5
        core::ptr::write_volatile(
            (plic::get().base + 4 * 10) as *mut u32,
            5,
        );

        // Enable UART IRQ 10 for this hart
        let enable = plic::get().enable_addr(hart_id, 10);
        let current =
            core::ptr::read_volatile(enable as *const u32);

        core::ptr::write_volatile(
            enable as *mut u32,
            current | (1 << 10),
        );
    }
}
