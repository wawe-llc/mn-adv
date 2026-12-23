/*
 * Clean-room MIT-licensed V810 IPL Stub for NEC PC-FX
 * Initializes CPU, SP/GP/cache, loads CD boot sector & program, jumps to exec_addr.
 */
        .section .text.entry, "ax"
        .align 2
        .global _ipl_reset_entry
        .global _ipl_jump_exec

_ipl_reset_entry:
        /* Mask all IRQs and disable interrupts in PSW */
        stsr    PSW, r1
        movea   0x1000, r0, r2
        or      r2, r1
        ldsr    r1, PSW

        mov     -1, r1
        out.h   r1, 0xE40[r0]

        /* Set stack at top of 2 MiB main RAM, clear FP/GP/TP */
        movhi   0x0020, r0, sp
        addi    -0x100, sp, sp
        mov     r0, fp
        mov     r0, gp
        mov     r0, tp

        /* Disable, clear, and enable instruction cache */
        ldsr    r0, chcw
        movea   0x8001, r0, r1
        ldsr    r1, chcw
        mov     2, r1
        ldsr    r1, chcw

        /* Call C IPL loader */
        jal     _ipl_main

1:      halt
        br      1b

/* void ipl_jump_exec(u32 exec_addr) __attribute__((noreturn)); */
_ipl_jump_exec:
        /* Clear & re-enable instruction cache before jumping to loaded RAM code */
        ldsr    r0, chcw
        movea   0x8001, r0, r1
        ldsr    r1, chcw
        mov     2, r1
        ldsr    r1, chcw

        /* Reset stack to clean top of 2 MiB RAM and jump to exec_addr (r6) */
        movhi   0x0020, r0, sp
        addi    -0x100, sp, sp
        mov     r0, fp
        mov     r0, lp
        jmp     [r6]
        nop

        /* Exception / interrupt / reset vectors at 0xFFFFFE00 .. 0xFFFFFFFF */
        .section .vectors, "ax"
        .align 4
        .rept 31
        reti
        nop
        nop
        nop
        nop
        nop
        nop
        nop
        .endr

        /* Offset 0x1F0 from 0xFFFFFE00 = 0xFFFFFFF0: V810 Hardware Reset Vector (4 + 6*2 = 16 bytes) */
        jr      _ipl_reset_entry
        nop
        nop
        nop
        nop
        nop
        nop
