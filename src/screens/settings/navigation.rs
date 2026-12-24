use std::cmp::Reverse;

use bevy::{
    input_focus::{FocusCause, InputFocus, InputFocusVisible},
    prelude::*,
};

use crate::{controls::ActiveGamepad, gameplay::player::LookSensitivity};

use super::{
    ActiveTab, SettingOption, SettingsExitButton, SettingsPageAction, SettingsTab,
    change_sensitivity,
};

pub(super) fn switch_tab(
    keyboard: Res<ButtonInput<KeyCode>>,
    gamepad: ActiveGamepad,
    mut active: ResMut<ActiveTab>,
) {
    let previous =
        keyboard.just_pressed(KeyCode::PageUp) || gamepad.just_pressed(GamepadButton::LeftTrigger);
    let next = keyboard.just_pressed(KeyCode::PageDown)
        || gamepad.just_pressed(GamepadButton::RightTrigger);
    if previous == next {
        return;
    }

    active.0 = adjacent_tab(active.0, next);
}

fn adjacent_tab(current: SettingsTab, next: bool) -> SettingsTab {
    match (current, next) {
        (SettingsTab::Controls, true) => SettingsTab::Audio,
        (SettingsTab::Audio, true) => SettingsTab::Video,
        (SettingsTab::Video, true) => SettingsTab::Controls,
        (SettingsTab::Controls, false) => SettingsTab::Video,
        (SettingsTab::Audio, false) => SettingsTab::Controls,
        (SettingsTab::Video, false) => SettingsTab::Audio,
    }
}

#[derive(Clone, Copy)]
enum SettingsDirection {
    Up,
    Down,
    Left,
    Right,
}

#[expect(
    clippy::too_many_arguments,
    reason = "One navigation step either moves focus or adjusts the focused setting"
)]
pub(super) fn navigate_settings(
    keyboard: Res<ButtonInput<KeyCode>>,
    gamepad: ActiveGamepad,
    active: Res<ActiveTab>,
    mut focus: ResMut<InputFocus>,
    mut focus_visible: ResMut<InputFocusVisible>,
    page_actions: Query<(Entity, &SettingsPageAction)>,
    exit_buttons: Query<Entity, With<SettingsExitButton>>,
    mut sensitivity: ResMut<LookSensitivity>,
) {
    let Some(direction) = pressed_direction(&keyboard, &gamepad) else {
        return;
    };
    let actions: Vec<_> = page_actions
        .iter()
        .filter(|(_, action)| action.tab == active.0)
        .map(|(entity, action)| (entity, action.row, action.option))
        .collect();
    let current = focus.get();
    let exit = current
        .filter(|&entity| exit_buttons.contains(entity))
        .or_else(|| exit_buttons.iter().next());

    match navigation_action(direction, current, &actions, exit) {
        Some(NavigationAction::Focus(entity)) => {
            focus.set(entity, FocusCause::Navigated);
            focus_visible.0 = true;
        }
        Some(NavigationAction::Adjust(option, step)) => {
            change_sensitivity(option, step, &mut sensitivity);
        }
        None => {}
    }
}

fn pressed_direction(
    keyboard: &ButtonInput<KeyCode>,
    gamepad: &ActiveGamepad,
) -> Option<SettingsDirection> {
    let mut pressed = [
        (
            KeyCode::ArrowUp,
            GamepadButton::DPadUp,
            SettingsDirection::Up,
        ),
        (
            KeyCode::ArrowDown,
            GamepadButton::DPadDown,
            SettingsDirection::Down,
        ),
        (
            KeyCode::ArrowLeft,
            GamepadButton::DPadLeft,
            SettingsDirection::Left,
        ),
        (
            KeyCode::ArrowRight,
            GamepadButton::DPadRight,
            SettingsDirection::Right,
        ),
    ]
    .into_iter()
    .filter(|&(key, button, _)| keyboard.just_pressed(key) || gamepad.just_pressed(button));
    let (_, _, direction) = pressed.next()?;
    pressed.next().is_none().then_some(direction)
}

#[derive(Debug, PartialEq)]
enum NavigationAction {
    Focus(Entity),
    Adjust(SettingOption, f32),
}

fn navigation_action(
    direction: SettingsDirection,
    current: Option<Entity>,
    actions: &[(Entity, usize, SettingOption)],
    exit: Option<Entity>,
) -> Option<NavigationAction> {
    use SettingsDirection::{Down, Left, Right, Up};

    if let Some(&(_, row, option)) = actions
        .iter()
        .find(|(entity, _, _)| Some(*entity) == current)
    {
        return match direction {
            Left => Some(NavigationAction::Adjust(option, -1.0)),
            Right => Some(NavigationAction::Adjust(option, 1.0)),
            Up => actions
                .iter()
                .filter(|(_, candidate, _)| *candidate < row)
                .min_by_key(|(_, candidate, _)| Reverse(*candidate))
                .map(|&(entity, _, _)| NavigationAction::Focus(entity)),
            Down => actions
                .iter()
                .filter(|(_, candidate, _)| *candidate > row)
                .min_by_key(|(_, candidate, _)| *candidate)
                .map(|&(entity, _, _)| entity)
                .or(exit)
                .map(NavigationAction::Focus),
        };
    }

    if current.is_some() && current == exit {
        return if matches!(direction, Up) {
            actions
                .iter()
                .min_by_key(|(_, row, _)| Reverse(*row))
                .map(|&(entity, _, _)| NavigationAction::Focus(entity))
        } else {
            None
        };
    }

    actions
        .iter()
        .min_by_key(|(_, row, _)| *row)
        .map(|&(entity, _, _)| entity)
        .or(exit)
        .map(NavigationAction::Focus)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shoulder_navigation_wraps_between_settings_tabs() {
        assert_eq!(
            adjacent_tab(SettingsTab::Controls, false),
            SettingsTab::Video
        );
        assert_eq!(
            adjacent_tab(SettingsTab::Video, true),
            SettingsTab::Controls
        );
        assert_eq!(adjacent_tab(SettingsTab::Audio, true), SettingsTab::Video);
    }

    #[test]
    fn directions_move_focus_between_settings_and_exit_or_adjust_the_value() {
        use NavigationAction::{Adjust, Focus};
        use SettingsDirection::{Down, Left, Right, Up};

        let mut world = World::new();
        let first = world.spawn_empty().id();
        let last = world.spawn_empty().id();
        let exit = world.spawn_empty().id();
        let actions = [
            (last, 2, SettingOption::GamepadSensitivity),
            (first, 0, SettingOption::MouseSensitivity),
        ];
        for (direction, current, expected) in [
            (Down, None, Some(Focus(first))),
            (Down, Some(first), Some(Focus(last))),
            (Down, Some(last), Some(Focus(exit))),
            (Up, Some(exit), Some(Focus(last))),
            (Up, Some(last), Some(Focus(first))),
            (Up, Some(first), None),
            (Down, Some(exit), None),
            (
                Left,
                Some(first),
                Some(Adjust(SettingOption::MouseSensitivity, -1.0)),
            ),
            (
                Right,
                Some(last),
                Some(Adjust(SettingOption::GamepadSensitivity, 1.0)),
            ),
        ] {
            assert_eq!(
                navigation_action(direction, current, &actions, Some(exit)),
                expected
            );
        }
    }
}
