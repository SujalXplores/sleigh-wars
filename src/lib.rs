#![allow(
    clippy::match_wildcard_for_single_variants
)]

use turbo::*;

mod model;
pub use model::*;

const MAX_ENEMIES: usize = 24;
const SPAWN_RATE: usize = 100;
const STAR_COUNT: i32 = 30;
const SNOW_COUNT: i32 = 20;
const AURORA_WAVES: i32 = 3;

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
    high_scores: HighScores,
    is_new_high_score: bool,
    score_saved: bool,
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
            high_scores: HighScores::load_from_storage(),
            is_new_high_score: false,
            score_saved: false,
        }
    }

    fn update(&mut self) {
        self.draw();
        match self.screen {
            Screen::Menu => self.handle_menu(),
            Screen::HowToPlay => self.handle_how_to_play(),
            Screen::Game => self.handle_game(),
            Screen::Paused => self.handle_paused(),
        }
    }

    fn handle_menu(&mut self) {
        let gp = gamepad::get(0);
        let kb = keyboard::get();
        if gp.up.just_pressed() {
            self.menu_selection = if self.menu_selection == 0 { 1 } else { 0 };
        }
        if gp.down.just_pressed() {
            self.menu_selection = if self.menu_selection == 1 { 0 } else { 1 };
        }
        // Enter key to select
        if kb.enter().just_pressed() {
            if self.menu_selection == 0 {
                self.start_game();
            } else {
                self.screen = Screen::HowToPlay;
            }
        }
    }

    fn handle_how_to_play(&mut self) {
        let kb = keyboard::get();
        // B key to go back
        if kb.key_b().just_pressed() {
            self.screen = Screen::Menu;
        } else if kb.enter().just_pressed() {
            // Enter to start game
            self.start_game();
        }
    }

    fn handle_game(&mut self) {
        let kb = keyboard::get();
        
        if self.player.hp == 0 {
            // Save score on death (only once)
            if !self.score_saved {
                self.is_new_high_score = self.high_scores.is_new_high_score(self.player.score);
                self.high_scores.add_score(self.player.score);
                self.score_saved = true;
            }
            
            // Enter to restart
            if kb.enter().just_pressed() {
                let high_scores = self.high_scores.clone();
                *self = Self::new();
                self.high_scores = high_scores;
                self.start_game();
            } else if kb.key_m().just_pressed() {
                let high_scores = self.high_scores.clone();
                *self = Self::new();
                self.high_scores = high_scores;
            }
            return;
        }

        self.player.update(&mut self.projectiles);
        self.handle_bomb();

        // P key to pause
        if kb.key_p().just_pressed() {
            self.screen = Screen::Paused;
            return;
        }

        self.spawn_enemies();
        self.update_entities();
    }

    fn handle_paused(&mut self) {
        // Enter to resume
        let kb = keyboard::get();
        if kb.enter().just_pressed() {
            self.screen = Screen::Game;
        }
    }

    fn start_game(&mut self) {
        self.screen = Screen::Game;
        self.start_tick = time::tick();
        self.score_saved = false;
        self.is_new_high_score = false;
    }

    fn handle_bomb(&mut self) {
        if !self.player.use_bomb() {
            return;
        }
        for enemy in &mut self.enemies {
            if !enemy.destroyed {
                enemy.destroyed = true;
                self.player.score += 10;
            }
        }
        for projectile in &mut self.projectiles {
            if projectile.projectile_owner == ProjectileOwner::Enemy {
                projectile.destroyed = true;
            }
        }
    }

    fn update_entities(&mut self) {
        self.enemies.retain_mut(|enemy| {
            enemy.update(&mut self.projectiles, &mut self.powerups, &self.player);
            !enemy.destroyed
        });
        self.projectiles.retain_mut(|projectile| {
            projectile.update(&mut self.player, &mut self.enemies, &mut self.powerups);
            !projectile.destroyed
        });
        self.powerups.retain_mut(|powerup| {
            powerup.update(&mut self.player);
            !powerup.destroyed
        });
    }

    fn spawn_enemies(&mut self) {
        if time::tick() % SPAWN_RATE != 0 || self.enemies.len() >= MAX_ENEMIES {
            return;
        }
        let enemy_type = match random::u32() % 10 {
            0..=1 => EnemyType::EvilSnowman,
            2..=3 => EnemyType::CorruptedElf,
            4..=5 => EnemyType::MischievousPenguin,
            _ => EnemyType::EvilSnowman,
        };
        self.enemies.push(Enemy::new(enemy_type));
    }

    fn draw(&self) {
        clear(0x0a1628ff);
        self.draw_background();
        self.player.draw();
        for projectile in &self.projectiles {
            projectile.draw();
        }
        for enemy in &self.enemies {
            enemy.draw();
        }
        for powerup in &self.powerups {
            powerup.draw();
        }
        // Only show HUD during actual gameplay
        if self.screen == Screen::Game || self.screen == Screen::Paused {
            self.player.draw_hud();
        }
        self.draw_screen_overlay();
    }

    fn draw_background(&self) {
        let tick = time::tick() as i32;
        self.draw_stars(tick);
        self.draw_aurora(tick);
        self.draw_snow(tick);
    }

    fn draw_stars(&self, tick: i32) {
        for i in 0..STAR_COUNT {
            let seed = i * 7919;
            let star_x = seed % screen().w() as i32;
            let star_y = (seed * 13) % screen().h() as i32;
            let brightness = match ((tick + seed) / 8) % 4 {
                0 => 0xffffff88u32,
                1 => 0xffffffccu32,
                2 => 0xffffffffu32,
                _ => 0xffffffaau32,
            };
            rect!(x = star_x, y = star_y, w = 1, h = 1, color = brightness);
        }
    }

    fn draw_aurora(&self, tick: i32) {
        let colors = [0x00ff8822u32, 0xff00ff18u32, 0x00ffff15u32];
        for wave in 0..AURORA_WAVES {
            let wave_offset = (tick / 3 + wave * 40) % (screen().w() as i32 * 2);
            let y_base = 20 + wave * 15;
            let color = colors[wave as usize];
            for x in 0..screen().w() as i32 {
                let wave_y = y_base + ((x + wave_offset) as f32 * 0.05).sin() as i32 * 8;
                if wave_y > 0 && wave_y < screen().h() as i32 {
                    rect!(x = x, y = wave_y, w = 1, h = 3, color = color);
                }
            }
        }
    }

    fn draw_snow(&self, tick: i32) {
        for i in 0..SNOW_COUNT {
            let seed = i * 3571;
            let snow_x = (seed + tick / 2) % screen().w() as i32;
            let snow_y = (seed * 17 + tick) % screen().h() as i32;
            let size = (seed % 2) as u32 + 1;
            rect!(
                x = snow_x,
                y = snow_y,
                w = size,
                h = size,
                color = 0xffffffaa
            );
        }
    }

    fn draw_screen_overlay(&self) {
        match self.screen {
            Screen::Menu => self.draw_menu(),
            Screen::HowToPlay => self.draw_how_to_play_screen(),
            Screen::Paused => self.draw_paused_screen(),
            Screen::Game if self.player.hp == 0 => self.draw_game_over(),
            _ => {}
        }
    }

    fn draw_menu(&self) {
        let tick = time::tick() as i32;
        let center_x = screen().w() as i32 / 2;

        self.draw_title_panel(center_x, tick);
        self.draw_high_score_panel(center_x);
        self.draw_menu_buttons(center_x, tick);
        self.draw_navigation_hints(center_x);

        text!(
            "v0.1",
            x = screen().w() as i32 - 30,
            y = screen().h() as i32 - 12,
            color = 0x666666ff
        );
    }

    fn draw_title_panel(&self, center_x: i32, _tick: i32) {
        let title_y = 20;

        // Outer glow - Christmas red
        rect!(
            x = 8,
            y = title_y - 12,
            w = screen().w() - 16,
            h = 90,
            color = 0xc4151522,
            border_radius = 12
        );
        
        // Main panel with deep Christmas green border
        rect!(
            x = 12,
            y = title_y - 8,
            w = screen().w() - 24,
            h = 82,
            color = 0x0d1f12ee,
            border_color = 0x1e5631ff,
            border_size = 3,
            border_radius = 8
        );
        
        // Inner accent line - gold
        rect!(
            x = 18,
            y = title_y - 2,
            w = screen().w() - 36,
            h = 70,
            color = 0x00000000,
            border_color = 0xd4af3744,
            border_size = 1,
            border_radius = 6
        );

        // Decorative stars on sides
        let star_color = 0xffd700ff;
        text!("*", x = 24, y = title_y + 8, font = "large", color = star_color);
        text!("*", x = screen().w() as i32 - 36, y = title_y + 8, font = "large", color = star_color);
        text!("*", x = 24, y = title_y + 40, font = "large", color = star_color);
        text!("*", x = screen().w() as i32 - 36, y = title_y + 40, font = "large", color = star_color);

        let title = "SLEIGH WARS";
        let title_x = center_x - (title.chars().count() as i32 * 4);
        
        // Shadow
        text!(
            &title,
            x = title_x + 2,
            y = title_y + 12,
            font = "large",
            color = 0x000000cc
        );
        
        // Main title - solid Christmas gold
        text!(
            &title,
            x = title_x,
            y = title_y + 10,
            font = "large",
            color = 0xffd700ff
        );

        let subtitle = "Galactic Gift Run";
        // Subtitle in Christmas silver/white
        text!(
            &subtitle,
            x = center_x - (subtitle.chars().count() as i32 * 3),
            y = title_y + 38,
            color = 0xe8e8e8ff
        );
        
        // Decorative line under subtitle
        rect!(
            x = center_x - 50,
            y = title_y + 52,
            w = 100,
            h = 2,
            color = 0xc4151588,
            border_radius = 1
        );
    }

    fn draw_menu_buttons(&self, center_x: i32, _tick: i32) {
        let menu_y = 220;
        // Christmas green for Play
        self.draw_menu_button(
            0,
            "PLAY GAME",
            menu_y,
            0x1e5631ff,
            0x0d2818ff,
            center_x,
        );
        // Christmas red for How to Play
        self.draw_menu_button(
            1,
            "HOW TO PLAY",
            menu_y + 50,
            0xc41515ff,
            0x6b0f0fff,
            center_x,
        );
    }

    fn draw_menu_button(
        &self,
        index: u32,
        label: &str,
        y: i32,
        color: u32,
        dark_color: u32,
        center_x: i32,
    ) {
        let selected = self.menu_selection == index;
        let btn_width = 160;
        let btn_x = center_x - btn_width / 2;

        if selected {
            // Subtle glow - no animation
            rect!(
                x = btn_x - 4,
                y = y - 2,
                w = btn_width as u32 + 8,
                h = 36,
                color = (color & 0xffffff00) | 0x44,
                border_radius = 8
            );
            rect!(
                x = btn_x - 2,
                y = y,
                w = btn_width as u32 + 4,
                h = 32,
                color = color,
                border_color = 0xffd700ff,
                border_size = 2,
                border_radius = 6
            );

            // Static arrows - gold color
            text!(
                ">",
                x = btn_x - 14,
                y = y + 10,
                font = "large",
                color = 0xffd700ff
            );
            text!(
                "<",
                x = btn_x + btn_width + 4,
                y = y + 10,
                font = "large",
                color = 0xffd700ff
            );

            let label_x = center_x - (label.chars().count() as i32 * 3);
            text!(label, x = label_x + 1, y = y + 11, color = 0x000000aa);
            text!(label, x = label_x, y = y + 10, color = 0xffffffff);
        } else {
            rect!(
                x = btn_x,
                y = y + 2,
                w = btn_width as u32,
                h = 28,
                color = dark_color,
                border_color = 0x555555aa,
                border_size = 1,
                border_radius = 4
            );
            let label_x = center_x - (label.chars().count() as i32 * 3);
            text!(label, x = label_x, y = y + 10, color = 0x999999ff);
        }
    }

    fn draw_navigation_hints(&self, _center_x: i32) {
        let hint_y = 340;
        rect!(
            x = 30,
            y = hint_y - 4,
            w = screen().w() - 60,
            h = 24,
            color = 0x00000088,
            border_radius = 4
        );
        text!("^", x = 55, y = hint_y, color = 0xffd700ff);
        text!("v", x = 55, y = hint_y + 8, color = 0xffd700ff);
        text!("Select", x = 67, y = hint_y + 4, color = 0xaaaaaaff);
        text!("[Enter]", x = 120, y = hint_y + 4, color = 0xffd700ff);
        text!("OK", x = 170, y = hint_y + 4, color = 0xaaaaaaff);
    }

    fn draw_high_score_panel(&self, center_x: i32) {
        let y = 170;
        let best = self.high_scores.best();
        
        if best == 0 {
            return;
        }

        rect!(
            x = center_x - 60,
            y = y,
            w = 120,
            h = 36,
            color = 0x0d1f1288,
            border_color = 0xffd70066,
            border_size = 1,
            border_radius = 6
        );

        text!(
            "BEST SCORE",
            x = center_x - 30,
            y = y + 6,
            color = 0xffd700aa
        );

        let score_text = format!("{}", best);
        text!(
            &score_text,
            x = center_x - (score_text.chars().count() as i32 * 4),
            y = y + 18,
            font = "large",
            color = 0xffffffff
        );
    }

    fn draw_how_to_play_screen(&self) {
        let tick = time::tick() as i32;
        let center_x = screen().w() as i32 / 2;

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
        text!(
            &title,
            x = title_x + 1,
            y = 25,
            font = "large",
            color = 0x000000aa
        );
        text!(
            &title,
            x = title_x,
            y = 24,
            font = "large",
            color = 0xffd700ff
        );

        self.draw_story_section(20);
        self.draw_controls_section(20, 94);
        self.draw_powerups_section(20, 172);
        self.draw_tips_section(20, 290, tick);
        self.draw_action_bar(20, tick);
    }

    fn draw_story_section(&self, left_margin: i32) {
        let y = 54;
        let section_width = screen().w() - 40;
        rect!(
            x = left_margin,
            y = y,
            w = section_width,
            h = 32,
            color = 0x22114422,
            border_radius = 4
        );
        sprite!(
            "santa_sleigh",
            x = left_margin + 4,
            y = y + 2,
            w = 28,
            h = 28
        );
        text!(
            "Save Christmas from",
            x = left_margin + 36,
            y = y + 6,
            color = 0xffffffee
        );
        text!(
            "the Grinch invasion!",
            x = left_margin + 36,
            y = y + 18,
            color = 0xff8888ff
        );
    }

    fn draw_controls_section(&self, left_margin: i32, y: i32) {
        let section_width = screen().w() - 40;
        self.draw_section_header("CONTROLS", left_margin, y, 0xc41515ff);

        rect!(
            x = left_margin,
            y = y + 18,
            w = section_width,
            h = 52,
            color = 0x11223344,
            border_radius = 4
        );
        self.draw_control_item(left_margin + 8, y + 24, "^v<>", "Move", 0x66aaffff);
        self.draw_control_item(left_margin + 75, y + 24, "Space", "Fire", 0x2d8b47ff);
        self.draw_control_item(left_margin + 8, y + 48, "B", "Bomb", 0xc41515ff);
        self.draw_control_item(left_margin + 75, y + 48, "P", "Pause", 0xffd700ff);
    }

    fn draw_powerups_section(&self, left_margin: i32, y: i32) {
        let section_width = screen().w() - 40;
        self.draw_section_header("POWER-UPS", left_margin, y, 0x2d8b47ff);

        rect!(
            x = left_margin,
            y = y + 18,
            w = section_width,
            h = 90,
            color = 0x11223344,
            border_radius = 4
        );

        let powerup_y = y + 24;
        let col1 = left_margin + 8;
        let col2 = left_margin + 115;

        self.draw_powerup_item("cookie", "Heal +1", col1, powerup_y, 0xffd700ff);
        self.draw_powerup_item("santa_hat", "Triple", col2, powerup_y, 0xc41515ff);
        self.draw_powerup_item("present", "Bomb", col1, powerup_y + 26, 0x2d8b47ff);
        self.draw_powerup_item("star", "+1 Life", col2, powerup_y + 26, 0xffd700ff);
        self.draw_powerup_item("candy_stick", "Speed", col1, powerup_y + 52, 0xc41515ff);
    }

    fn draw_tips_section(&self, left_margin: i32, y: i32, tick: i32) {
        let section_width = screen().w() - 40;
        rect!(
            x = left_margin,
            y = y,
            w = section_width,
            h = 24,
            color = 0xffd70022,
            border_radius = 4
        );
        text!("TIP:", x = left_margin + 8, y = y + 8, color = 0xffd700ff);

        let tips = [
            "Collect stars for extra lives!",
            "Use bombs wisely!",
            "Watch for power-ups!",
        ];
        let tip_index = ((tick / 180) % 3) as usize;
        text!(
            tips[tip_index],
            x = left_margin + 38,
            y = y + 8,
            color = 0xffffffcc
        );
    }

    fn draw_action_bar(&self, left_margin: i32, _tick: i32) {
        let y = screen().h() as i32 - 40;
        let section_width = screen().w() - 40;
        rect!(
            x = left_margin,
            y = y,
            w = section_width,
            h = 28,
            color = 0x00000088,
            border_radius = 4
        );

        rect!(
            x = left_margin + 10,
            y = y + 4,
            w = 100,
            h = 20,
            color = 0x1e563188,
            border_radius = 3
        );
        text!(
            "[Enter] PLAY",
            x = left_margin + 18,
            y = y + 10,
            color = 0x2d8b47ff
        );

        rect!(
            x = left_margin + 118,
            y = y + 4,
            w = 80,
            h = 20,
            color = 0x6b0f0f88,
            border_radius = 3
        );
        text!(
            "[B] BACK",
            x = left_margin + 134,
            y = y + 10,
            color = 0xaaaaaaff
        );
    }

    fn draw_section_header(&self, title: &str, x: i32, y: i32, color: u32) {
        rect!(x = x, y = y + 6, w = 30, h = 2, color = color);
        text!(title, x = x + 35, y = y, color = color);
        rect!(
            x = x + 40 + (title.chars().count() as i32 * 6),
            y = y + 6,
            w = 80,
            h = 2,
            color = color
        );
    }

    fn draw_control_item(&self, x: i32, y: i32, key: &str, action: &str, color: u32) {
        let key_width = (key.chars().count() as u32 * 6 + 8).max(20);
        rect!(
            x = x,
            y = y,
            w = key_width,
            h = 18,
            color = 0x000000aa,
            border_color = color,
            border_size = 1,
            border_radius = 3
        );
        text!(key, x = x + 4, y = y + 5, color = color);
        text!(
            action,
            x = x + key_width as i32 + 4,
            y = y + 5,
            color = 0xccccccff
        );
    }

    fn draw_powerup_item(&self, sprite_name: &str, label: &str, x: i32, y: i32, color: u32) {
        rect!(
            x = x,
            y = y,
            w = 22,
            h = 22,
            color = 0x00000066,
            border_radius = 3
        );
        sprite!(sprite_name, x = x + 3, y = y + 3, w = 16, h = 16);
        text!(label, x = x + 26, y = y + 7, color = color);
    }

    fn draw_game_over(&self) {
        let center_x = screen().w() as i32 / 2;
        let center_y = screen().h() as i32 / 2;

        rect!(
            x = 0,
            y = 0,
            w = screen().w(),
            h = screen().h(),
            color = 0x000000aa
        );

        let box_y = center_y - 85;
        let box_height = 210;

        // Outer glow - Christmas red
        rect!(
            x = 16,
            y = box_y - 4,
            w = screen().w() - 32,
            h = box_height as u32 + 8,
            color = 0xc4151533,
            border_radius = 12
        );
        rect!(
            x = 20,
            y = box_y,
            w = screen().w() - 40,
            h = box_height as u32,
            color = 0x1a0808ee,
            border_color = 0xc41515ff,
            border_size = 3,
            border_radius = 8
        );

        let title = "GAME OVER";
        let title_x = center_x - (title.chars().count() as i32 * 4);

        text!(
            &title,
            x = title_x + 2,
            y = box_y + 17,
            font = "large",
            color = 0x000000aa
        );
        text!(
            &title,
            x = title_x,
            y = box_y + 15,
            font = "large",
            color = 0xc41515ff
        );

        // New high score celebration
        if self.is_new_high_score {
            let tick = time::tick() as i32;
            let flash_color = if (tick / 8) % 2 == 0 { 0xffd700ff } else { 0xff8800ff };
            text!(
                "NEW HIGH SCORE!",
                x = center_x - 45,
                y = box_y + 38,
                color = flash_color
            );
        } else {
            text!(
                ":(",
                x = center_x - 8,
                y = box_y + 38,
                font = "large",
                color = 0x888888ff
            );
        }

        rect!(
            x = 40,
            y = box_y + 55,
            w = screen().w() - 80,
            h = 30,
            color = 0xffd70022,
            border_radius = 4
        );

        let score_label = "SCORE";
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

        // Best score display
        let best = self.high_scores.best();
        if best > 0 {
            text!(
                "BEST:",
                x = center_x - 30,
                y = box_y + 92,
                color = 0xaaaaaa88
            );
            let best_text = format!("{}", best);
            text!(
                &best_text,
                x = center_x + 4,
                y = box_y + 92,
                color = 0xffd700aa
            );
        }

        let messages = [
            "Christmas needs you!",
            "Try again, Santa!",
            "Don't give up!",
        ];
        let msg_index = (self.player.score as usize / 10) % 3;
        let msg = messages[msg_index];
        text!(
            msg,
            x = center_x - (msg.chars().count() as i32 * 3),
            y = box_y + 110,
            color = 0x2d8b47ff
        );

        let btn_y = box_y + 130;
        rect!(
            x = center_x - 60,
            y = btn_y,
            w = 120,
            h = 22,
            color = 0x1e563188,
            border_color = 0x2d8b47ff,
            border_size = 1,
            border_radius = 4
        );
        text!(
            "[Enter] TRY AGAIN",
            x = center_x - 48,
            y = btn_y + 6,
            color = 0xffffffff
        );

        let btn2_y = btn_y + 30;
        rect!(
            x = center_x - 60,
            y = btn2_y,
            w = 120,
            h = 22,
            color = 0x1e563188,
            border_color = 0x2d8b47ff,
            border_size = 1,
            border_radius = 4
        );
        text!(
            "[M] MAIN MENU",
            x = center_x - 40,
            y = btn2_y + 6,
            color = 0xffffffff
        );
    }

    fn draw_paused_screen(&self) {
        let center_x = screen().w() as i32 / 2;
        let center_y = screen().h() as i32 / 2;

        rect!(
            x = 0,
            y = 0,
            w = screen().w(),
            h = screen().h(),
            color = 0x00000088
        );

        let box_y = center_y - 40;
        rect!(
            x = 40,
            y = box_y,
            w = screen().w() - 80,
            h = 80,
            color = 0x0d1f12ee,
            border_color = 0xffd700ff,
            border_size = 2,
            border_radius = 8
        );

        let title = "PAUSED";
        let title_x = center_x - (title.chars().count() as i32 * 4);
        text!(
            &title,
            x = title_x + 1,
            y = box_y + 17,
            font = "large",
            color = 0x000000aa
        );
        text!(
            &title,
            x = title_x,
            y = box_y + 15,
            font = "large",
            color = 0xffd700ff
        );

        let btn_y = box_y + 40;
        rect!(
            x = center_x - 50,
            y = btn_y,
            w = 100,
            h = 22,
            color = 0x1e563188,
            border_color = 0x2d8b47ff,
            border_size = 1,
            border_radius = 4
        );
        text!(
            "[Enter] RESUME",
            x = center_x - 42,
            y = btn_y + 6,
            color = 0xffffffff
        );
    }

}
