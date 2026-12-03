use crate::*;

#[derive(Component)]
pub struct HudTime;

#[derive(Component)]
pub struct HudInfo;

/// Time display at the top of the screen, shown while a game is in progress.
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

pub fn format_time(secs: f32) -> String {
    format!("{secs:.1}s")
}

pub fn format_best(best: Option<f32>) -> String {
    best.map_or_else(|| "-".to_string(), format_time)
}

pub fn update_hud(
    session: Res<Session>,
    enemies: Query<(), With<Enemy>>,
    mut time_text: Query<&mut Text, (With<HudTime>, Without<HudInfo>)>,
    mut info_text: Query<&mut Text, (With<HudInfo>, Without<HudTime>)>,
) {
    for mut text in &mut time_text {
        text.0 = format_time(session.life.total());
    }

    let info = if session.mode == GameMode::Hardcore {
        format!(
            "Hardcore  |  Enemies {}  |  Speed {:.2}x",
            enemies.iter().count(),
            session.enemy_speed_multiplier()
        )
    } else {
        format!(
            "{}  |  Best life {}  |  Deaths {}",
            session.mode.name(),
            format_best(session.best_life),
            session.deaths
        )
    };
    for mut text in &mut info_text {
        text.0 = info.clone();
    }
}
