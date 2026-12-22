use bevy::{
    input::mouse::{MouseScrollUnit, MouseWheel},
    input_focus::tab_navigation::TabIndex,
    prelude::*,
    ui_widgets::{Activate, observe},
};

use crate::{
    controls::ActiveGamepad,
    gameplay::{
        building::{BuildKind, PlaceBuilding, RemoveBuilding},
        player::{LocalInput, LocalSession, PlayerControls},
    },
    screens::{
        InGameOverlay, Screen,
        menu_button::{MenuButton, menu_button},
        palette,
    },
};

pub(super) fn plugin(app: &mut App) {
    app.add_systems(
        OnEnter(Screen::InGame),
        (reset_selection, spawn_build_controls),
    )
    .add_systems(
        Update,
        (build_hotkeys.after(PlayerControls), refresh_build_controls)
            .chain()
            .run_if(in_state(Screen::InGame))
            .run_if(in_state(InGameOverlay::Playing)),
    )
    .add_systems(
        PostUpdate,
        update_build_controls_visibility.run_if(in_state(Screen::InGame)),
    )
    .add_observer(apply_build_action);
}

#[derive(Resource, Default)]
pub(super) struct BuildSelection {
    pub(super) kind: BuildKind,
    pub(super) quarter_turns: u8,
    pub(super) tool: Tool,
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub(super) enum Tool {
    #[default]
    Build,
    Demolish,
}

impl Tool {
    const ORDER: [Self; 2] = [Self::Build, Self::Demolish];

    fn cycle(self, step: isize) -> Self {
        let index = Self::ORDER.iter().position(|&tool| tool == self).unwrap();
        Self::ORDER[(index as isize + step).rem_euclid(Self::ORDER.len() as isize) as usize]
    }
}

fn reset_selection(mut commands: Commands) {
    commands.insert_resource(BuildSelection::default());
}

#[derive(Clone, Copy, Component, Event)]
enum BuildAction {
    Select(BuildKind),
    SelectTool(Tool),
    CyclePiece { forward: bool },
    Apply,
    Rotate,
}

const BUILD_PIECES: [BuildKind; 4] = [
    BuildKind::Conveyor,
    BuildKind::Chest,
    BuildKind::Collector,
    BuildKind::WoodCube,
];

fn spawn_build_controls(mut commands: Commands, assets: Res<AssetServer>) {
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
            BuildControls,
            DespawnOnExit(Screen::InGame),
        ))
        .with_children(|root| {
            let tools = [
                ("Construção · Q / LB", BuildAction::SelectTool(Tool::Build)),
                (
                    "Demolição · E / RB",
                    BuildAction::SelectTool(Tool::Demolish),
                ),
            ];
            let pieces = BUILD_PIECES.map(|kind| (kind.label(), BuildAction::Select(kind)));
            let actions = [
                ("Usar · Clique / C / RT", BuildAction::Apply),
                ("Girar · R / B", BuildAction::Rotate),
            ];
            for (index, (label, action)) in
                tools.into_iter().chain(pieces).chain(actions).enumerate()
            {
                root.spawn((
                    menu_button(label, font.clone(), MenuButton::Secondary),
                    action,
                    TabIndex(index as i32),
                    observe(on_build_control),
                ));
            }
            root.spawn((
                Text::new("Rodinha ou D-pad troca a peça · Q/E ou LB/RB troca a ferramenta"),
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

fn on_build_control(event: On<Activate>, buttons: Query<&BuildAction>, mut commands: Commands) {
    if let Ok(&action) = buttons.get(event.entity) {
        commands.trigger(action);
    }
}

fn apply_build_action(
    action: On<BuildAction>,
    mut selection: ResMut<BuildSelection>,
    mut commands: Commands,
    overlay: Res<State<InGameOverlay>>,
    local: Option<Res<LocalSession>>,
) {
    if *overlay.get() != InGameOverlay::Playing {
        return;
    }
    match *action {
        BuildAction::CyclePiece { forward } if selection.tool == Tool::Build => {
            if let Some(index) = BUILD_PIECES.iter().position(|&kind| kind == selection.kind) {
                let step = if forward { 1 } else { -1 };
                let next = (index as isize + step).rem_euclid(BUILD_PIECES.len() as isize);
                selection.kind = BUILD_PIECES[next as usize];
            }
        }
        BuildAction::SelectTool(tool) => selection.tool = tool,
        BuildAction::Select(kind) if selection.tool == Tool::Build => selection.kind = kind,
        BuildAction::Rotate if selection.tool == Tool::Build => {
            selection.quarter_turns = (selection.quarter_turns + 1) % 4;
        }
        BuildAction::Apply => {
            let Some(local) = local else { return };
            match selection.tool {
                Tool::Build => commands.trigger(PlaceBuilding {
                    builder: local.player,
                    kind: selection.kind,
                    quarter_turns: selection.quarter_turns,
                }),
                Tool::Demolish => commands.trigger(RemoveBuilding {
                    builder: local.player,
                }),
            }
        }
        _ => {}
    }
}

#[derive(Component)]
struct BuildControls;

fn refresh_build_controls(
    selection: Res<BuildSelection>,
    mut previous: Local<Option<(Tool, BuildKind)>>,
    mut buttons: Query<(&BuildAction, &mut Node)>,
) {
    let current = (selection.tool, selection.kind);
    if *previous == Some(current) {
        return;
    }
    *previous = Some(current);
    let build = selection.tool == Tool::Build;
    for (action, node) in &mut buttons {
        if matches!(action, BuildAction::Select(_) | BuildAction::Rotate) {
            node.map_unchanged(|node| &mut node.display)
                .set_if_neq(if build { Display::Flex } else { Display::None });
        }
    }
}

fn update_build_controls_visibility(
    overlay: Res<State<InGameOverlay>>,
    mut controls: Single<&mut Visibility, With<BuildControls>>,
) {
    let visibility = if *overlay.get() == InGameOverlay::Playing {
        Visibility::Inherited
    } else {
        Visibility::Hidden
    };
    controls.set_if_neq(visibility);
}

fn build_hotkeys(
    keys: Res<ButtonInput<KeyCode>>,
    mut wheel: MessageReader<MouseWheel>,
    gamepad: ActiveGamepad,
    local: Res<LocalSession>,
    input: Query<&LocalInput>,
    selection: Res<BuildSelection>,
    mut commands: Commands,
) {
    let gamepad = gamepad.get();
    let previous = gamepad.is_some_and(|pad| pad.just_pressed(GamepadButton::LeftTrigger));
    let next = gamepad.is_some_and(|pad| pad.just_pressed(GamepadButton::RightTrigger));
    let step = isize::from(next) - isize::from(previous);
    let tool = match (
        keys.just_pressed(KeyCode::KeyQ),
        keys.just_pressed(KeyCode::KeyE),
    ) {
        (true, false) => Some(Tool::Build),
        (false, true) => Some(Tool::Demolish),
        _ if step != 0 => Some(selection.tool.cycle(step)),
        _ => None,
    };
    if let Some(tool) = tool {
        commands.trigger(BuildAction::SelectTool(tool));
    }
    let scroll_step = wheel
        .read()
        .filter_map(|event| match event.unit {
            MouseScrollUnit::Line if event.y != 0.0 => Some(event.y.signum() as isize),
            MouseScrollUnit::Pixel if event.y.abs() >= 24.0 => Some(event.y.signum() as isize),
            _ => None,
        })
        .sum::<isize>()
        .signum();
    let previous = gamepad.is_some_and(|pad| pad.just_pressed(GamepadButton::DPadLeft));
    let next = gamepad.is_some_and(|pad| pad.just_pressed(GamepadButton::DPadRight));
    let step = isize::from(next) - isize::from(previous) + scroll_step;
    if step != 0 {
        commands.trigger(BuildAction::CyclePiece { forward: step > 0 });
    }
    let actions = [
        (
            keys.just_pressed(KeyCode::KeyR)
                || gamepad.is_some_and(|pad| pad.just_pressed(GamepadButton::East)),
            BuildAction::Rotate,
        ),
        (
            keys.just_pressed(KeyCode::KeyC)
                || input.get(local.player).is_ok_and(|input| input.use_tool)
                || gamepad.is_some_and(|pad| pad.just_pressed(GamepadButton::RightTrigger2)),
            BuildAction::Apply,
        ),
    ];
    for (pressed, action) in actions {
        if pressed {
            commands.trigger(action);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::input::touch::TouchPhase;

    fn app_with_hotkeys() -> App {
        let mut app = App::new();
        app.add_plugins((
            bevy::state::app::StatesPlugin,
            crate::controls::ControlsPlugin,
        ))
        .init_state::<InGameOverlay>()
        .init_resource::<BuildSelection>()
        .init_resource::<ButtonInput<KeyCode>>()
        .add_message::<MouseWheel>()
        .add_observer(apply_build_action)
        .add_systems(Update, build_hotkeys);
        let player = app.world_mut().spawn_empty().id();
        app.insert_resource(LocalSession {
            player,
            camera: player,
        });
        app
    }

    #[test]
    fn only_vertical_scroll_changes_the_selected_piece() {
        let mut app = app_with_hotkeys();
        let window = app.world_mut().spawn_empty().id();
        for (unit, y, expected) in [
            (MouseScrollUnit::Line, 0.0, BuildKind::Conveyor),
            (MouseScrollUnit::Line, -0.0, BuildKind::Conveyor),
            (MouseScrollUnit::Pixel, 0.0, BuildKind::Conveyor),
            (MouseScrollUnit::Pixel, 23.0, BuildKind::Conveyor),
            (MouseScrollUnit::Line, 1.0, BuildKind::Chest),
            (MouseScrollUnit::Pixel, -24.0, BuildKind::Conveyor),
            (MouseScrollUnit::Line, -1.0, BuildKind::WoodCube),
            (MouseScrollUnit::Line, 1.0, BuildKind::Conveyor),
        ] {
            app.world_mut().write_message(MouseWheel {
                unit,
                x: 32.0,
                y,
                window,
                phase: TouchPhase::Moved,
            });
            app.update();
            assert!(
                app.world().resource::<BuildSelection>().kind == expected,
                "{unit:?}, y={y}"
            );
        }
    }

    #[test]
    fn toolbar_activation_dispatches_the_build_action() {
        let mut app = app_with_hotkeys();
        let button = app
            .world_mut()
            .spawn(BuildAction::Select(BuildKind::Collector))
            .observe(on_build_control)
            .id();
        app.world_mut().trigger(Activate { entity: button });
        app.world_mut().flush();

        assert!(app.world().resource::<BuildSelection>().kind == BuildKind::Collector);
    }

    #[test]
    fn hotkeys_rotate_and_use_the_tool_without_toolbar_buttons() {
        let mut app = app_with_hotkeys();
        let player = app.world().resource::<LocalSession>().player;

        #[derive(Resource, Default)]
        struct BuildRequests {
            placed: Option<(Entity, BuildKind, u8)>,
            removed: Option<Entity>,
        }

        app.init_resource::<BuildRequests>()
            .add_observer(
                |event: On<PlaceBuilding>, mut requests: ResMut<BuildRequests>| {
                    requests.placed = Some((event.builder, event.kind, event.quarter_turns));
                },
            )
            .add_observer(
                |event: On<RemoveBuilding>, mut requests: ResMut<BuildRequests>| {
                    requests.removed = Some(event.builder);
                },
            );

        let mut keys = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
        for key in [KeyCode::Digit4, KeyCode::KeyR, KeyCode::KeyC] {
            keys.press(key);
        }
        app.update();
        let placed = app.world().resource::<BuildRequests>().placed.unwrap();
        assert!(placed == (player, BuildKind::Conveyor, 1));

        let mut keys = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
        keys.reset_all();
        for key in [KeyCode::KeyE, KeyCode::KeyC] {
            keys.press(key);
        }
        app.update();
        assert_eq!(
            app.world().resource::<BuildRequests>().removed,
            Some(player)
        );
    }
}
