use std::f32::consts::{FRAC_PI_2, TAU};

use bevy::prelude::*;

use super::input::LocalInput;

const PITCH_LIMIT: f32 = FRAC_PI_2 - 0.01;

#[derive(Component, Default)]
pub(super) struct ViewAngles {
    yaw: f32,
    pitch: f32,
}

pub(super) fn look(
    mut players: Query<(&LocalInput, &mut Transform), Without<ViewAngles>>,
    mut cameras: Query<(&ChildOf, &mut ViewAngles, &mut Transform)>,
) {
    for (parent, mut angles, mut camera) in &mut cameras {
        let Ok((input, mut body)) = players.get_mut(parent.parent()) else {
            continue;
        };
        if input.look == Vec2::ZERO {
            continue;
        }

        angles.yaw = (angles.yaw - input.look.x).rem_euclid(TAU);
        angles.pitch = (angles.pitch - input.look.y).clamp(-PITCH_LIMIT, PITCH_LIMIT);
        body.rotation = Quat::from_rotation_y(angles.yaw);
        camera.rotation = Quat::from_rotation_x(angles.pitch);
    }
}
