use bevy::{
    asset::{LoadState, RecursiveDependencyLoadState},
    prelude::*,
    world_serialization::{WorldAsset, WorldAssetRoot},
};

use crate::gameplay::{
    building::{BuildKind, ConveyorTopology, placement::footprint_for},
    factory::logistics::belts::{ConveyorBelt, ConveyorSegment, CurveTurn, MODEL_HEIGHT},
    world::grid::CELL_SIZE,
};

pub(super) fn plugin(app: &mut App) {
    app.add_systems(Startup, load_building_models).add_systems(
        Update,
        (queue_building_models, attach_loaded_models)
            .chain()
            .after(ConveyorTopology),
    );
}

pub(super) const fn conveyor_model_path(segment: ConveyorSegment) -> &'static str {
    segment.model_path()
}

#[derive(Resource)]
pub(in crate::screens) struct BuildingModels {
    conveyor_single: Handle<WorldAsset>,
    conveyor_start: Handle<WorldAsset>,
    conveyor_middle: Handle<WorldAsset>,
    conveyor_end: Handle<WorldAsset>,
    curve_left: Handle<WorldAsset>,
    curve_right: Handle<WorldAsset>,
    curve_left_rounded_output: Handle<WorldAsset>,
    curve_right_rounded_output: Handle<WorldAsset>,
    chest: Handle<WorldAsset>,
    collector: Handle<WorldAsset>,
    wood_cube_mesh: Handle<Mesh>,
    wood_cube_material: Handle<StandardMaterial>,
}

impl BuildingModels {
    pub(in crate::screens) fn scenes_for_warmup(
        &self,
    ) -> impl IntoIterator<Item = (BuildKind, Handle<WorldAsset>)> {
        [
            (BuildKind::Conveyor, self.conveyor_single.clone()),
            (BuildKind::Conveyor, self.conveyor_start.clone()),
            (BuildKind::Conveyor, self.conveyor_middle.clone()),
            (BuildKind::Conveyor, self.conveyor_end.clone()),
            (BuildKind::Conveyor, self.curve_left.clone()),
            (BuildKind::Conveyor, self.curve_right.clone()),
            (BuildKind::Conveyor, self.curve_left_rounded_output.clone()),
            (BuildKind::Conveyor, self.curve_right_rounded_output.clone()),
            (BuildKind::Chest, self.chest.clone()),
            (BuildKind::Collector, self.collector.clone()),
        ]
    }

    fn conveyor(&self, segment: ConveyorSegment) -> Handle<WorldAsset> {
        match segment {
            ConveyorSegment::Single => self.conveyor_single.clone(),
            ConveyorSegment::Start => self.conveyor_start.clone(),
            ConveyorSegment::Middle => self.conveyor_middle.clone(),
            ConveyorSegment::End => self.conveyor_end.clone(),
        }
    }

    fn curve(&self, turn: CurveTurn, output_connected: bool) -> Handle<WorldAsset> {
        match (turn, output_connected) {
            (CurveTurn::Left, true) => self.curve_left.clone(),
            (CurveTurn::Right, true) => self.curve_right.clone(),
            (CurveTurn::Left, false) => self.curve_left_rounded_output.clone(),
            (CurveTurn::Right, false) => self.curve_right_rounded_output.clone(),
        }
    }
}

fn load_building_models(
    mut commands: Commands,
    assets: Res<AssetServer>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let load_scene = |path: &'static str| assets.load(GltfAssetLabel::Scene(0).from_asset(path));
    commands.insert_resource(BuildingModels {
        conveyor_single: load_scene(conveyor_model_path(ConveyorSegment::Single)),
        conveyor_start: load_scene(conveyor_model_path(ConveyorSegment::Start)),
        conveyor_middle: load_scene(conveyor_model_path(ConveyorSegment::Middle)),
        conveyor_end: load_scene(conveyor_model_path(ConveyorSegment::End)),
        curve_left: load_scene(CurveTurn::Left.model_path(true)),
        curve_right: load_scene(CurveTurn::Right.model_path(true)),
        curve_left_rounded_output: load_scene(CurveTurn::Left.model_path(false)),
        curve_right_rounded_output: load_scene(CurveTurn::Right.model_path(false)),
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

fn queue_building_models(
    mut commands: Commands,
    models: Res<BuildingModels>,
    new_buildings: Query<(Entity, &BuildKind), Added<BuildKind>>,
    mut changed_belts: Query<(Entity, &ConveyorBelt, &mut Transform), Changed<ConveyorBelt>>,
) {
    for (entity, kind) in &new_buildings {
        match kind {
            BuildKind::Conveyor => (),
            BuildKind::Chest => {
                commands
                    .entity(entity)
                    .insert(PendingBuildingModel(models.chest.clone()));
            }
            BuildKind::Collector => {
                commands
                    .entity(entity)
                    .insert(PendingBuildingModel(models.collector.clone()));
            }
            BuildKind::WoodCube => {
                commands.entity(entity).insert(Visibility::default());
                spawn_wood_visual(&mut commands, &models, entity, Vec3::splat(CELL_SIZE));
            }
        }
    }
    for (entity, belt, mut transform) in &mut changed_belts {
        let model = belt
            .curve_input_xz
            .and_then(|input| CurveTurn::from_directions(input, belt.direction_xz))
            .map(|turn| models.curve(turn, belt.curve_output_connected.unwrap_or(false)))
            .unwrap_or_else(|| models.conveyor(belt.segment));
        transform.rotation = belt.model_rotation();
        commands.entity(entity).insert(PendingBuildingModel(model));
    }
}

fn spawn_wood_visual(
    commands: &mut Commands,
    models: &BuildingModels,
    building: Entity,
    size: Vec3,
) -> Entity {
    commands
        .spawn((
            ChildOf(building),
            Mesh3d(models.wood_cube_mesh.clone()),
            MeshMaterial3d(models.wood_cube_material.clone()),
            Transform::from_xyz(0.0, size.y * 0.5, 0.0).with_scale(size),
        ))
        .id()
}

#[derive(Component)]
struct PendingBuildingModel(Handle<WorldAsset>);

#[derive(Component)]
struct ModelPlaceholder(Entity);

fn attach_loaded_models(
    mut commands: Commands,
    assets: Res<AssetServer>,
    models: Res<BuildingModels>,
    pending: Query<(
        Entity,
        &PendingBuildingModel,
        &BuildKind,
        Has<WorldAssetRoot>,
    )>,
    placeholders: Query<&ModelPlaceholder>,
) {
    for (entity, model, &kind, has_scene) in &pending {
        match assets.get_load_states(model.0.id()) {
            Some((LoadState::Loaded, _, RecursiveDependencyLoadState::Loaded)) => {
                if let Ok(placeholder) = placeholders.get(entity) {
                    commands.entity(placeholder.0).despawn();
                    commands.entity(entity).remove::<ModelPlaceholder>();
                }
                commands
                    .entity(entity)
                    .insert(WorldAssetRoot(model.0.clone()));
            }
            Some((LoadState::Failed(error), _, _))
            | Some((_, _, RecursiveDependencyLoadState::Failed(error))) => {
                warn!(
                    "Não foi possível carregar o modelo {:?}: {error}",
                    model.0.path()
                );
                if !has_scene && !placeholders.contains(entity) {
                    let mut size = footprint_for(kind).world_size();
                    if kind == BuildKind::Conveyor {
                        size.y = MODEL_HEIGHT;
                    }
                    let placeholder = spawn_wood_visual(&mut commands, &models, entity, size);
                    commands
                        .entity(entity)
                        .insert((Visibility::default(), ModelPlaceholder(placeholder)));
                }
            }
            _ => continue,
        }
        commands.entity(entity).remove::<PendingBuildingModel>();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gameplay::{
        building::{PlaceBuilding, construction_app},
        factory::{inventory::Inventory, items::ItemId},
        world::grid::WorldGrid,
    };
    use std::time::{Duration, Instant};

    fn finish_loading(app: &mut App) {
        app.update();
        let start = Instant::now();
        let mut pending = app.world_mut().query::<&PendingBuildingModel>();
        while pending.iter(app.world()).next().is_some() {
            assert!(start.elapsed() < Duration::from_secs(5));
            app.update();
            std::thread::yield_now();
        }
    }

    #[test]
    fn missing_models_preserve_chest_contents_and_connected_belts() {
        let (mut app, builder) = construction_app();
        app.add_plugins((
            MinimalPlugins,
            AssetPlugin {
                file_path: "missing-building-assets".into(),
                ..default()
            },
            super::plugin,
        ))
        .init_asset::<WorldAsset>()
        .init_asset::<Mesh>()
        .init_asset::<StandardMaterial>();
        app.update();
        let world = app.world_mut();
        let place = |world: &mut World, builder, kind| {
            world.trigger(PlaceBuilding {
                builder,
                kind,
                quarter_turns: 0,
            });
            world.flush();
        };

        let mut place = |kind, x| {
            let cell = UVec3::new(x, 0, 16);
            world.get_mut::<Transform>(builder).unwrap().translation =
                Vec3::new(x as f32 - 15.5, 0.0, 0.5);
            place(world, builder, kind);
            world.resource::<WorldGrid>().entity_at(cell).unwrap()
        };
        let chest = place(BuildKind::Chest, 12);
        let first = place(BuildKind::Conveyor, 16);
        let last = place(BuildKind::Conveyor, 17);
        let cube = place(BuildKind::WoodCube, 20);
        world
            .get_mut::<Inventory>(chest)
            .unwrap()
            .add(ItemId::Wood, 10);
        let previous = world
            .resource::<AssetServer>()
            .add(WorldAsset::new(World::new()));
        world
            .entity_mut(first)
            .insert(WorldAssetRoot(previous.clone()));

        finish_loading(&mut app);
        let world = app.world_mut();
        let grid = world.resource::<WorldGrid>();
        assert_eq!(grid.entity_at(UVec3::new(12, 0, 16)), Some(chest));
        assert_eq!(grid.entity_at(UVec3::new(16, 0, 16)), Some(first));
        assert_eq!(grid.entity_at(UVec3::new(17, 0, 16)), Some(last));
        assert_eq!(
            world
                .get::<Inventory>(chest)
                .unwrap()
                .slot(0)
                .unwrap()
                .amount(),
            10
        );
        assert_eq!(world.get::<WorldAssetRoot>(first).unwrap().0, previous);
        assert!(world.get::<ModelPlaceholder>(first).is_none());
        assert!(world.get::<ConveyorBelt>(first).unwrap().segment == ConveyorSegment::Start);
        assert!(world.get::<ConveyorBelt>(last).unwrap().segment == ConveyorSegment::End);
        assert_eq!(world.get::<Transform>(cube).unwrap().translation.y, 0.0);
        let cube_mesh = world.get::<Children>(cube).unwrap()[0];
        assert!(world.get::<Mesh3d>(cube_mesh).is_some());
        assert_eq!(
            world.get::<Transform>(cube_mesh).unwrap().translation.y,
            CELL_SIZE * 0.5
        );
        let placeholder = world.get::<ModelPlaceholder>(last).unwrap().0;
        assert_eq!(
            world.get::<Transform>(placeholder).unwrap().scale.y,
            MODEL_HEIGHT
        );

        world
            .entity_mut(last)
            .insert(PendingBuildingModel(previous.clone()));
        finish_loading(&mut app);
        assert!(app.world().get_entity(placeholder).is_err());
        assert_eq!(app.world().get::<WorldAssetRoot>(last).unwrap().0, previous);
    }
}
