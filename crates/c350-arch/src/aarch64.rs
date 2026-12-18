#[cfg(all(target_arch = "aarch64", not(test)))]
core::arch::global_asm!(
    r#"
.section .text.boot, "ax"
.global _start
.type _start, %function
_start:
    /* Mask all interrupts (D, A, I, F) */
    msr daifset, #0xf

    /* Initialize stack pointer from linker symbol __stack_top */
    adrp x0, __stack_top
    add  x0, x0, :lo12:__stack_top
    mov  sp, x0

    /* Copy .data from FLASH (__data_load) to SRAM (__data_start..__data_end) */
    adrp x0, __data_load
    add  x0, x0, :lo12:__data_load
    adrp x1, __data_start
    add  x1, x1, :lo12:__data_start
    adrp x2, __data_end
    add  x2, x2, :lo12:__data_end
1:
    cmp  x1, x2
    b.hs 2f
    ldr  x3, [x0], #8
    str  x3, [x1], #8
    b    1b
2:

    /* Zero .bss (__bss_start..__bss_end) */
    adrp x1, __bss_start
    add  x1, x1, :lo12:__bss_start
    adrp x2, __bss_end
    add  x2, x2, :lo12:__bss_end
3:
    cmp  x1, x2
    b.hs 4f
    str  xzr, [x1], #8
    b    3b
4:

    /* Install EL1 exception vector table */
    adrp x0, _c350_vectors
    add  x0, x0, :lo12:_c350_vectors
    msr  vbar_el1, x0
    isb

    /* Enter Rust kernel_main() */
    bl   kernel_main

    /* Halt loop if kernel_main ever returns */
5:
    wfi
    b    5b

.section .text.vectors, "ax"
.balign 2048
.global _c350_vectors
_c350_vectors:
    /* 16 exception vector slots, 128 bytes (0x80) each */
    .rept 16
    b _c350_unhandled_exception
    .balign 128
    .endr

_c350_unhandled_exception:
    wfi
    b _c350_unhandled_exception
"#
);

#[inline(always)]
pub fn wait_for_interrupt() {
    #[cfg(all(target_arch = "aarch64", not(test)))]
    unsafe {
        core::arch::asm!("wfi", options(nomem, nostack, preserves_flags));
    }
}

#[inline(always)]
pub fn disable_irqs() {
    #[cfg(all(target_arch = "aarch64", not(test)))]
    unsafe {
        core::arch::asm!("msr daifset, #0x2", options(nomem, nostack));
    }
}

#[inline(always)]
pub fn enable_irqs() {
    #[cfg(all(target_arch = "aarch64", not(test)))]
    unsafe {
        core::arch::asm!("msr daifclr, #0x2", options(nomem, nostack));
    }
}

#[inline(always)]
pub fn nop() {
    #[cfg(all(target_arch = "aarch64", not(test)))]
    unsafe {
        core::arch::asm!("nop", options(nomem, nostack, preserves_flags));
    }
}
