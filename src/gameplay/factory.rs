pub(crate) mod inventory;
pub(crate) mod items;
pub(crate) mod logistics;
pub(crate) mod storage;

use bevy::prelude::*;

pub(super) fn plugin(app: &mut App) {
    app.add_plugins(storage::chest::ChestPlugin)
        .add_observer(logistics::transfer::transfer_stack);
}
