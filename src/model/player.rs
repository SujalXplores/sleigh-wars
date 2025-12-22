#![allow(clippy::new_without_default)]
#![allow(
    clippy::cast_possible_truncation,
    clippy::cast_possible_wrap,
    clippy::cast_precision_loss,
    clippy::cast_sign_loss
)]

use super::*;

const BASE_SPEED: f32 = 2.0;
const BOOSTED_SPEED: f32 = 3.5;
const DECELERATION: f32 = 0.9;
const FIRE_RATE: u32 = 15;
const PROJECTILE_SPEED: f32 = 5.0;
const HIT_INVULNERABILITY: u32 = 20;

#[turbo::serialize]
pub struct Player {
    pub hitbox: Bounds,
    x: f32,
    y: f32,
    dx: f32,
    dy: f32,
    pub hp: u32,
    pub max_hp: u32,
    pub hit_timer: u32,
    shoot_timer: u32,
    pub score: u32,
    pub spread_shot_timer: u32,
    pub speed_boost_timer: u32,
    pub bombs: u32,
}

impl Player {
    pub fn new() -> Self {
        let x = ((screen().w() / 2) - 16) as f32;
        let y = (screen().h() - 48) as f32;
        Self {
            hitbox: Bounds::new(x + 4.0, y + 4.0, 24, 24),
            x,
            y,
            dx: 0.0,
            dy: 0.0,
            hp: 3,
            max_hp: 5,
            hit_timer: 0,
            shoot_timer: 0,
            score: 0,
            spread_shot_timer: 0,
            speed_boost_timer: 0,
            bombs: 0,
        }
    }

    pub fn update(&mut self, projectiles: &mut Vec<Projectile>) {
        if self.hp == 0 {
            self.hit_timer = self.hit_timer.saturating_sub(1);
            return;
        }

        self.decrement_timers();
        self.handle_movement();
        self.handle_shooting(projectiles);

        self.hit_timer = self.hit_timer.saturating_sub(1);
        if self.hit_timer == 0 {
            camera::remove_shake();
        }
    }

    fn decrement_timers(&mut self) {
        self.spread_shot_timer = self.spread_shot_timer.saturating_sub(1);
        self.speed_boost_timer = self.speed_boost_timer.saturating_sub(1);
    }

    fn handle_movement(&mut self) {
        self.dx *= DECELERATION;
        self.dy *= DECELERATION;

        let (x_input, y_input) = self.get_input();
        let magnitude = (x_input * x_input + y_input * y_input).sqrt();

        if x_input != 0.0 {
            self.dx = x_input / magnitude;
        }
        if y_input != 0.0 {
            self.dy = y_input / magnitude;
        }

        let speed = if self.speed_boost_timer > 0 {
            BOOSTED_SPEED
        } else {
            BASE_SPEED
        };
        self.x = (self.x + self.dx * speed).clamp(0.0, (screen().w() - self.hitbox.w() - 2) as f32);
        self.y = (self.y + self.dy * speed).clamp(0.0, (screen().h() - self.hitbox.h() - 2) as f32);
        self.hitbox = self.hitbox.position(self.x, self.y);
    }

    fn get_input(&self) -> (f32, f32) {
        let gp = gamepad::get(0);
        let mut x_input = 0.0;
        let mut y_input = 0.0;

        if gp.up.pressed() {
            y_input = -1.0;
        }
        if gp.down.pressed() {
            y_input = 1.0;
        }
        if gp.left.pressed() {
            x_input = -1.0;
        }
        if gp.right.pressed() {
            x_input = 1.0;
        }

        (x_input, y_input)
    }

    fn handle_shooting(&mut self, projectiles: &mut Vec<Projectile>) {
        // Spacebar to fire
        let kb = turbo::keyboard::get();
        if !kb.space().pressed() {
            return;
        }

        if self.shoot_timer > 0 {
            self.shoot_timer = self.shoot_timer.saturating_sub(1);
            return;
        }

        self.shoot_timer = FIRE_RATE;

        if self.spread_shot_timer > 0 {
            self.fire_spread_shot(projectiles);
        } else {
            self.fire_dual_shot(projectiles);
        }
    }

    fn fire_spread_shot(&self, projectiles: &mut Vec<Projectile>) {
        let angles = [-90.0, -110.0, -70.0];
        for angle in angles {
            projectiles.push(Projectile::new(
                self.x + 14.0,
                self.y - 8.0,
                PROJECTILE_SPEED,
                angle,
                ProjectileOwner::Player,
            ));
        }
    }

    fn fire_dual_shot(&self, projectiles: &mut Vec<Projectile>) {
        for i in 0..=1 {
            projectiles.push(Projectile::new(
                self.x + 4.0 + i as f32 * 24.0,
                self.y - 8.0,
                PROJECTILE_SPEED,
                -90.0,
                ProjectileOwner::Player,
            ));
        }
    }

    pub fn use_bomb(&mut self) -> bool {
        // B key for bomb
        let kb = turbo::keyboard::get();
        if self.bombs > 0 && kb.key_b().just_pressed() {
            self.bombs -= 1;
            camera::shake(8.0);
            true
        } else {
            false
        }
    }

    pub fn draw(&self) {
        if self.hp == 0 {
            return;
        }

        self.draw_boost_trail();
        sprite!("santa_sleigh", x = self.x, y = self.y, w = 40, h = 40);

        if self.hit_timer > 0 && self.hit_timer % 4 < 2 {
            circ!(
                x = self.x as i32 + 16,
                y = self.y as i32 + 16,
                d = 36,
                color = 0xffd70044,
                border_color = 0xffd700aa,
                border_size = 2
            );
        }
    }

    pub fn take_damage(&mut self, damage: u32) {
        self.hp = self.hp.saturating_sub(damage);
        camera::shake(5.0);
        self.hit_timer = HIT_INVULNERABILITY;
    }

    pub fn draw_hud(&self) {
        let hud_height = 14;
        let hud_padding = 3;

        rect!(
            x = 0,
            y = 0,
            w = screen().w(),
            h = hud_height,
            color = 0x000000cc
        );

        self.draw_hp_display(hud_padding);
        self.draw_bomb_count(hud_padding);
        self.draw_powerup_indicators(hud_padding);
        self.draw_score(hud_padding);
    }

    fn draw_hp_display(&self, padding: i32) {
        text!("HP:", x = padding, y = padding, color = 0xff6666ff);

        for i in 0..self.max_hp {
            let heart_x = padding + 20 + (i as i32 * 8);
            let color = if i < self.hp { 0xff0000ff } else { 0x333333ff };
            rect!(
                x = heart_x,
                y = padding,
                w = 6,
                h = 6,
                color = color,
                border_radius = 1
            );
        }
    }

    fn draw_bomb_count(&self, padding: i32) {
        let bomb_x = padding + 25 + (self.max_hp as i32 * 8) + 8;
        text!("B:", x = bomb_x, y = padding, color = 0x66ff66ff);
        let bomb_count = format!("{}", self.bombs);
        text!(
            &bomb_count,
            x = bomb_x + 14,
            y = padding,
            color = 0xffffffff
        );
    }

    fn draw_powerup_indicators(&self, padding: i32) {
        let mut powerup_x = padding + 25 + (self.max_hp as i32 * 8) + 36;

        if self.spread_shot_timer > 0 {
            let alpha = if self.spread_shot_timer < 120 && (self.spread_shot_timer / 10) % 2 == 0 {
                0x88
            } else {
                0xff
            };
            rect!(
                x = powerup_x,
                y = padding,
                w = 8,
                h = 8,
                color = 0xff000000 | alpha,
                border_radius = 1
            );
            text!("S", x = powerup_x + 2, y = padding + 1, color = 0xffffffff);
            powerup_x += 10;
        }

        if self.speed_boost_timer > 0 {
            let alpha = if self.speed_boost_timer < 120 && (self.speed_boost_timer / 10) % 2 == 0 {
                0x88
            } else {
                0xff
            };
            rect!(
                x = powerup_x,
                y = padding,
                w = 8,
                h = 8,
                color = 0x00aa0000 | alpha,
                border_radius = 1
            );
            text!("F", x = powerup_x + 2, y = padding + 1, color = 0xffffffff);
        }
    }

    fn draw_score(&self, padding: i32) {
        let score_text = format!("PTS: {:0>5}", self.score);
        let score_text_x = screen().w() as i32 - (score_text.chars().count() as i32 * 8) - padding;
        text!(
            &score_text,
            x = score_text_x,
            y = padding,
            font = "large",
            color = 0xffd700ff
        );
    }

    fn draw_boost_trail(&self) {
        if self.dx.abs() <= 0.1 && self.dy.abs() <= 0.1 {
            return;
        }

        let tick = turbo::time::tick() as i32;
        for i in 0..3 {
            let trail_x = self.x + 16.0 - (self.dx * (i as f32 + 1.0) * 4.0);
            let trail_y = self.y + 28.0 - (self.dy * (i as f32 + 1.0) * 2.0);
            let color = if (tick + i) % 2 == 0 {
                0xff0000aa
            } else {
                0x00ff00aa
            };
            let size = 3 - i as u32;
            rect!(
                x = trail_x as i32,
                y = trail_y as i32,
                w = size,
                h = size,
                color = color
            );
        }
    }
}
