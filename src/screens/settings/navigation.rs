use bevy::{
    input_focus::{FocusCause, InputFocus, InputFocusVisible},
    prelude::*,
};

use crate::gameplay::player::LookSensitivity;

use super::{ActiveTab, SettingsExitButton, SettingsPageAction, SettingsTab, change_sensitivity};

pub(super) fn switch_tab(gamepads: Query<&Gamepad>, mut active: ResMut<ActiveTab>) {
    let previous = gamepads
        .iter()
        .any(|gamepad| gamepad.just_pressed(GamepadButton::LeftTrigger));
    let next = gamepads
        .iter()
        .any(|gamepad| gamepad.just_pressed(GamepadButton::RightTrigger));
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

pub(super) fn navigate_settings(
    keyboard: Res<ButtonInput<KeyCode>>,
    gamepads: Query<&Gamepad>,
    active: Res<ActiveTab>,
    mut focus: ResMut<InputFocus>,
    mut focus_visible: ResMut<InputFocusVisible>,
    page_actions: Query<(Entity, &SettingsPageAction)>,
    exit_buttons: Query<Entity, With<SettingsExitButton>>,
    mut sensitivity: ResMut<LookSensitivity>,
) {
    let up = keyboard.just_pressed(KeyCode::ArrowUp)
        || gamepads
            .iter()
            .any(|gamepad| gamepad.just_pressed(GamepadButton::DPadUp));
    let down = keyboard.just_pressed(KeyCode::ArrowDown)
        || gamepads
            .iter()
            .any(|gamepad| gamepad.just_pressed(GamepadButton::DPadDown));
    let left = keyboard.just_pressed(KeyCode::ArrowLeft)
        || gamepads
            .iter()
            .any(|gamepad| gamepad.just_pressed(GamepadButton::DPadLeft));
    let right = keyboard.just_pressed(KeyCode::ArrowRight)
        || gamepads
            .iter()
            .any(|gamepad| gamepad.just_pressed(GamepadButton::DPadRight));
    let direction = match (up, down, left, right) {
        (true, false, false, false) => SettingsDirection::Up,
        (false, true, false, false) => SettingsDirection::Down,
        (false, false, true, false) => SettingsDirection::Left,
        (false, false, false, true) => SettingsDirection::Right,
        _ => return,
    };

    let current = focus.get();
    let actions: Vec<_> = page_actions
        .iter()
        .filter(|(_, action)| action.tab == active.0)
        .map(|(entity, action)| (entity, action.row, action.option))
        .collect();

    let current_action = current.and_then(|entity| {
        actions
            .iter()
            .find(|(candidate, _, _)| *candidate == entity)
            .copied()
    });

    if let Some((_, row, option)) = current_action {
        match direction {
            SettingsDirection::Left => {
                change_sensitivity(option, -1.0, &mut sensitivity);
                return;
            }
            SettingsDirection::Right => {
                change_sensitivity(option, 1.0, &mut sensitivity);
                return;
            }
            SettingsDirection::Up | SettingsDirection::Down => {}
        }

        let rows: Vec<_> = actions.iter().map(|(_, row, _)| *row).collect();
        let next_row =
            adjacent_setting_row(row, matches!(direction, SettingsDirection::Down), &rows);
        let target = next_row
            .and_then(|row| actions.iter().find(|(_, candidate, _)| *candidate == row))
            .map(|(entity, _, _)| *entity)
            .or_else(|| {
                (matches!(direction, SettingsDirection::Down) && next_row.is_none())
                    .then(|| exit_buttons.iter().next())
                    .flatten()
            });
        if let Some(entity) = target {
            focus.set(entity, FocusCause::Navigated);
            focus_visible.0 = true;
        }
        return;
    }

    if current.is_some_and(|entity| exit_buttons.contains(entity)) {
        if matches!(direction, SettingsDirection::Up)
            && let Some(row) = actions.iter().map(|(_, row, _)| *row).max()
            && let Some((entity, _, _)) = actions.iter().find(|(_, candidate, _)| *candidate == row)
        {
            focus.set(*entity, FocusCause::Navigated);
            focus_visible.0 = true;
        }
        return;
    }

    if let Some(entity) = actions
        .iter()
        .min_by_key(|(_, row, _)| row)
        .map(|(entity, _, _)| *entity)
        .or_else(|| exit_buttons.iter().next())
    {
        focus.set(entity, FocusCause::Navigated);
        focus_visible.0 = true;
    }
}

fn adjacent_setting_row(current: usize, down: bool, rows: &[usize]) -> Option<usize> {
    if down {
        rows.iter().copied().filter(|row| *row > current).min()
    } else {
        rows.iter().copied().filter(|row| *row < current).max()
    }
}

#[cfg(test)]
mod tests {
    use super::{SettingsTab, adjacent_setting_row, adjacent_tab};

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
    fn down_moves_to_the_next_setting_row() {
        assert_eq!(adjacent_setting_row(0, true, &[0, 1]), Some(1));
        assert_eq!(adjacent_setting_row(1, false, &[0, 1]), Some(0));
    }
}
