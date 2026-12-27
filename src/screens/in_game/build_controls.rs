use bevy::{input::mouse::MouseWheel, prelude::*};

use crate::{
    controls::ActiveGamepad,
    gameplay::player::{LocalInput, LocalSession, PlayerControls, ToolId, Toolbelt},
    screens::{InGameOverlay, Screen},
};

mod build;
mod demolish;
mod layout;
mod terrain;

pub(super) fn plugin(app: &mut App) {
    build::plugin(app);
    demolish::plugin(app);
    terrain::plugin(app);
    layout::register(app);
    app.add_systems(
        Update,
        tool_hotkeys
            .after(PlayerControls)
            .run_if(in_state(Screen::InGame))
            .run_if(in_state(InGameOverlay::Playing)),
    )
    .add_observer(select_tool);
}

#[derive(Clone, Copy, Debug, Component, Event)]
enum ToolAction {
    Select(ToolId),
    Cycle { step: isize },
    Use,
    Adjust,
}

#[derive(Clone, Copy, Event)]
pub(super) struct UseTool(pub(super) Entity);

#[derive(Event)]
struct AdjustTool(Entity);

#[derive(Component)]
struct ToolOnly(ToolId);

fn select_tool(
    action: On<ToolAction>,
    mut players: Query<&mut Toolbelt>,
    overlay: Res<State<InGameOverlay>>,
    local: Option<Res<LocalSession>>,
    mut commands: Commands,
) {
    if *overlay.get() != InGameOverlay::Playing {
        return;
    }
    let Some(local) = local else { return };
    let Ok(mut tools) = players.get_mut(local.player) else {
        return;
    };
    debug!(player = ?local.player, tool = ?tools.active, action = ?*action, "Ação da ferramenta");
    match *action {
        ToolAction::Select(tool) => tools.active = tool,
        ToolAction::Cycle { step } => tools.active = tools.active.cycle(step),
        ToolAction::Use => commands.trigger(UseTool(local.player)),
        ToolAction::Adjust => commands.trigger(AdjustTool(local.player)),
    }
}

fn tool_hotkeys(
    keys: Res<ButtonInput<KeyCode>>,
    mut wheel: MessageReader<MouseWheel>,
    gamepad: ActiveGamepad,
    local: Res<LocalSession>,
    input: Query<&LocalInput>,
    players: Query<&Toolbelt>,
    mut commands: Commands,
) {
    let gamepad = gamepad.get();
    if players.get(local.player).is_err() {
        return;
    }
    let previous = gamepad.is_some_and(|pad| pad.just_pressed(GamepadButton::LeftTrigger));
    let next = gamepad.is_some_and(|pad| pad.just_pressed(GamepadButton::RightTrigger));
    let step = isize::from(next) - isize::from(previous);
    let selected = match (
        keys.just_pressed(KeyCode::KeyQ),
        keys.just_pressed(KeyCode::KeyE),
        keys.just_pressed(KeyCode::KeyT),
    ) {
        (true, false, false) => Some(ToolId::Build),
        (false, true, false) => Some(ToolId::Demolish),
        (false, false, true) => Some(ToolId::Terrain),
        _ if step != 0 => {
            commands.trigger(ToolAction::Cycle { step });
            None
        }
        _ => None,
    };
    if let Some(tool) = selected {
        commands.trigger(ToolAction::Select(tool));
    }
    let piece_step = build::piece_step(gamepad, wheel.read().map(|event| (event.unit, event.y)));
    if piece_step != 0 {
        commands.trigger(build::BuildAction::CyclePiece { step: piece_step });
    }
    if keys.just_pressed(KeyCode::KeyR)
        || gamepad.is_some_and(|pad| pad.just_pressed(GamepadButton::East))
    {
        commands.trigger(ToolAction::Adjust);
    }
    if keys.just_pressed(KeyCode::KeyC)
        || input.get(local.player).is_ok_and(|input| input.use_tool)
        || gamepad.is_some_and(|pad| pad.just_pressed(GamepadButton::RightTrigger2))
    {
        commands.trigger(ToolAction::Use);
    }
}

#[cfg(test)]
#[path = "build_controls_tests.rs"]
mod tests;
