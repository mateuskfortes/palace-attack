mod raycast;

use std::{collections::HashMap, f32::consts::FRAC_PI_2, sync::Arc};

use bevy::{
    ecs::{lifecycle::HookContext, world::DeferredWorld},
    prelude::*,
};

use crate::gameplay::building::BuildKind;

use super::chunks::{CHUNK_HEIGHT, CHUNK_SIDE, ChunkLayer, address};

use super::terrain::Terrain;

pub(crate) const CELL_SIZE: f32 = 1.0;
pub(crate) const GRID_HEIGHT: u32 = CHUNK_HEIGHT;
pub(super) const GRID_SIDE: u32 = 2 * CHUNK_SIDE;
pub(crate) const GRID_WIDTH: f32 = GRID_SIDE as f32 * CELL_SIZE;

#[derive(Resource, Default)]
pub(crate) struct GridDebugLayer(pub(crate) u32);

#[derive(Debug)]
pub(crate) struct Footprint {
    size: UVec3,
    cells: Box<[UVec3]>,
    support_cells: Box<[UVec3]>,
    aim_top_fraction: f32,
}

impl Footprint {
    pub(crate) fn rectangle(size: UVec3) -> Result<Self, PlacementError> {
        if !size.cmpgt(UVec3::ZERO).all()
            || size.x > GRID_SIDE
            || size.y > GRID_HEIGHT
            || size.z > GRID_SIDE
        {
            return Err(PlacementError::InvalidFootprint);
        }
        let cells: Vec<_> = (0..size.y)
            .flat_map(|y| {
                (0..size.z).flat_map(move |z| (0..size.x).map(move |x| UVec3::new(x, y, z)))
            })
            .collect();
        let support_cells = cells
            .iter()
            .copied()
            .filter(|cell| cell.y == 0)
            .collect::<Vec<_>>();
        Ok(Self {
            size,
            cells: cells.into_boxed_slice(),
            support_cells: support_cells.into_boxed_slice(),
            aim_top_fraction: 1.0,
        })
    }

    #[cfg_attr(
        not(test),
        expect(
            dead_code,
            reason = "formas 3D vazadas serão declaradas por construções futuras"
        )
    )]
    pub(crate) fn from_cells(mut cells: Vec<UVec3>) -> Result<Self, PlacementError> {
        let Some(&first) = cells.first() else {
            return Err(PlacementError::InvalidFootprint);
        };
        let (mut min, mut max) = (first, first);
        for &cell in &cells {
            min = min.min(cell);
            max = max.max(cell);
        }
        let span = max - min;
        if span.x >= GRID_SIDE || span.y >= GRID_HEIGHT || span.z >= GRID_SIDE {
            return Err(PlacementError::InvalidFootprint);
        }
        cells.sort_unstable_by_key(|cell| (cell.y, cell.z, cell.x));
        if cells.windows(2).any(|pair| pair[0] == pair[1]) {
            return Err(PlacementError::InvalidFootprint);
        }
        for cell in &mut cells {
            *cell -= min;
        }
        let size = span + UVec3::ONE;
        let support_cells = cells
            .iter()
            .copied()
            .filter(|cell| cell.y == 0)
            .collect::<Vec<_>>();
        Ok(Self {
            size,
            cells: cells.into_boxed_slice(),
            support_cells: support_cells.into_boxed_slice(),
            aim_top_fraction: 1.0,
        })
    }

    pub(crate) fn with_support_cells(
        mut self,
        mut support_cells: Vec<UVec3>,
    ) -> Result<Self, PlacementError> {
        support_cells.sort_unstable_by_key(|cell| (cell.y, cell.z, cell.x));
        if support_cells.is_empty()
            || support_cells
                .iter()
                .any(|cell| cell.y != 0 || !self.cells.contains(cell))
            || support_cells.windows(2).any(|pair| pair[0] == pair[1])
        {
            return Err(PlacementError::InvalidSupport);
        }
        self.support_cells = support_cells.into_boxed_slice();
        Ok(self)
    }

    pub(crate) fn with_aim_top_fraction(mut self, fraction: f32) -> Self {
        assert!(fraction > 0.0 && fraction <= 1.0);
        self.aim_top_fraction = fraction;
        self
    }

    pub(crate) fn size(&self) -> UVec3 {
        self.size
    }

    pub(crate) fn world_size(&self) -> Vec3 {
        self.size.as_vec3() * CELL_SIZE
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum GridTurn {
    Zero = 0,
    Clockwise90 = 1,
    Clockwise180 = 2,
    Clockwise270 = 3,
}

impl GridTurn {
    pub(crate) fn size(self, size: UVec3) -> UVec3 {
        match self {
            Self::Zero | Self::Clockwise180 => size,
            Self::Clockwise90 | Self::Clockwise270 => UVec3::new(size.z, size.y, size.x),
        }
    }

    fn cell(self, cell: UVec3, size: UVec3) -> UVec3 {
        let UVec3 { x, y, z } = cell;
        match self {
            Self::Zero => cell,
            Self::Clockwise90 => UVec3::new(size.z - 1 - z, y, x),
            Self::Clockwise180 => UVec3::new(size.x - 1 - x, y, size.z - 1 - z),
            Self::Clockwise270 => UVec3::new(z, y, size.x - 1 - x),
        }
    }

    fn rotation(self) -> Quat {
        Quat::from_rotation_y(-f32::from(self as u8) * FRAC_PI_2)
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) struct GridPose {
    /// Minimum X, Y and Z of the occupied volume after rotation.
    pub(crate) start: UVec3,
    pub(crate) turn: GridTurn,
}

impl GridPose {
    fn cell(self, offset: UVec3, footprint: &Footprint) -> UVec3 {
        self.start + self.turn.cell(offset, footprint.size)
    }

    fn cells(self, footprint: &Footprint) -> impl Iterator<Item = UVec3> {
        footprint
            .cells
            .iter()
            .map(move |&offset| self.cell(offset, footprint))
    }

    pub(crate) fn fits(self, footprint: &Footprint) -> bool {
        let bounds = UVec3::new(GRID_SIDE, GRID_HEIGHT, GRID_SIDE);
        self.start.cmplt(bounds).all()
            && self
                .turn
                .size(footprint.size)
                .cmple(bounds - self.start)
                .all()
    }

    pub(crate) fn transform(self, footprint: &Footprint) -> Transform {
        let size = self.turn.size(footprint.size);
        let center = (self.start.xz().as_vec2() + size.xz().as_vec2() * 0.5) * CELL_SIZE
            - Vec2::splat(GRID_WIDTH * 0.5);
        Transform::from_xyz(center.x, self.start.y as f32 * CELL_SIZE, center.y)
            .with_rotation(self.turn.rotation())
    }

    pub(crate) fn from_hit(footprint: &Footprint, turn: GridTurn, hit: GridRayHit) -> Option<Self> {
        let size = turn.size(footprint.size);
        let adjacent = if hit.entity.is_none() {
            hit.cell
        } else {
            let adjacent = hit.cell.as_ivec3() + hit.normal;
            if !adjacent.cmpge(IVec3::ZERO).all() {
                return None;
            }
            adjacent.as_uvec3()
        };
        let mut start = adjacent;
        if hit.normal.x > 0 {
            start.x = adjacent.x;
        } else if hit.normal.x < 0 {
            start.x = adjacent.x.checked_sub(size.x - 1)?;
        } else {
            start.x = adjacent.x.checked_sub(size.x / 2)?;
        }
        if hit.normal.z > 0 {
            start.z = adjacent.z;
        } else if hit.normal.z < 0 {
            start.z = adjacent.z.checked_sub(size.z - 1)?;
        } else {
            start.z = adjacent.z.checked_sub(size.z / 2)?;
        }
        start.y = if hit.normal.y < 0 {
            adjacent.y.checked_sub(size.y - 1)?
        } else {
            adjacent.y
        };
        Some(Self { start, turn })
    }
}

#[derive(Debug, PartialEq, Eq)]
pub(crate) enum PlacementError {
    InvalidFootprint,
    InvalidSupport,
    OutsideGrid,
    Occupied,
    Unsupported,
}

#[derive(Clone, Copy)]
pub(super) struct GridCell {
    pub(super) entity: Entity,
    aim_top_fraction: f32,
    kind: BuildKind,
    depends_on_support_below: bool,
    depends_on_terrain: bool,
}

#[derive(Component)]
#[component(immutable, on_remove = free_cells)]
pub(in crate::gameplay) struct GridPlacement {
    cells: Arc<[UVec3]>,
}

impl GridPlacement {
    pub(crate) fn occupied_cells(&self) -> &[UVec3] {
        &self.cells
    }
}

#[derive(Clone, Copy)]
pub(crate) struct GridRayHit {
    /// Occupied cell hit, or the terrain column with its height rounded up to a grid level.
    pub(crate) cell: UVec3,
    /// Outward normal of the face hit. Ground points upward.
    pub(crate) normal: IVec3,
    pub(crate) entity: Option<Entity>,
    pub(crate) terrain_y: Option<f32>,
}

#[derive(Resource, Default)]
pub(crate) struct WorldGrid {
    layers: HashMap<UVec3, ChunkLayer>,
    pub(super) terrain: Option<Terrain>,
}

impl WorldGrid {
    pub(in crate::gameplay) fn terrain_height(&self, position: Vec2) -> Option<f32> {
        self.terrain.as_ref()?.height_at(position)
    }

    #[cfg(test)]
    pub(crate) fn can_place(&self, footprint: &Footprint, pose: GridPose, kind: BuildKind) -> bool {
        self.validate_placement(footprint, pose, kind).is_ok()
    }

    pub(crate) fn place(
        &mut self,
        commands: &mut Commands,
        footprint: &Footprint,
        pose: GridPose,
        kind: BuildKind,
        bundle: impl Bundle,
    ) -> Result<Entity, PlacementError> {
        self.validate_placement(footprint, pose, kind)?;
        let cells: Arc<[UVec3]> = pose.cells(footprint).collect();
        let entity = commands
            .spawn((
                GridPlacement {
                    cells: Arc::clone(&cells),
                },
                pose.transform(footprint),
                kind,
                bundle,
            ))
            .id();

        for &cell in cells.iter() {
            let (layer, slot) = address(cell);
            self.layers.entry(layer).or_default().insert(
                slot,
                GridCell {
                    entity,
                    kind,
                    depends_on_support_below: false,
                    depends_on_terrain: false,
                    aim_top_fraction: if cell.y - pose.start.y + 1 == footprint.size.y {
                        footprint.aim_top_fraction
                    } else {
                        1.0
                    },
                },
            );
            debug_assert_eq!(self.occupant(cell).map(|cell| cell.entity), Some(entity));
        }

        for &support in &footprint.support_cells {
            let cell = pose.cell(support, footprint);
            let on_terrain = self.terrain_supports(cell);
            let (layer, slot) = address(cell);
            let placed = self
                .layers
                .get_mut(&layer)
                .and_then(|layer| layer.get_mut(slot))
                .expect("o ponto de apoio pertence ao footprint colocado");
            placed.depends_on_support_below = !on_terrain;
            placed.depends_on_terrain = on_terrain;
        }

        Ok(entity)
    }

    pub(crate) fn validate_placement(
        &self,
        footprint: &Footprint,
        pose: GridPose,
        kind: BuildKind,
    ) -> Result<(), PlacementError> {
        if !pose.fits(footprint) {
            return Err(PlacementError::OutsideGrid);
        }

        if pose.cells(footprint).any(|cell| {
            self.occupant(cell).is_some()
                || self.terrain.as_ref().is_some_and(|terrain| {
                    let base = cell.y as f32 * CELL_SIZE;
                    terrain
                        .corners(cell.xz())
                        .into_iter()
                        .any(|height| height > base)
                })
        }) {
            return Err(PlacementError::Occupied);
        }
        for &support in footprint.support_cells.iter() {
            let cell = pose.cell(support, footprint);
            if self.terrain_supports(cell) {
                continue;
            }
            if cell.y == 0
                || !self
                    .occupant(cell - UVec3::Y)
                    .is_some_and(|occupant| occupant.kind.supports(kind))
            {
                return Err(PlacementError::Unsupported);
            }
        }
        Ok(())
    }

    fn terrain_supports(&self, cell: UVec3) -> bool {
        self.terrain.as_ref().map_or(cell.y == 0, |terrain| {
            let base = cell.y as f32 * CELL_SIZE;
            terrain
                .corners(cell.xz())
                .into_iter()
                .all(|height| height == base)
        })
    }

    pub(in crate::gameplay) fn supports_other_building(&self, placement: &GridPlacement) -> bool {
        placement.occupied_cells().iter().any(|&cell| {
            let Some(base) = self.occupant(cell) else {
                return false;
            };
            self.occupant(cell + UVec3::Y)
                .is_some_and(|above| above.entity != base.entity && above.depends_on_support_below)
        })
    }

    fn occupant(&self, cell: UVec3) -> Option<GridCell> {
        if cell.x >= GRID_SIDE || cell.y >= GRID_HEIGHT || cell.z >= GRID_SIDE {
            return None;
        }
        let (layer, slot) = address(cell);
        self.layers.get(&layer)?.get(slot)
    }

    pub(crate) fn entity_at(&self, cell: UVec3) -> Option<Entity> {
        self.occupant(cell).map(|occupant| occupant.entity)
    }

    pub(super) fn terrain_change_blocks_building(
        &self,
        column: UVec2,
        before: [f32; 4],
        after: [f32; 4],
    ) -> bool {
        if before == after {
            return false;
        }
        let first = (before.into_iter().fold(0.0, f32::max) / CELL_SIZE).ceil() as u32;
        let end = (after.into_iter().fold(0.0, f32::max) / CELL_SIZE).ceil() as u32;
        // A valid placement starts at or above the old terrain. Only newly covered
        // levels and the old terrain support level can affect it.
        (first..end).any(|y| self.entity_at(UVec3::new(column.x, y, column.y)).is_some())
            || self
                .occupant(UVec3::new(column.x, first, column.y))
                .is_some_and(|cell| cell.depends_on_terrain)
    }
}

fn free_cells(mut world: DeferredWorld, context: HookContext) {
    let cells = Arc::clone(&world.get::<GridPlacement>(context.entity).unwrap().cells);
    let mut grid = world.resource_mut::<WorldGrid>();
    for &cell in cells.iter() {
        let (key, slot) = address(cell);
        if let std::collections::hash_map::Entry::Occupied(mut layer) = grid.layers.entry(key)
            && layer.get_mut().remove(slot, context.entity)
        {
            layer.remove();
        }
    }
}

#[cfg(test)]
#[path = "grid_tests.rs"]
mod tests;
