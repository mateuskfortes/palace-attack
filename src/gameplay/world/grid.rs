use std::collections::HashMap;

use bevy::{
    ecs::{lifecycle::HookContext, world::DeferredWorld},
    prelude::*,
};

use super::chunks::{CHUNK_AREA, CHUNK_SIDE, Chunk, address};
pub(crate) const CELL_SIZE: f32 = 1.0;
const GRID_SIDE: u32 = 2 * CHUNK_SIDE;
pub(crate) const GRID_WIDTH: f32 = GRID_SIDE as f32 * CELL_SIZE;

#[derive(Clone, Copy)]
pub(crate) struct Footprint {
    pub(crate) start: UVec2,
    pub(crate) size: UVec2,
}

impl Footprint {
    pub(crate) fn world_size(self) -> Vec2 {
        self.size.as_vec2() * CELL_SIZE
    }

    fn center(self) -> Vec2 {
        (self.start.as_vec2() + self.size.as_vec2() * 0.5) * CELL_SIZE
            - Vec2::splat(GRID_WIDTH * 0.5)
    }

    fn cells(self) -> impl Iterator<Item = UVec2> {
        (self.start.y..self.start.y + self.size.y).flat_map(move |z| {
            (self.start.x..self.start.x + self.size.x).map(move |x| UVec2::new(x, z))
        })
    }
}

#[derive(Debug)]
pub(crate) enum PlacementError {
    OutsideGrid,
    Occupied,
}

#[derive(Component)]
#[component(immutable, on_remove = free_cells)]
pub(in crate::gameplay) struct GridPlacement(Footprint);

#[derive(Resource, Default)]
pub(crate) struct WorldGrid {
    chunks: HashMap<UVec2, Chunk>,
}

impl WorldGrid {
    pub(crate) fn place(
        &mut self,
        commands: &mut Commands,
        footprint: Footprint,
        height: f32,
        rotation: Quat,
        bundle: impl Bundle,
    ) -> Result<Entity, PlacementError> {
        let bounds = UVec2::splat(GRID_SIDE);
        if !footprint.start.cmplt(bounds).all()
            || !footprint.size.cmpgt(UVec2::ZERO).all()
            || !footprint.size.cmple(bounds - footprint.start).all()
        {
            return Err(PlacementError::OutsideGrid);
        }

        if footprint.cells().any(|cell| self.occupant(cell).is_some()) {
            return Err(PlacementError::Occupied);
        }

        let center = footprint.center();
        let entity = commands
            .spawn((
                GridPlacement(footprint),
                Transform::from_xyz(center.x, height, center.y).with_rotation(rotation),
                bundle,
            ))
            .id();

        for cell in footprint.cells() {
            let (chunk, slot) = address(cell);
            self.chunks
                .entry(chunk)
                .or_insert_with(|| [None; CHUNK_AREA])[slot] = Some(entity);
            debug_assert_eq!(self.occupant(cell), Some(entity));
        }

        Ok(entity)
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
    let footprint = world.get::<GridPlacement>(context.entity).unwrap().0;
    let mut grid = world.resource_mut::<WorldGrid>();
    for cell in footprint.cells() {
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
