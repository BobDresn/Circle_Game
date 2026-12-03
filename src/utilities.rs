use bevy::prelude::*;

use crate::ENTITY_SIZE;

/// Position in the arena, updated on the fixed simulation tick.
#[derive(Component, Clone, Copy)]
pub struct Position(pub Vec2);

/// Position on the previous tick, used to draw smoothly between ticks.
#[derive(Component, Clone, Copy)]
pub struct PreviousPosition(pub Vec2);

/// Where to draw an entity this frame, between its last two simulated positions.
pub fn interpolated(position: &Position, previous: &PreviousPosition, fixed: &Time<Fixed>) -> Vec2 {
    previous.0.lerp(position.0, fixed.overstep_fraction())
}

pub fn check_circle_collision(a: Vec2, b: Vec2) -> bool {
    let distance_squared = (a - b).length_squared();
    let radius_sum = ENTITY_SIZE * 2.;
    distance_squared < radius_sum * radius_sum
}
