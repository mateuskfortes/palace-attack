use bevy::prelude::*;

pub(super) const CHUNK_SIDE: u32 = 16;
pub(super) const CHUNK_AREA: usize = (CHUNK_SIDE * CHUNK_SIDE) as usize;
pub(super) const CHUNK_HEIGHT: u32 = 256;
pub(super) const CHUNK_VOLUME: usize = CHUNK_AREA * CHUNK_HEIGHT as usize;
pub(super) type Chunk = Box<[Option<super::grid::GridCell>]>;

pub(super) fn address(cell: UVec3) -> (UVec2, usize) {
    let chunk = cell.xz() / CHUNK_SIDE;
    let local = cell.xz() % CHUNK_SIDE;
    let slot = cell.y as usize * CHUNK_AREA + (local.y * CHUNK_SIDE + local.x) as usize;
    (chunk, slot)
}

#[cfg(test)]
#[path = "chunks_tests.rs"]
mod tests;
