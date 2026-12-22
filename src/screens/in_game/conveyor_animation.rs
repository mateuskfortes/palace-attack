use std::collections::HashMap;

use bevy::{
    animation::graph::{AnimationGraph, AnimationGraphHandle, AnimationNodeIndex},
    camera::visibility::VisibilitySystems,
    gltf::Gltf,
    mesh::morph::MeshMorphWeights,
    prelude::*,
    world_serialization::{WorldAsset, WorldAssetRoot, WorldInstanceReady},
};

use crate::gameplay::factory::logistics::belts::{ConveyorBelt, ConveyorSegment, CurveTurn};
use crate::screens::loading::WarmupConveyor;

use super::building_models::conveyor_model_path;

pub(super) fn plugin(app: &mut App) {
    app.add_observer(start_conveyor_animation)
        .add_systems(Startup, load_conveyor_gltfs)
        .add_systems(
            PostUpdate,
            refresh_visible_morph_meshes.after(VisibilitySystems::MarkNewlyHiddenEntitiesInvisible),
        );
}

#[derive(Resource)]
struct ConveyorAnimations {
    by_scene: HashMap<AssetId<WorldAsset>, ConveyorModel>,
}

struct ConveyorModel {
    gltf: Handle<Gltf>,
    animation: Option<ConveyorAnimation>,
}

struct ConveyorAnimation {
    graph: Handle<AnimationGraph>,
    nodes: Vec<AnimationNodeIndex>,
}

fn load_conveyor_gltfs(mut commands: Commands, asset_server: Res<AssetServer>) {
    let mut by_scene = HashMap::new();
    let paths = [
        conveyor_model_path(ConveyorSegment::Single),
        conveyor_model_path(ConveyorSegment::Start),
        conveyor_model_path(ConveyorSegment::Middle),
        conveyor_model_path(ConveyorSegment::End),
        CurveTurn::Left.model_path(true),
        CurveTurn::Right.model_path(true),
        CurveTurn::Left.model_path(false),
        CurveTurn::Right.model_path(false),
    ];
    for path in paths {
        let model = asset_server.load::<WorldAsset>(GltfAssetLabel::Scene(0).from_asset(path));
        by_scene.insert(
            model.id(),
            ConveyorModel {
                gltf: asset_server.load(path),
                animation: None,
            },
        );
    }
    commands.insert_resource(ConveyorAnimations { by_scene });
}

#[expect(
    clippy::too_many_arguments,
    clippy::type_complexity,
    reason = "The observer needs scene and animation assets, and its query accepts placed and warmup conveyors"
)]
fn start_conveyor_animation(
    ready: On<WorldInstanceReady>,
    roots: Query<&WorldAssetRoot, Or<(With<ConveyorBelt>, With<WarmupConveyor>)>>,
    children: Query<&Children>,
    mut players: Query<&mut AnimationPlayer>,
    mut animations: ResMut<ConveyorAnimations>,
    gltfs: Res<Assets<Gltf>>,
    mut graphs: ResMut<Assets<AnimationGraph>>,
    morph_meshes: Query<(), (With<Mesh3d>, With<MeshMorphWeights>)>,
    mut commands: Commands,
) {
    let Ok(root) = roots.get(ready.entity) else {
        return;
    };
    let Some(model) = animations.by_scene.get_mut(&root.0.id()) else {
        return;
    };
    // The GLB and its labeled scene are installed by the same asset load.
    let Some(gltf) = gltfs.get(&model.gltf) else {
        return;
    };
    let animation = model.animation.get_or_insert_with(|| {
        let (graph, nodes) = AnimationGraph::from_clips(gltf.animations.iter().cloned());
        ConveyorAnimation {
            graph: graphs.add(graph),
            nodes,
        }
    });

    for child in children.iter_descendants(ready.entity) {
        if morph_meshes.contains(child) {
            commands.entity(child).insert(ConveyorMorphMesh);
        }

        if !animation.nodes.is_empty()
            && let Ok(mut player) = players.get_mut(child)
        {
            for &node in &animation.nodes {
                player.play(node).repeat();
            }
            commands
                .entity(child)
                .insert(AnimationGraphHandle(animation.graph.clone()));
        }
    }
}

#[derive(Component)]
struct ConveyorMorphMesh;

#[expect(
    clippy::type_complexity,
    reason = "The query filters visibility changes to meshes tagged for conveyor morph refresh"
)]
fn refresh_visible_morph_meshes(
    mut pending: Local<Vec<Entity>>,
    changed: Query<(Entity, &ViewVisibility), (With<ConveyorMorphMesh>, Changed<ViewVisibility>)>,
    mut meshes: Query<(&ViewVisibility, &mut Mesh3d), With<ConveyorMorphMesh>>,
) {
    // Bevy prepares the morph descriptor after the mesh returns to the render world.
    // Extract the mesh again on the next frame to bind that descriptor.
    for entity in pending.drain(..) {
        if let Ok((visibility, mut mesh)) = meshes.get_mut(entity)
            && visibility.get()
        {
            mesh.set_changed();
        }
    }

    pending.extend(
        changed
            .iter()
            .filter_map(|(entity, visibility)| visibility.get().then_some(entity)),
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::{animation::RepeatAnimation, world_serialization::WorldInstanceSpawner};

    #[test]
    fn starts_all_exported_clips_and_accepts_static_models() {
        let mut app = App::new();
        app.init_resource::<Assets<Gltf>>()
            .init_resource::<Assets<AnimationGraph>>()
            .init_resource::<Assets<AnimationClip>>()
            .init_resource::<Assets<WorldAsset>>()
            .init_resource::<WorldInstanceSpawner>()
            .insert_resource(ConveyorAnimations {
                by_scene: HashMap::new(),
            })
            .add_observer(start_conveyor_animation);

        for count in [0, 3] {
            let world = app.world_mut();
            let clips = (0..count)
                .map(|_| {
                    world
                        .resource_mut::<Assets<AnimationClip>>()
                        .add(AnimationClip::default())
                })
                .collect();
            let scene = world
                .resource_mut::<Assets<WorldAsset>>()
                .add(WorldAsset::new(World::new()));
            let gltf = world.resource_mut::<Assets<Gltf>>().add(Gltf {
                scenes: vec![scene.clone()],
                named_scenes: default(),
                meshes: default(),
                named_meshes: default(),
                materials: default(),
                named_materials: default(),
                nodes: default(),
                named_nodes: default(),
                skins: default(),
                named_skins: default(),
                default_scene: Some(scene.clone()),
                animations: clips,
                named_animations: default(),
                source: None,
            });
            world.resource_mut::<ConveyorAnimations>().by_scene.insert(
                scene.id(),
                ConveyorModel {
                    gltf,
                    animation: None,
                },
            );
            let root = world
                .spawn((WarmupConveyor, WorldAssetRoot(scene.clone())))
                .id();
            let player = world
                .spawn((ChildOf(root), AnimationPlayer::default()))
                .id();
            let instance_id = world.resource_mut::<WorldInstanceSpawner>().spawn(scene);
            world.trigger(WorldInstanceReady {
                entity: root,
                instance_id,
            });
            world.flush();

            let playing = world.get::<AnimationPlayer>(player).unwrap();
            assert_eq!(playing.playing_animations().count(), count);
            assert!(
                playing
                    .playing_animations()
                    .all(|(_, clip)| clip.repeat_mode() == RepeatAnimation::Forever)
            );
            assert_eq!(
                world.get::<AnimationGraphHandle>(player).is_some(),
                count > 0
            );
        }
    }
}
