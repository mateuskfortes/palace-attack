use bevy::{
    input::mouse::{MouseScrollUnit, MouseWheel},
    input_focus::tab_navigation::TabIndex,
    prelude::*,
    ui_widgets::{Activate, observe},
};

use crate::{
    gameplay::{
        building::{
            BuildKind, PlaceBuilding, RemoveBuilding,
            placement::{demolition_target, target_from_aim},
        },
        player::{LocalInput, LocalSession, PlayerControls},
        world::grid::WorldGrid,
    },
    screens::{
        InGameOverlay, Screen,
        menu_button::{MenuButton, menu_button},
        palette,
    },
};

use super::{BuildPreview, aim};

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
    );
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

#[derive(Clone, Copy, Component)]
struct BuildActionComponent(BuildActionKind);

#[derive(Clone, Copy, PartialEq, Eq)]
enum BuildActionKind {
    Select(BuildKind),
    SelectTool(Tool),
    Apply,
    Rotate,
}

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
            for (label, action, index) in [
                (
                    "Construção · Q / LB",
                    BuildActionKind::SelectTool(Tool::Build),
                    0,
                ),
                (
                    "Demolição · E / RB",
                    BuildActionKind::SelectTool(Tool::Demolish),
                    1,
                ),
                (
                    "Esteira · 1",
                    BuildActionKind::Select(BuildKind::Conveyor),
                    2,
                ),
                ("Baú · 2", BuildActionKind::Select(BuildKind::Chest), 3),
                (
                    "Coletor · 3",
                    BuildActionKind::Select(BuildKind::Collector),
                    4,
                ),
                (
                    "Cubo de madeira · 4",
                    BuildActionKind::Select(BuildKind::WoodCube),
                    5,
                ),
                ("Usar · Clique / C / RT", BuildActionKind::Apply, 6),
                ("Girar · R / B", BuildActionKind::Rotate, 7),
            ] {
                root.spawn((
                    menu_button(label, font.clone(), MenuButton::Secondary),
                    BuildActionComponent(action),
                    TabIndex(index),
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

fn on_build_control(
    event: On<Activate>,
    action: Query<&BuildActionComponent>,
    mut selection: ResMut<BuildSelection>,
    mut commands: Commands,
    overlay: Res<State<InGameOverlay>>,
    local: Option<Res<LocalSession>>,
    transforms: Query<&Transform, Without<BuildPreview>>,
    grid: Res<WorldGrid>,
) {
    if *overlay.get() != InGameOverlay::Playing {
        return;
    }
    let Ok(action) = action.get(event.entity) else {
        return;
    };
    match action.0 {
        BuildActionKind::SelectTool(tool) => selection.tool = tool,
        BuildActionKind::Select(kind) if selection.tool == Tool::Build => selection.kind = kind,
        BuildActionKind::Rotate if selection.tool == Tool::Build => {
            selection.quarter_turns = (selection.quarter_turns + 1) % 4;
        }
        BuildActionKind::Apply => {
            let Some(local) = local else { return };
            let Some((origin, direction)) = aim(&local, &transforms) else {
                return;
            };
            match selection.tool {
                Tool::Build => {
                    if let Some(target) = target_from_aim(&grid, origin, direction) {
                        commands.trigger(PlaceBuilding {
                            builder: local.player,
                            target,
                            kind: selection.kind,
                            quarter_turns: selection.quarter_turns,
                        });
                    }
                }
                Tool::Demolish => {
                    if let Some(target) = demolition_target(&grid, origin, direction) {
                        commands.trigger(RemoveBuilding {
                            builder: local.player,
                            target,
                        });
                    }
                }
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
    mut buttons: Query<(&BuildActionComponent, &mut Node)>,
) {
    let current = (selection.tool, selection.kind);
    if *previous == Some(current) {
        return;
    }
    *previous = Some(current);
    let build = selection.tool == Tool::Build;
    for (action, node) in &mut buttons {
        if matches!(
            action.0,
            BuildActionKind::Select(_) | BuildActionKind::Rotate
        ) {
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
    gamepads: Query<&Gamepad>,
    local: Res<LocalSession>,
    input: Query<&LocalInput>,
    mut selection: ResMut<BuildSelection>,
    mut commands: Commands,
    controls: Query<(Entity, &BuildActionComponent)>,
) {
    let gamepad = gamepads.iter().next();
    let previous = gamepad.is_some_and(|pad| pad.just_pressed(GamepadButton::LeftTrigger));
    let next = gamepad.is_some_and(|pad| pad.just_pressed(GamepadButton::RightTrigger));
    let step = isize::from(next) - isize::from(previous);
    match (
        keys.just_pressed(KeyCode::KeyQ),
        keys.just_pressed(KeyCode::KeyE),
    ) {
        (true, false) => selection.tool = Tool::Build,
        (false, true) => selection.tool = Tool::Demolish,
        _ if step != 0 => selection.tool = selection.tool.cycle(step),
        _ => {}
    }
    let scroll_step = wheel
        .read()
        .filter_map(|event| match event.unit {
            MouseScrollUnit::Line => Some(event.y.signum() as isize),
            MouseScrollUnit::Pixel if event.y.abs() >= 24.0 => Some(event.y.signum() as isize),
            MouseScrollUnit::Pixel => None,
        })
        .sum::<isize>()
        .signum();
    if selection.tool == Tool::Build {
        let previous = gamepad.is_some_and(|pad| pad.just_pressed(GamepadButton::DPadLeft));
        let next = gamepad.is_some_and(|pad| pad.just_pressed(GamepadButton::DPadRight));
        let step = isize::from(next) - isize::from(previous) + scroll_step;
        if step > 0 {
            selection.kind = selection.kind.next();
        } else if step < 0 {
            selection.kind = selection.kind.previous();
        }
    }
    let actions = [
        (
            keys.just_pressed(KeyCode::Digit1),
            BuildActionKind::Select(BuildKind::Conveyor),
        ),
        (
            keys.just_pressed(KeyCode::Digit2),
            BuildActionKind::Select(BuildKind::Chest),
        ),
        (
            keys.just_pressed(KeyCode::Digit3),
            BuildActionKind::Select(BuildKind::Collector),
        ),
        (
            keys.just_pressed(KeyCode::Digit4),
            BuildActionKind::Select(BuildKind::WoodCube),
        ),
        (
            keys.just_pressed(KeyCode::KeyR)
                || gamepad.is_some_and(|pad| pad.just_pressed(GamepadButton::East)),
            BuildActionKind::Rotate,
        ),
        (
            keys.just_pressed(KeyCode::KeyC)
                || input.get(local.player).is_ok_and(|input| input.use_tool)
                || gamepad.is_some_and(|pad| pad.just_pressed(GamepadButton::RightTrigger2)),
            BuildActionKind::Apply,
        ),
    ];
    for (pressed, action) in actions {
        if pressed
            && let Some((entity, _)) = controls.iter().find(|(_, candidate)| candidate.0 == action)
        {
            commands.trigger(Activate { entity });
        }
    }
}
