use bevy::{
    input_focus::AutoFocus,
    input_focus::tab_navigation::TabIndex,
    prelude::*,
    ui_widgets::{Activate, observe},
};

use super::{
    Screen, despawn_screen,
    menu_button::{MenuButton, menu_button},
    menu_layout, palette,
};

pub(super) struct SettingsPlugin;

impl Plugin for SettingsPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(OnEnter(Screen::Settings), spawn_settings)
            .add_systems(OnExit(Screen::Settings), despawn_screen);
    }
}

fn spawn_settings(mut commands: Commands, asset_server: Res<AssetServer>) {
    let font: Handle<Font> = asset_server.load("fonts/DejaVuSans.ttf");

    commands.spawn(menu_layout::root()).with_children(|root| {
        root.spawn(menu_layout::column()).with_children(|panel| {
            panel.spawn(menu_layout::title("Configurações", 32.0, &asset_server));
            panel.spawn((
                Text::new("Nenhuma opção disponível nesta versão."),
                TextFont {
                    font: font.clone().into(),
                    font_size: FontSize::Px(17.0),
                    ..default()
                },
                TextColor(palette::TEXT),
                Node {
                    margin: UiRect::bottom(px(24)),
                    ..default()
                },
            ));
            panel.spawn((
                menu_button("Voltar", font, MenuButton::Secondary),
                AutoFocus,
                TabIndex(0),
                observe(
                    |_: On<Activate>, mut next_screen: ResMut<NextState<Screen>>| {
                        next_screen.set(Screen::MainMenu);
                    },
                ),
            ));
        });
        root.spawn(menu_layout::illustration(&asset_server));
    });
}
