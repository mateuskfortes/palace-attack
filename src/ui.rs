mod hud;
mod inventory;

use bevy::prelude::*;

pub(crate) struct UiPlugin;

impl Plugin for UiPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(inventory::InventoryUiPlugin);
        hud::register(app);
    }
}
