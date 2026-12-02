use bevy::prelude::*;

use crate::gamestate::GameState;

/// Spawns a full-screen overlay with a title and a hint line.
/// The overlay is automatically despawned when leaving `state`.
fn spawn_overlay(commands: &mut Commands, state: GameState, title: &str, hint: &str) {
    commands
        .spawn((
            DespawnOnExit(state),
            Node {
                width: percent(100),
                height: percent(100),
                flex_direction: FlexDirection::Column,
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                row_gap: px(16),
                ..default()
            },
            BackgroundColor(Color::srgba(0., 0., 0., 0.5)),
            GlobalZIndex(10),
        ))
        .with_children(|parent| {
            parent.spawn((
                Text::new(title),
                TextFont::from_font_size(64.),
                TextColor(Color::WHITE),
            ));
            parent.spawn((
                Text::new(hint),
                TextFont::from_font_size(24.),
                TextColor(Color::srgb(0.8, 0.8, 0.8)),
            ));
        });
}

pub fn spawn_start_screen(mut commands: Commands) {
    spawn_overlay(
        &mut commands,
        GameState::Start,
        "Circle Game",
        "Press Space to start  -  WASD to move  -  Esc / P to pause",
    );
}

pub fn spawn_pause_screen(mut commands: Commands) {
    spawn_overlay(
        &mut commands,
        GameState::Paused,
        "Paused",
        "Press Esc, P or Space to resume",
    );
}

pub fn spawn_game_over_screen(mut commands: Commands) {
    spawn_overlay(
        &mut commands,
        GameState::GameOver,
        "Game Over",
        "Press Space to play again",
    );
}
