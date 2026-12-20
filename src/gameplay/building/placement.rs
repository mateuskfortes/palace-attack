use std::sync::LazyLock;

use bevy::prelude::*;

use crate::gameplay::world::grid::{CELL_SIZE, Footprint, GRID_WIDTH, GridPose, GridTurn};

use super::BuildKind;

static SINGLE_CELL: LazyLock<Footprint> =
    LazyLock::new(|| Footprint::rectangle(UVec2::ONE).expect("a peça de uma célula cabe na grade"));
static CHEST: LazyLock<Footprint> =
    LazyLock::new(|| Footprint::rectangle(UVec2::splat(2)).expect("o baú de 2 × 2 cabe na grade"));

pub(crate) fn selected_placement(
    kind: BuildKind,
    quarter_turns: u8,
    body: &Transform,
) -> Option<(&'static Footprint, GridPose)> {
    let footprint = match kind {
        BuildKind::Conveyor | BuildKind::Collector => &*SINGLE_CELL,
        BuildKind::Chest => &*CHEST,
    };
    let turn = match quarter_turns {
        0 => GridTurn::Zero,
        1 => GridTurn::Clockwise90,
        2 => GridTurn::Clockwise180,
        _ => GridTurn::Clockwise270,
    };
    let rotated_size = turn.size(footprint.size());
    let target = body.translation + body.rotation * Vec3::NEG_Z * 2.0;
    let target_cell = (target.xz() + Vec2::splat(GRID_WIDTH * 0.5)) / CELL_SIZE;
    let target_cell = target_cell.floor();
    if !target_cell.cmpge(Vec2::ZERO).all()
        || !target_cell.cmplt(Vec2::splat(GRID_WIDTH / CELL_SIZE)).all()
    {
        return None;
    }
    let Some(start) = target_cell.as_uvec2().checked_sub(rotated_size / 2) else {
        return None;
    };

    Some((
        footprint,
        GridPose {
            start,
            turn,
            height: 0.0,
            local_rotation: Quat::IDENTITY,
        },
    ))
}
