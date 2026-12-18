use crate::mmio_map;
use crate::specs::{FLASH_SECTOR_BYTES, FLASH_SECTOR_COUNT, INTERNAL_FLASH_BYTES};
use c350_arch::mmio::ReadWrite;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FlashError {
    OutOfBounds,
    UnalignedSector,
    HardwareFault,
}

/// Abstract 1 MB internal NOR flash device (no removable card slot on C350).
pub trait FlashDevice {
    fn capacity_bytes(&self) -> usize {
        INTERNAL_FLASH_BYTES
    }
    fn sector_size(&self) -> usize {
        FLASH_SECTOR_BYTES
    }
    fn read(&self, offset: usize, buf: &mut [u8]) -> Result<(), FlashError>;
    fn erase_sector(&mut self, sector_index: usize) -> Result<(), FlashError>;
    fn program_page(&mut self, offset: usize, data: &[u8]) -> Result<(), FlashError>;
}

/// MMIO NOR Flash Controller driver for the C350's 1 MB internal flash.
pub struct NorFlashMmio {
    cmd_reg: ReadWrite<u32>,
    addr_reg: ReadWrite<u32>,
    data_reg: ReadWrite<u32>,
    status_reg: ReadWrite<u32>,
}

impl NorFlashMmio {
    pub const fn new() -> Self {
        Self {
            cmd_reg: ReadWrite::new(mmio_map::FLASH_BASE),
            addr_reg: ReadWrite::new(mmio_map::FLASH_BASE + 4),
            data_reg: ReadWrite::new(mmio_map::FLASH_BASE + 8),
            status_reg: ReadWrite::new(mmio_map::FLASH_BASE + 12),
        }
    }

    fn wait_ready(&self) -> Result<(), FlashError> {
        for _ in 0..100_000 {
            let st = unsafe { self.status_reg.read() };
            if (st & 0x02) != 0 {
                return Err(FlashError::HardwareFault);
            }
            if (st & 0x01) == 0 {
                return Ok(());
            }
        }
        Err(FlashError::HardwareFault)
    }
}

impl FlashDevice for NorFlashMmio {
    fn read(&self, offset: usize, buf: &mut [u8]) -> Result<(), FlashError> {
        if offset.saturating_add(buf.len()) > INTERNAL_FLASH_BYTES {
            return Err(FlashError::OutOfBounds);
        }
        for (i, b) in buf.iter_mut().enumerate() {
            unsafe {
                self.addr_reg.write((offset + i) as u32);
                self.cmd_reg.write(0x01); // READ
                *b = (self.data_reg.read() & 0xFF) as u8;
            }
        }
        Ok(())
    }

    fn erase_sector(&mut self, sector_index: usize) -> Result<(), FlashError> {
        if sector_index >= FLASH_SECTOR_COUNT {
            return Err(FlashError::OutOfBounds);
        }
        unsafe {
            self.addr_reg.write((sector_index * FLASH_SECTOR_BYTES) as u32);
            self.cmd_reg.write(0x02); // SECTOR ERASE
        }
        self.wait_ready()
    }

    fn program_page(&mut self, offset: usize, data: &[u8]) -> Result<(), FlashError> {
        if offset.saturating_add(data.len()) > INTERNAL_FLASH_BYTES {
            return Err(FlashError::OutOfBounds);
        }
        for (i, &b) in data.iter().enumerate() {
            unsafe {
                self.addr_reg.write((offset + i) as u32);
                self.data_reg.write(b as u32);
                self.cmd_reg.write(0x03); // BYTE PROGRAM
            }
            self.wait_ready()?;
        }
        Ok(())
    }
}

/// Fixed-size in-RAM NOR flash backing store for bare-metal scratch or unit tests.
pub struct RamFlash<const N: usize> {
    pub bytes: [u8; N],
}

impl<const N: usize> RamFlash<N> {
    pub const fn new() -> Self {
        Self { bytes: [0xFF; N] }
    }
}

impl<const N: usize> FlashDevice for RamFlash<N> {
    fn capacity_bytes(&self) -> usize {
        N
    }

    fn read(&self, offset: usize, buf: &mut [u8]) -> Result<(), FlashError> {
        if offset.saturating_add(buf.len()) > N {
            return Err(FlashError::OutOfBounds);
        }
        buf.copy_from_slice(&self.bytes[offset..offset + buf.len()]);
        Ok(())
    }

    fn erase_sector(&mut self, sector_index: usize) -> Result<(), FlashError> {
        let start = sector_index * FLASH_SECTOR_BYTES;
        if start + FLASH_SECTOR_BYTES > N {
            return Err(FlashError::OutOfBounds);
        }
        for b in &mut self.bytes[start..start + FLASH_SECTOR_BYTES] {
            *b = 0xFF;
        }
        Ok(())
    }

    fn program_page(&mut self, offset: usize, data: &[u8]) -> Result<(), FlashError> {
        if offset.saturating_add(data.len()) > N {
            return Err(FlashError::OutOfBounds);
        }
        // NOR flash programming clears bits (ANDs with existing 0xFF erased state)
        for (dst, &src) in self.bytes[offset..offset + data.len()]
            .iter_mut()
            .zip(data.iter())
        {
            *dst &= src;
        }
        Ok(())
    }
}
