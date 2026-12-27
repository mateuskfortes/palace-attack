use bevy::prelude::*;

use crate::gameplay::player::{PlayerAim, ToolId, Toolbelt};

use super::{
    grid::{CELL_SIZE, GRID_HEIGHT, GRID_SIDE, WorldGrid},
    terrain::Terrain,
    terrain_visuals::TerrainChanges,
};

const REACH: f32 = 8.0;
const MAX_LEVEL: i32 = GRID_HEIGHT as i32 - 1;

#[derive(Component, Debug, Clone, Copy, Default)]
pub(crate) enum TerrainDirection {
    #[default]
    Lower,
    Raise,
}

impl TerrainDirection {
    fn next_level(self, height: f32) -> i32 {
        let level = height / CELL_SIZE;
        match self {
            Self::Lower => level.ceil() as i32 - 1,
            Self::Raise => level.floor() as i32 + 1,
        }
    }
}

#[derive(Event)]
pub(crate) struct EditTerrain {
    pub(crate) player: Entity,
    pub(crate) direction: TerrainDirection,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum TerrainBlock {
    Limit,
    Building,
    Player,
}

pub(crate) struct TerrainPreview {
    pub(crate) outline: [Vec3; 4],
    pub(crate) level: u32,
    pub(crate) blocked: Option<TerrainBlock>,
    cell: UVec2,
}

pub(crate) fn terrain_preview(
    grid: &WorldGrid,
    origin: Vec3,
    aim: Vec3,
    direction: TerrainDirection,
    player_feet: impl Iterator<Item = Vec3>,
) -> Option<TerrainPreview> {
    let terrain = grid.terrain.as_ref()?;
    let hit = grid.raycast(origin, aim, REACH)?;
    let cell = hit.cell.xz();
    let target = direction.next_level(hit.terrain_y?);
    let level = target.clamp(0, MAX_LEVEL) as u32;
    let height = level as f32 * CELL_SIZE;
    let outline = Terrain::samples(cell).map(|sample| {
        let xz = Terrain::world_xz(sample);
        Vec3::new(xz.x, terrain.height(sample), xz.y)
    });
    let blocked = if !(0..=MAX_LEVEL).contains(&target) {
        Some(TerrainBlock::Limit)
    } else {
        validate(grid, terrain, cell, height, player_feet)
    };
    Some(TerrainPreview {
        outline,
        level,
        blocked,
        cell,
    })
}

fn validate(
    grid: &WorldGrid,
    terrain: &Terrain,
    cell: UVec2,
    height: f32,
    mut player_feet: impl Iterator<Item = Vec3>,
) -> Option<TerrainBlock> {
    let end = cell + UVec2::ONE;
    let corners_after = |column| {
        Terrain::samples(column).map(|sample| {
            if sample.cmpge(cell).all() && sample.cmple(end).all() {
                height
            } else {
                terrain.height(sample)
            }
        })
    };
    let first_column = cell.saturating_sub(UVec2::ONE);
    let last_column = end.min(UVec2::splat(GRID_SIDE - 1));
    for z in first_column.y..=last_column.y {
        for x in first_column.x..=last_column.x {
            let column = UVec2::new(x, z);
            if grid.terrain_change_blocks_building(
                column,
                terrain.corners(column),
                corners_after(column),
            ) {
                return Some(TerrainBlock::Building);
            }
        }
    }
    if player_feet.any(|feet| {
        Terrain::locate(feet.xz()).is_some_and(|(column, offset)| {
            if !column.cmpge(first_column).all() || !column.cmple(last_column).all() {
                return false;
            }
            let before = Terrain::interpolate(terrain.corners(column), offset);
            let after = Terrain::interpolate(corners_after(column), offset);
            after > before && after > feet.y + 0.001
        })
    }) {
        return Some(TerrainBlock::Player);
    }
    None
}

pub(super) fn apply(
    request: On<EditTerrain>,
    mut grid: ResMut<WorldGrid>,
    players: Query<(&Transform, &PlayerAim, Option<&Toolbelt>)>,
    mut changes: ResMut<TerrainChanges>,
) {
    let player = request.player;
    debug!(?player, edit = ?request.direction, "Edição de terreno solicitada");
    let Ok((body, aim, Some(tools))) = players.get(player) else {
        debug!(?player, "Edição sem jogador com ferramenta");
        return;
    };
    if tools.active != ToolId::Terrain {
        debug!(?player, "Ferramenta de terreno inativa");
        return;
    }

    let (origin, direction) = aim.ray(body);
    let Some(preview) = terrain_preview(
        &grid,
        origin,
        direction,
        request.direction,
        players.iter().map(|(body, ..)| body.translation),
    ) else {
        debug!(?player, ?origin, ?direction, "Edição sem terreno na mira");
        return;
    };
    if let Some(reason) = preview.blocked {
        debug!(?player, cell = ?preview.cell, level = preview.level, ?reason, "Edição de terreno bloqueada");
        return;
    }

    let Some(terrain) = &mut grid.terrain else {
        return;
    };
    let height = preview.level as f32 * CELL_SIZE;
    for sample in Terrain::samples(preview.cell) {
        if terrain.set_height(sample, height) {
            changes.mark_sample(sample);
            debug!(?player, ?sample, height, "Altura do terreno atualizada");
        }
    }
}

#[cfg(test)]
#[path = "terrain_edit_tests.rs"]
mod tests;
