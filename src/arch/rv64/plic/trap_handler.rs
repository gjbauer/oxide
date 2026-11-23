use crate::arch::plic;
use crate::uart;
use crate::println;

fn is_interrupt(signal: usize) -> bool {
    ((signal) >> 63) != 0
}

#[unsafe(no_mangle)]
pub extern "C" fn trap_handler(hart_id: usize, scause: usize)
{
    let cause = scause & 0x7FFF_FFFF_FFFF_FFFF;
    if is_interrupt(scause) && cause == 9 {
        let plic = plic::get();
        let irq = plic.claim(hart_id);
        
        match irq {
            10 => {
                // Handle UART interrupt
                uart::get().putchar(uart::get().getchar());
            }
            _ => {
                ()
            }
        }
        
        if irq != 0 {
            plic.complete(hart_id, irq);
        }
    } else {
        // Unexpected trap.
        // Do not return to the faulting instruction.
        loop {
            core::hint::spin_loop();
        }
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn supervisor_trap_handler(
    scause: usize,
    sepc: usize,
    stval: usize,
) -> ! {
    println!("scause = {scause:#018x}");
    println!("sepc   = {sepc:#018x}");
    println!("stval  = {stval:#018x}");

    loop {
        core::hint::spin_loop();
    }
}
