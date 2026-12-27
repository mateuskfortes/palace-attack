use bevy::prelude::*;

use crate::gameplay::{
    factory::{
        inventory::Inventory,
        storage::chest::{OpenChest, StorageChest, aimed_entity},
    },
    player::PlayerAim,
    world::grid::WorldGrid,
};

#[derive(Debug, Event)]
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
    debug!(request = ?*request, "Troca de inventário solicitada");
    let Ok((body, aim, &OpenChest(chest))) = players.get(request.player) else {
        debug!(player = ?request.player, "Troca rejeitada: jogador sem baú aberto");
        return;
    };
    let pair = [request.source, request.destination];
    if (pair != [request.player, chest] && pair != [chest, request.player])
        || !chests.contains(chest)
        || aimed_entity(&grid, body, aim) != Some(chest)
    {
        debug!(
            ?pair,
            ?chest,
            "Troca rejeitada: par inválido ou baú fora da mira"
        );
        return;
    }
    if let Ok([mut source, mut destination]) = inventories.get_many_mut(pair) {
        let before = source.slot(request.slot);
        source.transfer_slot_to(request.slot, &mut destination);
        debug!(?pair, slot = request.slot, ?before, after = ?source.slot(request.slot), "Resultado da troca de inventário");
    } else {
        debug!(?pair, "Troca rejeitada: inventário indisponível");
    }
}
