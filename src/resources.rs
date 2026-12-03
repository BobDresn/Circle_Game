use bevy::prelude::*;

use crate::gamestate::GameMode;

/// The play area is always this many game units, whatever the window size.
pub const ARENA_WIDTH: f32 = 1280.;
pub const ARENA_HEIGHT: f32 = 720.;

/// Seconds of invulnerability at the start of a game and after each respawn.
pub const SPAWN_PROTECTION_SECS: f32 = 2.;
/// Enemies never spawn closer than this to the player.
pub const SAFE_SPAWN_DISTANCE: f32 = 250.;
pub const MAX_ENEMIES: usize = 100;

/// Hardcore: a new enemy every this many seconds...
pub const HARDCORE_SPAWN_INTERVAL_SECS: f32 = 3.;
/// ...and enemies get 1% faster every second...
pub const HARDCORE_SPEED_RAMP_PER_SEC: f32 = 0.01;
/// ...up to double speed.
pub const HARDCORE_MAX_SPEED_MULTIPLIER: f32 = 2.;

pub fn arena_center() -> Vec2 {
    Vec2::new(ARENA_WIDTH / 2., ARENA_HEIGHT / 2.)
}

/// Score for one life. For now it is just the time alive; `bonus` is there
/// so things like close-call bonuses can be added later.
#[derive(Default, Clone, Copy, Debug)]
pub struct Score {
    pub time_alive: f32,
    pub bonus: f32,
}

impl Score {
    pub fn total(&self) -> f32 {
        self.time_alive + self.bonus
    }
}

/// State of the game currently being played.
#[derive(Resource)]
pub struct Session {
    pub mode: GameMode,
    /// Score of the current life.
    pub life: Score,
    /// Best single life in this session (stage modes).
    pub best_life: Option<f32>,
    pub deaths: u32,
    /// Seconds since the session started (drives the Hardcore ramp).
    pub elapsed: f32,
    pub invulnerable_secs: f32,
    pub spawn_timer: Timer,
}

impl Session {
    pub fn new(mode: GameMode) -> Self {
        Self {
            mode,
            life: Score::default(),
            best_life: None,
            deaths: 0,
            elapsed: 0.,
            invulnerable_secs: 0.,
            spawn_timer: Timer::from_seconds(HARDCORE_SPAWN_INTERVAL_SECS, TimerMode::Repeating),
        }
    }

    pub fn enemy_speed_multiplier(&self) -> f32 {
        match self.mode {
            GameMode::Hardcore => (self.mode.base_speed_multiplier()
                + self.elapsed * HARDCORE_SPEED_RAMP_PER_SEC)
                .min(HARDCORE_MAX_SPEED_MULTIPLIER),
            _ => self.mode.base_speed_multiplier(),
        }
    }

    pub fn is_invulnerable(&self) -> bool {
        self.invulnerable_secs > 0.
    }
}

/// Best Hardcore time since the game was opened (not saved to disk).
#[derive(Resource, Default)]
pub struct HardcoreBest(pub Option<f32>);

/// Sent to (re)start a game in the given mode.
#[derive(Message, Clone, Copy)]
pub struct StartGame(pub GameMode);
