use crate::ui::{ThemePalette, CONTENT_Y, LINE_H};
use c350_drivers::cstn_lcd::Framebuffer;

#[derive(Debug, Clone, Copy)]
pub struct WmlCard<'a> {
    pub title: &'a str,
    pub lines: [&'a str; 3],
    pub link_label: &'a str,
    pub next_card: usize,
}

pub const WAP_PORTAL: &[WmlCard<'static>] = &[
    WmlCard {
        title: "WAP 1.2.1 Home",
        lines: ["GPRS Class 8 OK", "1. Moto News", "2. Wallpapers"],
        link_label: "Go: Moto News",
        next_card: 1,
    },
    WmlCard {
        title: "Moto News",
        lines: ["C350 CSTN 4096c", "16-Voice Audio", "iTAP + EMS 5.0"],
        link_label: "Go: Wallpapers",
        next_card: 2,
    },
    WmlCard {
        title: "Downloads",
        lines: ["96x65 Wallpaper", "16ch Poly Tone", "Screensaver Pack"],
        link_label: "Back: Home",
        next_card: 0,
    },
];

/// Minimal WML `<card title="..."><p>...</p><a href="...">` parser for WAP 1.2.1.
pub fn parse_wml_card_title(wml: &str) -> Option<&str> {
    let key = "title=\"";
    let idx = wml.find(key)? + key.len();
    let rest = &wml[idx..];
    let end = rest.find('"')?;
    Some(&rest[..end])
}

pub struct WapBrowserState {
    pub card_idx: usize,
}

impl WapBrowserState {
    pub const fn new() -> Self {
        Self { card_idx: 0 }
    }

    pub fn follow_link(&mut self) {
        let card = &WAP_PORTAL[self.card_idx % WAP_PORTAL.len()];
        self.card_idx = card.next_card % WAP_PORTAL.len();
    }

    pub fn render(&self, fb: &mut Framebuffer, pal: ThemePalette) {
        let card = &WAP_PORTAL[self.card_idx % WAP_PORTAL.len()];
        fb.draw_str(4, CONTENT_Y + 1, card.title, pal.accent, None);
        for (i, line) in card.lines.iter().enumerate() {
            fb.draw_str(4, CONTENT_Y + 1 + ((i + 1) as i32) * LINE_H, line, pal.fg, None);
        }
        fb.fill_rect(2, CONTENT_Y + 36, 92, LINE_H, pal.highlight_bg);
        fb.draw_str(4, CONTENT_Y + 37, card.link_label, pal.highlight_fg, None);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wml_card_parser_and_navigation() {
        let sample = "<wml><card id=\"main\" title=\"C350 Portal\"><p>Hi</p></card></wml>";
        assert_eq!(parse_wml_card_title(sample), Some("C350 Portal"));

        let mut wap = WapBrowserState::new();
        assert_eq!(wap.card_idx, 0);
        wap.follow_link();
        assert_eq!(wap.card_idx, 1);
    }
}
