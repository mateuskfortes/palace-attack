use bevy::{
    ecs::hierarchy::ChildSpawnerCommands,
    input_focus::tab_navigation::{TabGroup, TabIndex},
    prelude::*,
    ui_widgets::observe,
};

use super::{
    ActiveTab, InGameOverlay, MenuButton, Screen, ScreenRoot, SettingsExitButton, SettingsOrigin,
    SettingsTab, SettingsTabButton, SettingsTabPage, controls, exit_settings, menu_button, palette,
    select_tab,
};

pub(super) fn spawn_menu_settings(
    mut commands: Commands,
    assets: Res<AssetServer>,
    mut active: ResMut<ActiveTab>,
) {
    active.0 = SettingsTab::Controls;
    spawn_settings(&mut commands, &assets, SettingsOrigin::MainMenu);
}

pub(super) fn spawn_pause_settings(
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
