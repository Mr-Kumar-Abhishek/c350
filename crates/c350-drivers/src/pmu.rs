use crate::mmio_map;
use crate::specs::{BATTERY_CAPACITY_MAH, STANDBY_HOURS_MAX, TALK_HOURS_MAX};
use c350_arch::mmio::ReadOnly;

/// Removable Li-Ion 600 mAh battery state model.
/// Standby: up to 190 h (~3.158 mA). Talk: up to 4 h (~150 mA).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BatteryState {
    /// Remaining charge in microamp-hours (max 600,000 uAh).
    pub charge_uah: u32,
    /// Terminal voltage in millivolts (3300 mV empty .. 4200 mV full).
    pub voltage_mv: u16,
    pub charging: bool,
}

impl BatteryState {
    pub const MAX_CHARGE_UAH: u32 = BATTERY_CAPACITY_MAH * 1000;

    pub const fn full() -> Self {
        Self {
            charge_uah: Self::MAX_CHARGE_UAH,
            voltage_mv: 4200,
            charging: false,
        }
    }

    pub fn percent(&self) -> u8 {
        ((self.charge_uah as u64 * 100) / Self::MAX_CHARGE_UAH as u64).min(100) as u8
    }

    pub fn bars(&self) -> u8 {
        match self.percent() {
            0..=10 => 0,
            11..=35 => 1,
            36..=65 => 2,
            66..=85 => 3,
            _ => 4,
        }
    }

    pub fn standby_hours_remaining(&self) -> u32 {
        (self.charge_uah as u64 * STANDBY_HOURS_MAX as u64 / Self::MAX_CHARGE_UAH as u64) as u32
    }

    pub fn talk_minutes_remaining(&self) -> u32 {
        (self.charge_uah as u64 * (TALK_HOURS_MAX * 60) as u64 / Self::MAX_CHARGE_UAH as u64) as u32
    }

    /// Advance battery discharge or charge by `dt_ms` milliseconds.
    pub fn tick_ms(&mut self, dt_ms: u32, in_call: bool, backlight_on: bool, gprs_active: bool) {
        if self.charging {
            // 300 mA USB/wall charge rate
            let gain_uah = (300_000u64 * dt_ms as u64) / 3_600_000;
            self.charge_uah = (self.charge_uah + gain_uah.max(1) as u32).min(Self::MAX_CHARGE_UAH);
        } else {
            // Base standby ~3,158 uA (600,000 / 190h)
            let mut draw_ua: u64 = 3_158;
            if backlight_on {
                draw_ua += 18_000;
            }
            if gprs_active {
                draw_ua += 35_000;
            }
            if in_call {
                // 150,000 uA total talk draw (600,000 / 4h)
                draw_ua = 150_000;
            }
            let drain_uah = (draw_ua * dt_ms as u64) / 3_600_000;
            self.charge_uah = self.charge_uah.saturating_sub(drain_uah as u32);
        }
        let pct = self.percent() as u16;
        self.voltage_mv = 3300 + (pct * 9);
    }
}

pub struct PmuDriver {
    adc_mv_reg: ReadOnly<u32>,
    charge_status_reg: ReadOnly<u32>,
}

impl PmuDriver {
    pub const fn new() -> Self {
        Self {
            adc_mv_reg: ReadOnly::new(mmio_map::PMU_BASE),
            charge_status_reg: ReadOnly::new(mmio_map::PMU_BASE + 4),
        }
    }

    pub unsafe fn read_adc_mv(&self) -> u16 {
        (unsafe { self.adc_mv_reg.read() } & 0xFFFF) as u16
    }

    pub unsafe fn is_charging(&self) -> bool {
        (unsafe { self.charge_status_reg.read() } & 0x01) != 0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn battery_600mah_standby_and_talk_specs() {
        let mut b = BatteryState::full();
        assert_eq!(b.percent(), 100);
        assert_eq!(b.standby_hours_remaining(), 190);
        assert_eq!(b.talk_minutes_remaining(), 240);

        // 2 hours of active talk time should consume ~50%
        b.tick_ms(2 * 3_600 * 1000, true, false, false);
        assert!((49..=51).contains(&b.percent()));
    }
}
