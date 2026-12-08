OUTPUT_ARCH(riscv)
ENTRY(start)

SECTIONS {
    . = 0x80200000;
    kernel_start = .;

    .text : ALIGN(4K) {
        KEEP(*(.init))
        *(.text .text.*)
    }
    
    .data : ALIGN(4K) {
        *(.data .data.*)
        *(.sdata .sdata.*)
    }
    kernel_rw_start = ADDR(.data);

    .bss (NOLOAD) : ALIGN(4K) {
        PROVIDE(bss_start = .);
        *(.sbss .sbss.*)
        *(.bss .bss.*)
        *(COMMON)
        . = ALIGN(8);
        PROVIDE(bss_end = .);
    }
    
    .stack (NOLOAD) : ALIGN(16) {
        stack_bottom = .;
        . += 2M;
        stack_top = .;
    }

    PROVIDE(global_pointer = . + 0x800);
    
    .page_table_pool (NOLOAD) : ALIGN(4096)
    {
        page_pool_start = .;
        . += 256K;
        page_pool_end = .;
    }
    
    .rodata : ALIGN(4K) {
        PROVIDE(ro_start = .);
        *(.rodata .rodata.*)
        *(.srodata .srodata.*)
        PROVIDE(ro_end = .);
    }
    
    .eh_frame : ALIGN(8) {
        __eh_frame_start = .;
        KEEP(*(.eh_frame .eh_frame.*))
        __eh_frame_end = .;
    }

    .kernel_debug : ALIGN(4096) {
        __kernel_debug_start = .;

        /* DWARF debugging information */
        PROVIDE(__debug_info_start = .);
        KEEP(*(.kernel_debug.info))
        PROVIDE(__debug_info_end = .);

        /* Abbreviation tables */
        PROVIDE(__debug_abbrev_start = .);
        KEEP(*(.kernel_debug.abbrev))
        PROVIDE(__debug_abbrev_end = .);

        /* Source line information */
        PROVIDE(__debug_line_start = .);
        KEEP(*(.kernel_debug.line))
        PROVIDE(__debug_line_end = .);

        /* String tables */
        PROVIDE(__debug_str_start = .);
        KEEP(*(.kernel_debug.str))
        PROVIDE(__debug_str_end = .);

        PROVIDE(__debug_line_str_start = .);
        KEEP(*(.kernel_debug.line_str))
        PROVIDE(__debug_line_str_end = .);

        /* Address tables (DWARF 5) */
        PROVIDE(__debug_addr_start = .);
        KEEP(*(.kernel_debug.addr))
        PROVIDE(__debug_addr_end = .);

        /* Address ranges (DWARF 4 and earlier) */
        PROVIDE(__debug_ranges_start = .);
        KEEP(*(.kernel_debug.ranges))
        PROVIDE(__debug_ranges_end = .);

        /* Range lists (DWARF 5) */
        PROVIDE(__debug_rnglists_start = .);
        KEEP(*(.kernel_debug.rnglists))
        PROVIDE(__debug_rnglists_end = .);

        /* String offsets (DWARF 5) */
        PROVIDE(__debug_str_offsets_start = .);
        KEEP(*(.kernel_debug.str_offsets))
        PROVIDE(__debug_str_offsets_end = .);

        PROVIDE(__kernel_debug_end = .);
    }

    . = ALIGN(4096);
    kernel_end = .;
}
