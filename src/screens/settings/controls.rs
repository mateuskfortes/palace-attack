use bevy::{
    ecs::hierarchy::ChildSpawnerCommands,
    input_focus::AutoFocus,
    input_focus::tab_navigation::TabIndex,
    prelude::*,
    ui_widgets::{Activate, observe},
};

use crate::gameplay::player::LookSensitivity;

use super::{
    MenuButton, SettingOption, SettingsPageAction, SettingsTab, SettingsTabPage,
    change_sensitivity, menu_button, palette,
};

#[derive(Component)]
pub(super) struct SensitivityValue(SettingOption);

#[derive(Component)]
struct SensitivityStep(SettingOption, f32);

pub(super) fn spawn_page(parent: &mut ChildSpawnerCommands<'_>, font: Handle<Font>) {
    parent
        .spawn((
            SettingsTabPage(SettingsTab::Controls),
            Node {
                width: percent(100),
                height: percent(100),
                flex_direction: FlexDirection::Column,
                row_gap: px(12),
                ..default()
            },
        ))
        .with_children(|page| {
            page.spawn((
                Text::new("Sensibilidade"),
                TextFont {
                    font: font.clone().into(),
                    font_size: FontSize::Px(22.0),
                    ..default()
                },
                TextColor(palette::TEXT),
            ));
            sensitivity_row(
                page,
                "Mouse",
                SettingOption::MouseSensitivity,
                0,
                font.clone(),
            );
            sensitivity_row(
                page,
                "Analógico direito",
                SettingOption::GamepadSensitivity,
                1,
                font.clone(),
            );
            page.spawn((
                Text::new("↑/↓ seleciona configuração · ←/→ ajusta o valor · A aumenta"),
                TextFont {
                    font: font.into(),
                    font_size: FontSize::Px(15.0),
                    ..default()
                },
                TextColor(palette::TEXT),
                Node {
                    margin: UiRect::top(px(8)),
                    ..default()
                },
            ));
        });
}

fn sensitivity_row(
    page: &mut ChildSpawnerCommands<'_>,
    label: &'static str,
    option: SettingOption,
    row_index: usize,
    font: Handle<Font>,
) {
    let mut row = page.spawn((
        SettingsPageAction {
            tab: SettingsTab::Controls,
            row: row_index,
            option,
        },
        TabIndex(row_index as i32),
        Outline {
            color: palette::PINE,
            width: px(0),
            offset: px(2),
        },
        observe(super::activate_setting),
        Node {
            width: percent(100),
            min_height: px(52),
            flex_direction: FlexDirection::Row,
            column_gap: px(12),
            align_items: AlignItems::Center,
            padding: UiRect::horizontal(px(8)),
            border_radius: BorderRadius::all(px(6)),
            ..default()
        },
    ));
    if row_index == 0 {
        row.insert(AutoFocus);
    }
    row.with_children(|row| {
        row.spawn((
            Text::new(label),
            TextFont {
                font: font.clone().into(),
                font_size: FontSize::Px(17.0),
                ..default()
            },
            TextColor(palette::TEXT),
            Node {
                flex_grow: 1.0,
                ..default()
            },
        ));
        row.spawn((
            Text::new("1.0×"),
            SensitivityValue(option),
            TextFont {
                font: font.clone().into(),
                font_size: FontSize::Px(17.0),
                ..default()
            },
            TextColor(palette::TEXT),
            Node {
                width: px(72),
                justify_content: JustifyContent::Center,
                ..default()
            },
        ));
        for (label, direction) in [("−", -1.0), ("+", 1.0)] {
            row.spawn(Node {
                width: px(52),
                height: px(48),
                flex_shrink: 0.0,
                ..default()
            })
            .with_children(|slot| {
                slot.spawn((
                    menu_button(label, font.clone(), MenuButton::Secondary),
                    SensitivityStep(option, direction),
                    observe(adjust_sensitivity),
                ));
            });
        }
    });
}

fn adjust_sensitivity(
    event: On<Activate>,
    buttons: Query<&SensitivityStep>,
    mut sensitivity: ResMut<LookSensitivity>,
) {
    let Ok(step) = buttons.get(event.entity) else {
        return;
    };
    change_sensitivity(step.0, step.1, &mut sensitivity);
}

pub(super) fn sync_values(
    sensitivity: Res<LookSensitivity>,
    mut values: Query<(&SensitivityValue, &mut Text)>,
) {
    if !sensitivity.is_changed() {
        return;
    }
    for (target, mut text) in &mut values {
        let value = match target.0 {
            SettingOption::MouseSensitivity => sensitivity.mouse,
            SettingOption::GamepadSensitivity => sensitivity.gamepad,
        };
        text.0 = format!("{value:.1}×");
    }
}

#[cfg(test)]
mod tests {
    use super::super::step_sensitivity;

    #[test]
    fn sensitivity_step_stays_within_supported_range() {
        assert_eq!(step_sensitivity(0.2, -1.0), 0.2);
        assert_eq!(step_sensitivity(3.0, 1.0), 3.0);
        assert!((step_sensitivity(1.0, 1.0) - 1.1).abs() < f32::EPSILON);
    }
}
