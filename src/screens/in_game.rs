use bevy::prelude::*;

mod build_controls;
mod building_models;
pub(super) use building_models::BuildingModels;
mod cargo_models;
mod conveyor_animation;

pub(super) struct InGamePlugin;

impl Plugin for InGamePlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins((
            building_models::plugin,
            conveyor_animation::plugin,
            build_controls::plugin,
            cargo_models::plugin,
        ));
    }
}
