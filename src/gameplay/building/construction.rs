use bevy::prelude::*;

use crate::gameplay::{
    factory::{
        inventory::Inventory,
        logistics::belts::{ConveyorBelt, MODEL_PATH},
        storage::chest,
    },
    world::{
        grid::{GridRayHit, WorldGrid},
        spawning::BuildArea,
    },
};

use super::{BuildKind, placement::selected_placement};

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
    assets: Res<AssetServer>,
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
    let (model, name) = match request.kind {
        BuildKind::Conveyor => (MODEL_PATH, "Esteira"),
        BuildKind::Chest => ("models/final/cozy_storage_chest.glb", "Baú"),
        BuildKind::Collector => (
            "models/final/factory/logistics/collectors/wooden_belt_collector/wooden_belt_collector.glb",
            "Coletor de esteira",
        ),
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
            building.insert(ConveyorBelt);
        }
        BuildKind::Chest => {
            building.insert((
                chest::StorageChest,
                Inventory::with_slots(chest::SLOT_COUNT),
            ));
        }
        BuildKind::Collector => {}
    }
    building.insert(WorldAssetRoot(
        assets.load(GltfAssetLabel::Scene(0).from_asset(model)),
    ));
}
