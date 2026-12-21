use std::collections::VecDeque;

use bevy::{
    camera::{RenderTarget, visibility::RenderLayers},
    prelude::*,
    render::render_resource::TextureFormat,
    world_serialization::{WorldAsset, WorldAssetRoot, WorldInstanceReady},
};

use crate::gameplay::building::BuildKind;

use super::Screen;

const RENDER_LAYER: usize = 1;
const COLUMNS: usize = 3;
const ROWS: usize = 2;
// shortcut: slots of 4 m fit the current models, size slots from model bounds for larger models.
const SLOT_SPACING: f32 = 4.0;

#[derive(Component)]
pub(in crate::screens) struct WarmupConveyor;

#[derive(Component)]
pub(super) struct SceneReady;

pub(super) fn spawn(commands: &mut Commands, images: &mut Assets<Image>) -> Entity {
    let image = images.add(Image::new_target_texture(
        384,
        256,
        TextureFormat::Rgba8UnormSrgb,
        None,
    ));

    commands
        .spawn((
            Name::new("Cena de aquecimento"),
            Transform::default(),
            Visibility::default(),
            DespawnOnExit(Screen::Loading),
        ))
        .with_children(|stage| {
            stage.spawn((
                Camera3d::default(),
                RenderTarget::Image(image.into()),
                RenderLayers::layer(RENDER_LAYER),
                Transform::from_xyz(0.0, 16.0, 0.0).looking_at(Vec3::ZERO, Vec3::NEG_Z),
            ));
            stage.spawn((
                DirectionalLight {
                    shadow_maps_enabled: true,
                    ..default()
                },
                RenderLayers::layer(RENDER_LAYER),
                Transform::from_rotation(Quat::from_euler(EulerRot::YXZ, -0.6, -0.9, 0.0)),
            ));
        })
        .id()
}

pub(super) fn spawn_batch(
    commands: &mut Commands,
    stage: Entity,
    remaining: &mut VecDeque<(BuildKind, Handle<WorldAsset>)>,
) -> Vec<Entity> {
    remaining
        .drain(..remaining.len().min(COLUMNS * ROWS))
        .enumerate()
        .map(|(slot, (kind, model))| {
            let x = slot % COLUMNS;
            let z = slot / COLUMNS;
            let mut entity = commands.spawn((
                ChildOf(stage),
                WorldAssetRoot(model),
                Transform::from_xyz(
                    (x as f32 - (COLUMNS - 1) as f32 * 0.5) * SLOT_SPACING,
                    0.0,
                    (z as f32 - (ROWS - 1) as f32 * 0.5) * SLOT_SPACING,
                ),
                RenderLayers::layer(RENDER_LAYER),
            ));
            if kind == BuildKind::Conveyor {
                entity.insert(WarmupConveyor);
            }
            entity.observe(scope_scene).id()
        })
        .collect()
}

fn scope_scene(ready: On<WorldInstanceReady>, children: Query<&Children>, mut commands: Commands) {
    for child in children.iter_descendants(ready.entity) {
        commands
            .entity(child)
            .insert(RenderLayers::layer(RENDER_LAYER));
    }
    commands.entity(ready.entity).insert(SceneReady);
}
