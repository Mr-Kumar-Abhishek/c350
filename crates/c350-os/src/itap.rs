/// Motorola iTAP predictive text engine + multi-tap fallback.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InputMode {
    Itap,
    MultiTap,
    Numeric,
}

pub struct ItapEngine {
    pub mode: InputMode,
    digits: [u8; 16],
    len: usize,
    match_idx: usize,
    last_multitap_key: Option<u8>,
    multitap_cycle: usize,
}

impl ItapEngine {
    pub const fn new() -> Self {
        Self {
            mode: InputMode::Itap,
            digits: [0; 16],
            len: 0,
            match_idx: 0,
            last_multitap_key: None,
            multitap_cycle: 0,
        }
    }

    pub fn toggle_mode(&mut self) {
        self.mode = match self.mode {
            InputMode::Itap => InputMode::MultiTap,
            InputMode::MultiTap => InputMode::Numeric,
            InputMode::Numeric => InputMode::Itap,
        };
        self.clear_word();
    }

    pub fn clear_word(&mut self) {
        self.len = 0;
        self.match_idx = 0;
        self.last_multitap_key = None;
        self.multitap_cycle = 0;
    }

    pub fn push_digit(&mut self, digit: u8) -> Option<&'static str> {
        if !(2..=9).contains(&digit) {
            return None;
        }
        if self.len < self.digits.len() {
            self.digits[self.len] = digit;
            self.len += 1;
            self.match_idx = 0;
        }
        self.current_candidate()
    }

    pub fn backspace(&mut self) {
        if self.len > 0 {
            self.len -= 1;
            self.match_idx = 0;
        }
    }

    pub fn next_candidate(&mut self) -> Option<&'static str> {
        let total = self.candidate_count();
        if total == 0 {
            return None;
        }
        self.match_idx = (self.match_idx + 1) % total;
        self.current_candidate()
    }

    pub fn current_candidate(&self) -> Option<&'static str> {
        if self.len == 0 {
            return None;
        }
        let target = &self.digits[..self.len];
        let mut seen = 0usize;
        for &word in ITAP_DICT {
            if word.len() >= target.len() && matches_prefix(word, target) {
                if seen == self.match_idx {
                    return Some(word);
                }
                seen += 1;
            }
        }
        None
    }

    fn candidate_count(&self) -> usize {
        if self.len == 0 {
            return 0;
        }
        let target = &self.digits[..self.len];
        ITAP_DICT
            .iter()
            .filter(|w| w.len() >= target.len() && matches_prefix(w, target))
            .count()
    }

    pub fn multitap_char(&mut self, digit: u8) -> char {
        let table: &[u8] = match digit {
            1 => b".,?!1",
            2 => b"abc2",
            3 => b"def3",
            4 => b"ghi4",
            5 => b"jkl5",
            6 => b"mno6",
            7 => b"pqrs7",
            8 => b"tuv8",
            9 => b"wxyz9",
            _ => b" 0",
        };
        if self.last_multitap_key == Some(digit) {
            self.multitap_cycle = (self.multitap_cycle + 1) % table.len();
        } else {
            self.last_multitap_key = Some(digit);
            self.multitap_cycle = 0;
        }
        table[self.multitap_cycle] as char
    }
}

pub const fn char_to_t9_digit(ch: u8) -> u8 {
    match ch.to_ascii_lowercase() {
        b'a'..=b'c' => 2,
        b'd'..=b'f' => 3,
        b'g'..=b'i' => 4,
        b'j'..=b'l' => 5,
        b'm'..=b'o' => 6,
        b'p'..=b's' => 7,
        b't'..=b'v' => 8,
        b'w'..=b'z' => 9,
        _ => 0,
    }
}

fn matches_prefix(word: &str, digits: &[u8]) -> bool {
    for (b, &d) in word.as_bytes().iter().zip(digits.iter()) {
        if char_to_t9_digit(*b) != d {
            return false;
        }
    }
    true
}

const ITAP_DICT: &[&str] = &[
    "hello", "moto", "motorola", "call", "me", "now", "home", "work", "good", "morning",
    "night", "yes", "no", "ok", "thanks", "please", "see", "you", "soon", "love",
    "meet", "at", "the", "park", "cafe", "today", "tomorrow", "where", "are", "how",
    "fine", "great", "sorry", "late", "busy", "wait", "here", "there", "come", "go",
    "back", "time", "clock", "alarm", "game", "play", "ring", "tone", "sms", "wap",
    "text", "send", "help", "need", "want", "have", "will", "can", "not", "just",
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn itap_predicts_hello_and_moto() {
        let mut itap = ItapEngine::new();
        // "hello" => 4,3,5,5,6
        for &d in &[4, 3, 5, 5, 6] {
            itap.push_digit(d);
        }
        assert_eq!(itap.current_candidate(), Some("hello"));

        itap.clear_word();
        // "moto" => 6,6,8,6
        for &d in &[6, 6, 8, 6] {
            itap.push_digit(d);
        }
        assert_eq!(itap.current_candidate(), Some("moto"));
    }
}
