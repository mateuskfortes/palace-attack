use bevy::prelude::*;

use crate::gameplay::{
    factory::{
        inventory::Inventory,
        storage::chest::{OpenChest, StorageChest, aimed_entity},
    },
    player::PlayerAim,
    world::grid::WorldGrid,
};

#[derive(Event)]
pub(crate) struct TransferStack {
    pub(crate) player: Entity,
    pub(crate) source: Entity,
    pub(crate) destination: Entity,
    pub(crate) slot: usize,
}

pub(in crate::gameplay::factory) fn transfer_stack(
    request: On<TransferStack>,
    mut inventories: Query<&mut Inventory>,
    players: Query<(&Transform, &PlayerAim, &OpenChest)>,
    chests: Query<(), With<StorageChest>>,
    grid: Res<WorldGrid>,
) {
    let Ok((body, aim, &OpenChest(chest))) = players.get(request.player) else {
        return;
    };
    let pair = [request.source, request.destination];
    if (pair != [request.player, chest] && pair != [chest, request.player])
        || !chests.contains(chest)
        || aimed_entity(&grid, body, aim) != Some(chest)
    {
        return;
    }
    if let Ok([mut source, mut destination]) = inventories.get_many_mut(pair) {
        source.transfer_slot_to(request.slot, &mut destination);
    }
}
