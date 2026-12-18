use c350_drivers::flash::{FlashDevice, FlashError};
use c350_drivers::specs::{
    CALL_LOG_DIALED, CALL_LOG_MISSED, CALL_LOG_RECEIVED, FLASH_SECTOR_BYTES, PHONEBOOK_CAPACITY,
    VOICE_DIAL_CAPACITY,
};

pub const SMS_CAPACITY: usize = 16;
pub const SMS_TEXT_MAX: usize = 160;
pub const P2KFS_MAGIC: [u8; 4] = *b"C350";
pub const P2KFS_FLASH_OFFSET: usize = 512 * 1024; // Upper 512 KB of 1 MB internal flash

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FsError {
    Full,
    NotFound,
    InvalidData,
    Flash(FlashError),
}

impl From<FlashError> for FsError {
    fn from(e: FlashError) -> Self {
        Self::Flash(e)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Contact {
    pub used: bool,
    pub name: [u8; 16],
    pub name_len: u8,
    pub number: [u8; 16],
    pub number_len: u8,
    pub group: u8,
    pub voice_tag: Option<u8>,
}

impl Contact {
    pub const fn empty() -> Self {
        Self {
            used: false,
            name: [0; 16],
            name_len: 0,
            number: [0; 16],
            number_len: 0,
            group: 0,
            voice_tag: None,
        }
    }

    pub fn new(name_str: &str, num_str: &str, group: u8) -> Self {
        let mut c = Self::empty();
        c.used = true;
        let nb = name_str.as_bytes();
        let nlen = nb.len().min(16);
        c.name[..nlen].copy_from_slice(&nb[..nlen]);
        c.name_len = nlen as u8;

        let pb = num_str.as_bytes();
        let plen = pb.len().min(16);
        c.number[..plen].copy_from_slice(&pb[..plen]);
        c.number_len = plen as u8;
        c.group = group;
        c
    }

    pub fn name_str(&self) -> &str {
        core::str::from_utf8(&self.name[..self.name_len as usize]).unwrap_or("")
    }

    pub fn number_str(&self) -> &str {
        core::str::from_utf8(&self.number[..self.number_len as usize]).unwrap_or("")
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CallRecord {
    pub used: bool,
    pub number: [u8; 16],
    pub number_len: u8,
    pub duration_secs: u16,
}

impl CallRecord {
    pub const fn empty() -> Self {
        Self {
            used: false,
            number: [0; 16],
            number_len: 0,
            duration_secs: 0,
        }
    }

    pub fn new(num: &str, duration_secs: u16) -> Self {
        let mut r = Self::empty();
        r.used = true;
        let pb = num.as_bytes();
        let len = pb.len().min(16);
        r.number[..len].copy_from_slice(&pb[..len]);
        r.number_len = len as u8;
        r.duration_secs = duration_secs;
        r
    }

    pub fn number_str(&self) -> &str {
        core::str::from_utf8(&self.number[..self.number_len as usize]).unwrap_or("")
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct VoiceTag {
    pub used: bool,
    pub label: [u8; 12],
    pub label_len: u8,
    pub number: [u8; 16],
    pub number_len: u8,
}

impl VoiceTag {
    pub const fn empty() -> Self {
        Self {
            used: false,
            label: [0; 12],
            label_len: 0,
            number: [0; 16],
            number_len: 0,
        }
    }

    pub fn new(label_s: &str, num_s: &str) -> Self {
        let mut v = Self::empty();
        v.used = true;
        let lb = label_s.as_bytes();
        let llen = lb.len().min(12);
        v.label[..llen].copy_from_slice(&lb[..llen]);
        v.label_len = llen as u8;
        let nb = num_s.as_bytes();
        let nlen = nb.len().min(16);
        v.number[..nlen].copy_from_slice(&nb[..nlen]);
        v.number_len = nlen as u8;
        v
    }

    pub fn label_str(&self) -> &str {
        core::str::from_utf8(&self.label[..self.label_len as usize]).unwrap_or("")
    }

    pub fn number_str(&self) -> &str {
        core::str::from_utf8(&self.number[..self.number_len as usize]).unwrap_or("")
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SmsMessage {
    pub used: bool,
    pub inbox: bool,
    pub read: bool,
    pub peer: [u8; 16],
    pub peer_len: u8,
    pub body: [u8; SMS_TEXT_MAX],
    pub body_len: u8,
    /// EMS 5.0 optional 8x8 icon index (0 = none)
    pub ems_icon: u8,
    /// EMS 5.0 optional attached melody index (0 = none)
    pub ems_melody: u8,
}

impl SmsMessage {
    pub const fn empty() -> Self {
        Self {
            used: false,
            inbox: true,
            read: false,
            peer: [0; 16],
            peer_len: 0,
            body: [0; SMS_TEXT_MAX],
            body_len: 0,
            ems_icon: 0,
            ems_melody: 0,
        }
    }

    pub fn new(inbox: bool, peer_s: &str, body_s: &str, ems_icon: u8, ems_melody: u8) -> Self {
        let mut m = Self::empty();
        m.used = true;
        m.inbox = inbox;
        m.read = !inbox;
        let pb = peer_s.as_bytes();
        let plen = pb.len().min(16);
        m.peer[..plen].copy_from_slice(&pb[..plen]);
        m.peer_len = plen as u8;
        let bb = body_s.as_bytes();
        let blen = bb.len().min(SMS_TEXT_MAX);
        m.body[..blen].copy_from_slice(&bb[..blen]);
        m.body_len = blen as u8;
        m.ems_icon = ems_icon;
        m.ems_melody = ems_melody;
        m
    }

    pub fn peer_str(&self) -> &str {
        core::str::from_utf8(&self.peer[..self.peer_len as usize]).unwrap_or("")
    }

    pub fn body_str(&self) -> &str {
        core::str::from_utf8(&self.body[..self.body_len as usize]).unwrap_or("")
    }
}

/// Motorola C350 P2K Flash Filesystem enforcing exact hardware quotas.
pub struct P2kFs {
    pub contacts: [Contact; PHONEBOOK_CAPACITY],
    pub dialed: [CallRecord; CALL_LOG_DIALED],
    pub received: [CallRecord; CALL_LOG_RECEIVED],
    pub missed: [CallRecord; CALL_LOG_MISSED],
    pub voice_tags: [VoiceTag; VOICE_DIAL_CAPACITY],
    pub messages: [SmsMessage; SMS_CAPACITY],
}

impl P2kFs {
    pub const fn new() -> Self {
        Self {
            contacts: [Contact::empty(); PHONEBOOK_CAPACITY],
            dialed: [CallRecord::empty(); CALL_LOG_DIALED],
            received: [CallRecord::empty(); CALL_LOG_RECEIVED],
            missed: [CallRecord::empty(); CALL_LOG_MISSED],
            voice_tags: [VoiceTag::empty(); VOICE_DIAL_CAPACITY],
            messages: [SmsMessage::empty(); SMS_CAPACITY],
        }
    }

    pub fn add_contact(&mut self, contact: Contact) -> Result<usize, FsError> {
        for (i, slot) in self.contacts.iter_mut().enumerate() {
            if !slot.used {
                *slot = contact;
                return Ok(i);
            }
        }
        Err(FsError::Full)
    }

    pub fn delete_contact(&mut self, idx: usize) -> Result<(), FsError> {
        let slot = self.contacts.get_mut(idx).ok_or(FsError::NotFound)?;
        if !slot.used {
            return Err(FsError::NotFound);
        }
        *slot = Contact::empty();
        Ok(())
    }

    pub fn contact_count(&self) -> usize {
        self.contacts.iter().filter(|c| c.used).count()
    }

    pub fn push_dialed(&mut self, rec: CallRecord) {
        push_ring(&mut self.dialed, rec);
    }

    pub fn push_received(&mut self, rec: CallRecord) {
        push_ring(&mut self.received, rec);
    }

    pub fn push_missed(&mut self, rec: CallRecord) {
        push_ring(&mut self.missed, rec);
    }

    pub fn add_voice_tag(&mut self, tag: VoiceTag) -> Result<usize, FsError> {
        for (i, slot) in self.voice_tags.iter_mut().enumerate() {
            if !slot.used {
                *slot = tag;
                return Ok(i);
            }
        }
        Err(FsError::Full)
    }

    pub fn voice_tag_count(&self) -> usize {
        self.voice_tags.iter().filter(|v| v.used).count()
    }

    pub fn add_message(&mut self, msg: SmsMessage) -> Result<usize, FsError> {
        for (i, slot) in self.messages.iter_mut().enumerate() {
            if !slot.used {
                *slot = msg;
                return Ok(i);
            }
        }
        Err(FsError::Full)
    }

    pub fn unread_sms_count(&self) -> usize {
        self.messages
            .iter()
            .filter(|m| m.used && m.inbox && !m.read)
            .count()
    }

    /// Persist phonebook header & active contact index to internal NOR flash.
    pub fn save_to_flash<F: FlashDevice>(&self, flash: &mut F) -> Result<(), FsError> {
        let sector = P2KFS_FLASH_OFFSET / FLASH_SECTOR_BYTES;
        flash.erase_sector(sector)?;
        let count = self.contact_count() as u16;
        let mut header = [0u8; 8];
        header[0..4].copy_from_slice(&P2KFS_MAGIC);
        header[4..6].copy_from_slice(&count.to_le_bytes());
        let crc = crc32(&header[0..6]);
        header[6..8].copy_from_slice(&(crc as u16).to_le_bytes());
        flash.program_page(P2KFS_FLASH_OFFSET, &header)?;

        // Write active contacts sequentially (34 bytes each -> 3400 bytes max, fits in 1 sector)
        let mut off = P2KFS_FLASH_OFFSET + 8;
        for c in &self.contacts {
            if c.used {
                let mut rec = [0u8; 35];
                rec[0..16].copy_from_slice(&c.name);
                rec[16] = c.name_len;
                rec[17..33].copy_from_slice(&c.number);
                rec[33] = c.number_len;
                rec[34] = c.group;
                flash.program_page(off, &rec)?;
                off += 35;
            }
        }
        Ok(())
    }

    pub fn load_from_flash<F: FlashDevice>(&mut self, flash: &F) -> Result<usize, FsError> {
        let mut header = [0u8; 8];
        flash.read(P2KFS_FLASH_OFFSET, &mut header)?;
        if header[0..4] != P2KFS_MAGIC {
            return Err(FsError::InvalidData);
        }
        let expected_crc = crc32(&header[0..6]) as u16;
        let got_crc = u16::from_le_bytes([header[6], header[7]]);
        if expected_crc != got_crc {
            return Err(FsError::InvalidData);
        }
        let count = u16::from_le_bytes([header[4], header[5]]) as usize;
        if count > PHONEBOOK_CAPACITY {
            return Err(FsError::InvalidData);
        }
        self.contacts = [Contact::empty(); PHONEBOOK_CAPACITY];
        let mut off = P2KFS_FLASH_OFFSET + 8;
        for i in 0..count {
            let mut rec = [0u8; 35];
            flash.read(off, &mut rec)?;
            let mut c = Contact::empty();
            c.used = true;
            c.name.copy_from_slice(&rec[0..16]);
            c.name_len = rec[16].min(16);
            c.number.copy_from_slice(&rec[17..33]);
            c.number_len = rec[33].min(16);
            c.group = rec[34];
            self.contacts[i] = c;
            off += 35;
        }
        Ok(count)
    }
}

fn push_ring<const N: usize>(arr: &mut [CallRecord; N], rec: CallRecord) {
    if N == 0 {
        return;
    }
    for i in (1..N).rev() {
        arr[i] = arr[i - 1];
    }
    arr[0] = rec;
}

fn crc32(data: &[u8]) -> u32 {
    let mut crc = 0xFFFF_FFFFu32;
    for &b in data {
        crc ^= b as u32;
        for _ in 0..8 {
            let mask = (crc & 1).wrapping_neg();
            crc = (crc >> 1) ^ (0xEDB8_8320 & mask);
        }
    }
    !crc
}

#[cfg(test)]
mod tests {
    use super::*;
    use c350_drivers::flash::RamFlash;
    use c350_drivers::specs::INTERNAL_FLASH_BYTES;

    #[test]
    fn p2kfs_enforces_exact_c350_quotas() {
        let mut fs = P2kFs::new();
        for i in 0..100 {
            let c = Contact::new("User", "5550100", (i % 4) as u8);
            assert!(fs.add_contact(c).is_ok());
        }
        assert_eq!(fs.contact_count(), 100);
        // 101st contact must be rejected
        assert_eq!(
            fs.add_contact(Contact::new("Extra", "999", 0)),
            Err(FsError::Full)
        );

        for i in 0..15 {
            fs.push_dialed(CallRecord::new("1234", i));
            fs.push_received(CallRecord::new("5678", i));
            fs.push_missed(CallRecord::new("9012", 0));
        }
        assert_eq!(fs.dialed.len(), 10);
        assert_eq!(fs.received.len(), 5);
        assert_eq!(fs.missed.len(), 5);

        for _ in 0..25 {
            assert!(fs.add_voice_tag(VoiceTag::new("Home", "100")).is_ok());
        }
        assert_eq!(fs.voice_tag_count(), 25);
        assert_eq!(
            fs.add_voice_tag(VoiceTag::new("Over", "200")),
            Err(FsError::Full)
        );
    }

    #[test]
    fn p2kfs_flash_persistence_roundtrip() {
        static mut TEST_FLASH: RamFlash<INTERNAL_FLASH_BYTES> = RamFlash::new();
        let flash = unsafe { &mut *core::ptr::addr_of_mut!(TEST_FLASH) };
        let mut fs = P2kFs::new();
        fs.add_contact(Contact::new("Alice", "5551234", 1)).unwrap();
        fs.add_contact(Contact::new("Bob", "5559876", 2)).unwrap();
        fs.save_to_flash(flash).unwrap();

        let mut loaded = P2kFs::new();
        let n = loaded.load_from_flash(flash).unwrap();
        assert_eq!(n, 2);
        assert_eq!(loaded.contacts[0].name_str(), "Alice");
        assert_eq!(loaded.contacts[1].number_str(), "5559876");
    }
}
