use bevy::{
    dev_tools::fps_overlay::{FpsOverlayConfig, FpsOverlayPlugin},
    prelude::*,
    window::{PresentMode, PrimaryWindow},
};

pub mod gamestate;
pub mod resources;
pub mod systems;
pub mod utilities;
pub mod player;
pub mod enemy;
pub mod ui;

use crate::gamestate::*;
use crate::resources::*;
use crate::systems::*;
use crate::utilities::*;
use crate::player::*;
use crate::enemy::*;
use crate::ui::*;

const ENTITY_SIZE: f32 = 10.;
const ENTITY_SPEED: f32 = 500.;

fn main() {
    App::new()
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "Game".into(),
                present_mode: PresentMode::AutoNoVsync,
                ..default()
            }),
            ..default()
        }))
        .add_plugins(FpsOverlayPlugin {
            config: FpsOverlayConfig {
                text_config: TextFont::from_font_size(16.),
                ..default()
            },
        })
        .insert_resource(EnemySpawnTimer(Timer::from_seconds(3., TimerMode::Repeating)))
        .init_state::<GameState>()
        .add_systems(Startup, (setup_window, setup, setup_enemy_pool, enemy_spawn).chain())
        .add_systems(PreUpdate, handle_input)
        .add_systems(PreUpdate, (player_movement, enemy_movement, check_collisions).chain().run_if(in_state(GameState::Running)))
        .add_systems(Update, (draw_player, draw_enemies).chain())
        .add_systems(Update, enemy_spawn_timer.run_if(in_state(GameState::Running)))
        .add_systems(OnEnter(GameState::Start), spawn_start_screen)
        .add_systems(OnEnter(GameState::Paused), spawn_pause_screen)
        .add_systems(OnEnter(GameState::GameOver), spawn_game_over_screen)
        .run();
}
