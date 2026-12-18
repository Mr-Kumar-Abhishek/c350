use c350_drivers::gsm_modem::GsmModem;
use c350_drivers::pmu::BatteryState;

/// Mini-USB AT-command & P2K sync parser.
pub struct AtParser {
    line: [u8; 64],
    len: usize,
}

impl AtParser {
    pub const fn new() -> Self {
        Self {
            line: [0; 64],
            len: 0,
        }
    }

    /// Feed a byte from Mini-USB; returns a static response when CR/LF is received.
    pub fn feed_byte(
        &mut self,
        b: u8,
        modem: &GsmModem,
        battery: &BatteryState,
    ) -> Option<&'static str> {
        if b == b'\r' || b == b'\n' {
            if self.len == 0 {
                return None;
            }
            let cmd = core::str::from_utf8(&self.line[..self.len]).unwrap_or("");
            let resp = Self::eval(cmd, modem, battery);
            self.len = 0;
            return Some(resp);
        }
        if self.len < self.line.len() {
            self.line[self.len] = b.to_ascii_uppercase();
            self.len += 1;
        }
        None
    }

    pub fn eval(cmd: &str, modem: &GsmModem, battery: &BatteryState) -> &'static str {
        let c = cmd.trim();
        match c {
            "AT" => "\r\nOK\r\n",
            "ATI" => "\r\nMotorola C350 (Neptune P2K Rust OS)\r\nOK\r\n",
            "AT+CGMI" => "\r\nMotorola\r\nOK\r\n",
            "AT+CGMM" => "\r\nC350\r\nOK\r\n",
            "AT+CPBR=?" => "\r\n+CPBR: (1-100),16,16\r\nOK\r\n",
            "AT+CBC" => {
                if battery.percent() > 50 {
                    "\r\n+CBC: 0,100\r\nOK\r\n"
                } else {
                    "\r\n+CBC: 0,40\r\nOK\r\n"
                }
            }
            "AT+CSQ" => {
                if modem.csq_rssi() >= 18 {
                    "\r\n+CSQ: 24,0\r\nOK\r\n"
                } else {
                    "\r\n+CSQ: 12,0\r\nOK\r\n"
                }
            }
            "AT+CGCLASS?" => "\r\n+CGCLASS: \"B\" (GPRS Class 8)\r\nOK\r\n",
            _ => "\r\nERROR\r\n",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn at_commands_match_c350_specs() {
        let modem = GsmModem::new();
        let bat = BatteryState::full();
        assert_eq!(AtParser::eval("AT+CGMM", &modem, &bat), "\r\nC350\r\nOK\r\n");
        assert_eq!(
            AtParser::eval("AT+CPBR=?", &modem, &bat),
            "\r\n+CPBR: (1-100),16,16\r\nOK\r\n"
        );
    }
}
