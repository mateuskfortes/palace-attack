use std::collections::VecDeque;

use bevy::{
    camera::{RenderTarget, primitives::Aabb, visibility::RenderLayers},
    ecs::system::SystemParam,
    prelude::*,
    render::render_resource::TextureFormat,
    world_serialization::{WorldAsset, WorldAssetRoot, WorldInstanceReady},
};

use crate::gameplay::building::BuildKind;

use super::Screen;

const RENDER_LAYER: usize = 1;
const COLUMNS: usize = 3;
const ROWS: usize = 2;
const TARGET_WIDTH: u32 = 384;
const TARGET_HEIGHT: u32 = 256;
const MODEL_GAP: f32 = 0.5;
const FRAME_MARGIN: f32 = 1.1;

#[derive(Component)]
pub(in crate::screens) struct WarmupConveyor;

#[derive(Component)]
pub(super) struct SceneReady;

#[derive(Clone, Copy)]
pub(super) struct Stage {
    pub(super) root: Entity,
    camera: Entity,
}

pub(super) fn spawn(commands: &mut Commands, images: &mut Assets<Image>) -> Stage {
    let image = images.add(Image::new_target_texture(
        TARGET_WIDTH,
        TARGET_HEIGHT,
        TextureFormat::Rgba8UnormSrgb,
        None,
    ));

    let root = commands
        .spawn((
            Name::new("Cena de aquecimento"),
            Transform::default(),
            Visibility::default(),
            DespawnOnExit(Screen::Loading),
        ))
        .id();

    let camera = commands
        .spawn((
            ChildOf(root),
            Camera3d::default(),
            Camera {
                is_active: false,
                ..default()
            },
            RenderTarget::Image(image.into()),
            RenderLayers::layer(RENDER_LAYER),
        ))
        .id();

    commands.spawn((
        ChildOf(root),
        DirectionalLight {
            shadow_maps_enabled: true,
            ..default()
        },
        RenderLayers::layer(RENDER_LAYER),
        Transform::from_rotation(Quat::from_euler(EulerRot::YXZ, -0.6, -0.9, 0.0)),
    ));
    Stage { root, camera }
}

pub(super) fn spawn_batch(
    commands: &mut Commands,
    stage: Entity,
    remaining: &mut VecDeque<(BuildKind, Handle<WorldAsset>)>,
) -> Vec<Entity> {
    remaining
        .drain(..remaining.len().min(COLUMNS * ROWS))
        .map(|(kind, model)| {
            let mut entity = commands.spawn((
                ChildOf(stage),
                WorldAssetRoot(model),
                RenderLayers::layer(RENDER_LAYER),
            ));
            if kind == BuildKind::Conveyor {
                entity.insert(WarmupConveyor);
            }
            entity.observe(scope_scene).id()
        })
        .collect()
}

#[derive(SystemParam)]
pub(super) struct StageLayout<'w, 's> {
    pub(super) scenes: Query<'w, 's, (&'static WorldAssetRoot, Has<SceneReady>)>,
    children: Query<'w, 's, &'static Children>,
    meshes: Query<'w, 's, (&'static Aabb, &'static GlobalTransform), With<Mesh3d>>,
    transforms: Query<'w, 's, &'static mut Transform>,
    cameras: Query<'w, 's, (&'static mut Camera, &'static mut Projection)>,
}

impl StageLayout<'_, '_> {
    pub(super) fn frame_batch(&mut self, stage: &Stage, active: &[Entity]) -> bool {
        let Ok((mut camera, mut projection)) = self.cameras.get_mut(stage.camera) else {
            return false;
        };
        let Projection::Perspective(projection) = &mut *projection else {
            return false;
        };
        // shortcut: frame the current mesh bounds, account for animation envelopes if models exceed them.
        let bounds: Vec<_> = active
            .iter()
            .map(|&root| {
                Aabb::enclosing(
                    self.children
                        .iter_descendants(root)
                        .filter_map(|entity| self.meshes.get(entity).ok())
                        .flat_map(|(bounds, transform)| {
                            corners(bounds).map(|corner| transform.transform_point(corner))
                        }),
                )
                .unwrap_or_default()
            })
            .collect();
        let (offsets, batch) = place_models(&bounds);
        for (&entity, offset) in active.iter().zip(offsets) {
            if let Ok(mut transform) = self.transforms.get_mut(entity) {
                transform.translation = offset;
            }
        }
        if let Ok(mut transform) = self.transforms.get_mut(stage.camera) {
            *transform = frame_models(&batch, projection);
            projection.far = projection
                .far
                .max(transform.translation.y - batch.min().y + 1.0);
            camera.is_active = true;
            true
        } else {
            false
        }
    }
}

fn corners(bounds: &Aabb) -> [Vec3; 8] {
    let min = bounds.min();
    let max = bounds.max();
    std::array::from_fn(|i| {
        Vec3::new(
            if i & 1 == 0 { min.x } else { max.x },
            if i & 2 == 0 { min.y } else { max.y },
            if i & 4 == 0 { min.z } else { max.z },
        )
    })
}

fn place_models(models: &[Aabb]) -> (Vec<Vec3>, Aabb) {
    let slot = models
        .iter()
        .map(|bounds| Vec3::from(bounds.half_extents).xz() * 2.0)
        .fold(Vec2::ZERO, Vec2::max)
        + Vec2::splat(MODEL_GAP);
    let offsets: Vec<_> = models
        .iter()
        .enumerate()
        .map(|(i, bounds)| {
            Vec3::new(
                (i % COLUMNS) as f32 * slot.x,
                0.0,
                (i / COLUMNS) as f32 * slot.y,
            ) - Vec3::new(bounds.center.x, bounds.min().y, bounds.center.z)
        })
        .collect();
    let batch = Aabb::enclosing(models.iter().zip(&offsets).flat_map(|(bounds, &offset)| {
        [
            Vec3::from(bounds.min()) + offset,
            Vec3::from(bounds.max()) + offset,
        ]
    }))
    .unwrap_or_default();
    (offsets, batch)
}

fn frame_models(bounds: &Aabb, projection: &PerspectiveProjection) -> Transform {
    let aspect = TARGET_WIDTH as f32 / TARGET_HEIGHT as f32;
    let half = bounds.half_extents;
    let distance = (half.x / aspect).max(half.z) * FRAME_MARGIN / (projection.fov * 0.5).tan();
    Transform::from_xyz(
        bounds.center.x,
        bounds.max().y + distance.max(projection.near * 2.0),
        bounds.center.z,
    )
    .looking_to(Vec3::NEG_Y, Vec3::NEG_Z)
}

fn scope_scene(ready: On<WorldInstanceReady>, children: Query<&Children>, mut commands: Commands) {
    for child in children.iter_descendants(ready.entity) {
        commands
            .entity(child)
            .insert(RenderLayers::layer(RENDER_LAYER));
    }
    commands.entity(ready.entity).insert(SceneReady);
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::ecs::system::RunSystemOnce;

    #[test]
    fn frames_rotated_models_with_offset_pivots_and_keeps_their_slots_separate() {
        let mut world = World::new();
        let stage = world
            .run_system_once(|mut commands: Commands| spawn(&mut commands, &mut Assets::default()))
            .unwrap();
        let roots = [0, 1, 2, 3].map(|_| {
            world
                .spawn((ChildOf(stage.root), Transform::default()))
                .id()
        });
        let large = Aabb::from_min_max(Vec3::new(-6.0, 0.0, -0.5), Vec3::new(6.0, 8.0, 0.5));
        let small = Aabb::from_min_max(-Vec3::ONE, Vec3::ONE);
        let offset = Transform::from_xyz(20.0, -6.0, -17.0)
            .with_rotation(Quat::from_rotation_y(0.7))
            .with_scale(Vec3::new(2.0, 1.5, 1.0));
        let models = [
            (large, offset),
            (small, Transform::IDENTITY),
            (small, Transform::IDENTITY),
            (small, Transform::IDENTITY),
        ];
        for (root, (bounds, transform)) in roots.into_iter().zip(models) {
            world.spawn((
                ChildOf(root),
                Mesh3d::default(),
                bounds,
                transform,
                GlobalTransform::from(transform),
            ));
        }

        assert!(
            world
                .run_system_once(move |mut layout: StageLayout| layout.frame_batch(&stage, &roots))
                .unwrap()
        );

        let camera = *world.get::<Transform>(stage.camera).unwrap();
        let Projection::Perspective(projection) = world.get::<Projection>(stage.camera).unwrap()
        else {
            panic!("a câmera de aquecimento deve manter a perspectiva");
        };
        assert!(world.get::<Camera>(stage.camera).unwrap().is_active);

        let world_bounds = roots.map(|root| {
            let i = roots.iter().position(|&id| id == root).unwrap();
            let (bounds, transform) = models[i];
            let root_offset = world.get::<Transform>(root).unwrap().translation;
            let points =
                corners(&bounds).map(|corner| transform.transform_point(corner) + root_offset);
            for point in points {
                let view = camera.rotation.inverse() * (point - camera.translation);
                let depth = -view.z;
                let vertical = depth * (projection.fov * 0.5).tan();
                assert!(depth > projection.near && depth < projection.far);
                assert!(view.y.abs() < vertical);
                assert!(view.x.abs() < vertical * TARGET_WIDTH as f32 / TARGET_HEIGHT as f32);
            }
            Aabb::enclosing(points).unwrap()
        });
        assert!(world_bounds[0].max().x < world_bounds[1].min().x);
        assert!(world_bounds[0].max().z < world_bounds[3].min().z);
    }
}
