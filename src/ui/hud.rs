use bevy::prelude::*;

use crate::screens::{InGameOverlay, Screen};

#[derive(Component)]
struct Crosshair;

pub(super) fn register(app: &mut App) {
    app.add_systems(OnEnter(Screen::InGame), spawn_crosshair)
        .add_systems(
            Update,
            update_crosshair_visibility
                .run_if(in_state(Screen::InGame))
                .run_if(resource_changed::<State<InGameOverlay>>),
        );
}

fn spawn_crosshair(mut commands: Commands, overlay: Res<State<InGameOverlay>>) {
    commands
        .spawn((
            Crosshair,
            Node {
                position_type: PositionType::Absolute,
                width: percent(100),
                height: percent(100),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                ..default()
            },
            Pickable::IGNORE,
            crosshair_visibility(*overlay.get()),
            DespawnOnExit(Screen::InGame),
        ))
        .with_child((
            Node {
                width: px(6),
                height: px(6),
                border: UiRect::all(px(1)),
                border_radius: BorderRadius::all(px(3)),
                ..default()
            },
            BackgroundColor(Color::WHITE),
            BorderColor::all(Color::BLACK),
            Pickable::IGNORE,
        ));
}

fn update_crosshair_visibility(
    overlay: Res<State<InGameOverlay>>,
    mut crosshair: Query<&mut Visibility, With<Crosshair>>,
) {
    for mut visibility in &mut crosshair {
        *visibility = crosshair_visibility(*overlay.get());
    }
}

fn crosshair_visibility(overlay: InGameOverlay) -> Visibility {
    if overlay == InGameOverlay::Playing {
        Visibility::Visible
    } else {
        Visibility::Hidden
    }
}
