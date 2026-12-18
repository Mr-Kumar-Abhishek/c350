use crate::ui::{ThemePalette, CONTENT_Y, LINE_H};
use c350_drivers::cstn_lcd::Framebuffer;
use c350_kernel::timer::{days_in_month, ClockTime};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OrganizerTool {
    ClockAlarm,
    Calendar,
    Calculator,
    Currency,
    Stopwatch,
    Countdown,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CalcOp {
    Add,
    Sub,
    Mul,
    Div,
}

pub struct OrganizerState {
    pub tool: OrganizerTool,
    pub calc_a: i32,
    pub calc_b: i32,
    pub calc_op: CalcOp,
    pub usd_amount: i32,
    pub sw_running: bool,
    pub sw_ms: u32,
    pub sw_lap_ms: Option<u32>,
    pub cd_running: bool,
    pub cd_ms: u32,
    pub cd_initial_ms: u32,
}

impl OrganizerState {
    pub const fn new() -> Self {
        Self {
            tool: OrganizerTool::ClockAlarm,
            calc_a: 12,
            calc_b: 3,
            calc_op: CalcOp::Add,
            usd_amount: 100,
            sw_running: false,
            sw_ms: 0,
            sw_lap_ms: None,
            cd_running: false,
            cd_ms: 60_000,
            cd_initial_ms: 60_000,
        }
    }

    pub fn tick_ms(&mut self, dt_ms: u32) -> bool {
        if self.sw_running {
            self.sw_ms = self.sw_ms.saturating_add(dt_ms);
        }
        if self.cd_running && self.cd_ms > 0 {
            self.cd_ms = self.cd_ms.saturating_sub(dt_ms);
            if self.cd_ms == 0 {
                self.cd_running = false;
                return true;
            }
        }
        false
    }

    pub fn toggle_stopwatch(&mut self) {
        self.sw_running = !self.sw_running;
    }

    pub fn lap_stopwatch(&mut self) {
        self.sw_lap_ms = Some(self.sw_ms);
    }

    pub fn reset_stopwatch(&mut self) {
        self.sw_running = false;
        self.sw_ms = 0;
        self.sw_lap_ms = None;
    }

    pub fn toggle_countdown(&mut self) {
        if self.cd_ms == 0 {
            self.cd_ms = self.cd_initial_ms;
        }
        self.cd_running = !self.cd_running;
    }

    pub fn adjust_countdown_secs(&mut self, delta: i32) {
        let cur_secs = (self.cd_initial_ms / 1000) as i32;
        let next_secs = (cur_secs + delta).clamp(5, 3600) as u32;
        self.cd_initial_ms = next_secs * 1000;
        if !self.cd_running {
            self.cd_ms = self.cd_initial_ms;
        }
    }

    pub fn reset_countdown(&mut self) {
        self.cd_running = false;
        self.cd_ms = self.cd_initial_ms;
    }

    pub fn cycle_calc_op(&mut self) {
        self.calc_op = match self.calc_op {
            CalcOp::Add => CalcOp::Sub,
            CalcOp::Sub => CalcOp::Mul,
            CalcOp::Mul => CalcOp::Div,
            CalcOp::Div => CalcOp::Add,
        };
    }

    pub fn adjust_usd(&mut self, delta: i32) {
        self.usd_amount = (self.usd_amount + delta).clamp(1, 99_999);
    }

    pub fn calc_result(&self) -> Option<i32> {
        match self.calc_op {
            CalcOp::Add => self.calc_a.checked_add(self.calc_b),
            CalcOp::Sub => self.calc_a.checked_sub(self.calc_b),
            CalcOp::Mul => self.calc_a.checked_mul(self.calc_b),
            CalcOp::Div => {
                if self.calc_b == 0 {
                    None
                } else {
                    Some(self.calc_a / self.calc_b)
                }
            }
        }
    }

    /// Convert USD to EUR using fixed-point 0.92 rate (returns integer cents).
    pub fn usd_to_eur_cents(&self) -> i32 {
        self.usd_amount * 92
    }

    pub fn render(&self, fb: &mut Framebuffer, pal: ThemePalette, clock: ClockTime, alarm_on: bool) {
        match self.tool {
            OrganizerTool::ClockAlarm => {
                fb.draw_str(4, CONTENT_Y + 2, "Clock & Alarm", pal.accent, None);
                let alarm_str = if alarm_on { "Alarm: ON (07:00)" } else { "Alarm: OFF" };
                fb.draw_str(4, CONTENT_Y + 14, alarm_str, pal.fg, None);
            }
            OrganizerTool::Calendar => {
                fb.draw_str(4, CONTENT_Y + 2, "Calendar 2003", pal.accent, None);
                let _dim = days_in_month(clock.month, clock.year);
                fb.draw_str(4, CONTENT_Y + 14, "Mo Tu We Th Fr", pal.fg, None);
                fb.draw_str(4, CONTENT_Y + 24, " 1  2  3  4  5", pal.fg, None);
            }
            OrganizerTool::Calculator => {
                fb.draw_str(4, CONTENT_Y + 2, "Calculator", pal.accent, None);
                fb.draw_str(4, CONTENT_Y + 14, "12 + 3 = 15", pal.fg, None);
            }
            OrganizerTool::Currency => {
                fb.draw_str(4, CONTENT_Y + 2, "Currency Conv.", pal.accent, None);
                fb.draw_str(4, CONTENT_Y + 2 + LINE_H, "USD -> EUR (0.92)", pal.fg, None);
                let eur = self.usd_to_eur_cents() / 100;
                let mut line = [b' '; 16];
                let n = write_u32_buf(eur.max(0) as u32, &mut line);
                if let Ok(s) = core::str::from_utf8(&line[..n]) {
                    fb.draw_str(4, CONTENT_Y + 2 + 2 * LINE_H, s, pal.highlight_bg, None);
                }
            }
            OrganizerTool::Stopwatch => {
                fb.draw_str(4, CONTENT_Y + 2, "Stopwatch", pal.accent, None);
                let mut mmss = [b'0'; 5];
                format_mm_ss(self.sw_ms / 1000, &mut mmss);
                if let Ok(s) = core::str::from_utf8(&mmss) {
                    fb.draw_str(4, CONTENT_Y + 2 + LINE_H, s, pal.fg, None);
                }
                let st = if self.sw_running { "RUN  *:Lap #:Rst" } else { "STOP *:Lap #:Rst" };
                fb.draw_str(4, CONTENT_Y + 2 + 2 * LINE_H, st, pal.fg, None);
                if let Some(lap) = self.sw_lap_ms {
                    let mut lap_buf = [b'0'; 5];
                    format_mm_ss(lap / 1000, &mut lap_buf);
                    if let Ok(s) = core::str::from_utf8(&lap_buf) {
                        fb.draw_str(4, CONTENT_Y + 2 + 3 * LINE_H, s, pal.highlight_bg, None);
                    }
                }
            }
            OrganizerTool::Countdown => {
                fb.draw_str(4, CONTENT_Y + 2, "Countdown Timer", pal.accent, None);
                let mut mmss = [b'0'; 5];
                format_mm_ss(self.cd_ms.div_ceil(1000), &mut mmss);
                if let Ok(s) = core::str::from_utf8(&mmss) {
                    fb.draw_str(4, CONTENT_Y + 2 + LINE_H, s, pal.fg, None);
                }
                let st = if self.cd_running { "RUN  ^/v:Sec" } else { "IDLE ^/v:Sec" };
                fb.draw_str(4, CONTENT_Y + 2 + 2 * LINE_H, st, pal.fg, None);
            }
        }
    }
}

fn format_mm_ss(total_secs: u32, out: &mut [u8; 5]) {
    let mins = (total_secs / 60).min(99) as u8;
    let secs = (total_secs % 60) as u8;
    out[0] = b'0' + (mins / 10);
    out[1] = b'0' + (mins % 10);
    out[2] = b':';
    out[3] = b'0' + (secs / 10);
    out[4] = b'0' + (secs % 10);
}

fn write_u32_buf(mut v: u32, out: &mut [u8; 16]) -> usize {
    if v == 0 {
        out[0] = b'0';
        return 1;
    }
    let mut tmp = [0u8; 16];
    let mut len = 0usize;
    while v > 0 && len < 16 {
        tmp[len] = b'0' + (v % 10) as u8;
        v /= 10;
        len += 1;
    }
    for i in 0..len {
        out[i] = tmp[len - 1 - i];
    }
    len
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn calculator_and_currency_math() {
        let mut org = OrganizerState::new();
        org.calc_a = 42;
        org.calc_b = 7;
        org.calc_op = CalcOp::Div;
        assert_eq!(org.calc_result(), Some(6));
        org.calc_b = 0;
        assert_eq!(org.calc_result(), None);
        assert_eq!(org.usd_to_eur_cents(), 9200);
    }

    #[test]
    fn stopwatch_and_countdown_timers() {
        let mut org = OrganizerState::new();
        org.toggle_stopwatch();
        assert!(!org.tick_ms(2500));
        assert_eq!(org.sw_ms, 2500);
        org.lap_stopwatch();
        assert_eq!(org.sw_lap_ms, Some(2500));
        org.reset_stopwatch();
        assert_eq!(org.sw_ms, 0);
        assert_eq!(org.sw_lap_ms, None);

        org.adjust_countdown_secs(-55);
        assert_eq!(org.cd_ms, 5000);
        org.toggle_countdown();
        assert!(!org.tick_ms(3000));
        assert!(org.tick_ms(2000));
        assert_eq!(org.cd_ms, 0);
        assert!(!org.cd_running);
    }
}
