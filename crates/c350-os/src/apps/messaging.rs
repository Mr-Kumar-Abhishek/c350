use crate::itap::ItapEngine;
use crate::ui::{ThemePalette, CONTENT_Y, LINE_H};
use c350_drivers::cstn_lcd::Framebuffer;
use c350_kernel::p2kfs::{P2kFs, SMS_TEXT_MAX};

pub struct MessagingAppState {
    pub composing: bool,
    pub reading: bool,
    pub cursor: usize,
    pub draft: [u8; SMS_TEXT_MAX],
    pub draft_len: usize,
    pub ems_icon: u8,
}

impl MessagingAppState {
    pub const fn new() -> Self {
        Self {
            composing: false,
            reading: false,
            cursor: 0,
            draft: [0; SMS_TEXT_MAX],
            draft_len: 0,
            ems_icon: 1,
        }
    }

    pub fn clear_draft(&mut self) {
        self.draft_len = 0;
    }

    pub fn cycle_ems_icon(&mut self) {
        self.ems_icon = (self.ems_icon + 1) % 6;
    }

    pub const fn ems_label(icon: u8) -> &'static str {
        match icon {
            1 => "EMS:Smiley",
            2 => "EMS:Heart",
            3 => "EMS:Bell",
            4 => "EMS:Note",
            5 => "EMS:Star",
            _ => "EMS:None",
        }
    }

    pub fn move_up(&mut self) {
        if self.cursor > 0 {
            self.cursor -= 1;
        }
    }

    pub fn move_down(&mut self, count: usize) {
        if self.cursor + 1 < count {
            self.cursor += 1;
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
                fb.draw_str(4, CONTENT_Y + 23, cand, pal.highlight_bg, None);
            }
            fb.draw_str(4, CONTENT_Y + 33, Self::ems_label(self.ems_icon), pal.fg, None);
            return;
        }
        if self.reading {
            fb.draw_str(4, CONTENT_Y + 1, "Read Message", pal.accent, None);
            if let Some(m) = fs.messages.iter().filter(|m| m.used).nth(self.cursor) {
                fb.draw_str(4, CONTENT_Y + 1 + LINE_H, m.peer_str(), pal.highlight_bg, None);
                fb.draw_str(4, CONTENT_Y + 1 + 2 * LINE_H, m.body_str(), pal.fg, None);
                fb.draw_str(4, CONTENT_Y + 1 + 3 * LINE_H, Self::ems_label(m.ems_icon), pal.fg, None);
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ui::CoverTheme;
    use c350_kernel::p2kfs::SmsMessage;

    #[test]
    fn ems_icon_cycling_and_read_view_render() {
        let mut msg = MessagingAppState::new();
        msg.cycle_ems_icon();
        assert_eq!(MessagingAppState::ems_label(msg.ems_icon), "EMS:Heart");
        msg.append_word("hello");
        assert_eq!(msg.draft_str(), "hello ");
        msg.clear_draft();
        assert_eq!(msg.draft_len, 0);

        let mut fs = P2kFs::new();
        let _ = fs.add_message(SmsMessage::new(true, "Moto", "Hi!", 2, 0));
        msg.reading = true;
        let mut fb = Framebuffer::new();
        let itap = ItapEngine::new();
        msg.render(&mut fb, CoverTheme::Silver.palette(), &fs, &itap);
    }
}
