use std::collections::HashMap;

use bevy::{
    animation::graph::{AnimationGraph, AnimationGraphHandle, AnimationNodeIndex},
    camera::visibility::VisibilitySystems,
    mesh::morph::MeshMorphWeights,
    prelude::*,
    world_serialization::{WorldAsset, WorldAssetRoot, WorldInstanceReady},
};

use crate::gameplay::factory::logistics::belts::{ConveyorBelt, ConveyorSegment};
use crate::screens::loading::WarmupConveyor;

pub(super) fn plugin(app: &mut App) {
    app.add_observer(start_conveyor_animation)
        .add_systems(Startup, prepare_conveyor_animation)
        .add_systems(
            PostUpdate,
            refresh_visible_morph_meshes.after(VisibilitySystems::MarkNewlyHiddenEntitiesInvisible),
        );
}

#[derive(Resource)]
struct ConveyorAnimations {
    by_model: HashMap<AssetId<WorldAsset>, ConveyorAnimation>,
}

struct ConveyorAnimation {
    graph: Handle<AnimationGraph>,
    nodes: Vec<AnimationNodeIndex>,
}

fn prepare_conveyor_animation(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    mut graphs: ResMut<Assets<AnimationGraph>>,
) {
    let mut by_model = HashMap::new();
    for segment in [
        ConveyorSegment::Single,
        ConveyorSegment::Start,
        ConveyorSegment::Middle,
        ConveyorSegment::End,
    ] {
        let path = segment.model_path();
        let model = asset_server.load::<WorldAsset>(GltfAssetLabel::Scene(0).from_asset(path));
        let clips = (0..segment.animation_count())
            .map(|index| asset_server.load(GltfAssetLabel::Animation(index).from_asset(path)));
        let (graph, nodes) = AnimationGraph::from_clips(clips);
        by_model.insert(
            model.id(),
            ConveyorAnimation {
                graph: graphs.add(graph),
                nodes,
            },
        );
    }
    commands.insert_resource(ConveyorAnimations { by_model });
}

fn start_conveyor_animation(
    ready: On<WorldInstanceReady>,
    belts: Query<(), Or<(With<ConveyorBelt>, With<WarmupConveyor>)>>,
    roots: Query<&WorldAssetRoot>,
    children: Query<&Children>,
    mut players: Query<(Entity, &mut AnimationPlayer)>,
    animations: Res<ConveyorAnimations>,
    morph_meshes: Query<(), (With<Mesh3d>, With<MeshMorphWeights>)>,
    mut commands: Commands,
) {
    if !belts.contains(ready.entity) {
        return;
    }
    let Ok(root) = roots.get(ready.entity) else {
        return;
    };
    let Some(animation) = animations.by_model.get(&root.0.id()) else {
        return;
    };

    for child in children.iter_descendants(ready.entity) {
        if morph_meshes.contains(child) {
            commands.entity(child).insert(ConveyorMorphMesh);
        }

        if let Ok((entity, mut player)) = players.get_mut(child) {
            for &node in &animation.nodes {
                player.play(node).repeat();
            }
            commands
                .entity(entity)
                .insert(AnimationGraphHandle(animation.graph.clone()));
        }
    }
}

#[derive(Component)]
struct ConveyorMorphMesh;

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
