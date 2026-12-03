use rand::RngExt;

use crate::*;

#[derive(Component)]
pub struct Enemy;

/// Direction of travel (unit length). Speed comes from the session.
#[derive(Component)]
pub struct Velocity(pub Vec2);

/// Spawns an enemy at a random spot in the arena, away from every point in `avoid`.
pub fn spawn_enemy(commands: &mut Commands, avoid: &[Vec2]) {
    let mut rng = rand::rng();
    let mut position = Vec2::ZERO;
    for _ in 0..30 {
        position = Vec2::new(
            rng.random_range(ENTITY_SIZE..ARENA_WIDTH - ENTITY_SIZE),
            rng.random_range(ENTITY_SIZE..ARENA_HEIGHT - ENTITY_SIZE),
        );
        if avoid.iter().all(|point| position.distance(*point) >= SAFE_SPAWN_DISTANCE) {
            break;
        }
    }
    let angle = rng.random_range(0. ..std::f32::consts::TAU);

    commands.spawn((
        Enemy,
        InSession,
        Position(position),
        PreviousPosition(position),
        Velocity(Vec2::from_angle(angle)),
    ));
}

pub fn draw_enemies(
    mut gizmos: Gizmos,
    enemy_query: Query<(&Position, &PreviousPosition), With<Enemy>>,
    fixed: Res<Time<Fixed>>,
) {
    for (position, previous) in &enemy_query {
        gizmos.circle_2d(
            interpolated(position, previous, &fixed),
            ENTITY_SIZE,
            Color::srgb(1., 0., 1.),
        );
    }
}
