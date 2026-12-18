use crate::ui::{ThemePalette, CONTENT_Y, LINE_H};
use c350_drivers::cstn_lcd::Framebuffer;
use c350_drivers::gsm_modem::CallState;
use c350_kernel::p2kfs::P2kFs;

pub struct PhoneAppState {
    pub dial_buf: [u8; 16],
    pub dial_len: usize,
    pub tab: u8, // 0 = Dialer, 1 = Dialed(10), 2 = Received(5), 3 = Missed(5), 4 = VoiceDial(25)
    pub cursor: usize,
    pub active_call_secs: u16,
}

impl PhoneAppState {
    pub const fn new() -> Self {
        Self {
            dial_buf: [0; 16],
            dial_len: 0,
            tab: 0,
            cursor: 0,
            active_call_secs: 0,
        }
    }

    pub fn push_char(&mut self, ch: u8) {
        if self.dial_len < self.dial_buf.len() {
            self.dial_buf[self.dial_len] = ch;
            self.dial_len += 1;
        }
    }

    pub fn backspace(&mut self) {
        if self.dial_len > 0 {
            self.dial_len -= 1;
        }
    }

    pub fn number_str(&self) -> &str {
        core::str::from_utf8(&self.dial_buf[..self.dial_len]).unwrap_or("")
    }

    pub fn render(
        &self,
        fb: &mut Framebuffer,
        pal: ThemePalette,
        call_state: CallState,
        fs: &P2kFs,
    ) {
        if call_state == CallState::Active || call_state == CallState::Dialing {
            let title = if call_state == CallState::Dialing {
                "Calling..."
            } else {
                "In Call"
            };
            fb.draw_str(4, CONTENT_Y + 4, title, pal.accent, None);
            fb.draw_str(4, CONTENT_Y + 16, self.number_str(), pal.fg, None);
            return;
        }

        match self.tab {
            0 => {
                fb.draw_str(4, CONTENT_Y + 2, "Enter Number:", pal.accent, None);
                fb.draw_rect(3, CONTENT_Y + 14, 90, 14, pal.accent);
                fb.draw_str(6, CONTENT_Y + 17, self.number_str(), pal.fg, None);
            }
            1 => {
                fb.draw_str(4, CONTENT_Y + 2, "Dialed (10)", pal.accent, None);
                for i in 0..4 {
                    if let Some(rec) = fs.dialed.get(i) {
                        if rec.used {
                            fb.draw_str(
                                4,
                                CONTENT_Y + 2 + ((i + 1) as i32) * LINE_H,
                                rec.number_str(),
                                pal.fg,
                                None,
                            );
                        }
                    }
                }
            }
            2 => {
                fb.draw_str(4, CONTENT_Y + 2, "Received (5)", pal.accent, None);
                for i in 0..4 {
                    if let Some(rec) = fs.received.get(i) {
                        if rec.used {
                            fb.draw_str(
                                4,
                                CONTENT_Y + 2 + ((i + 1) as i32) * LINE_H,
                                rec.number_str(),
                                pal.fg,
                                None,
                            );
                        }
                    }
                }
            }
            3 => {
                fb.draw_str(4, CONTENT_Y + 2, "Missed (5)", pal.accent, None);
                for i in 0..4 {
                    if let Some(rec) = fs.missed.get(i) {
                        if rec.used {
                            fb.draw_str(
                                4,
                                CONTENT_Y + 2 + ((i + 1) as i32) * LINE_H,
                                rec.number_str(),
                                pal.fg,
                                None,
                            );
                        }
                    }
                }
            }
            _ => {
                fb.draw_str(4, CONTENT_Y + 2, "Voice Dial (25)", pal.accent, None);
                for i in 0..4 {
                    if let Some(tag) = fs.voice_tags.get(i) {
                        if tag.used {
                            fb.draw_str(
                                4,
                                CONTENT_Y + 2 + ((i + 1) as i32) * LINE_H,
                                tag.label_str(),
                                pal.fg,
                                None,
                            );
                        }
                    }
                }
            }
        }
    }
}
