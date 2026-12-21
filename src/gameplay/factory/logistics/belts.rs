use bevy::prelude::Component;

pub(crate) const MODEL_PATH: &str = "models/final/cozy_conveyor_belt.glb";

// Top of the exported mesh above the base. The footprint still reserves 1 m.
pub(crate) const MODEL_HEIGHT: f32 = 0.4071;

#[derive(Component)]
pub(crate) struct ConveyorBelt;
