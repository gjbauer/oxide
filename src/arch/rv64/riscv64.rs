use core::arch::global_asm;
use core::arch::asm;

#[path = "sv39/sv39.rs"]
pub mod sv39;
#[path = "plic/trap_handler.rs"]
pub mod trap_handler;

use crate::arch::sv39::*;

global_asm!(include_str!("asm/crt0.s"));
