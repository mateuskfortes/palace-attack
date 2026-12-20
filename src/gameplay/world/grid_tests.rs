use bevy::ecs::system::RunSystemOnce;

use super::*;

fn world() -> World {
    let mut world = World::new();
    world.init_resource::<WorldGrid>();
    world
}

fn place(world: &mut World, footprint: Footprint) -> Result<Entity, PlacementError> {
    world
        .run_system_once(move |mut commands: Commands, mut grid: ResMut<WorldGrid>| {
            grid.place(&mut commands, footprint, 0.0, Quat::IDENTITY, ())
        })
        .unwrap()
}

fn cell_center(cell: UVec2) -> Vec2 {
    (cell.as_vec2() + Vec2::splat(0.5)) * CELL_SIZE - Vec2::splat(GRID_WIDTH * 0.5)
}

#[test]
fn footprint_world_size_uses_cell_size() {
    let footprint = Footprint {
        start: UVec2::new(3, 5),
        size: UVec2::new(6, 4),
    };

    assert_eq!(footprint.world_size(), Vec2::new(6.0, 4.0) * CELL_SIZE);
}

#[test]
fn placement_accepts_last_cell_and_rejects_zero_or_outside_sizes() {
    let mut world = world();
    let last_cell = Footprint {
        start: UVec2::splat(31),
        size: UVec2::ONE,
    };
    let entity = place(&mut world, last_cell).unwrap();

    assert_eq!(
        world
            .resource::<WorldGrid>()
            .at_position(cell_center(UVec2::splat(31))),
        Some(entity)
    );
    assert!(matches!(
        place(
            &mut world,
            Footprint {
                start: UVec2::ZERO,
                size: UVec2::new(0, 1),
            }
        ),
        Err(PlacementError::OutsideGrid)
    ));
    assert!(matches!(
        place(
            &mut world,
            Footprint {
                start: UVec2::new(31, 4),
                size: UVec2::new(2, 1),
            }
        ),
        Err(PlacementError::OutsideGrid)
    ));
}

#[test]
fn placement_fills_cells_across_chunk_boundaries() {
    let mut world = world();
    let footprint = Footprint {
        start: UVec2::new(15, 15),
        size: UVec2::splat(2),
    };
    let entity = place(&mut world, footprint).unwrap();
    let grid = world.resource::<WorldGrid>();

    for y in 15..=16 {
        for x in 15..=16 {
            assert_eq!(
                grid.at_position(cell_center(UVec2::new(x, y))),
                Some(entity)
            );
        }
    }
}

#[test]
fn overlapping_placement_does_not_claim_its_free_cells() {
    let mut world = world();
    place(
        &mut world,
        Footprint {
            start: UVec2::new(15, 15),
            size: UVec2::ONE,
        },
    )
    .unwrap();

    assert!(matches!(
        place(
            &mut world,
            Footprint {
                start: UVec2::new(15, 14),
                size: UVec2::splat(2),
            }
        ),
        Err(PlacementError::Occupied)
    ));
    assert_eq!(
        world
            .resource::<WorldGrid>()
            .at_position(cell_center(UVec2::new(16, 14))),
        None
    );
}

#[test]
fn despawning_placement_frees_all_occupied_cells() {
    let mut world = world();
    let footprint = Footprint {
        start: UVec2::new(7, 8),
        size: UVec2::new(2, 1),
    };
    let entity = place(&mut world, footprint).unwrap();
    world.despawn(entity);

    let grid = world.resource::<WorldGrid>();
    assert_eq!(grid.at_position(cell_center(UVec2::new(7, 8))), None);
    assert_eq!(grid.at_position(cell_center(UVec2::new(8, 8))), None);
}
