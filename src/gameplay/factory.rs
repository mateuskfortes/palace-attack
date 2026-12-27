pub(crate) mod inventory;
pub(crate) mod items;
pub(crate) mod logistics;
pub(crate) mod storage;

use bevy::prelude::*;

pub(crate) fn plugin(app: &mut App) {
    app.add_observer(storage::chest::interact_with_chest)
        .add_observer(logistics::transfer::transfer_stack)
        .add_plugins(logistics::flow::plugin);
}
