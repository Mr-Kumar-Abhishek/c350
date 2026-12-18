ENTRY(_start)

MEMORY
{
    FLASH (rx)  : ORIGIN = 0x40000000, LENGTH = 1M
    SRAM  (rwx) : ORIGIN = 0x40100000, LENGTH = 128K
}

SECTIONS
{
    . = ORIGIN(FLASH);

    .text.boot :
    {
        KEEP(*(.text.boot))
    } > FLASH

    .text :
    {
        . = ALIGN(2048);
        KEEP(*(.text.vectors))
        *(.text .text.*)
    } > FLASH

    .rodata :
    {
        . = ALIGN(8);
        *(.rodata .rodata.*)
    } > FLASH

    . = ALIGN(8);
    __data_load = .;

    .data : AT(__data_load)
    {
        . = ALIGN(8);
        __data_start = .;
        *(.data .data.*)
        . = ALIGN(8);
        __data_end = .;
    } > SRAM

    .bss (NOLOAD) :
    {
        . = ALIGN(8);
        __bss_start = .;
        *(.bss .bss.* COMMON)
        . = ALIGN(8);
        __bss_end = .;
    } > SRAM

    .stack (NOLOAD) :
    {
        . = ALIGN(16);
        __stack_bottom = .;
        . += 16K;
        . = ALIGN(16);
        __stack_top = .;
    } > SRAM

    /DISCARD/ :
    {
        *(.eh_frame*)
        *(.note*)
        *(.comment*)
    }
}
