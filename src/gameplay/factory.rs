pub(crate) mod inventory;
pub(crate) mod items;
pub(crate) mod logistics;
pub(crate) mod storage;

use bevy::prelude::*;

pub(crate) fn plugin(app: &mut App) {
    app.add_observer(storage::chest::interact_with_chest)
        .add_observer(logistics::transfer::transfer_stack)
        .add_plugins(logistics::flow::plugin);
    #[cfg(debug_assertions)]
    app.add_systems(PostUpdate, log_changed_inventories);
}

#[cfg(debug_assertions)]
fn log_changed_inventories(
    inventories: Query<(Entity, &inventory::Inventory), Changed<inventory::Inventory>>,
) {
    for (entity, inventory) in &inventories {
        trace!(?entity, ?inventory, "Inventário atualizado");
    }
}
