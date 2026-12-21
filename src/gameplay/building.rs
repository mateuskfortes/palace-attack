mod construction;
pub(crate) mod placement;

use bevy::prelude::*;

pub(crate) use construction::{BuildingModels, PlaceBuilding};

pub(super) fn plugin(app: &mut App) {
    app.add_systems(Startup, construction::load_building_models)
        .add_systems(
            Update,
            (
                construction::update_conveyor_segments,
                construction::attach_loaded_models,
            )
                .chain(),
        )
        .add_observer(construction::place_building);
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub(crate) enum BuildKind {
    #[default]
    Conveyor,
    Chest,
    Collector,
    WoodCube,
}

impl BuildKind {
    pub(crate) fn supports_construction(self) -> bool {
        match self {
            Self::WoodCube => true,
            Self::Conveyor | Self::Chest | Self::Collector => false,
        }
    }

    pub(crate) fn previous(self) -> Self {
        match self {
            Self::Conveyor => Self::WoodCube,
            Self::Chest => Self::Conveyor,
            Self::Collector => Self::Chest,
            Self::WoodCube => Self::Collector,
        }
    }

    pub(crate) fn next(self) -> Self {
        match self {
            Self::Conveyor => Self::Chest,
            Self::Chest => Self::Collector,
            Self::Collector => Self::WoodCube,
            Self::WoodCube => Self::Conveyor,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn build_selection_cycles_through_the_wood_cube_in_both_directions() {
        assert!(BuildKind::Collector.next() == BuildKind::WoodCube);
        assert!(BuildKind::WoodCube.next() == BuildKind::Conveyor);
        assert!(BuildKind::Conveyor.previous() == BuildKind::WoodCube);
        assert!(BuildKind::WoodCube.previous() == BuildKind::Collector);
    }
}
