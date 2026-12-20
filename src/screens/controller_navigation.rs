use bevy::{
    input_focus::{
        FocusCause, InputFocus, InputFocusVisible,
        tab_navigation::{NavAction, TabNavigation},
    },
    prelude::*,
    ui_widgets::Activate,
};

use super::{InGameOverlay, Screen};

pub(super) struct ControllerNavigationPlugin;

impl Plugin for ControllerNavigationPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(PreUpdate, (navigate, activate).chain().run_if(is_menu));
    }
}

fn is_menu(screen: Res<State<Screen>>, overlay: Res<State<InGameOverlay>>) -> bool {
    matches!(screen.get(), Screen::MainMenu | Screen::Settings)
        || (*screen.get() == Screen::InGame
            && matches!(
                overlay.get(),
                InGameOverlay::Inventory | InGameOverlay::ChestInventory | InGameOverlay::Settings
            ))
}

fn navigate(
    keys: Res<ButtonInput<KeyCode>>,
    gamepads: Query<&Gamepad>,
    screen: Res<State<Screen>>,
    overlay: Res<State<InGameOverlay>>,
    navigation: TabNavigation,
    mut focus: ResMut<InputFocus>,
    mut visible: ResMut<InputFocusVisible>,
) {
    let settings_open = *screen.get() == Screen::Settings
        || (*screen.get() == Screen::InGame && *overlay.get() == InGameOverlay::Settings);
    if settings_open {
        return;
    }
    let previous = keys.just_pressed(KeyCode::ArrowUp)
        || keys.just_pressed(KeyCode::ArrowLeft)
        || gamepads.iter().any(|gamepad| {
            gamepad.just_pressed(GamepadButton::DPadUp)
                || gamepad.just_pressed(GamepadButton::DPadLeft)
        });
    let next = keys.just_pressed(KeyCode::ArrowDown)
        || keys.just_pressed(KeyCode::ArrowRight)
        || gamepads.iter().any(|gamepad| {
            gamepad.just_pressed(GamepadButton::DPadDown)
                || gamepad.just_pressed(GamepadButton::DPadRight)
        });
    let action = match (previous, next) {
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
