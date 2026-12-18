/// Motorola Neptune (ARM7TDMI-S / ARMv4T, ~52 MHz) platform metadata.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NeptuneBootInfo {
    pub cpu_name: &'static str,
    pub clock_hz: u32,
    pub flash_base: usize,
    pub flash_bytes: usize,
    pub sram_base: usize,
    pub sram_bytes: usize,
}

pub const NEPTUNE_C350_INFO: NeptuneBootInfo = NeptuneBootInfo {
    cpu_name: "Motorola Neptune (ARM7TDMI-S)",
    clock_hz: 52_000_000,
    flash_base: 0x1000_0000,
    flash_bytes: 1_048_576,
    sram_base: 0x03FC_0000,
    sram_bytes: 131_072,
};

#[cfg(all(target_arch = "arm", not(test)))]
core::arch::global_asm!(
    r#"
.section .vectors, "ax"
.global _start
_start:
    b _neptune_reset
    b _neptune_undef
    b _neptune_swi
    b _neptune_pabort
    b _neptune_dabort
    nop
    b _neptune_irq
    b _neptune_fiq

.section .text.boot, "ax"
_neptune_reset:
    mrs r0, cpsr
    orr r0, r0, #0xC0
    msr cpsr_c, r0
    ldr sp, =__stack_top
    bl  kernel_main
1:
    b   1b

_neptune_undef:
_neptune_swi:
_neptune_pabort:
_neptune_dabort:
_neptune_irq:
_neptune_fiq:
    b .
"#
);

#[inline(always)]
pub fn wait_for_interrupt() {
    core::hint::spin_loop();
}

#[inline(always)]
pub fn disable_irqs() {
    #[cfg(all(target_arch = "arm", not(test)))]
    unsafe {
        core::arch::asm!(
            "mrs {0}, cpsr",
            "orr {0}, {0}, #0x80",
            "msr cpsr_c, {0}",
            out(reg) _,
            options(nomem, nostack)
        );
    }
}

#[inline(always)]
pub fn enable_irqs() {
    #[cfg(all(target_arch = "arm", not(test)))]
    unsafe {
        core::arch::asm!(
            "mrs {0}, cpsr",
            "bic {0}, {0}, #0x80",
            "msr cpsr_c, {0}",
            out(reg) _,
            options(nomem, nostack)
        );
    }
}
