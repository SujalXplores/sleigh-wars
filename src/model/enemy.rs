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

    pub fn update(&mut self, projectiles: &mut Vec<Projectile>, powerups: &mut Vec<PowerUp>) {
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
    
    /// Spawn a power-up at enemy position (called when enemy dies)
    pub fn maybe_spawn_powerup(&self, powerups: &mut Vec<PowerUp>) {
        // 20% chance to drop a power-up
        if random::u32() % 100 < 20 {
            powerups.push(PowerUp::new(self.x, self.y));
        }
    }

    pub fn draw(&self) {
        let tick = turbo::time::tick() as i32;
        
        // Draw different Christmas-themed sprites for each enemy type
        match self.enemy_type {
            EnemyType::GrinchAlien => {
                // Green Grinch alien - uses turret with green glow
                sprite!(
                    "turret",
                    x = self.hitbox.x(),
                    y = self.hitbox.y(),
                );
                // Green aura effect
                let glow = ((tick as f32 * 0.1).sin() * 15.0) as u32;
                rect!(
                    x = self.hitbox.x() as i32 - 2,
                    y = self.hitbox.y() as i32 - 2,
                    w = 20,
                    h = 20,
                    color = 0x00ff0020 + (glow << 24),
                    border_radius = 4
                );
            }
            EnemyType::EvilSnowman => {
                // Evil snowman with icy effect
                sprite!(
                    "snowman",
                    x = self.hitbox.x(),
                    y = self.hitbox.y(),
                );
                // Icy sparkle particles
                if tick % 8 < 4 {
                    let spark_x = self.hitbox.x() as i32 + (tick % 12) - 2;
                    let spark_y = self.hitbox.y() as i32 + ((tick / 3) % 10);
                    rect!(x = spark_x, y = spark_y, w = 2, h = 2, color = 0x88ddffcc);
                }
            }
            EnemyType::CorruptedElf => {
                // Corrupted elf with red glow
                sprite!(
                    "elf",
                    x = self.hitbox.x(),
                    y = self.hitbox.y(),
                );
                // Menacing red pulse
                let pulse = ((tick as f32 * 0.15).sin() * 20.0) as u32;
                rect!(
                    x = self.hitbox.x() as i32,
                    y = self.hitbox.y() as i32,
                    w = 16,
                    h = 16,
                    color = 0xff000015 + (pulse << 24)
                );
            }
            EnemyType::MischievousPenguin => {
                // Mischievous penguin with bouncy effect
                let bounce = ((tick as f32 * 0.2).sin() * 2.0) as i32;
                sprite!(
                    "penguin",
                    x = self.hitbox.x(),
                    y = self.hitbox.y() as i32 + bounce,
                );
                // Scarf flutter
                if tick % 10 < 5 {
                    rect!(
                        x = self.hitbox.x() as i32 + 12,
                        y = self.hitbox.y() as i32 + bounce + 6,
                        w = 4,
                        h = 2,
                        color = 0xff4444cc
                    );
                }
            }
        }
        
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

    pub fn take_damage(&mut self, player: &mut Player, damage: u32, powerups: &mut Vec<PowerUp>) {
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
            
            // Chance to spawn power-up
            self.maybe_spawn_powerup(powerups);
        }
    }
}
