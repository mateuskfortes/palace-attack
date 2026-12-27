use bevy::prelude::*;

use crate::gameplay::{
    collision::MovementBounds,
    world::{WalkableIndex, WalkableSurface, grid::WorldGrid},
};

use super::input::LocalInput;

const WALK_SPEED: f32 = 4.5;
const GRAVITY: f32 = 16.0;
const JUMP_SPEED: f32 = 5.5;
const STEP_HEIGHT: f32 = 0.22;
const PLAYER_RADIUS: f32 = 0.4;

#[derive(Component, Default)]
pub(super) struct VerticalMotion {
    speed: f32,
    grounded: bool,
}

pub(super) fn walk(
    time: Res<Time>,
    grid: Res<WorldGrid>,
    bounds: Option<Res<MovementBounds>>,
    walkable_index: Res<WalkableIndex>,
    fixed_surfaces: Query<(&WalkableSurface, &GlobalTransform)>,
    mut players: Query<(Entity, &LocalInput, &mut Transform, &mut VerticalMotion)>,
) {
    let dt = time.delta_secs().min(0.05);
    for (entity, input, mut body, mut vertical) in &mut players {
        let reach = if vertical.grounded {
            STEP_HEIGHT
        } else {
            0.001
        };
        move_horizontally(
            &mut body,
            input.movement,
            bounds.as_deref(),
            dt,
            |next, feet| {
                grid.terrain_height(next)
                    .is_none_or(|height| height <= feet + reach)
            },
        );

        let feet = body.translation;
        let ground_heights = walkable_index
            .candidates(feet.xz())
            .filter_map(|entity| fixed_surfaces.get(entity).ok())
            .filter_map(|(surface, transform)| surface.height_at(transform, feet.x, feet.z))
            .chain(grid.terrain_height(feet.xz()));
        body.translation.y = vertical.step(feet.y, input.jump, dt, ground_heights);
        trace!(?entity, position = ?body.translation, rotation = ?body.rotation, grounded = vertical.grounded, vertical_speed = vertical.speed, dt, "Movimento resolvido");
    }
}

fn move_horizontally(
    body: &mut Transform,
    movement: Vec2,
    bounds: Option<&MovementBounds>,
    dt: f32,
    can_step: impl FnOnce(Vec2, f32) -> bool,
) {
    let direction = body.rotation * Vec3::new(movement.x, 0.0, -movement.y);
    debug_assert!(direction.is_finite() && direction.y.abs() < 0.0001);
    let next = body.translation.xz() + direction.xz() * WALK_SPEED * dt;
    let next = bounds.map_or(next, |bounds| bounds.resolve(next, PLAYER_RADIUS));
    if can_step(next, body.translation.y) {
        body.translation.x = next.x;
        body.translation.z = next.y;
    }
}

impl VerticalMotion {
    fn step(
        &mut self,
        feet_y: f32,
        jump: bool,
        dt: f32,
        ground_heights: impl Iterator<Item = f32>,
    ) -> f32 {
        if jump && self.grounded {
            self.speed = JUMP_SPEED;
            self.grounded = false;
        }

        let reach = if self.grounded { STEP_HEIGHT } else { 0.001 };
        let next_y = feet_y + self.speed * dt - 0.5 * GRAVITY * dt * dt;
        let next_speed = self.speed - GRAVITY * dt;
        let ground = ground_heights
            .filter(|height| {
                *height <= feet_y + reach
                    || next_speed <= 0.0 && next_y <= *height && *height <= feet_y + STEP_HEIGHT
            })
            .max_by(f32::total_cmp);

        if let Some(height) = ground
            && (self.grounded && (feet_y - height).abs() <= STEP_HEIGHT
                || next_y <= height && next_speed <= 0.0)
        {
            debug_assert!(height.is_finite());
            self.speed = 0.0;
            self.grounded = true;
            height
        } else {
            self.speed = next_speed;
            self.grounded = false;
            next_y
        }
    }
}

#[cfg(test)]
#[path = "movement_tests.rs"]
mod tests;
