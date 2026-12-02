use crate::*;

#[derive(Component)]
pub struct Player;

pub fn draw_player(
    mut gizmos: Gizmos,
    player_query: Query<&Transform, With<Player>>,
){
    for transform in &player_query {
        gizmos.circle_2d(
            transform.translation.truncate(),
            ENTITY_SIZE,
            Color::WHITE,
        );
    }
}
