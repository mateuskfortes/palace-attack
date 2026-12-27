mod controller_navigation;
pub(crate) use controller_navigation::MenuActivation;
mod in_game;
mod in_game_overlay;
mod loading;
mod main_menu;
mod menu_button;
mod menu_layout;
pub(crate) mod palette;
mod settings;

use bevy::input_focus::tab_navigation::TabNavigationPlugin;
use bevy::prelude::*;

#[derive(States, Debug, Clone, Copy, Default, Eq, Hash, PartialEq)]
pub(crate) enum Screen {
    #[default]
    MainMenu,
    Settings,
    Loading,
    InGame,
}

#[derive(States, Debug, Clone, Copy, Default, Eq, Hash, PartialEq)]
pub(crate) enum InGameOverlay {
    #[default]
    Playing,
    Inventory,
    ChestInventory,
    Settings,
}

#[derive(Component)]
struct ScreenRoot;

fn despawn_screen(mut commands: Commands, roots: Query<Entity, With<ScreenRoot>>) {
    for root in &roots {
        commands.entity(root).despawn();
    }
}

pub(crate) struct ScreensPlugin;

impl Plugin for ScreensPlugin {
    fn build(&self, app: &mut App) {
        app.init_state::<Screen>()
            .init_state::<InGameOverlay>()
            .add_systems(
                Update,
                (log_transitions::<Screen>, log_transitions::<InGameOverlay>),
            )
            .add_systems(OnEnter(Screen::MainMenu), spawn_menu_camera)
            .add_systems(OnEnter(Screen::Settings), spawn_menu_camera)
            .add_plugins(TabNavigationPlugin)
            .add_plugins(controller_navigation::ControllerNavigationPlugin)
            .add_plugins((
                main_menu::MainMenuPlugin,
                menu_button::MenuButtonPlugin,
                settings::SettingsPlugin,
                in_game_overlay::InGameOverlayPlugin,
                in_game::InGamePlugin,
                loading::LoadingPlugin,
            ));
    }
}

fn log_transitions<S: States>(mut transitions: MessageReader<StateTransitionEvent<S>>) {
    for transition in transitions.read() {
        debug!(state = std::any::type_name::<S>(), from = ?transition.exited, to = ?transition.entered, "Transição de estado");
    }
}

fn spawn_menu_camera(mut commands: Commands, screen: Res<State<Screen>>) {
    commands.spawn((Camera2d, DespawnOnExit(*screen.get())));
}

#[cfg(test)]
#[path = "screens/overlay_tests.rs"]
mod overlay_tests;
