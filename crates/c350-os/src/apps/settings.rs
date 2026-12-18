use crate::ui::{CoverTheme, ThemePalette, CONTENT_Y, LINE_H};
use c350_drivers::cstn_lcd::Framebuffer;
use c350_drivers::gsm_modem::GsmBand;
use c350_drivers::pmu::BatteryState;

pub struct SettingsAppState {
    pub cursor: usize,
    pub wallpaper: u8,
}

impl SettingsAppState {
    pub const fn new() -> Self {
        Self {
            cursor: 0,
            wallpaper: 0,
        }
    }

    pub fn render(
        &self,
        fb: &mut Framebuffer,
        pal: ThemePalette,
        cover: CoverTheme,
        band: GsmBand,
        battery: &BatteryState,
    ) {
        fb.draw_str(4, CONTENT_Y + 1, "C350 Settings", pal.accent, None);
        let cover_str = match cover {
            CoverTheme::Silver => "Cover: Silver",
            CoverTheme::Black => "Cover: Black",
        };
        fb.draw_str(4, CONTENT_Y + 1 + LINE_H, cover_str, pal.fg, None);
        fb.draw_str(4, CONTENT_Y + 1 + 2 * LINE_H, band.label(), pal.fg, None);
        let wp_str = match self.wallpaper {
            0 => "WP: Moto Ring",
            1 => "WP: Horizon",
            _ => "WP: Grid",
        };
        fb.draw_str(4, CONTENT_Y + 1 + 3 * LINE_H, wp_str, pal.fg, None);
        let bat_str = if battery.charging {
            "Bat: Charging"
        } else {
            "#:Lock </>:Band"
        };
        fb.draw_str(4, CONTENT_Y + 1 + 4 * LINE_H, bat_str, pal.fg, None);
    }
}
