use super::*;

#[turbo::serialize]
pub enum EnemyType {
    GrinchAlien,      // Basic enemy - sine wave movement
    EvilSnowman,      // Fast zigzag pattern
    CorruptedElf,     // Drops bombs/fruitcakes
    MischievousPenguin, // Erratic movement
}

#[turbo::serialize]
pub struct Enemy {
    enemy_type: EnemyType,

    pub hitbox: Bounds,
    x: f32,
    y: f32,
    start_x: f32,  // For wave movement patterns

    hit_timer: u32,
    pub destroyed: bool,

    pub hp: u32,
    pub angle: f32,
    spawn_tick: usize,  // Track when enemy spawned for movement patterns
}

impl Enemy {
    pub fn new(enemy_type: EnemyType) -> Self {
        let x = (random::u32() % screen().w()).saturating_sub(32) as f32;
        let y = -32.0;
        let hp = match enemy_type {
            EnemyType::GrinchAlien => 4,
            EnemyType::EvilSnowman => 6,
            EnemyType::CorruptedElf => 3,
            EnemyType::MischievousPenguin => 2,
        };
        Self {
            enemy_type,
            hitbox: Bounds::new(x, y, 16, 16),
            x,
            y,
            start_x: x,
            hit_timer: 0,
            destroyed: false,
            hp,
            angle: 0.0,
            spawn_tick: turbo::time::tick(),
        }
    }

    pub fn update(&mut self, projectiles: &mut Vec<Projectile>) {
        let elapsed = (turbo::time::tick() - self.spawn_tick) as f32;
        
        // Different movement patterns based on enemy type
        match self.enemy_type {
            EnemyType::GrinchAlien => {
                // Sine wave movement
                let speed = 0.6;
                self.y += speed;
                self.x = self.start_x + (elapsed * 0.05).sin() * 30.0;
            }
            EnemyType::EvilSnowman => {
                // Fast zigzag pattern
                let speed = 0.8;
                self.y += speed;
                let zigzag = ((elapsed / 20.0) as i32 % 2) as f32;
                self.x += if zigzag == 0.0 { 1.0 } else { -1.0 };
                self.x = self.x.clamp(0.0, (screen().w() - 16) as f32);
            }
            EnemyType::CorruptedElf => {
                // Slower, drops more projectiles
                let speed = 0.4;
                self.y += speed;
            }
            EnemyType::MischievousPenguin => {
                // Erratic movement
                let speed = 0.7;
                self.y += speed;
                if random::u32() % 30 == 0 {
                    self.x += (random::u32() % 10) as f32 - 5.0;
                    self.x = self.x.clamp(0.0, (screen().w() - 16) as f32);
                }
            }
        }
        
        // Shooting behavior varies by type
        let shoot_chance = match self.enemy_type {
            EnemyType::GrinchAlien => 300,
            EnemyType::EvilSnowman => 400,
            EnemyType::CorruptedElf => 150,  // Shoots more often (fruitcake bomber)
            EnemyType::MischievousPenguin => 250,
        };
        
        if random::u32() % shoot_chance == 0 {
            projectiles.push(Projectile::new(
                self.x + (self.hitbox.w() as f32 * 0.5) - 3.0,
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
        // Draw enemy sprite (using turret for now, can be replaced with themed sprites)
        sprite!(
            "turret",
            x = self.hitbox.x(),
            y = self.hitbox.y(),
        );
        
        // Draw colored overlay based on enemy type for visual distinction
        let overlay_color = match self.enemy_type {
            EnemyType::GrinchAlien => 0x00ff0033,      // Green tint
            EnemyType::EvilSnowman => 0xffffff33,      // White tint
            EnemyType::CorruptedElf => 0xff000033,     // Red tint
            EnemyType::MischievousPenguin => 0x0066ff33, // Blue tint
        };
        rect!(
            x = self.hitbox.x() as i32,
            y = self.hitbox.y() as i32,
            w = 16,
            h = 16,
            color = overlay_color
        );
        
        // Flash white when hit
        if self.hit_timer > 0 && self.hit_timer % 4 < 2 {
            rect!(
                x = self.hitbox.x() as i32,
                y = self.hitbox.y() as i32,
                w = 16,
                h = 16,
                color = 0xffffff88
            );
        }
    }

    pub fn take_damage(&mut self, player: &mut Player, damage: u32) {
        self.hp = self.hp.saturating_sub(damage);
        self.hit_timer = 15;
        if self.hp == 0 {
            self.destroyed = true;
            // Score varies by enemy type (presents delivered!)
            let points = match self.enemy_type {
                EnemyType::GrinchAlien => 15,
                EnemyType::EvilSnowman => 25,
                EnemyType::CorruptedElf => 20,
                EnemyType::MischievousPenguin => 10,
            };
            player.score += points;
        }
    }
}
