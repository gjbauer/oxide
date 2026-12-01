use crate::arch::plic;
use crate::uart;
use crate::println;
use core::arch::asm;
use crate::errno::*;
use crate::virtio;

#[repr(C)]
pub struct TrapFrame {
    pub ra: usize,

    pub t0: usize,
    pub t1: usize,
    pub t2: usize,
    pub t3: usize,
    pub t4: usize,
    pub t5: usize,
    pub t6: usize,

    pub a0: usize,
    pub a1: usize,
    pub a2: usize,
    pub a3: usize,
    pub a4: usize,
    pub a5: usize,
    pub a6: usize,
    pub a7: usize,
}

fn is_interrupt(signal: usize) -> bool {
    ((signal) >> 63) != 0
}

fn advance_sepc() {
    unsafe {
        asm!(
            "csrr t0, sepc",
            "addi t0, t0, 4",
            "csrw sepc, t0",
            out("t0") _,
            options(nostack)
        );
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn trap_handler(hart_id: usize, scause: usize, frame: &mut TrapFrame)
{
    let cause = scause & 0x7FFF_FFFF_FFFF_FFFF;

    match (is_interrupt(scause), cause) {
        // Supervisor external interrupt
        (true, 9) => {
            let plic = plic::get();
            let irq = plic.claim(hart_id);

            match irq {
                (1..=8) => {
                    let device = &virtio::get().devices.lock()[irq as usize - 1];
                    
                    //device.handle_interrupt();
                }
                10 => {
                    uart::get().putchar(
                        uart::get().getchar()
                    );
                }
                _ => {}
            }

            if irq != 0 {
                plic.complete(hart_id, irq);
            }
        }

        // Environment call from U-mode
        (false, 8) => {
            //handle_syscall(frame);
            advance_sepc();
        }

        // Unexpected trap
        _ => {
            let sepc: usize;
            let stval: usize;
            let satp: usize;
            let sstatus: usize;

            unsafe {
                asm!(
                "csrr {0}, sepc",
                "csrr {1}, stval",
                "csrr {2}, satp",
                "csrr {3}, sstatus",
                out(reg) sepc,
                out(reg) stval,
                out(reg) satp,
                out(reg) sstatus,
                options(nomem, nostack)
                );
            }

            println!("Unexpected trap:");
            println!("  scause  = {:#018x}", scause);
            println!("  sepc    = {:#018x}", sepc);
            println!("  stval   = {:#018x}", stval);
            println!("  satp    = {:#018x}", satp);
            println!("  sstatus = {:#018x}", sstatus);
            println!("  hart    = {}", hart_id);

            loop {
                core::hint::spin_loop();
            }
        }
    }
}

/*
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
*/

fn handle_syscall(frame: &mut TrapFrame) {
    let syscall_number = frame.a7;

    frame.a0 = match syscall_number {
        // Test system call
        0 => {
            0
        }

        // Unimplemented system call (-ENOSYS)
        _ => ENOSYS,
    };
}
