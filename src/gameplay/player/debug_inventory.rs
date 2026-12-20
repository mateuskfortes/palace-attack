use crate::gameplay::factory::{inventory::Inventory, items::ItemId};

const DEBUG_STARTING_ITEMS: &[(ItemId, u32)] = &[(ItemId::Wood, 10)];

pub(super) fn with_starting_items(mut inventory: Inventory) -> Inventory {
    for &(item, amount) in DEBUG_STARTING_ITEMS {
        let remaining = inventory.add(item, amount);
        debug_assert_eq!(remaining, 0, "o item de debug deve caber no inventário");
    }
    inventory
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn debug_inventory_starts_with_the_declared_items() {
        let inventory = with_starting_items(Inventory::default());

        assert_eq!(inventory.slot(0).unwrap().item(), ItemId::Wood);
        assert_eq!(inventory.slot(0).unwrap().amount(), 10);
    }
}
