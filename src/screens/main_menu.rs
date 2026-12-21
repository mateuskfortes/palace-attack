use bevy::{
    input_focus::AutoFocus,
    input_focus::tab_navigation::TabIndex,
    prelude::*,
    ui_widgets::{Activate, observe},
};

use super::{
    Screen, despawn_screen,
    menu_button::{MenuButton, menu_button},
    menu_layout,
};

pub(super) struct MainMenuPlugin;

impl Plugin for MainMenuPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(OnEnter(Screen::MainMenu), spawn_main_menu)
            .add_systems(OnExit(Screen::MainMenu), despawn_screen);
    }
}

fn spawn_main_menu(mut commands: Commands, asset_server: Res<AssetServer>) {
    let font: Handle<Font> = asset_server.load("fonts/DejaVuSans.ttf");
    let version_font = font.clone();

    commands.spawn(menu_layout::root()).with_children(|root| {
        root.spawn(menu_layout::column()).with_children(|panel| {
            panel.spawn(menu_layout::title("Palace\nAttack", 56.0, &asset_server));
            panel.spawn((
                menu_button("Novo jogo", font.clone(), MenuButton::Primary),
                AutoFocus,
                TabIndex(0),
                observe(
                    |_: On<Activate>, mut next_screen: ResMut<NextState<Screen>>| {
                        next_screen.set(Screen::Loading);
                    },
                ),
            ));
            panel.spawn((
                menu_button("Configurações", font.clone(), MenuButton::Secondary),
                TabIndex(1),
                observe(
                    |_: On<Activate>, mut next_screen: ResMut<NextState<Screen>>| {
                        next_screen.set(Screen::Settings);
                    },
                ),
            ));
            panel.spawn((
                menu_button("Sair do jogo", font, MenuButton::Secondary),
                TabIndex(2),
                observe(|_: On<Activate>, mut app_exit: MessageWriter<AppExit>| {
                    app_exit.write(AppExit::Success);
                }),
            ));
        });
        root.spawn(menu_layout::illustration(&asset_server));
        root.spawn((
            Text::new(concat!("v", env!("CARGO_PKG_VERSION"))),
            TextFont {
                font: version_font.into(),
                font_size: FontSize::Px(13.0),
                ..default()
            },
            TextColor(super::palette::TEXT),
            Node {
                position_type: PositionType::Absolute,
                left: px(24),
                bottom: px(18),
                ..default()
            },
        ));
    });
}
