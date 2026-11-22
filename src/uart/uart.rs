use core::fmt::{self, Write};
use crate::arch::sv39::*;

const UART_BASE: *mut u8 = 0x1000_0000 as *mut u8;
const root_table: usize = 0x8020_1000usize;
const uart_base: usize = 0x1000_0000usize;
const flags: usize = PTE_V | PTE_R | PTE_W | PTE_A | PTE_D;

#[unsafe(no_mangle)]
pub extern "C" fn uart_init() {
    unsafe {
        /*map_page(
            root_table,
            uart_base,
            uart_base,
            flags,
            );*/
        // Disable all UART interrupts
        core::ptr::write_volatile(
            (UART_BASE.add(1)) as *mut u8,
            0,
        );

        // Enable 8-bit words, DLAB = 0
        core::ptr::write_volatile(
            (UART_BASE.add(3)) as *mut u8,
            0x03,
        );

        // Enable received-data interrupts
        core::ptr::write_volatile(
            (UART_BASE.add(1)) as *mut u8,
            0x01,
        );
    }
}

pub fn getchar() -> u8
{
    unsafe {
        core::ptr::read_volatile(UART_BASE)
    }
}

pub fn putchar(c: u8) {
    unsafe {
        core::ptr::write_volatile(UART_BASE, c);
    }
}

pub fn print(s: &str) {
    for byte in s.bytes() {
        putchar(byte);
    }
}

pub struct Console;

impl Write for Console {
    fn write_str(&mut self, s: &str) -> fmt::Result {
        print(s);
        Ok(())
    }
}

pub fn _print(args: fmt::Arguments) {
    Console.write_fmt(args).unwrap();
}

#[macro_export]
macro_rules! print {
    ($($arg:tt)*) => {
        $crate::uart::_print(format_args!($($arg)*))
    };
}

#[macro_export]
macro_rules! println {
    () => {
        $crate::print!("\n")
    };

    ($($arg:tt)*) => {
        $crate::print!("{}\n", format_args!($($arg)*))
    };
}
