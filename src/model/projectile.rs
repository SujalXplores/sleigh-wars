#![allow(clippy::ptr_arg)]
#![allow(
    clippy::cast_possible_truncation,
    clippy::cast_possible_wrap,
    clippy::cast_precision_loss,
    clippy::cast_sign_loss
)]

use super::*;

const CONFETTI_COLORS: [u32; 4] = [0xff0000ff, 0x00ff00ff, 0xffd700ff, 0xffffffff];

#[turbo::serialize]
#[derive(PartialEq)]
pub enum ProjectileOwner {
    Enemy,
    Player,
}

#[turbo::serialize]
#[derive(PartialEq)]
pub enum HitTarget {
    Player,
    Enemy,
}

#[turbo::serialize]
pub struct Projectile {
    pub hitbox: Bounds,
    x: f32,
    y: f32,
    pub velocity: f32,
    angle: f32,
    pub collided: bool,
    pub destroyed: bool,
    pub damage: u32,
    pub projectile_owner: ProjectileOwner,
    pub hit_target: Option<HitTarget>,
}

impl Projectile {
    pub fn new(
        x: f32,
        y: f32,
        velocity: f32,
        angle: f32,
        projectile_owner: ProjectileOwner,
    ) -> Self {
        Self {
            hitbox: Bounds::new(x, y, 16, 16),
            x,
            y,
            velocity,
            angle,
            destroyed: false,
            collided: false,
            damage: 1,
            projectile_owner,
            hit_target: None,
        }
    }

    pub fn update(
        &mut self,
        player: &mut Player,
        enemies: &mut Vec<Enemy>,
        powerups: &mut Vec<PowerUp>,
    ) {
        if self.collided {
            self.destroyed = true;
            return;
        }

        self.update_position();

        if self.is_out_of_bounds() {
            self.destroyed = true;
            return;
        }

        match self.projectile_owner {
            ProjectileOwner::Enemy => self.check_player_collision(player),
            ProjectileOwner::Player => self.check_enemy_collision(player, enemies, powerups),
        }

        self.hitbox = self.hitbox.position(self.x, self.y);
    }

    fn update_position(&mut self) {
        let radian_angle = self.angle.to_radians();
        self.x += self.velocity * radian_angle.cos();
        self.y += self.velocity * radian_angle.sin();
    }

    fn is_out_of_bounds(&self) -> bool {
        self.y < -(self.hitbox.h() as f32)
            || self.x < -(self.hitbox.w() as f32)
            || self.x > screen().w() as f32
            || self.y > screen().h() as f32
    }

    fn check_player_collision(&mut self, player: &mut Player) {
        if self.hitbox.intersects(&player.hitbox) && player.hp > 0 && player.hit_timer == 0 {
            player.take_damage(self.damage);
            self.hit_target = Some(HitTarget::Player);
            self.collided = true;
            self.destroyed = true;
        }
    }

    fn check_enemy_collision(
        &mut self,
        player: &mut Player,
        enemies: &mut Vec<Enemy>,
        powerups: &mut Vec<PowerUp>,
    ) {
        for enemy in enemies.iter_mut() {
            if self.hitbox.intersects(&enemy.hitbox) && !enemy.destroyed {
                enemy.take_damage(player, self.damage, powerups);
                self.hit_target = Some(HitTarget::Enemy);
                self.collided = true;
                self.destroyed = true;
                break;
            }
        }
    }

    pub fn draw(&self) {
        let tick = turbo::time::tick() as i32;

        if self.collided {
            self.draw_hit_effect(tick);
            return;
        }

        match self.projectile_owner {
            ProjectileOwner::Player => self.draw_player_projectile(tick),
            ProjectileOwner::Enemy => self.draw_enemy_projectile(tick),
        }
    }

    fn draw_hit_effect(&self, tick: i32) {
        let hit_sprite = match self.hit_target {
            Some(HitTarget::Player) => "projectile_player_hit",
            Some(HitTarget::Enemy) => "projectile_enemy_hit",
            None => "projectile_player_hit", // fallback, shouldn't happen
        };
        sprite!(hit_sprite, x = self.x, y = self.y);

        for i in 0..6 {
            let angle = (i as f32 * 60.0).to_radians();
            let dist = 4.0 + (tick % 8) as f32;
            let px = self.x + angle.cos() * dist;
            let py = self.y + angle.sin() * dist;
            rect!(
                x = px as i32,
                y = py as i32,
                w = 2,
                h = 2,
                color = CONFETTI_COLORS[i % 4]
            );
        }
    }

    fn draw_player_projectile(&self, tick: i32) {
        sprite!("projectile_player", x = self.x, y = self.y, w = 12, h = 12);

        if tick % 3 == 0 {
            let trail_color = if tick % 6 < 3 { 0xffffffaa } else { 0x88ccffaa };
            rect!(
                x = self.x as i32 + 2,
                y = self.y as i32 + 6,
                w = 2,
                h = 2,
                color = trail_color
            );
        }
    }

    fn draw_enemy_projectile(&self, tick: i32) {
        sprite!("projectile_enemy", x = self.x, y = self.y);

        let spark_color = if tick % 8 < 4 { 0xff4444cc } else { 0x44ff44cc };
        rect!(
            x = self.x as i32 + 6,
            y = self.y as i32 - 3,
            w = 3,
            h = 3,
            color = spark_color
        );

        if tick % 3 == 0 {
            let smoke_offset = (tick % 6) - 3;
            rect!(
                x = self.x as i32 + 5 + smoke_offset,
                y = self.y as i32 - 5,
                w = 4,
                h = 4,
                color = 0x33333366
            );
        }
    }
}
