use core::fmt::{self, Write};
use spin::Once;

pub struct Uart {
    base: usize,
}

impl Uart {
    pub const fn new(base: usize) -> Self {
        Self { base }
    }
    
    pub fn init(&self) {
        unsafe {
            // Disable all UART interrupts
            core::ptr::write_volatile(
                (self.base + 1) as *mut u8,
                0,
            );

            // Enable 8-bit words, DLAB = 0
            core::ptr::write_volatile(
                (self.base + 3) as *mut u8,
                0x03,
            );

            // Enable received-data interrupts
            core::ptr::write_volatile(
                (self.base + 1) as *mut u8,
                0x01,
            );
    }
    }
    
    pub fn getchar(&self) -> u8 {
        unsafe {
            core::ptr::read_volatile(self.base as *const u8)
        }
    }

    pub fn putchar(&self, byte: u8) {
        unsafe {
            core::ptr::write_volatile(self.base as *mut u8, byte);
        }
    }
}

static UART: Once<Uart> = Once::new();

pub fn uart_init(base: usize) {
    UART.call_once(|| Uart::new(base));
}

pub fn get() -> &'static Uart {
    UART.get().expect("UART not initialized")
}

#[unsafe(no_mangle)]
pub extern "C" fn uart_hw_init() {
    get().init();
}

pub fn print(s: &str) {
    for byte in s.bytes() {
        UART.get().expect("Could not find UART").putchar(byte);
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
