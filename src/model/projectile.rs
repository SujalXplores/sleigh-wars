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
    }
}
