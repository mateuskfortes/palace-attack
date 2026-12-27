use std::time::Duration;

use bevy::prelude::*;

use crate::gameplay::{
    factory::{inventory::Inventory, items::ItemId, storage::chest::StorageChest},
    world::grid::{GridPlacement, WorldGrid},
};

use super::{
    belts::{BeltCollector, ConveyorBelt},
    hoppers::Hopper,
};

const BELT_SPACING: f32 = 0.35;
const CHEST_OUTPUT_INTERVAL: Duration = Duration::from_millis(500);
const BELT_CELL_SECONDS: f32 = 1.0;
const HOPPER_SECONDS: f32 = 0.25;

#[derive(Component, Default)]
pub(crate) struct TransportLoad {
    items: Vec<Cargo>,
    last_chest_release: Option<Duration>,
}

struct Cargo {
    item: ItemId,
    progress: f32,
}

impl TransportLoad {
    pub(crate) fn is_empty(&self) -> bool {
        self.items.is_empty()
    }

    pub(crate) fn progress(&self) -> impl Iterator<Item = (ItemId, f32)> + '_ {
        self.items.iter().map(|cargo| (cargo.item, cargo.progress))
    }

    fn can_receive(&self, is_belt: bool) -> bool {
        self.items
            .last()
            .is_none_or(|last| is_belt && last.progress >= BELT_SPACING)
    }

    fn receive(&mut self, item: ItemId) {
        self.items.push(Cargo {
            item,
            progress: 0.0,
        });
    }

    fn advance(&mut self, step: f32) {
        let mut limit: f32 = 1.0;
        for cargo in &mut self.items {
            cargo.progress = (cargo.progress + step).min(limit);
            limit = (cargo.progress - BELT_SPACING).max(0.0);
        }
    }
}

pub(in crate::gameplay::factory) fn plugin(app: &mut App) {
    app.add_systems(FixedUpdate, move_items);
}

#[cfg(test)]
#[path = "flow_tests.rs"]
mod tests;

fn horizontal(direction: IVec2) -> IVec3 {
    IVec3::new(direction.x, 0, direction.y)
}

fn neighbor(
    grid: &WorldGrid,
    collectors: &Query<&BeltCollector>,
    mut cell: IVec3,
    step: IVec3,
) -> Option<(Entity, bool)> {
    let mut passed_collector = false;
    loop {
        cell += step;
        if cell.cmplt(IVec3::ZERO).any() {
            return None;
        }
        let entity = grid.entity_at(cell.as_uvec3())?;
        let Ok(collector) = collectors.get(entity) else {
            return Some((entity, passed_collector));
        };
        let axis = horizontal(collector.0);
        if step != axis && step != -axis {
            return None;
        }
        passed_collector = true;
    }
}

#[expect(
    clippy::type_complexity,
    reason = "Routes read grid positions and distinguish belt and hopper ports"
)]
fn move_items(
    time: Res<Time<Fixed>>,
    grid: Res<WorldGrid>,
    carriers: Query<
        (Entity, &GridPlacement, Option<&ConveyorBelt>),
        Or<(With<ConveyorBelt>, With<Hopper>)>,
    >,
    collectors: Query<&BeltCollector>,
    mut loads: Query<&mut TransportLoad>,
    mut chests: Query<&mut Inventory, With<StorageChest>>,
    mut departures: Local<Vec<(UVec3, Entity, IVec3)>>,
    mut feeds: Local<Vec<(UVec3, Entity, Entity)>>,
) {
    let dt = time.delta_secs();
    if dt == 0.0 {
        return;
    }
    let now = time.elapsed();
    for (entity, placement, belt) in &carriers {
        let Ok(mut load) = loads.get_mut(entity) else {
            continue;
        };
        let cell = placement.occupied_cells()[0];
        let seconds = if belt.is_some() {
            BELT_CELL_SECONDS
        } else {
            HOPPER_SECONDS
        };
        if !load.is_empty() {
            load.advance(dt / seconds);
            if load.items[0].progress >= 1.0 {
                let output = belt.map_or(IVec3::NEG_Y, |belt| horizontal(belt.direction_xz));
                departures.push((cell, entity, output));
            }
        }
        if let Some(belt) = belt
            && load
                .last_chest_release
                .is_none_or(|last| now - last >= CHEST_OUTPUT_INTERVAL)
            && load.can_receive(true)
            && let Some((source, through_collector)) = neighbor(
                &grid,
                &collectors,
                cell.as_ivec3(),
                -horizontal(belt.input_xz()),
            )
            && through_collector
            && chests.contains(source)
        {
            feeds.push((cell, entity, source));
        }
    }

    // Only loads already at an exit can transfer, regardless of query order.
    departures.sort_unstable_by_key(|(cell, ..)| (cell.x, cell.y, cell.z));
    for (cell, source, output) in departures.drain(..) {
        let Some((target, through_collector)) =
            neighbor(&grid, &collectors, cell.as_ivec3(), output)
        else {
            continue;
        };
        if through_collector && let Ok(mut inventory) = chests.get_mut(target) {
            let mut load = loads.get_mut(source).unwrap();
            if inventory
                .bypass_change_detection()
                .add(load.items[0].item, 1)
                == 0
            {
                inventory.set_changed();
                load.items.remove(0);
            }
        } else if let Ok((_, _, belt)) = carriers.get(target) {
            if belt
                .is_some_and(|belt| output != IVec3::NEG_Y && horizontal(belt.input_xz()) != output)
            {
                continue;
            }
            let Ok([mut from, mut to]) = loads.get_many_mut([source, target]) else {
                continue;
            };
            if to.can_receive(belt.is_some()) {
                to.receive(from.items.remove(0).item);
            }
        }
    }

    feeds.sort_unstable_by_key(|(cell, ..)| (cell.x, cell.y, cell.z));
    for (_, target, source) in feeds.drain(..) {
        let mut load = loads.get_mut(target).unwrap();
        if load.can_receive(true)
            && let Ok(mut inventory) = chests.get_mut(source)
            && !inventory.is_empty()
            && let Some(item) = inventory.take_one()
        {
            load.receive(item);
            load.last_chest_release = Some(now);
        }
    }
}
