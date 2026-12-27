use std::sync::LazyLock;

use bevy::prelude::*;

use crate::gameplay::{
    factory::logistics::belts::MODEL_HEIGHT,
    world::grid::{CELL_SIZE, Footprint, GridPose, GridRayHit, GridTurn, WorldGrid},
};

use super::BuildKind;

const BUILD_REACH: f32 = 8.0;
// Give controller and mouse aim about five degrees of tolerance around the horizon.
const LEVEL_AIM_Y: f32 = 0.087;

pub(super) fn demolition_target(
    grid: &WorldGrid,
    origin: Vec3,
    direction: Vec3,
) -> Option<GridRayHit> {
    let hit = grid.raycast(origin, direction, BUILD_REACH)?;
    hit.entity?;
    Some(hit)
}

pub(crate) fn target_from_aim(
    grid: &WorldGrid,
    origin: Vec3,
    direction: Vec3,
) -> Option<GridRayHit> {
    let direction = direction.normalize_or_zero();
    let direct_hit = grid.raycast(origin, direction, BUILD_REACH);
    if direction.y.abs() > LEVEL_AIM_Y || direction == Vec3::ZERO {
        return direct_hit;
    }

    let is_raised = |hit: &GridRayHit| hit.entity.is_some() || hit.cell.y > 0;
    direct_hit.filter(is_raised).or_else(|| {
        let endpoint = origin + direction * BUILD_REACH;
        grid.raycast(endpoint, Vec3::NEG_Y, endpoint.y)
            .filter(is_raised)
    })
}

static SINGLE_CELL: LazyLock<Footprint> =
    LazyLock::new(|| Footprint::rectangle(UVec3::ONE).expect("a peça de uma célula cabe na grade"));
static CONVEYOR: LazyLock<Footprint> = LazyLock::new(|| {
    Footprint::rectangle(UVec3::ONE)
        .expect("a esteira cabe em uma célula")
        .with_aim_top_fraction(MODEL_HEIGHT / CELL_SIZE)
});
static CHEST: LazyLock<Footprint> = LazyLock::new(|| {
    Footprint::rectangle(UVec3::splat(2))
        .expect("o baú de 2 × 2 × 2 cabe na grade")
        .with_support_cells(vec![UVec3::ZERO, UVec3::X, UVec3::Z, UVec3::new(1, 0, 1)])
        .expect("as quatro células da base do baú são pontos de apoio")
});
static HOPPER: LazyLock<Footprint> = LazyLock::new(|| {
    Footprint::rectangle(UVec3::ONE)
        .expect("o funil cabe em uma célula")
        .with_support_cells(vec![UVec3::ZERO])
        .expect("a base do funil é um ponto de apoio")
});

pub(crate) fn footprint_for(kind: BuildKind) -> &'static Footprint {
    match kind {
        BuildKind::Conveyor => &CONVEYOR,
        BuildKind::Chest => &CHEST,
        BuildKind::Hopper => &HOPPER,
        BuildKind::Collector | BuildKind::WoodCube => &SINGLE_CELL,
    }
}

pub(crate) fn selected_placement(
    kind: BuildKind,
    quarter_turns: u8,
    hit: GridRayHit,
) -> Option<(&'static Footprint, GridPose)> {
    let footprint = footprint_for(kind);
    let turn = match quarter_turns % 4 {
        0 => GridTurn::Zero,
        1 => GridTurn::Clockwise90,
        2 => GridTurn::Clockwise180,
        _ => GridTurn::Clockwise270,
    };
    let pose = GridPose::from_hit(footprint, turn, hit)?;
    pose.fits(footprint).then_some((footprint, pose))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn level_aim_targets_top_of_stack_at_maximum_reach() {
        use bevy::ecs::system::RunSystemOnce;

        let mut world = World::new();
        world.init_resource::<WorldGrid>();
        let origin = Vec3::new(0.5, 3.65, 0.5);
        assert!(target_from_aim(world.resource::<WorldGrid>(), origin, Vec3::NEG_Z).is_none());

        let top = world
            .run_system_once(|mut commands: Commands, mut grid: ResMut<WorldGrid>| {
                let footprint = Footprint::rectangle(UVec3::ONE).unwrap();
                let mut place_cube = |start| {
                    grid.place(
                        &mut commands,
                        &footprint,
                        GridPose {
                            start,
                            turn: GridTurn::Zero,
                        },
                        BuildKind::WoodCube,
                        (),
                    )
                    .unwrap()
                };
                place_cube(UVec3::new(16, 0, 14));
                place_cube(UVec3::new(16, 0, 8));
                place_cube(UVec3::new(16, 1, 8))
            })
            .unwrap();

        let grid = world.resource::<WorldGrid>();
        let hit = target_from_aim(grid, origin, Vec3::NEG_Z).unwrap();
        assert_eq!(hit.entity, Some(top));
        assert_eq!(hit.normal, IVec3::Y);
        let (footprint, pose) = selected_placement(BuildKind::WoodCube, 0, hit).unwrap();
        assert_eq!(pose.start, UVec3::new(16, 2, 8));
        assert!(grid.can_place(footprint, pose, BuildKind::WoodCube));
    }

    #[test]
    fn aiming_at_the_visible_belt_top_previews_the_cell_above() {
        use bevy::ecs::system::RunSystemOnce;

        let mut world = World::new();
        world.init_resource::<WorldGrid>();
        let cell = UVec3::new(16, 0, 15);
        let belt = world
            .run_system_once(move |mut commands: Commands, mut grid: ResMut<WorldGrid>| {
                grid.place(
                    &mut commands,
                    &CONVEYOR,
                    GridPose {
                        start: cell,
                        turn: GridTurn::Zero,
                    },
                    BuildKind::Conveyor,
                    (),
                )
                .unwrap()
            })
            .unwrap();
        let grid = world.resource::<WorldGrid>();
        let origin = Vec3::new(0.5, 1.65, 1.7);
        let top = Vec3::new(0.5, MODEL_HEIGHT, -0.5);

        let hit = target_from_aim(grid, origin, top - origin).unwrap();
        assert_eq!(hit.entity, Some(belt));
        assert_eq!(hit.normal, IVec3::Y);
        let (footprint, pose) = selected_placement(BuildKind::WoodCube, 0, hit).unwrap();
        assert_eq!(pose.start, cell + UVec3::Y);
        assert!(!grid.can_place(footprint, pose, BuildKind::WoodCube));
        let (footprint, pose) = selected_placement(BuildKind::Hopper, 0, hit).unwrap();
        assert!(grid.can_place(footprint, pose, BuildKind::Hopper));

        assert!(
            grid.raycast(Vec3::new(0.5, 0.6, 1.7), Vec3::NEG_Z, 5.0)
                .is_none()
        );
        let side = grid
            .raycast(Vec3::new(0.5, 0.25, 1.7), Vec3::NEG_Z, 5.0)
            .unwrap();
        assert_eq!(side.normal, IVec3::Z);
    }

    #[test]
    fn aiming_past_a_building_on_the_edge_hides_the_preview() {
        use crate::gameplay::world::grid::GRID_WIDTH;

        let last_x = (GRID_WIDTH / CELL_SIZE) as u32 - 1;
        let hit = GridRayHit {
            cell: UVec3::new(last_x, 0, 10),
            normal: IVec3::X,
            entity: Some(Entity::PLACEHOLDER),
            terrain_y: None,
        };

        assert!(selected_placement(BuildKind::Conveyor, 0, hit).is_none());
        assert!(selected_placement(BuildKind::Chest, 0, hit).is_none());
    }

    #[test]
    fn aim_down_still_places_buildings_on_the_floor() {
        let grid = WorldGrid::default();
        let origin = Vec3::new(0.5, 1.65, 0.5);
        let hit = target_from_aim(&grid, origin, Vec3::NEG_Y).unwrap();
        assert_eq!(hit.cell, UVec3::new(16, 0, 16));

        for kind in [
            BuildKind::Conveyor,
            BuildKind::Collector,
            BuildKind::Chest,
            BuildKind::WoodCube,
            BuildKind::Hopper,
        ] {
            let (footprint, pose) = selected_placement(kind, 0, hit).unwrap();
            assert!(grid.can_place(footprint, pose, kind));
        }
    }
}
