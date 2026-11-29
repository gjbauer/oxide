OUTPUT_ARCH(riscv)
ENTRY(start)

SECTIONS {
    . = 0x80000000;
    kernel_start = .;

    .text : ALIGN(4K) {
        KEEP(*(.init))
        *(.text .text.*)
    }
    
    .data : ALIGN(4K) {
        *(.data .data.*)
    }
    
    kernel_rw_start = .;

    .rodata : ALIGN(4K) {
        *(.rodata .rodata.*)
    }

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
    
    .rodata (NOLOAD) : ALIGN(4K) {
        PROVIDE(ro_start = .);
        *(.rodata .rodata.*)
        PROVIDE(ro_end = .);
    }
    
    . = ALIGN(4096);
    kernel_end = .;
}
