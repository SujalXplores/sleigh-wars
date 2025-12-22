use super::*;

#[turbo::serialize]
#[derive(PartialEq)]
pub enum ProjectileOwner {
    Enemy,
    Player,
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
}

impl Projectile {
    pub fn new(x: f32, y: f32, velocity: f32, angle: f32, projectile_owner: ProjectileOwner) -> Self {
        Projectile {
            hitbox: Bounds::new(x, y, 6, 6),
            x,
            y,
            velocity,
            angle,

            destroyed: false,
            collided: false,

            damage: 1,
            projectile_owner,
        }
    }

    pub fn update(&mut self, player: &mut Player, enemies: &mut Vec<Enemy>) {
        if !self.collided {
            let radian_angle = self.angle.to_radians();
            self.x += self.velocity * radian_angle.cos();
            self.y += self.velocity * radian_angle.sin();

            if self.y < -(self.hitbox.h() as f32)
                || self.x < -(self.hitbox.w() as f32)
                || self.x > screen().w() as f32
                || self.y > screen().h() as f32
            {
                self.destroyed = true;
            }

            match self.projectile_owner {
                ProjectileOwner::Enemy => {
                    if self.hitbox.intersects(&player.hitbox)
                        && player.hp > 0
                        && player.hit_timer == 0
                    {
                        player.take_damage(self.damage);
                        self.collided = true;
                        self.destroyed = true;
                    }
                }
                ProjectileOwner::Player => {
                    for enemy in enemies.iter_mut() {
                        if self.hitbox.intersects(&enemy.hitbox) && !enemy.destroyed {
                            enemy.take_damage(player, self.damage);
                            self.collided = true;
                            self.destroyed = true;
                            break;
                        }
                    }
                }
            }
        } else {
            self.destroyed = true;
        }

        self.hitbox = self.hitbox.position(self.x, self.y);
    }

    pub fn draw(&self) {
        let sprite = match self.projectile_owner {
            ProjectileOwner::Enemy => "projectile_enemy",
            ProjectileOwner::Player => "projectile_player",
        };
        sprite!(
            &sprite,
            x = self.x,
            y = self.y
        );
        
        // Add festive particle trail
        let tick = turbo::time::tick() as i32;
        match self.projectile_owner {
            ProjectileOwner::Player => {
                // Snowball/candy cane sparkle trail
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
            ProjectileOwner::Enemy => {
                // Enemy projectile (fruitcake/dark magic) trail
                if tick % 4 == 0 {
                    rect!(
                        x = self.x as i32 + 2,
                        y = self.y as i32 - 2,
                        w = 2,
                        h = 2,
                        color = 0x8b4513aa  // Brown (fruitcake)
                    );
                }
            }
        }
    }
    
    /// Draw explosion effect when projectile is destroyed (confetti burst)
    pub fn draw_explosion(&self) {
        if self.collided {
            let tick = turbo::time::tick() as i32;
            // Confetti burst effect
            for i in 0..6 {
                let angle = (i as f32 * 60.0).to_radians();
                let dist = 4.0 + (tick % 8) as f32;
                let px = self.x + angle.cos() * dist;
                let py = self.y + angle.sin() * dist;
                let color = match i % 4 {
                    0 => 0xff0000ff, // Red
                    1 => 0x00ff00ff, // Green
                    2 => 0xffd700ff, // Gold
                    _ => 0xffffffff, // White
                };
                rect!(x = px as i32, y = py as i32, w = 2, h = 2, color = color);
            }
        }
    }
}
