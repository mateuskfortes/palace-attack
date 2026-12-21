use bevy::{
    asset::{LoadState, RecursiveDependencyLoadState},
    prelude::*,
    world_serialization::WorldAsset,
};

use crate::gameplay::{
    factory::{
        inventory::Inventory,
        logistics::belts::{ConveyorBelt, ConveyorSegment},
        storage::chest,
    },
    world::{
        grid::{CELL_SIZE, GridPlacement, GridRayHit, WorldGrid},
        spawning::BuildArea,
    },
};

use super::{BuildKind, placement::selected_placement};

#[derive(Resource)]
pub(crate) struct BuildingModels {
    conveyor_single: Handle<WorldAsset>,
    conveyor_start: Handle<WorldAsset>,
    conveyor_middle: Handle<WorldAsset>,
    conveyor_end: Handle<WorldAsset>,
    chest: Handle<WorldAsset>,
    collector: Handle<WorldAsset>,
    wood_cube_mesh: Handle<Mesh>,
    wood_cube_material: Handle<StandardMaterial>,
}

impl BuildingModels {
    pub(crate) fn scenes_for_warmup(
        &self,
    ) -> impl IntoIterator<Item = (BuildKind, Handle<WorldAsset>)> {
        [
            (BuildKind::Conveyor, self.conveyor_single.clone()),
            (BuildKind::Conveyor, self.conveyor_start.clone()),
            (BuildKind::Conveyor, self.conveyor_middle.clone()),
            (BuildKind::Conveyor, self.conveyor_end.clone()),
            (BuildKind::Chest, self.chest.clone()),
            (BuildKind::Collector, self.collector.clone()),
        ]
    }

    pub(crate) fn conveyor(&self, segment: ConveyorSegment) -> Handle<WorldAsset> {
        match segment {
            ConveyorSegment::Single => self.conveyor_single.clone(),
            ConveyorSegment::Start => self.conveyor_start.clone(),
            ConveyorSegment::Middle => self.conveyor_middle.clone(),
            ConveyorSegment::End => self.conveyor_end.clone(),
        }
    }
}

pub(super) fn load_building_models(
    mut commands: Commands,
    assets: Res<AssetServer>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let load_scene = |path: &'static str| assets.load(GltfAssetLabel::Scene(0).from_asset(path));
    commands.insert_resource(BuildingModels {
        conveyor_single: load_scene(ConveyorSegment::Single.model_path()),
        conveyor_start: load_scene(ConveyorSegment::Start.model_path()),
        conveyor_middle: load_scene(ConveyorSegment::Middle.model_path()),
        conveyor_end: load_scene(ConveyorSegment::End.model_path()),
        chest: load_scene("models/final/cozy_storage_chest.glb"),
        collector: load_scene(
            "models/final/factory/logistics/collectors/wooden_belt_collector/wooden_belt_collector.glb",
        ),
        wood_cube_mesh: meshes.add(Cuboid::new(1.0, 1.0, 1.0)),
        wood_cube_material: materials.add(StandardMaterial {
            base_color: Color::srgb(0.50, 0.25, 0.10),
            perceptual_roughness: 0.9,
            ..default()
        }),
    });
}

pub(super) fn update_conveyor_segments(
    mut commands: Commands,
    grid: Res<WorldGrid>,
    models: Res<BuildingModels>,
    mut belts: ParamSet<(
        Query<(Entity, &GridPlacement, &ConveyorBelt), Added<ConveyorBelt>>,
        Query<(Entity, &GridPlacement, &ConveyorBelt)>,
        Query<&mut ConveyorBelt>,
    )>,
) {
    let added = belts
        .p0()
        .iter()
        .map(|(entity, placement, belt)| (entity, placement.occupied_cells()[0], belt.direction_xz))
        .collect::<Vec<_>>();

    for (entity, cell, direction) in added {
        let delta = IVec3::new(direction.x, 0, direction.y);
        let affected = {
            let belt_query = belts.p1();
            [cell.as_ivec3() - delta, cell.as_ivec3() + delta]
                .into_iter()
                .filter_map(|neighbor| matching_belt_at(&grid, &belt_query, neighbor, direction))
                .chain(std::iter::once(entity))
                .collect::<Vec<_>>()
        };

        for target in affected {
            let (current_segment, next_segment) = {
                let belt_query = belts.p1();
                let Ok((_, placement, belt)) = belt_query.get(target) else {
                    continue;
                };
                let cell = placement.occupied_cells()[0];
                let direction = belt.direction_xz;
                let delta = IVec3::new(direction.x, 0, direction.y);
                let has_previous =
                    matching_belt_at(&grid, &belt_query, cell.as_ivec3() - delta, direction)
                        .is_some();
                let has_next =
                    matching_belt_at(&grid, &belt_query, cell.as_ivec3() + delta, direction)
                        .is_some();
                (
                    belt.segment,
                    ConveyorSegment::from_connections(has_previous, has_next),
                )
            };
            if current_segment != next_segment {
                if let Ok(mut belt) = belts.p2().get_mut(target) {
                    belt.segment = next_segment;
                }
                commands
                    .entity(target)
                    .insert(PendingBuildingModel(models.conveyor(next_segment)));
            }
        }
    }
}

fn matching_belt_at(
    grid: &WorldGrid,
    belts: &Query<'_, '_, (Entity, &GridPlacement, &ConveyorBelt)>,
    cell: IVec3,
    direction: IVec2,
) -> Option<Entity> {
    if !cell.cmpge(IVec3::ZERO).all() {
        return None;
    }
    grid.entity_at(cell.as_uvec3()).filter(|&entity| {
        belts
            .get(entity)
            .is_ok_and(|(_, _, belt)| belt.direction_xz == direction)
    })
}

#[derive(Component)]
pub(super) struct PendingBuildingModel(Handle<WorldAsset>);

pub(super) fn attach_loaded_models(
    mut commands: Commands,
    assets: Res<AssetServer>,
    pending: Query<(Entity, &PendingBuildingModel)>,
) {
    for (entity, model) in &pending {
        match assets.get_load_states(model.0.id()) {
            Some((LoadState::Loaded, _, RecursiveDependencyLoadState::Loaded)) => {
                commands
                    .entity(entity)
                    .insert(WorldAssetRoot(model.0.clone()))
                    .remove::<PendingBuildingModel>();
            }
            Some((LoadState::Failed(error), _, _))
            | Some((_, _, RecursiveDependencyLoadState::Failed(error))) => {
                warn!(
                    "Não foi possível carregar o modelo {:?}: {error}",
                    model.0.path()
                );
                commands.entity(entity).despawn();
            }
            _ => {}
        }
    }
}

#[derive(Event)]
pub(crate) struct PlaceBuilding {
    pub(crate) builder: Entity,
    pub(crate) target: GridRayHit,
    pub(crate) kind: BuildKind,
    pub(crate) quarter_turns: u8,
}

pub(super) fn place_building(
    request: On<PlaceBuilding>,
    mut commands: Commands,
    models: Res<BuildingModels>,
    mut grid: ResMut<WorldGrid>,
    area: Option<Res<BuildArea>>,
    bodies: Query<(), With<Transform>>,
) {
    let Some(area) = area.filter(|_| bodies.contains(request.builder)) else {
        return;
    };
    let Some((footprint, pose)) =
        selected_placement(request.kind, request.quarter_turns, request.target)
    else {
        return;
    };
    let name = match request.kind {
        BuildKind::Conveyor => "Esteira",
        BuildKind::Chest => "Baú",
        BuildKind::Collector => "Coletor de esteira",
        BuildKind::WoodCube => "Cubo de madeira",
    };
    let Ok(entity) = grid.place(
        &mut commands,
        footprint,
        pose,
        request.kind.supports_construction(),
        (ChildOf(area.0), Name::new(name)),
    ) else {
        return;
    };

    let mut building = commands.entity(entity);
    match request.kind {
        BuildKind::Conveyor => {
            building.insert((
                ConveyorBelt::new(request.quarter_turns),
                PendingBuildingModel(models.conveyor(ConveyorSegment::Single)),
            ));
        }
        BuildKind::Chest => {
            building.insert((
                chest::StorageChest,
                Inventory::with_slots(chest::SLOT_COUNT),
                PendingBuildingModel(models.chest.clone()),
            ));
        }
        BuildKind::Collector => {
            building.insert(PendingBuildingModel(models.collector.clone()));
        }
        BuildKind::WoodCube => {
            let mut transform = pose.transform(footprint);
            transform.translation.y += CELL_SIZE * 0.5;
            building.insert((
                transform,
                Mesh3d(models.wood_cube_mesh.clone()),
                MeshMaterial3d(models.wood_cube_material.clone()),
            ));
        }
    }
}
