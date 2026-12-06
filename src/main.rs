use bevy::{
    dev_tools::{
        fps_overlay::{FpsOverlayConfig, FpsOverlayPlugin},
        render_debug::RenderDebugOverlayPlugin,
    },
    prelude::*,
    window::PresentMode,
};

pub mod gamestate;
pub mod resources;
pub mod systems;
pub mod utilities;
pub mod player;
pub mod enemy;
pub mod ui;
pub mod menu;

use crate::gamestate::*;
use crate::resources::*;
use crate::systems::*;
use crate::utilities::*;
use crate::player::*;
use crate::enemy::*;
use crate::ui::*;
use crate::menu::*;

const ENTITY_SIZE: f32 = 10.;
const ENTITY_SPEED: f32 = 500.;
/// Simulation ticks per second. Fast enough that circles can't skip past each other.
const SIMULATION_HZ: f64 = 120.;

fn main() {
    App::new()
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "Circle Game".into(),
                present_mode: PresentMode::AutoNoVsync,
                // Web only: make the canvas fill its parent (the portfolio's iframe).
                // Ignored by native builds.
                fit_canvas_to_parent: true,
                ..default()
            }),
            ..default()
        })
        // render_dev_tools (needed for the FPS overlay) also adds this debug overlay,
        // which requires 3D rendering parts this 2D-only build leaves out and
        // crashes at startup. The game doesn't use it.
        .disable::<RenderDebugOverlayPlugin>())
        .add_plugins(FpsOverlayPlugin {
            config: FpsOverlayConfig {
                text_config: TextFont::from_font_size(16.),
                ..default()
            },
        })
        .insert_resource(ClearColor(Color::BLACK))
        .insert_resource(Time::<Fixed>::from_hz(SIMULATION_HZ))
        .insert_resource(Session::new(GameMode::Normal))
        .init_resource::<MatchSetup>()
        .init_resource::<HardcoreBest>()
        .init_resource::<MenuSelection>()
        .init_state::<GameState>()
        .add_message::<StartGame>()
        .add_message::<MenuActivated>()
        .add_systems(Startup, setup)
        // Simulation, on a fixed tick so it behaves the same at any frame rate.
        .add_systems(
            FixedUpdate,
            (
                store_previous_positions,
                read_local_input,
                player_movement,
                enemy_movement,
                tick_session,
                check_collisions,
            )
                .chain()
                .run_if(in_state(GameState::Running)),
        )
        // Input, menus and drawing, every frame.
        .add_systems(
            Update,
            (
                handle_pause_input,
                menu_keyboard_navigation,
                handle_menu_actions,
                start_game,
                highlight_selected_button,
                update_hud,
                update_scoreboard,
            )
                .chain(),
        )
        .add_systems(Update, (draw_arena_border, draw_players, draw_enemies))
        .add_systems(OnEnter(GameState::MainMenu), (clear_session, spawn_main_menu, reset_menu_selection))
        .add_systems(OnEnter(GameState::MultiplayerSelect), (spawn_multiplayer_menu, reset_menu_selection))
        .add_systems(OnEnter(GameState::ModeSelect), (spawn_mode_select, reset_menu_selection))
        .add_systems(OnEnter(GameState::Paused), (spawn_pause_menu, reset_menu_selection, pause_time))
        .add_systems(OnExit(GameState::Paused), unpause_time)
        .add_systems(OnEnter(GameState::GameOver), (spawn_game_over, reset_menu_selection))
        .run();
}
