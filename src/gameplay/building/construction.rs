use bevy::prelude::*;

use crate::gameplay::{
    factory::{
        inventory::Inventory,
        logistics::hoppers::{Hopper, HopperTopologyChanged},
        logistics::{
            belts::{BeltCollector, BeltTopology, ConveyorBelt, ConveyorSegment, CurveTurn},
            flow::TransportLoad,
        },
        storage::chest,
    },
    player::PlayerAim,
    world::{
        grid::{GridPlacement, GridPose, WorldGrid},
        spawning::BuildArea,
    },
};

use super::{
    BuildKind,
    placement::{demolition_target, selected_placement, target_from_aim},
};

#[derive(Message)]
pub(super) struct BeltTopologyChanged {
    cell: UVec3,
}

// An input change can also affect the belt feeding the changed neighbor.
const BELT_UPDATE_RADIUS: i32 = 2;

pub(super) fn update_conveyor_segments(
    grid: Res<WorldGrid>,
    mut changes: MessageReader<BeltTopologyChanged>,
    mut belts: ParamSet<(
        Query<(Entity, &GridPlacement, &ConveyorBelt)>,
        Query<&mut ConveyorBelt>,
    )>,
) {
    for &BeltTopologyChanged { cell } in changes.read() {
        let affected = {
            let belt_query = belts.p0();
            let mut affected = Vec::with_capacity((2 * BELT_UPDATE_RADIUS + 1).pow(2) as usize);
            for x in -BELT_UPDATE_RADIUS..=BELT_UPDATE_RADIUS {
                for z in -BELT_UPDATE_RADIUS..=BELT_UPDATE_RADIUS {
                    if let Some(entity) =
                        entity_at(&grid, &belt_query, cell.as_ivec3() + IVec3::new(x, 0, z))
                    {
                        affected.push(entity);
                    }
                }
            }
            affected
        };

        for target in affected {
            let (occupied, direction) = {
                let belt_query = belts.p0();
                let Ok((_, placement, belt)) = belt_query.get(target) else {
                    continue;
                };
                (placement.occupied_cells()[0], belt.direction_xz)
            };
            let occupied = occupied.as_ivec3();
            let curve_input = curve_input_at(&grid, &belts.p0(), occupied, direction);
            let has_next =
                belt_accepts_input_at(&grid, &belts.p0(), occupied + delta(direction), direction);
            let topology = if let Some(input_xz) = curve_input {
                BeltTopology::Curve {
                    input_xz,
                    output_connected: has_next,
                }
            } else {
                let has_previous =
                    belt_output_at(&grid, &belts.p0(), occupied - delta(direction), direction)
                        .is_some();
                BeltTopology::Straight(ConveyorSegment::from_connections(has_previous, has_next))
            };

            let mut belt_query = belts.p1();
            let Ok(mut belt) = belt_query.get_mut(target) else {
                continue;
            };
            if belt.topology != topology {
                debug!(?target, cell = ?occupied, ?direction, before = ?belt.topology, ?topology, "Topologia da esteira atualizada");
                belt.topology = topology;
            }
        }
    }
}

const BELT_DIRECTIONS: [IVec2; 4] = [IVec2::X, IVec2::Y, IVec2::NEG_X, IVec2::NEG_Y];

fn delta(direction: IVec2) -> IVec3 {
    IVec3::new(direction.x, 0, direction.y)
}

fn entity_at(
    grid: &WorldGrid,
    belts: &Query<'_, '_, (Entity, &GridPlacement, &ConveyorBelt)>,
    cell: IVec3,
) -> Option<Entity> {
    if !cell.cmpge(IVec3::ZERO).all() {
        return None;
    }
    grid.entity_at(cell.as_uvec3())
        .filter(|&entity| belts.get(entity).is_ok())
}

fn belt_output_at(
    grid: &WorldGrid,
    belts: &Query<'_, '_, (Entity, &GridPlacement, &ConveyorBelt)>,
    cell: IVec3,
    direction: IVec2,
) -> Option<Entity> {
    entity_at(grid, belts, cell).filter(|&entity| {
        belts
            .get(entity)
            .is_ok_and(|(_, _, belt)| belt.direction_xz == direction)
    })
}

fn curve_input_at(
    grid: &WorldGrid,
    belts: &Query<'_, '_, (Entity, &GridPlacement, &ConveyorBelt)>,
    cell: IVec3,
    output: IVec2,
) -> Option<IVec2> {
    let mut input = None;
    for direction in BELT_DIRECTIONS {
        if belt_output_at(grid, belts, cell - delta(direction), direction).is_some()
            && input.replace(direction).is_some()
        {
            return None;
        }
    }
    input.filter(|&direction| CurveTurn::from_directions(direction, output).is_some())
}

fn belt_accepts_input_at(
    grid: &WorldGrid,
    belts: &Query<'_, '_, (Entity, &GridPlacement, &ConveyorBelt)>,
    cell: IVec3,
    input: IVec2,
) -> bool {
    let Some(entity) = entity_at(grid, belts, cell) else {
        return false;
    };
    let Ok((_, placement, belt)) = belts.get(entity) else {
        return false;
    };
    let cell = placement.occupied_cells()[0].as_ivec3();
    curve_input_at(grid, belts, cell, belt.direction_xz).unwrap_or(belt.direction_xz) == input
}

#[derive(Event)]
pub(crate) struct PlaceBuilding {
    pub(crate) builder: Entity,
    pub(crate) kind: BuildKind,
    pub(crate) quarter_turns: u8,
    pub(crate) expected_pose: Option<GridPose>,
}

pub(super) fn place_building(
    request: On<PlaceBuilding>,
    mut commands: Commands,
    mut grid: ResMut<WorldGrid>,
    area: Option<Res<BuildArea>>,
    builders: Query<(&Transform, &PlayerAim)>,
    mut changes: MessageWriter<BeltTopologyChanged>,
    mut hopper_changes: MessageWriter<HopperTopologyChanged>,
) {
    let builder = request.builder;
    let kind = request.kind.label();
    debug!(?builder, kind, turns = request.quarter_turns, expected = ?request.expected_pose, "Colocação solicitada");
    let (Some(area), Ok((body, aim))) = (area, builders.get(builder)) else {
        debug!(?builder, "Colocação ignorada: área ou jogador indisponível");
        return;
    };
    let (origin, direction) = aim.ray(body);
    let Some(target) = target_from_aim(&grid, origin, direction) else {
        debug!(?builder, ?origin, ?direction, "Colocação sem alvo");
        return;
    };
    let Some((footprint, pose)) = selected_placement(request.kind, request.quarter_turns, target)
    else {
        debug!(?builder, cell = ?target.cell, face = ?target.normal, "Alvo fora da grade de colocação");
        return;
    };
    if request
        .expected_pose
        .is_some_and(|expected| expected != pose)
    {
        debug!(?builder, expected = ?request.expected_pose, ?pose, "A mira mudou desde a prévia");
        return;
    }
    let entity = match grid.place(
        &mut commands,
        footprint,
        pose,
        request.kind,
        (ChildOf(area.0), Name::new(request.kind.label())),
    ) {
        Ok(entity) => entity,
        Err(reason) => {
            debug!(
                ?builder,
                kind,
                ?pose,
                ?reason,
                "Colocação rejeitada pela grade"
            );
            return;
        }
    };
    debug!(?builder, ?entity, kind, ?pose, "Peça colocada");

    let mut building = commands.entity(entity);
    match request.kind {
        BuildKind::Conveyor => {
            let belt = ConveyorBelt::new(request.quarter_turns);
            changes.write(BeltTopologyChanged { cell: pose.start });
            building.insert(belt);
        }
        BuildKind::Chest => {
            building.insert((
                chest::StorageChest,
                Inventory::with_slots(chest::SLOT_COUNT),
            ));
        }
        BuildKind::Hopper => {
            hopper_changes.write(HopperTopologyChanged { cell: pose.start });
            building.insert(Hopper::default());
        }
        BuildKind::Collector => {
            building.insert(BeltCollector::new(request.quarter_turns));
        }
        BuildKind::WoodCube => {}
    }
}

#[derive(Event)]
pub(crate) struct RemoveBuilding {
    pub(crate) builder: Entity,
}

pub(super) fn remove_building(
    request: On<RemoveBuilding>,
    mut commands: Commands,
    grid: Res<WorldGrid>,
    builders: Query<(&Transform, &PlayerAim)>,
    buildings: Query<(&GridPlacement, Option<&Inventory>, Option<&TransportLoad>), With<BuildKind>>,
    belts: Query<&ConveyorBelt>,
    mut changes: MessageWriter<BeltTopologyChanged>,
    hoppers: Query<&Hopper>,
    mut hopper_changes: MessageWriter<HopperTopologyChanged>,
) {
    let builder = request.builder;
    debug!(?builder, "Demolição solicitada");
    let Ok((body, aim)) = builders.get(builder) else {
        debug!(?builder, "Demolição sem jogador válido");
        return;
    };
    let (origin, direction) = aim.ray(body);
    let Some(target) = demolition_target(&grid, origin, direction) else {
        debug!(?builder, ?origin, ?direction, "Demolição sem alvo");
        return;
    };
    let Some(entity) = target.entity else {
        return;
    };
    let Ok((placement, inventory, load)) = buildings.get(entity) else {
        debug!(?entity, "Alvo não é uma construção demolível");
        return;
    };
    if inventory.is_some_and(|inventory| !inventory.is_empty())
        || load.is_some_and(|load| !load.is_empty())
    {
        debug!(?entity, "Demolição bloqueada: contém itens");
        return;
    }
    if grid.supports_other_building(placement) {
        debug!(?entity, "Demolição bloqueada: apoia outra construção");
        return;
    }

    if belts.get(entity).is_ok() {
        changes.write(BeltTopologyChanged { cell: target.cell });
    }
    if hoppers.get(entity).is_ok() {
        hopper_changes.write(HopperTopologyChanged { cell: target.cell });
    }
    debug!(?builder, ?entity, cell = ?target.cell, "Peça demolida");
    commands.entity(entity).despawn();
}

#[cfg(test)]
pub(super) mod tests {
    use super::*;
    pub(crate) fn construction_app() -> (App, Entity) {
        let mut app = App::new();
        app.init_resource::<WorldGrid>()
            .add_plugins(crate::gameplay::building::plugin);
        let world = app.world_mut();
        let area = world.spawn_empty().id();
        world.insert_resource(BuildArea(area));
        let mut aim = PlayerAim::default();
        aim.pitch = -std::f32::consts::FRAC_PI_2;
        let builder = world.spawn((Transform::default(), aim)).id();
        (app, builder)
    }

    #[test]
    fn placement_validates_the_builder_and_creates_inventory_without_assets() {
        let (mut app, builder) = construction_app();
        let world = app.world_mut();
        let non_player = world.spawn(Transform::from_xyz(0.5, 0.0, 0.5)).id();
        let cell = UVec3::new(16, 0, 16);
        let place = |world: &mut World, builder| {
            world.trigger(PlaceBuilding {
                builder,
                kind: BuildKind::Chest,
                quarter_turns: 0,
                expected_pose: None,
            });
            world.flush();
        };

        place(world, non_player);
        world.get_mut::<Transform>(builder).unwrap().translation = Vec3::new(0.5, 8.0, 0.5);
        place(world, builder);
        assert_eq!(world.resource::<WorldGrid>().entity_at(cell), None);

        world.get_mut::<Transform>(builder).unwrap().translation.y = 0.0;
        world.trigger(PlaceBuilding {
            builder,
            kind: BuildKind::Chest,
            quarter_turns: 0,
            expected_pose: Some(GridPose {
                start: cell + UVec3::X,
                turn: crate::gameplay::world::grid::GridTurn::Zero,
            }),
        });
        world.flush();
        assert_eq!(world.resource::<WorldGrid>().entity_at(cell), None);
        place(world, builder);
        let chest = world.resource::<WorldGrid>().entity_at(cell).unwrap();
        assert!(world.get::<chest::StorageChest>(chest).is_some());
        assert_eq!(
            world.get::<Inventory>(chest).unwrap().slot_count(),
            chest::SLOT_COUNT
        );
        assert!(world.get::<Children>(chest).is_none());
    }

    #[test]
    fn placed_collector_axis_matches_the_model_opening_in_each_rotation() {
        for quarter_turns in 0..4 {
            let (mut app, builder) = construction_app();
            let world = app.world_mut();
            world.trigger(PlaceBuilding {
                builder,
                kind: BuildKind::Collector,
                quarter_turns,
                expected_pose: None,
            });
            world.flush();

            let collector = world
                .resource::<WorldGrid>()
                .entity_at(UVec3::new(16, 0, 16))
                .unwrap();
            let transform = world.get::<Transform>(collector).unwrap();
            let axis = world.get::<BeltCollector>(collector).unwrap().0;
            let model_opening = (transform.rotation * Vec3::Z).xz();
            assert!(axis.as_vec2().abs_diff_eq(model_opening, 1e-6));
        }
    }

    #[test]
    fn selective_support_allows_hoppers_but_rejects_wood_cubes() {
        for (base, height) in [(BuildKind::Conveyor, 1), (BuildKind::Chest, 2)] {
            let (mut app, builder) = construction_app();
            let world = app.world_mut();
            let place = |world: &mut World, kind, y| {
                world.get_mut::<Transform>(builder).unwrap().translation = Vec3::new(0.5, y, 0.5);
                world.trigger(PlaceBuilding {
                    builder,
                    kind,
                    quarter_turns: 0,
                    expected_pose: None,
                });
                world.flush();
            };
            place(world, base, 0.0);
            let base_cell = UVec3::new(16, height - 1, 16);
            let top_cell = base_cell + UVec3::Y;
            let grid = |world: &World, cell| world.resource::<WorldGrid>().entity_at(cell);
            let base_entity = grid(world, base_cell).unwrap();

            place(world, BuildKind::WoodCube, height as f32);
            assert_eq!(grid(world, top_cell), None);
            place(world, BuildKind::Hopper, height as f32);
            let hopper = grid(world, top_cell).unwrap();
            assert!(world.get::<Hopper>(hopper).is_some());

            // Aim from the side below the hopper so demolition hits the base first.
            *world.get_mut::<PlayerAim>(builder).unwrap() = PlayerAim::default();
            let body = Transform::from_xyz(0.5, 0.2 - crate::gameplay::PLAYER_HEIGHT, 3.0);
            *world.get_mut::<Transform>(builder).unwrap() = body;
            let (origin, direction) = PlayerAim::default().ray(&body);
            assert_eq!(
                demolition_target(world.resource::<WorldGrid>(), origin, direction)
                    .and_then(|hit| hit.entity),
                Some(base_entity)
            );
            world.trigger(RemoveBuilding { builder });
            world.flush();
            assert_eq!(grid(world, base_cell), Some(base_entity));
        }
    }

    #[test]
    fn hopper_segments_follow_their_own_neighbors_when_stacking_and_demolishing() {
        use crate::gameplay::factory::logistics::hoppers::HopperSegment::{
            Bottom, Middle, Solo, Top,
        };

        let (mut app, builder) = construction_app();
        let base = UVec3::new(16, 0, 16);
        let aim_down_from = |app: &mut App, height| {
            app.world_mut()
                .get_mut::<Transform>(builder)
                .unwrap()
                .translation = Vec3::new(0.5, height, 0.5);
        };
        let segment_at = |app: &App, height| {
            let world = app.world();
            let entity = world
                .resource::<WorldGrid>()
                .entity_at(base + UVec3::Y * height)?;
            Some(world.get::<Hopper>(entity).unwrap().segment)
        };

        for height in 0..4 {
            aim_down_from(&mut app, height as f32);
            app.world_mut().trigger(PlaceBuilding {
                builder,
                kind: BuildKind::Hopper,
                quarter_turns: 0,
                expected_pose: None,
            });
            app.update();
            assert_eq!(
                segment_at(&app, height),
                Some(if height == 0 { Solo } else { Top })
            );
        }

        assert_eq!(
            [0, 1, 2, 3].map(|height| segment_at(&app, height)),
            [Some(Bottom), Some(Middle), Some(Middle), Some(Top)]
        );

        aim_down_from(&mut app, 3.0);
        app.world_mut().trigger(RemoveBuilding { builder });
        app.update();
        assert_eq!(
            [0, 1, 2, 3].map(|height| segment_at(&app, height)),
            [Some(Bottom), Some(Middle), Some(Top), None]
        );
    }

    #[test]
    fn conveyor_segments_update_when_placing_and_demolishing() {
        use BeltTopology::{Curve, Straight};
        use ConveyorSegment::{End, Middle, Single, Start};

        let (mut app, builder) = construction_app();
        let aim_at = |app: &mut App, cell: UVec3| {
            app.world_mut()
                .get_mut::<Transform>(builder)
                .unwrap()
                .translation = Vec3::new(cell.x as f32 - 15.5, 0.0, cell.z as f32 - 15.5);
        };
        let place = |app: &mut App, cell, quarter_turns| {
            aim_at(app, cell);
            app.world_mut().trigger(PlaceBuilding {
                builder,
                kind: BuildKind::Conveyor,
                quarter_turns,
                expected_pose: None,
            });
            app.update();
            app.world().resource::<WorldGrid>().entity_at(cell).unwrap()
        };
        let topology =
            |app: &App, entity| app.world().get::<ConveyorBelt>(entity).unwrap().topology;

        let first_cell = UVec3::new(16, 0, 16);
        let middle_cell = first_cell + UVec3::X;
        let last_cell = middle_cell + UVec3::X;
        let perpendicular_cell = last_cell + UVec3::X;

        let first = place(&mut app, first_cell, 0);
        assert_eq!(topology(&app, first), Straight(Single));
        let middle = place(&mut app, middle_cell, 0);
        assert_eq!(
            [topology(&app, first), topology(&app, middle)],
            [Straight(Start), Straight(End)]
        );
        let last = place(&mut app, last_cell, 0);
        let perpendicular = place(&mut app, perpendicular_cell, 1);
        let curve = Curve {
            input_xz: IVec2::X,
            output_connected: false,
        };
        assert_eq!(
            [first, middle, last, perpendicular].map(|entity| topology(&app, entity)),
            [Straight(Start), Straight(Middle), Straight(Middle), curve],
        );

        aim_at(&mut app, middle_cell);
        app.world_mut().trigger(RemoveBuilding { builder });
        app.update();

        let grid = app.world().resource::<WorldGrid>();
        assert!(app.world().get_entity(middle).is_err());
        assert_eq!(grid.entity_at(middle_cell), None);
        for (cell, entity, expected) in [
            (first_cell, first, Straight(Single)),
            (last_cell, last, Straight(Start)),
            (perpendicular_cell, perpendicular, curve),
        ] {
            assert_eq!(grid.entity_at(cell), Some(entity));
            assert_eq!(topology(&app, entity), expected);
        }
    }

    #[test]
    fn perpendicular_belts_form_a_curve_and_update_its_output_connection() {
        let (mut app, builder) = construction_app();
        let aim_at = |app: &mut App, cell: UVec3| {
            app.world_mut()
                .get_mut::<Transform>(builder)
                .unwrap()
                .translation = Vec3::new(cell.x as f32 - 15.5, 0.0, cell.z as f32 - 15.5);
        };
        let place = |app: &mut App, cell, quarter_turns| {
            aim_at(app, cell);
            app.world_mut().trigger(PlaceBuilding {
                builder,
                kind: BuildKind::Conveyor,
                quarter_turns,
                expected_pose: None,
            });
            app.update();
            app.world().resource::<WorldGrid>().entity_at(cell).unwrap()
        };

        let input_cell = UVec3::new(16, 0, 16);
        let curve_cell = input_cell + UVec3::X;
        let output_cell = curve_cell + UVec3::Z;
        let input = place(&mut app, input_cell, 0);
        let curve = place(&mut app, curve_cell, 1);
        let topology =
            |app: &App, entity| app.world().get::<ConveyorBelt>(entity).unwrap().topology;
        assert_eq!(
            topology(&app, curve),
            BeltTopology::Curve {
                input_xz: IVec2::X,
                output_connected: false,
            }
        );

        place(&mut app, output_cell, 1);
        let connected_curve = BeltTopology::Curve {
            input_xz: IVec2::X,
            output_connected: true,
        };
        assert_eq!(topology(&app, curve), connected_curve);

        let competing_cell = curve_cell + UVec3::X;
        assert_eq!(
            topology(&app, input),
            BeltTopology::Straight(ConveyorSegment::Start)
        );
        place(&mut app, competing_cell, 2);
        assert_eq!(
            topology(&app, curve),
            BeltTopology::Straight(ConveyorSegment::Start)
        );
        assert_eq!(
            topology(&app, input),
            BeltTopology::Straight(ConveyorSegment::Single)
        );

        aim_at(&mut app, competing_cell);
        app.world_mut().trigger(RemoveBuilding { builder });
        app.update();
        assert_eq!(
            topology(&app, input),
            BeltTopology::Straight(ConveyorSegment::Start)
        );
        assert_eq!(topology(&app, curve), connected_curve);
    }
}
