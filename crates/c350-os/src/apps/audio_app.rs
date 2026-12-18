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
    pub composer_notes: [Note; 8],
    pub composer_len: usize,
}

impl AudioAppState {
    pub const fn new() -> Self {
        Self {
            profile: SoundProfile::Loud,
            selected_melody: 0,
            composer_notes: [Note {
                freq_hz: 523,
                duration_ms: 150,
                volume: 6,
            }; 8],
            composer_len: 4,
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
        let melody = if self.selected_melody == 0 {
            MELODY_HELLO_MOTO
        } else {
            MELODY_CLASSIC_RING
        };
        for (ch, &note) in melody.iter().take(16).enumerate() {
            synth.play_note(ch, note);
        }
    }

    pub fn render(&self, fb: &mut Framebuffer, pal: ThemePalette) {
        fb.draw_str(4, CONTENT_Y + 1, "16ch Poly Audio", pal.accent, None);
        fb.draw_str(4, CONTENT_Y + 1 + LINE_H, "Profile:", pal.fg, None);
        fb.draw_str(4, CONTENT_Y + 1 + 2 * LINE_H, self.profile.label(), pal.highlight_bg, None);
        let ring = if self.selected_melody == 0 {
            "Ring: Hello Moto"
        } else {
            "Ring: Classic"
        };
        fb.draw_str(4, CONTENT_Y + 1 + 3 * LINE_H, ring, pal.fg, None);
    }
}
