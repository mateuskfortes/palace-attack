use std::{collections::HashMap, f32::consts::FRAC_PI_2, sync::Arc};

use bevy::{
    ecs::{lifecycle::HookContext, world::DeferredWorld},
    prelude::*,
};

use super::chunks::{CHUNK_AREA, CHUNK_SIDE, Chunk, address};
pub(crate) const CELL_SIZE: f32 = 1.0;
pub(super) const GRID_SIDE: u32 = 2 * CHUNK_SIDE;
pub(crate) const GRID_WIDTH: f32 = GRID_SIDE as f32 * CELL_SIZE;

#[derive(Debug)]
pub(crate) struct Footprint {
    size: UVec2,
    cells: Box<[UVec2]>,
}

impl Footprint {
    pub(crate) fn rectangle(size: UVec2) -> Result<Self, PlacementError> {
        if !size.cmpgt(UVec2::ZERO).all() || !size.cmple(UVec2::splat(GRID_SIDE)).all() {
            return Err(PlacementError::InvalidFootprint);
        }
        let cells = (0..size.y)
            .flat_map(|z| (0..size.x).map(move |x| UVec2::new(x, z)))
            .collect();
        Ok(Self { size, cells })
    }

    #[cfg_attr(
        not(test),
        expect(
            dead_code,
            reason = "custom shapes are used by future construction types"
        )
    )]
    pub(crate) fn from_cells(mut cells: Vec<UVec2>) -> Result<Self, PlacementError> {
        let Some(&first) = cells.first() else {
            return Err(PlacementError::InvalidFootprint);
        };
        let (mut min, mut max) = (first, first);
        for &cell in &cells {
            min = min.min(cell);
            max = max.max(cell);
        }
        let span = max - min;
        if !span.cmplt(UVec2::splat(GRID_SIDE)).all() {
            return Err(PlacementError::InvalidFootprint);
        }
        cells.sort_unstable_by_key(|cell| (cell.y, cell.x));
        if cells.windows(2).any(|pair| pair[0] == pair[1]) {
            return Err(PlacementError::InvalidFootprint);
        }
        for cell in &mut cells {
            *cell -= min;
        }
        Ok(Self {
            size: span + UVec2::ONE,
            cells: cells.into_boxed_slice(),
        })
    }

    pub(crate) fn size(&self) -> UVec2 {
        self.size
    }

    pub(crate) fn world_size(&self) -> Vec2 {
        self.size.as_vec2() * CELL_SIZE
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
    pub(crate) fn size(self, size: UVec2) -> UVec2 {
        match self {
            Self::Zero | Self::Clockwise180 => size,
            Self::Clockwise90 | Self::Clockwise270 => UVec2::new(size.y, size.x),
        }
    }

    fn cell(self, cell: UVec2, size: UVec2) -> UVec2 {
        let UVec2 { x, y: z } = cell;
        match self {
            Self::Zero => cell,
            Self::Clockwise90 => UVec2::new(size.y - 1 - z, x),
            Self::Clockwise180 => UVec2::new(size.x - 1 - x, size.y - 1 - z),
            Self::Clockwise270 => UVec2::new(z, size.x - 1 - x),
        }
    }

    fn rotation(self) -> Quat {
        // A clockwise turn in the grid sends world +X toward +Z, so yaw is negative.
        Quat::from_rotation_y(-f32::from(self as u8) * FRAC_PI_2)
    }
}

#[derive(Clone, Copy)]
pub(crate) struct GridPose {
    /// Minimum X and Z of the footprint after the turn.
    pub(crate) start: UVec2,
    pub(crate) turn: GridTurn,
    pub(crate) height: f32,
    pub(crate) local_rotation: Quat,
}

impl GridPose {
    pub(crate) fn transform(self, footprint: &Footprint) -> Transform {
        let size = self.turn.size(footprint.size);
        let center = (self.start.as_vec2() + size.as_vec2() * 0.5) * CELL_SIZE
            - Vec2::splat(GRID_WIDTH * 0.5);
        Transform::from_xyz(center.x, self.height, center.y)
            .with_rotation(self.turn.rotation() * self.local_rotation)
    }
}

#[derive(Debug)]
pub(crate) enum PlacementError {
    InvalidFootprint,
    OutsideGrid,
    Occupied,
}

#[derive(Component)]
#[component(immutable, on_remove = free_cells)]
pub(in crate::gameplay) struct GridPlacement(Arc<[UVec2]>);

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
        bundle: impl Bundle,
    ) -> Result<Entity, PlacementError> {
        let cells = self.cells_for(footprint, pose)?;
        let cells: Arc<[UVec2]> = cells.into();
        let entity = commands
            .spawn((
                GridPlacement(Arc::clone(&cells)),
                pose.transform(footprint),
                bundle,
            ))
            .id();

        for &cell in cells.iter() {
            let (chunk, slot) = address(cell);
            self.chunks
                .entry(chunk)
                .or_insert_with(|| [None; CHUNK_AREA])[slot] = Some(entity);
            debug_assert_eq!(self.occupant(cell), Some(entity));
        }

        Ok(entity)
    }

    fn cells_for(
        &self,
        footprint: &Footprint,
        pose: GridPose,
    ) -> Result<Vec<UVec2>, PlacementError> {
        let bounds = UVec2::splat(GRID_SIDE);
        let size = pose.turn.size(footprint.size);
        // The bounds hug the occupied cells, so this also checks every rotated cell.
        if !pose.start.cmplt(bounds).all() || !size.cmple(bounds - pose.start).all() {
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
        Ok(cells)
    }

    pub(in crate::gameplay) fn at_position(&self, position: Vec2) -> Option<Entity> {
        let cell = ((position + Vec2::splat(GRID_WIDTH * 0.5)) / CELL_SIZE).floor();
        if !cell.cmpge(Vec2::ZERO).all() || !cell.cmplt(Vec2::splat(GRID_SIDE as f32)).all() {
            return None;
        }

        self.occupant(cell.as_uvec2())
    }

    fn occupant(&self, cell: UVec2) -> Option<Entity> {
        let (chunk, slot) = address(cell);
        self.chunks.get(&chunk)?[slot]
    }
}

fn free_cells(mut world: DeferredWorld, context: HookContext) {
    // Keep the cells available while mutably borrowing the grid resource.
    let cells = Arc::clone(&world.get::<GridPlacement>(context.entity).unwrap().0);
    let mut grid = world.resource_mut::<WorldGrid>();
    for &cell in cells.iter() {
        let (chunk, slot) = address(cell);
        if let Some(cells) = grid.chunks.get_mut(&chunk)
            && cells[slot] == Some(context.entity)
        {
            cells[slot] = None;
        }
    }
}

#[cfg(test)]
#[path = "grid_tests.rs"]
mod tests;
