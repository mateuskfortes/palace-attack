use bevy::{
    input::mouse::MouseScrollUnit,
    input_focus::tab_navigation::TabIndex,
    prelude::*,
    transform::TransformSystems,
    ui_widgets::{Activate, observe},
};

use crate::{
    gameplay::{
        building::{
            BuildKind, PlaceBuilding,
            placement::{selected_placement, target_from_aim},
        },
        player::{BuildToolState, LocalSession, PlayerAim, ToolId, Toolbelt},
        world::grid::{CELL_SIZE, GridDebugLayer, GridPose, PlacementError, WorldGrid},
    },
    screens::{
        InGameOverlay, Screen,
        menu_button::{MenuButton, menu_button},
    },
};

use super::{
    AdjustTool, UseTool,
    layout::{BuildFeedback, ToolPreview},
};

const PIECES: [BuildKind; 5] = [
    BuildKind::Conveyor,
    BuildKind::Chest,
    BuildKind::Collector,
    BuildKind::WoodCube,
    BuildKind::Hopper,
];

#[derive(Clone, Copy, Component, Event)]
pub(super) enum BuildAction {
    Select(BuildKind),
    CyclePiece { step: isize },
}

pub(super) fn plugin(app: &mut App) {
    app.add_observer(apply_build_action)
        .add_observer(rotate)
        .add_observer(use_tool)
        .add_systems(OnEnter(Screen::InGame), spawn_preview)
        .add_systems(
            PostUpdate,
            update_preview
                .in_set(ToolPreview)
                .before(TransformSystems::Propagate)
                .run_if(in_state(Screen::InGame)),
        );
}

pub(super) fn piece_step(
    gamepad: Option<&Gamepad>,
    wheel: impl Iterator<Item = (MouseScrollUnit, f32)>,
) -> isize {
    let scroll_step = wheel
        .filter_map(|(unit, y)| match unit {
            MouseScrollUnit::Line if y != 0.0 => Some(y.signum() as isize),
            MouseScrollUnit::Pixel if y.abs() >= 24.0 => Some(y.signum() as isize),
            _ => None,
        })
        .sum::<isize>()
        .signum();
    let previous = gamepad.is_some_and(|pad| pad.just_pressed(GamepadButton::DPadLeft));
    let next = gamepad.is_some_and(|pad| pad.just_pressed(GamepadButton::DPadRight));
    (isize::from(next) - isize::from(previous) + scroll_step).signum()
}

pub(super) fn spawn_controls(
    root: &mut ChildSpawnerCommands,
    font: Handle<Font>,
    start_index: i32,
) {
    for (index, kind) in PIECES.into_iter().enumerate() {
        root.spawn((
            menu_button(kind.label(), font.clone(), MenuButton::Secondary),
            BuildAction::Select(kind),
            TabIndex(start_index + index as i32),
            observe(on_build_control),
        ))
        .insert(super::layout::selector_style());
    }
}

fn on_build_control(event: On<Activate>, buttons: Query<&BuildAction>, mut commands: Commands) {
    if let Ok(&action) = buttons.get(event.entity) {
        commands.trigger(action);
    }
}

fn apply_build_action(
    action: On<BuildAction>,
    local: Res<LocalSession>,
    overlay: Res<State<InGameOverlay>>,
    tools: Query<&Toolbelt>,
    mut states: Query<&mut BuildToolState>,
) {
    if *overlay.get() != InGameOverlay::Playing {
        return;
    }
    let Ok(tools) = tools.get(local.player) else {
        return;
    };
    if tools.active != ToolId::Build {
        return;
    }
    let Ok(mut state) = states.get_mut(local.player) else {
        return;
    };
    match *action {
        BuildAction::Select(kind) => state.kind = kind,
        BuildAction::CyclePiece { step } => {
            let Some(index) = PIECES.iter().position(|&kind| kind == state.kind) else {
                return;
            };
            let next = (index as isize + step).rem_euclid(PIECES.len() as isize);
            state.kind = PIECES[next as usize];
        }
    }
}

fn rotate(action: On<AdjustTool>, mut players: Query<(&Toolbelt, &mut BuildToolState)>) {
    if let Ok((tools, mut state)) = players.get_mut(action.0)
        && tools.active == ToolId::Build
    {
        state.quarter_turns = (state.quarter_turns + 1) % 4;
        debug!(player = ?action.0, piece = state.kind.label(), turns = state.quarter_turns, "Peça girada");
    }
}

fn use_tool(
    action: On<UseTool>,
    overlay: Res<State<InGameOverlay>>,
    tools: Query<&Toolbelt>,
    states: Query<&BuildToolState>,
    local: Res<LocalSession>,
    previews: Query<&BuildPreview>,
    mut commands: Commands,
) {
    let player = action.0;
    if *overlay.get() != InGameOverlay::Playing || player != local.player {
        return;
    }
    let Ok(tools) = tools.get(player) else { return };
    if tools.active != ToolId::Build {
        return;
    }
    let Ok(state) = states.get(player) else {
        return;
    };
    let Ok(preview) = previews.single() else {
        return;
    };
    let Some((kind, pose)) = preview.shown else {
        debug!(?player, "Colocação ignorada: prévia invisível");
        return;
    };
    if kind != state.kind || pose.turn as u8 != state.quarter_turns {
        debug!(?player, ?pose, "Colocação ignorada: prévia desatualizada");
        return;
    }
    commands.trigger(PlaceBuilding {
        builder: player,
        kind: state.kind,
        quarter_turns: state.quarter_turns,
        expected_pose: Some(pose),
    });
}

#[derive(Resource)]
struct PreviewAssets {
    conveyor: Handle<Mesh>,
    chest: Handle<Mesh>,
    wood_cube: Handle<Mesh>,
    hopper: Handle<Mesh>,
    valid: Handle<StandardMaterial>,
    invalid: Handle<StandardMaterial>,
}

#[derive(Component, Default)]
struct BuildPreview {
    shown: Option<(BuildKind, GridPose)>,
}

fn spawn_preview(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let valid = materials.add(StandardMaterial {
        base_color: Color::srgba(0.24, 0.84, 0.58, 0.42),
        alpha_mode: AlphaMode::Blend,
        unlit: true,
        ..default()
    });
    let invalid = materials.add(StandardMaterial {
        base_color: Color::srgba(0.94, 0.28, 0.30, 0.42),
        alpha_mode: AlphaMode::Blend,
        unlit: true,
        ..default()
    });
    let conveyor = meshes.add(Cuboid::new(0.94, 0.94, 0.94));
    let chest = meshes.add(Cuboid::new(1.94, 1.94, 1.94));
    let wood_cube = meshes.add(Cuboid::new(1.0, 1.0, 1.0));
    let hopper = meshes.add(Cuboid::new(0.94, 0.94, 0.94));
    commands.insert_resource(PreviewAssets {
        conveyor: conveyor.clone(),
        chest,
        wood_cube,
        hopper,
        valid: valid.clone(),
        invalid,
    });
    commands.spawn((
        Name::new("Prévia de construção"),
        BuildPreview::default(),
        Mesh3d(conveyor),
        MeshMaterial3d(valid),
        Transform::default(),
        Visibility::Hidden,
        DespawnOnExit(Screen::InGame),
    ));
}

#[expect(
    clippy::too_many_arguments,
    reason = "Preview pose, validity and debug slice are derived together from the same grid hit"
)]
fn update_preview(
    overlay: Res<State<InGameOverlay>>,
    local: Res<LocalSession>,
    tools: Query<(&Toolbelt, &BuildToolState)>,
    assets: Res<PreviewAssets>,
    grid: Res<WorldGrid>,
    mut debug_layer: ResMut<GridDebugLayer>,
    builders: Query<(&Transform, &PlayerAim), Without<BuildPreview>>,
    mut feedback: Single<&mut Text, With<BuildFeedback>>,
    preview: Single<
        (
            &mut Transform,
            &mut Mesh3d,
            &mut MeshMaterial3d<StandardMaterial>,
            &mut Visibility,
            &mut BuildPreview,
        ),
        With<BuildPreview>,
    >,
) {
    let (mut transform, mut mesh, mut material, mut visibility, mut preview) = preview.into_inner();
    let Ok((tools, state)) = tools.get(local.player) else {
        *preview = BuildPreview::default();
        visibility.set_if_neq(Visibility::Hidden);
        return;
    };
    if tools.active != ToolId::Build || *overlay.get() != InGameOverlay::Playing {
        *preview = BuildPreview::default();
        visibility.set_if_neq(Visibility::Hidden);
        return;
    }
    let target = builders.get(local.player).ok().and_then(|(body, aim)| {
        let (origin, direction) = aim.ray(body);
        target_from_aim(&grid, origin, direction)
    });
    let placement = target.and_then(|hit| selected_placement(state.kind, state.quarter_turns, hit));
    preview.shown = placement.map(|(_, pose)| (state.kind, pose));
    let Some((footprint, pose)) = placement else {
        let message = if target.is_some() {
            "Fora da área de construção"
        } else {
            ""
        };
        set_feedback(&mut feedback, message);
        visibility.set_if_neq(Visibility::Hidden);
        return;
    };
    let mut preview_transform = pose.transform(footprint);
    preview_transform.translation.y += pose.turn.size(footprint.size()).y as f32 * CELL_SIZE * 0.5;
    transform.set_if_neq(preview_transform);
    if debug_layer.0 != pose.start.y {
        debug_layer.0 = pose.start.y;
    }
    let next_mesh = match state.kind {
        BuildKind::Conveyor | BuildKind::Collector => assets.conveyor.clone(),
        BuildKind::Chest => assets.chest.clone(),
        BuildKind::WoodCube => assets.wood_cube.clone(),
        BuildKind::Hopper => assets.hopper.clone(),
    };
    if mesh.0 != next_mesh {
        mesh.0 = next_mesh;
    }
    let (next_material, message) = match grid.validate_placement(footprint, pose, state.kind) {
        Ok(()) => (&assets.valid, ""),
        Err(error) => (
            &assets.invalid,
            match error {
                PlacementError::Occupied => "Espaço ocupado",
                PlacementError::Unsupported => "Falta apoio",
                PlacementError::OutsideGrid => "Fora da área de construção",
                _ => "Posição inválida",
            },
        ),
    };
    trace!(
        piece = state.kind.label(),
        ?pose,
        feedback = message,
        "Prévia de colocação"
    );
    set_feedback(&mut feedback, message);
    if &material.0 != next_material {
        material.0 = next_material.clone();
    }
    visibility.set_if_neq(Visibility::Visible);
}

fn set_feedback(text: &mut Text, message: &str) {
    if text.as_str() != message {
        text.clear();
        text.push_str(message);
    }
}

#[cfg(test)]
pub(super) fn show_test_preview(world: &mut World, kind: BuildKind, pose: GridPose) {
    world.spawn(BuildPreview {
        shown: Some((kind, pose)),
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gameplay::world::grid::GridTurn;

    #[derive(Resource, Default)]
    struct Placed(Option<(Entity, BuildKind, u8, Option<GridPose>)>);

    #[test]
    fn build_tool_keeps_its_state_and_emits_a_player_scoped_command() {
        let mut app = App::new();
        app.add_plugins(bevy::state::app::StatesPlugin)
            .init_state::<InGameOverlay>()
            .add_observer(apply_build_action)
            .add_observer(rotate)
            .add_observer(use_tool)
            .add_observer(|event: On<PlaceBuilding>, mut placed: ResMut<Placed>| {
                placed.0 = Some((
                    event.builder,
                    event.kind,
                    event.quarter_turns,
                    event.expected_pose,
                ));
            })
            .init_resource::<Placed>();
        let player = app
            .world_mut()
            .spawn((Toolbelt::default(), BuildToolState::default()))
            .id();
        app.insert_resource(LocalSession {
            player,
            camera: player,
        });

        app.world_mut()
            .trigger(BuildAction::Select(BuildKind::Chest));
        app.world_mut().trigger(AdjustTool(player));
        app.world_mut().trigger(UseTool(player));
        app.world_mut().flush();
        assert!(app.world().resource::<Placed>().0.is_none());

        let pose = GridPose {
            start: UVec3::ONE,
            turn: GridTurn::Clockwise90,
        };
        show_test_preview(app.world_mut(), BuildKind::Chest, pose);
        app.world_mut().trigger(UseTool(player));
        app.world_mut().flush();
        assert!(
            app.world().resource::<Placed>().0 == Some((player, BuildKind::Chest, 1, Some(pose)))
        );
    }
}
