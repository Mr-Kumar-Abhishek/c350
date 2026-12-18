#![cfg_attr(not(test), no_std)]

pub mod apps;
pub mod at;
pub mod itap;
pub mod ui;

use crate::apps::audio_app::{AudioAppState, SoundProfile};
use crate::apps::games::GamesAppState;
use crate::apps::idle::render_idle;
use crate::apps::messaging::MessagingAppState;
use crate::apps::organizer::{OrganizerState, OrganizerTool};
use crate::apps::phone::PhoneAppState;
use crate::apps::phonebook::PhonebookAppState;
use crate::apps::settings::SettingsAppState;
use crate::apps::wap::WapBrowserState;
use crate::apps::{AppId, MENU_ITEMS};
use crate::at::AtParser;
use crate::itap::ItapEngine;
use crate::ui::{draw_chrome, CoverTheme, StatusInfo, CONTENT_Y, LINE_H};

use c350_drivers::audio::PolyphonicSynth;
use c350_drivers::cstn_lcd::Framebuffer;
use c350_drivers::gsm_modem::{CallState, GprsState, GsmBand, GsmModem};
use c350_drivers::keypad::{Key, KeyAction};
use c350_drivers::pmu::BatteryState;
use c350_kernel::irq::{EventQueue, KernelEvent};
use c350_kernel::p2kfs::{CallRecord, Contact, P2kFs, SmsMessage};
use c350_kernel::task::{Priority, Scheduler};
use c350_kernel::timer::SysTimer;

/// Complete Motorola C350 Operating System state (zero heap allocation).
pub struct C350Os {
    pub fb: Framebuffer,
    pub scheduler: Scheduler,
    pub events: EventQueue<32>,
    pub timer: SysTimer,
    pub fs: P2kFs,
    pub modem: GsmModem,
    pub battery: BatteryState,
    pub synth: PolyphonicSynth,
    pub at: AtParser,
    pub itap: ItapEngine,
    pub cover: CoverTheme,
    pub active_app: AppId,
    pub menu_cursor: usize,
    pub menu_scroll: usize,
    pub tick_counter: u32,
    pub keypad_locked: bool,
    unlock_armed: bool,
    call_ms_accum: u32,
    pub phone: PhoneAppState,
    pub phonebook: PhonebookAppState,
    pub messaging: MessagingAppState,
    pub wap: WapBrowserState,
    pub organizer: OrganizerState,
    pub audio_app: AudioAppState,
    pub settings: SettingsAppState,
    pub games: GamesAppState,
}

impl C350Os {
    pub const fn new() -> Self {
        Self {
            fb: Framebuffer::new(),
            scheduler: Scheduler::new(),
            events: EventQueue::new(),
            timer: SysTimer::new(),
            fs: P2kFs::new(),
            modem: GsmModem::new(),
            battery: BatteryState::full(),
            synth: PolyphonicSynth::new(),
            at: AtParser::new(),
            itap: ItapEngine::new(),
            cover: CoverTheme::Silver,
            active_app: AppId::Idle,
            menu_cursor: 0,
            menu_scroll: 0,
            tick_counter: 0,
            keypad_locked: false,
            unlock_armed: false,
            call_ms_accum: 0,
            phone: PhoneAppState::new(),
            phonebook: PhonebookAppState::new(),
            messaging: MessagingAppState::new(),
            wap: WapBrowserState::new(),
            organizer: OrganizerState::new(),
            audio_app: AudioAppState::new(),
            settings: SettingsAppState::new(),
            games: GamesAppState::new(),
        }
    }

    pub fn boot(&mut self) {
        self.scheduler.spawn("modem_irq", Priority::Critical);
        self.scheduler.spawn("ui_shell", Priority::Normal);
        self.scheduler.spawn("pmu_mon", Priority::Background);

        // Seed initial ROM contacts & welcome EMS message if empty
        if self.fs.contact_count() == 0 {
            let _ = self.fs.add_contact(Contact::new("Voicemail", "121", 0));
            let _ = self.fs.add_contact(Contact::new("Emergency", "112", 0));
        }
        let _ = self.fs.add_message(SmsMessage::new(
            true,
            "Motorola",
            "Welcome to C350!",
            1,
            1,
        ));
        self.audio_app.preview_selected(&mut self.synth);
        self.render();
    }

    pub fn dispatch_event(&mut self, ev: KernelEvent) {
        match ev {
            KernelEvent::Key(ke) if ke.action == KeyAction::Press => {
                self.timer.notify_user_activity();
                self.handle_key(ke.key);
            }
            KernelEvent::Tick(dt_ms) => {
                self.tick_ms(dt_ms);
            }
            KernelEvent::IncomingCall => {
                self.modem.call_state = CallState::Ringing;
                self.audio_app.preview_selected(&mut self.synth);
                self.active_app = AppId::Phone;
            }
            KernelEvent::IncomingSms => {
                let _ = self.fs.add_message(SmsMessage::new(
                    true,
                    "5550199",
                    "Hello Moto!",
                    1,
                    0,
                ));
            }
            KernelEvent::AlarmFired => {
                self.audio_app.preview_selected(&mut self.synth);
            }
            _ => {}
        }
    }

    pub fn tick_ms(&mut self, dt_ms: u32) {
        self.tick_counter = self.tick_counter.saturating_add(1);
        self.scheduler.tick(dt_ms as u64);
        self.synth.tick_ms(dt_ms as u16);
        if self.timer.tick_ms(dt_ms) {
            let _ = self.events.push(KernelEvent::AlarmFired);
        }
        if self.organizer.tick_ms(dt_ms) {
            let _ = self.events.push(KernelEvent::AlarmFired);
        }
        let in_call = self.modem.call_state == CallState::Active;
        if in_call {
            self.call_ms_accum = self.call_ms_accum.saturating_add(dt_ms);
            while self.call_ms_accum >= 1000 {
                self.call_ms_accum -= 1000;
                self.phone.active_call_secs = self.phone.active_call_secs.saturating_add(1);
            }
        } else {
            self.call_ms_accum = 0;
        }
        let gprs_active = self.modem.gprs == GprsState::PdpActive;
        self.battery
            .tick_ms(dt_ms, in_call, self.timer.backlight_on, gprs_active);
        if self.active_app == AppId::Games {
            self.games.tick();
        }
    }

    fn handle_key(&mut self, key: Key) {
        if self.keypad_locked {
            match key {
                Key::Menu => self.unlock_armed = true,
                Key::Star if self.unlock_armed => {
                    self.keypad_locked = false;
                    self.unlock_armed = false;
                }
                _ => self.unlock_armed = false,
            }
            return;
        }

        if key == Key::EndPower {
            if self.modem.call_state != CallState::Idle {
                self.modem.call_state = CallState::Idle;
                self.fs
                    .push_dialed(CallRecord::new(self.phone.number_str(), self.phone.active_call_secs));
                self.phone.active_call_secs = 0;
            }
            self.active_app = AppId::Idle;
            return;
        }

        match self.active_app {
            AppId::Idle => match key {
                Key::Menu | Key::Select | Key::SoftLeft => self.active_app = AppId::MainMenu,
                Key::SoftRight => self.active_app = AppId::Phonebook,
                k if k.as_digit().is_some() => {
                    if let Some(d) = k.as_digit() {
                        self.phone.dial_len = 0;
                        self.phone.push_char(b'0' + d);
                        self.phone.tab = 0;
                        self.active_app = AppId::Phone;
                    }
                }
                Key::Call => {
                    self.phone.tab = 1;
                    self.active_app = AppId::Phone;
                }
                _ => {}
            },
            AppId::MainMenu => match key {
                Key::Up => {
                    if self.menu_cursor > 0 {
                        self.menu_cursor -= 1;
                        if self.menu_cursor < self.menu_scroll {
                            self.menu_scroll = self.menu_cursor;
                        }
                    }
                }
                Key::Down => {
                    if self.menu_cursor + 1 < MENU_ITEMS.len() {
                        self.menu_cursor += 1;
                        if self.menu_cursor >= self.menu_scroll + 4 {
                            self.menu_scroll = self.menu_cursor - 3;
                        }
                    }
                }
                Key::Select | Key::SoftLeft => {
                    self.active_app = MENU_ITEMS[self.menu_cursor].1;
                }
                Key::SoftRight => self.active_app = AppId::Idle,
                _ => {}
            },
            AppId::Phone => match key {
                k if k.as_digit().is_some() => {
                    if let Some(d) = k.as_digit() {
                        self.phone.push_char(b'0' + d);
                    }
                }
                Key::Call => {
                    if self.phone.dial_len > 0 {
                        self.modem.call_state = CallState::Active;
                    }
                }
                Key::Left | Key::Right => {
                    self.phone.tab = (self.phone.tab + 1) % 5;
                }
                Key::SoftRight => {
                    if self.phone.dial_len > 0 && self.phone.tab == 0 {
                        self.phone.backspace();
                    } else {
                        self.active_app = AppId::MainMenu;
                    }
                }
                _ => {}
            },
            AppId::Phonebook => match key {
                Key::Up => self.phonebook.move_up(),
                Key::Down => self.phonebook.move_down(self.fs.contact_count()),
                Key::Call => {
                    if let Some(c) = self.phonebook.selected_contact(&self.fs) {
                        let num = c.number;
                        let nlen = usize::from(c.number_len).min(self.phone.dial_buf.len());
                        self.phone.dial_buf[..nlen].copy_from_slice(&num[..nlen]);
                        self.phone.dial_len = nlen;
                        self.phone.tab = 0;
                        self.modem.call_state = CallState::Active;
                        self.active_app = AppId::Phone;
                    }
                }
                Key::SoftRight => self.active_app = AppId::MainMenu,
                _ => {}
            },
            AppId::Messaging => match key {
                Key::Up if !self.messaging.composing && !self.messaging.reading => {
                    self.messaging.move_up();
                }
                Key::Down if !self.messaging.composing && !self.messaging.reading => {
                    let count = self.fs.messages.iter().filter(|m| m.used).count();
                    self.messaging.move_down(count);
                }
                Key::SoftLeft => {
                    self.messaging.reading = false;
                    self.messaging.composing = !self.messaging.composing;
                }
                Key::SoftRight => {
                    if self.messaging.composing {
                        self.messaging.composing = false;
                    } else if self.messaging.reading {
                        self.messaging.reading = false;
                    } else {
                        self.active_app = AppId::MainMenu;
                    }
                }
                k if self.messaging.composing && matches!(k.as_digit(), Some(2..=9)) => {
                    if let Some(d) = k.as_digit() {
                        self.itap.push_digit(d);
                    }
                }
                Key::Select if self.messaging.composing => {
                    if let Some(w) = self.itap.current_candidate() {
                        self.messaging.append_word(w);
                        self.itap.clear_word();
                    }
                }
                Key::Select if !self.messaging.composing => {
                    self.messaging.reading = !self.messaging.reading;
                }
                Key::Star if self.messaging.composing => {
                    self.messaging.cycle_ems_icon();
                }
                Key::Hash | Key::Call if self.messaging.composing => {
                    if !self.messaging.draft_str().is_empty() || self.messaging.ems_icon != 0 {
                        let _ = self.fs.add_message(SmsMessage::new(
                            false,
                            "Outbox",
                            self.messaging.draft_str(),
                            self.messaging.ems_icon,
                            0,
                        ));
                        self.messaging.clear_draft();
                        self.messaging.composing = false;
                    }
                }
                _ => {}
            },
            AppId::Wap => match key {
                Key::Select | Key::SoftLeft => {
                    self.modem.gprs = GprsState::PdpActive;
                    self.wap.follow_link();
                }
                Key::SoftRight => {
                    self.modem.gprs = GprsState::AttachedClass8;
                    self.active_app = AppId::MainMenu;
                }
                _ => {}
            },
            AppId::Organizer => match key {
                Key::Left | Key::Right => {
                    self.organizer.tool = match self.organizer.tool {
                        OrganizerTool::ClockAlarm => OrganizerTool::Calendar,
                        OrganizerTool::Calendar => OrganizerTool::Calculator,
                        OrganizerTool::Calculator => OrganizerTool::Currency,
                        OrganizerTool::Currency => OrganizerTool::Stopwatch,
                        OrganizerTool::Stopwatch => OrganizerTool::Countdown,
                        OrganizerTool::Countdown => OrganizerTool::ClockAlarm,
                    };
                }
                Key::Select | Key::SoftLeft => match self.organizer.tool {
                    OrganizerTool::ClockAlarm => {
                        self.timer.alarm_enabled = !self.timer.alarm_enabled;
                    }
                    OrganizerTool::Stopwatch => self.organizer.toggle_stopwatch(),
                    OrganizerTool::Countdown => self.organizer.toggle_countdown(),
                    OrganizerTool::Calculator => self.organizer.cycle_calc_op(),
                    _ => {}
                },
                Key::Up => match self.organizer.tool {
                    OrganizerTool::Countdown => self.organizer.adjust_countdown_secs(5),
                    OrganizerTool::Currency => self.organizer.adjust_usd(10),
                    OrganizerTool::Calculator => self.organizer.calc_a += 1,
                    _ => {}
                },
                Key::Down => match self.organizer.tool {
                    OrganizerTool::Countdown => self.organizer.adjust_countdown_secs(-5),
                    OrganizerTool::Currency => self.organizer.adjust_usd(-10),
                    OrganizerTool::Calculator => self.organizer.calc_a -= 1,
                    _ => {}
                },
                Key::Star => {
                    if self.organizer.tool == OrganizerTool::Stopwatch {
                        self.organizer.lap_stopwatch();
                    }
                }
                Key::Hash => match self.organizer.tool {
                    OrganizerTool::Stopwatch => self.organizer.reset_stopwatch(),
                    OrganizerTool::Countdown => self.organizer.reset_countdown(),
                    _ => {}
                },
                Key::SoftRight => self.active_app = AppId::MainMenu,
                _ => {}
            },
            AppId::Audio => match key {
                Key::Hash => {
                    self.audio_app.composing = !self.audio_app.composing;
                }
                k if self.audio_app.composing && k.as_digit().is_some() => {
                    if let Some(d) = k.as_digit() {
                        self.audio_app.push_composer_note(d);
                    }
                }
                Key::Star if self.audio_app.composing => {
                    self.audio_app.pop_composer_note();
                }
                Key::Up | Key::Down => {
                    self.audio_app.profile = match self.audio_app.profile {
                        SoundProfile::Loud => SoundProfile::Soft,
                        SoundProfile::Soft => SoundProfile::VibrateOnly,
                        SoundProfile::VibrateOnly => SoundProfile::Silent,
                        SoundProfile::Silent => SoundProfile::Loud,
                    };
                }
                Key::Left | Key::Right => self.audio_app.next_melody(),
                Key::Select | Key::SoftLeft => self.audio_app.preview_selected(&mut self.synth),
                Key::SoftRight => {
                    self.audio_app.composing = false;
                    self.active_app = AppId::MainMenu;
                }
                _ => {}
            },
            AppId::Settings => match key {
                Key::Select | Key::SoftLeft => {
                    self.cover = match self.cover {
                        CoverTheme::Silver => CoverTheme::Black,
                        CoverTheme::Black => CoverTheme::Silver,
                    };
                }
                Key::Up | Key::Down => {
                    self.settings.wallpaper = (self.settings.wallpaper + 1) % 3;
                }
                Key::Left | Key::Right => {
                    self.modem.band = match self.modem.band {
                        GsmBand::Gsm900_1800 => GsmBand::Gsm850_1900,
                        GsmBand::Gsm850_1900 => GsmBand::Gsm900_1800,
                    };
                }
                Key::Hash => {
                    self.keypad_locked = true;
                    self.active_app = AppId::Idle;
                }
                Key::SoftRight => self.active_app = AppId::MainMenu,
                _ => {}
            },
            AppId::Games => {
                if key == Key::SoftRight && self.games.active == apps::games::GameKind::Menu {
                    self.active_app = AppId::MainMenu;
                } else {
                    self.games.on_key(key);
                }
            }
        }
    }

    pub fn render(&mut self) {
        let pal = self.cover.palette();
        let (left_key, right_key) = match self.active_app {
            AppId::Idle => ("Menu", "Names"),
            AppId::MainMenu => ("Select", "Back"),
            AppId::Messaging if !self.messaging.composing => ("New", "Back"),
            AppId::Settings => ("Theme", "Back"),
            _ => ("OK", "Back"),
        };
        draw_chrome(
            &mut self.fb,
            pal,
            StatusInfo {
                signal_bars: self.modem.signal_bars,
                gprs_attached: self.modem.gprs != GprsState::Detached,
                unread_sms: self.fs.unread_sms_count() > 0,
                vibrate_only: self.audio_app.profile == SoundProfile::VibrateOnly,
                battery_bars: self.battery.bars(),
            },
            left_key,
            right_key,
        );

        match self.active_app {
            AppId::Idle => render_idle(
                &mut self.fb,
                pal,
                self.timer.clock,
                self.modem.band,
                self.settings.wallpaper,
                self.timer.screensaver_active,
                self.tick_counter,
            ),
            AppId::MainMenu => {
                self.fb.draw_str(4, CONTENT_Y + 1, "Main Menu", pal.accent, None);
                for row in 0..4 {
                    let idx = self.menu_scroll + row;
                    if let Some((label, _)) = MENU_ITEMS.get(idx) {
                        let y = CONTENT_Y + 1 + ((row + 1) as i32) * LINE_H;
                        if idx == self.menu_cursor {
                            self.fb.fill_rect(2, y - 1, 92, LINE_H, pal.highlight_bg);
                            self.fb.draw_str(4, y, label, pal.highlight_fg, None);
                        } else {
                            self.fb.draw_str(4, y, label, pal.fg, None);
                        }
                    }
                }
            }
            AppId::Phone => self.phone.render(&mut self.fb, pal, self.modem.call_state, &self.fs),
            AppId::Phonebook => self.phonebook.render(&mut self.fb, pal, &self.fs),
            AppId::Messaging => {
                self.messaging
                    .render(&mut self.fb, pal, &self.fs, &self.itap)
            }
            AppId::Wap => self.wap.render(&mut self.fb, pal),
            AppId::Organizer => {
                self.organizer
                    .render(&mut self.fb, pal, self.timer.clock, self.timer.alarm_enabled)
            }
            AppId::Audio => self.audio_app.render(&mut self.fb, pal),
            AppId::Settings => {
                self.settings
                    .render(&mut self.fb, pal, self.cover, self.modem.band, &self.battery)
            }
            AppId::Games => self.games.render(&mut self.fb, pal),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use c350_drivers::keypad::KeyEvent;

    #[test]
    fn os_boot_menu_and_theme_switch() {
        let mut os = C350Os::new();
        os.boot();
        assert_eq!(os.active_app, AppId::Idle);
        assert_eq!(os.fs.contact_count(), 2);

        os.dispatch_event(KernelEvent::Key(KeyEvent {
            key: Key::Menu,
            action: KeyAction::Press,
        }));
        assert_eq!(os.active_app, AppId::MainMenu);

        // Navigate to Settings (index 7)
        for _ in 0..7 {
            os.dispatch_event(KernelEvent::Key(KeyEvent {
                key: Key::Down,
                action: KeyAction::Press,
            }));
        }
        os.dispatch_event(KernelEvent::Key(KeyEvent {
            key: Key::Select,
            action: KeyAction::Press,
        }));
        assert_eq!(os.active_app, AppId::Settings);
        assert_eq!(os.cover, CoverTheme::Silver);
        os.dispatch_event(KernelEvent::Key(KeyEvent {
            key: Key::Select,
            action: KeyAction::Press,
        }));
        assert_eq!(os.cover, CoverTheme::Black);
    }

    #[test]
    fn keypad_lock_band_switch_phonebook_call_and_countdown() {
        let mut os = C350Os::new();
        os.boot();

        // Phonebook direct call + active call timer
        os.dispatch_event(KernelEvent::Key(KeyEvent {
            key: Key::SoftRight,
            action: KeyAction::Press,
        }));
        assert_eq!(os.active_app, AppId::Phonebook);
        os.dispatch_event(KernelEvent::Key(KeyEvent {
            key: Key::Call,
            action: KeyAction::Press,
        }));
        assert_eq!(os.modem.call_state, CallState::Active);
        assert_eq!(os.phone.number_str(), "121");
        os.tick_ms(1000);
        assert_eq!(os.phone.active_call_secs, 1);
        os.dispatch_event(KernelEvent::Key(KeyEvent {
            key: Key::EndPower,
            action: KeyAction::Press,
        }));
        assert_eq!(os.active_app, AppId::Idle);

        // Settings band switch & keypad lock (Menu + * unlock)
        os.active_app = AppId::Settings;
        os.dispatch_event(KernelEvent::Key(KeyEvent {
            key: Key::Right,
            action: KeyAction::Press,
        }));
        assert_eq!(os.modem.band, GsmBand::Gsm850_1900);
        os.dispatch_event(KernelEvent::Key(KeyEvent {
            key: Key::Hash,
            action: KeyAction::Press,
        }));
        assert!(os.keypad_locked);
        assert_eq!(os.active_app, AppId::Idle);
        os.dispatch_event(KernelEvent::Key(KeyEvent {
            key: Key::Menu,
            action: KeyAction::Press,
        }));
        os.dispatch_event(KernelEvent::Key(KeyEvent {
            key: Key::Star,
            action: KeyAction::Press,
        }));
        assert!(!os.keypad_locked);

        // Organizer countdown fires AlarmFired event
        os.organizer.tool = OrganizerTool::Countdown;
        os.organizer.adjust_countdown_secs(-55);
        os.organizer.toggle_countdown();
        os.tick_ms(5000);
        assert_eq!(os.events.pop(), Some(KernelEvent::AlarmFired));
    }
}
