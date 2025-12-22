use super::*;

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
            enemies: Vec::with_capacity(MAX_ENEMIES as usize),
            projectiles: Vec::with_capacity(100),
            powerups: Vec::with_capacity(10),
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
            // Enter to restart
            if kb.enter().just_pressed() {
                *self = Self::new();
                self.start_game();
            } else if kb.key_m().just_pressed() {
                *self = Self::new();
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
}