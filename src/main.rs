#![no_std]
#![no_main]

#[path = "arch/rv64/sv39/sv39.rs"]
mod sv39;
#[path = "arch/rv64/plic/trap_handler.rs"]
mod trap_handler;
#[path = "uart/uart.rs"]
mod uart;
mod dtb;

use crate::sv39::*;
use crate::dtb::dtb_len;
use crate::uart::*;
use core::arch::global_asm;
use core::arch::asm;
use core::{slice, str};
use core::ptr;

global_asm!(include_str!("arch/rv64/asm/crt0.s"));

use core::panic::PanicInfo;

#[panic_handler]
fn panic(_info: &PanicInfo) -> ! {
    loop {}
}

unsafe fn copy_string(dest: *mut u8, src: &str) {
    ptr::copy_nonoverlapping(
        src.as_ptr(),
        dest,
        src.len(),
    );
}

unsafe fn ptr_to_str<'a>(ptr: *const u8, len: usize) -> &'a str {
    let bytes = slice::from_raw_parts(ptr, len);
    str::from_utf8(bytes).unwrap()
}

const PLIC_PENDING: *const u32 = 0x0C00_1000 as *const u32;

pub fn uart_irq_pending() -> bool {
    let pending = unsafe {
        core::ptr::read_volatile(PLIC_PENDING)
    };

    (pending & (1 << 10)) != 0
}

#[unsafe(no_mangle)]
pub extern "C" fn kmain(hartid: usize, dtb_ptr: *const u8) -> ! {
    /*unsafe {
        core::ptr::write_volatile(
            0x10000000 as *mut u8,
            b'R',
        );
    }*/
    /*let len: usize;
    unsafe { len = dtb_len(dtb_ptr).expect("Could not determine DTB size"); }
    let dtb_bytes: &[u8] = unsafe {
        slice::from_raw_parts(dtb_ptr, len)
    };
    let fdt = fdt::Fdt::new(dtb_bytes).unwrap();
    //uart_init();
    
    println!("This is a devicetree representation of a {}", fdt.root().model());
    println!("...which is compatible with at least: {}", fdt.root().compatible().first());
    println!("...and has {} CPU(s)", fdt.cpus().count());
    println!(
        "...and has at least one memory location at: {:#X}\n",
        fdt.memory().regions().next().unwrap().starting_address as usize
    );

    let chosen = fdt.chosen();
    if let Some(bootargs) = chosen.bootargs() {
        println!("The bootargs are: {:?}", bootargs);
    }

    let soc = fdt.find_node("/soc");
    println!("Does it have a `/soc` node? {}", if soc.is_some() { "yes" } else { "no" });
    if let Some(soc) = soc {
        println!("...and it has the following children:");
        for child in soc.children() {
            println!("    {}", child.name);
        }
    }*/
    
    print("Hello, world!\n");
    
    /*let flags = PTE_V | PTE_R | PTE_W | PTE_A | PTE_D;
    
    let root_table = 0x8020_1000usize;
    let virtual_addr = 0x4000_0000usize;
    let physical_addr = 0x8040_0000usize;
    
    let string;

    unsafe {
        map_page(
            root_table,
            virtual_addr,
            physical_addr,
            flags,
            );

        asm!("sfence.vma zero, zero");
        
        let ptr: *mut u8 = 0x4000_0000 as *mut u8;
        
        copy_string(ptr, "Hello from page!");
        
        string = ptr_to_str(ptr, 17);
    }
    
    println!("{}", string);*/

    loop {
        /*if uart_irq_pending() {
            println!("UART IRQ pending in PLIC!");
        }*/
    }
}
