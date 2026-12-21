mod layout;
mod navigation;

use bevy::{
    input_focus::{InputFocus, InputFocusVisible},
    picking::hover::Hovered,
    prelude::*,
    ui_widgets::Activate,
};

use crate::{
    gameplay::factory::{inventory::Inventory, items::catalog, logistics::transfer::TransferStack},
    screens::{InGameOverlay, MenuActivation, Screen, palette},
};

pub(super) struct InventoryUiPlugin;

impl Plugin for InventoryUiPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, toggle_inventory.run_if(in_state(Screen::InGame)))
            .add_systems(OnEnter(InGameOverlay::Inventory), layout::spawn_inventory)
            .add_systems(
                OnEnter(InGameOverlay::ChestInventory),
                layout::spawn_chest_inventory,
            )
            .add_systems(
                PreUpdate,
                navigation::navigate
                    .before(MenuActivation)
                    .run_if(inventory_open),
            )
            .add_systems(
                Update,
                (sync_inventory, update_slot_style).run_if(inventory_open),
            )
            .add_observer(transfer_slot);
    }
}

#[derive(Component, Clone, Copy)]
struct InventorySlot {
    inventory: Entity,
    transfer_to: Option<Entity>,
    index: usize,
    columns: usize,
}

#[derive(Component)]
struct InventorySlotText {
    inventory: Entity,
    index: usize,
}

fn inventory_open(screen: Res<State<Screen>>, overlay: Res<State<InGameOverlay>>) -> bool {
    *screen.get() == Screen::InGame
        && matches!(
            overlay.get(),
            InGameOverlay::Inventory | InGameOverlay::ChestInventory
        )
}

fn toggle_inventory(
    keys: Res<ButtonInput<KeyCode>>,
    gamepads: Query<&Gamepad>,
    overlay: Res<State<InGameOverlay>>,
    mut next_overlay: ResMut<NextState<InGameOverlay>>,
) {
    let open = keys.just_pressed(KeyCode::KeyI)
        || gamepads
            .iter()
            .any(|gamepad| gamepad.just_pressed(GamepadButton::North));
    match overlay.get() {
        InGameOverlay::Playing if open => next_overlay.set(InGameOverlay::Inventory),
        InGameOverlay::Inventory if open => {
            next_overlay.set(InGameOverlay::Playing);
        }
        InGameOverlay::Playing
        | InGameOverlay::Loading
        | InGameOverlay::Inventory
        | InGameOverlay::ChestInventory
        | InGameOverlay::Settings => {}
    }
}

fn sync_inventory(
    mut commands: Commands,
    inventories: Query<Ref<Inventory>>,
    mut labels: Query<(Ref<InventorySlotText>, &mut Text)>,
    accessible_labels: Query<(Entity, Ref<InventorySlot>, &AccessibleLabel)>,
) {
    for (slot, mut text) in &mut labels {
        let Ok(inventory) = inventories.get(slot.inventory) else {
            continue;
        };
        if !slot.is_added() && !inventory.is_changed() {
            continue;
        }
        let content = match inventory.slot(slot.index) {
            Some(stack) => {
                let definition = catalog::definition(stack.item());
                format!(
                    "{}\n{}\n× {}",
                    slot.index + 1,
                    definition.name,
                    stack.amount()
                )
            }
            None => format!("{}\nVazio", slot.index + 1),
        };
        if text.0 != content {
            text.0 = content;
        }
    }

    for (entity, slot, label) in &accessible_labels {
        let Ok(inventory) = inventories.get(slot.inventory) else {
            continue;
        };
        if !slot.is_added() && !inventory.is_changed() {
            continue;
        }
        let content = match inventory.slot(slot.index) {
            Some(stack) => {
                let definition = catalog::definition(stack.item());
                format!(
                    "Slot {}: {} × {}",
                    slot.index + 1,
                    definition.name,
                    stack.amount()
                )
            }
            None => format!("Slot {}: vazio", slot.index + 1),
        };
        if label.0 != content {
            commands
                .entity(entity)
                .insert(AccessibleLabel::new(content));
        }
    }
}

fn transfer_slot(event: On<Activate>, slots: Query<&InventorySlot>, mut commands: Commands) {
    let Ok(slot) = slots.get(event.entity) else {
        return;
    };
    let Some(destination) = slot.transfer_to else {
        return;
    };
    commands.trigger(TransferStack {
        source: slot.inventory,
        destination,
        slot: slot.index,
    });
}

fn update_slot_style(
    focus: Res<InputFocus>,
    focus_visible: Res<InputFocusVisible>,
    mut slots: Query<(Entity, &Hovered, &mut BackgroundColor, &mut Outline), With<InventorySlot>>,
) {
    for (entity, hovered, mut background, outline) in &mut slots {
        let focused = focus_visible.0 && focus.get() == Some(entity);
        background.set_if_neq(BackgroundColor(if hovered.get() || focused {
            palette::OVERLAY
        } else {
            palette::BASE
        }));
        outline
            .map_unchanged(|outline| &mut outline.width)
            .set_if_neq(px(if focused { 3 } else { 0 }));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gameplay::factory::items::ItemId;

    #[test]
    fn new_slots_show_existing_items_and_refresh_after_transfer() {
        let mut app = App::new();
        app.add_systems(Update, sync_inventory);
        let mut inventory = Inventory::default();
        inventory.add(ItemId::Wood, 10);
        let source = app.world_mut().spawn(inventory).id();
        let destination = app.world_mut().spawn(Inventory::default()).id();
        app.update();

        let text = app
            .world_mut()
            .spawn((
                InventorySlotText {
                    inventory: source,
                    index: 0,
                },
                Text::new(""),
            ))
            .id();
        let label = app
            .world_mut()
            .spawn((
                InventorySlot {
                    inventory: source,
                    transfer_to: Some(destination),
                    index: 0,
                    columns: 3,
                },
                AccessibleLabel::new(""),
            ))
            .id();
        app.update();
        assert_eq!(app.world().get::<Text>(text).unwrap().0, "1\nMadeira\n× 10");
        assert_eq!(
            app.world().get::<AccessibleLabel>(label).unwrap().0,
            "Slot 1: Madeira × 10"
        );

        let mut inventories = app.world_mut().query::<&mut Inventory>();
        let [mut source, mut destination] = inventories
            .get_many_mut(app.world_mut(), [source, destination])
            .unwrap();
        source.transfer_slot_to(0, &mut destination);

        app.update();
        assert_eq!(app.world().get::<Text>(text).unwrap().0, "1\nVazio");
        assert_eq!(
            app.world().get::<AccessibleLabel>(label).unwrap().0,
            "Slot 1: vazio"
        );
    }
}
