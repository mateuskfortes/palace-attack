use bevy::{
    animation::graph::{AnimationGraph, AnimationGraphHandle, AnimationNodeIndex},
    camera::visibility::VisibilitySystems,
    mesh::morph::MeshMorphWeights,
    prelude::*,
    world_serialization::WorldInstanceReady,
};

use super::Screen;

pub(super) fn plugin(app: &mut App) {
    app.add_observer(start_conveyor_animation)
        .add_systems(OnEnter(Screen::InGame), prepare_conveyor_animation)
        .add_systems(
            PostUpdate,
            refresh_visible_morph_meshes.after(VisibilitySystems::MarkNewlyHiddenEntitiesInvisible),
        );
}

#[derive(Resource)]
struct ConveyorAnimation {
    graph: Handle<AnimationGraph>,
    node: AnimationNodeIndex,
}

fn prepare_conveyor_animation(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    mut graphs: ResMut<Assets<AnimationGraph>>,
) {
    let clip = asset_server
        .load(GltfAssetLabel::Animation(0).from_asset("models/final/cozy_conveyor_belt.glb"));
    let (graph, node) = AnimationGraph::from_clip(clip);
    commands.insert_resource(ConveyorAnimation {
        graph: graphs.add(graph),
        node,
    });
}

fn start_conveyor_animation(
    ready: On<WorldInstanceReady>,
    names: Query<&Name>,
    children: Query<&Children>,
    mut players: Query<(Entity, &mut AnimationPlayer)>,
    animation: Res<ConveyorAnimation>,
    morph_meshes: Query<(), (With<Mesh3d>, With<MeshMorphWeights>)>,
    mut commands: Commands,
) {
    let Ok(name) = names.get(ready.entity) else {
        return;
    };
    if name.as_str() != "Esteira" {
        return;
    }

    for child in children.iter_descendants(ready.entity) {
        if morph_meshes.contains(child) {
            commands.entity(child).insert(ConveyorMorphMesh);
        }

        if let Ok((entity, mut player)) = players.get_mut(child) {
            player.play(animation.node).repeat();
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
