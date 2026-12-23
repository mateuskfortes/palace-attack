use std::time::Duration;

use bevy::ecs::system::RunSystemOnce;

use crate::gameplay::world::walkable_index;

use super::*;

fn world() -> World {
    let mut world = World::new();
    let mut time = Time::<()>::default();
    time.advance_by(Duration::from_millis(50));
    world.insert_resource(time);
    world.init_resource::<WorldGrid>();
    world.init_resource::<WalkableIndex>();
    world
}

fn add_surface(world: &mut World, height: f32, size: f32) {
    world.spawn((
        WalkableSurface {
            size: Vec2::splat(size),
        },
        GlobalTransform::from(Transform::from_xyz(0.0, height, 0.0)),
    ));
}

fn add_ramp(world: &mut World, slope: f32) {
    world.spawn((
        WalkableSurface {
            size: Vec2::splat(32.0),
        },
        GlobalTransform::from(Transform::from_rotation(Quat::from_rotation_x(
            slope.atan(),
        ))),
    ));
}

fn add_player(world: &mut World, y: f32, vertical: VerticalMotion, jump: bool) -> Entity {
    world
        .spawn((
            LocalInput { jump, ..default() },
            Transform::from_xyz(0.0, y, 0.0),
            vertical,
        ))
        .id()
}

fn step(world: &mut World) {
    world.run_system_once(walkable_index::sync).unwrap();
    world.run_system_once(walk).unwrap();
}

#[test]
fn grounded_player_starts_a_jump() {
    let mut world = world();
    add_surface(&mut world, 0.0, 32.0);
    let player = add_player(
        &mut world,
        0.0,
        VerticalMotion {
            grounded: true,
            ..default()
        },
        true,
    );

    step(&mut world);

    assert!(world.get::<Transform>(player).unwrap().translation.y > 0.2);
    assert!(!world.get::<VerticalMotion>(player).unwrap().grounded);
}

#[test]
fn airborne_jump_input_does_not_start_another_jump() {
    let mut world = world();
    add_surface(&mut world, 0.0, 32.0);
    let player = add_player(&mut world, 1.0, VerticalMotion::default(), true);

    step(&mut world);

    assert!(world.get::<Transform>(player).unwrap().translation.y < 1.0);
    assert!(world.get::<VerticalMotion>(player).unwrap().speed < 0.0);
}

#[test]
fn falling_player_lands_and_resets_vertical_speed() {
    let mut world = world();
    add_surface(&mut world, 0.0, 32.0);
    let player = add_player(
        &mut world,
        0.1,
        VerticalMotion {
            speed: -2.0,
            grounded: false,
        },
        false,
    );

    step(&mut world);

    assert_eq!(world.get::<Transform>(player).unwrap().translation.y, 0.0);
    let vertical = world.get::<VerticalMotion>(player).unwrap();
    assert!(vertical.grounded);
    assert_eq!(vertical.speed, 0.0);
}

#[test]
fn grounded_player_steps_onto_a_low_surface() {
    let mut world = world();
    add_surface(&mut world, 0.0, 32.0);
    add_surface(&mut world, 0.2, 2.0);
    let player = add_player(
        &mut world,
        0.0,
        VerticalMotion {
            grounded: true,
            ..default()
        },
        false,
    );

    world.get_mut::<Transform>(player).unwrap().translation.x = -1.1;
    world.get_mut::<LocalInput>(player).unwrap().movement = Vec2::X;

    step(&mut world);

    assert_eq!(world.get::<Transform>(player).unwrap().translation.y, 0.2);
    assert!(world.get::<VerticalMotion>(player).unwrap().grounded);
}

#[test]
fn jumping_player_lands_on_rising_terrain_between_frames() {
    let mut world = world();
    add_ramp(&mut world, 0.7);
    let player = world
        .spawn((
            LocalInput {
                movement: Vec2::Y,
                jump: true,
                ..default()
            },
            Transform::default(),
            VerticalMotion {
                grounded: true,
                ..default()
            },
        ))
        .id();

    for _ in 0..20 {
        world.get_mut::<LocalInput>(player).unwrap().jump = false;
        step(&mut world);
    }

    let body = world.get::<Transform>(player).unwrap();
    let ground = -body.translation.z * 0.7;
    assert!(world.get::<VerticalMotion>(player).unwrap().grounded);
    assert!((body.translation.y - ground).abs() < 0.001);
}

#[test]
fn player_slides_along_the_map_edge_and_stops_at_the_corner() {
    let mut world = world();
    add_surface(&mut world, 0.0, 32.0);
    world.insert_resource(MovementBounds(Rect::from_corners(
        Vec2::new(-2.0, -1.0),
        Vec2::new(4.0, 3.0),
    )));
    let player = add_player(&mut world, 0.0, VerticalMotion::default(), false);
    world.get_mut::<Transform>(player).unwrap().translation = Vec3::new(3.5, 0.0, 2.3);
    world.get_mut::<LocalInput>(player).unwrap().movement = Vec2::new(1.0, -1.0).normalize();

    step(&mut world);
    let position = world.get::<Transform>(player).unwrap().translation;
    assert_eq!(position.x, 4.0 - PLAYER_RADIUS);
    assert!(position.z > 2.3 && position.z < 3.0 - PLAYER_RADIUS);

    step(&mut world);
    let position = world.get::<Transform>(player).unwrap().translation;
    assert_eq!(
        position.xz(),
        Vec2::new(4.0 - PLAYER_RADIUS, 3.0 - PLAYER_RADIUS)
    );
}
