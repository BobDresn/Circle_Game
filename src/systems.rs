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
    mut next_state: ResMut<NextState<GameState>>,
) {
    let Some(&StartGame(mode)) = starts.read().last() else {
        return;
    };

    for entity in &session_entities {
        commands.entity(entity).despawn();
    }

    let center = arena_center();
    commands.spawn((Player, InSession, Position(center), PreviousPosition(center)));
    for _ in 0..mode.starting_enemies() {
        spawn_enemy(&mut commands, center);
    }
    spawn_hud(&mut commands);

    // Brief protection so an enemy can't hit the player the moment the game starts.
    let mut session = Session::new(mode);
    session.invulnerable_secs = SPAWN_PROTECTION_SECS;
    commands.insert_resource(session);
    next_state.set(GameState::Running);
}

pub fn clear_session(mut commands: Commands, session_entities: Query<Entity, With<InSession>>) {
    for entity in &session_entities {
        commands.entity(entity).despawn();
    }
}

/// Esc / P toggles the pause menu; Esc also backs out of the mode select screen.
pub fn handle_pause_input(
    input: Res<ButtonInput<KeyCode>>,
    state: Res<State<GameState>>,
    mut next_state: ResMut<NextState<GameState>>,
) {
    if !input.any_just_pressed([KeyCode::Escape, KeyCode::KeyP]) {
        return;
    }
    match state.get() {
        GameState::Running => next_state.set(GameState::Paused),
        GameState::Paused => next_state.set(GameState::Running),
        GameState::ModeSelect => next_state.set(GameState::MainMenu),
        _ => {}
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
    mut player_query: Query<&mut Position, With<Player>>,
    input: Res<ButtonInput<KeyCode>>,
    time: Res<Time>,
) {
    let Ok(mut player) = player_query.single_mut() else {
        return;
    };
    let mut direction = Vec2::ZERO;

    if input.pressed(KeyCode::KeyW) {
        direction.y += 1.;
    }
    if input.pressed(KeyCode::KeyA) {
        direction.x -= 1.;
    }
    if input.pressed(KeyCode::KeyS) {
        direction.y -= 1.;
    }
    if input.pressed(KeyCode::KeyD) {
        direction.x += 1.;
    }

    player.0 += direction.normalize_or_zero() * ENTITY_SPEED * time.delta_secs();
    player.0.x = player.0.x.clamp(ENTITY_SIZE, ARENA_WIDTH - ENTITY_SIZE);
    player.0.y = player.0.y.clamp(ENTITY_SIZE, ARENA_HEIGHT - ENTITY_SIZE);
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

/// Advances the clock, respawn protection and (in Hardcore) enemy spawning.
pub fn tick_session(
    mut commands: Commands,
    mut session: ResMut<Session>,
    time: Res<Time>,
    player_query: Query<&Position, With<Player>>,
    enemy_query: Query<(), With<Enemy>>,
) {
    let dt = time.delta_secs();
    session.life.time_alive += dt;
    session.elapsed += dt;
    session.invulnerable_secs = (session.invulnerable_secs - dt).max(0.);

    if session.mode == GameMode::Hardcore {
        session.spawn_timer.tick(Duration::from_secs_f32(dt));
        if session.spawn_timer.just_finished() && enemy_query.iter().count() < MAX_ENEMIES {
            let avoid = player_query.single().map(|p| p.0).unwrap_or(arena_center());
            spawn_enemy(&mut commands, avoid);
        }
    }
}

pub fn check_collisions(
    mut player_query: Query<(&mut Position, &mut PreviousPosition), With<Player>>,
    enemy_query: Query<&Position, (With<Enemy>, Without<Player>)>,
    mut session: ResMut<Session>,
    mut hardcore_best: ResMut<HardcoreBest>,
    mut next_state: ResMut<NextState<GameState>>,
) {
    if session.is_invulnerable() {
        return;
    }
    let Ok((mut player, mut previous)) = player_query.single_mut() else {
        return;
    };

    let hit = enemy_query
        .iter()
        .any(|enemy| check_circle_collision(player.0, enemy.0));
    if !hit {
        return;
    }

    let life_score = session.life.total();
    if session.mode.respawns() {
        // Stage modes: record this life and respawn in the middle.
        session.best_life = Some(session.best_life.map_or(life_score, |b| b.max(life_score)));
        session.deaths += 1;
        session.life = Score::default();
        session.invulnerable_secs = SPAWN_PROTECTION_SECS;
        player.0 = arena_center();
        previous.0 = arena_center();
    } else {
        // Hardcore: one life.
        hardcore_best.0 = Some(hardcore_best.0.map_or(life_score, |b| b.max(life_score)));
        next_state.set(GameState::GameOver);
    }
}
