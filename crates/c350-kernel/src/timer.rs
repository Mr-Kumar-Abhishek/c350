#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ClockTime {
    pub hour: u8,
    pub minute: u8,
    pub second: u8,
    pub day: u8,
    pub month: u8,
    pub year: u16,
}

impl ClockTime {
    pub const fn default_2003() -> Self {
        Self {
            hour: 12,
            minute: 0,
            second: 0,
            day: 15,
            month: 3,
            year: 2003,
        }
    }

    pub fn advance_seconds(&mut self, mut secs: u32) {
        while secs > 0 {
            secs -= 1;
            self.second += 1;
            if self.second >= 60 {
                self.second = 0;
                self.minute += 1;
                if self.minute >= 60 {
                    self.minute = 0;
                    self.hour += 1;
                    if self.hour >= 24 {
                        self.hour = 0;
                        self.day += 1;
                        let dim = days_in_month(self.month, self.year);
                        if self.day > dim {
                            self.day = 1;
                            self.month += 1;
                            if self.month > 12 {
                                self.month = 1;
                                self.year += 1;
                            }
                        }
                    }
                }
            }
        }
    }
}

pub const fn days_in_month(month: u8, year: u16) -> u8 {
    match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 => {
            if (year % 4 == 0 && year % 100 != 0) || (year % 400 == 0) {
                29
            } else {
                28
            }
        }
        _ => 30,
    }
}

/// 1 kHz system timer managing uptime, wall clock, alarm, backlight, and screensaver.
pub struct SysTimer {
    pub uptime_ms: u64,
    sub_sec_ms: u32,
    pub clock: ClockTime,
    pub alarm_enabled: bool,
    pub alarm_hour: u8,
    pub alarm_minute: u8,
    pub idle_ms: u32,
    pub backlight_timeout_ms: u32,
    pub screensaver_timeout_ms: u32,
    pub backlight_on: bool,
    pub screensaver_active: bool,
}

impl SysTimer {
    pub const fn new() -> Self {
        Self {
            uptime_ms: 0,
            sub_sec_ms: 0,
            clock: ClockTime::default_2003(),
            alarm_enabled: false,
            alarm_hour: 7,
            alarm_minute: 0,
            idle_ms: 0,
            backlight_timeout_ms: 15_000,
            screensaver_timeout_ms: 30_000,
            backlight_on: true,
            screensaver_active: false,
        }
    }

    pub fn notify_user_activity(&mut self) {
        self.idle_ms = 0;
        self.backlight_on = true;
        self.screensaver_active = false;
    }

    /// Advance timer by `dt_ms`. Returns `true` if alarm fired on this tick.
    pub fn tick_ms(&mut self, dt_ms: u32) -> bool {
        self.uptime_ms = self.uptime_ms.saturating_add(dt_ms as u64);
        self.idle_ms = self.idle_ms.saturating_add(dt_ms);

        if self.idle_ms >= self.backlight_timeout_ms {
            self.backlight_on = false;
        }
        if self.idle_ms >= self.screensaver_timeout_ms {
            self.screensaver_active = true;
        }

        self.sub_sec_ms += dt_ms;
        let mut alarm_fired = false;
        if self.sub_sec_ms >= 1000 {
            let secs = self.sub_sec_ms / 1000;
            self.sub_sec_ms %= 1000;
            let prev_min = self.clock.minute;
            self.clock.advance_seconds(secs);
            if self.alarm_enabled
                && self.clock.minute != prev_min
                && self.clock.hour == self.alarm_hour
                && self.clock.minute == self.alarm_minute
            {
                alarm_fired = true;
            }
        }
        alarm_fired
    }
}
