mod controls;
mod layout;
mod navigation;

use bevy::{
    input_focus::{FocusCause, InputFocus, InputFocusVisible, tab_navigation::TabIndex},
    prelude::*,
    ui_widgets::Activate,
};

use crate::{
    controls::{ActiveGamepad, SelectGamepad},
    gameplay::player::LookSensitivity,
};

use super::{
    InGameOverlay, Screen, ScreenRoot,
    in_game_overlay::ResumeGame,
    menu_button::{MenuButton, menu_button},
    palette,
};

#[derive(Clone, Copy, Component, Debug, Default, PartialEq, Eq)]
enum SettingsTab {
    #[default]
    Controls,
    Audio,
    Video,
}

#[derive(Resource, Default)]
struct ActiveTab(SettingsTab);

#[derive(Component)]
struct SettingsTabButton(SettingsTab);

#[derive(Component)]
struct SettingsTabPage(SettingsTab);

#[derive(Clone, Copy, Component, Debug, PartialEq, Eq)]
pub(super) enum SettingOption {
    MouseSensitivity,
    GamepadSensitivity,
}

#[derive(Component)]
pub(super) struct SettingsPageAction {
    tab: SettingsTab,
    row: usize,
    option: SettingOption,
}

#[derive(Clone, Copy)]
enum SettingsOrigin {
    MainMenu,
    ResumeGame,
}

#[derive(Component)]
struct SettingsExitButton(SettingsOrigin);

pub(super) struct SettingsPlugin;

impl Plugin for SettingsPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<ActiveTab>()
            .add_systems(OnEnter(Screen::Settings), layout::spawn_menu_settings)
            .add_systems(
                OnEnter(InGameOverlay::Settings),
                layout::spawn_pause_settings,
            )
            .add_systems(
                PreUpdate,
                navigation::switch_tab
                    .after(SelectGamepad)
                    .run_if(settings_menu_open),
            )
            .add_systems(
                PreUpdate,
                navigation::navigate_settings
                    .after(SelectGamepad)
                    .run_if(settings_menu_open),
            )
            .add_systems(
                Update,
                (
                    sync_tabs,
                    focus_active_tab,
                    sync_setting_focus.after(focus_active_tab),
                    controls::sync_values,
                    layout::update_shortcuts,
                ),
            )
            .add_systems(
                Update,
                close_menu_settings.run_if(in_state(Screen::Settings)),
            );
    }
}

fn select_tab(
    event: On<Activate>,
    buttons: Query<&SettingsTabButton>,
    mut active: ResMut<ActiveTab>,
) {
    if let Ok(button) = buttons.get(event.entity) {
        active.0 = button.0;
    }
}

fn settings_menu_open(screen: Res<State<Screen>>, overlay: Res<State<InGameOverlay>>) -> bool {
    *screen.get() == Screen::Settings
        || (*screen.get() == Screen::InGame && *overlay.get() == InGameOverlay::Settings)
}

pub(super) fn step_sensitivity(value: f32, direction: f32) -> f32 {
    (value + direction * 0.1).clamp(0.2, 3.0)
}

fn change_sensitivity(option: SettingOption, direction: f32, sensitivity: &mut LookSensitivity) {
    let value = match option {
        SettingOption::MouseSensitivity => &mut sensitivity.mouse,
        SettingOption::GamepadSensitivity => &mut sensitivity.gamepad,
    };
    *value = step_sensitivity(*value, direction);
}

fn activate_setting(
    event: On<Activate>,
    page_actions: Query<&SettingsPageAction>,
    mut sensitivity: ResMut<LookSensitivity>,
) {
    if let Ok(action) = page_actions.get(event.entity) {
        change_sensitivity(action.option, 1.0, &mut sensitivity);
    }
}

fn sync_tabs(
    active: Res<ActiveTab>,
    mut buttons: Query<(&SettingsTabButton, &Children, &mut MenuButton)>,
    mut button_text: Query<&mut TextColor>,
    mut pages: Query<(&SettingsTabPage, &mut Node)>,
) {
    if !active.is_changed() {
        return;
    }

    for (button, children, mut style) in &mut buttons {
        let selected = button.0 == active.0;
        *style = if selected {
            MenuButton::Primary
        } else {
            MenuButton::Secondary
        };
        for child in children.iter() {
            if let Ok(mut color) = button_text.get_mut(child) {
                color.0 = if selected {
                    palette::SURFACE
                } else {
                    palette::TEXT
                };
            }
        }
    }
    for (page, mut node) in &mut pages {
        node.display = if page.0 == active.0 {
            Display::Flex
        } else {
            Display::None
        };
    }
}

fn focus_active_tab(
    active: Res<ActiveTab>,
    mut focus: ResMut<InputFocus>,
    mut focus_visible: ResMut<InputFocusVisible>,
    page_actions: Query<(Entity, &SettingsPageAction, &TabIndex)>,
    exit_buttons: Query<Entity, With<SettingsExitButton>>,
) {
    if !active.is_changed() {
        return;
    }
    let first_setting = page_actions
        .iter()
        .filter(|(_, action, _)| action.tab == active.0)
        .min_by_key(|(_, action, index)| (action.row, index.0))
        .map(|(entity, _, _)| entity);
    if let Some(entity) = first_setting.or_else(|| exit_buttons.iter().next()) {
        focus.set(entity, FocusCause::Navigated);
        focus_visible.0 = true;
    }
}

fn sync_setting_focus(
    focus: Res<InputFocus>,
    visible: Res<InputFocusVisible>,
    mut settings: Query<(Entity, &mut Outline), With<SettingsPageAction>>,
) {
    for (entity, mut outline) in &mut settings {
        outline.width = px(if visible.0 && focus.get() == Some(entity) {
            2
        } else {
            0
        });
    }
}

fn exit_settings(
    event: On<Activate>,
    buttons: Query<&SettingsExitButton>,
    mut screen: ResMut<NextState<Screen>>,
    mut resume: MessageWriter<ResumeGame>,
) {
    let Ok(exit) = buttons.get(event.entity) else {
        return;
    };
    match exit.0 {
        SettingsOrigin::MainMenu => screen.set(Screen::MainMenu),
        SettingsOrigin::ResumeGame => {
            resume.write(ResumeGame);
        }
    }
}

fn close_menu_settings(
    keyboard: Res<ButtonInput<KeyCode>>,
    gamepad: ActiveGamepad,
    mut screen: ResMut<NextState<Screen>>,
) {
    let escape = keyboard.just_pressed(KeyCode::Escape);
    let back = gamepad.just_pressed(GamepadButton::East);
    if escape || back {
        screen.set(Screen::MainMenu);
    }
}
