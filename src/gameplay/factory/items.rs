pub(crate) mod catalog;

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub(crate) enum ItemId {
    Wood,
}

#[derive(Clone, Copy)]
pub(crate) struct ItemDefinition {
    pub(crate) name: &'static str,
    pub(crate) max_stack: u16,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct ItemStack {
    pub(super) item: ItemId,
    pub(super) amount: u16,
}

impl ItemStack {
    pub(crate) const fn item(self) -> ItemId {
        self.item
    }

    pub(crate) const fn amount(self) -> u16 {
        self.amount
    }
}
