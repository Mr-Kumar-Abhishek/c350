use crate::ui::{ThemePalette, CONTENT_Y, LINE_H};
use c350_drivers::audio::{Note, PolyphonicSynth, MELODY_CLASSIC_RING, MELODY_HELLO_MOTO};
use c350_drivers::cstn_lcd::Framebuffer;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SoundProfile {
    Loud,
    Soft,
    VibrateOnly,
    Silent,
}

impl SoundProfile {
    pub const fn label(self) -> &'static str {
        match self {
            SoundProfile::Loud => "Loud",
            SoundProfile::Soft => "Soft",
            SoundProfile::VibrateOnly => "Vibrate Only",
            SoundProfile::Silent => "Silent",
        }
    }
}

pub struct AudioAppState {
    pub profile: SoundProfile,
    pub selected_melody: usize,
    pub composing: bool,
    pub composer_notes: [Note; 8],
    pub composer_len: usize,
}

impl AudioAppState {
    pub const fn new() -> Self {
        Self {
            profile: SoundProfile::Loud,
            selected_melody: 0,
            composing: false,
            composer_notes: [Note {
                freq_hz: 523,
                duration_ms: 150,
                volume: 6,
            }; 8],
            composer_len: 4,
        }
    }

    pub fn next_melody(&mut self) {
        self.selected_melody = (self.selected_melody + 1) % 3;
    }

    pub fn push_composer_note(&mut self, digit: u8) {
        if self.composer_len >= self.composer_notes.len() {
            return;
        }
        let freq_hz = match digit {
            1 => 523,
            2 => 587,
            3 => 659,
            4 => 698,
            5 => 784,
            6 => 880,
            7 => 988,
            _ => 0,
        };
        self.composer_notes[self.composer_len] = Note {
            freq_hz,
            duration_ms: 150,
            volume: 6,
        };
        self.composer_len += 1;
    }

    pub fn pop_composer_note(&mut self) {
        if self.composer_len > 0 {
            self.composer_len -= 1;
        }
    }

    pub fn preview_selected(&self, synth: &mut PolyphonicSynth) {
        if self.profile == SoundProfile::Silent {
            synth.stop_all();
            synth.vibration_on = false;
            return;
        }
        if self.profile == SoundProfile::VibrateOnly {
            synth.stop_all();
            synth.vibration_on = true;
            return;
        }
        let melody: &[Note] = if self.composing || self.selected_melody == 2 {
            &self.composer_notes[..self.composer_len]
        } else if self.selected_melody == 0 {
            MELODY_HELLO_MOTO
        } else {
            MELODY_CLASSIC_RING
        };
        for (ch, &note) in melody.iter().take(16).enumerate() {
            synth.play_note(ch, note);
        }
    }

    pub fn render(&self, fb: &mut Framebuffer, pal: ThemePalette) {
        if self.composing {
            fb.draw_str(4, CONTENT_Y + 1, "Tone Composer", pal.accent, None);
            let mut cnt = [b'0' + (self.composer_len as u8), b'/', b'8', b' ', b'n', b'o', b't', b'e', b's'];
            if let Ok(s) = core::str::from_utf8(&mut cnt) {
                fb.draw_str(4, CONTENT_Y + 1 + LINE_H, s, pal.fg, None);
            }
            fb.draw_str(4, CONTENT_Y + 1 + 2 * LINE_H, "1-7:Note *:Del", pal.fg, None);
            fb.draw_str(4, CONTENT_Y + 1 + 3 * LINE_H, "#:Done OK:Play", pal.highlight_bg, None);
            return;
        }
        fb.draw_str(4, CONTENT_Y + 1, "16ch Poly Audio", pal.accent, None);
        fb.draw_str(4, CONTENT_Y + 1 + LINE_H, "Profile:", pal.fg, None);
        fb.draw_str(4, CONTENT_Y + 1 + 2 * LINE_H, self.profile.label(), pal.highlight_bg, None);
        let ring = match self.selected_melody {
            0 => "Ring: Hello Moto",
            1 => "Ring: Classic",
            _ => "Ring: My Tone",
        };
        fb.draw_str(4, CONTENT_Y + 1 + 3 * LINE_H, ring, pal.fg, None);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn composer_pushes_pops_and_previews_notes() {
        let mut app = AudioAppState::new();
        let mut synth = PolyphonicSynth::new();
        app.composing = true;
        app.pop_composer_note();
        assert_eq!(app.composer_len, 3);
        app.push_composer_note(7);
        assert_eq!(app.composer_len, 4);
        assert_eq!(app.composer_notes[3].freq_hz, 988);
        app.preview_selected(&mut synth);
        assert!(synth.channels[0].active);
    }
}
