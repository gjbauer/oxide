#![no_std]
#![no_main]

#[cfg(target_arch = "riscv64")]
#[path = "arch/rv64/riscv64.rs"]
pub mod arch;

#[path = "uart/uart.rs"]
mod uart;
mod dtb;
mod lock;

use crate::dtb::*;
use crate::uart::*;
use crate::lock::*;
use crate::arch::plic::plic_init;

use core::{slice, str};
use core::ptr;

use fdt::Fdt;

use core::panic::PanicInfo;

#[panic_handler]
fn panic(_info: &PanicInfo) -> ! {
    loop {}
}

#[unsafe(no_mangle)]
pub extern "C" fn kmain(hart_id: usize) -> ! {
    println!("Hart ID = {}", hart_id);
    plic_init(hart_id);
    
    /*let len: usize;
    unsafe { len = dtb_len(dtb_ptr).expect("Could not determine DTB size"); }
    let dtb_bytes: &[u8] = unsafe {
        slice::from_raw_parts(dtb_ptr, len)
    };
    let fdt = fdt::Fdt::new(dtb_bytes).unwrap();
    plic_init(hart_id);
    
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
    
    println!("Hello, world!");
    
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
        unsafe {
            core::arch::asm!("wfi");
        }
    }
}
