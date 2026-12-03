use crate::*;

#[derive(Component)]
pub struct Player;

pub fn draw_player(
    mut gizmos: Gizmos,
    player_query: Query<(&Position, &PreviousPosition), With<Player>>,
    fixed: Res<Time<Fixed>>,
    real: Res<Time<Real>>,
    session: Res<Session>,
) {
    // Blink while invulnerable after a respawn.
    let faded = session.is_invulnerable() && ((real.elapsed_secs() * 10.) as u32).is_multiple_of(2);
    let color = if faded { Color::srgba(1., 1., 1., 0.25) } else { Color::WHITE };

    for (position, previous) in &player_query {
        gizmos.circle_2d(interpolated(position, previous, &fixed), ENTITY_SIZE, color);
    }
}
