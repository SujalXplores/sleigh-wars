use turbo::*;
mod model;
pub use model::*;

#[turbo::serialize]
#[derive(PartialEq)]
enum Screen {
    Menu,
    HowToPlay,
    Game,
    Paused,
}

#[turbo::game]
struct GameState {
    screen: Screen,
    start_tick: usize,
    menu_selection: u32,

    player: Player,
    enemies: Vec<Enemy>,
    projectiles: Vec<Projectile>,
    powerups: Vec<PowerUp>,
}

impl GameState {
    fn new() -> Self {
        Self {
            screen: Screen::Menu,
            start_tick: 0,
            menu_selection: 0,

            player: Player::new(),
            enemies: vec![],
            projectiles: vec![],
            powerups: vec![],
        }
    }

    fn update(&mut self) {
        self.draw();
        // Menu
        if self.screen == Screen::Menu {
            // Arrow key navigation
            if gamepad::get(0).up.just_pressed() {
                self.menu_selection = if self.menu_selection == 0 { 1 } else { 0 };
            }
            if gamepad::get(0).down.just_pressed() {
                self.menu_selection = if self.menu_selection == 1 { 0 } else { 1 };
            }
            
            // Enter/Start/A to select current option
            if gamepad::get(0).start.just_pressed() || gamepad::get(0).a.just_pressed() {
                if self.menu_selection == 0 {
                    self.screen = Screen::Game;
                    self.start_tick = time::tick();
                } else {
                    self.screen = Screen::HowToPlay;
                }
            }
        // How to Play
        } else if self.screen == Screen::HowToPlay {
            if gamepad::get(0).b.just_pressed() {
                self.screen = Screen::Menu;
            } else if gamepad::get(0).start.just_pressed() || gamepad::get(0).a.just_pressed() {
                self.screen = Screen::Game;
                self.start_tick = time::tick();
            }
        // Game
        } else if self.screen == Screen::Game {
            self.player.update(&mut self.projectiles);
            
            // Handle bomb usage (B button)
            if self.player.use_bomb() {
                // Screen clear - destroy all enemies and give points
                for enemy in self.enemies.iter_mut() {
                    if !enemy.destroyed {
                        enemy.destroyed = true;
                        self.player.score += 10; // Bonus points per enemy
                    }
                }
                // Clear enemy projectiles too
                for projectile in self.projectiles.iter_mut() {
                    if projectile.projectile_owner == ProjectileOwner::Enemy {
                        projectile.destroyed = true;
                    }
                }
            }
            
            // Pause game
            if gamepad::get(0).start.just_pressed() {
                self.screen = Screen::Paused;
            }
            
            self.spawn_enemies();
            self.enemies.retain_mut(|enemy| {
                enemy.update(&mut self.projectiles, &mut self.powerups);
                !enemy.destroyed
            });
            self.projectiles.retain_mut(|projectile| {
                projectile.update(&mut self.player, &mut self.enemies, &mut self.powerups);
                !projectile.destroyed
            });
            
            // Update power-ups
            self.powerups.retain_mut(|powerup| {
                powerup.update(&mut self.player);
                !powerup.destroyed
            });
            
            // Game Over
            if self.player.hp == 0 {
                if gamepad::get(0).start.just_pressed() || gamepad::get(0).a.just_pressed() {
                    *self = GameState::new();
                }
            }
        // Paused
        } else if self.screen == Screen::Paused {
            if gamepad::get(0).start.just_pressed() || gamepad::get(0).a.just_pressed() {
                self.screen = Screen::Game;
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
        for powerup in self.powerups.iter() {
            powerup.draw();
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
        if self.screen == Screen::Menu {
            self.draw_menu();
        } else if self.screen == Screen::HowToPlay {
            self.draw_how_to_play();
        } else if self.screen == Screen::Paused {
            self.draw_paused();
        } else if self.player.hp == 0 {
            self.draw_game_over();
        }
    }
    
    fn draw_menu(&self) {
        let tick = time::tick();
        let t = tick as i32;
        let center_x = screen().w() as i32 / 2;
        
        // Animated floating Santa sleigh at top
        let sleigh_y = 60 + ((t as f32 * 0.03).sin() * 8.0) as i32;
        let sleigh_x = center_x - 24;
        sprite!("santa_sleigh", x = sleigh_x, y = sleigh_y, w = 48, h = 48);
        
        // Sparkle trail behind sleigh
        for i in 0..5 {
            let spark_x = sleigh_x - 10 - i * 8 + ((t + i * 20) as f32 * 0.1).sin() as i32 * 3;
            let spark_y = sleigh_y + 20 + ((t + i * 15) as f32 * 0.15).cos() as i32 * 4;
            let spark_color = if (t / 4 + i) % 2 == 0 { 0xff4444cc } else { 0x44ff44cc };
            let spark_size = (3 - (i % 3)) as u32;
            rect!(x = spark_x, y = spark_y, w = spark_size, h = spark_size, color = spark_color);
        }
        
        // Main title panel with gradient effect
        let title_y = 130;
        
        // Outer glow
        rect!(
            x = 12,
            y = title_y - 4,
            w = screen().w() - 24,
            h = 58,
            color = 0xffd70033,
            border_radius = 8
        );
        
        // Main panel
        rect!(
            x = 16,
            y = title_y,
            w = screen().w() - 32,
            h = 50,
            color = 0x1a0a2eee,
            border_color = 0xffd700ff,
            border_size = 2,
            border_radius = 6
        );
        
        // Title with shadow effect
        let title = "SLEIGH WARS";
        let title_x = center_x - (title.chars().count() as i32 * 4);
        text!(&title, x = title_x + 1, y = title_y + 9, font = "large", color = 0x000000aa);
        
        // Animated title color
        let title_color = if (t / 8) % 3 == 0 { 0xff6666ff } else if (t / 8) % 3 == 1 { 0xff4444ff } else { 0xff8888ff };
        text!(&title, x = title_x, y = title_y + 8, font = "large", color = title_color);
        
        // Subtitle with gentle pulse
        let subtitle = "Galactic Gift Run";
        let sub_alpha = 0xcc + ((t as f32 * 0.08).sin() * 30.0) as u32;
        let sub_color = 0x66ff6600 | (sub_alpha & 0xff);
        text!(
            &subtitle,
            x = center_x - (subtitle.chars().count() as i32 * 3),
            y = title_y + 30,
            color = sub_color
        );
        
        // Menu buttons area
        let menu_y = 210;
        
        // Draw menu buttons
        self.draw_menu_button(0, "PLAY GAME", menu_y, 0x44aa44ff, 0x226622ff);
        self.draw_menu_button(1, "HOW TO PLAY", menu_y + 50, 0x4488ddff, 0x224466ff);
        
        // Navigation hints at bottom
        let hint_y = menu_y + 115;
        
        // Hint panel
        rect!(
            x = 30,
            y = hint_y - 4,
            w = screen().w() - 60,
            h = 24,
            color = 0x00000088,
            border_radius = 4
        );
        
        // Arrow icons
        text!("^", x = 60, y = hint_y, color = 0xffd700ff);
        text!("v", x = 60, y = hint_y + 8, color = 0xffd700ff);
        text!("Select", x = 72, y = hint_y + 4, color = 0xaaaaaaff);
        
        text!("[Z/Enter]", x = 130, y = hint_y + 4, color = 0xffd700ff);
        text!("OK", x = 190, y = hint_y + 4, color = 0xaaaaaaff);
        
        // Version text
        text!("v0.1", x = screen().w() as i32 - 30, y = screen().h() as i32 - 12, color = 0x666666ff);
    }
    
    fn draw_menu_button(&self, index: u32, label: &str, y: i32, color: u32, dark_color: u32) {
        let tick = time::tick();
        let selected = self.menu_selection == index;
        let center_x = screen().w() as i32 / 2;
        let btn_width = 160;
        let btn_x = center_x - btn_width / 2;
        
        if selected {
            // Animated selection glow
            let glow_pulse = ((tick as f32 * 0.1).sin() * 20.0) as i32;
            rect!(
                x = btn_x - 6 - glow_pulse / 4,
                y = y - 4,
                w = btn_width as u32 + 12 + glow_pulse as u32 / 2,
                h = 40,
                color = (color & 0xffffff00) | 0x44,
                border_radius = 10
            );
            
            // Button background
            rect!(
                x = btn_x - 2,
                y = y,
                w = btn_width as u32 + 4,
                h = 32,
                color = color,
                border_color = 0xffffffff,
                border_size = 2,
                border_radius = 6
            );
            
            // Selection arrows
            let arrow_bounce = ((tick as f32 * 0.15).sin() * 3.0) as i32;
            text!(">", x = btn_x - 16 + arrow_bounce, y = y + 10, font = "large", color = 0xffd700ff);
            text!("<", x = btn_x + btn_width + 6 - arrow_bounce, y = y + 10, font = "large", color = 0xffd700ff);
            
            // Label with shadow
            let label_x = center_x - (label.chars().count() as i32 * 3);
            text!(label, x = label_x + 1, y = y + 11, color = 0x000000aa);
            text!(label, x = label_x, y = y + 10, color = 0xffffffff);
        } else {
            // Unselected button
            rect!(
                x = btn_x,
                y = y + 2,
                w = btn_width as u32,
                h = 28,
                color = dark_color,
                border_color = 0x888888aa,
                border_size = 1,
                border_radius = 4
            );
            
            let label_x = center_x - (label.chars().count() as i32 * 3);
            text!(label, x = label_x, y = y + 10, color = 0xaaaaaaff);
        }
    }
    
    fn draw_corner_ornament(&self, x: i32, y: i32, tick_offset: i32) {
        let tick = time::tick() as i32 + tick_offset;
        let pulse = ((tick as f32 * 0.05).sin() * 2.0) as i32;
        
        // Christmas light bulb effect
        let colors = [0xff0000ff, 0x00ff00ff, 0xffd700ff, 0x00ffffff];
        let color = colors[((tick / 30) % 4) as usize];
        
        // Glow
        circ!(x = x + 8, y = y + 8, d = 14 + pulse as u32, color = (color & 0xffffff00) | 0x44);
        // Bulb
        circ!(x = x + 8, y = y + 8, d = 10, color = color);
        // Highlight
        circ!(x = x + 6, y = y + 6, d = 3, color = 0xffffff88);
    }
    
    fn draw_how_to_play(&self) {
        let tick = time::tick();
        let t = tick as i32;
        let center_x = screen().w() as i32 / 2;
        
        // Full screen dark overlay with border
        rect!(
            x = 6,
            y = 6,
            w = screen().w() - 12,
            h = screen().h() - 12,
            color = 0x0a1628f8,
            border_color = 0x4488ddff,
            border_size = 3,
            border_radius = 8
        );
        
        // Inner decorative border
        rect!(
            x = 12,
            y = 12,
            w = screen().w() - 24,
            h = screen().h() - 24,
            color = 0x00000000,
            border_color = 0x4488dd44,
            border_size = 1,
            border_radius = 6
        );
        
        // Title bar
        rect!(
            x = 20,
            y = 18,
            w = screen().w() - 40,
            h = 28,
            color = 0x4488dd44,
            border_radius = 4
        );
        
        let title = "HOW TO PLAY";
        let title_x = center_x - (title.chars().count() as i32 * 4);
        text!(&title, x = title_x + 1, y = 25, font = "large", color = 0x000000aa);
        text!(&title, x = title_x, y = 24, font = "large", color = 0xffd700ff);
        
        let mut y = 54;
        let left_margin = 20;
        let section_width = screen().w() - 40;
        
        // Story section with icon
        rect!(x = left_margin, y = y, w = section_width, h = 32, color = 0x22114422, border_radius = 4);
        sprite!("santa_sleigh", x = left_margin + 4, y = y + 2, w = 28, h = 28);
        text!("Save Christmas from", x = left_margin + 36, y = y + 6, color = 0xffffffee);
        text!("the Grinch invasion!", x = left_margin + 36, y = y + 18, color = 0xff8888ff);
        y += 40;
        
        // Controls section
        self.draw_section_header("CONTROLS", left_margin, y, 0xff6666ff);
        y += 18;
        
        // Control items in a nice grid
        rect!(x = left_margin, y = y, w = section_width, h = 52, color = 0x11223344, border_radius = 4);
        
        // Arrow keys
        self.draw_control_item(left_margin + 8, y + 6, "^v<>", "Move", 0x66aaffff);
        
        // Z button
        self.draw_control_item(left_margin + 75, y + 6, "Z", "Fire", 0x66ff66ff);
        
        // X button  
        self.draw_control_item(left_margin + 140, y + 6, "X", "Bomb", 0xff6666ff);
        
        // Enter
        self.draw_control_item(left_margin + 8, y + 30, "Enter", "Pause", 0xffaa66ff);
        
        y += 60;
        
        // Power-ups section
        self.draw_section_header("POWER-UPS", left_margin, y, 0x66ff66ff);
        y += 18;
        
        // Power-up grid
        rect!(x = left_margin, y = y, w = section_width, h = 110, color = 0x11223344, border_radius = 4);
        
        let powerup_y = y + 6;
        let col1 = left_margin + 8;
        let col2 = left_margin + 115;
        
        // Row 1
        self.draw_powerup_item("cookie", "Heal +1", col1, powerup_y, 0xffcc88ff);
        self.draw_powerup_item("santa_hat", "Triple", col2, powerup_y, 0xff6666ff);
        
        // Row 2
        self.draw_powerup_item("light_bulb", "Bomb", col1, powerup_y + 26, 0x66ff66ff);
        self.draw_powerup_item("star", "+1 Life", col2, powerup_y + 26, 0xffff66ff);
        
        // Row 3
        self.draw_powerup_item("candy_stick", "Speed", col1, powerup_y + 52, 0xff88ccff);
        self.draw_powerup_item("present", "Points", col2, powerup_y + 52, 0xaa88ffff);
        
        // Tips
        y += 118;
        rect!(x = left_margin, y = y, w = section_width, h = 24, color = 0xffd70022, border_radius = 4);
        text!("TIP:", x = left_margin + 8, y = y + 8, color = 0xffd700ff);
        
        let tips = ["Collect stars for extra lives!", "Use bombs wisely!", "Watch for power-ups!"];
        let tip_index = ((t / 180) % 3) as usize;
        text!(tips[tip_index], x = left_margin + 38, y = y + 8, color = 0xffffffcc);
        
        // Bottom action bar
        y = screen().h() as i32 - 40;
        rect!(x = left_margin, y = y, w = section_width, h = 28, color = 0x00000088, border_radius = 4);
        
        // Play button (blinking)
        let play_color = if (t / 8) % 2 == 0 { 0x44ff44ff } else { 0x66ff66ff };
        rect!(x = left_margin + 10, y = y + 4, w = 90, h = 20, color = 0x44aa4488, border_radius = 3);
        text!("[Z] PLAY", x = left_margin + 24, y = y + 10, color = play_color);
        
        // Back button
        rect!(x = left_margin + 110, y = y + 4, w = 90, h = 20, color = 0xaa444488, border_radius = 3);
        text!("[X] BACK", x = left_margin + 124, y = y + 10, color = 0xaaaaaaff);
    }
    
    fn draw_section_header(&self, title: &str, x: i32, y: i32, color: u32) {
        // Decorative line
        rect!(x = x, y = y + 6, w = 30, h = 2, color = color);
        text!(title, x = x + 35, y = y, color = color);
        rect!(x = x + 40 + (title.chars().count() as i32 * 6), y = y + 6, w = 80, h = 2, color = color);
    }
    
    fn draw_control_item(&self, x: i32, y: i32, key: &str, action: &str, color: u32) {
        // Key box
        let key_width = (key.chars().count() as u32 * 6 + 8).max(20);
        rect!(x = x, y = y, w = key_width, h = 18, color = 0x000000aa, border_color = color, border_size = 1, border_radius = 3);
        text!(key, x = x + 4, y = y + 5, color = color);
        
        // Action label
        text!(action, x = x + key_width as i32 + 4, y = y + 5, color = 0xccccccff);
    }
    
    fn draw_powerup_item(&self, sprite_name: &str, label: &str, x: i32, y: i32, color: u32) {
        // Icon background
        rect!(x = x, y = y, w = 22, h = 22, color = 0x00000066, border_radius = 3);
        sprite!(sprite_name, x = x + 3, y = y + 3, w = 16, h = 16);
        
        // Label
        text!(label, x = x + 26, y = y + 7, color = color);
    }
    
    fn draw_game_over(&self) {
        let tick = time::tick();
        let t = tick as i32;
        let center_x = screen().w() as i32 / 2;
        let center_y = screen().h() as i32 / 2;
        
        // Dark overlay
        rect!(x = 0, y = 0, w = screen().w(), h = screen().h(), color = 0x000000aa);
        
        // Main panel with glow
        let box_y = center_y - 70;
        let box_height = 140;
        
        // Outer glow (pulsing red)
        let glow_size = ((t as f32 * 0.05).sin() * 4.0) as i32;
        rect!(
            x = 16 - glow_size,
            y = box_y - glow_size,
            w = screen().w() - 32 + (glow_size * 2) as u32,
            h = box_height as u32 + (glow_size * 2) as u32,
            color = 0xff444433,
            border_radius = 12
        );
        
        // Main panel
        rect!(
            x = 20,
            y = box_y,
            w = screen().w() - 40,
            h = box_height as u32,
            color = 0x1a0a2eee,
            border_color = 0xff4444ff,
            border_size = 3,
            border_radius = 8
        );
        
        // Game Over title with shake effect on recent death
        let shake_x = if self.player.hit_timer > 0 { ((t * 3) % 5) - 2 } else { 0 };
        let title = "GAME OVER";
        let title_x = center_x - (title.chars().count() as i32 * 4) + shake_x;
        
        // Shadow
        text!(&title, x = title_x + 2, y = box_y + 17, font = "large", color = 0x000000aa);
        // Main text with color cycle
        let title_color = if (t / 6) % 2 == 0 { 0xff4444ff } else { 0xff6666ff };
        text!(&title, x = title_x, y = box_y + 15, font = "large", color = title_color);
        
        // Decorative skull/sad face
        text!(":(", x = center_x - 8, y = box_y + 38, font = "large", color = 0x888888ff);
        
        // Score panel
        rect!(
            x = 40,
            y = box_y + 55,
            w = screen().w() - 80,
            h = 30,
            color = 0xffd70022,
            border_radius = 4
        );
        
        let score_label = "GIFTS DELIVERED";
        text!(
            &score_label,
            x = center_x - (score_label.chars().count() as i32 * 3),
            y = box_y + 58,
            color = 0xffd700ff
        );
        
        let score_text = format!("{}", self.player.score);
        text!(
            &score_text,
            x = center_x - (score_text.chars().count() as i32 * 4),
            y = box_y + 70,
            font = "large",
            color = 0xffffffff
        );
        
        // Motivational message
        let messages = ["Christmas needs you!", "Try again, Santa!", "Don't give up!"];
        let msg_index = (self.player.score as usize / 10) % 3;
        let msg = messages[msg_index];
        text!(
            msg,
            x = center_x - (msg.chars().count() as i32 * 3),
            y = box_y + 95,
            color = 0x66ff66ff
        );
        
        // Retry button (blinking)
        let btn_y = box_y + 112;
        let btn_visible = (t / 8) % 2 == 0;
        
        if btn_visible {
            rect!(
                x = center_x - 60,
                y = btn_y,
                w = 120,
                h = 22,
                color = 0x44aa44aa,
                border_color = 0x66ff66ff,
                border_size = 1,
                border_radius = 4
            );
        }
        
        text!("[Z] TRY AGAIN", x = center_x - 42, y = btn_y + 6, color = if btn_visible { 0xffffffff } else { 0xaaaaaaff });
    }
    
    fn draw_paused(&self) {
        let tick = time::tick();
        let t = tick as i32;
        let center_x = screen().w() as i32 / 2;
        let center_y = screen().h() as i32 / 2;
        
        // Dark overlay
        rect!(x = 0, y = 0, w = screen().w(), h = screen().h(), color = 0x00000088);
        
        // Main panel
        let box_y = center_y - 40;
        let box_height = 80;
        
        rect!(
            x = 40,
            y = box_y,
            w = screen().w() - 80,
            h = box_height as u32,
            color = 0x1a0a2eee,
            border_color = 0xffd700ff,
            border_size = 2,
            border_radius = 8
        );
        
        // Paused title
        let title = "PAUSED";
        let title_x = center_x - (title.chars().count() as i32 * 4);
        text!(&title, x = title_x + 1, y = box_y + 17, font = "large", color = 0x000000aa);
        text!(&title, x = title_x, y = box_y + 15, font = "large", color = 0xffd700ff);
        
        // Resume button
        let btn_y = box_y + 40;
        let btn_visible = (t / 8) % 2 == 0;
        
        if btn_visible {
            rect!(
                x = center_x - 50,
                y = btn_y,
                w = 100,
                h = 22,
                color = 0x44aa44aa,
                border_color = 0x66ff66ff,
                border_size = 1,
                border_radius = 4
            );
        }
        
        text!("[Z/Enter] RESUME", x = center_x - 48, y = btn_y + 6, color = if btn_visible { 0xffffffff } else { 0xaaaaaaff });
    }
}
