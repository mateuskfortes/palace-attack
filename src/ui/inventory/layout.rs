use bevy::{
    input_focus::{
        AutoFocus,
        tab_navigation::{TabGroup, TabIndex},
    },
    picking::hover::Hovered,
    prelude::*,
    ui_widgets::Button,
};

use crate::{
    gameplay::{
        factory::{
            inventory::Inventory,
            storage::chest::{OpenChest, StorageChest},
        },
        player::LocalSession,
    },
    screens::{InGameOverlay, palette},
};

use super::{InventorySlot, InventorySlotText};

pub(super) fn spawn_inventory(
    mut commands: Commands,
    assets: Res<AssetServer>,
    local: Res<LocalSession>,
    inventories: Query<&Inventory>,
) {
    let player = local.player;
    let Ok(inventory) = inventories.get(player) else {
        return;
    };
    let font: Handle<Font> = assets.load("fonts/DejaVuSans.ttf");
    let title_font: Handle<Font> = assets.load("fonts/DejaVuSerif.ttf");
    commands
        .spawn((
            TabGroup::default(),
            UiTargetCamera(local.camera),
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

pub(super) fn spawn_chest_inventory(
    mut commands: Commands,
    assets: Res<AssetServer>,
    open_chest: Res<OpenChest>,
    local: Res<LocalSession>,
    inventories: Query<&Inventory>,
    chests: Query<&Inventory, With<StorageChest>>,
) {
    let Some(access) = open_chest.0.filter(|access| access.player == local.player) else {
        return;
    };
    let (player, chest) = (access.player, access.chest);
    let Ok(player_inventory) = inventories.get(player) else {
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
            UiTargetCamera(local.camera),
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
                                Text::new(format!("Jogador · {} slots", player_inventory.slot_count())),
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
                                Text::new(format!("Baú · {} slots", chest_inventory.slot_count())),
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
                            InventorySlot {
                                inventory,
                                transfer_to,
                                index,
                                columns,
                            },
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
    slot: InventorySlot,
    tab_index: i32,
    width: f32,
    height: f32,
    font: &Handle<Font>,
) -> impl Bundle {
    (
        Button,
        AccessibleLabel::new(format!("Slot {}", slot.index + 1)),
        Hovered::default(),
        slot,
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
            InventorySlotText {
                inventory: slot.inventory,
                index: slot.index
            },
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
