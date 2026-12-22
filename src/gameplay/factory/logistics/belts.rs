use std::f32::consts::FRAC_PI_2;

use bevy::prelude::{Component, IVec2, Quat};

pub(crate) const SINGLE_MODEL_PATH: &str =
    "models/final/factory/logistics/belts/straight_conveyor/conveyor_single.glb";
pub(crate) const START_MODEL_PATH: &str =
    "models/final/factory/logistics/belts/straight_conveyor/conveyor_start.glb";
pub(crate) const MIDDLE_MODEL_PATH: &str =
    "models/final/factory/logistics/belts/straight_conveyor/conveyor_middle.glb";
pub(crate) const END_MODEL_PATH: &str =
    "models/final/factory/logistics/belts/straight_conveyor/conveyor_end.glb";
pub(crate) const CURVE_RIGHT_MODEL_PATH: &str =
    "models/final/factory/logistics/belts/curved_conveyor_90/curved_conveyor_90.glb";
pub(crate) const CURVE_LEFT_MODEL_PATH: &str =
    "models/final/factory/logistics/belts/curved_conveyor_90/curved_conveyor_90_mirrored.glb";
pub(crate) const CURVE_RIGHT_ROUNDED_OUTPUT_MODEL_PATH: &str =
    "models/final/factory/logistics/belts/curved_conveyor_90/curved_conveyor_90_rounded_output.glb";
pub(crate) const CURVE_LEFT_ROUNDED_OUTPUT_MODEL_PATH: &str = "models/final/factory/logistics/belts/curved_conveyor_90/curved_conveyor_90_mirrored_rounded_output.glb";

// Top of the exported mesh above the base. The footprint still reserves 1 m.
pub(crate) const MODEL_HEIGHT: f32 = 0.4071;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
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
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum CurveTurn {
    Left,
    Right,
}

impl CurveTurn {
    pub(crate) fn from_directions(incoming: IVec2, outgoing: IVec2) -> Option<Self> {
        if incoming.dot(outgoing) != 0 {
            return None;
        }

        let cross = incoming.x * outgoing.y - incoming.y * outgoing.x;
        match cross {
            value if value > 0 => Some(Self::Left),
            value if value < 0 => Some(Self::Right),
            _ => None,
        }
    }

    pub(crate) const fn model_path(self, output_connected: bool) -> &'static str {
        match (self, output_connected) {
            (Self::Left, true) => CURVE_LEFT_MODEL_PATH,
            (Self::Right, true) => CURVE_RIGHT_MODEL_PATH,
            (Self::Left, false) => CURVE_LEFT_ROUNDED_OUTPUT_MODEL_PATH,
            (Self::Right, false) => CURVE_RIGHT_ROUNDED_OUTPUT_MODEL_PATH,
        }
    }
}

#[derive(Component)]
pub(crate) struct ConveyorBelt {
    /// Direction leaving this cell, including the output of a curved belt.
    pub(crate) direction_xz: IVec2,
    pub(crate) segment: ConveyorSegment,
    /// Flow direction entering this cell when it is a 90 degree curve.
    pub(crate) curve_input_xz: Option<IVec2>,
    /// Whether a 90 degree curve has a matching belt at its output.
    pub(crate) curve_output_connected: Option<bool>,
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
            curve_input_xz: None,
            curve_output_connected: None,
        }
    }

    pub(crate) fn model_rotation(&self) -> Quat {
        let turns: u8 = match self.curve_input_xz {
            Some(IVec2::Y) => 0,
            Some(IVec2::NEG_X) => 1,
            Some(IVec2::NEG_Y) => 2,
            Some(IVec2::X) => 3,
            Some(_) => 0,
            None => match self.direction_xz {
                IVec2::X => 0,
                IVec2::Y => 1,
                IVec2::NEG_X => 2,
                IVec2::NEG_Y => 3,
                _ => 0,
            },
        };
        Quat::from_rotation_y(-f32::from(turns) * FRAC_PI_2)
    }
}
