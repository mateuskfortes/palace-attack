use bevy::{
    asset::AssetPlugin,
    ecs::system::RunSystemOnce,
    input_focus::{InputFocus, InputFocusPlugin},
    prelude::*,
    state::app::StatesPlugin,
    window::{CursorGrabMode, CursorOptions, PrimaryWindow},
};

use crate::{
    controls::{ControlsPlugin, capture_cursor},
    gameplay::{
        building::BuildKind,
        factory::{
            self,
            inventory::Inventory,
            items::ItemId,
            logistics::transfer::TransferStack,
            storage::chest::{ChestInteraction, OpenChest, SLOT_COUNT, StorageChest},
        },
        player::{LocalSession, LookSensitivity, PlayerAim},
        world::grid::{Footprint, GRID_WIDTH, GridPose, GridTurn, WorldGrid},
    },
    ui::UiPlugin,
};

use super::{InGameOverlay, Screen, controller_navigation, in_game_overlay, settings};

fn game_with_chest() -> (App, Entity, Entity) {
    let mut app = App::new();
    app.add_plugins((
        MinimalPlugins,
        StatesPlugin,
        AssetPlugin::default(),
        InputFocusPlugin,
        ControlsPlugin,
    ))
    .init_asset::<Font>()
    .init_resource::<ButtonInput<KeyCode>>()
    .init_resource::<LookSensitivity>()
    .init_resource::<WorldGrid>()
    .insert_state(Screen::InGame)
    .init_state::<InGameOverlay>()
    .add_plugins((
        controller_navigation::ControllerNavigationPlugin,
        in_game_overlay::InGameOverlayPlugin,
        settings::SettingsPlugin,
        factory::plugin,
        UiPlugin,
    ));

    let world = app.world_mut();
    world.spawn((
        PrimaryWindow,
        Window {
            focused: true,
            ..default()
        },
        CursorOptions::default(),
    ));
    world.run_system_once(capture_cursor).unwrap();
    let mut inventory = Inventory::default();
    inventory.add(ItemId::Wood, 10);
    let player = world
        .spawn((inventory, Transform::default(), PlayerAim::default()))
        .id();
    let camera = world
        .spawn((Transform::from_xyz(0.0, 1.65, 0.0), ChildOf(player)))
        .id();
    world.insert_resource(LocalSession { player, camera });
    let chest = place_chest(world);
    app.update();
    (app, player, chest)
}

fn place_chest(world: &mut World) -> Entity {
    let center = (GRID_WIDTH / 2.0) as u32;
    world
        .run_system_once(move |mut commands: Commands, mut grid: ResMut<WorldGrid>| {
            grid.place(
                &mut commands,
                &Footprint::rectangle(UVec3::splat(2)).unwrap(),
                GridPose {
                    start: UVec3::new(center, 0, center - 3),
                    turn: GridTurn::Zero,
                },
                BuildKind::Chest,
                (StorageChest, Inventory::with_slots(SLOT_COUNT)),
            )
            .unwrap()
        })
        .unwrap()
}

fn press(app: &mut App, buttons: &[GamepadButton]) {
    let mut pad = Gamepad::default();
    for &button in buttons {
        pad.digital_mut().press(button);
    }
    let entity = app.world_mut().spawn(pad).id();
    app.update();
    app.world_mut().despawn(entity);
    app.update();
}

fn assert_overlay(app: &mut App, expected: InGameOverlay) {
    assert_eq!(
        *app.world().resource::<State<InGameOverlay>>().get(),
        expected
    );
    assert_eq!(
        app.world().resource::<Time<Virtual>>().is_paused(),
        expected != InGameOverlay::Playing
    );
    let world = app.world_mut();
    let cursor = world
        .query_filtered::<&CursorOptions, With<PrimaryWindow>>()
        .single(world)
        .unwrap();
    let playing = expected == InGameOverlay::Playing;
    assert_eq!(cursor.visible, !playing);
    assert_eq!(
        cursor.grab_mode,
        if playing {
            CursorGrabMode::Locked
        } else {
            CursorGrabMode::None
        }
    );
}

#[test]
fn chest_commands_work_without_input_or_screens() {
    let mut app = App::new();
    app.init_resource::<WorldGrid>()
        .add_plugins(factory::plugin);
    let world = app.world_mut();
    let chest = place_chest(world);
    let first = world
        .spawn((Transform::default(), PlayerAim::default()))
        .id();
    let second = world
        .spawn((Transform::from_xyz(0.0, 0.0, 3.0), PlayerAim::default()))
        .id();

    world.trigger(ChestInteraction::Open { player: first });
    world.trigger(ChestInteraction::Open { player: second });
    world.flush();
    assert_eq!(world.get::<OpenChest>(first).unwrap().0, chest);
    assert!(world.get::<OpenChest>(second).is_none());

    world.get_mut::<Transform>(second).unwrap().translation.z = 0.0;
    world.trigger(ChestInteraction::Open { player: second });
    world.trigger(ChestInteraction::Close { player: first });
    world.flush();
    assert!(world.get::<OpenChest>(first).is_none());
    assert_eq!(world.get::<OpenChest>(second).unwrap().0, chest);
}

#[test]
fn keyboard_opens_the_chest_and_x_closes_it() {
    let (mut app, player, _) = game_with_chest();
    app.world_mut()
        .resource_mut::<ButtonInput<KeyCode>>()
        .press(KeyCode::KeyF);
    app.update();
    app.world_mut()
        .resource_mut::<ButtonInput<KeyCode>>()
        .reset(KeyCode::KeyF);
    app.update();
    assert_overlay(&mut app, InGameOverlay::ChestInventory);

    press(&mut app, &[GamepadButton::West]);
    assert_overlay(&mut app, InGameOverlay::Playing);
    assert!(app.world().get::<OpenChest>(player).is_none());
}

#[test]
fn active_gamepad_requires_focus_and_stays_selected_until_disconnected() {
    let (mut app, _, _) = game_with_chest();
    let active = app.world_mut().spawn(Gamepad::default()).id();
    app.update();
    let standby = app.world_mut().spawn(Gamepad::default()).id();

    let press = |app: &mut App, entity, button| {
        let mut gamepad = app.world_mut().get_mut::<Gamepad>(entity).unwrap();
        gamepad.digital_mut().reset_all();
        gamepad.digital_mut().press(button);
        app.update();
        app.world_mut()
            .get_mut::<Gamepad>(entity)
            .unwrap()
            .digital_mut()
            .reset_all();
        app.update();
    };

    let set_focus = |app: &mut App, focused| {
        let world = app.world_mut();
        world
            .query_filtered::<&mut Window, With<PrimaryWindow>>()
            .single_mut(world)
            .unwrap()
            .focused = focused;
    };
    set_focus(&mut app, false);
    press(&mut app, active, GamepadButton::Start);
    assert_overlay(&mut app, InGameOverlay::Playing);

    set_focus(&mut app, true);
    press(&mut app, standby, GamepadButton::North);
    assert_overlay(&mut app, InGameOverlay::Playing);
    press(&mut app, active, GamepadButton::Start);
    assert_overlay(&mut app, InGameOverlay::Settings);

    let focus = app.world().resource::<InputFocus>().get();
    press(&mut app, standby, GamepadButton::RightTrigger);
    press(&mut app, standby, GamepadButton::East);
    assert_eq!(app.world().resource::<InputFocus>().get(), focus);
    assert_overlay(&mut app, InGameOverlay::Settings);

    app.world_mut().entity_mut(active).remove::<Gamepad>();
    press(&mut app, standby, GamepadButton::RightTrigger);
    assert_ne!(app.world().resource::<InputFocus>().get(), focus);
    press(&mut app, standby, GamepadButton::East);
    assert_overlay(&mut app, InGameOverlay::Playing);
}

#[test]
fn settings_takes_priority_over_inventory_and_chest_in_the_same_frame() {
    let (mut app, player, _) = game_with_chest();
    let mut keys = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
    for key in [KeyCode::KeyI, KeyCode::Escape, KeyCode::KeyF] {
        keys.press(key);
    }
    app.update();
    app.world_mut()
        .resource_mut::<ButtonInput<KeyCode>>()
        .reset_all();
    app.update();
    assert_overlay(&mut app, InGameOverlay::Settings);
    assert!(app.world().get::<OpenChest>(player).is_none());

    app.world_mut().write_message(in_game_overlay::ResumeGame);
    app.update();
    app.update();
    assert_overlay(&mut app, InGameOverlay::Playing);
}

#[test]
fn xbox_back_closes_each_open_overlay() {
    let (mut app, player, _) = game_with_chest();
    press(&mut app, &[GamepadButton::East]);
    assert_overlay(&mut app, InGameOverlay::Playing);

    for (button, overlay) in [
        (GamepadButton::North, InGameOverlay::Inventory),
        (GamepadButton::West, InGameOverlay::ChestInventory),
        (GamepadButton::Start, InGameOverlay::Settings),
    ] {
        press(&mut app, &[button]);
        assert_overlay(&mut app, overlay);
        press(&mut app, &[GamepadButton::East]);
        assert_overlay(&mut app, InGameOverlay::Playing);
        assert!(app.world().get::<OpenChest>(player).is_none());
    }
}

#[test]
fn xbox_navigates_and_transfers_wood_in_both_directions() {
    let (mut app, player, chest) = game_with_chest();
    press(&mut app, &[GamepadButton::West]);
    assert_overlay(&mut app, InGameOverlay::ChestInventory);
    let first_slot = app.world().resource::<InputFocus>().get().unwrap();
    press(&mut app, &[GamepadButton::South]);
    assert_eq!(app.world().get::<Inventory>(player).unwrap().slot(0), None);
    assert_eq!(
        app.world()
            .get::<Inventory>(chest)
            .unwrap()
            .slot(0)
            .unwrap()
            .amount(),
        10
    );

    press(&mut app, &[GamepadButton::DPadRight]);
    press(&mut app, &[GamepadButton::DPadRight]);
    press(&mut app, &[GamepadButton::DPadRight, GamepadButton::South]);
    assert_ne!(app.world().resource::<InputFocus>().get(), Some(first_slot));
    assert_eq!(app.world().get::<Inventory>(chest).unwrap().slot(0), None);
    assert_eq!(
        app.world()
            .get::<Inventory>(player)
            .unwrap()
            .slot(0)
            .unwrap()
            .amount(),
        10
    );
    press(&mut app, &[GamepadButton::East]);
    assert_overlay(&mut app, InGameOverlay::Playing);
}

#[test]
fn transfer_requires_the_players_open_chest_in_reach() {
    let (mut app, player, chest) = game_with_chest();
    let other_chest = app
        .world_mut()
        .spawn((StorageChest, Inventory::with_slots(SLOT_COUNT)))
        .id();
    let other_player = app
        .world_mut()
        .spawn((
            PlayerAim::default(),
            Transform::default(),
            Inventory::default(),
        ))
        .id();
    let rejected = |app: &mut App, requester, target| {
        let world = app.world_mut();
        world.trigger(TransferStack {
            player: requester,
            source: player,
            destination: target,
            slot: 0,
        });
        assert_eq!(
            world
                .get::<Inventory>(player)
                .unwrap()
                .slot(0)
                .unwrap()
                .amount(),
            10
        );
        assert!(world.get::<Inventory>(target).unwrap().is_empty());
    };

    rejected(&mut app, player, chest);
    press(&mut app, &[GamepadButton::West]);
    assert_overlay(&mut app, InGameOverlay::ChestInventory);
    rejected(&mut app, other_player, chest);
    rejected(&mut app, player, other_chest);

    app.world_mut()
        .get_mut::<Transform>(player)
        .unwrap()
        .translation
        .z = 3.0;
    rejected(&mut app, player, chest);
    app.world_mut()
        .get_mut::<Transform>(player)
        .unwrap()
        .translation
        .z = 0.0;
    press(&mut app, &[GamepadButton::East]);
    assert_overlay(&mut app, InGameOverlay::Playing);
    rejected(&mut app, player, chest);
}

#[test]
fn xbox_changes_tabs_and_navigates_to_the_next_setting() {
    let (mut app, _, _) = game_with_chest();
    press(&mut app, &[GamepadButton::Start]);
    let first_setting = app.world().resource::<InputFocus>().get().unwrap();

    press(&mut app, &[GamepadButton::RightTrigger]);
    assert_ne!(
        app.world().resource::<InputFocus>().get(),
        Some(first_setting)
    );
    press(&mut app, &[GamepadButton::LeftTrigger]);
    assert_eq!(
        app.world().resource::<InputFocus>().get(),
        Some(first_setting)
    );

    press(&mut app, &[GamepadButton::DPadDown]);
    press(&mut app, &[GamepadButton::DPadRight]);
    let sensitivity = app.world().resource::<LookSensitivity>();
    assert_eq!(sensitivity.mouse, 1.0);
    assert!(sensitivity.gamepad > 1.0);

    press(&mut app, &[GamepadButton::East]);
    assert_overlay(&mut app, InGameOverlay::Playing);
}
