use bevy::prelude::*;

use crate::gameplay::{
    factory::{
        inventory::Inventory,
        logistics::belts::{ConveyorBelt, ConveyorSegment},
        storage::chest,
    },
    player::PlayerAim,
    world::{
        grid::{GridPlacement, WorldGrid},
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
    direction: IVec2,
}

pub(super) fn update_conveyor_segments(
    grid: Res<WorldGrid>,
    mut changes: MessageReader<BeltTopologyChanged>,
    mut belts: Query<(&GridPlacement, &mut ConveyorBelt)>,
) {
    for &BeltTopologyChanged { cell, direction } in changes.read() {
        let delta = IVec3::new(direction.x, 0, direction.y);
        let cell = cell.as_ivec3();
        let affected = [cell - delta, cell, cell + delta]
            .map(|neighbor| matching_belt_at(&grid, &belts, neighbor, direction));

        for target in affected.into_iter().flatten() {
            let (current_segment, next_segment) = {
                let Ok((placement, belt)) = belts.get(target) else {
                    continue;
                };
                let cell = placement.occupied_cells()[0];
                let direction = belt.direction_xz;
                let delta = IVec3::new(direction.x, 0, direction.y);
                let has_previous =
                    matching_belt_at(&grid, &belts, cell.as_ivec3() - delta, direction).is_some();
                let has_next =
                    matching_belt_at(&grid, &belts, cell.as_ivec3() + delta, direction).is_some();
                (
                    belt.segment,
                    ConveyorSegment::from_connections(has_previous, has_next),
                )
            };
            if current_segment != next_segment {
                let Ok((_, mut belt)) = belts.get_mut(target) else {
                    continue;
                };
                belt.segment = next_segment;
            }
        }
    }
}

fn matching_belt_at(
    grid: &WorldGrid,
    belts: &Query<'_, '_, (&GridPlacement, &mut ConveyorBelt)>,
    cell: IVec3,
    direction: IVec2,
) -> Option<Entity> {
    if !cell.cmpge(IVec3::ZERO).all() {
        return None;
    }
    grid.entity_at(cell.as_uvec3()).filter(|&entity| {
        belts
            .get(entity)
            .is_ok_and(|(_, belt)| belt.direction_xz == direction)
    })
}

#[derive(Event)]
pub(crate) struct PlaceBuilding {
    pub(crate) builder: Entity,
    pub(crate) kind: BuildKind,
    pub(crate) quarter_turns: u8,
}

pub(super) fn place_building(
    request: On<PlaceBuilding>,
    mut commands: Commands,
    mut grid: ResMut<WorldGrid>,
    area: Option<Res<BuildArea>>,
    builders: Query<(&Transform, &PlayerAim)>,
    mut changes: MessageWriter<BeltTopologyChanged>,
) {
    let (Some(area), Ok((body, aim))) = (area, builders.get(request.builder)) else {
        return;
    };
    let (origin, direction) = aim.ray(body);
    let Some(target) = target_from_aim(&grid, origin, direction) else {
        return;
    };
    let Some((footprint, pose)) = selected_placement(request.kind, request.quarter_turns, target)
    else {
        return;
    };
    let Ok(entity) = grid.place(
        &mut commands,
        footprint,
        pose,
        request.kind.supports_construction(),
        (
            ChildOf(area.0),
            Name::new(request.kind.label()),
            request.kind,
        ),
    ) else {
        return;
    };

    let mut building = commands.entity(entity);
    match request.kind {
        BuildKind::Conveyor => {
            let belt = ConveyorBelt::new(request.quarter_turns);
            changes.write(BeltTopologyChanged {
                cell: pose.start,
                direction: belt.direction_xz,
            });
            building.insert(belt);
        }
        BuildKind::Chest => {
            building.insert((
                chest::StorageChest,
                Inventory::with_slots(chest::SLOT_COUNT),
            ));
        }
        BuildKind::Collector | BuildKind::WoodCube => {}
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
    buildings: Query<(&BuildKind, &GridPlacement, Option<&Inventory>)>,
    belts: Query<&ConveyorBelt>,
    mut changes: MessageWriter<BeltTopologyChanged>,
) {
    let Ok((body, aim)) = builders.get(request.builder) else {
        return;
    };
    let (origin, direction) = aim.ray(body);
    let Some(target) = demolition_target(&grid, origin, direction) else {
        return;
    };
    let Some(entity) = target.entity else {
        return;
    };
    let Ok((kind, placement, inventory)) = buildings.get(entity) else {
        return;
    };
    if inventory.is_some_and(|inventory| !inventory.is_empty()) {
        return;
    }
    if kind.supports_construction()
        && placement.occupied_cells().iter().any(|&cell| {
            grid.entity_at(cell + UVec3::Y)
                .is_some_and(|above| above != entity)
        })
    {
        return;
    }

    if let Ok(belt) = belts.get(entity) {
        changes.write(BeltTopologyChanged {
            cell: target.cell,
            direction: belt.direction_xz,
        });
    }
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
            });
            world.flush();
        };

        place(world, non_player);
        world.get_mut::<Transform>(builder).unwrap().translation = Vec3::new(0.5, 8.0, 0.5);
        place(world, builder);
        assert_eq!(world.resource::<WorldGrid>().entity_at(cell), None);

        world.get_mut::<Transform>(builder).unwrap().translation.y = 0.0;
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
    fn conveyor_segments_update_when_placing_and_demolishing() {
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
            });
            app.update();
            app.world().resource::<WorldGrid>().entity_at(cell).unwrap()
        };
        let segment = |app: &App, entity| app.world().get::<ConveyorBelt>(entity).unwrap().segment;

        let first_cell = UVec3::new(16, 0, 16);
        let middle_cell = first_cell + UVec3::X;
        let last_cell = middle_cell + UVec3::X;
        let perpendicular_cell = last_cell + UVec3::X;

        let first = place(&mut app, first_cell, 0);
        assert_eq!(segment(&app, first), Single);
        let middle = place(&mut app, middle_cell, 0);
        assert_eq!([segment(&app, first), segment(&app, middle)], [Start, End]);
        let last = place(&mut app, last_cell, 0);
        let perpendicular = place(&mut app, perpendicular_cell, 1);
        assert_eq!(
            [first, middle, last, perpendicular].map(|entity| segment(&app, entity)),
            [Start, Middle, End, Single],
        );

        aim_at(&mut app, middle_cell);
        app.world_mut().trigger(RemoveBuilding { builder });
        app.update();

        let grid = app.world().resource::<WorldGrid>();
        assert!(app.world().get_entity(middle).is_err());
        assert_eq!(grid.entity_at(middle_cell), None);
        for (cell, entity) in [
            (first_cell, first),
            (last_cell, last),
            (perpendicular_cell, perpendicular),
        ] {
            assert_eq!(grid.entity_at(cell), Some(entity));
            assert_eq!(segment(&app, entity), Single);
        }
    }
}
