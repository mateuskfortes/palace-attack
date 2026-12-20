use bevy::prelude::*;

pub(super) const CHUNK_SIDE: u32 = 16;
pub(super) const CHUNK_AREA: usize = (CHUNK_SIDE * CHUNK_SIDE) as usize;
pub(super) type Chunk = [Option<Entity>; CHUNK_AREA];

pub(super) fn address(cell: UVec2) -> (UVec2, usize) {
    let chunk = cell / CHUNK_SIDE;
    let local = cell % CHUNK_SIDE;
    (chunk, (local.y * CHUNK_SIDE + local.x) as usize)
}

#[cfg(test)]
#[path = "chunks_tests.rs"]
mod tests;
