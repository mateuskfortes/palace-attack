use super::*;

#[test]
fn flat_surface_includes_its_edge_and_excludes_points_outside() {
    let surface = WalkableSurface {
        size: Vec2::splat(4.0),
    };
    let transform = GlobalTransform::from(Transform::from_xyz(2.0, 1.5, -3.0));

    assert_eq!(surface.height_at(&transform, 2.0, -3.0), Some(1.5));
    assert_eq!(surface.height_at(&transform, 4.0, -3.0), Some(1.5));
    assert_eq!(surface.height_at(&transform, 4.01, -3.0), None);
}

#[test]
fn sloped_surface_returns_height_from_its_plane() {
    let surface = WalkableSurface {
        size: Vec2::splat(4.0),
    };
    let angle = 0.25_f32;
    let transform = GlobalTransform::from(Transform::from_rotation(Quat::from_rotation_x(angle)));

    let height = surface.height_at(&transform, 0.0, -1.0).unwrap();

    assert!((height - angle.tan()).abs() < 0.001);
}

#[test]
fn underside_of_a_surface_is_not_walkable() {
    let surface = WalkableSurface {
        size: Vec2::splat(4.0),
    };
    let transform = GlobalTransform::from(Transform::from_rotation(Quat::from_rotation_x(
        std::f32::consts::PI,
    )));

    assert_eq!(surface.height_at(&transform, 0.0, 0.0), None);
}
