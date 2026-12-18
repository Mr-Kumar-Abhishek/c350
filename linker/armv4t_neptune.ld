/* Motorola Neptune (ARM7TDMI-S / ARMv4T) Memory Map for C350 */
ENTRY(_start)

MEMORY
{
    FLASH (rx)  : ORIGIN = 0x10000000, LENGTH = 1M
    SRAM  (rwx) : ORIGIN = 0x03FC0000, LENGTH = 128K
}

SECTIONS
{
    . = ORIGIN(FLASH);

    .vectors :
    {
        KEEP(*(.vectors))
    } > FLASH

    .text :
    {
        *(.text.boot)
        *(.text .text.*)
    } > FLASH

    .rodata :
    {
        . = ALIGN(4);
        *(.rodata .rodata.*)
    } > FLASH

    . = ALIGN(4);
    __data_load = .;

    .data : AT(__data_load)
    {
        . = ALIGN(4);
        __data_start = .;
        *(.data .data.*)
        . = ALIGN(4);
        __data_end = .;
    } > SRAM

    .bss (NOLOAD) :
    {
        . = ALIGN(4);
        __bss_start = .;
        *(.bss .bss.* COMMON)
        . = ALIGN(4);
        __bss_end = .;
    } > SRAM

    .stack (NOLOAD) :
    {
        . = ALIGN(8);
        __stack_bottom = .;
        . += 16K;
        . = ALIGN(8);
        __stack_top = .;
    } > SRAM

    /DISCARD/ :
    {
        *(.eh_frame*)
        *(.note*)
        *(.comment*)
    }
}
