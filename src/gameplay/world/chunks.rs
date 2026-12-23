use bevy::prelude::*;

use super::grid::GridCell;

pub(super) const CHUNK_SIDE: u32 = 16;
pub(super) const CHUNK_AREA: usize = (CHUNK_SIDE * CHUNK_SIDE) as usize;
pub(super) const CHUNK_HEIGHT: u32 = 256;
pub(super) struct ChunkLayer {
    cells: Box<[Option<GridCell>; CHUNK_AREA]>,
    occupied: usize,
}

impl Default for ChunkLayer {
    fn default() -> Self {
        Self {
            cells: Box::new([None; CHUNK_AREA]),
            occupied: 0,
        }
    }
}

impl ChunkLayer {
    pub(super) fn get(&self, slot: usize) -> Option<GridCell> {
        self.cells[slot]
    }

    pub(super) fn get_mut(&mut self, slot: usize) -> Option<&mut GridCell> {
        self.cells[slot].as_mut()
    }

    pub(super) fn insert(&mut self, slot: usize, cell: GridCell) {
        debug_assert!(self.cells[slot].is_none());
        self.cells[slot] = Some(cell);
        self.occupied += 1;
    }

    // Returns true when the layer can be released.
    pub(super) fn remove(&mut self, slot: usize, owner: Entity) -> bool {
        if self.cells[slot].is_some_and(|cell| cell.entity == owner) {
            self.cells[slot] = None;
            self.occupied -= 1;
        }
        self.occupied == 0
    }
}

pub(super) fn address(cell: UVec3) -> (UVec3, usize) {
    let layer = UVec3::new(cell.x / CHUNK_SIDE, cell.y, cell.z / CHUNK_SIDE);
    let local = cell.xz() % CHUNK_SIDE;
    let slot = (local.y * CHUNK_SIDE + local.x) as usize;
    (layer, slot)
}

#[cfg(test)]
#[path = "chunks_tests.rs"]
mod tests;
