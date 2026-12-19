use bevy::{
    input_focus::{
        FocusCause, InputFocus, InputFocusVisible,
        tab_navigation::{NavAction, TabNavigation},
    },
    prelude::*,
    ui_widgets::Activate,
};

use super::Screen;

pub(super) struct ControllerNavigationPlugin;

impl Plugin for ControllerNavigationPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(PreUpdate, (navigate, activate).chain().run_if(is_menu));
    }
}

fn is_menu(screen: Res<State<Screen>>) -> bool {
    matches!(screen.get(), Screen::MainMenu | Screen::Settings)
}

fn navigate(
    keys: Res<ButtonInput<KeyCode>>,
    gamepads: Query<&Gamepad>,
    navigation: TabNavigation,
    mut focus: ResMut<InputFocus>,
    mut visible: ResMut<InputFocusVisible>,
) {
    let up = keys.just_pressed(KeyCode::ArrowUp)
        || gamepads
            .iter()
            .any(|gamepad| gamepad.just_pressed(GamepadButton::DPadUp));
    let down = keys.just_pressed(KeyCode::ArrowDown)
        || gamepads
            .iter()
            .any(|gamepad| gamepad.just_pressed(GamepadButton::DPadDown));
    let action = match (up, down) {
        (true, false) => Some(NavAction::Previous),
        (false, true) => Some(NavAction::Next),
        _ => None,
    };

    if let Some(action) = action
        && let Ok(entity) = navigation.navigate(&focus, action)
    {
        focus.set(entity, FocusCause::Navigated);
        visible.0 = true;
    }
}

fn activate(
    keys: Res<ButtonInput<KeyCode>>,
    gamepads: Query<&Gamepad>,
    focus: Res<InputFocus>,
    mut commands: Commands,
) {
    let pressed = keys.just_pressed(KeyCode::Enter)
        || gamepads
            .iter()
            .any(|gamepad| gamepad.just_pressed(GamepadButton::South));
    if pressed && let Some(entity) = focus.get() {
        commands.trigger(Activate { entity });
    }
}
