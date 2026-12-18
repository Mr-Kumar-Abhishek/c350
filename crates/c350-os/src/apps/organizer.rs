use crate::ui::{ThemePalette, CONTENT_Y, LINE_H};
use c350_drivers::cstn_lcd::Framebuffer;
use c350_kernel::timer::{days_in_month, ClockTime};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OrganizerTool {
    ClockAlarm,
    Calendar,
    Calculator,
    Currency,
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
}

impl OrganizerState {
    pub const fn new() -> Self {
        Self {
            tool: OrganizerTool::ClockAlarm,
            calc_a: 12,
            calc_b: 3,
            calc_op: CalcOp::Add,
            usd_amount: 100,
        }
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
            }
        }
    }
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
}
