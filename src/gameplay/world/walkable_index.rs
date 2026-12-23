use std::collections::{HashMap, HashSet, hash_map::Entry};

use bevy::prelude::*;

use super::{
    SURFACE_EDGE_TOLERANCE, WalkableSurface,
    chunks::CHUNK_SIDE,
    grid::{CELL_SIZE, GRID_SIDE, GRID_WIDTH},
};

const CHUNK_WIDTH: f32 = CHUNK_SIDE as f32 * CELL_SIZE;
const LAST_CHUNK: u32 = (GRID_SIDE - 1) / CHUNK_SIDE;
const HALF_WIDTH: f32 = GRID_WIDTH * 0.5;

#[derive(Resource, Default)]
pub(in crate::gameplay) struct WalkableIndex {
    by_chunk: HashMap<UVec2, HashSet<Entity>>,
    by_surface: HashMap<Entity, ChunkRange>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
struct ChunkRange {
    min: UVec2,
    max: UVec2,
}

impl ChunkRange {
    fn for_surface(surface: &WalkableSurface, transform: &GlobalTransform) -> Option<Self> {
        let size = surface.size * 0.5 + Vec2::splat(SURFACE_EDGE_TOLERANCE);
        let corners = [
            Vec2::new(-size.x, -size.y),
            Vec2::new(size.x, -size.y),
            Vec2::new(-size.x, size.y),
            size,
        ]
        .map(|corner| {
            transform
                .transform_point(Vec3::new(corner.x, 0.0, corner.y))
                .xz()
        });
        if corners.iter().any(|point| !point.is_finite()) {
            return None;
        }
        let min = corners
            .into_iter()
            .fold(Vec2::splat(f32::INFINITY), Vec2::min);
        let max = corners
            .into_iter()
            .fold(Vec2::splat(f32::NEG_INFINITY), Vec2::max);
        if !min.cmple(Vec2::splat(HALF_WIDTH)).all() || !max.cmpge(Vec2::splat(-HALF_WIDTH)).all() {
            return None;
        }

        Some(Self {
            min: chunk_at(min),
            max: chunk_at(max),
        })
    }

    fn chunks(self) -> impl Iterator<Item = UVec2> {
        (self.min.y..=self.max.y)
            .flat_map(move |z| (self.min.x..=self.max.x).map(move |x| UVec2::new(x, z)))
    }
}

fn chunk_at(position: Vec2) -> UVec2 {
    ((position + Vec2::splat(HALF_WIDTH)) / CHUNK_WIDTH)
        .as_uvec2()
        .min(UVec2::splat(LAST_CHUNK))
}

impl WalkableIndex {
    pub(in crate::gameplay) fn candidates(&self, position: Vec2) -> impl Iterator<Item = Entity> {
        let in_grid = position.abs().cmple(Vec2::splat(HALF_WIDTH)).all();
        in_grid
            .then(|| self.by_chunk.get(&chunk_at(position)))
            .flatten()
            .into_iter()
            .flatten()
            .copied()
    }

    fn remove(&mut self, entity: Entity) {
        let Some(range) = self.by_surface.remove(&entity) else {
            return;
        };
        for chunk in range.chunks() {
            if let Entry::Occupied(mut bucket) = self.by_chunk.entry(chunk) {
                bucket.get_mut().remove(&entity);
                if bucket.get().is_empty() {
                    bucket.remove();
                }
            }
        }
    }

    fn update(&mut self, entity: Entity, range: Option<ChunkRange>) {
        if self.by_surface.get(&entity).copied() == range {
            return;
        }
        self.remove(entity);
        if let Some(range) = range {
            for chunk in range.chunks() {
                self.by_chunk.entry(chunk).or_default().insert(entity);
            }
            self.by_surface.insert(entity, range);
        }
    }
}

#[expect(
    clippy::type_complexity,
    reason = "Only refresh changed surfaces or transforms"
)]
pub(in crate::gameplay) fn sync(
    mut index: ResMut<WalkableIndex>,
    mut removed_surfaces: RemovedComponents<WalkableSurface>,
    mut removed_transforms: RemovedComponents<GlobalTransform>,
    changed: Query<
        (Entity, &WalkableSurface, &GlobalTransform),
        Or<(Changed<WalkableSurface>, Changed<GlobalTransform>)>,
    >,
) {
    for entity in removed_surfaces.read().chain(removed_transforms.read()) {
        index.remove(entity);
    }
    for (entity, surface, transform) in &changed {
        index.update(entity, ChunkRange::for_surface(surface, transform));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rotated_surface_is_indexed_across_chunks_then_moved_and_removed() {
        let mut app = App::new();
        app.init_resource::<WalkableIndex>()
            .add_systems(Update, sync);
        let platform = app
            .world_mut()
            .spawn((
                WalkableSurface {
                    size: Vec2::new(4.0, 0.5),
                },
                GlobalTransform::from(
                    Transform::from_xyz(-0.5, 1.0, -4.0)
                        .with_rotation(Quat::from_rotation_y(std::f32::consts::FRAC_PI_4)),
                ),
            ))
            .id();
        let candidates = |app: &App, point| {
            app.world()
                .resource::<WalkableIndex>()
                .candidates(point)
                .collect::<Vec<_>>()
        };

        app.update();
        assert_eq!(candidates(&app, Vec2::new(-1.0, -3.5)), [platform]);
        assert_eq!(candidates(&app, Vec2::new(0.25, -4.75)), [platform]);
        assert!(candidates(&app, Vec2::new(0.25, 4.0)).is_empty());

        *app.world_mut()
            .get_mut::<GlobalTransform>(platform)
            .unwrap() = GlobalTransform::from(Transform::from_xyz(4.0, 1.0, 4.0));
        app.update();
        assert!(candidates(&app, Vec2::new(-1.0, -3.5)).is_empty());
        assert!(candidates(&app, Vec2::new(0.25, -4.75)).is_empty());
        assert_eq!(candidates(&app, Vec2::splat(4.0)), [platform]);

        app.world_mut()
            .entity_mut(platform)
            .remove::<WalkableSurface>();
        app.update();
        assert!(candidates(&app, Vec2::splat(4.0)).is_empty());
        let index = app.world().resource::<WalkableIndex>();
        assert!(index.by_chunk.is_empty());
        assert!(index.by_surface.is_empty());
    }
}
