use bevy::{
    prelude::*,
    window::{CursorGrabMode, CursorOptions, PrimaryWindow},
};

use super::{InGameOverlay, Screen};

pub(super) struct PauseMenuPlugin;

impl Plugin for PauseMenuPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, handle_overlay_back.run_if(in_state(Screen::InGame)))
            .add_systems(
                OnEnter(InGameOverlay::Settings),
                (release_cursor, pause_game),
            )
            .add_systems(
                OnExit(InGameOverlay::Settings),
                (capture_cursor, resume_game),
            )
            .add_systems(
                OnEnter(InGameOverlay::Inventory),
                (release_cursor, pause_game),
            )
            .add_systems(
                OnExit(InGameOverlay::Inventory),
                (capture_cursor, resume_game),
            )
            .add_systems(
                OnEnter(InGameOverlay::ChestInventory),
                (release_cursor, pause_game),
            )
            .add_systems(
                OnExit(InGameOverlay::ChestInventory),
                (capture_cursor, resume_game),
            );
    }
}

fn handle_overlay_back(
    keyboard: Res<ButtonInput<KeyCode>>,
    gamepads: Query<&Gamepad>,
    overlay: Res<State<InGameOverlay>>,
    mut next_overlay: ResMut<NextState<InGameOverlay>>,
) {
    let toggle = keyboard.just_pressed(KeyCode::Escape)
        || gamepads
            .iter()
            .any(|gamepad| gamepad.just_pressed(GamepadButton::Start));
    let back = gamepads
        .iter()
        .any(|gamepad| gamepad.just_pressed(GamepadButton::East));

    match overlay.get() {
        InGameOverlay::Playing if toggle => next_overlay.set(InGameOverlay::Settings),
        InGameOverlay::Inventory | InGameOverlay::ChestInventory if back => {
            next_overlay.set(InGameOverlay::Playing);
        }
        InGameOverlay::Settings if toggle || back => next_overlay.set(InGameOverlay::Playing),
        InGameOverlay::Inventory | InGameOverlay::ChestInventory if toggle => {
            next_overlay.set(InGameOverlay::Settings);
        }
        _ => {}
    }
}

fn release_cursor(mut windows: Query<&mut CursorOptions, With<PrimaryWindow>>) {
    if let Some(mut cursor) = windows.iter_mut().next() {
        cursor.grab_mode = CursorGrabMode::None;
        cursor.visible = true;
    }
}

fn capture_cursor(mut windows: Query<&mut CursorOptions, With<PrimaryWindow>>) {
    if let Some(mut cursor) = windows.iter_mut().next() {
        cursor.grab_mode = CursorGrabMode::Locked;
        cursor.visible = false;
    }
}

fn pause_game(mut time: ResMut<Time<Virtual>>) {
    time.pause();
}

fn resume_game(mut time: ResMut<Time<Virtual>>) {
    time.unpause();
}
