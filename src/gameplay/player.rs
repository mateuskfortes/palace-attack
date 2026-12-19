mod camera;
mod input;
mod movement;

use bevy::prelude::*;

use crate::screens::Screen;

use self::input::LocalInput;
use super::PLAYER_HEIGHT;

pub(super) struct PlayerPlugin;

impl Plugin for PlayerPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(OnEnter(Screen::InGame), (spawn, input::capture_cursor))
            .add_systems(OnExit(Screen::InGame), input::release_cursor)
            .add_systems(
                Update,
                (input::read_controls, camera::look, movement::walk)
                    .chain()
                    .run_if(in_state(Screen::InGame)),
            );
    }
}

fn spawn(mut commands: Commands) {
    commands
        .spawn((
            Name::new("Jogador local"),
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
