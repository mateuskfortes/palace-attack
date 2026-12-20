mod camera;
mod input;
mod movement;

use bevy::prelude::*;

use crate::screens::{InGameOverlay, Screen};

use self::input::LocalInput;
use super::{
    PLAYER_HEIGHT,
    factory::{inventory::Inventory, items::ItemId},
};

const STARTING_WOOD: u32 = 10;

pub(super) struct PlayerPlugin;

#[derive(Component)]
pub(crate) struct LocalPlayer;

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
            .add_systems(OnExit(Screen::InGame), input::release_cursor)
            .add_systems(
                Update,
                (input::read_controls, camera::look, movement::walk)
                    .chain()
                    .run_if(in_state(Screen::InGame))
                    .run_if(in_state(InGameOverlay::Playing)),
            );
    }
}

fn spawn(mut commands: Commands) {
    let mut inventory = Inventory::default();
    debug_assert_eq!(inventory.add(ItemId::Wood, STARTING_WOOD), 0);
    commands
        .spawn((
            Name::new("Jogador local"),
            LocalPlayer,
            inventory,
            LocalInput::default(),
            movement::VerticalMotion::default(),
            Transform::default(),
            Visibility::default(),
            DespawnOnExit(Screen::InGame),
        ))
        .with_child((
            Name::new("Câmera em primeira pessoa"),
            Camera3d::default(),
            camera::ViewAngles::default(),
            Transform::from_xyz(0.0, PLAYER_HEIGHT, 0.0),
        ));
}
