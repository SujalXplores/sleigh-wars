#![allow(
    clippy::cast_possible_truncation,
    clippy::cast_possible_wrap,
    clippy::cast_precision_loss,
    clippy::cast_sign_loss
)]

use super::*;

const POWERUP_DROP_CHANCE: u32 = 20;

#[turbo::serialize]
pub enum EnemyType {
    GrinchAlien,
    EvilSnowman,
    CorruptedElf,
    MischievousPenguin,
}

impl EnemyType {
    const fn hp(&self) -> u32 {
        match self {
            Self::GrinchAlien => 4,
            Self::EvilSnowman => 6,
            Self::CorruptedElf => 3,
            Self::MischievousPenguin => 2,
        }
    }

    const fn points(&self) -> u32 {
        match self {
            Self::GrinchAlien => 15,
            Self::EvilSnowman => 25,
            Self::CorruptedElf => 20,
            Self::MischievousPenguin => 10,
        }
    }

    const fn shoot_chance(&self) -> u32 {
        match self {
            Self::GrinchAlien => 300,
            Self::EvilSnowman => 400,
            Self::CorruptedElf => 150,
            Self::MischievousPenguin => 250,
        }
    }

    const fn speed(&self) -> f32 {
        match self {
            Self::GrinchAlien => 0.6,
            Self::EvilSnowman => 0.8,
            Self::CorruptedElf => 0.4,
            Self::MischievousPenguin => 0.7,
        }
    }
}

#[turbo::serialize]
pub struct Enemy {
    enemy_type: EnemyType,
    pub hitbox: Bounds,
    x: f32,
    y: f32,
    start_x: f32,
    hit_timer: u32,
    pub destroyed: bool,
    pub hp: u32,
    spawn_tick: usize,
}

impl Enemy {
    pub fn new(enemy_type: EnemyType) -> Self {
        let x = (random::u32() % screen().w()).saturating_sub(32) as f32;
        let y = -32.0;
        let hp = enemy_type.hp();
        Self {
            enemy_type,
            hitbox: Bounds::new(x, y, 16, 16),
            x,
            y,
            start_x: x,
            hit_timer: 0,
            destroyed: false,
            hp,
            spawn_tick: turbo::time::tick(),
        }
    }

    pub fn update(&mut self, projectiles: &mut Vec<Projectile>, _powerups: &mut Vec<PowerUp>) {
        self.update_movement();
        self.try_shoot(projectiles);
        self.check_bounds();
        self.hitbox = self.hitbox.position(self.x, self.y);
        self.hit_timer = self.hit_timer.saturating_sub(1);
    }

    fn update_movement(&mut self) {
        let elapsed = (turbo::time::tick() - self.spawn_tick) as f32;
        let speed = self.enemy_type.speed();

        match self.enemy_type {
            EnemyType::GrinchAlien => {
                self.y += speed;
                self.x = self.start_x + (elapsed * 0.05).sin() * 30.0;
            }
            EnemyType::EvilSnowman => {
                self.y += speed;
                let zigzag = ((elapsed / 20.0) as i32 % 2) as f32;
                self.x += if zigzag == 0.0 { 1.0 } else { -1.0 };
                self.x = self.x.clamp(0.0, (screen().w() - 16) as f32);
            }
            EnemyType::CorruptedElf => {
                self.y += speed;
            }
            EnemyType::MischievousPenguin => {
                self.y += speed;
                if random::u32() % 30 == 0 {
                    self.x += (random::u32() % 10) as f32 - 5.0;
                    self.x = self.x.clamp(0.0, (screen().w() - 16) as f32);
                }
            }
        }
    }

    fn try_shoot(&self, projectiles: &mut Vec<Projectile>) {
        if random::u32() % self.enemy_type.shoot_chance() == 0 {
            projectiles.push(Projectile::new(
                self.x + (self.hitbox.w() as f32 * 0.5) - 3.0,
                self.y + self.hitbox.h() as f32,
                2.5,
                90.0,
                ProjectileOwner::Enemy,
            ));
        }
    }

    fn check_bounds(&mut self) {
        if self.y > (screen().h() + self.hitbox.h()) as f32 {
            self.destroyed = true;
        }
    }

    fn maybe_spawn_powerup(&self, powerups: &mut Vec<PowerUp>) {
        if random::u32() % 100 < POWERUP_DROP_CHANCE {
            powerups.push(PowerUp::new(self.x, self.y));
        }
    }

    pub fn draw(&self) {
        let tick = turbo::time::tick() as i32;

        match self.enemy_type {
            EnemyType::GrinchAlien => self.draw_grinch(tick),
            EnemyType::EvilSnowman => self.draw_snowman(tick),
            EnemyType::CorruptedElf => self.draw_elf(tick),
            EnemyType::MischievousPenguin => self.draw_penguin(tick),
        }

        if self.hit_timer > 0 && self.hit_timer % 4 < 2 {
            rect!(
                x = self.hitbox.x(),
                y = self.hitbox.y(),
                w = 16,
                h = 16,
                color = 0xffffff88
            );
        }
    }

    fn draw_grinch(&self, tick: i32) {
        sprite!("turret", x = self.hitbox.x(), y = self.hitbox.y());
        let glow = ((tick as f32 * 0.1).sin() * 15.0) as u32;
        rect!(
            x = self.hitbox.x() - 2,
            y = self.hitbox.y() - 2,
            w = 20,
            h = 20,
            color = 0x00ff0020 + (glow << 24),
            border_radius = 4
        );
    }

    fn draw_snowman(&self, tick: i32) {
        sprite!("snowman", x = self.hitbox.x(), y = self.hitbox.y());
        if tick % 8 < 4 {
            let spark_x = self.hitbox.x() + (tick % 12) - 2;
            let spark_y = self.hitbox.y() + ((tick / 3) % 10);
            rect!(x = spark_x, y = spark_y, w = 2, h = 2, color = 0x88ddffcc);
        }
    }

    fn draw_elf(&self, tick: i32) {
        sprite!("elf", x = self.hitbox.x(), y = self.hitbox.y());
        let pulse = ((tick as f32 * 0.15).sin() * 20.0) as u32;
        rect!(
            x = self.hitbox.x(),
            y = self.hitbox.y(),
            w = 16,
            h = 16,
            color = 0xff000015 + (pulse << 24)
        );
    }

    fn draw_penguin(&self, tick: i32) {
        let bounce = ((tick as f32 * 0.2).sin() * 2.0) as i32;
        sprite!("penguin", x = self.hitbox.x(), y = self.hitbox.y() + bounce);
        if tick % 10 < 5 {
            rect!(
                x = self.hitbox.x() + 12,
                y = self.hitbox.y() + bounce + 6,
                w = 4,
                h = 2,
                color = 0xff4444cc
            );
        }
    }

    pub fn take_damage(&mut self, player: &mut Player, damage: u32, powerups: &mut Vec<PowerUp>) {
        self.hp = self.hp.saturating_sub(damage);
        self.hit_timer = 15;
        if self.hp == 0 {
            self.destroyed = true;
            player.score += self.enemy_type.points();
            self.maybe_spawn_powerup(powerups);
        }
    }
}
