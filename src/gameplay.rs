pub(crate) mod factory;
pub(crate) mod player;
pub(crate) mod world;

use bevy::prelude::*;

pub(crate) struct GameplayPlugin;

const PLAYER_HEIGHT: f32 = 1.65;

impl Plugin for GameplayPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<world::grid::WorldGrid>().add_plugins((
            factory::storage::chest::ChestPlugin,
            player::PlayerPlugin,
            world::WorldPlugin,
        ));
    }
}
