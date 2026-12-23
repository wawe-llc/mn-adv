/* Clean-room MIT-licensed NEC PC-FX V810 IPL ROM linker script (1 MiB @ 0xFFF00000) */
OUTPUT_ARCH(v810)
ENTRY(_ipl_reset_entry)

MEMORY
{
    ROM (rx)  : ORIGIN = 0xFFF00000, LENGTH = 0x00100000
    RAM (rwx) : ORIGIN = 0x00004000, LENGTH = 0x00002000
}

SECTIONS
{
    .text 0xFFF00000 :
    {
        KEEP(*(.text.entry))
        *(.text*)
        *(.rodata*)
        . = ALIGN(4);
    } > ROM

    .data :
    {
        *(.data*)
        . = ALIGN(4);
    } > RAM AT > ROM

    .bss (NOLOAD) :
    {
        *(.bss*)
        *(COMMON)
    } > RAM

    /* V810 CPU reset vector is at 0xFFFFFFF0 (offset 0xFFFF0 in 1 MiB ROM) */
    .vectors 0xFFFFFE00 :
    {
        KEEP(*(.vectors))
    } > ROM
}
