use crate::mmio_map;
use c350_arch::mmio::{ReadOnly, WriteOnly};

/// Mini-USB controller driver for PC sync and AT commands.
pub struct MiniUsbController {
    tx_reg: WriteOnly<u32>,
    rx_reg: ReadOnly<u32>,
    status_reg: ReadOnly<u32>,
}

impl MiniUsbController {
    pub const fn new() -> Self {
        Self {
            tx_reg: WriteOnly::new(mmio_map::USB_BASE),
            rx_reg: ReadOnly::new(mmio_map::USB_BASE + 4),
            status_reg: ReadOnly::new(mmio_map::USB_BASE + 8),
        }
    }

    pub unsafe fn is_connected(&self) -> bool {
        (unsafe { self.status_reg.read() } & 0x02) != 0
    }

    pub unsafe fn read_byte(&self) -> Option<u8> {
        let st = unsafe { self.status_reg.read() };
        if (st & 0x01) != 0 {
            Some((unsafe { self.rx_reg.read() } & 0xFF) as u8)
        } else {
            None
        }
    }

    pub unsafe fn write_byte(&self, b: u8) {
        unsafe { self.tx_reg.write(b as u32) };
    }

    pub unsafe fn write_bytes(&self, bytes: &[u8]) {
        for &b in bytes {
            unsafe { self.write_byte(b) };
        }
    }
}
