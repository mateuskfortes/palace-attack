use bevy::prelude::*;

use crate::{gameplay::GameplayPlugin, screens::ScreensPlugin};

pub(crate) struct GamePlugin;

impl Plugin for GamePlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins((ScreensPlugin, GameplayPlugin, crate::ui::UiPlugin));
    }
}
