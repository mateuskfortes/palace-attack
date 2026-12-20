use bevy::prelude::*;

use crate::gameplay::factory::inventory::Inventory;

#[derive(Event)]
pub(crate) struct TransferStack {
    pub(crate) source: Entity,
    pub(crate) destination: Entity,
    pub(crate) slot: usize,
}

pub(in crate::gameplay::factory) fn transfer_stack(
    request: On<TransferStack>,
    mut inventories: Query<&mut Inventory>,
) {
    if let Ok([mut source, mut destination]) =
        inventories.get_many_mut([request.source, request.destination])
    {
        source.transfer_slot_to(request.slot, &mut destination);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gameplay::factory::items::ItemId;

    #[test]
    fn request_moves_a_stack_without_ui_and_ignores_same_inventory() {
        let mut app = App::new();
        app.add_observer(transfer_stack);
        let world = app.world_mut();
        let mut initial = Inventory::default();
        initial.add(ItemId::Wood, 10);
        let source = world.spawn(initial).id();
        let destination = world.spawn(Inventory::with_slots(27)).id();

        world.trigger(TransferStack {
            source,
            destination: source,
            slot: 0,
        });
        assert_eq!(
            world
                .get::<Inventory>(source)
                .unwrap()
                .slot(0)
                .unwrap()
                .amount(),
            10
        );

        world.trigger(TransferStack {
            source,
            destination,
            slot: 0,
        });
        assert_eq!(world.get::<Inventory>(source).unwrap().slot(0), None);
        assert_eq!(
            world
                .get::<Inventory>(destination)
                .unwrap()
                .slot(0)
                .unwrap()
                .amount(),
            10
        );
    }
}
