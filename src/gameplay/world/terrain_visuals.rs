use bevy::{
    camera::primitives::MeshAabb,
    platform::collections::{HashMap, HashSet},
    prelude::*,
};

use super::{
    chunks::CHUNK_SIDE,
    grid::{GRID_SIDE, WorldGrid},
};

#[derive(Resource, Default)]
pub(super) struct TerrainVisuals {
    pub(super) chunks: HashMap<UVec2, Entity>,
    pub(super) decorations: HashMap<UVec2, Vec<(Entity, f32)>>,
}

#[derive(Resource, Default)]
pub(super) struct TerrainChanges {
    chunks: HashSet<UVec2>,
    columns: HashSet<UVec2>,
}

impl TerrainChanges {
    pub(super) fn mark_sample(&mut self, sample: UVec2) {
        let edge = UVec2::splat(GRID_SIDE);
        let min = sample.saturating_sub(UVec2::ONE);
        let max = sample.min(edge - UVec2::ONE);
        for z in min.y..=max.y {
            for x in min.x..=max.x {
                self.columns.insert(UVec2::new(x, z));
            }
        }
        // The normal and color at each neighboring vertex sample this height too.
        let last_chunk = edge / CHUNK_SIDE - UVec2::ONE;
        for vertex in [
            sample,
            sample.saturating_sub(UVec2::X),
            sample.saturating_sub(UVec2::Y),
            (sample + UVec2::X).min(edge),
            (sample + UVec2::Y).min(edge),
        ] {
            let first = vertex.saturating_sub(UVec2::ONE) / CHUNK_SIDE;
            let last = (vertex / CHUNK_SIDE).min(last_chunk);
            for z in first.y..=last.y {
                for x in first.x..=last.x {
                    self.chunks.insert(UVec2::new(x, z));
                }
            }
        }
    }
}

pub(super) fn refresh(
    mut commands: Commands,
    grid: Res<WorldGrid>,
    mut changes: ResMut<TerrainChanges>,
    visuals: Res<TerrainVisuals>,
    chunk_meshes: Query<&Mesh3d>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut decorations: Query<&mut Transform>,
) {
    let Some(terrain) = &grid.terrain else {
        return;
    };
    for chunk in changes.chunks.drain() {
        let Some(&entity) = visuals.chunks.get(&chunk) else {
            continue;
        };
        let Ok(handle) = chunk_meshes.get(entity) else {
            continue;
        };
        let Some(mut mesh) = meshes.get_mut(&handle.0) else {
            continue;
        };
        *mesh = terrain.chunk_mesh(chunk);
        if let Some(bounds) = mesh.get_aabb() {
            commands.entity(entity).insert(bounds);
        }
    }
    for column in changes.columns.drain() {
        for &(entity, offset) in visuals.decorations.get(&column).into_iter().flatten() {
            if let Ok(mut transform) = decorations.get_mut(entity)
                && let Some(height) = terrain.height_at(transform.translation.xz())
            {
                transform.translation.y = height + offset;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::{camera::primitives::Aabb, ecs::system::RunSystemOnce};

    use crate::gameplay::world::terrain::Terrain;

    #[test]
    fn samples_at_and_near_chunk_edges_refresh_shared_positions_and_normals() {
        let mut changes = TerrainChanges::default();
        changes.mark_sample(UVec2::splat(CHUNK_SIDE));
        assert_eq!(changes.chunks.len(), 4);
        assert_eq!(changes.columns.len(), 4);

        let mut changes = TerrainChanges::default();
        changes.mark_sample(UVec2::new(CHUNK_SIDE - 1, 4));
        assert_eq!(
            changes.chunks,
            [UVec2::ZERO, UVec2::X].into_iter().collect()
        );

        let mut changes = TerrainChanges::default();
        changes.mark_sample(UVec2::splat(GRID_SIDE));
        assert_eq!(changes.chunks, [UVec2::ONE].into_iter().collect());
        assert_eq!(
            changes.columns,
            [UVec2::splat(GRID_SIDE - 1)].into_iter().collect()
        );
    }

    #[test]
    fn refresh_updates_mesh_bounds_and_the_decoration_in_the_changed_column() {
        let mut world = World::new();
        let mut terrain = Terrain::test_hill();
        let mut meshes = Assets::<Mesh>::default();
        let handle = meshes.add(terrain.chunk_mesh(UVec2::ZERO));
        let chunk = world.spawn(Mesh3d(handle.clone())).id();
        let xz = Terrain::world_xz(UVec2::splat(4));
        let decoration = world.spawn(Transform::from_xyz(xz.x, 1.4, xz.y)).id();
        let mut visuals = TerrainVisuals::default();
        visuals.chunks.insert(UVec2::ZERO, chunk);
        visuals
            .decorations
            .insert(UVec2::splat(4), vec![(decoration, 1.4)]);
        let mut changes = TerrainChanges::default();
        terrain.set_height(UVec2::splat(4), 20.0);
        changes.mark_sample(UVec2::splat(4));
        world.init_resource::<WorldGrid>();
        world.resource_mut::<WorldGrid>().terrain = Some(terrain);
        world.insert_resource(meshes);
        world.insert_resource(visuals);
        world.insert_resource(changes);
        world.run_system_once(refresh).unwrap();

        let bounds = world.get::<Aabb>(chunk).unwrap();
        assert_eq!(bounds.center.y + bounds.half_extents.y, 20.0);
        assert_eq!(
            world.get::<Transform>(decoration).unwrap().translation.y,
            21.4
        );
        assert!(world.resource::<TerrainChanges>().chunks.is_empty());
    }
}
