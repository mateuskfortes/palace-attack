use std::{collections::HashMap, f32::consts::FRAC_PI_2, sync::Arc};

use bevy::{
    ecs::{lifecycle::HookContext, world::DeferredWorld},
    prelude::*,
};

use super::chunks::{CHUNK_HEIGHT, CHUNK_SIDE, CHUNK_VOLUME, Chunk, address};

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

    pub(crate) fn size(&self) -> UVec3 {
        self.size
    }

    #[cfg_attr(
        not(test),
        expect(dead_code, reason = "o tamanho métrico é usado pelos testes da grade")
    )]
    pub(crate) fn world_size(&self) -> Vec3 {
        self.size.as_vec3() * CELL_SIZE
    }
}

#[derive(Clone, Copy)]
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

#[derive(Clone, Copy)]
pub(crate) struct GridPose {
    /// Minimum X, Y and Z of the occupied volume after rotation.
    pub(crate) start: UVec3,
    pub(crate) turn: GridTurn,
}

impl GridPose {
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
    entity: Entity,
    supports_construction: bool,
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
    /// Occupied cell hit, or the cell on the floor plane when `entity` is `None`.
    pub(crate) cell: UVec3,
    /// Outward normal of the face hit. Ground points upward.
    pub(crate) normal: IVec3,
    pub(crate) entity: Option<Entity>,
}

#[derive(Resource, Default)]
pub(crate) struct WorldGrid {
    chunks: HashMap<UVec2, Chunk>,
}

impl WorldGrid {
    pub(crate) fn can_place(&self, footprint: &Footprint, pose: GridPose) -> bool {
        self.cells_for(footprint, pose).is_ok()
    }

    pub(crate) fn place(
        &mut self,
        commands: &mut Commands,
        footprint: &Footprint,
        pose: GridPose,
        supports_construction: bool,
        bundle: impl Bundle,
    ) -> Result<Entity, PlacementError> {
        let cells = self.cells_for(footprint, pose)?;
        let cells: Arc<[UVec3]> = cells.into();
        let entity = commands
            .spawn((
                GridPlacement {
                    cells: Arc::clone(&cells),
                },
                pose.transform(footprint),
                bundle,
            ))
            .id();

        for &cell in cells.iter() {
            let (chunk, slot) = address(cell);
            self.chunks
                .entry(chunk)
                .or_insert_with(|| vec![None; CHUNK_VOLUME].into_boxed_slice())[slot] =
                Some(GridCell {
                    entity,
                    supports_construction,
                });
            debug_assert_eq!(self.occupant(cell).map(|cell| cell.entity), Some(entity));
        }

        Ok(entity)
    }

    pub(crate) fn raycast(
        &self,
        origin: Vec3,
        direction: Vec3,
        max_distance: f32,
    ) -> Option<GridRayHit> {
        let direction = direction.normalize_or_zero();
        if direction == Vec3::ZERO || max_distance <= 0.0 || !max_distance.is_finite() {
            return None;
        }

        let local_origin = origin + Vec3::new(GRID_WIDTH * 0.5, 0.0, GRID_WIDTH * 0.5);
        let mut coordinates = [local_origin.x, local_origin.y, local_origin.z];
        let directions = [direction.x, direction.y, direction.z];
        let limits = [GRID_SIDE as i32, GRID_HEIGHT as i32, GRID_SIDE as i32];
        let mut cell = [
            coordinates[0].floor() as i32,
            coordinates[1].floor() as i32,
            coordinates[2].floor() as i32,
        ];
        if (0..3).any(|axis| cell[axis] < 0 || cell[axis] >= limits[axis]) {
            return None;
        }
        let mut step = [0_i32; 3];
        let mut delta = [f32::INFINITY; 3];
        let mut next = [f32::INFINITY; 3];
        for axis in 0..3 {
            if directions[axis] == 0.0 {
                continue;
            }
            step[axis] = directions[axis].signum() as i32;
            delta[axis] = directions[axis].abs().recip();
            let boundary = if step[axis] > 0 {
                cell[axis] as f32 + 1.0
            } else {
                cell[axis] as f32
            };
            next[axis] = (boundary - coordinates[axis]) / directions[axis];
        }

        for _ in 0..(max_distance.ceil() as usize * 3 + 4) {
            let axis = if next[0] <= next[1] && next[0] <= next[2] {
                0
            } else if next[1] <= next[2] {
                1
            } else {
                2
            };
            let distance = next[axis];
            if distance > max_distance {
                return self.ground_hit(origin, direction, max_distance);
            }
            cell[axis] += step[axis];
            next[axis] += delta[axis];
            let mut normal = IVec3::ZERO;
            normal[axis] = -step[axis];

            if axis == 1 && cell[1] < 0 {
                return self.ground_hit(origin, direction, max_distance);
            }
            if (0..3).any(|index| cell[index] < 0 || cell[index] >= limits[index]) {
                return self.ground_hit(origin, direction, max_distance);
            }
            let cell_position = UVec3::new(cell[0] as u32, cell[1] as u32, cell[2] as u32);
            if let Some(occupant) = self.occupant(cell_position) {
                return Some(GridRayHit {
                    cell: cell_position,
                    normal,
                    entity: Some(occupant.entity),
                });
            }
            coordinates[axis] += directions[axis] * distance;
        }
        None
    }

    fn ground_hit(&self, origin: Vec3, direction: Vec3, max_distance: f32) -> Option<GridRayHit> {
        if direction.y >= 0.0 {
            return None;
        }
        let distance = -origin.y / direction.y;
        if !(0.0..=max_distance).contains(&distance) {
            return None;
        }
        Self::floor_target((origin + direction * distance).xz())
    }

    pub(crate) fn floor_target(position: Vec2) -> Option<GridRayHit> {
        let cell = ((position + Vec2::splat(GRID_WIDTH * 0.5)) / CELL_SIZE).floor();
        if !cell.cmpge(Vec2::ZERO).all() || !cell.cmplt(Vec2::splat(GRID_SIDE as f32)).all() {
            return None;
        }
        Some(GridRayHit {
            cell: UVec3::new(cell.x as u32, 0, cell.y as u32),
            normal: IVec3::Y,
            entity: None,
        })
    }

    fn cells_for(
        &self,
        footprint: &Footprint,
        pose: GridPose,
    ) -> Result<Vec<UVec3>, PlacementError> {
        let size = pose.turn.size(footprint.size);
        if pose.start.x >= GRID_SIDE
            || pose.start.y >= GRID_HEIGHT
            || pose.start.z >= GRID_SIDE
            || size.x > GRID_SIDE - pose.start.x
            || size.y > GRID_HEIGHT - pose.start.y
            || size.z > GRID_SIDE - pose.start.z
        {
            return Err(PlacementError::OutsideGrid);
        }

        let cells: Vec<_> = footprint
            .cells
            .iter()
            .map(|&offset| pose.start + pose.turn.cell(offset, footprint.size))
            .collect();
        if cells.iter().any(|&cell| self.occupant(cell).is_some()) {
            return Err(PlacementError::Occupied);
        }
        for &support in footprint.support_cells.iter() {
            let cell = pose.start + pose.turn.cell(support, footprint.size);
            if cell.y == 0 {
                continue;
            }
            if !self
                .occupant(cell - UVec3::Y)
                .is_some_and(|occupant| occupant.supports_construction)
            {
                return Err(PlacementError::Unsupported);
            }
        }
        Ok(cells)
    }

    fn occupant(&self, cell: UVec3) -> Option<GridCell> {
        if cell.x >= GRID_SIDE || cell.y >= GRID_HEIGHT || cell.z >= GRID_SIDE {
            return None;
        }
        let (chunk, slot) = address(cell);
        self.chunks.get(&chunk)?.get(slot).copied().flatten()
    }
}

fn free_cells(mut world: DeferredWorld, context: HookContext) {
    let cells = Arc::clone(&world.get::<GridPlacement>(context.entity).unwrap().cells);
    let mut grid = world.resource_mut::<WorldGrid>();
    for &cell in cells.iter() {
        let (chunk, slot) = address(cell);
        if let Some(chunk) = grid.chunks.get_mut(&chunk)
            && chunk[slot].is_some_and(|occupant| occupant.entity == context.entity)
        {
            chunk[slot] = None;
        }
    }
}

#[cfg(test)]
#[path = "grid_tests.rs"]
mod tests;
