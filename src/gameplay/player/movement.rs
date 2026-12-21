use bevy::prelude::*;

use crate::gameplay::world::{
    WalkableSurface,
    grid::{GRID_WIDTH, WorldGrid},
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
    fixed_surfaces: Query<(&WalkableSurface, &GlobalTransform)>,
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
        let next_y = feet.y + vertical.speed * dt - 0.5 * GRAVITY * dt * dt;
        let next_speed = vertical.speed - GRAVITY * dt;
        let terrain = grid.terrain_height(feet.xz());
        let ground = fixed_surfaces
            .iter()
            .filter_map(|(surface, transform)| surface.height_at(transform, feet.x, feet.z))
            .chain(terrain)
            .filter(|height| {
                *height <= feet.y + reach
                    || next_speed <= 0.0 && next_y <= *height && *height <= feet.y + STEP_HEIGHT
            })
            .max_by(f32::total_cmp);

        vertical.speed = next_speed;
        if let Some(height) = ground
            && (vertical.grounded && (feet.y - height).abs() <= STEP_HEIGHT
                || next_y <= height && vertical.speed <= 0.0)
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
