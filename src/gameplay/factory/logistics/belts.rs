use bevy::prelude::{Component, IVec2};

use super::flow::TransportLoad;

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
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum BeltTopology {
    Straight(ConveyorSegment),
    Curve {
        input_xz: IVec2,
        output_connected: bool,
    },
}

#[derive(Component)]
#[require(TransportLoad)]
pub(crate) struct ConveyorBelt {
    /// Direction leaving this cell, including the output of a curved belt.
    pub(crate) direction_xz: IVec2,
    pub(crate) topology: BeltTopology,
}

impl ConveyorBelt {
    pub(crate) fn new(quarter_turns: u8) -> Self {
        Self {
            direction_xz: direction_from_turns(quarter_turns),
            topology: BeltTopology::Straight(ConveyorSegment::Single),
        }
    }

    pub(crate) fn input_xz(&self) -> IVec2 {
        match self.topology {
            BeltTopology::Straight(_) => self.direction_xz,
            BeltTopology::Curve { input_xz, .. } => input_xz,
        }
    }
}

#[derive(Component)]
pub(crate) struct BeltCollector(pub(crate) IVec2);

impl BeltCollector {
    pub(crate) fn new(quarter_turns: u8) -> Self {
        // The opening of the collector GLB faces local +Z.
        Self(direction_from_turns(quarter_turns % 4 + 1))
    }
}

fn direction_from_turns(quarter_turns: u8) -> IVec2 {
    match quarter_turns % 4 {
        0 => IVec2::X,
        1 => IVec2::Y,
        2 => IVec2::NEG_X,
        _ => IVec2::NEG_Y,
    }
}
