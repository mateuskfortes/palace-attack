use bevy::prelude::*;

use crate::gameplay::world::{
    WalkableSurface,
    grid::{GRID_WIDTH, GridPlacement, WorldGrid},
};

use super::input::LocalInput;

const WALK_SPEED: f32 = 4.5;
const GRAVITY: f32 = 16.0;
const JUMP_SPEED: f32 = 5.5;
const STEP_HEIGHT: f32 = 0.22;
const WALK_LIMIT: f32 = GRID_WIDTH * 0.5 - 0.4;

#[derive(Component, Default)]
pub(super) struct VerticalMotion {
    speed: f32,
    grounded: bool,
}

pub(super) fn walk(
    time: Res<Time>,
    grid: Res<WorldGrid>,
    fixed_surfaces: Query<(&WalkableSurface, &GlobalTransform), Without<GridPlacement>>,
    grid_surfaces: Query<(&WalkableSurface, &GlobalTransform), With<GridPlacement>>,
    mut players: Query<(&LocalInput, &mut Transform, &mut VerticalMotion)>,
) {
    let dt = time.delta_secs().min(0.05);
    for (input, mut body, mut vertical) in &mut players {
        let direction = body.rotation * Vec3::new(input.movement.x, 0.0, -input.movement.y);
        debug_assert!(direction.is_finite() && direction.y.abs() < 0.0001);
        let next = body.translation + direction * WALK_SPEED * dt;
        // shortcut: limite da área de teste; substituir quando houver colisões no cenário.
        body.translation.x = next.x.clamp(-WALK_LIMIT, WALK_LIMIT);
        body.translation.z = next.z.clamp(-WALK_LIMIT, WALK_LIMIT);

        if input.jump && vertical.grounded {
            vertical.speed = JUMP_SPEED;
            vertical.grounded = false;
        }

        let feet = body.translation;
        let reach = if vertical.grounded {
            STEP_HEIGHT
        } else {
            0.001
        };
        let construction = grid
            .at_position(feet.xz())
            .and_then(|entity| grid_surfaces.get(entity).ok());
        let ground = fixed_surfaces
            .iter()
            .chain(construction)
            .filter_map(|(surface, transform)| surface.height_at(transform, feet.x, feet.z))
            .filter(|height| *height <= feet.y + reach)
            .max_by(f32::total_cmp);

        let next_y = feet.y + vertical.speed * dt - 0.5 * GRAVITY * dt * dt;
        vertical.speed -= GRAVITY * dt;
        if let Some(height) = ground
            && (vertical.grounded && feet.y - height <= STEP_HEIGHT
                || vertical.speed <= 0.0 && next_y <= height)
        {
            debug_assert!(height.is_finite());
            body.translation.y = height;
            vertical.speed = 0.0;
            vertical.grounded = true;
        } else {
            body.translation.y = next_y;
            vertical.grounded = false;
        }
    }
}

#[cfg(test)]
#[path = "movement_tests.rs"]
mod tests;
