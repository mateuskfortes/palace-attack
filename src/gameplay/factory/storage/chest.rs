use bevy::prelude::*;

use crate::{
    gameplay::{player::LocalSession, world::grid::WorldGrid},
    screens::{InGameOverlay, Screen},
};

pub(crate) const SLOT_COUNT: usize = 27;

#[derive(Component)]
pub(crate) struct StorageChest;

#[derive(Resource, Default)]
pub(crate) struct OpenChest(pub(crate) Option<ChestAccess>);

#[derive(Clone, Copy)]
pub(crate) struct ChestAccess {
    pub(crate) player: Entity,
    pub(crate) chest: Entity,
}

pub(crate) struct ChestPlugin;

impl Plugin for ChestPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<OpenChest>()
            .add_systems(Update, interact_with_chest.run_if(in_state(Screen::InGame)))
            .add_systems(OnExit(InGameOverlay::ChestInventory), clear_open_chest);
    }
}

fn clear_open_chest(mut open_chest: ResMut<OpenChest>) {
    open_chest.0 = None;
}

fn interact_with_chest(
    keys: Res<ButtonInput<KeyCode>>,
    gamepads: Query<&Gamepad>,
    overlay: Res<State<InGameOverlay>>,
    local: Res<LocalSession>,
    transforms: Query<&Transform>,
    chests: Query<(), With<StorageChest>>,
    grid: Res<WorldGrid>,
    mut open_chest: ResMut<OpenChest>,
    mut next_overlay: ResMut<NextState<InGameOverlay>>,
) {
    let pressed = keys.just_pressed(KeyCode::KeyF)
        || gamepads
            .iter()
            .any(|gamepad| gamepad.just_pressed(GamepadButton::West));
    if !pressed {
        return;
    }

    if *overlay.get() == InGameOverlay::ChestInventory {
        open_chest.0 = None;
        next_overlay.set(InGameOverlay::Playing);
        return;
    }
    if *overlay.get() != InGameOverlay::Playing {
        return;
    }

    let Ok([body, camera]) = transforms.get_many([local.player, local.camera]) else {
        return;
    };
    let origin = body.transform_point(camera.translation);
    let direction = body.rotation * camera.rotation * Vec3::NEG_Z;
    let chest = grid
        .raycast(origin, direction, 2.5)
        .and_then(|hit| hit.entity)
        .filter(|entity| chests.contains(*entity));
    if let Some(entity) = chest {
        open_chest.0 = Some(ChestAccess {
            player: local.player,
            chest: entity,
        });
        next_overlay.set(InGameOverlay::ChestInventory);
    }
}
