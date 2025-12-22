use super::*;

#[turbo::serialize]
#[derive(PartialEq)]
pub enum PowerUpType {
    Cookies,      // 🍪 Heal +1 HP
    SantaHat,     // 🎅 Triple spread shot
    Present,      // 🎁 Screen clear bomb (stored for later use)
    Star,         // ⭐ Extra life (+1 max HP)
    CandyStick,   // 🍬 Speed boost
}

impl PowerUpType {
    pub fn sprite_name(&self) -> &'static str {
        match self {
            PowerUpType::Cookies => "cookie",
            PowerUpType::SantaHat => "santa_hat",
            PowerUpType::Present => "light_bulb",
            PowerUpType::Star => "star",
            PowerUpType::CandyStick => "candy_stick",
        }
    }
    
    /// Duration in ticks for timed power-ups (60 ticks ≈ 1 second)
    pub fn duration(&self) -> u32 {
        match self {
            PowerUpType::SantaHat => 600,    // 10 seconds
            PowerUpType::CandyStick => 480,  // 8 seconds
            _ => 0,  // Instant effects
        }
    }
    
    /// Random power-up with weighted chances
    pub fn random() -> Self {
        let roll = random::u32() % 100;
        match roll {
            0..=34 => PowerUpType::Cookies,     // 35% - Most common (heal)
            35..=54 => PowerUpType::CandyStick, // 20% - Speed boost
            55..=74 => PowerUpType::SantaHat,   // 20% - Triple shot
            75..=89 => PowerUpType::Present,    // 15% - Bomb
            _ => PowerUpType::Star,             // 10% - Rarest (extra life)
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

// Power-up visual size (16x16 for consistency)
const POWERUP_SIZE: u32 = 16;
// Larger hitbox for easier collection
const POWERUP_HITBOX: u32 = 20;

impl PowerUp {
    pub fn new(x: f32, y: f32) -> Self {
        let powerup_type = PowerUpType::random();
        Self {
            powerup_type,
            hitbox: Bounds::new(x - 4.0, y - 4.0, POWERUP_HITBOX, POWERUP_HITBOX),
            x,
            y,
            spawn_tick: turbo::time::tick(),
            destroyed: false,
        }
    }
    
    pub fn new_with_type(x: f32, y: f32, powerup_type: PowerUpType) -> Self {
        Self {
            powerup_type,
            hitbox: Bounds::new(x - 4.0, y - 4.0, POWERUP_HITBOX, POWERUP_HITBOX),
            x,
            y,
            spawn_tick: turbo::time::tick(),
            destroyed: false,
        }
    }

    pub fn update(&mut self, player: &mut Player) {
        // Slower fall for easier collection
        let fall_speed = 0.5;
        self.y += fall_speed;
        
        // Bobbing animation (side to side)
        let elapsed = (turbo::time::tick() - self.spawn_tick) as f32;
        let bob_offset = (elapsed * 0.1).sin() * 2.0;
        let display_x = self.x + bob_offset;
        
        // Larger hitbox centered on the powerup for easier pickup
        self.hitbox = Bounds::new(display_x - 6.0, self.y - 6.0, POWERUP_HITBOX, POWERUP_HITBOX);
        
        // Check collision with player
        if self.hitbox.intersects(&player.hitbox) && player.hp > 0 {
            self.apply_effect(player);
            self.destroyed = true;
        }
        
        // Destroy if off screen
        if self.y > screen().h() as f32 + 20.0 {
            self.destroyed = true;
        }
    }
    
    fn apply_effect(&self, player: &mut Player) {
        match self.powerup_type {
            PowerUpType::Cookies => {
                // Heal +1 HP (up to max)
                player.hp = (player.hp + 1).min(player.max_hp);
            }
            PowerUpType::SantaHat => {
                // Triple spread shot for duration
                player.spread_shot_timer = PowerUpType::SantaHat.duration();
            }
            PowerUpType::Present => {
                // Store bomb for later use
                player.bombs += 1;
            }
            PowerUpType::Star => {
                // Extra life - increase max HP and heal
                player.max_hp += 1;
                player.hp += 1;
            }
            PowerUpType::CandyStick => {
                // Speed boost for duration
                player.speed_boost_timer = PowerUpType::CandyStick.duration();
            }
        }
    }

    pub fn draw(&self) {
        let elapsed = (turbo::time::tick() - self.spawn_tick) as f32;
        
        // Bobbing animation
        let bob_y = (elapsed * 0.15).sin() * 2.0;
        let bob_x = (elapsed * 0.1).sin() * 2.0;
        
        let draw_x = self.x + bob_x;
        let draw_y = self.y + bob_y;
        
        // Draw glow effect behind power-up (smaller, subtle)
        let glow_pulse = ((elapsed * 0.2).sin() * 0.3 + 0.7) as f32;
        let glow_size = (12.0 * glow_pulse) as u32;
        let glow_color = match self.powerup_type {
            PowerUpType::Cookies => 0xffd70044,   // Golden glow
            PowerUpType::SantaHat => 0xff000044,  // Red glow
            PowerUpType::Present => 0x00ff0044,   // Green glow
            PowerUpType::Star => 0xffff0044,      // Yellow glow
            PowerUpType::CandyStick => 0xff444444, // Red/white glow
        };
        
        circ!(
            x = draw_x as i32 + 4,
            y = draw_y as i32 + 4,
            d = glow_size,
            color = glow_color
        );
        
        // Draw the sprite at consistent 8x8 size
        sprite!(
            self.powerup_type.sprite_name(),
            x = draw_x,
            y = draw_y,
            w = POWERUP_SIZE,
            h = POWERUP_SIZE
        );
        
        // Draw small sparkle particles
        let sparkle_offset = (elapsed * 0.3) as i32 % 8;
        let sparkle_color = 0xffffffaa;
        rect!(
            x = draw_x as i32 + sparkle_offset,
            y = draw_y as i32 + (8 - sparkle_offset),
            w = 1,
            h = 1,
            color = sparkle_color
        );
    }
}
