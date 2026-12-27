use bevy::prelude::*;

use crate::gameplay::building::BuildKind;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum ToolId {
    #[default]
    Build,
    EmptyHand,
    Terrain,
}

impl ToolId {
    pub(crate) const ORDER: [Self; 3] = [Self::Build, Self::EmptyHand, Self::Terrain];

    pub(crate) fn cycle(self, step: isize) -> Self {
        let index = Self::ORDER.iter().position(|&tool| tool == self).unwrap();
        Self::ORDER[(index as isize + step).rem_euclid(Self::ORDER.len() as isize) as usize]
    }
}

#[derive(Component, Default)]
pub(crate) struct Toolbelt {
    pub(crate) active: ToolId,
}

#[derive(Component)]
pub(crate) struct BuildToolState {
    pub(crate) kind: BuildKind,
    pub(crate) quarter_turns: u8,
}

impl Default for BuildToolState {
    fn default() -> Self {
        Self {
            kind: BuildKind::default(),
            quarter_turns: 0,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tool_cycle_wraps_in_both_directions() {
        assert!(ToolId::Build.cycle(1) == ToolId::EmptyHand);
        assert!(ToolId::EmptyHand.cycle(1) == ToolId::Terrain);
        assert!(ToolId::Terrain.cycle(1) == ToolId::Build);
        assert!(ToolId::Build.cycle(-1) == ToolId::Terrain);
    }
}
