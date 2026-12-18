use crate::itap::ItapEngine;
use crate::ui::{ThemePalette, CONTENT_Y, LINE_H};
use c350_drivers::cstn_lcd::Framebuffer;
use c350_kernel::p2kfs::{P2kFs, SMS_TEXT_MAX};

pub struct MessagingAppState {
    pub composing: bool,
    pub cursor: usize,
    pub draft: [u8; SMS_TEXT_MAX],
    pub draft_len: usize,
    pub ems_icon: u8,
}

impl MessagingAppState {
    pub const fn new() -> Self {
        Self {
            composing: false,
            cursor: 0,
            draft: [0; SMS_TEXT_MAX],
            draft_len: 0,
            ems_icon: 1,
        }
    }

    pub fn append_word(&mut self, word: &str) {
        for &b in word.as_bytes() {
            if self.draft_len < self.draft.len() {
                self.draft[self.draft_len] = b;
                self.draft_len += 1;
            }
        }
        if self.draft_len < self.draft.len() {
            self.draft[self.draft_len] = b' ';
            self.draft_len += 1;
        }
    }

    pub fn draft_str(&self) -> &str {
        core::str::from_utf8(&self.draft[..self.draft_len]).unwrap_or("")
    }

    pub fn render(&self, fb: &mut Framebuffer, pal: ThemePalette, fs: &P2kFs, itap: &ItapEngine) {
        if self.composing {
            fb.draw_str(4, CONTENT_Y + 1, "SMS/EMS Compose", pal.accent, None);
            fb.draw_str(4, CONTENT_Y + 11, self.draft_str(), pal.fg, None);
            if let Some(cand) = itap.current_candidate() {
                fb.draw_str(4, CONTENT_Y + 32, cand, pal.highlight_bg, None);
            }
            return;
        }
        fb.draw_str(4, CONTENT_Y + 1, "SMS / EMS 5.0", pal.accent, None);
        let mut row = 0usize;
        for m in &fs.messages {
            if m.used && row < 4 {
                let y = CONTENT_Y + 1 + ((row + 1) as i32) * LINE_H;
                if row == self.cursor {
                    fb.fill_rect(2, y - 1, 92, LINE_H, pal.highlight_bg);
                    fb.draw_str(4, y, m.peer_str(), pal.highlight_fg, None);
                } else {
                    fb.draw_str(4, y, m.peer_str(), pal.fg, None);
                }
                row += 1;
            }
        }
        if row == 0 {
            fb.draw_str(4, CONTENT_Y + 18, "No Messages", pal.fg, None);
        }
    }
}
