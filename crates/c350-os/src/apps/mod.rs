pub mod audio_app;
pub mod games;
pub mod idle;
pub mod messaging;
pub mod organizer;
pub mod phone;
pub mod phonebook;
pub mod settings;
pub mod wap;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AppId {
    Idle,
    MainMenu,
    Phone,
    Phonebook,
    Messaging,
    Wap,
    Organizer,
    Audio,
    Settings,
    Games,
}

pub const MENU_ITEMS: &[(&str, AppId)] = &[
    ("Phonebook", AppId::Phonebook),
    ("Messages", AppId::Messaging),
    ("Recent Calls", AppId::Phone),
    ("WAP 1.2.1", AppId::Wap),
    ("Games", AppId::Games),
    ("Audio", AppId::Audio),
    ("Organizer", AppId::Organizer),
    ("Settings", AppId::Settings),
];
