//! Everything about a player lives on the player's entity, so the game works
//! the same with one player, two on one keyboard, or (later) players over the
//! network. Movement only ever reads `PlayerInput`; on this computer it is
//! filled from the keyboard, and later the network can fill it for remote players.

use crate::*;

#[derive(Component)]
pub struct Player;

/// Stable player number. Starts at 1. Meant to stay the same if a player
/// reconnects later, so their stats can be given back.
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct PlayerId(pub u32);

#[derive(Component)]
pub struct PlayerName(pub String);

#[derive(Component, Clone, Copy)]
pub struct PlayerColor(pub Color);

/// Which way the player wants to move this tick (unit length or zero).
#[derive(Component, Default)]
pub struct PlayerInput {
    pub direction: Vec2,
}

/// Scores for one player in the current game.
#[derive(Component, Default)]
pub struct PlayerStats {
    /// Score of the current life.
    pub life: Score,
    /// Best single life so far (stage modes).
    pub best_life: Option<f32>,
    pub deaths: u32,
}

impl PlayerStats {
    /// Records the current life as finished and starts a new one.
    pub fn record_death(&mut self) {
        let score = self.life.total();
        self.best_life = Some(self.best_life.map_or(score, |best| best.max(score)));
        self.deaths += 1;
        self.life = Score::default();
    }

    /// The number the scoreboard ranks players by.
    pub fn ranking_score(&self, mode: GameMode) -> f32 {
        match mode {
            GameMode::Hardcore => self.life.total(),
            _ => self.best_life.unwrap_or(0.).max(self.life.total()),
        }
    }
}

/// Seconds of invulnerability left (after spawning or respawning).
#[derive(Component)]
pub struct SpawnProtection(pub f32);

impl SpawnProtection {
    pub fn is_active(&self) -> bool {
        self.0 > 0.
    }
}

/// Where this player starts and respawns.
#[derive(Component, Clone, Copy)]
pub struct SpawnPoint(pub Vec2);

/// Hardcore: this player is out and is watching the others.
#[derive(Component)]
pub struct Eliminated;

/// Query filter for players still in the arena.
pub type ActivePlayer = (With<Player>, Without<Eliminated>);

/// Keys that control this player on this computer. Remote players
/// (once networking exists) won't have this component.
#[derive(Component, Clone, Copy)]
pub enum LocalControls {
    /// Single player: WASD or the arrow keys.
    WasdOrArrows,
    Wasd,
    Arrows,
}

const WASD: [KeyCode; 4] = [KeyCode::KeyW, KeyCode::KeyA, KeyCode::KeyS, KeyCode::KeyD];
const ARROWS: [KeyCode; 4] = [KeyCode::ArrowUp, KeyCode::ArrowLeft, KeyCode::ArrowDown, KeyCode::ArrowRight];

impl LocalControls {
    /// Key sets as [up, left, down, right].
    fn key_sets(self) -> &'static [[KeyCode; 4]] {
        match self {
            LocalControls::WasdOrArrows => &[WASD, ARROWS],
            LocalControls::Wasd => &[WASD],
            LocalControls::Arrows => &[ARROWS],
        }
    }
}

const PLAYER_COLORS: [Color; 2] = [Color::WHITE, Color::srgb(0.3, 0.85, 1.)];

/// Where each player starts, spread out side by side around the middle.
pub fn player_spawn_points(count: usize) -> Vec<Vec2> {
    let center = arena_center();
    let spacing = 120.;
    (0..count)
        .map(|i| center + Vec2::X * (i as f32 - (count as f32 - 1.) / 2.) * spacing)
        .collect()
}

/// Spawns local player number `index` (0-based) out of `local_players`.
pub fn spawn_local_player(commands: &mut Commands, index: usize, local_players: usize, spawn: Vec2) {
    let id = PlayerId(index as u32 + 1);
    let controls = match (local_players, index) {
        (1, _) => LocalControls::WasdOrArrows,
        (_, 0) => LocalControls::Wasd,
        _ => LocalControls::Arrows,
    };
    commands.spawn((
        Player,
        InSession,
        id,
        PlayerName(format!("Player {}", id.0)),
        PlayerColor(PLAYER_COLORS[index % PLAYER_COLORS.len()]),
        controls,
        PlayerInput::default(),
        PlayerStats::default(),
        SpawnProtection(SPAWN_PROTECTION_SECS),
        SpawnPoint(spawn),
        Position(spawn),
        PreviousPosition(spawn),
    ));
}

/// Fills `PlayerInput` for players controlled from this keyboard.
pub fn read_local_input(
    input: Res<ButtonInput<KeyCode>>,
    mut players: Query<(&LocalControls, &mut PlayerInput)>,
) {
    for (controls, mut player_input) in &mut players {
        let mut direction = Vec2::ZERO;
        for [up, left, down, right] in controls.key_sets() {
            if input.pressed(*up) {
                direction.y += 1.;
            }
            if input.pressed(*left) {
                direction.x -= 1.;
            }
            if input.pressed(*down) {
                direction.y -= 1.;
            }
            if input.pressed(*right) {
                direction.x += 1.;
            }
        }
        player_input.direction = direction.normalize_or_zero();
    }
}

pub fn draw_players(
    mut gizmos: Gizmos,
    players: Query<(&Position, &PreviousPosition, &PlayerColor, &SpawnProtection), ActivePlayer>,
    fixed: Res<Time<Fixed>>,
    real: Res<Time<Real>>,
) {
    let blink_off = ((real.elapsed_secs() * 10.) as u32).is_multiple_of(2);

    for (position, previous, color, protection) in &players {
        // Blink while protected after (re)spawning.
        let color = if protection.is_active() && blink_off {
            color.0.with_alpha(0.25)
        } else {
            color.0
        };
        gizmos.circle_2d(interpolated(position, previous, &fixed), ENTITY_SIZE, color);
    }
}
