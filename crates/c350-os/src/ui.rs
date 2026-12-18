use c350_drivers::cstn_lcd::{Framebuffer, Rgb444};
use c350_drivers::specs::{DISPLAY_HEIGHT, DISPLAY_WIDTH};

/// Changeable front cover theme (Motorola C350: Silver / Black).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CoverTheme {
    Silver,
    Black,
}

impl CoverTheme {
    pub const fn label(self) -> &'static str {
        match self {
            CoverTheme::Silver => "Silver",
            CoverTheme::Black => "Black",
        }
    }

    pub const fn palette(self) -> ThemePalette {
        match self {
            CoverTheme::Silver => ThemePalette {
                bg: Rgb444::from_rgb4(14, 14, 15),
                fg: Rgb444::from_rgb4(1, 1, 2),
                bar_bg: Rgb444::from_rgb4(2, 4, 9),
                bar_fg: Rgb444::WHITE,
                accent: Rgb444::from_rgb4(0, 6, 13),
                softkey_bg: Rgb444::from_rgb4(11, 12, 13),
                highlight_bg: Rgb444::from_rgb4(0, 5, 11),
                highlight_fg: Rgb444::WHITE,
            },
            CoverTheme::Black => ThemePalette {
                bg: Rgb444::from_rgb4(1, 1, 2),
                fg: Rgb444::from_rgb4(13, 14, 15),
                bar_bg: Rgb444::from_rgb4(2, 2, 4),
                bar_fg: Rgb444::from_rgb4(4, 13, 15),
                accent: Rgb444::from_rgb4(3, 11, 15),
                softkey_bg: Rgb444::from_rgb4(2, 2, 3),
                highlight_bg: Rgb444::from_rgb4(2, 7, 12),
                highlight_fg: Rgb444::WHITE,
            },
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct ThemePalette {
    pub bg: Rgb444,
    pub fg: Rgb444,
    pub bar_bg: Rgb444,
    pub bar_fg: Rgb444,
    pub accent: Rgb444,
    pub softkey_bg: Rgb444,
    pub highlight_bg: Rgb444,
    pub highlight_fg: Rgb444,
}

/// 96x65 CSTN layout: 10px status bar, 45px (5 lines x 9px) content area, 10px softkey bar.
pub const STATUS_BAR_H: i32 = 10;
pub const CONTENT_Y: i32 = 10;
pub const CONTENT_H: i32 = 45;
pub const SOFTKEY_Y: i32 = 55;
pub const LINE_H: i32 = 9;

pub struct StatusInfo {
    pub signal_bars: u8,
    pub gprs_attached: bool,
    pub unread_sms: bool,
    pub vibrate_only: bool,
    pub battery_bars: u8,
}

pub fn draw_chrome(
    fb: &mut Framebuffer,
    pal: ThemePalette,
    status: StatusInfo,
    left_key: &str,
    right_key: &str,
) {
    fb.fill(pal.bg);
    // Top 10px status bar
    fb.fill_rect(0, 0, DISPLAY_WIDTH as i32, STATUS_BAR_H, pal.bar_bg);

    // Signal bars (0..5)
    for b in 0..5 {
        let h = 2 + b as i32;
        let col = if b < status.signal_bars {
            Rgb444::from_rgb4(2, 14, 4)
        } else {
            Rgb444::from_rgb4(4, 5, 6)
        };
        fb.fill_rect(2 + (b as i32) * 3, 8 - h, 2, h, col);
    }

    if status.gprs_attached {
        fb.draw_str(19, 1, "G", Rgb444::CYAN, None);
    }
    if status.unread_sms {
        fb.draw_rect(28, 2, 9, 6, Rgb444::YELLOW);
        fb.draw_line_v_envelope(28, 2);
    }
    if status.vibrate_only {
        fb.draw_str(40, 1, "V", Rgb444::ORANGE, None);
    }

    // Battery icon (right aligned)
    fb.draw_rect(76, 2, 16, 6, pal.bar_fg);
    fb.fill_rect(92, 4, 2, 2, pal.bar_fg);
    for b in 0..4 {
        if b < status.battery_bars {
            let col = if status.battery_bars <= 1 {
                Rgb444::RED
            } else {
                Rgb444::GREEN
            };
            fb.fill_rect(78 + (b as i32) * 3, 3, 2, 4, col);
        }
    }

    // Bottom 10px softkey bar
    fb.fill_rect(
        0,
        SOFTKEY_Y,
        DISPLAY_WIDTH as i32,
        DISPLAY_HEIGHT as i32 - SOFTKEY_Y,
        pal.softkey_bg,
    );
    fb.draw_hline(0, SOFTKEY_Y, DISPLAY_WIDTH as i32, pal.accent);
    fb.draw_str(2, SOFTKEY_Y + 2, left_key, pal.fg, None);
    let rx = (DISPLAY_WIDTH as i32) - (right_key.len().min(7) as i32) * 6 - 2;
    fb.draw_str(rx.max(50), SOFTKEY_Y + 2, right_key, pal.fg, None);
}

trait EnvelopeExt {
    fn draw_line_v_envelope(&mut self, x: i32, y: i32);
}

impl EnvelopeExt for Framebuffer {
    fn draw_line_v_envelope(&mut self, x: i32, y: i32) {
        self.set_pixel(x + 1, y + 1, Rgb444::YELLOW);
        self.set_pixel(x + 2, y + 2, Rgb444::YELLOW);
        self.set_pixel(x + 3, y + 3, Rgb444::YELLOW);
        self.set_pixel(x + 4, y + 3, Rgb444::YELLOW);
        self.set_pixel(x + 5, y + 2, Rgb444::YELLOW);
        self.set_pixel(x + 6, y + 1, Rgb444::YELLOW);
    }
}
