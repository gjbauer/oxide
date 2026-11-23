.equ PTE_V, 0x001
.equ PTE_R, 0x002
.equ PTE_W, 0x004
.equ PTE_X, 0x008
.equ PTE_A, 0x040
.equ PTE_D, 0x080

.equ KERNEL_RX, (PTE_R | PTE_X | PTE_A)
.equ KERNEL_RW, (PTE_R | PTE_W | PTE_A | PTE_D)

.equ NUM_HARTS, 4
.equ STACK_SIZE, 16384

.section .init

.option norvc

.type start, @function
.global start
start:
    .cfi_startproc
    
.option push
.option norelax
    la gp, global_pointer
.option pop
    
    /* Disable machine interrupts */
    csrw mie, zero
    csrci mstatus, 8

    /* Disable paging */
    csrw satp, zero

    /* Get current hart ID */
    csrr s0, mhartid
    
    /* a0 = hart ID at boot */
    mv tp, a0

    /* Ignore unsupported harts */
    li t0, NUM_HARTS
    bgeu s0, t0, hart_park

    /* Allocate one stack per hart */
    la sp, stack_bottom
    li t0, STACK_SIZE
    addi t1, s0, 1
    mul t0, t0, t1
    add sp, sp, t0

    /* Hart 0 performs global initialization */
    bnez s0, secondary_hart

primary_hart:
    /* Clear the BSS section */
    la t5, bss_start
    la t6, bss_end
bss_clear:
    sd zero, (t5)
    addi t5, t5, 8
    bltu t5, t6, bss_clear

bss_done:
    /* Configure PMP for initial testing */
    li t0, -1
    csrw pmpaddr0, t0

    li t0, 0x1f
    csrw pmpcfg0, t0
    
    /* Parse device tree and setup identity mapping for MMIO */
    call kinit
    
    /* Setup identity map for kernel based upon linker symbols */
    call setup_rx_identity_mapping
    call setup_rw_identity_mapping
    
    /* Publish completed initialization */
    fence rw, w
    la t0, boot_ready
    li t1, 1
    sw t1, 0(t0)
    
    /* Disable M-mode interrupt enables during setup */
    csrw mie, zero

    /* Delegate supervisor external interrupts (SEIP, bit 9) */
    li t0, (1 << 9)
    csrs mideleg, t0

    /* Delegate common synchronous exceptions to S-mode */
    li t0, (1 << 2) | (1 << 8) | (1 << 12) | (1 << 13) | (1 << 15)
    csrs medeleg, t0
    
    /* Set mstatus.MPP = 01 (Supervisor) */
    csrr t0, mstatus
    li   t1, ~(3 << 11)
    and  t0, t0, t1
    li   t1, (1 << 11)
    or   t0, t0, t1
    csrw mstatus, t0
    
    /* Set address to resume execution */
    la   t0, supervisor_entry
    csrw mepc, t0

    /* Enter S-mode */
    mret
    
secondary_hart:
    la t0, boot_ready

1:
    lw t1, 0(t0)
    beqz t1, 1b

    /* Acquire visibility of initialized memory */
    fence r, rw

    j enter_supervisor

hart_park:
    wfi
    j hart_park

enter_supervisor:
    /* Configure PMP */
    li t0, -1
    csrw pmpaddr0, t0

    li t0, 0x1f
    csrw pmpcfg0, t0

    /* Disable M-mode interrupt enables */
    csrw mie, zero

    /* Delegate supervisor external interrupts */
    li t0, (1 << 9)
    csrs mideleg, t0

    /* Delegate synchronous exceptions */
    li t0, (1 << 2) | (1 << 8) | (1 << 12) | (1 << 13) | (1 << 15)
    csrs medeleg, t0

    /* Set MPP to Supervisor */
    csrr t0, mstatus
    li t1, ~(3 << 11)
    and t0, t0, t1
    li t1, (1 << 11)
    or t0, t0, t1
    csrw mstatus, t0

    /* Set S-mode entry point */
    la t0, supervisor_entry
    csrw mepc, t0

    /* Enter S-mode */
    mret

supervisor_entry:
    /* Disable supervisor interrupts */
    csrci sstatus, 2

    /* Install trap vector */
    la t0, trap_vector
    csrw stvec, t0

    /* Enable Sv39 on this hart */
    la a0, root_page_table
    call enable_sv39

    /* Only hart 0 initializes shared devices */
    bnez s0, secondary_supervisor

primary_supervisor:
    #call plic_init
    call uart_hw_init

    /* Publish device initialization */
    fence rw, w
    la t0, devices_ready
    li t1, 1
    sw t1, 0(t0)

    j enter_kernel

secondary_supervisor:
    la t0, devices_ready

1:
    lw t1, 0(t0)
    beqz t1, 1b

    fence r, rw

enter_kernel:
    /* Pass hart ID as first argument */
    mv a0, s0

    /* Enter Rust */
    call kmain

2:
    wfi
    j 2b
    
    .cfi_endproc

.section .text
.balign 4

.globl trap_vector
trap_vector:
    /* Allocate space for 32 registers (RV64) */
    addi sp, sp, -256

    /* Save caller-saved registers */
    sd ra,   0(sp)
    sd t0,   8(sp)
    sd t1,  16(sp)
    sd t2,  24(sp)
    sd t3,  32(sp)
    sd t4,  40(sp)
    sd t5,  48(sp)
    sd t6,  56(sp)

    sd a0,  64(sp)
    sd a1,  72(sp)
    sd a2,  80(sp)
    sd a3,  88(sp)
    sd a4,  96(sp)
    sd a5, 104(sp)
    sd a6, 112(sp)
    sd a7, 120(sp)
    
    /* Pass hart ID as first Rust argument */
    mv a0, tp

    /* Pass scause to Rust */
    csrr a1, scause

    /* Call Rust handler */
    call trap_handler

    /* Restore registers */
    ld ra,   0(sp)
    ld t0,   8(sp)
    ld t1,  16(sp)
    ld t2,  24(sp)
    ld t3,  32(sp)
    ld t4,  40(sp)
    ld t5,  48(sp)
    ld t6,  56(sp)

    ld a0,  64(sp)
    ld a1,  72(sp)
    ld a2,  80(sp)
    ld a3,  88(sp)
    ld a4,  96(sp)
    ld a5, 104(sp)
    ld a6, 112(sp)
    ld a7, 120(sp)

    addi sp, sp, 256

    /* Return to interrupted execution */
    sret

/* a0 = Root Page Table physical address */
enable_sv39:
    /* PPN = Root PA >> 12 */
    srli    t0, a0, 12
    /* Mode 8 = Sv39 */
    li      t1, 8
    /* Shift Mode to bits [63:60] */
    slli    t1, t1, 60
    /* Combine Mode and PPN (ASID = 0) */
    or      t0, t0, t1
    /* Write to satp */
    csrw    satp, t0
    /* Flush all TLB entries */
    sfence.vma zero, zero
    ret

.global map_megapage
/*
 * map_megapage
 *
 * a0 = Root page table physical address
 * a1 = Virtual address (2 MiB aligned)
 * a2 = Physical address (2 MiB aligned)
 * a3 = Leaf PTE flags
 *
 * Maps one 2 MiB page using a Level 1 leaf PTE.
 */
map_megapage:
    addi sp, sp, -48
    sd ra, 40(sp)
    sd s0, 32(sp)
    sd s1, 24(sp)
    sd s2, 16(sp)
    sd s3, 8(sp)

    mv s0, a0
    mv s1, a1
    mv s2, a2
    mv s3, a3

    /* Both VA and PA must be 2 MiB aligned */
    li t0, 0x1fffff
    or t1, s1, s2
    and t1, t1, t0
    bnez t1, megapage_error

    /* Find Level 2 PTE */
    srli t0, s1, 30
    andi t0, t0, 0x1ff
    slli t0, t0, 3
    add t1, s0, t0

    ld t2, 0(t1)
    andi t3, t2, PTE_V
    bnez t3, 1f

    /* Allocate a Level 1 table */
    sd t1, 0(sp)
    call alloc_zeroed_page
    ld t1, 0(sp)

    srli t2, a0, 12
    slli t2, t2, 10
    ori t2, t2, PTE_V
    sd t2, 0(t1)

1:
    /* A valid Level 2 entry must be non-leaf */
    li t0, (PTE_R | PTE_W | PTE_X)
    and t0, t2, t0
    bnez t0, megapage_error

    /* Extract Level 1 table address */
    srli t2, t2, 10
    slli t2, t2, 12

    /* Find Level 1 PTE */
    srli t0, s1, 21
    andi t0, t0, 0x1ff
    slli t0, t0, 3
    add t1, t2, t0

    /* Refuse to overwrite an existing mapping */
    ld t0, 0(t1)
    andi t0, t0, PTE_V
    bnez t0, megapage_error

    /* Construct the 2 MiB leaf PTE */
    srli t0, s2, 12
    slli t0, t0, 10
    or t0, t0, s3
    ori t0, t0, PTE_V
    sd t0, 0(t1)

    sfence.vma zero, zero

    li a0, 0
    j megapage_done

megapage_error:
    li a0, -1

megapage_done:
    ld s3, 8(sp)
    ld s2, 16(sp)
    ld s1, 24(sp)
    ld s0, 32(sp)
    ld ra, 40(sp)
    addi sp, sp, 48
    ret

.globl map_page
/* =============================================================================
 * map_page
 * Maps a 4 KiB virtual page to a physical page in an Sv39 page table.
 *
 * Arguments:
 *   a0 = Root Page Table physical address (4 KiB aligned)
 *   a1 = Virtual Address (VA) to map
 *   a2 = Physical Address (PA) to map to (4 KiB aligned)
 *   a3 = Permission flags (e.g., PTE_R | PTE_W | PTE_V | PTE_A | PTE_D)
 *
 * Clobbers: t0, t1, t2, t3, t4, t5, ra
 * =============================================================================
 */
map_page:
    addi    sp, sp, -32
    sd      ra, 24(sp)
    sd      s0, 16(sp)
    sd      s1, 8(sp)
    sd      s2, 0(sp)

    /* s0 = current page table base PA */
    mv      s0, a0
    /* s1 = VA */
    mv      s1, a1
    /* s2 = target PA */
    mv      s2, a2
    /* a3 holds the final leaf flags */

    /* --- Level 2 Walk (Bits 38:30) --- */
    srli    t0, s1, 30
    /* t0 = VPN[2] */
    andi    t0, t0, 0x1FF
    /* t0 = byte offset (VPN[2] * 8) */
    slli    t0, t0, 3
    /* t1 = &PTE[VPN[2]] */
    add     t1, s0, t0
    /* t2 = PTE value */
    ld      t2, 0(t1)

    /* Check V (Valid) bit */
    andi    t3, t2, 0x1
    /* If valid, follow pointer */
    bnez    t3, 1f

    /* Not valid: allocate a new zeroed 4 KiB page for Level 1 table */
    addi sp, sp, -16
    sd t1, 0(sp)

    /* Returns new PA in a0 */
    call alloc_zeroed_page

    ld t1, 0(sp)
    addi sp, sp, 16
    /* Shift PA to PPN */
    srli    t2, a0, 12
    /* Shift PPN into PTE[53:10] */
    slli    t2, t2, 10
    /* Set V=1 (R=W=X=0 indicates non-leaf pointer) */
    ori     t2, t2, 0x1
    /* Store new PTE in Level 2 table */
    sd      t2, 0(t1)

1:
    /* Extract next level table PA from PTE */
    /* Isolate PPN */
    srli    t2, t2, 10
    /* s0 = Level 1 table PA */
    slli    s0, t2, 12

    /* --- Level 1 Walk (Bits 29:21) --- */
    srli    t0, s1, 21
    /* t0 = VPN[1] */
    andi    t0, t0, 0x1FF
    /* t0 = byte offset */
    slli    t0, t0, 3
    /* t1 = &PTE[VPN[1]] */
    add     t1, s0, t0
    ld      t2, 0(t1)

    /* Check V bit */
    andi    t3, t2, 0x1
    bnez    t3, 2f

    /* Not valid: allocate a new zeroed 4 KiB page for Level 0 table */
    addi sp, sp, -16
    sd t1, 0(sp)

    /* Returns new PA in a0 */
    call alloc_zeroed_page

    ld t1, 0(sp)
    addi sp, sp, 16
    srli    t2, a0, 12
    slli    t2, t2, 10
    /* V=1 (non-leaf) */
    ori     t2, t2, 0x1
    sd      t2, 0(t1)

2:
    /* Extract Level 0 table PA from PTE */
    srli    t2, t2, 10
    /* s0 = Level 0 table PA */
    slli    s0, t2, 12

    /* --- Level 0 Walk (Bits 20:12 - Leaf Entry) --- */
    srli    t0, s1, 12
    /* t0 = VPN[0] */
    andi    t0, t0, 0x1FF
    /* t0 = byte offset */
    slli    t0, t0, 3
    /* t1 = &PTE[VPN[0]] */
    add     t1, s0, t0

    /* Construct Leaf PTE */
    /* Target PA -> PPN */
    srli    t2, s2, 12
    /* PPN -> PTE[53:10] */
    slli    t2, t2, 10
    /* Combine with permission flags */
    or      t2, t2, a3
    /* Ensure V=1 is set */
    ori     t2, t2, 0x1
    /* Write leaf PTE */
    sd      t2, 0(t1)

    /* Flush TLB for the newly mapped page */
    sfence.vma s1, zero

    ld      s2, 0(sp)
    ld      s1, 8(sp)
    ld      s0, 16(sp)
    ld      ra, 24(sp)
    addi    sp, sp, 32
    ret

/* =============================================================================
 * alloc_zeroed_page
 * Simple bump allocator returning a 4 KiB aligned, zero-initialized page.
 * Returns: a0 = Physical Address of new page
 * =============================================================================
 */
alloc_zeroed_page:
    la      t0, page_pool_ptr
    /* Load current free page address */
    ld      a0, 0(t0)
    li      t1, 4096
    add     t2, a0, t1
    /* Advance pointer by 4096 bytes */
    sd      t2, 0(t0)

    /* Zero out the 4 KiB page (512 doublewords) */
    mv      t3, a0
3:
    sd      zero, 0(t3)
    addi    t3, t3, 8
    bltu    t3, t2, 3b

    ret

.global setup_rx_identity_mapping
setup_rx_identity_mapping:
    addi sp, sp, -32
    sd ra, 24(sp)
    sd s0, 16(sp)
    sd s1, 8(sp)
    sd s2, 0(sp)

    /* Root page table */
    la s0, root_page_table

    /* Beginning of kernel region */
    la s1, kernel_start

    /* End of kernel region (exclusive) */
    la s2, kernel_rw_start

1:
    mv a0, s0      # Root table physical address
    mv a1, s1      # Virtual address
    mv a2, s1      # Physical address (identity mapping)
    li a3, KERNEL_RX

    call map_page

    li t0, 4096
    add s1, s1, t0
    bltu s1, s2, 1b

    ld s2, 0(sp)
    ld s1, 8(sp)
    ld s0, 16(sp)
    ld ra, 24(sp)
    addi sp, sp, 32
    ret

.global setup_rw_identity_mapping
setup_rw_identity_mapping:
    addi sp, sp, -32
    sd ra, 24(sp)
    sd s0, 16(sp)
    sd s1, 8(sp)
    sd s2, 0(sp)

    /* Root page table */
    la s0, root_page_table

    /* Beginning of kernel region */
    la s1, kernel_rw_start

    /* End of kernel region (exclusive) */
    la s2, kernel_end

1:
    mv a0, s0      # Root table physical address
    mv a1, s1      # Virtual address
    mv a2, s1      # Physical address (identity mapping)
    li a3, KERNEL_RW

    call map_page

    li t0, 4096
    add s1, s1, t0
    bltu s1, s2, 1b

    ld s2, 0(sp)
    ld s1, 8(sp)
    ld s0, 16(sp)
    ld ra, 24(sp)
    addi sp, sp, 32
    ret

.section .bss
.balign 4096

.global root_page_table
root_page_table:
    .zero 4096

.section .data
.align 3
/* Starting PA of free memory pool */
page_pool_ptr:
    .dword page_pool_start

PAGE_POOL_END:
    .dword page_pool_end

LAST_ALLOC_END:
    .dword page_pool_end

.balign 4

boot_ready:
    .word 0

devices_ready:
    .word 0

.end
