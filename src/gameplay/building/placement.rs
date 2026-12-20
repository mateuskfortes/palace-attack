use std::sync::LazyLock;

use bevy::prelude::*;

use crate::gameplay::world::grid::{Footprint, GridPose, GridRayHit, GridTurn, WorldGrid};

use super::BuildKind;

const BUILD_REACH: f32 = 2.0;

pub(crate) fn target_from_aim(
    grid: &WorldGrid,
    origin: Vec3,
    direction: Vec3,
) -> Option<GridRayHit> {
    grid.raycast(origin, direction, BUILD_REACH).or_else(|| {
        // Keep ground placement usable when the camera points above the floor.
        let forward = direction.xz().normalize_or_zero();
        WorldGrid::floor_target(origin.xz() + forward * BUILD_REACH)
    })
}

static SINGLE_CELL: LazyLock<Footprint> =
    LazyLock::new(|| Footprint::rectangle(UVec3::ONE).expect("a peça de uma célula cabe na grade"));
static CHEST: LazyLock<Footprint> = LazyLock::new(|| {
    Footprint::rectangle(UVec3::splat(2))
        .expect("o baú de 2 × 2 × 2 cabe na grade")
        .with_support_cells(vec![UVec3::ZERO, UVec3::X, UVec3::Z, UVec3::new(1, 0, 1)])
        .expect("as quatro células da base do baú são pontos de apoio")
});

pub(crate) fn selected_placement(
    kind: BuildKind,
    quarter_turns: u8,
    hit: GridRayHit,
) -> Option<(&'static Footprint, GridPose)> {
    let footprint = match kind {
        BuildKind::Conveyor | BuildKind::Collector => &*SINGLE_CELL,
        BuildKind::WoodCube => &*SINGLE_CELL,
        BuildKind::Chest => &*CHEST,
    };
    let turn = match quarter_turns {
        0 => GridTurn::Zero,
        1 => GridTurn::Clockwise90,
        2 => GridTurn::Clockwise180,
        _ => GridTurn::Clockwise270,
    };
    Some((footprint, GridPose::from_hit(footprint, turn, hit)?))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn level_camera_aim_can_place_every_building_on_the_floor() {
        let grid = WorldGrid::default();
        let origin = Vec3::new(0.5, 1.65, 0.5);
        let hit = target_from_aim(&grid, origin, Vec3::NEG_Z).unwrap();
        assert_eq!(hit.cell, UVec3::new(16, 0, 14));

        for kind in [
            BuildKind::Conveyor,
            BuildKind::Collector,
            BuildKind::Chest,
            BuildKind::WoodCube,
        ] {
            let (footprint, pose) = selected_placement(kind, 0, hit).unwrap();
            assert!(grid.can_place(footprint, pose));
        }

        let hit = target_from_aim(&grid, origin, Vec3::NEG_Y).unwrap();
        assert_eq!(hit.cell, UVec3::new(16, 0, 16));
    }
}
