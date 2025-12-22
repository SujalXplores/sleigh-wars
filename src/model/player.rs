use super::*;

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
    shooting: bool,

    pub score: u32,
    
    // Power-up states
    pub spread_shot_timer: u32,   // Santa Hat - triple shot
    pub speed_boost_timer: u32,   // Candy Stick - speed boost
    pub bombs: u32,               // Present - screen clear bombs
}

impl Player {
    pub fn new() -> Self {
        let x = ((screen().w() / 2) - 16) as f32;
        let y = (screen().h() - 48) as f32;
        Player {
            hitbox: Bounds::new(x + 4.0, y + 4.0, 24, 24),
            x,
            y,
            dx: 0.0,
            dy: 0.0,
            hp: 3,
            max_hp: 5,

            hit_timer: 0,
            shoot_timer: 0,
            shooting: false,

            score: 0,
            
            // Power-up states
            spread_shot_timer: 0,
            speed_boost_timer: 0,
            bombs: 0,
        }
    }

    pub fn update(&mut self, projectiles: &mut Vec<Projectile>) {
        if self.hp > 0 {
            // Decrement power-up timers
            self.spread_shot_timer = self.spread_shot_timer.saturating_sub(1);
            self.speed_boost_timer = self.speed_boost_timer.saturating_sub(1);
            
            let deceleration = 0.9;
            self.dx *= deceleration;
            self.dy *= deceleration;

            let mut x_input = 0.0;
            let mut y_input = 0.0;
            if gamepad::get(0).up.pressed() {
                y_input = -1.0;
            }
            if gamepad::get(0).down.pressed() {
                y_input = 1.0;
            }
            if gamepad::get(0).left.pressed() {
                x_input = -1.0;
            }
            if gamepad::get(0).right.pressed() {
                x_input = 1.0;
            }

            let magnitude = ((x_input * x_input + y_input * y_input) as f32).sqrt();
            if x_input != 0.0 {
                self.dx = x_input / magnitude;
            }
            if y_input != 0.0 {
                self.dy = y_input / magnitude;
            }

            // Speed boost from Candy Stick power-up
            let speed = if self.speed_boost_timer > 0 { 3.5 } else { 2.0 };
            self.x = (self.x + self.dx * speed)
                .clamp(0.0, (screen().w() - self.hitbox.w() - 2) as f32);
            self.y = (self.y + self.dy * speed)
                .clamp(0.0, (screen().h() - self.hitbox.h() - 2) as f32);

            self.hitbox = self.hitbox.position(self.x, self.y);

            if gamepad::get(0).start.pressed() || gamepad::get(0).a.pressed() {
                self.shooting = true;
                if self.shoot_timer == 0 {
                    let fire_rate = 15;
                    self.shoot_timer += fire_rate;
                    let projectile_speed = 5.0;
                    
                    // Check for spread shot (Santa Hat power-up)
                    if self.spread_shot_timer > 0 {
                        // Triple spread shot
                        projectiles.push(Projectile::new(
                            self.x + 14.0, self.y - 8.0,
                            projectile_speed, -90.0, ProjectileOwner::Player,
                        ));
                        projectiles.push(Projectile::new(
                            self.x + 14.0, self.y - 8.0,
                            projectile_speed, -110.0, ProjectileOwner::Player,
                        ));
                        projectiles.push(Projectile::new(
                            self.x + 14.0, self.y - 8.0,
                            projectile_speed, -70.0, ProjectileOwner::Player,
                        ));
                    } else {
                        // Normal dual shot
                        for i in 0..=1 {
                            projectiles.push(
                                Projectile::new(
                                    self.x + 4.0 + i as f32 * 24.0,
                                    self.y - 8.0,
                                    projectile_speed,
                                    -90.0,
                                    ProjectileOwner::Player,
                                )
                            );
                        }
                    }
                }
            } else {
                self.shooting = false;
            }
            self.shoot_timer = self.shoot_timer.saturating_sub(1);
        }

        self.hit_timer = self.hit_timer.saturating_sub(1);
        if self.hit_timer == 0 {
            camera::remove_shake();
        }
    }
    
    /// Use bomb - returns true if bomb was used (to trigger screen clear)
    pub fn use_bomb(&mut self) -> bool {
        if self.bombs > 0 && gamepad::get(0).b.just_pressed() {
            self.bombs -= 1;
            camera::shake(8.0);
            true
        } else {
            false
        }
    }
    
    /// Check if player has active spread shot
    pub fn has_spread_shot(&self) -> bool {
        self.spread_shot_timer > 0
    }
    
    /// Check if player has active speed boost
    pub fn has_speed_boost(&self) -> bool {
        self.speed_boost_timer > 0
    }

    pub fn draw(&self) {
        if self.hp > 0 {
            // Draw boost trail first (behind sleigh)
            self.draw_boost_trail();
            
            // Draw Santa's sleigh (scaled to 40x40 for better visibility)
            sprite!(
                "santa_sleigh",
                x = self.x,
                y = self.y,
                w = 40,
                h = 40
            );
            
            // Draw shield effect when recently hit (golden wreath glow)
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
    }

    pub fn take_damage(&mut self, damage: u32) {
        self.hp = self.hp.saturating_sub(damage);
        camera::shake(5.0);
        self.hit_timer = 20;
    }

    pub fn draw_hud(&self) {
        let hud_height = 14;
        let hud_padding = 3;

        // Clean HUD background
        rect!(
            x = 0,
            y = 0,
            w = screen().w(),
            h = hud_height,
            color = 0x000000cc,
        );
        
        // Draw simple heart-based HP display
        let heart_start_x = hud_padding;
        let heart_y = hud_padding;
        
        // HP text
        text!("HP:", x = heart_start_x, y = heart_y, color = 0xff6666ff);
        
        // Draw hearts for HP
        for i in 0..self.max_hp {
            let heart_x = heart_start_x + 20 + (i as i32 * 8);
            let color = if i < self.hp { 0xff0000ff } else { 0x333333ff };
            // Simple heart shape using small rect
            rect!(x = heart_x, y = heart_y, w = 6, h = 6, color = color, border_radius = 1);
        }
        
        // Draw bomb count (presents) with label
        let bomb_x = heart_start_x + 25 + (self.max_hp as i32 * 8) + 8;
        text!("B:", x = bomb_x, y = heart_y, color = 0x66ff66ff);
        let bomb_count = format!("{}", self.bombs);
        text!(&bomb_count, x = bomb_x + 14, y = heart_y, color = 0xffffffff);
        
        // Draw active power-up indicators with timer bars
        let powerup_y = hud_padding;
        let mut powerup_x = bomb_x + 28;
        
        // Spread shot indicator (Santa Hat)
        if self.spread_shot_timer > 0 {
            let alpha = if self.spread_shot_timer < 120 && (self.spread_shot_timer / 10) % 2 == 0 {
                0x88
            } else {
                0xff
            };
            // Small indicator box
            rect!(x = powerup_x, y = powerup_y, w = 8, h = 8, color = (0xff000000 | alpha), border_radius = 1);
            text!("S", x = powerup_x + 2, y = powerup_y + 1, color = 0xffffffff);
            powerup_x += 10;
        }
        
        // Speed boost indicator (Candy Stick)
        if self.speed_boost_timer > 0 {
            let alpha = if self.speed_boost_timer < 120 && (self.speed_boost_timer / 10) % 2 == 0 {
                0x88
            } else {
                0xff
            };
            rect!(x = powerup_x, y = powerup_y, w = 8, h = 8, color = (0x00aa0000 | alpha), border_radius = 1);
            text!("F", x = powerup_x + 2, y = powerup_y + 1, color = 0xffffffff);
        }

        // Score as "Presents Delivered" with gift icon
        let score_text = format!("GIFTS: {:0>5}", self.score);
        let score_text_x =
            screen().w() as i32 - (score_text.chars().count() as i32 * 8) - hud_padding;
        text!(
            &score_text,
            x = score_text_x,
            y = hud_padding,
            font = "large",
            color = 0xffd700ff  // Gold color
        );
    }
    
    pub fn draw_boost_trail(&self) {
        // Draw red/green sparkle trail behind sleigh when moving
        if self.dx.abs() > 0.1 || self.dy.abs() > 0.1 {
            let tick = turbo::time::tick() as i32;
            for i in 0..3 {
                let trail_x = self.x + 16.0 - (self.dx * (i as f32 + 1.0) * 4.0);
                let trail_y = self.y + 28.0 - (self.dy * (i as f32 + 1.0) * 2.0);
                let color = if (tick + i) % 2 == 0 { 0xff0000aa } else { 0x00ff00aa };
                let size = 3 - i as u32;
                rect!(x = trail_x as i32, y = trail_y as i32, w = size, h = size, color = color);
            }
        }
    }
}
