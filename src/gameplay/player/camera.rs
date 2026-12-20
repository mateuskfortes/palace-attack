use std::f32::consts::{FRAC_PI_2, TAU};

use bevy::prelude::*;

use super::{LocalSession, input::LocalInput};

const PITCH_LIMIT: f32 = FRAC_PI_2 - 0.01;

#[derive(Component, Default)]
pub(super) struct FirstPersonCamera {
    yaw: f32,
    pitch: f32,
}

pub(super) fn look(
    local: Res<LocalSession>,
    mut players: Query<(&LocalInput, &mut Transform), Without<FirstPersonCamera>>,
    mut cameras: Query<(&mut FirstPersonCamera, &mut Transform)>,
) {
    let (Ok((input, mut body)), Ok((mut angles, mut camera))) =
        (players.get_mut(local.player), cameras.get_mut(local.camera))
    else {
        return;
    };
    if input.look == Vec2::ZERO {
        return;
    }

    angles.yaw = (angles.yaw - input.look.x).rem_euclid(TAU);
    angles.pitch = (angles.pitch - input.look.y).clamp(-PITCH_LIMIT, PITCH_LIMIT);
    body.rotation = Quat::from_rotation_y(angles.yaw);
    camera.rotation = Quat::from_rotation_x(angles.pitch);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn look_updates_only_the_camera_assigned_to_the_local_player() {
        let mut app = App::new();
        app.add_systems(Update, look);
        let world = app.world_mut();
        let input = || LocalInput {
            look: Vec2::new(0.2, 0.3),
            ..default()
        };
        let other_player = world.spawn((input(), Transform::default())).id();
        let other_camera = world
            .spawn((
                FirstPersonCamera::default(),
                Transform::default(),
                ChildOf(other_player),
            ))
            .id();
        let player = world.spawn((input(), Transform::default())).id();
        let camera = world
            .spawn((
                FirstPersonCamera::default(),
                Transform::default(),
                ChildOf(player),
            ))
            .id();
        world.insert_resource(LocalSession { player, camera });

        app.update();

        let rotation = |entity| app.world().get::<Transform>(entity).unwrap().rotation;
        assert_ne!(rotation(player), Quat::IDENTITY);
        assert_ne!(rotation(camera), Quat::IDENTITY);
        assert_eq!(rotation(other_player), Quat::IDENTITY);
        assert_eq!(rotation(other_camera), Quat::IDENTITY);
    }
}
