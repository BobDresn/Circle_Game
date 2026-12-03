use crate::*;

const SCOREBOARD_BACKGROUND: Color = Color::srgb(0.06, 0.06, 0.08);
const HEADER_TEXT: Color = Color::srgb(0.6, 0.6, 0.65);
const OUT_TEXT: Color = Color::srgb(0.45, 0.45, 0.5);

pub fn format_time(secs: f32) -> String {
    format!("{secs:.1}s")
}

pub fn format_best(best: Option<f32>) -> String {
    best.map_or_else(|| "-".to_string(), format_time)
}

// ---------------------------------------------------------------------------
// HUD: the clock at the top of the screen
// ---------------------------------------------------------------------------

#[derive(Component)]
pub struct HudTime;

#[derive(Component)]
pub struct HudInfo;

pub fn spawn_hud(commands: &mut Commands) {
    let root = commands
        .spawn((
            InSession,
            Pickable::IGNORE,
            Node {
                width: percent(100),
                position_type: PositionType::Absolute,
                top: px(12),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                ..default()
            },
        ))
        .id();
    commands.spawn((
        ChildOf(root),
        HudTime,
        Pickable::IGNORE,
        Text::new("0.0s"),
        TextFont::from_font_size(40.),
        TextColor(Color::WHITE),
    ));
    commands.spawn((
        ChildOf(root),
        HudInfo,
        Pickable::IGNORE,
        Text::new(""),
        TextFont::from_font_size(16.),
        TextColor(Color::srgb(0.75, 0.75, 0.8)),
    ));
}

/// Single player: the big number is your current life.
/// With more players it is the game clock; each player's times are on the scoreboard.
pub fn update_hud(
    session: Res<Session>,
    players: Query<&PlayerStats, With<Player>>,
    enemies: Query<(), With<Enemy>>,
    mut time_text: Query<&mut Text, (With<HudTime>, Without<HudInfo>)>,
    mut info_text: Query<&mut Text, (With<HudInfo>, Without<HudTime>)>,
) {
    let single_player = players.iter().count() == 1;
    let clock = match players.single() {
        Ok(stats) if single_player => stats.life.total(),
        _ => session.elapsed,
    };
    for mut text in &mut time_text {
        text.0 = format_time(clock);
    }

    let mut info = session.mode.name().to_string();
    if !single_player {
        info.push_str("  |  Game time");
    }
    if session.mode == GameMode::Hardcore {
        info.push_str(&format!(
            "  |  Enemies {}  |  Speed {:.2}x",
            enemies.iter().count(),
            session.enemy_speed_multiplier()
        ));
    }
    for mut text in &mut info_text {
        text.0.clone_from(&info);
    }
}

// ---------------------------------------------------------------------------
// Scoreboard: always visible during a game, one row per player, best first
// ---------------------------------------------------------------------------

/// A cell in the scoreboard. `rank` 0 is the top row.
#[derive(Component)]
pub struct ScoreboardCell {
    pub rank: usize,
    pub column: usize,
}

fn scoreboard_columns(mode: GameMode) -> &'static [(&'static str, f32)] {
    match mode {
        GameMode::Hardcore => &[("Player", 110.), ("Time", 70.), ("Status", 70.)],
        _ => &[("Player", 110.), ("Life", 70.), ("Best", 70.), ("Deaths", 70.)],
    }
}

fn spawn_scoreboard_row(commands: &mut Commands, parent: Entity) -> Entity {
    commands
        .spawn((ChildOf(parent), Pickable::IGNORE, Node { flex_direction: FlexDirection::Row, ..default() }))
        .id()
}

fn spawn_scoreboard_cell(commands: &mut Commands, row: Entity, width: f32, text: &str, color: Color) -> Entity {
    let cell = commands
        .spawn((ChildOf(row), Pickable::IGNORE, Node { width: px(width), ..default() }))
        .id();
    commands
        .spawn((
            ChildOf(cell),
            Pickable::IGNORE,
            Text::new(text),
            TextFont::from_font_size(16.),
            TextColor(color),
        ))
        .id()
}

pub fn spawn_scoreboard(commands: &mut Commands, mode: GameMode, player_count: usize) {
    let root = commands
        .spawn((
            InSession,
            Pickable::IGNORE,
            Node {
                position_type: PositionType::Absolute,
                left: px(8),
                top: px(60),
                flex_direction: FlexDirection::Column,
                padding: UiRect::axes(px(12), px(10)),
                row_gap: px(6),
                ..default()
            },
            BackgroundColor(SCOREBOARD_BACKGROUND),
            // Above the menu shade, so it stays readable in the pause and game over screens.
            GlobalZIndex(20),
        ))
        .id();

    let columns = scoreboard_columns(mode);
    let header = spawn_scoreboard_row(commands, root);
    for (title, width) in columns {
        spawn_scoreboard_cell(commands, header, *width, title, HEADER_TEXT);
    }
    for rank in 0..player_count {
        let row = spawn_scoreboard_row(commands, root);
        for (column, (_, width)) in columns.iter().enumerate() {
            let text = spawn_scoreboard_cell(commands, row, *width, "", Color::WHITE);
            commands.entity(text).insert(ScoreboardCell { rank, column });
        }
    }
}

/// Players sorted best first for the current mode.
pub fn ranked_players<'a>(
    players: impl Iterator<Item = (&'a PlayerName, &'a PlayerColor, &'a PlayerStats, bool)>,
    mode: GameMode,
) -> Vec<(&'a PlayerName, &'a PlayerColor, &'a PlayerStats, bool)> {
    let mut ranked: Vec<_> = players.collect();
    ranked.sort_by(|a, b| b.2.ranking_score(mode).total_cmp(&a.2.ranking_score(mode)));
    ranked
}

pub fn update_scoreboard(
    session: Res<Session>,
    players: Query<(&PlayerName, &PlayerColor, &PlayerStats, Has<Eliminated>), With<Player>>,
    mut cells: Query<(&ScoreboardCell, &mut Text, &mut TextColor)>,
) {
    let mode = session.mode;
    let ranked = ranked_players(players.iter(), mode);

    for (cell, mut text, mut color) in &mut cells {
        let Some((name, player_color, stats, eliminated)) = ranked.get(cell.rank) else {
            continue;
        };
        let value = match (mode, cell.column) {
            (_, 0) => name.0.clone(),
            (GameMode::Hardcore, 1) => format_time(stats.life.total()),
            (GameMode::Hardcore, _) => if *eliminated { "Out" } else { "Alive" }.to_string(),
            (_, 1) => format_time(stats.life.total()),
            (_, 2) => format_best(stats.best_life),
            (_, _) => stats.deaths.to_string(),
        };
        if text.0 != value {
            text.0 = value;
        }
        let wanted = if *eliminated {
            OUT_TEXT
        } else if cell.column == 0 {
            player_color.0
        } else {
            Color::WHITE
        };
        if color.0 != wanted {
            color.0 = wanted;
        }
    }
}
