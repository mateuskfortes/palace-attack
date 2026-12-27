use std::{collections::HashMap, f32::consts::FRAC_PI_2};

use bevy::{
    asset::{LoadState, RecursiveDependencyLoadState},
    prelude::*,
    world_serialization::{WorldAsset, WorldAssetRoot},
};

use crate::gameplay::{
    building::{BuildKind, ConveyorTopology, placement::footprint_for},
    factory::logistics::{
        belts::{BeltTopology, ConveyorBelt, ConveyorSegment, CurveTurn, MODEL_HEIGHT},
        hoppers::{Hopper, HopperSegment},
    },
    world::grid::CELL_SIZE,
};

pub(super) fn plugin(app: &mut App) {
    app.add_systems(Startup, load_building_models).add_systems(
        Update,
        (queue_building_models, attach_loaded_models)
            .chain()
            .after(ConveyorTopology)
            .after(crate::gameplay::building::HopperTopology),
    );
}

#[derive(Clone, Copy, Eq, Hash, PartialEq)]
enum ConveyorVariant {
    Single,
    Start,
    Middle,
    End,
    CurveLeft,
    CurveRight,
    CurveLeftRounded,
    CurveRightRounded,
}

impl ConveyorVariant {
    fn for_belt(belt: &ConveyorBelt) -> Self {
        match belt.topology {
            BeltTopology::Straight(segment) => match segment {
                ConveyorSegment::Single => Self::Single,
                ConveyorSegment::Start => Self::Start,
                ConveyorSegment::Middle => Self::Middle,
                ConveyorSegment::End => Self::End,
            },
            BeltTopology::Curve {
                input_xz,
                output_connected,
            } => {
                let turn = CurveTurn::from_directions(input_xz, belt.direction_xz)
                    .expect("uma curva tem entrada perpendicular à saída");
                match (turn, output_connected) {
                    (CurveTurn::Left, true) => Self::CurveLeft,
                    (CurveTurn::Right, true) => Self::CurveRight,
                    (CurveTurn::Left, false) => Self::CurveLeftRounded,
                    (CurveTurn::Right, false) => Self::CurveRightRounded,
                }
            }
        }
    }
}

fn conveyor_model_rotation(belt: &ConveyorBelt) -> Quat {
    // The straight exports flow along +X. The curve exports receive flow along +Z.
    let turns: u8 = match belt.topology {
        BeltTopology::Curve { input_xz, .. } => match input_xz {
            IVec2::Y => 0,
            IVec2::NEG_X => 1,
            IVec2::NEG_Y => 2,
            IVec2::X => 3,
            _ => 0,
        },
        BeltTopology::Straight(_) => match belt.direction_xz {
            IVec2::X => 0,
            IVec2::Y => 1,
            IVec2::NEG_X => 2,
            IVec2::NEG_Y => 3,
            _ => 0,
        },
    };
    Quat::from_rotation_y(-f32::from(turns) * FRAC_PI_2)
}

const CONVEYOR_CATALOG: &[(ConveyorVariant, &str)] = &[
    (
        ConveyorVariant::Single,
        "models/final/factory/logistics/belts/straight_conveyor/conveyor_single.glb",
    ),
    (
        ConveyorVariant::Start,
        "models/final/factory/logistics/belts/straight_conveyor/conveyor_start.glb",
    ),
    (
        ConveyorVariant::Middle,
        "models/final/factory/logistics/belts/straight_conveyor/conveyor_middle.glb",
    ),
    (
        ConveyorVariant::End,
        "models/final/factory/logistics/belts/straight_conveyor/conveyor_end.glb",
    ),
    (
        ConveyorVariant::CurveLeft,
        "models/final/factory/logistics/belts/curved_conveyor_90/curved_conveyor_90_mirrored.glb",
    ),
    (
        ConveyorVariant::CurveRight,
        "models/final/factory/logistics/belts/curved_conveyor_90/curved_conveyor_90.glb",
    ),
    (
        ConveyorVariant::CurveLeftRounded,
        "models/final/factory/logistics/belts/curved_conveyor_90/curved_conveyor_90_mirrored_rounded_output.glb",
    ),
    (
        ConveyorVariant::CurveRightRounded,
        "models/final/factory/logistics/belts/curved_conveyor_90/curved_conveyor_90_rounded_output.glb",
    ),
];

#[derive(Clone, Copy, Eq, Hash, PartialEq)]
enum HopperVariant {
    Solo,
    Top,
    Middle,
    Bottom,
}

impl From<HopperSegment> for HopperVariant {
    fn from(segment: HopperSegment) -> Self {
        match segment {
            HopperSegment::Solo => Self::Solo,
            HopperSegment::Top => Self::Top,
            HopperSegment::Middle => Self::Middle,
            HopperSegment::Bottom => Self::Bottom,
        }
    }
}

const HOPPER_CATALOG: &[(HopperVariant, &str)] = &[
    (
        HopperVariant::Solo,
        "models/final/factory/logistics/hoppers/wooden_hopper/hopper_solo.glb",
    ),
    (
        HopperVariant::Top,
        "models/final/factory/logistics/hoppers/wooden_hopper/hopper_top.glb",
    ),
    (
        HopperVariant::Middle,
        "models/final/factory/logistics/hoppers/wooden_hopper/hopper_middle.glb",
    ),
    (
        HopperVariant::Bottom,
        "models/final/factory/logistics/hoppers/wooden_hopper/hopper_bottom.glb",
    ),
];

#[derive(Resource)]
pub(in crate::screens) struct BuildingModels {
    conveyors: HashMap<ConveyorVariant, Handle<WorldAsset>>,
    chest: Handle<WorldAsset>,
    collector: Handle<WorldAsset>,
    hoppers: HashMap<HopperVariant, Handle<WorldAsset>>,
    wood_cube_mesh: Handle<Mesh>,
    wood_cube_material: Handle<StandardMaterial>,
}

impl BuildingModels {
    pub(in crate::screens) fn scenes_for_warmup(
        &self,
    ) -> impl IntoIterator<Item = (BuildKind, Handle<WorldAsset>)> {
        self.conveyor_scenes()
            .map(|(scene, _)| (BuildKind::Conveyor, scene.clone()))
            .chain([
                (BuildKind::Chest, self.chest.clone()),
                (BuildKind::Collector, self.collector.clone()),
            ])
            .chain(
                HOPPER_CATALOG
                    .iter()
                    .map(|(variant, _)| (BuildKind::Hopper, self.hoppers[variant].clone())),
            )
    }

    pub(super) fn conveyor_scenes(
        &self,
    ) -> impl Iterator<Item = (&Handle<WorldAsset>, &'static str)> {
        CONVEYOR_CATALOG
            .iter()
            .map(|(variant, path)| (&self.conveyors[variant], *path))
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
        conveyors: CONVEYOR_CATALOG
            .iter()
            .map(|&(variant, path)| (variant, load_scene(path)))
            .collect(),
        chest: load_scene("models/final/cozy_storage_chest.glb"),
        collector: load_scene(
            "models/final/factory/logistics/collectors/wooden_belt_collector/wooden_belt_collector.glb",
        ),
        hoppers: HOPPER_CATALOG
            .iter()
            .map(|&(variant, path)| (variant, load_scene(path)))
            .collect(),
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
    changed_hoppers: Query<(Entity, &Hopper), Changed<Hopper>>,
    mut changed_belts: Query<(Entity, &ConveyorBelt, &mut Transform), Changed<ConveyorBelt>>,
) {
    for (entity, kind) in &new_buildings {
        match kind {
            BuildKind::Conveyor | BuildKind::Hopper => (),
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
        let model = models.conveyors[&ConveyorVariant::for_belt(belt)].clone();
        transform.rotation = conveyor_model_rotation(belt);
        commands.entity(entity).insert(PendingBuildingModel(model));
    }
    for (entity, hopper) in &changed_hoppers {
        let variant = HopperVariant::from(hopper.segment);
        commands
            .entity(entity)
            .insert(PendingBuildingModel(models.hoppers[&variant].clone()));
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
                debug!(?entity, model = ?model.0.path(), "Modelo da construção pronto");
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
    fn conveyor_rotation_aligns_export_axes_with_grid_flow() {
        for turns in 0..4 {
            let mut belt = ConveyorBelt::new(turns);
            let flow = belt.direction_xz;
            let vector = |direction: IVec2| Vec3::new(direction.x as f32, 0.0, direction.y as f32);
            assert!((conveyor_model_rotation(&belt) * Vec3::X).abs_diff_eq(vector(flow), 1e-6));

            let input_xz = IVec2::new(flow.y, -flow.x);
            for output_connected in [false, true] {
                belt.topology = BeltTopology::Curve {
                    input_xz,
                    output_connected,
                };
                assert!(
                    (conveyor_model_rotation(&belt) * Vec3::Z).abs_diff_eq(vector(input_xz), 1e-6)
                );
            }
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
                expected_pose: None,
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
        assert_eq!(
            world.get::<ConveyorBelt>(first).unwrap().topology,
            BeltTopology::Straight(ConveyorSegment::Start)
        );
        assert_eq!(
            world.get::<ConveyorBelt>(last).unwrap().topology,
            BeltTopology::Straight(ConveyorSegment::End)
        );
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
