#![no_std]
#![no_main]

#[cfg(target_arch = "riscv64")]
#[path = "arch/rv64/riscv64.rs"]
pub mod arch;

#[path = "dev/uart/uart.rs"]
mod uart;
#[path = "dev/virtio/virtio.rs"]
mod virtio;
#[path = "sys/errno.rs"]
mod errno;
#[path = "dev/block/block.rs"]
mod block;
#[path = "fs/vnode.rs"]
mod vnode;

mod dtb;
mod lock;
mod kmem;

use crate::kmem::*;
use crate::dtb::*;
use crate::uart::*;
use crate::virtio::*;
use crate::lock::*;
use crate::errno::*;
use crate::block::*;
use crate::vnode::*;

extern crate alloc;

use alloc::vec::Vec;
use alloc::vec;
use core::{slice, str};
use core::ptr;

use fdt::Fdt;

use core::panic::PanicInfo;

#[panic_handler]
fn panic(info: &PanicInfo) -> ! {
    println!("KERNEL PANIC: {}", info);

    loop {
        unsafe {
            core::arch::asm!("wfi");
        }
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn kmain(hart_id: usize) -> ! {
    println!("Hart ID = {}", hart_id);
    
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
    
    // 1. Create a vector using the vec! macro (type Vec<i32> is inferred)
    let mut numbers = vec![10, 20, 30];

    // Or create an empty vector with an explicit type
    let mut names: Vec<&str> = Vec::new();

    // 2. Add elements to the end
    numbers.push(40);
    names.push("Alice");
    names.push("Bob");

    // 3. Access elements
    // Using indexing (panics if out of bounds)
    let first = numbers[0];
    
    // Using .get() (returns an Option<&T>, safe against out-of-bounds)
    if let Some(third) = numbers.get(2) {
        println!("Third number: {third}");
    }

    // 4. Modify elements in place
    numbers[1] = 25;

    // 5. Remove the last element (returns Option<T>)
    let popped = numbers.pop(); // Some(40)
    println!("Popped: {popped:?}");

    // 6. Iterate over elements
    // Read-only iteration
    for n in &numbers {
        println!("Number: {n}");
    }

    // Mutable iteration
    for n in &mut numbers {
        *n *= 2; // Dereference to modify the value
    }

    println!("Final vector: {numbers:?}"); // [20, 50, 60]

    loop {
        unsafe {
            core::arch::asm!("wfi");
        }
    }
}
