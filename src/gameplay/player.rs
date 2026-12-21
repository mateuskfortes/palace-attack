mod camera;
#[cfg(debug_assertions)]
mod debug_inventory;
mod input;
mod movement;

use bevy::{prelude::*, ui::IsDefaultUiCamera};

use crate::screens::{InGameOverlay, Screen};

pub(crate) use self::input::LocalInput;

#[derive(SystemSet, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) struct PlayerControls;
use super::{PLAYER_HEIGHT, factory::inventory::Inventory};

pub(super) struct PlayerPlugin;

#[derive(Resource)]
pub(crate) struct LocalSession {
    pub(crate) player: Entity,
    pub(crate) camera: Entity,
}

#[derive(Resource)]
pub(crate) struct LookSensitivity {
    pub(crate) mouse: f32,
    pub(crate) gamepad: f32,
}

impl Default for LookSensitivity {
    fn default() -> Self {
        Self {
            mouse: 1.0,
            gamepad: 1.0,
        }
    }
}

impl Plugin for PlayerPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<LookSensitivity>()
            .add_systems(OnEnter(Screen::InGame), (spawn, input::capture_cursor))
            .add_systems(
                OnExit(Screen::InGame),
                (input::release_cursor, |mut commands: Commands| {
                    commands.remove_resource::<LocalSession>();
                }),
            )
            .add_systems(
                Update,
                (input::read_controls, camera::look, movement::walk)
                    .chain()
                    .in_set(PlayerControls)
                    .run_if(in_state(Screen::InGame))
                    .run_if(in_state(InGameOverlay::Playing)),
            );
    }
}

fn spawn(mut commands: Commands) {
    let inventory = Inventory::default();
    #[cfg(debug_assertions)]
    let inventory = debug_inventory::with_starting_items(inventory);
    let player = commands
        .spawn((
            Name::new("Jogador local"),
            inventory,
            LocalInput::default(),
            movement::VerticalMotion::default(),
            Transform::default(),
            Visibility::default(),
            DespawnOnExit(Screen::InGame),
        ))
        .id();
    let camera = commands
        .spawn((
            Name::new("Câmera em primeira pessoa"),
            Camera3d::default(),
            IsDefaultUiCamera,
            camera::FirstPersonCamera::default(),
            Transform::from_xyz(0.0, PLAYER_HEIGHT, 0.0),
            ChildOf(player),
        ))
        .id();
    commands.insert_resource(LocalSession { player, camera });
}
