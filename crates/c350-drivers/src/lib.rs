#![cfg_attr(not(test), no_std)]

pub mod audio;
pub mod cstn_lcd;
pub mod flash;
pub mod gsm_modem;
pub mod keypad;
pub mod pmu;
pub mod usb;

/// Motorola C350 Hardware & Feature Specifications (from mobosdata.com/phone/motorola-c350/)
pub mod specs {
    pub const DEVICE_NAME: &str = "Motorola C350";
    pub const MANUFACTURER: &str = "Motorola";
    pub const ANNOUNCED_YEAR: u16 = 2003;

    // Display: CSTN, 4,096 colors (12-bit), 96 x 65 px (5 text lines)
    pub const DISPLAY_WIDTH: usize = 96;
    pub const DISPLAY_HEIGHT: usize = 65;
    pub const COLOR_DEPTH_BITS: u8 = 12;
    pub const COLOR_COUNT: usize = 4096;
    pub const TEXT_LINES: usize = 5;

    // Memory & Storage: ~1 MB internal flash, NO memory card slot
    pub const INTERNAL_FLASH_BYTES: usize = 1_048_576;
    pub const FLASH_SECTOR_BYTES: usize = 4096;
    pub const FLASH_SECTOR_COUNT: usize = INTERNAL_FLASH_BYTES / FLASH_SECTOR_BYTES;
    pub const HAS_CARD_SLOT: bool = false;

    // Quotas
    pub const PHONEBOOK_CAPACITY: usize = 100;
    pub const CALL_LOG_DIALED: usize = 10;
    pub const CALL_LOG_RECEIVED: usize = 5;
    pub const CALL_LOG_MISSED: usize = 5;
    pub const VOICE_DIAL_CAPACITY: usize = 25;

    // Sound: 16-voice polyphonic, vibration, no loudspeaker, no 3.5mm jack
    pub const POLYPHONIC_VOICES: usize = 16;
    pub const HAS_LOUDSPEAKER: bool = false;
    pub const HAS_35MM_JACK: bool = false;

    // Connectivity: GSM 900/1800 (850/1900), GPRS Class 8, Mini-SIM, Mini-USB
    // No EDGE, Wi-Fi, Bluetooth, Infrared, GPS, FM Radio, Camera, Java
    pub const GPRS_CLASS: u8 = 8;
    pub const HAS_EDGE: bool = false;
    pub const HAS_WIFI: bool = false;
    pub const HAS_BLUETOOTH: bool = false;
    pub const HAS_INFRARED: bool = false;
    pub const HAS_GPS: bool = false;
    pub const HAS_RADIO: bool = false;
    pub const HAS_CAMERA: bool = false;
    pub const HAS_JAVA: bool = false;
    pub const HAS_MINI_USB: bool = true;

    // Battery: Removable Li-Ion 600 mAh, up to 190 h standby, up to 4 h talk
    pub const BATTERY_CAPACITY_MAH: u32 = 600;
    pub const STANDBY_HOURS_MAX: u32 = 190;
    pub const TALK_HOURS_MAX: u32 = 4;
}

/// Memory-mapped I/O peripheral base addresses for the C350 hardware target.
pub mod mmio_map {
    pub const LCD_BASE: usize = 0x4800_0000;
    pub const KEYPAD_BASE: usize = 0x4800_1000;
    pub const FLASH_BASE: usize = 0x4800_2000;
    pub const GSM_UART_BASE: usize = 0x4800_3000;
    pub const SIM_BASE: usize = 0x4800_4000;
    pub const AUDIO_BASE: usize = 0x4800_5000;
    pub const USB_BASE: usize = 0x4800_6000;
    pub const PMU_BASE: usize = 0x4800_7000;
    pub const TIMER_BASE: usize = 0x4800_8000;
}
