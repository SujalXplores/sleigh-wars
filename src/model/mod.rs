use super::*;

mod enemy;
mod highscores;
mod player;
mod powerup;
mod projectile;

pub use enemy::*;
pub use highscores::*;
pub use player::*;
pub use powerup::*;
pub use projectile::*;

const MAX_PROJECTILES: usize = 100;
