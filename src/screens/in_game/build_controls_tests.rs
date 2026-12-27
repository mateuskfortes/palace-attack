use super::*;
use bevy::{
    input::mouse::{MouseScrollUnit, MouseWheel},
    window::PrimaryWindow,
};

use crate::gameplay::{
    building::{BuildKind, PlaceBuilding, RemoveBuilding},
    player::BuildToolState,
    world::{
        grid::{GridPose, GridTurn},
        terrain_edit::{EditTerrain, TerrainDirection},
    },
};

#[derive(Resource, Default)]
struct Requests {
    placed: Option<(Entity, crate::gameplay::building::BuildKind, u8)>,
    removed: Option<Entity>,
    terrain: Option<(Entity, TerrainDirection)>,
}

fn app_with_hotkeys() -> (App, Entity) {
    let mut app = App::new();
    app.add_plugins((
        bevy::state::app::StatesPlugin,
        crate::controls::ControlsPlugin,
    ))
    .init_state::<Screen>()
    .init_state::<InGameOverlay>()
    .init_resource::<ButtonInput<KeyCode>>()
    .add_message::<MouseWheel>()
    .add_observer(select_tool)
    .add_observer(|event: On<PlaceBuilding>, mut requests: ResMut<Requests>| {
        requests.placed = Some((event.builder, event.kind, event.quarter_turns));
    })
    .add_observer(
        |event: On<RemoveBuilding>, mut requests: ResMut<Requests>| {
            requests.removed = Some(event.builder);
        },
    )
    .add_observer(|event: On<EditTerrain>, mut requests: ResMut<Requests>| {
        requests.terrain = Some((event.player, event.direction));
    })
    .init_resource::<Requests>();
    build::plugin(&mut app);
    demolish::plugin(&mut app);
    terrain::plugin(&mut app);
    app.add_systems(Update, tool_hotkeys);
    let player = app
        .world_mut()
        .spawn((
            Toolbelt::default(),
            BuildToolState::default(),
            TerrainDirection::default(),
            LocalInput::default(),
        ))
        .id();
    app.insert_resource(LocalSession {
        player,
        camera: player,
    });
    (app, player)
}

#[test]
fn keyboard_hotkeys_select_rotate_and_use_the_active_tool() {
    let (mut app, player) = app_with_hotkeys();
    app.world_mut()
        .resource_mut::<ButtonInput<KeyCode>>()
        .press(KeyCode::KeyR);
    app.update();
    build::show_test_preview(
        app.world_mut(),
        BuildKind::Conveyor,
        GridPose {
            start: UVec3::ONE,
            turn: GridTurn::Clockwise90,
        },
    );
    let mut keys = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
    keys.reset_all();
    keys.press(KeyCode::KeyC);
    app.update();
    app.world_mut().flush();
    assert!(
        app.world().resource::<Requests>().placed
            == Some((player, crate::gameplay::building::BuildKind::Conveyor, 1))
    );

    app.world_mut()
        .resource_mut::<ButtonInput<KeyCode>>()
        .reset_all();
    app.world_mut()
        .resource_mut::<ButtonInput<KeyCode>>()
        .press(KeyCode::KeyE);
    app.update();
    app.world_mut().flush();
    assert_eq!(app.world().resource::<Requests>().removed, Some(player));
}

#[test]
fn vertical_wheel_cycles_the_build_piece() {
    let (mut app, _) = app_with_hotkeys();
    let window = app.world_mut().spawn_empty().id();
    app.world_mut().write_message(MouseWheel {
        unit: MouseScrollUnit::Line,
        x: 0.0,
        y: 1.0,
        window,
        phase: bevy::input::touch::TouchPhase::Moved,
    });
    app.update();
    let player = app.world().resource::<LocalSession>().player;
    assert!(
        app.world().get::<BuildToolState>(player).unwrap().kind
            == crate::gameplay::building::BuildKind::Chest
    );
}

#[test]
fn keyboard_selects_terrain_then_adjusts_and_applies_in_the_same_frame() {
    let (mut app, player) = app_with_hotkeys();
    for key in [KeyCode::KeyT, KeyCode::KeyR, KeyCode::KeyC] {
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .press(key);
    }
    app.update();
    let requests = app.world().resource::<Requests>();
    assert!(matches!(requests.terrain, Some((id, TerrainDirection::Raise)) if id == player));
    assert!(requests.placed.is_none());
    assert!(requests.removed.is_none());
}

#[test]
fn mouse_right_action_demolishes_while_build_tool_is_active() {
    let (mut app, player) = app_with_hotkeys();
    app.world_mut()
        .get_mut::<LocalInput>(player)
        .unwrap()
        .demolish_tool = true;

    app.update();
    app.world_mut().flush();

    assert_eq!(app.world().resource::<Requests>().removed, Some(player));
    assert!(app.world().resource::<Requests>().placed.is_none());
}

#[test]
fn empty_hand_tool_has_no_build_or_demolition_action() {
    let (mut app, player) = app_with_hotkeys();
    let mut keys = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
    keys.press(KeyCode::KeyV);
    keys.press(KeyCode::KeyC);
    keys.press(KeyCode::KeyE);

    app.update();
    app.world_mut().flush();

    assert_eq!(
        app.world().get::<Toolbelt>(player).unwrap().active,
        crate::gameplay::player::ToolId::EmptyHand
    );
    let requests = app.world().resource::<Requests>();
    assert!(requests.placed.is_none());
    assert!(requests.removed.is_none());
}

#[test]
fn xbox_cycles_to_terrain_and_uses_the_selected_direction_once() {
    let (mut app, player) = app_with_hotkeys();
    app.world_mut().spawn((
        Window {
            focused: true,
            ..default()
        },
        PrimaryWindow,
    ));
    let mut gamepad = Gamepad::default();
    for button in [
        GamepadButton::LeftTrigger,
        GamepadButton::East,
        GamepadButton::LeftTrigger2,
    ] {
        gamepad.digital_mut().press(button);
    }
    let pad = app.world_mut().spawn(gamepad).id();
    app.update();
    let requests = app.world().resource::<Requests>();
    assert!(matches!(requests.terrain, Some((id, TerrainDirection::Raise)) if id == player));

    app.world_mut().resource_mut::<Requests>().terrain = None;
    app.world_mut()
        .get_mut::<Gamepad>(pad)
        .unwrap()
        .digital_mut()
        .clear();
    app.update();
    assert!(app.world().resource::<Requests>().terrain.is_none());
}
