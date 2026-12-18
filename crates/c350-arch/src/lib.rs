#![cfg_attr(not(test), no_std)]

pub mod aarch64;
pub mod armv4t;
pub mod intrinsics;
pub mod mmio;

/// Architecture-independent CPU control helpers.
pub struct Arch;

impl Arch {
    /// Put the CPU into low-power idle until the next interrupt.
    #[inline(always)]
    pub fn halt_wait_irq() {
        #[cfg(all(target_arch = "aarch64", not(test)))]
        aarch64::wait_for_interrupt();

        #[cfg(all(target_arch = "arm", not(test)))]
        armv4t::wait_for_interrupt();

        #[cfg(any(test, not(any(target_arch = "aarch64", target_arch = "arm"))))]
        core::hint::spin_loop();
    }

    /// Mask hardware interrupts.
    #[inline(always)]
    pub fn disable_irqs() {
        #[cfg(all(target_arch = "aarch64", not(test)))]
        aarch64::disable_irqs();

        #[cfg(all(target_arch = "arm", not(test)))]
        armv4t::disable_irqs();
    }

    /// Unmask hardware interrupts.
    #[inline(always)]
    pub fn enable_irqs() {
        #[cfg(all(target_arch = "aarch64", not(test)))]
        aarch64::enable_irqs();

        #[cfg(all(target_arch = "arm", not(test)))]
        armv4t::enable_irqs();
    }

    /// Issue a single no-operation instruction.
    #[inline(always)]
    pub fn nop() {
        #[cfg(all(target_arch = "aarch64", not(test)))]
        aarch64::nop();

        #[cfg(not(all(target_arch = "aarch64", not(test))))]
        core::hint::spin_loop();
    }
}
