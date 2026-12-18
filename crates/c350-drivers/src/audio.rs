use crate::mmio_map;
use crate::specs::POLYPHONIC_VOICES;
use c350_arch::mmio::WriteOnly;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Note {
    pub freq_hz: u16,
    pub duration_ms: u16,
    pub volume: u8,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct VoiceChannel {
    pub active: bool,
    pub freq_hz: u16,
    pub remaining_ms: u16,
    pub volume: u8,
}

impl VoiceChannel {
    pub const fn empty() -> Self {
        Self {
            active: false,
            freq_hz: 0,
            remaining_ms: 0,
            volume: 0,
        }
    }
}

/// 16-voice polyphonic ringtone synthesizer + vibration motor driver.
/// Note: C350 has no loudspeaker and no 3.5mm jack.
pub struct PolyphonicSynth {
    pub channels: [VoiceChannel; POLYPHONIC_VOICES],
    pub vibration_on: bool,
    pub master_volume: u8,
    tone_reg_base: usize,
    vibe_reg: WriteOnly<u32>,
}

impl PolyphonicSynth {
    pub const fn new() -> Self {
        Self {
            channels: [VoiceChannel::empty(); POLYPHONIC_VOICES],
            vibration_on: false,
            master_volume: 5,
            tone_reg_base: mmio_map::AUDIO_BASE,
            vibe_reg: WriteOnly::new(mmio_map::AUDIO_BASE + 0x40),
        }
    }

    pub fn play_note(&mut self, channel: usize, note: Note) -> bool {
        if channel >= POLYPHONIC_VOICES {
            return false;
        }
        self.channels[channel] = VoiceChannel {
            active: note.freq_hz > 0 && note.duration_ms > 0,
            freq_hz: note.freq_hz,
            remaining_ms: note.duration_ms,
            volume: note.volume.min(self.master_volume),
        };
        true
    }

    pub fn stop_all(&mut self) {
        for ch in &mut self.channels {
            *ch = VoiceChannel::empty();
        }
    }

    pub fn active_voice_count(&self) -> usize {
        self.channels.iter().filter(|c| c.active).count()
    }

    pub fn tick_ms(&mut self, dt_ms: u16) {
        for ch in &mut self.channels {
            if ch.active {
                if ch.remaining_ms <= dt_ms {
                    *ch = VoiceChannel::empty();
                } else {
                    ch.remaining_ms -= dt_ms;
                }
            }
        }
    }

    pub unsafe fn flush_to_hardware(&self) {
        for (idx, ch) in self.channels.iter().enumerate() {
            let reg = WriteOnly::<u32>::new(self.tone_reg_base + idx * 4);
            let packed = if ch.active {
                ((ch.freq_hz as u32) << 16) | ((ch.volume as u32) << 8) | 0x01
            } else {
                0
            };
            unsafe { reg.write(packed) };
        }
        unsafe { self.vibe_reg.write(u32::from(self.vibration_on)) };
    }
}

pub const MELODY_HELLO_MOTO: &[Note] = &[
    Note { freq_hz: 523, duration_ms: 140, volume: 6 },
    Note { freq_hz: 659, duration_ms: 140, volume: 6 },
    Note { freq_hz: 784, duration_ms: 180, volume: 7 },
    Note { freq_hz: 1046, duration_ms: 280, volume: 7 },
];

pub const MELODY_CLASSIC_RING: &[Note] = &[
    Note { freq_hz: 880, duration_ms: 120, volume: 6 },
    Note { freq_hz: 988, duration_ms: 120, volume: 6 },
    Note { freq_hz: 880, duration_ms: 120, volume: 6 },
    Note { freq_hz: 784, duration_ms: 200, volume: 6 },
];
