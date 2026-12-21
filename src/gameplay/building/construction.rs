use bevy::{
    asset::{LoadState, RecursiveDependencyLoadState},
    prelude::*,
    world_serialization::WorldAsset,
};

use crate::gameplay::{
    factory::{
        inventory::Inventory,
        logistics::belts::{ConveyorBelt, MODEL_PATH},
        storage::chest,
    },
    world::{
        grid::{CELL_SIZE, GridRayHit, WorldGrid},
        spawning::BuildArea,
    },
};

use super::{BuildKind, placement::selected_placement};

#[derive(Resource)]
pub(crate) struct BuildingModels {
    conveyor: Handle<WorldAsset>,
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
            (BuildKind::Conveyor, self.conveyor.clone()),
            (BuildKind::Chest, self.chest.clone()),
            (BuildKind::Collector, self.collector.clone()),
        ]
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
        conveyor: load_scene(MODEL_PATH),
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
            building.insert((ConveyorBelt, PendingBuildingModel(models.conveyor.clone())));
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
