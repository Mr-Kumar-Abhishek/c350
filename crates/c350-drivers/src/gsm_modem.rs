use crate::mmio_map;
use c350_arch::mmio::{ReadOnly, ReadWrite, WriteOnly};

/// Motorola C350 2G GSM Bands (no 3G, no EDGE, no Wi-Fi, no Bluetooth, no GPS).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GsmBand {
    Gsm900_1800,
    Gsm850_1900,
}

impl GsmBand {
    pub const fn label(self) -> &'static str {
        match self {
            GsmBand::Gsm900_1800 => "GSM 900/1800",
            GsmBand::Gsm850_1900 => "GSM 850/1900",
        }
    }
}

/// Mini-SIM ISO-7816 state.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SimState {
    Absent,
    PinLocked,
    Ready,
}

/// GPRS Class 8 packet bearer state.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GprsState {
    Detached,
    AttachedClass8,
    PdpActive,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CallState {
    Idle,
    Dialing,
    Ringing,
    Active,
    Ended,
}

/// Baseband UART/IPC + Mini-SIM controller driver.
pub struct GsmModem {
    uart_tx: WriteOnly<u32>,
    uart_rx: ReadOnly<u32>,
    uart_status: ReadOnly<u32>,
    sim_status: ReadOnly<u32>,
    band_ctrl: ReadWrite<u32>,
    pub band: GsmBand,
    pub sim: SimState,
    pub gprs: GprsState,
    pub call_state: CallState,
    pub signal_bars: u8,
}

impl GsmModem {
    pub const fn new() -> Self {
        Self {
            uart_tx: WriteOnly::new(mmio_map::GSM_UART_BASE),
            uart_rx: ReadOnly::new(mmio_map::GSM_UART_BASE + 4),
            uart_status: ReadOnly::new(mmio_map::GSM_UART_BASE + 8),
            sim_status: ReadOnly::new(mmio_map::SIM_BASE),
            band_ctrl: ReadWrite::new(mmio_map::GSM_UART_BASE + 12),
            band: GsmBand::Gsm900_1800,
            sim: SimState::Ready,
            gprs: GprsState::AttachedClass8,
            call_state: CallState::Idle,
            signal_bars: 4,
        }
    }

    pub unsafe fn init(&mut self, band: GsmBand) {
        self.band = band;
        let val = match band {
            GsmBand::Gsm900_1800 => 0x01,
            GsmBand::Gsm850_1900 => 0x02,
        };
        unsafe { self.band_ctrl.write(val) };
    }

    pub unsafe fn read_sim_hardware(&mut self) -> SimState {
        let st = unsafe { self.sim_status.read() } & 0x03;
        self.sim = match st {
            0 => SimState::Absent,
            1 => SimState::PinLocked,
            _ => SimState::Ready,
        };
        self.sim
    }

    pub unsafe fn send_baseband_byte(&self, byte: u8) {
        unsafe { self.uart_tx.write(byte as u32) };
    }

    pub unsafe fn recv_baseband_byte(&self) -> Option<u8> {
        let st = unsafe { self.uart_status.read() };
        if (st & 0x01) != 0 {
            Some((unsafe { self.uart_rx.read() } & 0xFF) as u8)
        } else {
            None
        }
    }

    /// RSSI in 3GPP TS 27.007 `AT+CSQ` scale (0..31).
    pub fn csq_rssi(&self) -> u8 {
        match self.signal_bars {
            0 => 0,
            1 => 6,
            2 => 12,
            3 => 18,
            4 => 24,
            _ => 30,
        }
    }
}
