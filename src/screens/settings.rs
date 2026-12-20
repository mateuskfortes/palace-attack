mod controls;

use bevy::{
    ecs::hierarchy::ChildSpawnerCommands,
    input_focus::{
        FocusCause, InputFocus, InputFocusVisible,
        tab_navigation::{TabGroup, TabIndex},
    },
    prelude::*,
    ui_widgets::{Activate, observe},
};

use crate::gameplay::player::LookSensitivity;

use super::{
    InGameOverlay, Screen, ScreenRoot,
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
            .add_systems(OnEnter(Screen::Settings), spawn_menu_settings)
            .add_systems(OnEnter(InGameOverlay::Settings), spawn_pause_settings)
            .add_systems(PreUpdate, switch_tab.run_if(settings_menu_open))
            .add_systems(PreUpdate, navigate_settings.run_if(settings_menu_open))
            .add_systems(
                Update,
                (sync_tabs, sync_setting_focus, controls::sync_values),
            )
            .add_systems(
                Update,
                close_menu_settings.run_if(in_state(Screen::Settings)),
            );
    }
}

fn spawn_menu_settings(
    mut commands: Commands,
    assets: Res<AssetServer>,
    mut active: ResMut<ActiveTab>,
) {
    active.0 = SettingsTab::Controls;
    spawn_settings(&mut commands, &assets, SettingsOrigin::MainMenu);
}

fn spawn_pause_settings(
    mut commands: Commands,
    assets: Res<AssetServer>,
    mut active: ResMut<ActiveTab>,
) {
    active.0 = SettingsTab::Controls;
    spawn_settings(&mut commands, &assets, SettingsOrigin::ResumeGame);
}

fn spawn_settings(commands: &mut Commands, assets: &AssetServer, exit: SettingsOrigin) {
    let paused = matches!(exit, SettingsOrigin::ResumeGame);
    let root = commands
        .spawn((
            ScreenRoot,
            TabGroup::default(),
            Node {
                width: percent(100),
                height: percent(100),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                padding: UiRect::all(vmin(4)),
                ..default()
            },
            BackgroundColor(if paused {
                palette::BASE.with_alpha(0.78)
            } else {
                palette::BASE
            }),
        ))
        .id();

    match exit {
        SettingsOrigin::MainMenu => {
            commands
                .entity(root)
                .insert(DespawnOnExit(Screen::Settings));
        }
        SettingsOrigin::ResumeGame => {
            commands
                .entity(root)
                .insert(DespawnOnExit(InGameOverlay::Settings));
        }
    }

    let font: Handle<Font> = assets.load("fonts/DejaVuSans.ttf");
    let title_font: Handle<Font> = assets.load("fonts/DejaVuSerif.ttf");
    commands.entity(root).with_children(|root| {
        root.spawn((
            Node {
                width: percent(90),
                max_width: px(980),
                height: percent(82),
                min_height: px(500),
                max_height: percent(92),
                flex_direction: FlexDirection::Column,
                row_gap: px(20),
                padding: UiRect::all(px(30)),
                border_radius: BorderRadius::all(px(12)),
                ..default()
            },
            BackgroundColor(palette::SURFACE),
        ))
        .with_children(|card| {
            card.spawn((
                Text::new("Configurações"),
                TextFont {
                    font: title_font.into(),
                    font_size: FontSize::Px(34.0),
                    ..default()
                },
                TextColor(palette::TEXT),
            ));

            card.spawn(Node {
                width: percent(100),
                flex_direction: FlexDirection::Row,
                column_gap: px(10),
                ..default()
            })
            .with_children(|tabs| {
                for (label, tab) in [
                    ("Controles", SettingsTab::Controls),
                    ("Áudio", SettingsTab::Audio),
                    ("Vídeo", SettingsTab::Video),
                ] {
                    tabs.spawn((
                        menu_button(label, font.clone(), MenuButton::Secondary),
                        SettingsTabButton(tab),
                        observe(select_tab),
                    ));
                }
            });

            card.spawn(Node {
                width: percent(100),
                min_height: px(210),
                flex_grow: 1.0,
                flex_direction: FlexDirection::Column,
                ..default()
            })
            .with_children(|pages| {
                controls::spawn_page(pages, font.clone());
                spawn_placeholder_page(
                    pages,
                    SettingsTab::Audio,
                    "As opções de áudio serão organizadas aqui.",
                    font.clone(),
                );
                spawn_placeholder_page(
                    pages,
                    SettingsTab::Video,
                    "As opções de vídeo serão organizadas aqui.",
                    font.clone(),
                );
            });

            card.spawn(Node {
                width: percent(100),
                flex_direction: FlexDirection::Row,
                justify_content: JustifyContent::SpaceBetween,
                align_items: AlignItems::Center,
                column_gap: px(16),
                ..default()
            })
            .with_children(|footer| {
                footer.spawn((
                    Text::new(match exit {
                        SettingsOrigin::MainMenu => "LB / RB muda de aba · ESC volta ao menu",
                        SettingsOrigin::ResumeGame => {
                            "LB / RB muda de aba · ESC / START / B volta ao jogo"
                        }
                    }),
                    TextFont {
                        font: font.clone().into(),
                        font_size: FontSize::Px(14.0),
                        ..default()
                    },
                    TextColor(palette::TEXT),
                ));
                footer.spawn((
                    menu_button(
                        match exit {
                            SettingsOrigin::MainMenu => "Voltar",
                            SettingsOrigin::ResumeGame => "Voltar ao jogo",
                        },
                        font.clone(),
                        MenuButton::Primary,
                    ),
                    SettingsExitButton(exit),
                    TabIndex(i32::MAX),
                    observe(exit_settings),
                ));
            });
        });
    });
}

fn spawn_placeholder_page(
    pages: &mut ChildSpawnerCommands<'_>,
    tab: SettingsTab,
    message: &'static str,
    font: Handle<Font>,
) {
    pages
        .spawn((
            SettingsTabPage(tab),
            Node {
                width: percent(100),
                height: percent(100),
                display: Display::None,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                ..default()
            },
        ))
        .with_children(|page| {
            page.spawn((
                Text::new(message),
                TextFont {
                    font: font.into(),
                    font_size: FontSize::Px(18.0),
                    ..default()
                },
                TextColor(palette::TEXT),
            ));
        });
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

fn switch_tab(gamepads: Query<&Gamepad>, mut active: ResMut<ActiveTab>) {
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

fn navigate_settings(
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
    mut focus: ResMut<InputFocus>,
    mut focus_visible: ResMut<InputFocusVisible>,
    mut buttons: Query<(&SettingsTabButton, &Children, &mut MenuButton)>,
    mut button_text: Query<&mut TextColor>,
    mut pages: Query<(&SettingsTabPage, &mut Node)>,
    page_actions: Query<(Entity, &SettingsPageAction, &TabIndex)>,
    exit_buttons: Query<Entity, With<SettingsExitButton>>,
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
    mut overlay: ResMut<NextState<InGameOverlay>>,
) {
    let Ok(exit) = buttons.get(event.entity) else {
        return;
    };
    match exit.0 {
        SettingsOrigin::MainMenu => screen.set(Screen::MainMenu),
        SettingsOrigin::ResumeGame => overlay.set(InGameOverlay::Playing),
    }
}

fn close_menu_settings(
    keyboard: Res<ButtonInput<KeyCode>>,
    gamepads: Query<&Gamepad>,
    mut screen: ResMut<NextState<Screen>>,
) {
    let escape = keyboard.just_pressed(KeyCode::Escape);
    let back = gamepads
        .iter()
        .any(|gamepad| gamepad.just_pressed(GamepadButton::East));
    if escape || back {
        screen.set(Screen::MainMenu);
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
