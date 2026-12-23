    .section .crt0, "ax"
    .arm
    .global _start
    .extern main
    .extern gba_irq_handler

_start:
    b       rom_entry
    .space  156             /* Nintendo Logo (patched by gbafix.py) */
    .ascii  "MNADV DEMO  "  /* 12-byte Game Title */
    .ascii  "BMCJ"          /* 4-byte Game Code */
    .ascii  "MC"            /* 2-byte Maker Code */
    .byte   0x96            /* Fixed 0x96 */
    .byte   0x00            /* Main unit code */
    .byte   0x00            /* Device type */
    .space  7               /* Reserved */
    .byte   0x00            /* Software version */
    .byte   0x00            /* Complement checksum (patched by gbafix.py) */
    .byte   0x00, 0x00      /* Reserved */

rom_entry:
    /* Disable interrupts during initialization */
    ldr     r0, =0x04000208
    mov     r1, #0
    str     r1, [r0]

    /* Set IRQ stack (mode 0x12) */
    msr     cpsr_c, #0xD2
    ldr     sp, =0x03007FA0

    /* Set System stack (mode 0x1F) */
    msr     cpsr_c, #0xDF
    ldr     sp, =0x03007F00

    /* Copy .iwram section from ROM to IWRAM */
    ldr     r0, =__iwram_start
    ldr     r1, =__iwram_end
    ldr     r2, =__iwram_lma
1:
    cmp     r0, r1
    ldrlt   r3, [r2], #4
    strlt   r3, [r0], #4
    blt     1b

    /* Copy .data section from ROM to EWRAM */
    ldr     r0, =__data_start
    ldr     r1, =__data_end
    ldr     r2, =__data_lma
2:
    cmp     r0, r1
    ldrlt   r3, [r2], #4
    strlt   r3, [r0], #4
    blt     2b

    /* Zero .bss in EWRAM */
    ldr     r0, =__bss_start
    ldr     r1, =__bss_end
    mov     r2, #0
3:
    cmp     r0, r1
    strlt   r2, [r0], #4
    blt     3b

    /* Zero .sbss in IWRAM */
    ldr     r0, =__sbss_start
    ldr     r1, =__sbss_end
4:
    cmp     r0, r1
    strlt   r2, [r0], #4
    blt     4b

    /* Install BIOS IRQ vector at 0x03007FFC */
    ldr     r0, =0x03007FFC
    ldr     r1, =_irq_trampoline
    str     r1, [r0]

    /* Enable System mode with IRQ unmasked */
    msr     cpsr_c, #0x1F

    ldr     r0, =main
    bx      r0

_halt_forever:
    b       _halt_forever

    .section .iwram, "ax"
    .arm
    .global _irq_trampoline
_irq_trampoline:
    push    {r0-r3, r12, lr}
    ldr     r0, =gba_irq_handler
    mov     lr, pc
    bx      r0
    pop     {r0-r3, r12, lr}
    bx      lr

    .global gba_vblank_intr_wait
    .thumb_func
gba_vblank_intr_wait:
    swi     0x05
    bx      lr
