use crate::ui::{ThemePalette, CONTENT_Y, LINE_H};
use c350_drivers::cstn_lcd::{Framebuffer, Rgb444};
use c350_drivers::keypad::Key;
use c350_drivers::specs::DISPLAY_WIDTH;

/// Built-in Motorola C350 games: MotoGP, AstroSmash, Snood21.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GameKind {
    Menu,
    MotoGp,
    AstroSmash,
    Snood21,
}

pub struct GamesAppState {
    pub active: GameKind,
    pub menu_cursor: usize,
    // MotoGP
    pub bike_lane: i32,
    pub obstacle_y: i32,
    pub obstacle_lane: i32,
    pub gp_score: u16,
    // AstroSmash
    pub ship_x: i32,
    pub rock_x: i32,
    pub rock_y: i32,
    pub laser_y: Option<i32>,
    pub astro_score: u16,
    // Snood21
    pub snood_total: u8,
    pub snood_cards: u8,
    pub snood_done: bool,
}

impl GamesAppState {
    pub const fn new() -> Self {
        Self {
            active: GameKind::Menu,
            menu_cursor: 0,
            bike_lane: 1,
            obstacle_y: 12,
            obstacle_lane: 0,
            gp_score: 0,
            ship_x: 44,
            rock_x: 44,
            rock_y: 12,
            laser_y: None,
            astro_score: 0,
            snood_total: 0,
            snood_cards: 0,
            snood_done: false,
        }
    }

    pub fn on_key(&mut self, key: Key) {
        match self.active {
            GameKind::Menu => match key {
                Key::Up => self.menu_cursor = self.menu_cursor.saturating_sub(1),
                Key::Down => self.menu_cursor = (self.menu_cursor + 1).min(2),
                Key::Select | Key::SoftLeft => {
                    self.active = match self.menu_cursor {
                        0 => GameKind::MotoGp,
                        1 => GameKind::AstroSmash,
                        _ => GameKind::Snood21,
                    };
                }
                _ => {}
            },
            GameKind::MotoGp => match key {
                Key::Left | Key::Num4 => self.bike_lane = (self.bike_lane - 1).max(0),
                Key::Right | Key::Num6 => self.bike_lane = (self.bike_lane + 1).min(2),
                Key::SoftRight => self.active = GameKind::Menu,
                _ => {}
            },
            GameKind::AstroSmash => match key {
                Key::Left | Key::Num4 => self.ship_x = (self.ship_x - 6).max(6),
                Key::Right | Key::Num6 => self.ship_x = (self.ship_x + 6).min(86),
                Key::Select | Key::Num5 => {
                    if self.laser_y.is_none() {
                        self.laser_y = Some(46);
                    }
                }
                Key::SoftRight => self.active = GameKind::Menu,
                _ => {}
            },
            GameKind::Snood21 => match key {
                Key::Select | Key::Num5 => {
                    if !self.snood_done {
                        let card = 2 + ((self.snood_cards * 3 + self.snood_total) % 10);
                        self.snood_total = self.snood_total.saturating_add(card);
                        self.snood_cards += 1;
                        if self.snood_total >= 21 {
                            self.snood_done = true;
                        }
                    } else {
                        self.snood_total = 0;
                        self.snood_cards = 0;
                        self.snood_done = false;
                    }
                }
                Key::SoftRight => self.active = GameKind::Menu,
                _ => {}
            },
        }
    }

    pub fn tick(&mut self) {
        match self.active {
            GameKind::MotoGp => {
                self.obstacle_y += 2;
                if self.obstacle_y >= 52 {
                    if self.obstacle_lane == self.bike_lane {
                        self.gp_score = 0;
                    } else {
                        self.gp_score = self.gp_score.saturating_add(1);
                    }
                    self.obstacle_y = CONTENT_Y + 2;
                    self.obstacle_lane = ((self.gp_score as i32) + 1) % 3;
                }
            }
            GameKind::AstroSmash => {
                self.rock_y += 1;
                if let Some(ly) = self.laser_y {
                    if ly <= self.rock_y + 4 && (self.ship_x - self.rock_x).abs() <= 6 {
                        self.astro_score = self.astro_score.saturating_add(10);
                        self.rock_y = CONTENT_Y + 2;
                        self.rock_x = 12 + ((self.astro_score as i32 * 7) % 72);
                        self.laser_y = None;
                    } else if ly <= CONTENT_Y + 2 {
                        self.laser_y = None;
                    } else {
                        self.laser_y = Some(ly - 4);
                    }
                }
                if self.rock_y >= 50 {
                    self.rock_y = CONTENT_Y + 2;
                }
            }
            _ => {}
        }
    }

    pub fn render(&self, fb: &mut Framebuffer, pal: ThemePalette) {
        match self.active {
            GameKind::Menu => {
                fb.draw_str(4, CONTENT_Y + 1, "C350 Games", pal.accent, None);
                let items = ["1. MotoGP", "2. AstroSmash", "3. Snood21"];
                for (i, label) in items.iter().enumerate() {
                    let y = CONTENT_Y + 1 + ((i + 1) as i32) * LINE_H;
                    if i == self.menu_cursor {
                        fb.fill_rect(2, y - 1, 92, LINE_H, pal.highlight_bg);
                        fb.draw_str(4, y, label, pal.highlight_fg, None);
                    } else {
                        fb.draw_str(4, y, label, pal.fg, None);
                    }
                }
            }
            GameKind::MotoGp => {
                fb.fill_rect(0, CONTENT_Y, DISPLAY_WIDTH as i32, 45, Rgb444::DARK_GRAY);
                let lane_x = |lane: i32| 22 + lane * 24;
                fb.fill_rect(lane_x(self.obstacle_lane), self.obstacle_y, 8, 6, Rgb444::RED);
                fb.fill_rect(lane_x(self.bike_lane), 46, 8, 7, Rgb444::YELLOW);
            }
            GameKind::AstroSmash => {
                fb.fill_rect(0, CONTENT_Y, DISPLAY_WIDTH as i32, 45, Rgb444::BLACK);
                fb.fill_rect(self.rock_x, self.rock_y, 6, 6, Rgb444::ORANGE);
                if let Some(ly) = self.laser_y {
                    fb.draw_vline(self.ship_x + 3, ly, 4, Rgb444::CYAN);
                }
                fb.fill_rect(self.ship_x, 47, 7, 5, Rgb444::GREEN);
            }
            GameKind::Snood21 => {
                fb.draw_str(4, CONTENT_Y + 2, "Snood21", pal.accent, None);
                let status = if self.snood_total == 21 {
                    "21! YOU WIN"
                } else if self.snood_total > 21 {
                    "BUST! (>21)"
                } else {
                    "OK: Draw Card"
                };
                fb.draw_str(4, CONTENT_Y + 20, status, pal.fg, None);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn games_state_transitions() {
        let mut g = GamesAppState::new();
        g.on_key(Key::Select);
        assert_eq!(g.active, GameKind::MotoGp);
        g.on_key(Key::Left);
        assert_eq!(g.bike_lane, 0);
        g.on_key(Key::SoftRight);
        assert_eq!(g.active, GameKind::Menu);

        g.on_key(Key::Down);
        g.on_key(Key::Select);
        assert_eq!(g.active, GameKind::AstroSmash);
        g.on_key(Key::Select);
        assert!(g.laser_y.is_some());
        g.on_key(Key::SoftRight);

        g.on_key(Key::Down);
        g.on_key(Key::Select);
        assert_eq!(g.active, GameKind::Snood21);
        g.on_key(Key::Select);
        assert_eq!(g.snood_cards, 1);
    }
}
