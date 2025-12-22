use super::*;

#[turbo::serialize]
pub struct Player {
    pub hitbox: Bounds,
    x: f32,
    y: f32,
    dx: f32,
    dy: f32,

    pub hp: u32,

    pub hit_timer: u32,
    shoot_timer: u32,
    shooting: bool,

    pub score: u32,
}

impl Player {
    pub fn new() -> Self {
        let x = ((screen().w() / 2) - 8) as f32;
        let y = (screen().h() - 32) as f32;
        Player {
            hitbox: Bounds::new(x, y, 16, 16),
            x,
            y,
            dx: 0.0,
            dy: 0.0,
            hp: 3,

            hit_timer: 0,
            shoot_timer: 0,
            shooting: false,

            score: 0,
        }
    }

    pub fn update(&mut self, projectiles: &mut Vec<Projectile>) {
        if self.hp > 0 {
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

            let speed = 2.0;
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
                    for i in 0..=1 {
                        projectiles.push(
                            Projectile::new(
                                self.x + i as f32 * 13.0,
                                self.y - 8.0,
                                projectile_speed,
                                -90.0,
                                ProjectileOwner::Player,
                            )
                        );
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

    pub fn draw(&self) {
        if self.hp > 0 {
            // Draw boost trail first (behind sleigh)
            self.draw_boost_trail();
            
            // Draw Santa's sleigh
            sprite!(
                "player",
                x = self.x,
                y = self.y,
            );
            
            // Draw shield effect when recently hit (golden wreath glow)
            if self.hit_timer > 0 && self.hit_timer % 4 < 2 {
                circ!(
                    x = self.x as i32 + 8,
                    y = self.y as i32 + 8,
                    d = 24,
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
        let hud_height = 18;
        let hud_padding = 4;

        // Festive HUD background with candy cane border
        rect!(
            x = -1,
            y = -1,
            w = screen().w() + 2,
            h = hud_height + 2,
            border_size = 2,
            color = 0x1a0a0aee,
            border_color = 0xff4444ff,  // Red border
        );
        
        // Draw Christmas lights health bar
        let light_start_x = hud_padding;
        let light_y = hud_padding + 2;
        let light_spacing = 10;
        let max_hp = 3u32;
        
        for i in 0..max_hp {
            let light_x = light_start_x + (i as i32 * light_spacing);
            let is_lit = i < self.hp;
            
            // Light bulb colors cycle: red, green, gold
            let color = if is_lit {
                match i % 3 {
                    0 => 0xff0000ff, // Red
                    1 => 0x00ff00ff, // Green
                    _ => 0xffd700ff, // Gold
                }
            } else {
                0x333333ff // Burnt out light
            };
            
            // Draw light bulb
            rect!(x = light_x, y = light_y, w = 6, h = 8, color = color, border_radius = 2);
            
            // Draw wire between lights
            if i < max_hp - 1 {
                rect!(x = light_x + 6, y = light_y + 3, w = 4, h = 2, color = 0x228b22ff);
            }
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
                let trail_x = self.x - (self.dx * (i as f32 + 1.0) * 4.0);
                let trail_y = self.y + 12.0 - (self.dy * (i as f32 + 1.0) * 2.0);
                let color = if (tick + i) % 2 == 0 { 0xff0000aa } else { 0x00ff00aa };
                let size = 3 - i as u32;
                rect!(x = trail_x as i32, y = trail_y as i32, w = size, h = size, color = color);
            }
        }
    }
}
