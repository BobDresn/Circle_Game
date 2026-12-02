use rand::RngExt;

use crate::*;

pub fn setup_window(
    mut commands: Commands,
    query: Query<&Window, With<PrimaryWindow>>,
) {
    let Ok(window) = query.single() else {
        return;
    };
    commands.insert_resource(WindowDimensions {
        width: window.width(),
        height: window.height(),
    });
}

pub fn setup(
    mut commands: Commands,
    window: Res<WindowDimensions>,
) {
    let center = Vec2::new(window.width / 2., window.height / 2.);

    //Camera
    commands.spawn((
        Camera2d,
        Transform::from_xyz(center.x, center.y, 999.9),
    ));

    //Player
    commands.spawn((
        Player,
        Transform::from_translation(Vec3::new(center.x, center.y, 0.)),
    ));
}

pub fn setup_enemy_pool(
    mut commands: Commands,
    window: Res<WindowDimensions>,
) {
    let mut rng = rand::rng();

    for _ in 0..100 {
        commands.spawn((
            Enemy,
            Velocity {
                value: Vec3::new(
                    rng.random_range(0. .. window.width),
                    rng.random_range(0. .. window.height),
                    0.,
                )
            },
            Transform::from_translation(Vec3::new(
                rng.random_range(-1000. ..=1000.),
                rng.random_range(-1000. ..=1000.),
                0.,
            )),
        ));
    }
}

pub fn enemy_spawn(
    mut commands: Commands,
    enemy_query: Query<Entity, (With<Enemy>, Without<Alive>)>,
) {
    if let Some(entity) = enemy_query.iter().next() {
        commands.entity(entity).insert(Alive);
    }
}

pub fn enemy_spawn_timer(
    commands: Commands,
    enemy_query: Query<Entity, (With<Enemy>, Without<Alive>)>,
    time: Res<Time>,
    mut timer: ResMut<EnemySpawnTimer>,
) {
    timer.0.tick(time.delta());

    if timer.0.just_finished() {
        enemy_spawn(commands, enemy_query);
    }
}

pub fn player_movement(
    mut player_query: Query<&mut Transform, With<Player>>,
    input: Res<ButtonInput<KeyCode>>,
    time: Res<Time>,
    window: Res<WindowDimensions>,
) {
    let Ok(mut player) = player_query.single_mut() else {
        return;
    };
    let mut direction = Vec3::ZERO;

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

    player.translation += direction.normalize_or_zero() * ENTITY_SPEED * time.delta_secs();

    player.translation.x = player.translation.x.clamp(0., window.width);
    player.translation.y = player.translation.y.clamp(0., window.height);
}

pub fn enemy_movement(
    mut enemy_query: Query<(&mut Transform, &mut Velocity), With<Alive>>,
    time: Res<Time>,
    window: Res<WindowDimensions>,
) {
    for (mut transform, mut velocity) in &mut enemy_query {
        velocity.value = velocity.value.normalize_or_zero();
        transform.translation += velocity.value * ENTITY_SPEED * time.delta_secs();

        if transform.translation.x > window.width || transform.translation.x < 0. {
            velocity.value.x *= -1.;
        }
        if transform.translation.y > window.height || transform.translation.y < 0. {
            velocity.value.y *= -1.;
        }
        transform.translation.x = transform.translation.x.clamp(0., window.width);
        transform.translation.y = transform.translation.y.clamp(0., window.height);
    }
}

/// Space starts / restarts the game; Space, Escape or P toggle pause.
pub fn handle_input(
    commands: Commands,
    enemy_query: Query<Entity, (With<Enemy>, Without<Alive>)>,
    alive_enemy_query: Query<Entity, (With<Enemy>, With<Alive>)>,
    mut next_state: ResMut<NextState<GameState>>,
    timer: ResMut<EnemySpawnTimer>,
    input: Res<ButtonInput<KeyCode>>,
    state: Res<State<GameState>>,
) {
    let space = input.just_pressed(KeyCode::Space);
    let pause = input.any_just_pressed([KeyCode::Escape, KeyCode::KeyP]);

    match state.get() {
        GameState::Start if space => next_state.set(GameState::Running),
        GameState::Running if space || pause => next_state.set(GameState::Paused),
        GameState::Paused if space || pause => next_state.set(GameState::Running),
        GameState::GameOver if space => reset(commands, enemy_query, alive_enemy_query, next_state, timer),
        _ => {}
    }
}

pub fn check_collisions(
    player_query: Query<&Transform, With<Player>>,
    enemy_query: Query<&Transform, With<Alive>>,
    mut next_state: ResMut<NextState<GameState>>,
) {
    let Ok(player_transform) = player_query.single() else {
        return;
    };
    let player_center = player_transform.translation.truncate();

    for transform in &enemy_query {
        if check_circle_collision(player_center, transform.translation.truncate()) {
            next_state.set(GameState::GameOver);
            return;
        }
    }
}

pub fn reset(
    mut commands: Commands,
    enemy_query: Query<Entity, (With<Enemy>, Without<Alive>)>,
    alive_enemy_query: Query<Entity, (With<Enemy>, With<Alive>)>,
    mut next_state: ResMut<NextState<GameState>>,
    mut timer: ResMut<EnemySpawnTimer>,
) {
    for entity in &alive_enemy_query {
        commands.entity(entity).remove::<Alive>();
    }
    timer.0.reset();
    next_state.set(GameState::Running);
    enemy_spawn(commands, enemy_query);
}
