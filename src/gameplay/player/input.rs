use bevy::{
    input::mouse::AccumulatedMouseMotion,
    prelude::*,
    window::{CursorGrabMode, CursorOptions, PrimaryWindow},
};

use crate::controls::{ActiveGamepad, set_cursor_captured};

use super::{LocalSession, LookSensitivity};

const MOUSE_SENSITIVITY: f32 = 0.0025;
const STICK_LOOK_SPEED: f32 = 2.4;
const STICK_DEADZONE: f32 = 0.18;

#[derive(Component, Default)]
pub(crate) struct LocalInput {
    pub(super) movement: Vec2,
    pub(super) look: Vec2,
    pub(super) jump: bool,
    pub(crate) use_tool: bool,
    pub(crate) demolish_tool: bool,
}

fn apply_deadzone(value: Vec2) -> Vec2 {
    let magnitude = value.length();
    if magnitude <= STICK_DEADZONE {
        Vec2::ZERO
    } else {
        value.normalize() * ((magnitude - STICK_DEADZONE) / (1.0 - STICK_DEADZONE))
    }
}

fn gamepad_movement(left_stick: Vec2) -> Vec2 {
    apply_deadzone(left_stick)
}

fn gamepad_look(right_stick: Vec2) -> Vec2 {
    apply_deadzone(Vec2::new(right_stick.x, -right_stick.y))
}

#[expect(
    clippy::too_many_arguments,
    reason = "Keep input devices, window focus and player state explicit at the system boundary"
)]
pub(super) fn read_controls(
    keyboard: Res<ButtonInput<KeyCode>>,
    mouse: Res<ButtonInput<MouseButton>>,
    mouse_motion: Res<AccumulatedMouseMotion>,
    time: Res<Time>,
    gamepad: ActiveGamepad,
    window: Single<(&Window, &mut CursorOptions), With<PrimaryWindow>>,
    local: Res<LocalSession>,
    mut players: Query<&mut LocalInput>,
    sensitivity: Res<LookSensitivity>,
) {
    let (window, cursor) = window.into_inner();
    let was_captured = cursor.grab_mode != CursorGrabMode::None;
    let captured = window.focused
        && !keyboard.just_pressed(KeyCode::Escape)
        && (was_captured || mouse.just_pressed(MouseButton::Left));

    set_cursor_captured(cursor, captured);

    let accepts_keyboard = was_captured && captured;
    let axis = |positive, negative| {
        f32::from(keyboard.pressed(positive)) - f32::from(keyboard.pressed(negative))
    };
    let gamepad = gamepad.get();
    let Ok(mut input) = players.get_mut(local.player) else {
        return;
    };
    let keyboard_move = if accepts_keyboard {
        Vec2::new(
            axis(KeyCode::KeyD, KeyCode::KeyA),
            axis(KeyCode::KeyW, KeyCode::KeyS),
        )
    } else {
        Vec2::ZERO
    };
    let gamepad_move = gamepad
        .map(Gamepad::left_stick)
        .map(gamepad_movement)
        .unwrap_or_default();
    let gamepad_look = gamepad
        .map(Gamepad::right_stick)
        .map(gamepad_look)
        .unwrap_or_default();

    *input = LocalInput {
        movement: (keyboard_move + gamepad_move).clamp_length_max(1.0),
        look: if accepts_keyboard {
            mouse_motion.delta * MOUSE_SENSITIVITY * sensitivity.mouse
        } else {
            Vec2::ZERO
        } + gamepad_look * STICK_LOOK_SPEED * sensitivity.gamepad * time.delta_secs(),
        use_tool: accepts_keyboard && mouse.just_pressed(MouseButton::Left),
        demolish_tool: accepts_keyboard && mouse.just_pressed(MouseButton::Right),
        jump: accepts_keyboard && keyboard.just_pressed(KeyCode::Space)
            || gamepad.is_some_and(|gamepad| gamepad.just_pressed(GamepadButton::South)),
    };
    trace!(player = ?local.player, focused = window.focused, captured, movement = ?input.movement, look = ?input.look, jump = input.jump, use_tool = input.use_tool, demolish_tool = input.demolish_tool, "Entrada local processada");
}

#[cfg(test)]
#[path = "input_tests.rs"]
mod tests;
