use bevy::prelude::*;

use super::{
    chunks::CHUNK_SIDE,
    grid::{CELL_SIZE, GRID_SIDE, GRID_WIDTH, GridDebugLayer, GridPlacement},
};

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

pub(super) fn draw(
    mut gizmos: Gizmos,
    debug: Res<GridDebug>,
    layer: Res<GridDebugLayer>,
    placements: Query<&GridPlacement>,
) {
    if !debug.0 {
        return;
    }

    let half = GRID_WIDTH * 0.5;
    let height = layer.0 as f32 * CELL_SIZE + 0.025;
    let cell_color = Color::srgb(1.0, 0.92, 0.68);
    let chunk_color = Color::srgb(0.15, 0.95, 1.0);

    for index in 0..=GRID_SIDE {
        let offset = -half + index as f32 * CELL_SIZE;
        let color = if index == GRID_SIDE || index % CHUNK_SIDE == 0 {
            chunk_color
        } else {
            cell_color
        };
        gizmos.line(
            Vec3::new(offset, height, -half),
            Vec3::new(offset, height, half),
            color,
        );
        gizmos.line(
            Vec3::new(-half, height, offset),
            Vec3::new(half, height, offset),
            color,
        );
    }

    for placement in &placements {
        for cell in placement.occupied_cells() {
            let center = Vec3::new(
                (cell.x as f32 + 0.5) * CELL_SIZE - half,
                (cell.y as f32 + 0.5) * CELL_SIZE,
                (cell.z as f32 + 0.5) * CELL_SIZE - half,
            );
            gizmos.cube(
                Transform::from_translation(center).with_scale(Vec3::splat(0.94)),
                Color::srgb(0.30, 0.80, 0.95),
            );
        }
    }
}
