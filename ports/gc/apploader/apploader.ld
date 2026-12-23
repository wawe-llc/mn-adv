OUTPUT_FORMAT("elf32-powerpc")
OUTPUT_ARCH(powerpc:common)
ENTRY(appldr_entry)

SECTIONS
{
    . = 0x81200000;
    .text : {
        *(.text.entry)
        *(.text .text.*)
        *(.rodata .rodata.*)
    }
    .data : {
        *(.data .data.*)
    }
    . = ALIGN(32);
}
