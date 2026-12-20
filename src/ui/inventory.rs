use bevy::{
    input_focus::{
        AutoFocus, InputFocus, InputFocusVisible,
        tab_navigation::{TabGroup, TabIndex},
    },
    picking::hover::Hovered,
    prelude::*,
    ui_widgets::{Activate, Button},
};

use crate::{
    gameplay::{
        factory::{
            inventory::Inventory,
            items::catalog,
            logistics::transfer::TransferStack,
            storage::chest::{OpenChest, StorageChest},
        },
        player::LocalPlayer,
    },
    screens::{InGameOverlay, Screen, palette},
};

pub(super) struct InventoryUiPlugin;

impl Plugin for InventoryUiPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, toggle_inventory.run_if(in_state(Screen::InGame)))
            .add_systems(OnEnter(InGameOverlay::Inventory), spawn_inventory)
            .add_systems(
                OnEnter(InGameOverlay::ChestInventory),
                spawn_chest_inventory,
            )
            .add_systems(
                Update,
                (sync_inventory, update_slot_style)
                    .run_if(in_state(Screen::InGame))
                    .run_if(|overlay: Res<State<InGameOverlay>>| {
                        matches!(
                            overlay.get(),
                            InGameOverlay::Inventory | InGameOverlay::ChestInventory
                        )
                    }),
            )
            .add_observer(transfer_slot);
    }
}

#[derive(Component, Clone, Copy)]
struct InventorySlot {
    inventory: Entity,
    transfer_to: Option<Entity>,
    index: usize,
}

#[derive(Component)]
struct InventorySlotText {
    inventory: Entity,
    index: usize,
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
    let close = gamepads
        .iter()
        .any(|gamepad| gamepad.just_pressed(GamepadButton::East));

    match overlay.get() {
        InGameOverlay::Playing if open => next_overlay.set(InGameOverlay::Inventory),
        InGameOverlay::Inventory if open || close => {
            next_overlay.set(InGameOverlay::Playing);
        }
        InGameOverlay::Playing
        | InGameOverlay::Inventory
        | InGameOverlay::ChestInventory
        | InGameOverlay::Settings => {}
    }
}

fn spawn_inventory(
    mut commands: Commands,
    assets: Res<AssetServer>,
    players: Query<(Entity, &Inventory), With<LocalPlayer>>,
) {
    let Some((player, inventory)) = players.iter().next() else {
        return;
    };
    let font: Handle<Font> = assets.load("fonts/DejaVuSans.ttf");
    let title_font: Handle<Font> = assets.load("fonts/DejaVuSerif.ttf");
    commands
        .spawn((
            TabGroup::default(),
            Node {
                width: percent(100),
                height: percent(100),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                ..default()
            },
            BackgroundColor(palette::BASE.with_alpha(0.84)),
            DespawnOnExit(InGameOverlay::Inventory),
        ))
        .with_children(|overlay| {
            overlay
                .spawn((
                    Node {
                        width: px(460),
                        max_width: percent(92),
                        flex_direction: FlexDirection::Column,
                        align_items: AlignItems::Center,
                        row_gap: px(18),
                        padding: UiRect::all(px(24)),
                        border_radius: BorderRadius::all(px(12)),
                        ..default()
                    },
                    BackgroundColor(palette::SURFACE),
                ))
                .with_children(|panel| {
                    panel.spawn((
                        Text::new("Inventário"),
                        TextFont {
                            font: title_font.into(),
                            font_size: FontSize::Px(32.0),
                            ..default()
                        },
                        TextColor(palette::TEXT),
                    ));
                    spawn_slot_grid(
                        panel,
                        player,
                        None,
                        inventory.slot_count(),
                        3,
                        0,
                        124.0,
                        92.0,
                        &font,
                    );
                    panel.spawn((
                        Text::new("I / Y fecha · Setas / D-pad navegam"),
                        TextFont {
                            font: font.into(),
                            font_size: FontSize::Px(14.0),
                            ..default()
                        },
                        TextColor(palette::TEXT),
                    ));
                });
        });
}

fn spawn_chest_inventory(
    mut commands: Commands,
    assets: Res<AssetServer>,
    open_chest: Res<OpenChest>,
    players: Query<(Entity, &Inventory), With<LocalPlayer>>,
    chests: Query<&Inventory, With<StorageChest>>,
) {
    let Some(chest) = open_chest.0 else {
        return;
    };
    let Some((player, player_inventory)) = players.iter().next() else {
        return;
    };
    let Ok(chest_inventory) = chests.get(chest) else {
        return;
    };
    let font: Handle<Font> = assets.load("fonts/DejaVuSans.ttf");
    let title_font: Handle<Font> = assets.load("fonts/DejaVuSerif.ttf");

    commands
        .spawn((
            TabGroup::default(),
            Node {
                width: percent(100),
                height: percent(100),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                row_gap: px(18),
                ..default()
            },
            BackgroundColor(palette::BASE.with_alpha(0.84)),
            DespawnOnExit(InGameOverlay::ChestInventory),
        ))
        .with_children(|overlay| {
            overlay.spawn((
                Text::new("Armazenamento"),
                TextFont {
                    font: title_font.into(),
                    font_size: FontSize::Px(32.0),
                    ..default()
                },
                TextColor(palette::TEXT),
            ));
            overlay
                .spawn(Node {
                    flex_direction: FlexDirection::Row,
                    align_items: AlignItems::Start,
                    column_gap: px(20),
                    ..default()
                })
                .with_children(|panels| {
                    panels
                        .spawn((
                            Node {
                                width: px(300),
                                flex_direction: FlexDirection::Column,
                                align_items: AlignItems::Center,
                                row_gap: px(12),
                                padding: UiRect::all(px(14)),
                                border_radius: BorderRadius::all(px(10)),
                                ..default()
                            },
                            BackgroundColor(palette::SURFACE),
                        ))
                        .with_children(|panel| {
                            panel.spawn((
                                Text::new("Jogador · 9 slots"),
                                TextFont {
                                    font: font.clone().into(),
                                    font_size: FontSize::Px(20.0),
                                    ..default()
                                },
                                TextColor(palette::TEXT),
                            ));
                            spawn_slot_grid(
                                panel,
                                player,
                                Some(chest),
                                player_inventory.slot_count(),
                                3,
                                0,
                                82.0,
                                74.0,
                                &font,
                            );
                        });
                    panels
                        .spawn((
                            Node {
                                width: px(740),
                                flex_direction: FlexDirection::Column,
                                align_items: AlignItems::Center,
                                row_gap: px(12),
                                padding: UiRect::all(px(14)),
                                border_radius: BorderRadius::all(px(10)),
                                ..default()
                            },
                            BackgroundColor(palette::SURFACE),
                        ))
                        .with_children(|panel| {
                            panel.spawn((
                                Text::new("Baú · 27 slots"),
                                TextFont {
                                    font: font.clone().into(),
                                    font_size: FontSize::Px(20.0),
                                    ..default()
                                },
                                TextColor(palette::TEXT),
                            ));
                            spawn_slot_grid(
                                panel,
                                chest,
                                Some(player),
                                chest_inventory.slot_count(),
                                9,
                                player_inventory.slot_count(),
                                70.0,
                                74.0,
                                &font,
                            );
                        });
                });
            overlay.spawn((
                Text::new("F / X fecha o baú · Clique ou Enter / A transfere a pilha · B fecha · Setas / D-pad navegam"),
                TextFont {
                    font: font.into(),
                    font_size: FontSize::Px(14.0),
                    ..default()
                },
                TextColor(palette::TEXT),
            ));
        });
}

fn spawn_slot_grid(
    parent: &mut ChildSpawnerCommands<'_>,
    inventory: Entity,
    transfer_to: Option<Entity>,
    slot_count: usize,
    columns: usize,
    tab_offset: usize,
    slot_width: f32,
    slot_height: f32,
    font: &Handle<Font>,
) {
    let rows = slot_count.div_ceil(columns);
    parent
        .spawn(Node {
            flex_direction: FlexDirection::Column,
            row_gap: px(6),
            ..default()
        })
        .with_children(|grid| {
            for row_index in 0..rows {
                let first_slot = row_index * columns;
                let end_slot = (first_slot + columns).min(slot_count);
                grid.spawn(Node {
                    flex_direction: FlexDirection::Row,
                    column_gap: px(6),
                    ..default()
                })
                .with_children(|row| {
                    for index in first_slot..end_slot {
                        let mut slot = row.spawn(slot_bundle(
                            inventory,
                            transfer_to,
                            index,
                            (tab_offset + index) as i32,
                            slot_width,
                            slot_height,
                            font,
                        ));
                        if tab_offset + index == 0 {
                            slot.insert(AutoFocus);
                        }
                    }
                });
            }
        });
}

fn slot_bundle(
    inventory: Entity,
    transfer_to: Option<Entity>,
    index: usize,
    tab_index: i32,
    width: f32,
    height: f32,
    font: &Handle<Font>,
) -> impl Bundle {
    (
        Button,
        AccessibleLabel::new(format!("Slot {}", index + 1)),
        Hovered::default(),
        InventorySlot {
            inventory,
            transfer_to,
            index,
        },
        TabIndex(tab_index),
        Node {
            width: px(width),
            height: px(height),
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            border_radius: BorderRadius::all(px(8)),
            ..default()
        },
        BackgroundColor(palette::BASE),
        Outline {
            color: palette::PINE,
            width: px(0),
            offset: px(2),
        },
        children![(
            Text::new(""),
            InventorySlotText { inventory, index },
            TextFont {
                font: font.clone().into(),
                font_size: FontSize::Px(16.0),
                ..default()
            },
            TextColor(palette::TEXT),
            Node {
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                ..default()
            },
        )],
    )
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
