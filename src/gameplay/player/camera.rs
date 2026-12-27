use bevy::prelude::*;

use super::{LocalSession, PlayerAim};

pub(super) fn sync(
    local: Res<LocalSession>,
    players: Query<&PlayerAim>,
    mut cameras: Query<&mut Transform, Without<PlayerAim>>,
) {
    let (Ok(aim), Ok(camera)) = (players.get(local.player), cameras.get_mut(local.camera)) else {
        return;
    };
    let rotation = aim.pitch_rotation();
    trace!(player = ?local.player, camera = ?local.camera, ?rotation, "Rotação da câmera");
    camera
        .map_unchanged(|transform| &mut transform.rotation)
        .set_if_neq(rotation);
}

#[cfg(test)]
mod tests {
    use super::{
        super::{LocalInput, update_aim},
        *,
    };

    #[test]
    fn look_updates_only_the_camera_assigned_to_the_local_player() {
        let mut app = App::new();
        app.add_systems(Update, (update_aim, sync).chain());
        let world = app.world_mut();
        let input = || LocalInput {
            look: Vec2::new(0.2, 0.3),
            ..default()
        };
        let other_player = world
            .spawn((input(), Transform::default(), PlayerAim::default()))
            .id();
        let other_camera = world
            .spawn((Transform::default(), ChildOf(other_player)))
            .id();
        let player = world
            .spawn((input(), Transform::default(), PlayerAim::default()))
            .id();
        let camera = world.spawn((Transform::default(), ChildOf(player))).id();
        world.insert_resource(LocalSession { player, camera });

        app.update();

        let rotation = |entity| app.world().get::<Transform>(entity).unwrap().rotation;
        assert_ne!(rotation(player), Quat::IDENTITY);
        assert_ne!(rotation(camera), Quat::IDENTITY);
        let body = app.world().get::<Transform>(player).unwrap();
        let (_, direction) = app.world().get::<PlayerAim>(player).unwrap().ray(body);
        assert!(direction.abs_diff_eq(rotation(player) * rotation(camera) * Vec3::NEG_Z, 1e-6));
        assert_eq!(rotation(other_player), Quat::IDENTITY);
        assert_eq!(rotation(other_camera), Quat::IDENTITY);
    }

    #[test]
    fn aim_updates_without_a_camera_and_syncs_its_replacement() {
        let mut app = App::new();
        app.add_systems(Update, (update_aim, sync).chain());
        let world = app.world_mut();
        let look = Vec2::new(0.2, 0.3);
        let player = world
            .spawn((
                LocalInput { look, ..default() },
                Transform::default(),
                PlayerAim::default(),
            ))
            .id();
        world.insert_resource(LocalSession {
            player,
            camera: Entity::PLACEHOLDER,
        });

        app.update();

        let world = app.world_mut();
        let body = world.get::<Transform>(player).unwrap();
        let (_, direction) = world.get::<PlayerAim>(player).unwrap().ray(body);
        let expected =
            Quat::from_rotation_y(-look.x) * Quat::from_rotation_x(-look.y) * Vec3::NEG_Z;
        assert!(direction.abs_diff_eq(expected, 1e-6));

        world.get_mut::<LocalInput>(player).unwrap().look = Vec2::ZERO;
        let camera = world.spawn((Transform::default(), ChildOf(player))).id();
        world.resource_mut::<LocalSession>().camera = camera;
        app.update();

        let world = app.world();
        let body = world.get::<Transform>(player).unwrap();
        let view = world.get::<Transform>(camera).unwrap();
        assert!((body.rotation * view.rotation * Vec3::NEG_Z).abs_diff_eq(direction, 1e-6));
    }
}
