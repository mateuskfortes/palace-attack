use bevy::prelude::*;

use crate::gameplay::world::grid::{GRID_HEIGHT, WorldGrid};

use super::flow::TransportLoad;

#[derive(Component, Clone, Copy, Debug, Default, PartialEq, Eq)]
#[require(TransportLoad)]
pub(crate) struct Hopper {
    pub(crate) segment: HopperSegment,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum HopperSegment {
    #[default]
    Solo,
    Top,
    Middle,
    Bottom,
}

impl HopperSegment {
    fn from_connections(has_above: bool, has_below: bool) -> Self {
        match (has_above, has_below) {
            (false, false) => Self::Solo,
            (false, true) => Self::Top,
            (true, true) => Self::Middle,
            (true, false) => Self::Bottom,
        }
    }
}

#[derive(Message, Clone, Copy)]
pub(crate) struct HopperTopologyChanged {
    pub(crate) cell: UVec3,
}

pub(crate) fn update_segments(
    grid: Res<WorldGrid>,
    mut changes: MessageReader<HopperTopologyChanged>,
    mut hoppers: ParamSet<(Query<&Hopper>, Query<&mut Hopper>)>,
) {
    for &HopperTopologyChanged { cell } in changes.read() {
        let below = (cell.y > 0).then(|| cell - UVec3::Y);
        let above = (cell.y + 1 < GRID_HEIGHT).then(|| cell + UVec3::Y);
        for target in [below, Some(cell), above].into_iter().flatten() {
            let Some(entity) = grid.entity_at(target) else {
                continue;
            };
            if hoppers.p0().get(entity).is_err() {
                continue;
            }
            let has_above = target.y + 1 < GRID_HEIGHT
                && grid
                    .entity_at(target + UVec3::Y)
                    .is_some_and(|entity| hoppers.p0().get(entity).is_ok());
            let has_below = target.y > 0
                && grid
                    .entity_at(target - UVec3::Y)
                    .is_some_and(|entity| hoppers.p0().get(entity).is_ok());
            let segment = HopperSegment::from_connections(has_above, has_below);
            if let Ok(mut hopper) = hoppers.p1().get_mut(entity)
                && hopper.segment != segment
            {
                debug!(?entity, ?target, before = ?hopper.segment, ?segment, "Topologia do funil atualizada");
                hopper.segment = segment;
            }
        }
    }
}
