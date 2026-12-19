use bevy::prelude::*;

use super::{chunks::CHUNK_SIDE, grid::GRID_WIDTH};

#[derive(Resource, Default)]
pub(super) struct GridDebug(bool);

pub(super) fn toggle(
    keys: Res<ButtonInput<KeyCode>>,
    gamepads: Query<&Gamepad>,
    mut debug: ResMut<GridDebug>,
) {
    if keys.just_pressed(KeyCode::F3)
        || gamepads
            .iter()
            .any(|gamepad| gamepad.just_pressed(GamepadButton::Select))
    {
        debug.0 = !debug.0;
    }
}

pub(super) fn configure(mut config: ResMut<GizmoConfigStore>) {
    let (gizmos, _) = config.config_mut::<DefaultGizmoConfigGroup>();
    gizmos.line.width = 3.5;
    gizmos.depth_bias = -0.01;
}

pub(super) fn draw(mut gizmos: Gizmos, debug: Res<GridDebug>) {
    if !debug.0 {
        return;
    }

    let half = GRID_WIDTH * 0.5;
    let cell = GRID_WIDTH / (2 * CHUNK_SIDE) as f32;
    let cell_color = Color::srgb(1.0, 0.92, 0.68);
    let chunk_color = Color::srgb(0.15, 0.95, 1.0);

    for index in 0..=2 * CHUNK_SIDE {
        let offset = -half + index as f32 * cell;
        let color = if index % CHUNK_SIDE == 0 {
            chunk_color
        } else {
            cell_color
        };
        gizmos.line(
            Vec3::new(offset, 0.025, -half),
            Vec3::new(offset, 0.025, half),
            color,
        );
        gizmos.line(
            Vec3::new(-half, 0.025, offset),
            Vec3::new(half, 0.025, offset),
            color,
        );
    }
}
