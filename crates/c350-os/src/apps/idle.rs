use crate::ui::{ThemePalette, CONTENT_Y};
use c350_drivers::cstn_lcd::{Framebuffer, Rgb444};
use c350_drivers::gsm_modem::GsmBand;
use c350_drivers::specs::DISPLAY_WIDTH;
use c350_kernel::timer::ClockTime;

pub fn render_idle(
    fb: &mut Framebuffer,
    pal: ThemePalette,
    clock: ClockTime,
    band: GsmBand,
    wallpaper: u8,
    screensaver_active: bool,
    tick_count: u32,
) {
    if screensaver_active {
        fb.fill(Rgb444::BLACK);
        let x = ((tick_count * 2) % 70) as i32;
        let y = 16 + ((tick_count % 24) as i32);
        fb.draw_str(x, y, "MOTO", Rgb444::CYAN, None);
        return;
    }

    // 4,096-color CSTN wallpaper gradient/pattern
    for y in CONTENT_Y..55 {
        let grad = ((y - CONTENT_Y) / 3).min(15) as u8;
        let col = match wallpaper % 3 {
            0 => Rgb444::from_rgb4(1, 3 + grad / 2, 7 + grad / 2),
            1 => Rgb444::from_rgb4(2 + grad / 2, 4, 2 + grad / 3),
            _ => Rgb444::from_rgb4(6 + grad / 2, 2, 5 + grad / 2),
        };
        fb.draw_hline(0, y, DISPLAY_WIDTH as i32, col);
    }

    // Carrier banner
    fb.draw_str(12, CONTENT_Y + 3, band.label(), pal.bar_fg, None);

    // Digital clock HH:MM
    let mut time_buf = [b'0'; 5];
    time_buf[0] = b'0' + (clock.hour / 10);
    time_buf[1] = b'0' + (clock.hour % 10);
    time_buf[2] = b':';
    time_buf[3] = b'0' + (clock.minute / 10);
    time_buf[4] = b'0' + (clock.minute % 10);
    let time_str = core::str::from_utf8(&time_buf).unwrap_or("12:00");
    fb.draw_str(33, CONTENT_Y + 18, time_str, Rgb444::WHITE, None);

    // Date DD/MM/YYYY
    let mut date_buf = [b'0'; 10];
    date_buf[0] = b'0' + (clock.day / 10);
    date_buf[1] = b'0' + (clock.day % 10);
    date_buf[2] = b'/';
    date_buf[3] = b'0' + (clock.month / 10);
    date_buf[4] = b'0' + (clock.month % 10);
    date_buf[5] = b'/';
    date_buf[6] = b'0' + ((clock.year / 1000) % 10) as u8;
    date_buf[7] = b'0' + ((clock.year / 100) % 10) as u8;
    date_buf[8] = b'0' + ((clock.year / 10) % 10) as u8;
    date_buf[9] = b'0' + (clock.year % 10) as u8;
    let date_str = core::str::from_utf8(&date_buf).unwrap_or("15/03/2003");
    fb.draw_str(18, CONTENT_Y + 30, date_str, Rgb444::YELLOW, None);
}
