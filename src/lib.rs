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
        // Draw solid background
        clear(0x1a237eff); // Dark blue
        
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

    fn spawn_enemies(&mut self) {
        let spawn_rate = 100;
        if time::tick() % spawn_rate == 0 && self.enemies.len() < 24 {
            self.enemies.push(
                Enemy::new(EnemyType::Snowman)
            );
        }
    }

    fn draw_screen(&self) {
        if self.screen == Screen::Menu || self.player.hp == 0 {
            let title =
                if self.screen == Screen::Menu { "CHRISTMAS BLASTER" }
                else { "GAME OVER" };
            text!(
                &title,
                x = (screen().w() as i32 / 2) - (title.chars().count() as i32 * 4),
                y = (screen().h() as i32 / 2) - 16,
                font = "large"
            );
            if time::tick() / 4 % 8 < 4 {
                text!(
                    "Press A or Start",
                    x = (screen().w() as i32 / 2) - 38,
                    y = (screen().h() as i32 / 2) + 8,
                );
            }
        }
    }
}
