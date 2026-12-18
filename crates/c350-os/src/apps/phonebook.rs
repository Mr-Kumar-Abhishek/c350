use crate::ui::{ThemePalette, CONTENT_Y, LINE_H};
use c350_drivers::cstn_lcd::Framebuffer;
use c350_kernel::p2kfs::{Contact, P2kFs};

pub struct PhonebookAppState {
    pub cursor: usize,
    pub scroll: usize,
}

impl PhonebookAppState {
    pub const fn new() -> Self {
        Self {
            cursor: 0,
            scroll: 0,
        }
    }

    pub fn move_up(&mut self) {
        if self.cursor > 0 {
            self.cursor -= 1;
            if self.cursor < self.scroll {
                self.scroll = self.cursor;
            }
        }
    }

    pub fn move_down(&mut self, count: usize) {
        if self.cursor + 1 < count {
            self.cursor += 1;
            if self.cursor >= self.scroll + 4 {
                self.scroll = self.cursor - 3;
            }
        }
    }

    pub fn selected_contact<'a>(&self, fs: &'a P2kFs) -> Option<&'a Contact> {
        fs.contacts.iter().filter(|c| c.used).nth(self.cursor)
    }

    pub fn render(&self, fb: &mut Framebuffer, pal: ThemePalette, fs: &P2kFs) {
        fb.draw_str(4, CONTENT_Y + 1, "Phonebook (100)", pal.accent, None);
        let mut shown = 0usize;
        let mut active_idx = 0usize;
        for c in &fs.contacts {
            if !c.used {
                continue;
            }
            if active_idx >= self.scroll && shown < 4 {
                let y = CONTENT_Y + 1 + ((shown + 1) as i32) * LINE_H;
                let selected = active_idx == self.cursor;
                if selected {
                    fb.fill_rect(2, y - 1, 92, LINE_H, pal.highlight_bg);
                    fb.draw_str(4, y, c.name_str(), pal.highlight_fg, None);
                } else {
                    fb.draw_str(4, y, c.name_str(), pal.fg, None);
                }
                shown += 1;
            }
            active_idx += 1;
        }
        if active_idx == 0 {
            fb.draw_str(4, CONTENT_Y + 18, "(Empty)", pal.fg, None);
        }
    }
}
