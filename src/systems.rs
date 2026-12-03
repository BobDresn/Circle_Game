use std::time::Duration;

use bevy::camera::ScalingMode;

use crate::*;

const ARENA_COLOR: Color = Color::srgb(0.12, 0.12, 0.14);
const ARENA_BORDER_COLOR: Color = Color::srgb(0.35, 0.35, 0.4);

pub fn setup(mut commands: Commands) {
    let center = arena_center();

    // The camera always shows the whole arena; extra window space becomes bars.
    commands.spawn((
        Camera2d,
        Projection::Orthographic(OrthographicProjection {
            scaling_mode: ScalingMode::AutoMin {
                min_width: ARENA_WIDTH,
                min_height: ARENA_HEIGHT,
            },
            ..OrthographicProjection::default_2d()
        }),
        Transform::from_xyz(center.x, center.y, 0.),
    ));

    // Arena floor.
    commands.spawn((
        Sprite::from_color(ARENA_COLOR, Vec2::new(ARENA_WIDTH, ARENA_HEIGHT)),
        Transform::from_xyz(center.x, center.y, -1.),
    ));
}

pub fn draw_arena_border(mut gizmos: Gizmos) {
    gizmos.rect_2d(arena_center(), Vec2::new(ARENA_WIDTH, ARENA_HEIGHT), ARENA_BORDER_COLOR);
}

/// Clears any previous game and starts a new one when a `StartGame` message arrives.
pub fn start_game(
    mut commands: Commands,
    mut starts: MessageReader<StartGame>,
    session_entities: Query<Entity, With<InSession>>,
    setup: Res<MatchSetup>,
    mut next_state: ResMut<NextState<GameState>>,
) {
    let Some(&StartGame(mode)) = starts.read().last() else {
        return;
    };

    for entity in &session_entities {
        commands.entity(entity).despawn();
    }

    let spawn_points = player_spawn_points(setup.local_players);
    for (index, spawn) in spawn_points.iter().enumerate() {
        spawn_local_player(&mut commands, index, setup.local_players, *spawn);
    }
    for _ in 0..mode.starting_enemies() {
        spawn_enemy(&mut commands, &spawn_points);
    }
    spawn_hud(&mut commands);
    spawn_scoreboard(&mut commands, mode, setup.local_players);

    commands.insert_resource(Session::new(mode));
    next_state.set(GameState::Running);
}

pub fn clear_session(mut commands: Commands, session_entities: Query<Entity, With<InSession>>) {
    for entity in &session_entities {
        commands.entity(entity).despawn();
    }
}

/// The screen that "Back" / Esc returns to from a menu screen, if any.
pub fn previous_screen(state: GameState, setup: &MatchSetup) -> Option<GameState> {
    match state {
        GameState::MultiplayerSelect => Some(GameState::MainMenu),
        GameState::ModeSelect if setup.is_single_player() => Some(GameState::MainMenu),
        GameState::ModeSelect => Some(GameState::MultiplayerSelect),
        _ => None,
    }
}

/// Esc / P toggles the pause menu; Esc also backs out of menu screens.
pub fn handle_pause_input(
    input: Res<ButtonInput<KeyCode>>,
    state: Res<State<GameState>>,
    setup: Res<MatchSetup>,
    mut next_state: ResMut<NextState<GameState>>,
) {
    if !input.any_just_pressed([KeyCode::Escape, KeyCode::KeyP]) {
        return;
    }
    match state.get() {
        GameState::Running => next_state.set(GameState::Paused),
        GameState::Paused => next_state.set(GameState::Running),
        other => {
            if let Some(previous) = previous_screen(*other, &setup) {
                next_state.set(previous);
            }
        }
    }
}

pub fn pause_time(mut time: ResMut<Time<Virtual>>) {
    time.pause();
}

pub fn unpause_time(mut time: ResMut<Time<Virtual>>) {
    time.unpause();
}

// ---------------------------------------------------------------------------
// Simulation: these run on the fixed tick (FixedUpdate) while playing.
// ---------------------------------------------------------------------------

pub fn store_previous_positions(mut query: Query<(&Position, &mut PreviousPosition)>) {
    for (position, mut previous) in &mut query {
        previous.0 = position.0;
    }
}

pub fn player_movement(
    mut players: Query<(&PlayerInput, &mut Position), ActivePlayer>,
    time: Res<Time>,
) {
    for (input, mut position) in &mut players {
        position.0 += input.direction * ENTITY_SPEED * time.delta_secs();
        position.0.x = position.0.x.clamp(ENTITY_SIZE, ARENA_WIDTH - ENTITY_SIZE);
        position.0.y = position.0.y.clamp(ENTITY_SIZE, ARENA_HEIGHT - ENTITY_SIZE);
    }
}

pub fn enemy_movement(
    mut enemy_query: Query<(&mut Position, &mut Velocity), With<Enemy>>,
    time: Res<Time>,
    session: Res<Session>,
) {
    let speed = ENTITY_SPEED * session.enemy_speed_multiplier();

    for (mut position, mut velocity) in &mut enemy_query {
        position.0 += velocity.0 * speed * time.delta_secs();

        // Bounce off the arena walls.
        if position.0.x < ENTITY_SIZE {
            velocity.0.x = velocity.0.x.abs();
        } else if position.0.x > ARENA_WIDTH - ENTITY_SIZE {
            velocity.0.x = -velocity.0.x.abs();
        }
        if position.0.y < ENTITY_SIZE {
            velocity.0.y = velocity.0.y.abs();
        } else if position.0.y > ARENA_HEIGHT - ENTITY_SIZE {
            velocity.0.y = -velocity.0.y.abs();
        }
        position.0.x = position.0.x.clamp(ENTITY_SIZE, ARENA_WIDTH - ENTITY_SIZE);
        position.0.y = position.0.y.clamp(ENTITY_SIZE, ARENA_HEIGHT - ENTITY_SIZE);
    }
}

/// Advances the clocks, spawn protection and (in Hardcore) enemy spawning.
pub fn tick_session(
    mut commands: Commands,
    mut session: ResMut<Session>,
    time: Res<Time>,
    mut players: Query<(&Position, &mut PlayerStats, &mut SpawnProtection), ActivePlayer>,
    enemy_query: Query<(), With<Enemy>>,
) {
    let dt = time.delta_secs();
    session.elapsed += dt;

    for (_, mut stats, mut protection) in &mut players {
        stats.life.time_alive += dt;
        protection.0 = (protection.0 - dt).max(0.);
    }

    if session.mode == GameMode::Hardcore {
        session.spawn_timer.tick(Duration::from_secs_f32(dt));
        if session.spawn_timer.just_finished() && enemy_query.iter().count() < MAX_ENEMIES {
            let avoid: Vec<Vec2> = players.iter().map(|(position, _, _)| position.0).collect();
            spawn_enemy(&mut commands, &avoid);
        }
    }
}

pub fn check_collisions(
    mut commands: Commands,
    mut players: Query<
        (Entity, &mut Position, &mut PreviousPosition, &mut PlayerStats, &mut SpawnProtection, &SpawnPoint),
        ActivePlayer,
    >,
    enemy_query: Query<&Position, (With<Enemy>, Without<Player>)>,
    session: Res<Session>,
    setup: Res<MatchSetup>,
    mut hardcore_best: ResMut<HardcoreBest>,
    mut next_state: ResMut<NextState<GameState>>,
) {
    if players.is_empty() {
        return;
    }
    let mut still_playing = 0;

    for (entity, mut position, mut previous, mut stats, mut protection, spawn) in &mut players {
        let hit = !protection.is_active()
            && enemy_query
                .iter()
                .any(|enemy| check_circle_collision(position.0, enemy.0));
        if !hit {
            still_playing += 1;
            continue;
        }

        if session.mode.respawns() {
            // Stage modes: record this life and respawn at this player's spawn point.
            stats.record_death();
            protection.0 = SPAWN_PROTECTION_SECS;
            position.0 = spawn.0;
            previous.0 = spawn.0;
            still_playing += 1;
        } else {
            // Hardcore: this player is out and watches the rest.
            commands.entity(entity).insert(Eliminated);
            if setup.is_single_player() {
                let score = stats.life.total();
                hardcore_best.0 = Some(hardcore_best.0.map_or(score, |best| best.max(score)));
            }
        }
    }

    if still_playing == 0 {
        next_state.set(GameState::GameOver);
    }
}
