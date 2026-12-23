mod chunks;
pub(crate) mod grid;
mod grid_debug;
pub(super) mod spawning;
mod terrain;
pub(crate) mod terrain_edit;
mod terrain_visuals;
pub(super) mod walkable_index;

pub(super) use walkable_index::WalkableIndex;

use bevy::prelude::*;

const SURFACE_EDGE_TOLERANCE: f32 = 0.001;

/// A superfície caminhável é o retângulo no plano XZ local da entidade.
#[derive(Component)]
pub(crate) struct WalkableSurface {
    pub(crate) size: Vec2,
}

impl WalkableSurface {
    pub(super) fn height_at(&self, transform: &GlobalTransform, x: f32, z: f32) -> Option<f32> {
        let normal = transform.up();
        if normal.y <= 0.0 {
            return None;
        }

        let origin = transform.translation();
        let y = origin.y - (normal.x * (x - origin.x) + normal.z * (z - origin.z)) / normal.y;
        let local = transform
            .affine()
            .inverse()
            .transform_point3(Vec3::new(x, y, z));
        (local
            .xz()
            .abs()
            .cmple(self.size * 0.5 + Vec2::splat(SURFACE_EDGE_TOLERANCE))
            .all())
        .then_some(y)
    }
}

pub(crate) struct WorldPlugin;

impl Plugin for WorldPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<grid_debug::GridDebug>()
            .init_resource::<grid::GridDebugLayer>()
            .init_resource::<WalkableIndex>()
            .init_resource::<terrain_visuals::TerrainChanges>()
            .add_observer(terrain_edit::apply)
            .add_systems(
                Update,
                walkable_index::sync.before(super::player::PlayerControls),
            )
            .add_systems(
                OnEnter(crate::screens::Screen::InGame),
                (grid_debug::configure, spawning::spawn_test_area),
            )
            .add_systems(
                OnExit(crate::screens::Screen::InGame),
                |mut commands: Commands,
                 mut grid: ResMut<grid::WorldGrid>,
                 mut changes: ResMut<terrain_visuals::TerrainChanges>| {
                    commands.remove_resource::<spawning::BuildArea>();
                    commands.remove_resource::<super::collision::MovementBounds>();
                    commands.remove_resource::<terrain_visuals::TerrainVisuals>();
                    *changes = default();
                    grid.terrain = None;
                },
            )
            .add_systems(
                PostUpdate,
                terrain_visuals::refresh
                    .before(TransformSystems::Propagate)
                    .run_if(in_state(crate::screens::Screen::InGame)),
            )
            .add_systems(
                Update,
                (grid_debug::toggle, grid_debug::draw)
                    .chain()
                    .run_if(in_state(crate::screens::Screen::InGame)),
            );
    }
}

#[cfg(test)]
#[path = "world_tests.rs"]
mod tests;
