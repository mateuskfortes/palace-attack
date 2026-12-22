use bevy::prelude::*;

use crate::gameplay::{player::PlayerAim, world::grid::WorldGrid};

pub(crate) const SLOT_COUNT: usize = 27;

#[derive(Component)]
pub(crate) struct StorageChest;

#[derive(Component)]
pub(crate) struct OpenChest(pub(crate) Entity);

pub(in crate::gameplay::factory) fn aimed_entity(
    grid: &WorldGrid,
    body: &Transform,
    aim: &PlayerAim,
) -> Option<Entity> {
    let (origin, direction) = aim.ray(body);
    grid.raycast(origin, direction, 2.5)?.entity
}

#[derive(Event)]
pub(crate) enum ChestInteraction {
    Open { player: Entity },
    Close { player: Entity },
}

pub(in crate::gameplay::factory) fn interact_with_chest(
    request: On<ChestInteraction>,
    mut commands: Commands,
    players: Query<(&Transform, &PlayerAim), Without<OpenChest>>,
    chests: Query<(), With<StorageChest>>,
    grid: Res<WorldGrid>,
) {
    match *request {
        ChestInteraction::Open { player } => {
            let Ok((body, aim)) = players.get(player) else {
                return;
            };
            if let Some(chest) =
                aimed_entity(&grid, body, aim).filter(|&entity| chests.contains(entity))
            {
                commands.entity(player).insert(OpenChest(chest));
            }
        }
        ChestInteraction::Close { player } => {
            if let Ok(mut player) = commands.get_entity(player) {
                player.remove::<OpenChest>();
            }
        }
    }
}
