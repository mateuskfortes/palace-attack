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
    start: UVec2,
    turn: GridTurn,
) -> Result<Entity, PlacementError> {
    world
        .run_system_once(move |mut commands: Commands, mut grid: ResMut<WorldGrid>| {
            grid.place(
                &mut commands,
                &footprint,
                GridPose {
                    start,
                    turn,
                    height: 0.0,
                    local_rotation: Quat::IDENTITY,
                },
                (),
            )
        })
        .unwrap()
}

fn place_rectangle(world: &mut World, start: UVec2, size: UVec2) -> Result<Entity, PlacementError> {
    place(world, Footprint::rectangle(size)?, start, GridTurn::Zero)
}

fn cell_center(cell: UVec2) -> Vec2 {
    (cell.as_vec2() + Vec2::splat(0.5)) * CELL_SIZE - Vec2::splat(GRID_WIDTH * 0.5)
}

fn occupant(world: &World, cell: UVec2) -> Option<Entity> {
    world.resource::<WorldGrid>().at_position(cell_center(cell))
}

#[test]
fn footprint_world_size_uses_cell_size() {
    let footprint = Footprint::rectangle(UVec2::new(6, 4)).unwrap();
    assert_eq!(footprint.world_size(), Vec2::new(6.0, 4.0) * CELL_SIZE);
}

#[test]
fn footprint_rejects_empty_duplicate_and_oversized_shapes() {
    for cells in [
        vec![],
        vec![UVec2::ONE; 2],
        vec![UVec2::ZERO, UVec2::new(u32::MAX, 0)],
    ] {
        assert!(matches!(
            Footprint::from_cells(cells),
            Err(PlacementError::InvalidFootprint)
        ));
    }
    assert!(matches!(
        Footprint::rectangle(UVec2::new(0, 1)),
        Err(PlacementError::InvalidFootprint)
    ));
}

#[test]
fn placement_accepts_last_cell_and_rejects_outside_sizes() {
    let mut world = world();
    let last_cell = UVec2::splat(GRID_SIDE - 1);
    let entity = place_rectangle(&mut world, last_cell, UVec2::ONE).unwrap();

    assert_eq!(occupant(&world, last_cell), Some(entity));
    assert!(matches!(
        place_rectangle(&mut world, last_cell, UVec2::new(2, 1)),
        Err(PlacementError::OutsideGrid)
    ));
}

#[test]
fn placement_fills_cells_across_chunk_boundaries() {
    let mut world = world();
    let start = UVec2::splat(CHUNK_SIDE - 1);
    let entity = place_rectangle(&mut world, start, UVec2::splat(2)).unwrap();

    for z in 0..2 {
        for x in 0..2 {
            assert_eq!(occupant(&world, start + UVec2::new(x, z)), Some(entity));
        }
    }
}

#[test]
fn overlapping_placement_does_not_claim_its_free_cells() {
    let mut world = world();
    place_rectangle(&mut world, UVec2::new(15, 15), UVec2::ONE).unwrap();

    assert!(matches!(
        place_rectangle(&mut world, UVec2::new(15, 14), UVec2::splat(2)),
        Err(PlacementError::Occupied)
    ));
    assert_eq!(occupant(&world, UVec2::new(16, 14)), None);
}

#[test]
fn despawning_placement_frees_all_occupied_cells() {
    let mut world = world();
    let entity = place_rectangle(&mut world, UVec2::new(7, 8), UVec2::new(2, 1)).unwrap();
    world.despawn(entity);

    assert_eq!(occupant(&world, UVec2::new(7, 8)), None);
    assert_eq!(occupant(&world, UVec2::new(8, 8)), None);
}

#[test]
fn turns_align_the_l_footprint_and_visual_transform() {
    let start = UVec2::new(10, 8);
    let original = [UVec2::ZERO, UVec2::Y, UVec2::new(0, 2), UVec2::new(1, 2)];
    let cases = [
        (GridTurn::Zero, [(0, 0), (0, 1), (0, 2), (1, 2)]),
        (GridTurn::Clockwise90, [(2, 0), (1, 0), (0, 0), (0, 1)]),
        (GridTurn::Clockwise180, [(1, 2), (1, 1), (1, 0), (0, 0)]),
        (GridTurn::Clockwise270, [(0, 1), (1, 1), (2, 1), (2, 0)]),
    ];

    for (turn, expected) in cases {
        let mut world = world();
        // The occupied offsets are normalized relative to their bounding rectangle.
        let footprint =
            Footprint::from_cells(original.map(|cell| cell + UVec2::new(5, 2)).to_vec()).unwrap();
        let entity = place(&mut world, footprint, start, turn).unwrap();
        let transform = world.get::<Transform>(entity).unwrap();

        for (offset, (x, z)) in original.into_iter().zip(expected) {
            let cell = start + UVec2::new(x, z);
            assert_eq!(occupant(&world, cell), Some(entity));

            let local = (offset.as_vec2() + Vec2::splat(0.5) - Vec2::new(1.0, 1.5)) * CELL_SIZE;
            let visual = transform.transform_point(Vec3::new(local.x, 0.0, local.y));
            assert!(visual.xz().abs_diff_eq(cell_center(cell), 0.0001));
        }

        for z in 0..3 {
            for x in 0..3 {
                assert_eq!(
                    occupant(&world, start + UVec2::new(x, z)),
                    expected.contains(&(x, z)).then_some(entity)
                );
            }
        }
    }
}

#[test]
fn ring_leaves_its_center_free_across_chunks_and_on_removal() {
    let mut world = world();
    let start = UVec2::splat(CHUNK_SIDE - 1);
    let center = start + UVec2::ONE;
    let offsets: Vec<_> = (0..3)
        .flat_map(|z| (0..3).map(move |x| UVec2::new(x, z)))
        .filter(|&cell| cell != UVec2::ONE)
        .collect();
    let ring = Footprint::from_cells(offsets.clone()).unwrap();
    let ring = place(&mut world, ring, start, GridTurn::Zero).unwrap();
    assert_eq!(occupant(&world, center), None);
    let chest = place_rectangle(&mut world, center, UVec2::ONE).unwrap();

    for &cell in &offsets {
        assert_eq!(occupant(&world, start + cell), Some(ring));
    }
    world.despawn(ring);
    for cell in offsets {
        assert_eq!(occupant(&world, start + cell), None);
    }
    assert_eq!(occupant(&world, center), Some(chest));
}

#[test]
fn turning_past_the_grid_edge_does_not_reserve_any_cell() {
    let mut world = world();
    let start = UVec2::new(GRID_SIDE - 1, 0);
    let upright = Footprint::rectangle(UVec2::new(1, 2)).unwrap();
    assert!(matches!(
        place(&mut world, upright, start, GridTurn::Clockwise90),
        Err(PlacementError::OutsideGrid)
    ));
    assert_eq!(occupant(&world, start), None);
}

#[test]
fn rotated_rectangle_is_centered_on_the_cells_it_occupies() {
    let start = UVec2::new(10, 8);
    let footprint = Footprint::rectangle(UVec2::new(2, 1)).unwrap();
    let pose = GridPose {
        start,
        turn: GridTurn::Clockwise90,
        height: 0.0,
        local_rotation: Quat::IDENTITY,
    };

    let transform = pose.transform(&footprint);
    let expected_center = (cell_center(start) + cell_center(start + UVec2::Y)) * 0.5;
    assert_eq!(transform.translation.xz(), expected_center);

    let mut world = world();
    let entity = place(&mut world, footprint, start, pose.turn).unwrap();
    assert_eq!(world.get::<Transform>(entity), Some(&transform));
}
