use bevy::prelude::Component;

use super::items::{ItemId, ItemStack, catalog};

pub(crate) const PLAYER_SLOT_COUNT: usize = 9;

#[derive(Component, Debug)]
pub(crate) struct Inventory {
    slots: Vec<Option<ItemStack>>,
}

impl Default for Inventory {
    fn default() -> Self {
        Self::with_slots(PLAYER_SLOT_COUNT)
    }
}

impl Inventory {
    pub(crate) fn with_slots(slot_count: usize) -> Self {
        Self {
            slots: vec![None; slot_count],
        }
    }

    pub(crate) fn is_empty(&self) -> bool {
        self.slots.iter().all(Option::is_none)
    }

    pub(crate) fn slot_count(&self) -> usize {
        self.slots.len()
    }

    pub(crate) fn slot(&self, index: usize) -> Option<ItemStack> {
        self.slots.get(index).copied().flatten()
    }

    pub(crate) fn take_one(&mut self) -> Option<ItemId> {
        let slot = self.slots.iter_mut().find(|slot| slot.is_some())?;
        let stack = slot.as_mut().unwrap();
        let item = stack.item;
        stack.amount -= 1;
        if stack.amount == 0 {
            *slot = None;
        }
        Some(item)
    }

    /// Adds as much as possible and returns the amount that did not fit.
    pub(crate) fn add(&mut self, item: ItemId, amount: u32) -> u32 {
        if amount == 0 {
            return 0;
        }
        let max_stack = catalog::definition(item).max_stack;
        let mut remaining = amount;

        for stack in self.slots.iter_mut().flatten() {
            if stack.item != item || stack.amount == max_stack {
                continue;
            }
            let added = remaining.min(u32::from(max_stack - stack.amount));
            stack.amount += added as u16;
            remaining -= added;
            if remaining == 0 {
                return 0;
            }
        }

        for slot in &mut self.slots {
            if slot.is_some() {
                continue;
            }
            let added = remaining.min(u32::from(max_stack));
            *slot = Some(ItemStack {
                item,
                amount: added as u16,
            });
            remaining -= added;
            if remaining == 0 {
                return 0;
            }
        }

        remaining
    }

    pub(crate) fn transfer_slot_to(&mut self, index: usize, destination: &mut Self) {
        let Some(stack) = self.slot(index) else {
            return;
        };
        let remaining = destination.add(stack.item(), u32::from(stack.amount()));
        let transferred = stack.amount() - remaining as u16;
        if transferred == 0 {
            return;
        }

        let source = self.slots[index].as_mut().unwrap();
        source.amount -= transferred;
        if source.amount == 0 {
            self.slots[index] = None;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn inventory_has_nine_empty_slots() {
        let inventory = Inventory::default();
        assert_eq!(inventory.slot_count(), PLAYER_SLOT_COUNT);
        assert!(inventory.slots.iter().all(Option::is_none));
    }

    #[test]
    fn add_stacks_items_and_spills_into_an_empty_slot() {
        let mut inventory = Inventory::default();

        assert_eq!(inventory.add(ItemId::Wood, 250), 0);
        assert_eq!(inventory.slot(0).unwrap().amount(), 99);
        assert_eq!(inventory.slot(1).unwrap().amount(), 99);
        assert_eq!(inventory.slot(2).unwrap().amount(), 52);

        assert_eq!(inventory.add(ItemId::Wood, 60), 0);
        assert_eq!(inventory.slot(2).unwrap().amount(), 99);
        assert_eq!(inventory.slot(3).unwrap().amount(), 13);
    }

    #[test]
    fn full_inventory_returns_the_amount_that_did_not_fit() {
        let mut inventory = Inventory::default();

        assert_eq!(inventory.add(ItemId::Wood, 1_000), 109);
        assert_eq!(inventory.slot(8).unwrap().amount(), 99);
    }

    #[test]
    fn transfer_moves_a_stack_and_preserves_items_that_do_not_fit() {
        let mut player = Inventory::default();
        let mut chest = Inventory::with_slots(27);
        player.add(ItemId::Wood, 25);
        chest.add(ItemId::Wood, 26 * 99 + 90);

        player.transfer_slot_to(0, &mut chest);

        assert_eq!(player.slot(0).unwrap().amount(), 16);
        assert_eq!(chest.slot(26).unwrap().amount(), 99);
        assert_eq!(chest.slot_count(), 27);
    }
}
