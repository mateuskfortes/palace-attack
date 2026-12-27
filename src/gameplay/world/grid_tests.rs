use bevy::ecs::system::RunSystemOnce;

use super::*;

fn world() -> World {
    let mut world = World::new();
    world.init_resource::<WorldGrid>();
    world
}

fn place(
    world: &mut World,
    footprint: Footprint,
    start: UVec3,
    turn: GridTurn,
    supports_construction: bool,
) -> Result<Entity, PlacementError> {
    world
        .run_system_once(move |mut commands: Commands, mut grid: ResMut<WorldGrid>| {
            grid.place(
                &mut commands,
                &footprint,
                GridPose { start, turn },
                if supports_construction {
                    BuildKind::WoodCube
                } else {
                    BuildKind::Collector
                },
                (),
            )
        })
        .unwrap()
}

fn place_box(world: &mut World, start: UVec3, size: UVec3) -> Result<Entity, PlacementError> {
    place(
        world,
        Footprint::rectangle(size)?,
        start,
        GridTurn::Zero,
        false,
    )
}

fn occupant(world: &World, cell: UVec3) -> Option<Entity> {
    world
        .resource::<WorldGrid>()
        .occupant(cell)
        .map(|occupant| occupant.entity)
}

#[test]
fn footprint_world_size_uses_cubic_cell_size() {
    let footprint = Footprint::rectangle(UVec3::new(2, 3, 4)).unwrap();
    assert_eq!(footprint.world_size(), Vec3::new(2.0, 3.0, 4.0) * CELL_SIZE);
}

#[test]
fn footprint_rejects_empty_duplicate_and_oversized_shapes() {
    for cells in [
        vec![],
        vec![UVec3::ONE; 2],
        vec![UVec3::ZERO, UVec3::new(u32::MAX, 0, 0)],
    ] {
        assert!(matches!(
            Footprint::from_cells(cells),
            Err(PlacementError::InvalidFootprint)
        ));
    }
    assert!(Footprint::rectangle(UVec3::new(0, 1, 1)).is_err());
    assert!(Footprint::rectangle(UVec3::new(1, GRID_HEIGHT + 1, 1)).is_err());
}

#[test]
fn placement_accepts_last_vertical_cell_and_rejects_outside() {
    let mut world = world();
    let last = UVec3::new(0, GRID_HEIGHT - 1, 0);
    let entity = place_box(&mut world, UVec3::ZERO, UVec3::new(1, GRID_HEIGHT, 1)).unwrap();
    assert_eq!(occupant(&world, last), Some(entity));
    assert!(matches!(
        place_box(
            &mut world,
            UVec3::new(0, GRID_HEIGHT - 1, 0),
            UVec3::new(1, 2, 1)
        ),
        Err(PlacementError::OutsideGrid)
    ));
}

#[test]
fn occupancy_is_independent_between_vertical_levels() {
    let mut world = world();
    let ground = place_box(&mut world, UVec3::new(4, 0, 5), UVec3::ONE).unwrap();
    assert_eq!(occupant(&world, UVec3::new(4, 1, 5)), None);
    assert_eq!(occupant(&world, UVec3::new(4, 0, 5)), Some(ground));
}

#[test]
fn chest_volume_occupies_eight_cells_and_rejects_overlap() {
    let mut world = world();
    let chest = place_box(&mut world, UVec3::new(15, 0, 15), UVec3::splat(2)).unwrap();
    for y in 0..2 {
        for z in 15..17 {
            for x in 15..17 {
                assert_eq!(occupant(&world, UVec3::new(x, y, z)), Some(chest));
            }
        }
    }
    assert!(matches!(
        place_box(&mut world, UVec3::new(16, 1, 16), UVec3::ONE),
        Err(PlacementError::Occupied)
    ));
}

#[test]
fn unsupported_construction_is_rejected_above_ground() {
    let mut world = world();
    assert!(matches!(
        place_box(&mut world, UVec3::new(3, 1, 4), UVec3::ONE),
        Err(PlacementError::Unsupported)
    ));
}

#[test]
fn chest_requires_support_under_every_bottom_cell() {
    let mut world = world();
    for cell in [
        UVec3::new(8, 0, 8),
        UVec3::new(9, 0, 8),
        UVec3::new(8, 0, 9),
    ] {
        place(
            &mut world,
            Footprint::rectangle(UVec3::ONE).unwrap(),
            cell,
            GridTurn::Zero,
            true,
        )
        .unwrap();
    }
    assert!(matches!(
        place_box(&mut world, UVec3::new(8, 1, 8), UVec3::splat(2)),
        Err(PlacementError::Unsupported)
    ));
    place(
        &mut world,
        Footprint::rectangle(UVec3::ONE).unwrap(),
        UVec3::new(9, 0, 9),
        GridTurn::Zero,
        true,
    )
    .unwrap();
    assert!(place_box(&mut world, UVec3::new(8, 1, 8), UVec3::splat(2)).is_ok());
}

#[test]
fn configured_support_can_use_one_cell_of_a_wide_base() {
    let mut world = world();
    place(
        &mut world,
        Footprint::rectangle(UVec3::ONE).unwrap(),
        UVec3::new(10, 0, 10),
        GridTurn::Zero,
        true,
    )
    .unwrap();
    let base = Footprint::rectangle(UVec3::new(2, 1, 1))
        .unwrap()
        .with_support_cells(vec![UVec3::ZERO])
        .unwrap();
    assert!(
        place(
            &mut world,
            base,
            UVec3::new(10, 1, 10),
            GridTurn::Zero,
            false
        )
        .is_ok()
    );
}

#[test]
fn despawning_placement_releases_only_empty_layers() {
    let mut world = world();
    let neighbor_cell = UVec3::new(9, 0, 8);
    let neighbor = place_box(&mut world, neighbor_cell, UVec3::ONE).unwrap();
    assert_eq!(world.resource::<WorldGrid>().layers.len(), 1);

    let entity = place_box(&mut world, UVec3::new(7, 0, 8), UVec3::new(2, 2, 1)).unwrap();
    assert_eq!(world.resource::<WorldGrid>().layers.len(), 2);
    world.despawn(entity);

    assert_eq!(world.resource::<WorldGrid>().layers.len(), 1);
    assert_eq!(occupant(&world, neighbor_cell), Some(neighbor));
    for y in 0..2 {
        for x in 7..9 {
            assert_eq!(occupant(&world, UVec3::new(x, y, 8)), None);
        }
    }

    world.despawn(neighbor);
    assert!(world.resource::<WorldGrid>().layers.is_empty());
    assert!(place_box(&mut world, neighbor_cell, UVec3::ONE).is_ok());
}

#[test]
fn rotations_preserve_vertical_offsets_and_align_the_volume() {
    let mut world = world();
    let offsets = [UVec3::ZERO, UVec3::Y, UVec3::new(0, 0, 1)];
    let footprint = Footprint::from_cells(offsets.to_vec()).unwrap();
    let start = UVec3::new(10, 0, 8);
    let entity = place(&mut world, footprint, start, GridTurn::Clockwise90, false).unwrap();
    for cell in [
        UVec3::new(11, 0, 8),
        UVec3::new(11, 1, 8),
        UVec3::new(10, 0, 8),
    ] {
        assert_eq!(occupant(&world, cell), Some(entity));
    }
    assert_eq!(occupant(&world, UVec3::new(11, 0, 9)), None);
}

#[test]
fn raycast_hits_nearest_occupied_cell_and_returns_its_face() {
    let mut world = world();
    let target = UVec3::new(16, 0, 14);
    let entity = place_box(&mut world, target, UVec3::ONE).unwrap();
    let hit = world
        .resource::<WorldGrid>()
        .raycast(Vec3::new(0.5, 0.5, -4.0), Vec3::Z, 8.0)
        .unwrap();
    assert_eq!(hit.cell, target);
    assert_eq!(hit.normal, IVec3::NEG_Z);
    assert_eq!(hit.entity, Some(entity));
}

#[test]
fn raycast_hits_only_the_level_zero_ground_plane() {
    let world = world();
    let hit = world
        .resource::<WorldGrid>()
        .raycast(Vec3::new(0.0, 1.6, 0.0), Vec3::NEG_Y, 2.0)
        .unwrap();
    assert_eq!(hit.cell, UVec3::new(16, 0, 16));
    assert_eq!(hit.normal, IVec3::Y);
    assert_eq!(hit.entity, None);
}

#[test]
fn face_target_places_a_volume_adjacent_to_the_hit_side() {
    let footprint = Footprint::rectangle(UVec3::splat(2)).unwrap();
    let pose = GridPose::from_hit(
        &footprint,
        GridTurn::Zero,
        GridRayHit {
            cell: UVec3::new(10, 0, 10),
            normal: IVec3::X,
            entity: Some(Entity::PLACEHOLDER),
            terrain_y: None,
        },
    )
    .unwrap();
    assert_eq!(pose.start, UVec3::new(11, 0, 9));
}

#[test]
fn ground_target_places_the_base_on_level_zero() {
    let footprint = Footprint::rectangle(UVec3::splat(2)).unwrap();
    let pose = GridPose::from_hit(
        &footprint,
        GridTurn::Zero,
        GridRayHit {
            cell: UVec3::new(16, 0, 16),
            normal: IVec3::Y,
            entity: None,
            terrain_y: Some(0.0),
        },
    )
    .unwrap();
    assert_eq!(pose.start, UVec3::new(15, 0, 15));
}

#[test]
fn terrain_allows_placement_on_the_plateau_but_rejects_the_slope() {
    let mut world = world();
    world.resource_mut::<WorldGrid>().terrain = Some(Terrain::test_hill());

    let plateau = Vec3::new(0.5, 3.0, -9.5);
    let hit = world
        .resource::<WorldGrid>()
        .raycast(plateau, Vec3::NEG_Y, 4.0)
        .unwrap();
    assert_eq!(hit.cell, UVec3::new(16, 2, 6));
    assert_eq!(hit.entity, None);
    assert!(place_box(&mut world, hit.cell, UVec3::ONE).is_ok());

    let slope = Vec3::new(0.5, 4.0, -4.5);
    let hit = world
        .resource::<WorldGrid>()
        .raycast(slope, Vec3::NEG_Y, 4.0)
        .unwrap();
    assert_eq!(hit.cell, UVec3::new(16, 2, 11));
    assert_eq!(
        place_box(&mut world, hit.cell, UVec3::ONE),
        Err(PlacementError::Unsupported)
    );
    assert_eq!(
        place_box(&mut world, hit.cell - UVec3::Y, UVec3::ONE),
        Err(PlacementError::Occupied)
    );
}

#[test]
fn horizontal_ray_hits_the_slope_and_still_selects_an_unobstructed_construction() {
    let mut world = world();
    world.resource_mut::<WorldGrid>().terrain = Some(Terrain::test_hill());
    let target = UVec3::new(16, 0, 16);
    let entity = place_box(&mut world, target, UVec3::ONE).unwrap();

    let hit = world
        .resource::<WorldGrid>()
        .raycast(Vec3::new(0.5, 0.75, -1.0), Vec3::NEG_Z, 8.0)
        .unwrap();
    assert_eq!(hit.entity, None);
    assert_eq!(hit.cell, UVec3::new(16, 1, 13));

    let hit = world
        .resource::<WorldGrid>()
        .raycast(Vec3::new(0.5, 0.75, -1.0), Vec3::Z, 8.0)
        .unwrap();
    assert_eq!(hit.entity, Some(entity));
}
