use bevy::prelude::*;

#[derive(States, Default, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum GameState {
    #[default]
    MainMenu,
    MultiplayerSelect,
    ModeSelect,
    Running,
    Paused,
    GameOver,
}

/// Marks everything that belongs to one play session (player, enemies, HUD),
/// so it can all be cleared when starting over or returning to the main menu.
#[derive(Component)]
pub struct InSession;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum GameMode {
    Easy,
    Normal,
    Hard,
    Hardcore,
}

impl GameMode {
    pub fn name(self) -> &'static str {
        match self {
            GameMode::Easy => "Easy",
            GameMode::Normal => "Normal",
            GameMode::Hard => "Hard",
            GameMode::Hardcore => "Hardcore",
        }
    }

    pub fn description(self) -> &'static str {
        match self {
            GameMode::Easy => "10 enemies, 80% speed, respawn on death",
            GameMode::Normal => "15 enemies, 100% speed, respawn on death",
            GameMode::Hard => "20 enemies, 120% speed, respawn on death",
            GameMode::Hardcore => "One life. More enemies and more speed over time",
        }
    }

    /// Enemies in the arena when the game starts.
    pub fn starting_enemies(self) -> usize {
        match self {
            GameMode::Easy => 10,
            GameMode::Normal => 15,
            GameMode::Hard => 20,
            GameMode::Hardcore => 1,
        }
    }

    /// Enemy speed relative to `ENTITY_SPEED` at the start of the game.
    pub fn base_speed_multiplier(self) -> f32 {
        match self {
            GameMode::Easy => 0.8,
            GameMode::Normal => 1.0,
            GameMode::Hard => 1.2,
            GameMode::Hardcore => 1.0,
        }
    }

    /// Stage modes respawn the player after a death; Hardcore is one life.
    pub fn respawns(self) -> bool {
        self != GameMode::Hardcore
    }
}
