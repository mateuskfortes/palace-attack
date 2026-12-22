use bevy::prelude::*;

use crate::gameplay::{
    building::{
        BuildKind,
        placement::{selected_placement, target_from_aim},
    },
    player::{LocalSession, PlayerAim},
    world::grid::{CELL_SIZE, GridDebugLayer, WorldGrid},
};

use super::{InGameOverlay, Screen};
use build_controls::{BuildSelection, Tool};

mod build_controls;
mod building_models;
pub(super) use building_models::BuildingModels;
mod conveyor_animation;

pub(super) struct InGamePlugin;

impl Plugin for InGamePlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins((
            building_models::plugin,
            conveyor_animation::plugin,
            build_controls::plugin,
        ))
        .add_systems(OnEnter(Screen::InGame), spawn_preview)
        .add_systems(PostUpdate, update_preview.run_if(in_state(Screen::InGame)));
    }
}

#[derive(Resource)]
struct PreviewAssets {
    conveyor: Handle<Mesh>,
    chest: Handle<Mesh>,
    wood_cube: Handle<Mesh>,
    valid: Handle<StandardMaterial>,
    invalid: Handle<StandardMaterial>,
}

#[derive(Component)]
struct BuildPreview;

fn spawn_preview(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let valid = materials.add(StandardMaterial {
        base_color: Color::srgba(0.24, 0.84, 0.58, 0.42),
        alpha_mode: AlphaMode::Blend,
        unlit: true,
        ..default()
    });
    let invalid = materials.add(StandardMaterial {
        base_color: Color::srgba(0.94, 0.28, 0.30, 0.42),
        alpha_mode: AlphaMode::Blend,
        unlit: true,
        ..default()
    });
    let conveyor = meshes.add(Cuboid::new(0.94, 0.94, 0.94));
    let chest = meshes.add(Cuboid::new(1.94, 1.94, 1.94));
    let wood_cube = meshes.add(Cuboid::new(1.0, 1.0, 1.0));
    commands.insert_resource(PreviewAssets {
        conveyor: conveyor.clone(),
        chest,
        wood_cube,
        valid: valid.clone(),
        invalid,
    });
    commands.spawn((
        Name::new("Prévia de construção"),
        BuildPreview,
        Mesh3d(conveyor),
        MeshMaterial3d(valid),
        Transform::default(),
        Visibility::Hidden,
        DespawnOnExit(Screen::InGame),
    ));
}

#[expect(
    clippy::too_many_arguments,
    reason = "Preview pose, validity and debug slice are derived together from the same grid hit"
)]
fn update_preview(
    overlay: Res<State<InGameOverlay>>,
    selection: Res<BuildSelection>,
    assets: Res<PreviewAssets>,
    grid: Res<WorldGrid>,
    mut debug_layer: ResMut<GridDebugLayer>,
    local: Res<LocalSession>,
    builders: Query<(&Transform, &PlayerAim), Without<BuildPreview>>,
    preview: Single<
        (
            &mut Transform,
            &mut Mesh3d,
            &mut MeshMaterial3d<StandardMaterial>,
            &mut Visibility,
        ),
        With<BuildPreview>,
    >,
) {
    let (mut transform, mut mesh, mut material, mut visibility) = preview.into_inner();
    if selection.tool != Tool::Build || *overlay.get() != InGameOverlay::Playing {
        visibility.set_if_neq(Visibility::Hidden);
        return;
    }
    let target = builders.get(local.player).ok().and_then(|(body, aim)| {
        let (origin, direction) = aim.ray(body);
        target_from_aim(&grid, origin, direction)
    });
    let Some(target) = target else {
        visibility.set_if_neq(Visibility::Hidden);
        return;
    };
    let Some((footprint, pose)) =
        selected_placement(selection.kind, selection.quarter_turns, target)
    else {
        visibility.set_if_neq(Visibility::Hidden);
        return;
    };
    let mut preview_transform = pose.transform(footprint);
    preview_transform.translation.y += pose.turn.size(footprint.size()).y as f32 * CELL_SIZE * 0.5;
    transform.set_if_neq(preview_transform);
    if debug_layer.0 != pose.start.y {
        debug_layer.0 = pose.start.y;
    }
    let next_mesh = match selection.kind {
        BuildKind::Conveyor | BuildKind::Collector => assets.conveyor.clone(),
        BuildKind::Chest => assets.chest.clone(),
        BuildKind::WoodCube => assets.wood_cube.clone(),
    };
    if mesh.0 != next_mesh {
        mesh.0 = next_mesh;
    }
    let next_material = if grid.can_place(footprint, pose) {
        assets.valid.clone()
    } else {
        assets.invalid.clone()
    };
    if material.0 != next_material {
        material.0 = next_material;
    }
    visibility.set_if_neq(Visibility::Visible);
}
