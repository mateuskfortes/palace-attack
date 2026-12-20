mod construction;
pub(crate) mod placement;

use bevy::prelude::*;

pub(crate) use construction::PlaceBuilding;

pub(super) fn plugin(app: &mut App) {
    app.add_observer(construction::place_building);
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub(crate) enum BuildKind {
    #[default]
    Conveyor,
    Chest,
    Collector,
}

impl BuildKind {
    pub(crate) fn supports_construction(self) -> bool {
        match self {
            Self::Conveyor | Self::Chest | Self::Collector => false,
        }
    }

    pub(crate) fn previous(self) -> Self {
        match self {
            Self::Conveyor => Self::Collector,
            Self::Chest => Self::Conveyor,
            Self::Collector => Self::Chest,
        }
    }

    pub(crate) fn next(self) -> Self {
        match self {
            Self::Conveyor => Self::Chest,
            Self::Chest => Self::Collector,
            Self::Collector => Self::Conveyor,
        }
    }
}
