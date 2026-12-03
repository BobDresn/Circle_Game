use crate::*;

#[derive(Component)]
pub struct Enemy;

#[derive(Component)]
pub struct Alive;

#[derive(Component)]
pub struct Velocity {
    pub value: Vec3,
}

pub fn draw_enemies(mut gizmos: Gizmos,
    enemy_query: Query<&Transform, (With<Enemy>, With<Alive>)>
){
    for transform in &enemy_query {
        gizmos.circle_2d(
            transform.translation.truncate(),
            ENTITY_SIZE,
            Color::srgb(1., 0., 1.),
        );
    }
}
