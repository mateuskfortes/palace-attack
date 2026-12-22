use bevy::{
    input_focus::{InputFocus, InputFocusVisible},
    picking::hover::Hovered,
    prelude::*,
    ui::InteractionDisabled,
    ui_widgets::Button,
};

use super::palette;

#[derive(Component, Clone, Copy)]
pub(super) enum MenuButton {
    Primary,
    Secondary,
}

impl MenuButton {
    fn background(self, hovered: bool) -> Color {
        match (self, hovered) {
            (Self::Primary, false) => palette::PINE,
            (Self::Primary, true) => palette::TEXT,
            (Self::Secondary, true) => palette::OVERLAY,
            _ => Color::NONE,
        }
    }
}

pub(super) struct MenuButtonPlugin;

impl Plugin for MenuButtonPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, update_button_style);
    }
}

pub(super) fn menu_button(
    label: &'static str,
    font: Handle<Font>,
    style: MenuButton,
) -> impl Bundle {
    let text = match style {
        MenuButton::Primary => palette::SURFACE,
        MenuButton::Secondary => palette::TEXT,
    };

    (
        Button,
        AccessibleLabel::new(label),
        Hovered::default(),
        Node {
            width: percent(100),
            max_width: px(292),
            min_height: px(48),
            padding: UiRect::horizontal(px(14)),
            align_items: AlignItems::Center,
            border_radius: BorderRadius::all(px(6)),
            ..default()
        },
        style,
        BackgroundColor(style.background(false)),
        Outline {
            color: palette::PINE,
            width: px(0),
            offset: px(2),
        },
        children![(
            Text::new(label),
            TextFont {
                font: font.into(),
                font_size: FontSize::Px(18.0),
                ..default()
            },
            TextColor(text),
        )],
    )
}

#[expect(
    clippy::type_complexity,
    reason = "The button query reads hover and disabled state alongside the two style components it updates"
)]
fn update_button_style(
    focus: Res<InputFocus>,
    focus_visible: Res<InputFocusVisible>,
    mut buttons: Query<(
        Entity,
        &Hovered,
        &MenuButton,
        Has<InteractionDisabled>,
        &mut BackgroundColor,
        &mut Outline,
    )>,
) {
    for (entity, hovered, style, disabled, mut background, outline) in &mut buttons {
        background.set_if_neq(BackgroundColor(
            style.background(hovered.get() && !disabled),
        ));

        let focused = !disabled && focus_visible.0 && focus.get() == Some(entity);
        outline
            .map_unchanged(|outline| &mut outline.width)
            .set_if_neq(px(if focused { 3 } else { 0 }));
    }
}
