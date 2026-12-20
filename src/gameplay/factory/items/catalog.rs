use super::{ItemDefinition, ItemId};

const WOOD: ItemDefinition = ItemDefinition {
    name: "Madeira",
    max_stack: 99,
};

pub(crate) fn definition(item: ItemId) -> &'static ItemDefinition {
    match item {
        ItemId::Wood => &WOOD,
    }
}
