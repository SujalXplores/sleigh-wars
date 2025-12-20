// Snow Down - Main Game Module
// A 2D arcade tower defense + shooter hybrid built with Turbo
//
// Note: This module is designed for the Turbo game engine.
// When running with Turbo CLI, uncomment the turbo-specific code.
// For testing purposes, the core game logic is available without Turbo.

pub mod bounds;

pub use bounds::*;

// Screen state machine for game flow
#[derive(PartialEq, Clone, Copy, Debug)]
pub enum Screen {
    MainMenu,
    Playing,
    BuildPhase,
    BossIntro,
    Paused,
    Victory,
    GameOver,
}

impl Default for Screen {
    fn default() -> Self {
        Screen::MainMenu
    }
}

// Tower types available for placement
#[derive(PartialEq, Clone, Copy, Debug)]
pub enum TowerType {
    SnowWall,
    SnowballTurret,
    IcePatch,
    CandyCaneLauncher,
}

impl Default for TowerType {
    fn default() -> Self {
        TowerType::SnowWall
    }
}

impl TowerType {
    /// Get the cost of a tower type in coins
    pub fn cost(&self) -> u32 {
        match self {
            TowerType::SnowWall => 25,
            TowerType::SnowballTurret => 75,
            TowerType::IcePatch => 40,
            TowerType::CandyCaneLauncher => 150,
        }
    }
}

/// Game constants
pub mod constants {
    // Screen dimensions
    pub const SCREEN_WIDTH: f32 = 320.0;
    pub const SCREEN_HEIGHT: f32 = 240.0;
    
    // Workshop position and size
    pub const WORKSHOP_X: f32 = 32.0;
    pub const WORKSHOP_Y: f32 = 120.0;
    pub const WORKSHOP_WIDTH: f32 = 64.0;
    pub const WORKSHOP_HEIGHT: f32 = 48.0;
    
    // Tower placement margin from screen edge
    pub const TOWER_PLACEMENT_MARGIN: f32 = 16.0;
    
    // Default tower size
    pub const TOWER_SIZE: f32 = 16.0;
}

/// Main game state container (non-Turbo version for testing)
#[derive(Debug)]
pub struct GameState {
    pub screen: Screen,
    pub tick: u32,
    pub build_mode: bool,
    pub selected_tower: TowerType,
}

impl Default for GameState {
    fn default() -> Self {
        Self::new()
    }
}

impl GameState {
    pub fn new() -> Self {
        Self {
            screen: Screen::MainMenu,
            tick: 0,
            build_mode: false,
            selected_tower: TowerType::SnowWall,
        }
    }

    /// Toggle build mode on/off
    pub fn toggle_build_mode(&mut self) {
        self.build_mode = !self.build_mode;
    }

    /// Select a tower type (1-4 maps to tower types)
    pub fn select_tower(&mut self, number: u8) {
        self.selected_tower = match number {
            1 => TowerType::SnowWall,
            2 => TowerType::SnowballTurret,
            3 => TowerType::IcePatch,
            4 => TowerType::CandyCaneLauncher,
            _ => self.selected_tower, // Keep current selection for invalid input
        };
    }

    /// Validate tower placement position
    /// Returns true if placement is valid, false if it should be rejected
    pub fn validate_tower_placement(
        &self,
        tower_bounds: &Bounds,
        workshop_bounds: &Bounds,
        existing_towers: &[Bounds],
    ) -> bool {
        use constants::*;
        
        // Check if near screen edge (within 16px margin)
        if tower_bounds.is_near_screen_edge(SCREEN_WIDTH, SCREEN_HEIGHT, TOWER_PLACEMENT_MARGIN) {
            return false;
        }
        
        // Check if overlapping workshop
        if tower_bounds.intersects(workshop_bounds) {
            return false;
        }
        
        // Check if overlapping any existing tower
        for existing in existing_towers {
            if tower_bounds.intersects(existing) {
                return false;
            }
        }
        
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_screen_default() {
        assert_eq!(Screen::default(), Screen::MainMenu);
    }

    #[test]
    fn test_tower_type_default() {
        assert_eq!(TowerType::default(), TowerType::SnowWall);
    }

    #[test]
    fn test_tower_costs() {
        assert_eq!(TowerType::SnowWall.cost(), 25);
        assert_eq!(TowerType::SnowballTurret.cost(), 75);
        assert_eq!(TowerType::IcePatch.cost(), 40);
        assert_eq!(TowerType::CandyCaneLauncher.cost(), 150);
    }

    #[test]
    fn test_game_state_new() {
        let state = GameState::new();
        assert_eq!(state.screen, Screen::MainMenu);
        assert_eq!(state.tick, 0);
        assert!(!state.build_mode);
        assert_eq!(state.selected_tower, TowerType::SnowWall);
    }

    #[test]
    fn test_toggle_build_mode() {
        let mut state = GameState::new();
        assert!(!state.build_mode);
        
        state.toggle_build_mode();
        assert!(state.build_mode);
        
        state.toggle_build_mode();
        assert!(!state.build_mode);
    }

    #[test]
    fn test_select_tower() {
        let mut state = GameState::new();
        
        state.select_tower(1);
        assert_eq!(state.selected_tower, TowerType::SnowWall);
        
        state.select_tower(2);
        assert_eq!(state.selected_tower, TowerType::SnowballTurret);
        
        state.select_tower(3);
        assert_eq!(state.selected_tower, TowerType::IcePatch);
        
        state.select_tower(4);
        assert_eq!(state.selected_tower, TowerType::CandyCaneLauncher);
        
        // Invalid selection should keep current
        state.select_tower(5);
        assert_eq!(state.selected_tower, TowerType::CandyCaneLauncher);
    }

    #[test]
    fn test_validate_tower_placement_valid() {
        let state = GameState::new();
        let workshop = Bounds::new(32.0, 120.0, 64.0, 48.0);
        let existing_towers: Vec<Bounds> = vec![];
        
        // Valid placement in the middle of the screen
        let tower = Bounds::new(150.0, 100.0, 16.0, 16.0);
        assert!(state.validate_tower_placement(&tower, &workshop, &existing_towers));
    }

    #[test]
    fn test_validate_tower_placement_near_edge() {
        let state = GameState::new();
        let workshop = Bounds::new(32.0, 120.0, 64.0, 48.0);
        let existing_towers: Vec<Bounds> = vec![];
        
        // Near left edge (within 16px)
        let tower = Bounds::new(5.0, 100.0, 16.0, 16.0);
        assert!(!state.validate_tower_placement(&tower, &workshop, &existing_towers));
    }

    #[test]
    fn test_validate_tower_placement_overlaps_workshop() {
        let state = GameState::new();
        let workshop = Bounds::new(32.0, 120.0, 64.0, 48.0);
        let existing_towers: Vec<Bounds> = vec![];
        
        // Overlapping workshop
        let tower = Bounds::new(50.0, 130.0, 16.0, 16.0);
        assert!(!state.validate_tower_placement(&tower, &workshop, &existing_towers));
    }

    #[test]
    fn test_validate_tower_placement_overlaps_existing() {
        let state = GameState::new();
        let workshop = Bounds::new(32.0, 120.0, 64.0, 48.0);
        let existing_towers = vec![Bounds::new(150.0, 100.0, 16.0, 16.0)];
        
        // Overlapping existing tower
        let tower = Bounds::new(155.0, 105.0, 16.0, 16.0);
        assert!(!state.validate_tower_placement(&tower, &workshop, &existing_towers));
    }
}

// ============================================================================
// TURBO GAME ENGINE CODE
// ============================================================================
// The code below is designed for the Turbo game engine.
// To use with Turbo:
// 1. Install Turbo CLI: curl -sSfL https://turbo.computer/install.sh | sh
// 2. Uncomment the turbo dependency in Cargo.toml
// 3. Run with: turbo run -w snow-down
//
// The Turbo-specific implementation would use:
// - turbo::init! macro for GameState initialization
// - turbo::go! macro for the game loop
// - turbo::serialize for state serialization
// - Turbo's input, rendering, and audio APIs
