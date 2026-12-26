use core::arch::global_asm;
use core::arch::asm;
use alloc::string::String;

#[path = "soc/virt.rs"]
mod virt;
#[path = "sv39/sv39.rs"]
pub mod sv39;
#[path = "plic/trap_handler.rs"]
pub mod trap_handler;
#[path = "plic/plic.rs"]
pub mod plic;

use crate::arch::sv39::*;
use crate::uart_init;
use crate::println;
use crate::{find_mmio, find_lowest_mmio};
use crate::MmioRegion;
use fdt::Fdt;
use crate::virtio_init;

pub static mut SOC: &'static str = "";

pub const VIRTIO_STRIDE: usize = 0x1000;

pub use sv39::{
    KERNEL_RW,
    KERNEL_RX,
    KERNEL_RO,
    stats,
    big_free,
    big_malloc,
    map,
    pgetstats,
    memory_barrier,
    DmaBuffer,
    dma_alloc
};

pub use plic::{
    enable_irq
};

pub use virt::{
    virt_uart_irq_init
};

global_asm!(include_str!("asm/crt0.s"));

pub fn map_mmio(mmio: &MmioRegion) {
    const PAGE_SIZE: usize = 4096;
    const MEGAPAGE_SIZE: usize = 0x200000;

    let start = mmio.base;
    let end = start.checked_add(mmio.size)
        .expect("MMIO address overflow");

    if start % MEGAPAGE_SIZE == 0 && mmio.size % MEGAPAGE_SIZE == 0 {
        for addr in (start..end).step_by(MEGAPAGE_SIZE) {
            let result = unsafe {
                sv39::map_megapage(
                    core::ptr::addr_of_mut!(sv39::root_page_table),
                    addr,
                    addr,
                    sv39::KERNEL_RW,
                )
            };
        }
    } else {
        let page_start = start & !(PAGE_SIZE - 1);
        let page_end = end
            .checked_add(PAGE_SIZE - 1)
            .expect("MMIO alignment overflow")
            & !(PAGE_SIZE - 1);

        for addr in (page_start..page_end).step_by(PAGE_SIZE) {
            unsafe {
                sv39::map_page(
                    core::ptr::addr_of_mut!(sv39::root_page_table),
                    addr,
                    addr,
                    sv39::KERNEL_RW,
                );
            }
        }
    }
}

fn map_dtb(dtb: usize, len: usize) {
    let page_start = dtb & !(PAGE_SIZE as usize - 1);
    let page_end = (dtb + len)
        .checked_add(PAGE_SIZE as usize - 1)
        .expect("MMIO alignment overflow")
        & !(PAGE_SIZE as usize - 1);

    for addr in (page_start..page_end).step_by(PAGE_SIZE as usize) {
        unsafe {
            sv39::map_page(
                core::ptr::addr_of_mut!(sv39::root_page_table),
                addr,
                addr,
                sv39::KERNEL_RW,
            );
        }
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn initial_mmio(hart_id: usize, dtb_ptr: *const u8) {
    let dtb = unsafe {
        Fdt::from_ptr(dtb_ptr as *const u8)
            .expect("Invalid DTB")
    };
    
    let len: usize;
    unsafe { len = dtb.total_size(); };
    map_dtb(dtb_ptr as usize, len);
    
    /* Initialize UART first so we can communicate state for
     * the future.
     */
    let uart_opt = find_mmio(&dtb, &["ns16550a", "ns16550"]);
    
    if let Some(uart) = uart_opt {
        map_mmio(&uart);
        uart_init(uart.base);
    } else {
        panic!("UART not found in DTB");
    }
    
    println!("This is a devicetree representation of a {}", dtb.root().model());
    
    let plic_opt = find_mmio(&dtb, &["sifive,plic-1.0.0", "riscv,plic0"]);
    
    if let Some(plic) = plic_opt {
        //println!("PLIC Base = {}", plic.base);
        map_mmio(&plic);
        plic::set_base(plic.base);
    } else {
        panic!("PLIC not found in DTB");
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn setup_mmio(hart_id: usize, dtb_ptr: *const u8) {
    let dtb = unsafe {
        Fdt::from_ptr(dtb_ptr as *const u8)
            .expect("Invalid DTB")
    };
    
    // Store discovered information for later use.
    unsafe {
        SOC = dtb.root().model();
    
        if SOC == "riscv-virtio,qemu" {
            virt_uart_irq_init(hart_id);
        }
    };
    
    let virt_opt = find_lowest_mmio(&dtb, &["virtio,mmio"]);
    
    if let Some(mut virtio) = virt_opt {
        virtio.size = 0x8000;
        map_mmio(&virtio);
        virtio_init(virtio.base);
    } else {
        println!("VirtIO not found in DTB");
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn get_cpu_cores(hart_id: usize, dtb_ptr: *const u8) -> usize
{
    let dtb = unsafe {
        Fdt::from_ptr(dtb_ptr as *const u8)
            .expect("Invalid DTB")
    };
    
    dtb.cpus().count()

    // Store discovered information for later initialization.
}

