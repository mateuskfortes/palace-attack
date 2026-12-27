use std::f32::consts::{FRAC_PI_2, TAU};

mod camera;
#[cfg(debug_assertions)]
mod debug_inventory;
mod input;
mod movement;
mod tools;

use bevy::{prelude::*, ui::IsDefaultUiCamera};

use crate::{
    controls::{capture_cursor, release_cursor},
    screens::{InGameOverlay, Screen},
};

pub(crate) use self::input::LocalInput;
pub(crate) use self::tools::{BuildToolState, ToolId, Toolbelt};

#[derive(SystemSet, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) struct PlayerControls;
use super::{PLAYER_HEIGHT, factory::inventory::Inventory, world::terrain_edit::TerrainDirection};

pub(super) struct PlayerPlugin;

const PITCH_LIMIT: f32 = FRAC_PI_2 - 0.01;

#[derive(Resource)]
pub(crate) struct LocalSession {
    pub(crate) player: Entity,
    pub(crate) camera: Entity,
}

#[derive(Component, Default)]
pub(crate) struct PlayerAim {
    yaw: f32,
    pub(in crate::gameplay) pitch: f32,
}

impl PlayerAim {
    pub(crate) fn ray(&self, body: &Transform) -> (Vec3, Vec3) {
        let origin = body.transform_point(Vec3::Y * PLAYER_HEIGHT);
        let direction = body.rotation * self.pitch_rotation() * Vec3::NEG_Z;
        (origin, direction)
    }

    fn pitch_rotation(&self) -> Quat {
        Quat::from_rotation_x(self.pitch)
    }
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
            .add_systems(OnEnter(Screen::InGame), (spawn, capture_cursor))
            .add_systems(
                OnExit(Screen::InGame),
                (release_cursor, |mut commands: Commands| {
                    commands.remove_resource::<LocalSession>();
                }),
            )
            .add_systems(
                Update,
                (
                    input::read_controls,
                    update_aim,
                    camera::sync,
                    movement::walk,
                )
                    .chain()
                    .in_set(PlayerControls)
                    .run_if(in_state(Screen::InGame))
                    .run_if(in_state(InGameOverlay::Playing)),
            );
    }
}

fn update_aim(
    local: Res<LocalSession>,
    mut players: Query<(&LocalInput, &mut Transform, &mut PlayerAim)>,
) {
    let Ok((input, mut body, mut aim)) = players.get_mut(local.player) else {
        return;
    };
    if input.look == Vec2::ZERO {
        return;
    }

    aim.yaw = (aim.yaw - input.look.x).rem_euclid(TAU);
    aim.pitch = (aim.pitch - input.look.y).clamp(-PITCH_LIMIT, PITCH_LIMIT);
    body.rotation = Quat::from_rotation_y(aim.yaw);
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
            Toolbelt::default(),
            BuildToolState::default(),
            TerrainDirection::default(),
            PlayerAim::default(),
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
            Transform::from_xyz(0.0, PLAYER_HEIGHT, 0.0),
            ChildOf(player),
        ))
        .id();
    debug!(?player, ?camera, "Jogador e câmera criados");
    commands.insert_resource(LocalSession { player, camera });
}
