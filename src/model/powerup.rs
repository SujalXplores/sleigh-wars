#![allow(
    clippy::cast_possible_truncation,
    clippy::cast_possible_wrap,
    clippy::cast_precision_loss,
    clippy::cast_sign_loss
)]

use super::*;

const POWERUP_SIZE: u32 = 16;
const POWERUP_HITBOX: u32 = 20;
const FALL_SPEED: f32 = 0.5;

#[turbo::serialize]
#[derive(PartialEq)]
pub enum PowerUpType {
    Cookies,
    SantaHat,
    Present,
    Star,
    CandyStick,
}

impl PowerUpType {
    const fn sprite_name(&self) -> &'static str {
        match self {
            Self::Cookies => "cookie",
            Self::SantaHat => "santa_hat",
            Self::Present => "present",
            Self::Star => "star",
            Self::CandyStick => "candy_stick",
        }
    }

    const fn duration(&self) -> u32 {
        match self {
            Self::SantaHat => 1200,
            Self::CandyStick => 480,
            _ => 0,
        }
    }

    const fn glow_color(&self) -> u32 {
        match self {
            Self::Cookies => 0xffd70044,
            Self::SantaHat => 0xff000044,
            Self::Present => 0x00ff0044,
            Self::Star => 0xffff0044,
            Self::CandyStick => 0xff444444,
        }
    }

    fn random() -> Self {
        match random::u32() % 100 {
            0..=34 => Self::Cookies,
            35..=54 => Self::CandyStick,
            55..=74 => Self::SantaHat,
            75..=89 => Self::Present,
            _ => Self::Star,
        }
    }
}

#[turbo::serialize]
pub struct PowerUp {
    pub powerup_type: PowerUpType,
    pub hitbox: Bounds,
    x: f32,
    y: f32,
    spawn_tick: usize,
    pub destroyed: bool,
}

impl PowerUp {
    pub fn new(x: f32, y: f32) -> Self {
        Self {
            powerup_type: PowerUpType::random(),
            hitbox: Bounds::new(x - 4.0, y - 4.0, POWERUP_HITBOX, POWERUP_HITBOX),
            x,
            y,
            spawn_tick: turbo::time::tick(),
            destroyed: false,
        }
    }

    pub fn update(&mut self, player: &mut Player) {
        self.y += FALL_SPEED;

        let elapsed = (turbo::time::tick() - self.spawn_tick) as f32;
        let bob_offset = (elapsed * 0.1).sin() * 2.0;
        let display_x = self.x + bob_offset;

        self.hitbox = Bounds::new(
            display_x - 6.0,
            self.y - 6.0,
            POWERUP_HITBOX,
            POWERUP_HITBOX,
        );

        if self.hitbox.intersects(&player.hitbox) && player.hp > 0 {
            self.apply_effect(player);
            self.destroyed = true;
        }

        if self.y > screen().h() as f32 + 20.0 {
            self.destroyed = true;
        }
    }

    fn apply_effect(&self, player: &mut Player) {
        match self.powerup_type {
            PowerUpType::Cookies => {
                player.hp = (player.hp + 1).min(player.max_hp);
            }
            PowerUpType::SantaHat => {
                player.spread_shot_timer = PowerUpType::SantaHat.duration();
            }
            PowerUpType::Present => {
                player.bombs += 1;
            }
            PowerUpType::Star => {
                player.max_hp += 1;
                player.hp += 1;
            }
            PowerUpType::CandyStick => {
                player.speed_boost_timer = PowerUpType::CandyStick.duration();
            }
        }
    }

    pub fn draw(&self) {
        let elapsed = (turbo::time::tick() - self.spawn_tick) as f32;

        let bob_y = (elapsed * 0.15).sin() * 2.0;
        let bob_x = (elapsed * 0.1).sin() * 2.0;

        let draw_x = self.x + bob_x;
        let draw_y = self.y + bob_y;

        let glow_pulse = ((elapsed * 0.2).sin() * 0.3 + 0.7) as f32;
        let glow_size = (12.0 * glow_pulse) as u32;

        circ!(
            x = draw_x as i32 + 4,
            y = draw_y as i32 + 4,
            d = glow_size,
            color = self.powerup_type.glow_color()
        );

        sprite!(
            self.powerup_type.sprite_name(),
            x = draw_x,
            y = draw_y,
            w = POWERUP_SIZE,
            h = POWERUP_SIZE
        );

        let sparkle_offset = (elapsed * 0.3) as i32 % 8;
        rect!(
            x = draw_x as i32 + sparkle_offset,
            y = draw_y as i32 + (8 - sparkle_offset),
            w = 1,
            h = 1,
            color = 0xffffffaa
        );
    }
}
