use bevy::{
    asset::AssetPlugin,
    ecs::system::RunSystemOnce,
    input_focus::{InputFocus, InputFocusPlugin},
    prelude::*,
    state::app::StatesPlugin,
};

use crate::{
    gameplay::{
        factory::{
            self,
            inventory::Inventory,
            items::ItemId,
            storage::chest::{OpenChest, SLOT_COUNT, StorageChest},
        },
        player::{LocalSession, LookSensitivity},
        world::grid::{Footprint, GRID_WIDTH, GridPose, GridTurn, WorldGrid},
    },
    ui::UiPlugin,
};

use super::{InGameOverlay, Screen, controller_navigation, pause_menu, settings};

fn game_with_chest() -> (App, Entity, Entity) {
    let mut app = App::new();
    app.add_plugins((
        MinimalPlugins,
        StatesPlugin,
        AssetPlugin::default(),
        InputFocusPlugin,
    ))
    .init_asset::<Font>()
    .init_resource::<ButtonInput<KeyCode>>()
    .init_resource::<LookSensitivity>()
    .init_resource::<WorldGrid>()
    .insert_state(Screen::InGame)
    .init_state::<InGameOverlay>()
    .add_plugins((
        controller_navigation::ControllerNavigationPlugin,
        pause_menu::PauseMenuPlugin,
        settings::SettingsPlugin,
        factory::plugin,
        UiPlugin,
    ));

    let world = app.world_mut();
    let mut inventory = Inventory::default();
    inventory.add(ItemId::Wood, 10);
    let player = world.spawn((inventory, Transform::default())).id();
    let camera = world
        .spawn((Transform::from_xyz(0.0, 1.65, 0.0), ChildOf(player)))
        .id();
    world.insert_resource(LocalSession { player, camera });
    let center = (GRID_WIDTH / 2.0) as u32;
    let chest = world
        .run_system_once(move |mut commands: Commands, mut grid: ResMut<WorldGrid>| {
            grid.place(
                &mut commands,
                &Footprint::rectangle(UVec2::splat(2)).unwrap(),
                GridPose {
                    start: UVec2::new(center, center - 3),
                    turn: GridTurn::Zero,
                    height: 0.0,
                    local_rotation: Quat::IDENTITY,
                },
                (StorageChest, Inventory::with_slots(SLOT_COUNT)),
            )
            .unwrap()
        })
        .unwrap();
    app.update();
    (app, player, chest)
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

fn assert_overlay(app: &App, expected: InGameOverlay) {
    assert_eq!(
        *app.world().resource::<State<InGameOverlay>>().get(),
        expected
    );
    assert_eq!(
        app.world().resource::<Time<Virtual>>().is_paused(),
        expected != InGameOverlay::Playing
    );
}

#[test]
fn xbox_back_closes_each_open_overlay() {
    let (mut app, _, _) = game_with_chest();
    press(&mut app, &[GamepadButton::East]);
    assert_overlay(&app, InGameOverlay::Playing);

    for (button, overlay) in [
        (GamepadButton::North, InGameOverlay::Inventory),
        (GamepadButton::West, InGameOverlay::ChestInventory),
        (GamepadButton::Start, InGameOverlay::Settings),
    ] {
        press(&mut app, &[button]);
        assert_overlay(&app, overlay);
        press(&mut app, &[GamepadButton::East]);
        assert_overlay(&app, InGameOverlay::Playing);
        assert!(app.world().resource::<OpenChest>().0.is_none());
    }
}

#[test]
fn xbox_navigates_and_transfers_wood_in_both_directions() {
    let (mut app, player, chest) = game_with_chest();
    press(&mut app, &[GamepadButton::West]);
    assert_overlay(&app, InGameOverlay::ChestInventory);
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
    assert_overlay(&app, InGameOverlay::Playing);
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
    assert_overlay(&app, InGameOverlay::Playing);
}
