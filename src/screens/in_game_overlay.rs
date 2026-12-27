use bevy::prelude::*;

use crate::{
    controls::{ActiveGamepad, capture_cursor, release_cursor},
    gameplay::{
        factory::storage::chest::{ChestInteraction, OpenChest},
        player::LocalSession,
    },
};

use super::{InGameOverlay, Screen};

pub(super) struct InGameOverlayPlugin;

#[derive(Message)]
pub(super) struct ResumeGame;

impl Plugin for InGameOverlayPlugin {
    fn build(&self, app: &mut App) {
        app.add_message::<ResumeGame>()
            .add_systems(
                PostUpdate,
                (request_overlay, sync_chest_overlay)
                    .chain()
                    .run_if(in_state(Screen::InGame)),
            )
            .add_systems(
                OnEnter(InGameOverlay::Playing),
                (capture_cursor, resume_game).run_if(in_state(Screen::InGame)),
            )
            .add_systems(OnExit(InGameOverlay::ChestInventory), close_chest_access);

        for panel in [
            InGameOverlay::Settings,
            InGameOverlay::Inventory,
            InGameOverlay::ChestInventory,
        ] {
            app.add_systems(OnEnter(panel), (release_cursor, pause_game));
        }
    }
}

fn request_overlay(
    keys: Res<ButtonInput<KeyCode>>,
    gamepad: ActiveGamepad,
    mut resume: MessageReader<ResumeGame>,
    local: Option<Res<LocalSession>>,
    overlay: Res<State<InGameOverlay>>,
    mut next_overlay: ResMut<NextState<InGameOverlay>>,
    mut commands: Commands,
) {
    use InGameOverlay::{ChestInventory, Inventory, Playing, Settings};

    let resume_requested = resume.read().count() > 0;
    let settings = keys.just_pressed(KeyCode::Escape) || gamepad.just_pressed(GamepadButton::Start);
    let back = gamepad.just_pressed(GamepadButton::East);
    let inventory = keys.just_pressed(KeyCode::KeyI) || gamepad.just_pressed(GamepadButton::North);
    let chest = keys.just_pressed(KeyCode::KeyF) || gamepad.just_pressed(GamepadButton::West);

    match *overlay.get() {
        Settings if settings || back || resume_requested => next_overlay.set(Playing),
        Playing | Inventory | ChestInventory if settings => next_overlay.set(Settings),
        Inventory | ChestInventory if back => next_overlay.set(Playing),
        Playing if inventory => next_overlay.set(Inventory),
        Inventory if inventory => next_overlay.set(Playing),
        panel @ (Playing | ChestInventory) if chest => {
            let Some(local) = local else { return };
            let player = local.player;
            let request = if panel == Playing {
                ChestInteraction::Open { player }
            } else {
                ChestInteraction::Close { player }
            };
            commands.trigger(request);
        }
        _ => {}
    }
}

fn sync_chest_overlay(
    local: Option<Res<LocalSession>>,
    open_chests: Query<&OpenChest>,
    overlay: Res<State<InGameOverlay>>,
    mut next_overlay: ResMut<NextState<InGameOverlay>>,
) {
    if !matches!(*next_overlay, NextState::Unchanged) {
        return;
    }
    let Some(local) = local else { return };
    match (overlay.get(), open_chests.contains(local.player)) {
        (InGameOverlay::Playing, true) => next_overlay.set(InGameOverlay::ChestInventory),
        (InGameOverlay::ChestInventory, false) => next_overlay.set(InGameOverlay::Playing),
        _ => {}
    }
}

fn close_chest_access(local: Option<Res<LocalSession>>, mut commands: Commands) {
    if let Some(local) = local {
        commands.trigger(ChestInteraction::Close {
            player: local.player,
        });
    }
}

fn pause_game(mut time: ResMut<Time<Virtual>>) {
    time.pause();
    debug!("Tempo da simulação pausado");
}

fn resume_game(mut time: ResMut<Time<Virtual>>) {
    time.unpause();
    debug!("Tempo da simulação retomado");
}
