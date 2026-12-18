use crate::mmio_map;
use crate::specs::{DISPLAY_HEIGHT, DISPLAY_WIDTH};
use c350_arch::mmio::WriteOnly;

/// 12-bit CSTN color (0x0RGB, 4,096 distinct colors).
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rgb444(pub u16);

impl Rgb444 {
    pub const BLACK: Self = Self(0x000);
    pub const WHITE: Self = Self(0xFFF);
    pub const SILVER: Self = Self(0xCCC);
    pub const DARK_GRAY: Self = Self(0x444);
    pub const GRAY: Self = Self(0x888);
    pub const RED: Self = Self(0xF00);
    pub const GREEN: Self = Self(0x0C0);
    pub const BLUE: Self = Self(0x04F);
    pub const NAVY: Self = Self(0x027);
    pub const CYAN: Self = Self(0x0DF);
    pub const YELLOW: Self = Self(0xFE0);
    pub const ORANGE: Self = Self(0xF80);

    #[inline]
    pub const fn from_rgb4(r: u8, g: u8, b: u8) -> Self {
        Self((((r & 0x0F) as u16) << 8) | (((g & 0x0F) as u16) << 4) | ((b & 0x0F) as u16))
    }

    #[inline]
    pub const fn from_rgb888(r: u8, g: u8, b: u8) -> Self {
        Self::from_rgb4(r >> 4, g >> 4, b >> 4)
    }

    #[inline]
    pub const fn to_rgb888(self) -> (u8, u8, u8) {
        let r4 = ((self.0 >> 8) & 0x0F) as u8;
        let g4 = ((self.0 >> 4) & 0x0F) as u8;
        let b4 = (self.0 & 0x0F) as u8;
        ((r4 << 4) | r4, (g4 << 4) | g4, (b4 << 4) | b4)
    }

    #[inline]
    pub const fn raw(self) -> u16 {
        self.0 & 0x0FFF
    }
}

/// 96x65 12-bit CSTN framebuffer (6,240 pixels).
pub struct Framebuffer {
    pub pixels: [Rgb444; DISPLAY_WIDTH * DISPLAY_HEIGHT],
}

impl Framebuffer {
    pub const fn new() -> Self {
        Self {
            pixels: [Rgb444::BLACK; DISPLAY_WIDTH * DISPLAY_HEIGHT],
        }
    }

    pub fn fill(&mut self, color: Rgb444) {
        for p in &mut self.pixels {
            *p = color;
        }
    }

    #[inline]
    pub fn set_pixel(&mut self, x: i32, y: i32, color: Rgb444) {
        if x >= 0 && y >= 0 && (x as usize) < DISPLAY_WIDTH && (y as usize) < DISPLAY_HEIGHT {
            self.pixels[(y as usize) * DISPLAY_WIDTH + (x as usize)] = color;
        }
    }

    #[inline]
    pub fn get_pixel(&self, x: usize, y: usize) -> Rgb444 {
        if x < DISPLAY_WIDTH && y < DISPLAY_HEIGHT {
            self.pixels[y * DISPLAY_WIDTH + x]
        } else {
            Rgb444::BLACK
        }
    }

    pub fn draw_hline(&mut self, x: i32, y: i32, w: i32, color: Rgb444) {
        for dx in 0..w {
            self.set_pixel(x + dx, y, color);
        }
    }

    pub fn draw_vline(&mut self, x: i32, y: i32, h: i32, color: Rgb444) {
        for dy in 0..h {
            self.set_pixel(x, y + dy, color);
        }
    }

    pub fn fill_rect(&mut self, x: i32, y: i32, w: i32, h: i32, color: Rgb444) {
        for dy in 0..h {
            self.draw_hline(x, y + dy, w, color);
        }
    }

    pub fn draw_rect(&mut self, x: i32, y: i32, w: i32, h: i32, color: Rgb444) {
        if w <= 0 || h <= 0 {
            return;
        }
        self.draw_hline(x, y, w, color);
        self.draw_hline(x, y + h - 1, w, color);
        self.draw_vline(x, y, h, color);
        self.draw_vline(x + w - 1, y, h, color);
    }

    pub fn draw_char(&mut self, x: i32, y: i32, ch: u8, fg: Rgb444, bg: Option<Rgb444>) {
        let glyph = glyph_5x7(ch);
        for (col, &bits) in glyph.iter().enumerate() {
            for row in 0..7 {
                let on = (bits & (1 << row)) != 0;
                if on {
                    self.set_pixel(x + col as i32, y + row as i32, fg);
                } else if let Some(bg_col) = bg {
                    self.set_pixel(x + col as i32, y + row as i32, bg_col);
                }
            }
        }
        if let Some(bg_col) = bg {
            self.draw_vline(x + 5, y, 7, bg_col);
        }
    }

    pub fn draw_str(&mut self, mut x: i32, y: i32, text: &str, fg: Rgb444, bg: Option<Rgb444>) {
        for &b in text.as_bytes() {
            if x + 5 > DISPLAY_WIDTH as i32 {
                break;
            }
            self.draw_char(x, y, b, fg, bg);
            x += 6;
        }
    }
}

/// Hardware MMIO CSTN LCD controller + backlight PWM driver.
pub struct CstnLcdController {
    ctrl_reg: WriteOnly<u32>,
    backlight_reg: WriteOnly<u32>,
    vram_base: usize,
}

impl CstnLcdController {
    pub const fn new() -> Self {
        Self {
            ctrl_reg: WriteOnly::new(mmio_map::LCD_BASE),
            backlight_reg: WriteOnly::new(mmio_map::LCD_BASE + 4),
            vram_base: mmio_map::LCD_BASE + 0x100,
        }
    }

    pub unsafe fn init(&self) {
        // Power on 96x65 12-bit CSTN panel
        unsafe { self.ctrl_reg.write(0x01) };
        unsafe { self.set_backlight(true) };
    }

    pub unsafe fn set_backlight(&self, on: bool) {
        unsafe { self.backlight_reg.write(if on { 0xFF } else { 0x00 }) };
    }

    pub unsafe fn flush(&self, fb: &Framebuffer) {
        let vram = self.vram_base as *mut u16;
        for (i, px) in fb.pixels.iter().enumerate() {
            unsafe { core::ptr::write_volatile(vram.add(i), px.raw()) };
        }
    }
}

/// 5x7 column-major ASCII bitmap font (ASCII 32..=126).
pub fn glyph_5x7(ch: u8) -> [u8; 5] {
    let idx = if (32..=126).contains(&ch) {
        (ch - 32) as usize
    } else {
        (b'?' - 32) as usize
    };
    FONT_5X7[idx]
}

const FONT_5X7: [[u8; 5]; 95] = [
    [0x00, 0x00, 0x00, 0x00, 0x00], // ' '
    [0x00, 0x00, 0x5F, 0x00, 0x00], // '!'
    [0x00, 0x07, 0x00, 0x07, 0x00], // '"'
    [0x14, 0x7F, 0x14, 0x7F, 0x14], // '#'
    [0x24, 0x2A, 0x7F, 0x2A, 0x12], // '$'
    [0x23, 0x13, 0x08, 0x64, 0x62], // '%'
    [0x36, 0x49, 0x55, 0x22, 0x50], // '&'
    [0x00, 0x05, 0x03, 0x00, 0x00], // '\''
    [0x00, 0x1C, 0x22, 0x41, 0x00], // '('
    [0x00, 0x41, 0x22, 0x1C, 0x00], // ')'
    [0x14, 0x08, 0x3E, 0x08, 0x14], // '*'
    [0x08, 0x08, 0x3E, 0x08, 0x08], // '+'
    [0x00, 0x50, 0x30, 0x00, 0x00], // ','
    [0x08, 0x08, 0x08, 0x08, 0x08], // '-'
    [0x00, 0x60, 0x60, 0x00, 0x00], // '.'
    [0x20, 0x10, 0x08, 0x04, 0x02], // '/'
    [0x3E, 0x51, 0x49, 0x45, 0x3E], // '0'
    [0x00, 0x42, 0x7F, 0x40, 0x00], // '1'
    [0x42, 0x61, 0x51, 0x49, 0x46], // '2'
    [0x21, 0x41, 0x45, 0x4B, 0x31], // '3'
    [0x18, 0x14, 0x12, 0x7F, 0x10], // '4'
    [0x27, 0x45, 0x45, 0x45, 0x39], // '5'
    [0x3C, 0x4A, 0x49, 0x49, 0x30], // '6'
    [0x01, 0x71, 0x09, 0x05, 0x03], // '7'
    [0x36, 0x49, 0x49, 0x49, 0x36], // '8'
    [0x06, 0x49, 0x49, 0x29, 0x1E], // '9'
    [0x00, 0x36, 0x36, 0x00, 0x00], // ':'
    [0x00, 0x56, 0x36, 0x00, 0x00], // ';'
    [0x08, 0x14, 0x22, 0x41, 0x00], // '<'
    [0x14, 0x14, 0x14, 0x14, 0x14], // '='
    [0x00, 0x41, 0x22, 0x14, 0x08], // '>'
    [0x02, 0x01, 0x51, 0x09, 0x06], // '?'
    [0x32, 0x49, 0x79, 0x41, 0x3E], // '@'
    [0x7E, 0x11, 0x11, 0x11, 0x7E], // 'A'
    [0x7F, 0x49, 0x49, 0x49, 0x36], // 'B'
    [0x3E, 0x41, 0x41, 0x41, 0x22], // 'C'
    [0x7F, 0x41, 0x41, 0x22, 0x1C], // 'D'
    [0x7F, 0x49, 0x49, 0x49, 0x41], // 'E'
    [0x7F, 0x09, 0x09, 0x09, 0x01], // 'F'
    [0x3E, 0x41, 0x49, 0x49, 0x7A], // 'G'
    [0x7F, 0x08, 0x08, 0x08, 0x7F], // 'H'
    [0x00, 0x41, 0x7F, 0x41, 0x00], // 'I'
    [0x20, 0x40, 0x41, 0x3F, 0x01], // 'J'
    [0x7F, 0x08, 0x14, 0x22, 0x41], // 'K'
    [0x7F, 0x40, 0x40, 0x40, 0x40], // 'L'
    [0x7F, 0x02, 0x0C, 0x02, 0x7F], // 'M'
    [0x7F, 0x04, 0x08, 0x10, 0x7F], // 'N'
    [0x3E, 0x41, 0x41, 0x41, 0x3E], // 'O'
    [0x7F, 0x09, 0x09, 0x09, 0x06], // 'P'
    [0x3E, 0x41, 0x51, 0x21, 0x5E], // 'Q'
    [0x7F, 0x09, 0x19, 0x29, 0x46], // 'R'
    [0x46, 0x49, 0x49, 0x49, 0x31], // 'S'
    [0x01, 0x01, 0x7F, 0x01, 0x01], // 'T'
    [0x3F, 0x40, 0x40, 0x40, 0x3F], // 'U'
    [0x1F, 0x20, 0x40, 0x20, 0x1F], // 'V'
    [0x3F, 0x40, 0x38, 0x40, 0x3F], // 'W'
    [0x63, 0x14, 0x08, 0x14, 0x63], // 'X'
    [0x07, 0x08, 0x70, 0x08, 0x07], // 'Y'
    [0x61, 0x51, 0x49, 0x45, 0x43], // 'Z'
    [0x00, 0x7F, 0x41, 0x41, 0x00], // '['
    [0x02, 0x04, 0x08, 0x10, 0x20], // '\'
    [0x00, 0x41, 0x41, 0x7F, 0x00], // ']'
    [0x04, 0x02, 0x01, 0x02, 0x04], // '^'
    [0x40, 0x40, 0x40, 0x40, 0x40], // '_'
    [0x00, 0x01, 0x02, 0x04, 0x00], // '`'
    [0x20, 0x54, 0x54, 0x54, 0x78], // 'a'
    [0x7F, 0x48, 0x44, 0x44, 0x38], // 'b'
    [0x38, 0x44, 0x44, 0x44, 0x20], // 'c'
    [0x38, 0x44, 0x44, 0x48, 0x7F], // 'd'
    [0x38, 0x54, 0x54, 0x54, 0x18], // 'e'
    [0x08, 0x7E, 0x09, 0x01, 0x02], // 'f'
    [0x0C, 0x52, 0x52, 0x52, 0x3E], // 'g'
    [0x7F, 0x08, 0x04, 0x04, 0x78], // 'h'
    [0x00, 0x44, 0x7D, 0x40, 0x00], // 'i'
    [0x20, 0x40, 0x44, 0x3D, 0x00], // 'j'
    [0x7F, 0x10, 0x28, 0x44, 0x00], // 'k'
    [0x00, 0x41, 0x7F, 0x40, 0x00], // 'l'
    [0x7C, 0x04, 0x18, 0x04, 0x78], // 'm'
    [0x7C, 0x08, 0x04, 0x04, 0x78], // 'n'
    [0x38, 0x44, 0x44, 0x44, 0x38], // 'o'
    [0x7C, 0x14, 0x14, 0x14, 0x08], // 'p'
    [0x08, 0x14, 0x14, 0x18, 0x7C], // 'q'
    [0x7C, 0x08, 0x04, 0x04, 0x08], // 'r'
    [0x48, 0x54, 0x54, 0x54, 0x20], // 's'
    [0x04, 0x3F, 0x44, 0x40, 0x20], // 't'
    [0x3C, 0x40, 0x40, 0x20, 0x7C], // 'u'
    [0x1C, 0x20, 0x40, 0x20, 0x1C], // 'v'
    [0x3C, 0x40, 0x30, 0x40, 0x3C], // 'w'
    [0x44, 0x28, 0x10, 0x28, 0x44], // 'x'
    [0x0C, 0x50, 0x50, 0x50, 0x3C], // 'y'
    [0x44, 0x64, 0x54, 0x4C, 0x44], // 'z'
    [0x00, 0x08, 0x36, 0x41, 0x00], // '{'
    [0x00, 0x00, 0x7F, 0x00, 0x00], // '|'
    [0x00, 0x41, 0x36, 0x08, 0x00], // '}'
    [0x10, 0x08, 0x08, 0x10, 0x08], // '~'
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rgb444_roundtrip_all_4096_colors() {
        for raw in 0..4096u16 {
            let c = Rgb444(raw);
            let (r, g, b) = c.to_rgb888();
            assert_eq!(Rgb444::from_rgb888(r, g, b), c);
        }
    }

    #[test]
    fn framebuffer_96x65_bounds_and_text() {
        let mut fb = Framebuffer::new();
        assert_eq!(fb.pixels.len(), 96 * 65);
        fb.draw_str(0, 0, "C350", Rgb444::WHITE, Some(Rgb444::NAVY));
        // Pixel out of bounds should not panic
        fb.set_pixel(96, 65, Rgb444::RED);
        fb.set_pixel(-1, -1, Rgb444::RED);
        assert_eq!(fb.get_pixel(0, 0), Rgb444::NAVY);
    }
}
