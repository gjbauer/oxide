use addr2line::gimli::{
    Dwarf, EndianSlice, LittleEndian, SectionId,
};
use addr2line::Context;
use core::slice::from_raw_parts;
use alloc::vec::Vec;
use spin::{Once, Mutex};
use rustc_demangle::*;
use crate::println;
use crate::print;
use core::arch::asm;

static DWARF_CONTEXT: Once<Mutex<Context<DwarfReader>>> = Once::new();

type DwarfReader = EndianSlice<'static, LittleEndian>;

unsafe extern "C" {
    static __debug_info_start: u8;
    static __debug_info_end: u8;

    static __debug_abbrev_start: u8;
    static __debug_abbrev_end: u8;

    static __debug_line_start: u8;
    static __debug_line_end: u8;

    static __debug_str_start: u8;
    static __debug_str_end: u8;

    static __debug_line_str_start: u8;
    static __debug_line_str_end: u8;

    static __debug_ranges_start: u8;
    static __debug_ranges_end: u8;

    static __debug_rnglists_start: u8;
    static __debug_rnglists_end: u8;

    static __debug_addr_start: u8;
    static __debug_addr_end: u8;

    static __debug_str_offsets_start: u8;
    static __debug_str_offsets_end: u8;
}

fn relative_source_path(path: &str) -> &str {
    const PROJECT_ROOT: &str = env!("CARGO_MANIFEST_DIR");

    // Oxide source files
    if let Some(relative) = path
        .strip_prefix(PROJECT_ROOT)
        .and_then(|p| p.strip_prefix('/'))
    {
        return relative;
    }

    // Cargo registry dependencies
    if let Some((_, registry)) =
        path.split_once("/.cargo/registry/src/")
    {
        if let Some((_, relative)) = registry.split_once('/') {
            return relative;
        }
    }

    // Rustup toolchain source files
    if let Some((_, relative)) =
        path.split_once("/lib/rustlib/src/rust/library/")
    {
        return relative;
    }

    // Rust compiler remapped source paths
    if path.starts_with("/rustc/") {
        if let Some((_, relative)) = path.split_once("/library/") {
            return relative;
        }
    }

    path
}

#[unsafe(no_mangle)]
pub extern "C" fn dbg_init() {
    #[cfg(debug_assertions)]
    debug_init();
}

pub fn debug_init() {
    let dwarf = Dwarf::load(
        |id| -> Result<DwarfReader, gimli::Error> {
            let data = get_debug_section_slice(id);

            if !data.is_empty() {
                unsafe {
                    let first = data.as_ptr().read_volatile();
                    let last = data.as_ptr()
                        .add(data.len() - 1)
                        .read_volatile();
                }
            }

            Ok(EndianSlice::new(data, LittleEndian))
        },
    ).expect("Failed to load DWARF");

    let ctx = Context::from_dwarf(dwarf)
        .expect("Failed to create context");

    DWARF_CONTEXT.call_once(|| Mutex::new(ctx));
}

macro_rules! debug_section {
    ($start:ident, $end:ident) => {{
        let start = &raw const $start;
        let end = &raw const $end;

        let size = end as usize - start as usize;

        if size == 0 {
            &[] as &'static [u8]
        } else {
            unsafe {
                core::slice::from_raw_parts(start, size)
            }
        }
    }};
}

pub fn get_debug_section_slice(id: SectionId) -> &'static [u8] {
    match id {
        SectionId::DebugInfo =>
            debug_section!(__debug_info_start, __debug_info_end),

        SectionId::DebugAbbrev =>
            debug_section!(__debug_abbrev_start, __debug_abbrev_end),

        SectionId::DebugLine =>
            debug_section!(__debug_line_start, __debug_line_end),

        SectionId::DebugStr =>
            debug_section!(__debug_str_start, __debug_str_end),

        SectionId::DebugLineStr =>
            debug_section!(__debug_line_str_start, __debug_line_str_end),

        SectionId::DebugRanges =>
            debug_section!(__debug_ranges_start, __debug_ranges_end),

        SectionId::DebugRngLists =>
            debug_section!(__debug_rnglists_start, __debug_rnglists_end),

        SectionId::DebugAddr =>
            debug_section!(__debug_addr_start, __debug_addr_end),

        SectionId::DebugStrOffsets =>
            debug_section!(
                __debug_str_offsets_start,
                __debug_str_offsets_end
            ),

        _ => &[],
    }
}

pub fn resolve_symbol(addr: u64) {
    let Some(mutex) = DWARF_CONTEXT.get() else {
        println!("{:#018x} <debugger not initialized>", addr);
        return;
    };

    let Some(ctx) = mutex.try_lock() else {
        println!("{:#018x} <debugger busy>", addr);
        return;
    };

    let Ok(mut frames) = ctx.find_frames(addr).skip_all_loads()
    else {
        println!("{:#018x} <unknown>", addr);
        return;
    };

    let mut found = false;

    while let Ok(Some(frame)) = frames.next() {
        found = true;

        print!("{:#018x} ", addr);

        if let Some(func) = frame.function {
            match func.raw_name() {
                Ok(name) => {
                    print!("{:#}", demangle(&name));
                }
                Err(_) => {
                    print!("<unknown>");
                }
            }
        } else {
            print!("<unknown>");
        }

        if let Some(loc) = frame.location {
            if let Some(file) = loc.file {
                print!(" at {}", relative_source_path(file));

                if let Some(line) = loc.line {
                    print!(":{}", line);
                }
            }
        }

        println!();
    }

    if !found {
        println!("{:#018x} <unknown>", addr);
    }
}

pub fn capture_addresses(max_frames: usize) -> Vec<usize> {
    let mut frames = Vec::new();
    let mut fp: usize;
    unsafe { asm!("mv {}, s0", out(reg) fp) };

    for _ in 0..max_frames {
        if fp == 0 || fp % 8 != 0 {
            break;
        }
        unsafe {
            let ra = *((fp - 8) as *const usize);
            let prev_fp = *((fp - 16) as *const usize);
            if ra == 0 {
                break;
            }
            frames.push(ra - 4); // Adjust to call instruction
            fp = prev_fp;
        }
    }
    frames
}

pub fn print_backtrace() {
    let addresses = capture_addresses(8);

    for i in 0..addresses.len() {
        resolve_symbol(addresses[i] as u64);
    }
}

