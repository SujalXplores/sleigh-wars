use super::*;

#[turbo::serialize]
pub enum EnemyType {
    Snowman,
}

#[turbo::serialize]
pub struct Enemy {
    enemy_type: EnemyType,

    pub hitbox: Bounds,
    x: f32,
    y: f32,

    hit_timer: u32,
    pub destroyed: bool,

    pub hp: u32,
    pub angle: f32,
}

impl Enemy {
    pub fn new(enemy_type: EnemyType) -> Self {
        let (x, y) = ((random::u32() % screen().w()).saturating_sub(32) as f32, -32.0);
        Self {
            enemy_type: enemy_type,

            hitbox: Bounds::new(x, y, 16, 16),
            x,
            y,

            hit_timer: 0,
            destroyed: false,

            hp: 8,
            angle: 0.0,
        }
    }

    pub fn update(&mut self, projectiles: &mut Vec<Projectile>) {
        let speed = 0.5;
        self.y += speed;
        
        if random::u32() % 250 == 0 {
            projectiles.push(Projectile::new(
                self.x + (self.hitbox.w() as f32 * 0.5) - (self.hitbox.w() as f32 * 0.5),
                self.y + (self.hitbox.h() as f32),
                2.5,
                90.0,
                ProjectileOwner::Enemy,
            ));
        }
        
        if self.y > (screen().h() + self.hitbox.h()) as f32 {
            self.destroyed = true;
        }
        
        self.hitbox = self.hitbox.position(self.x, self.y);
        self.hit_timer = self.hit_timer.saturating_sub(1);
    }

    pub fn draw(&self) {
        // Draw enemy as turret sprite
        sprite!(
            "turret",
            x = self.hitbox.x(),
            y = self.hitbox.y(),
        );
    }

    pub fn take_damage(&mut self, player: &mut Player, damage: u32) {
        self.hp = self.hp.saturating_sub(damage);
        self.hit_timer = 15;
        if self.hp == 0 {
            self.destroyed = true;
            player.score += 20;
        }
    }
}
