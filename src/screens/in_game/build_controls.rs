use bevy::{
    input::mouse::MouseWheel,
    input_focus::tab_navigation::TabIndex,
    prelude::*,
    ui_widgets::{Activate, observe},
};

use crate::{
    controls::ActiveGamepad,
    gameplay::player::{LocalInput, LocalSession, PlayerControls, ToolId, Toolbelt},
    screens::{
        InGameOverlay, Screen,
        menu_button::{MenuButton, menu_button},
        palette,
    },
};

mod build;
mod demolish;
mod terrain;

pub(super) fn plugin(app: &mut App) {
    build::plugin(app);
    demolish::plugin(app);
    terrain::plugin(app);
    app.add_systems(OnEnter(Screen::InGame), spawn_tool_controls)
        .add_systems(
            Update,
            (tool_hotkeys, refresh_tool_controls)
                .chain()
                .after(PlayerControls)
                .run_if(in_state(Screen::InGame))
                .run_if(in_state(InGameOverlay::Playing)),
        )
        .add_systems(
            PostUpdate,
            update_tool_controls_visibility.run_if(in_state(Screen::InGame)),
        )
        .add_observer(select_tool);
}

#[derive(Clone, Copy, Component, Event)]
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

#[derive(Component)]
struct ToolControls;

fn spawn_tool_controls(mut commands: Commands, assets: Res<AssetServer>) {
    let font: Handle<Font> = assets.load("fonts/DejaVuSans.ttf");
    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                left: px(20),
                bottom: px(20),
                right: px(20),
                max_width: px(920),
                flex_direction: FlexDirection::Row,
                flex_wrap: FlexWrap::Wrap,
                column_gap: px(8),
                row_gap: px(8),
                align_items: AlignItems::Center,
                padding: UiRect::all(px(10)),
                border_radius: BorderRadius::all(px(8)),
                ..default()
            },
            BackgroundColor(palette::SURFACE.with_alpha(0.94)),
            ToolControls,
            DespawnOnExit(Screen::InGame),
        ))
        .with_children(|root| {
            let tools = ToolId::ORDER.into_iter().map(|tool| {
                let label = match tool {
                    ToolId::Build => "Construção · Q",
                    ToolId::Demolish => "Demolição · E",
                    ToolId::Terrain => "Terreno · T",
                };
                (label, ToolAction::Select(tool))
            });
            for (index, (label, action)) in tools
                .chain([("Usar · Clique / C / RT", ToolAction::Use)])
                .enumerate()
            {
                root.spawn((
                    menu_button(label, font.clone(), MenuButton::Secondary),
                    action,
                    TabIndex(index as i32),
                    observe(on_tool_control),
                ));
            }
            let first_specific = ToolId::ORDER.len() as i32 + 1;
            build::spawn_controls(root, font.clone(), first_specific);
            terrain::spawn_status(root, font.clone());
            root.spawn((
                Text::new("LB/RB troca a ferramenta"),
                TextFont {
                    font: font.clone().into(),
                    font_size: FontSize::Px(14.0),
                    ..default()
                },
                TextColor(palette::TEXT.with_alpha(0.72)),
                Node {
                    width: percent(100),
                    ..default()
                },
            ));
        });
}

fn on_tool_control(event: On<Activate>, buttons: Query<&ToolAction>, mut commands: Commands) {
    if let Ok(&action) = buttons.get(event.entity) {
        commands.trigger(action);
    }
}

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
    match *action {
        ToolAction::Select(tool) => tools.active = tool,
        ToolAction::Cycle { step } => tools.active = tools.active.cycle(step),
        ToolAction::Use => commands.trigger(UseTool(local.player)),
        ToolAction::Adjust => commands.trigger(AdjustTool(local.player)),
    }
}

fn refresh_tool_controls(
    local: Res<LocalSession>,
    players: Query<&Toolbelt>,
    mut previous: Local<Option<(Entity, ToolId)>>,
    mut controls: Query<(&ToolOnly, &mut Node)>,
) {
    let Ok(tools) = players.get(local.player) else {
        return;
    };
    let current = (local.player, tools.active);
    if *previous == Some(current) {
        return;
    }
    *previous = Some(current);
    for (only, node) in &mut controls {
        node.map_unchanged(|node| &mut node.display)
            .set_if_neq(if tools.active == only.0 {
                Display::Flex
            } else {
                Display::None
            });
    }
}

fn update_tool_controls_visibility(
    overlay: Res<State<InGameOverlay>>,
    mut controls: Single<&mut Visibility, With<ToolControls>>,
) {
    let visibility = if *overlay.get() == InGameOverlay::Playing {
        Visibility::Inherited
    } else {
        Visibility::Hidden
    };
    controls.set_if_neq(visibility);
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
