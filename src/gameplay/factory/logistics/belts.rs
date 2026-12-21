use bevy::prelude::{Component, IVec2};

pub(crate) const SINGLE_MODEL_PATH: &str =
    "models/final/factory/logistics/belts/straight_conveyor/conveyor_single.glb";
pub(crate) const START_MODEL_PATH: &str =
    "models/final/factory/logistics/belts/straight_conveyor/conveyor_start.glb";
pub(crate) const MIDDLE_MODEL_PATH: &str =
    "models/final/factory/logistics/belts/straight_conveyor/conveyor_middle.glb";
pub(crate) const END_MODEL_PATH: &str =
    "models/final/factory/logistics/belts/straight_conveyor/conveyor_end.glb";

// Top of the exported mesh above the base. The footprint still reserves 1 m.
pub(crate) const MODEL_HEIGHT: f32 = 0.4071;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum ConveyorSegment {
    Single,
    Start,
    Middle,
    End,
}

impl ConveyorSegment {
    pub(crate) const fn model_path(self) -> &'static str {
        match self {
            Self::Single => SINGLE_MODEL_PATH,
            Self::Start => START_MODEL_PATH,
            Self::Middle => MIDDLE_MODEL_PATH,
            Self::End => END_MODEL_PATH,
        }
    }

    pub(crate) const fn from_connections(has_previous: bool, has_next: bool) -> Self {
        match (has_previous, has_next) {
            (false, false) => Self::Single,
            (false, true) => Self::Start,
            (true, true) => Self::Middle,
            (true, false) => Self::End,
        }
    }

    pub(crate) const fn animation_count(self) -> usize {
        match self {
            Self::Single => 1,
            Self::Start | Self::Middle | Self::End => 2,
        }
    }
}

#[derive(Component)]
pub(crate) struct ConveyorBelt {
    pub(crate) direction_xz: IVec2,
    pub(crate) segment: ConveyorSegment,
}

impl ConveyorBelt {
    pub(crate) fn new(quarter_turns: u8) -> Self {
        let direction_xz = match quarter_turns % 4 {
            0 => IVec2::X,
            1 => IVec2::Y,
            2 => IVec2::NEG_X,
            _ => IVec2::NEG_Y,
        };
        Self {
            direction_xz,
            segment: ConveyorSegment::Single,
        }
    }
}
