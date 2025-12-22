use turbo::*;
mod model;
pub use model::*;

#[turbo::serialize]
#[derive(PartialEq)]
enum Screen {
    Menu,
    Game,
}

#[turbo::game]
struct GameState {
    screen: Screen,
    start_tick: usize,

    player: Player,
    enemies: Vec<Enemy>,
    projectiles: Vec<Projectile>,
}

impl GameState {
    fn new() -> Self {
        Self {
            screen: Screen::Menu,
            start_tick: 0,

            player: Player::new(),
            enemies: vec![],
            projectiles: vec![],
        }
    }

    fn update(&mut self) {
        self.draw();
        // Menu
        if self.screen == Screen::Menu {
            if gamepad::get(0).start.just_pressed() || gamepad::get(0).a.just_pressed() {
                self.screen = Screen::Game;
                self.start_tick = time::tick();
            }
        // Game
        } else {
            self.player.update(&mut self.projectiles);
            self.spawn_enemies();
            self.enemies.retain_mut(|enemy| {
                enemy.update(&mut self.projectiles);
                !enemy.destroyed
            });
            self.projectiles.retain_mut(|projectile| {
                projectile.update(&mut self.player, &mut self.enemies);
                !projectile.destroyed
            });
            // Game Over
            if self.player.hp == 0 {
                if gamepad::get(0).start.just_pressed() || gamepad::get(0).a.just_pressed() {
                    *self = GameState::new();
                }
            }
        }
    }

    fn draw(&self) {
        // Draw Northern Lights gradient background (dark space with aurora hints)
        clear(0x0a1628ff); // Deep space blue
        
        // Draw starfield and aurora effects
        self.draw_background();
        
        self.player.draw();
        for projectile in self.projectiles.iter() {
            projectile.draw();
        }
        for enemy in self.enemies.iter() {
            enemy.draw();
        }

        self.player.draw_hud();
        self.draw_screen();
    }
    
    fn draw_background(&self) {
        let tick = time::tick() as i32;
        
        // Draw twinkling stars
        for i in 0..30 {
            let seed = i * 7919; // Prime number for pseudo-random distribution
            let star_x = (seed % screen().w() as i32) as i32;
            let star_y = ((seed * 13) % screen().h() as i32) as i32;
            let twinkle = ((tick + seed) / 8) % 4;
            let brightness = match twinkle {
                0 => 0xffffff88u32,
                1 => 0xffffffccu32,
                2 => 0xffffffffu32,
                _ => 0xffffffaau32,
            };
            rect!(x = star_x, y = star_y, w = 1, h = 1, color = brightness);
        }
        
        // Draw subtle aurora waves (Northern Lights effect)
        for wave in 0..3 {
            let wave_offset = (tick / 3 + wave * 40) % (screen().w() as i32 * 2);
            let y_base = 20 + wave * 15;
            let color = match wave {
                0 => 0x00ff8822u32, // Green aurora
                1 => 0xff00ff18u32, // Purple aurora  
                _ => 0x00ffff15u32, // Cyan aurora
            };
            for x in 0..screen().w() as i32 {
                let wave_y = y_base + ((x + wave_offset) as f32 * 0.05).sin() as i32 * 8;
                if wave_y > 0 && wave_y < screen().h() as i32 {
                    rect!(x = x, y = wave_y, w = 1, h = 3, color = color);
                }
            }
        }
        
        // Draw falling snow particles
        for i in 0..20 {
            let seed = i * 3571;
            let snow_x = ((seed + tick / 2) % screen().w() as i32) as i32;
            let snow_y = ((seed * 17 + tick) % screen().h() as i32) as i32;
            let size = (seed % 2) as u32 + 1;
            rect!(x = snow_x, y = snow_y, w = size, h = size, color = 0xffffffaa);
        }
    }

    fn spawn_enemies(&mut self) {
        let spawn_rate = 100;
        if time::tick() % spawn_rate == 0 && self.enemies.len() < 24 {
            // Randomly select enemy type for variety
            let enemy_type = match random::u32() % 10 {
                0..=3 => EnemyType::GrinchAlien,       // 40% - Basic
                4..=5 => EnemyType::EvilSnowman,      // 20% - Fast
                6..=7 => EnemyType::CorruptedElf,     // 20% - Bomber
                _ => EnemyType::MischievousPenguin,   // 20% - Erratic
            };
            self.enemies.push(Enemy::new(enemy_type));
        }
    }

    fn draw_screen(&self) {
        if self.screen == Screen::Menu || self.player.hp == 0 {
            // Draw title box background
            let box_y = (screen().h() as i32 / 2) - 40;
            rect!(
                x = 10,
                y = box_y,
                w = screen().w() - 20,
                h = 80,
                color = 0x000000aa,
                border_color = 0xffd700ff,
                border_size = 2
            );
            
            let (title, subtitle) = if self.screen == Screen::Menu {
                ("SLEIGH WARS", "Galactic Gift Run")
            } else {
                ("GAME OVER", "Gifts Lost in Space!")
            };
            
            // Main title with festive color
            text!(
                &title,
                x = (screen().w() as i32 / 2) - (title.chars().count() as i32 * 4),
                y = (screen().h() as i32 / 2) - 24,
                font = "large",
                color = 0xff4444ff  // Christmas red
            );
            
            // Subtitle
            text!(
                &subtitle,
                x = (screen().w() as i32 / 2) - (subtitle.chars().count() as i32 * 3),
                y = (screen().h() as i32 / 2) - 4,
                color = 0x44ff44ff  // Christmas green
            );
            
            // Blinking prompt
            if time::tick() / 4 % 8 < 4 {
                text!(
                    "Press A or Start",
                    x = (screen().w() as i32 / 2) - 38,
                    y = (screen().h() as i32 / 2) + 16,
                    color = 0xffd700ff  // Gold
                );
            }
            
            // Decorative snowflakes on menu
            if self.screen == Screen::Menu {
                let tick = time::tick() as i32;
                text!("*", x = 20 + (tick / 10) % 5, y = box_y + 5, color = 0xffffffcc);
                text!("*", x = screen().w() as i32 - 30 - (tick / 12) % 5, y = box_y + 5, color = 0xffffffcc);
                text!("*", x = 25 + (tick / 8) % 4, y = box_y + 70, color = 0xffffffcc);
                text!("*", x = screen().w() as i32 - 35 - (tick / 9) % 4, y = box_y + 70, color = 0xffffffcc);
            }
        }
    }
}
