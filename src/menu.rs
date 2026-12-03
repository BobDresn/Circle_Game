use crate::*;

const SHADE: Color = Color::srgba(0., 0., 0., 0.6);
const PANEL_COLOR: Color = Color::srgba(0.07, 0.07, 0.09, 0.95);
const BUTTON_COLOR: Color = Color::srgb(0.16, 0.16, 0.2);
const BUTTON_SELECTED_COLOR: Color = Color::srgb(0.35, 0.18, 0.4);
const SUBTLE_TEXT: Color = Color::srgb(0.7, 0.7, 0.75);
const PANEL_WIDTH: f32 = 440.;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MenuAction {
    SinglePlayer,
    Quit,
    StartMode(GameMode),
    Back,
    Resume,
    Restart,
    MainMenu,
}

#[derive(Component)]
pub struct MenuButton {
    pub action: MenuAction,
    pub index: usize,
}

/// Which button is highlighted in the menu on screen.
#[derive(Resource, Default)]
pub struct MenuSelection(pub usize);

#[derive(Message, Clone, Copy)]
pub struct MenuActivated(pub MenuAction);

// ---------------------------------------------------------------------------
// Building blocks
// ---------------------------------------------------------------------------

/// Shaded full-window overlay holding a panel, either centered or docked to the
/// right edge so the arena stays in view. Returns the panel entity.
fn spawn_menu_panel(commands: &mut Commands, state: GameState, docked_right: bool) -> Entity {
    let root = commands
        .spawn((
            DespawnOnExit(state),
            Node {
                width: percent(100),
                height: percent(100),
                justify_content: if docked_right { JustifyContent::FlexEnd } else { JustifyContent::Center },
                align_items: if docked_right { AlignItems::Stretch } else { AlignItems::Center },
                ..default()
            },
            BackgroundColor(SHADE),
            GlobalZIndex(10),
        ))
        .id();

    commands
        .spawn((
            ChildOf(root),
            Node {
                width: px(PANEL_WIDTH),
                flex_direction: FlexDirection::Column,
                justify_content: JustifyContent::Center,
                padding: UiRect::all(px(28)),
                row_gap: px(12),
                ..default()
            },
            BackgroundColor(PANEL_COLOR),
        ))
        .id()
}

fn spawn_text(commands: &mut Commands, parent: Entity, text: impl Into<String>, size: f32, color: Color) {
    commands.spawn((
        ChildOf(parent),
        Pickable::IGNORE,
        Text::new(text),
        TextFont::from_font_size(size),
        TextColor(color),
    ));
}

fn spawn_spacer(commands: &mut Commands, parent: Entity) {
    commands.spawn((ChildOf(parent), Pickable::IGNORE, Node { height: px(8), ..default() }));
}

fn spawn_button(
    commands: &mut Commands,
    parent: Entity,
    index: usize,
    action: MenuAction,
    label: &str,
    detail: Option<&str>,
) {
    let button = commands
        .spawn((
            ChildOf(parent),
            MenuButton { action, index },
            Node {
                width: percent(100),
                flex_direction: FlexDirection::Column,
                padding: UiRect::axes(px(16), px(10)),
                row_gap: px(4),
                ..default()
            },
            BackgroundColor(BUTTON_COLOR),
        ))
        .observe(on_button_hover)
        .observe(on_button_click)
        .id();
    spawn_text(commands, button, label, 24., Color::WHITE);
    if let Some(detail) = detail {
        spawn_text(commands, button, detail, 14., SUBTLE_TEXT);
    }
}

fn spawn_hint(commands: &mut Commands, parent: Entity, hint: &str) {
    spawn_spacer(commands, parent);
    spawn_text(commands, parent, hint, 14., SUBTLE_TEXT);
}

const NAV_HINT: &str = "Mouse, or W/S + Enter";

// ---------------------------------------------------------------------------
// Screens
// ---------------------------------------------------------------------------

pub fn spawn_main_menu(mut commands: Commands) {
    let panel = spawn_menu_panel(&mut commands, GameState::MainMenu, false);
    spawn_text(&mut commands, panel, "Circle Game", 52., Color::WHITE);
    spawn_text(&mut commands, panel, "Dodge the circles. Survive as long as you can.", 16., SUBTLE_TEXT);
    spawn_spacer(&mut commands, panel);
    spawn_button(&mut commands, panel, 0, MenuAction::SinglePlayer, "Single Player", Some("Play on your own"));
    spawn_button(&mut commands, panel, 1, MenuAction::Quit, "Quit", None);
    spawn_hint(&mut commands, panel, NAV_HINT);
}

pub fn spawn_mode_select(mut commands: Commands) {
    let panel = spawn_menu_panel(&mut commands, GameState::ModeSelect, false);
    spawn_text(&mut commands, panel, "Choose a mode", 40., Color::WHITE);
    spawn_spacer(&mut commands, panel);
    let modes = [GameMode::Easy, GameMode::Normal, GameMode::Hard, GameMode::Hardcore];
    for (index, mode) in modes.into_iter().enumerate() {
        spawn_button(
            &mut commands,
            panel,
            index,
            MenuAction::StartMode(mode),
            mode.name(),
            Some(mode.description()),
        );
    }
    spawn_button(&mut commands, panel, modes.len(), MenuAction::Back, "Back", None);
    spawn_hint(&mut commands, panel, "WASD to move, Esc or P to pause");
}

pub fn spawn_pause_menu(
    mut commands: Commands,
    session: Res<Session>,
    hardcore_best: Res<HardcoreBest>,
    enemies: Query<(), With<Enemy>>,
) {
    let panel = spawn_menu_panel(&mut commands, GameState::Paused, true);
    spawn_text(&mut commands, panel, "Paused", 44., Color::WHITE);
    spawn_text(&mut commands, panel, session.mode.name(), 20., SUBTLE_TEXT);
    spawn_spacer(&mut commands, panel);

    let stats = if session.mode == GameMode::Hardcore {
        format!(
            "Time: {}\nEnemies: {}\nEnemy speed: {:.2}x\nBest: {}",
            format_time(session.life.total()),
            enemies.iter().count(),
            session.enemy_speed_multiplier(),
            format_best(hardcore_best.0),
        )
    } else {
        format!(
            "This life: {}\nBest life: {}\nDeaths: {}",
            format_time(session.life.total()),
            format_best(session.best_life),
            session.deaths,
        )
    };
    spawn_text(&mut commands, panel, stats, 18., Color::WHITE);
    spawn_spacer(&mut commands, panel);

    spawn_button(&mut commands, panel, 0, MenuAction::Resume, "Resume", None);
    spawn_button(&mut commands, panel, 1, MenuAction::Restart, "Restart", None);
    spawn_button(&mut commands, panel, 2, MenuAction::MainMenu, "Main Menu", None);
    spawn_hint(&mut commands, panel, "Esc or P to resume");
}

pub fn spawn_game_over(mut commands: Commands, session: Res<Session>, hardcore_best: Res<HardcoreBest>) {
    let panel = spawn_menu_panel(&mut commands, GameState::GameOver, false);
    let score = session.life.total();
    spawn_text(&mut commands, panel, "Game Over", 48., Color::WHITE);
    spawn_text(&mut commands, panel, format!("You survived {}", format_time(score)), 22., Color::WHITE);
    let best_line = if hardcore_best.0 == Some(score) {
        "New best this session!".to_string()
    } else {
        format!("Best this session: {}", format_best(hardcore_best.0))
    };
    spawn_text(&mut commands, panel, best_line, 18., SUBTLE_TEXT);
    spawn_spacer(&mut commands, panel);
    spawn_button(&mut commands, panel, 0, MenuAction::Restart, "Play Again", None);
    spawn_button(&mut commands, panel, 1, MenuAction::MainMenu, "Main Menu", None);
    spawn_hint(&mut commands, panel, NAV_HINT);
}

// ---------------------------------------------------------------------------
// Interaction
// ---------------------------------------------------------------------------

pub fn reset_menu_selection(mut selection: ResMut<MenuSelection>) {
    selection.0 = 0;
}

fn on_button_hover(event: On<PointerOver>, buttons: Query<&MenuButton>, mut selection: ResMut<MenuSelection>) {
    if let Ok(button) = buttons.get(event.entity) {
        selection.0 = button.index;
    }
}

fn on_button_click(event: On<PointerClick>, buttons: Query<&MenuButton>, mut activated: MessageWriter<MenuActivated>) {
    if event.button != PointerButton::Primary {
        return;
    }
    if let Ok(button) = buttons.get(event.entity) {
        activated.write(MenuActivated(button.action));
    }
}

/// Up/Down (or W/S) moves the highlight, Enter/Space activates it.
pub fn menu_keyboard_navigation(
    input: Res<ButtonInput<KeyCode>>,
    buttons: Query<&MenuButton>,
    mut selection: ResMut<MenuSelection>,
    mut activated: MessageWriter<MenuActivated>,
) {
    let count = buttons.iter().count();
    if count == 0 {
        return;
    }
    if input.any_just_pressed([KeyCode::ArrowDown, KeyCode::KeyS]) {
        selection.0 = (selection.0 + 1) % count;
    }
    if input.any_just_pressed([KeyCode::ArrowUp, KeyCode::KeyW]) {
        selection.0 = (selection.0 + count - 1) % count;
    }
    if input.any_just_pressed([KeyCode::Enter, KeyCode::NumpadEnter, KeyCode::Space]) {
        if let Some(button) = buttons.iter().find(|b| b.index == selection.0) {
            activated.write(MenuActivated(button.action));
        }
    }
}

pub fn highlight_selected_button(
    selection: Res<MenuSelection>,
    mut buttons: Query<(&MenuButton, &mut BackgroundColor)>,
) {
    for (button, mut background) in &mut buttons {
        let color = if button.index == selection.0 { BUTTON_SELECTED_COLOR } else { BUTTON_COLOR };
        if background.0 != color {
            background.0 = color;
        }
    }
}

pub fn handle_menu_actions(
    mut activated: MessageReader<MenuActivated>,
    mut next_state: ResMut<NextState<GameState>>,
    mut start: MessageWriter<StartGame>,
    mut exit: MessageWriter<AppExit>,
    session: Res<Session>,
) {
    for MenuActivated(action) in activated.read() {
        match *action {
            MenuAction::SinglePlayer => next_state.set(GameState::ModeSelect),
            MenuAction::StartMode(mode) => {
                start.write(StartGame(mode));
            }
            MenuAction::Restart => {
                start.write(StartGame(session.mode));
            }
            MenuAction::Resume => next_state.set(GameState::Running),
            MenuAction::Back | MenuAction::MainMenu => next_state.set(GameState::MainMenu),
            MenuAction::Quit => {
                exit.write(AppExit::Success);
            }
        }
    }
}
