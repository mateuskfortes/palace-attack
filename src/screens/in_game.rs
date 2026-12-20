use bevy::prelude::*;
use bevy::{
    input_focus::tab_navigation::TabIndex,
    ui_widgets::{Activate, observe},
};

use crate::gameplay::{
    building::{
        BuildKind, PlaceBuilding,
        placement::{selected_placement, target_from_aim},
    },
    player::LocalSession,
    world::grid::{CELL_SIZE, GridDebugLayer, WorldGrid},
};

use super::{
    InGameOverlay, Screen,
    menu_button::{MenuButton, menu_button},
};

mod conveyor_animation;

pub(super) struct InGamePlugin;

impl Plugin for InGamePlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<BuildSelection>()
            .add_plugins(conveyor_animation::plugin)
            .add_systems(
                OnEnter(Screen::InGame),
                (spawn_build_controls, spawn_preview),
            )
            .add_systems(
                Update,
                build_hotkeys
                    .run_if(in_state(Screen::InGame))
                    .run_if(in_state(InGameOverlay::Playing)),
            )
            .add_systems(
                PostUpdate,
                update_preview
                    .run_if(in_state(Screen::InGame))
                    .run_if(in_state(InGameOverlay::Playing)),
            );
    }
}

#[derive(Resource, Default)]
struct BuildSelection {
    kind: BuildKind,
    quarter_turns: u8,
}

#[derive(Resource)]
struct PreviewAssets {
    conveyor: Handle<Mesh>,
    chest: Handle<Mesh>,
    wood_cube: Handle<Mesh>,
    valid: Handle<StandardMaterial>,
    invalid: Handle<StandardMaterial>,
}

#[derive(Component)]
struct BuildPreview;

#[derive(Clone, Copy, Component)]
struct BuildActionComponent(BuildActionKind);

#[derive(Clone, Copy, PartialEq, Eq)]
enum BuildActionKind {
    Select(BuildKind),
    Place,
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
                width: px(920),
                flex_direction: FlexDirection::Row,
                flex_wrap: FlexWrap::Wrap,
                column_gap: px(8),
                row_gap: px(8),
                align_items: AlignItems::Center,
                padding: UiRect::all(px(10)),
                border_radius: BorderRadius::all(px(8)),
                ..default()
            },
            BackgroundColor(super::palette::SURFACE.with_alpha(0.94)),
            DespawnOnExit(Screen::InGame),
        ))
        .with_children(|root| {
            for (label, action, index) in [
                (
                    "Esteira · 1",
                    BuildActionKind::Select(BuildKind::Conveyor),
                    0,
                ),
                ("Baú · 2", BuildActionKind::Select(BuildKind::Chest), 1),
                (
                    "Coletor · 3",
                    BuildActionKind::Select(BuildKind::Collector),
                    2,
                ),
                (
                    "Cubo de madeira · 4",
                    BuildActionKind::Select(BuildKind::WoodCube),
                    3,
                ),
                ("Colocar · E / RT", BuildActionKind::Place, 4),
                ("Girar · R / B", BuildActionKind::Rotate, 5),
            ] {
                root.spawn((
                    menu_button(label, font.clone(), MenuButton::Secondary),
                    BuildActionComponent(action),
                    TabIndex(index),
                    observe(on_build_control),
                ));
            }
            root.spawn((
                Text::new("F / X abre o baú · D-pad ◀ / ▶ alterna as construções"),
                TextFont {
                    font: font.clone().into(),
                    font_size: FontSize::Px(14.0),
                    ..default()
                },
                TextColor(super::palette::TEXT.with_alpha(0.72)),
                Node {
                    width: px(880),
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
        BuildActionKind::Select(kind) => selection.kind = kind,
        BuildActionKind::Rotate => selection.quarter_turns = (selection.quarter_turns + 1) % 4,
        BuildActionKind::Place => {
            if let Some(local) = local
                && let Some(target) = construction_target(&local, &transforms, &grid)
            {
                commands.trigger(PlaceBuilding {
                    builder: local.player,
                    target,
                    kind: selection.kind,
                    quarter_turns: selection.quarter_turns,
                });
            }
        }
    }
}

fn construction_target(
    local: &LocalSession,
    transforms: &Query<&Transform, Without<BuildPreview>>,
    grid: &WorldGrid,
) -> Option<crate::gameplay::world::grid::GridRayHit> {
    let [body, camera] = transforms.get_many([local.player, local.camera]).ok()?;
    let origin = body.transform_point(camera.translation);
    let direction = body.rotation * camera.rotation * Vec3::NEG_Z;
    target_from_aim(grid, origin, direction)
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
    let wood_cube = meshes.add(Cuboid::new(0.94, 0.94, 0.94));
    commands.insert_resource(PreviewAssets {
        conveyor: conveyor.clone(),
        chest,
        wood_cube,
        valid: valid.clone(),
        invalid,
    });
    commands.spawn((
        Name::new("Prévia de construção"),
        BuildPreview,
        Mesh3d(conveyor),
        MeshMaterial3d(valid),
        Transform::default(),
        Visibility::Hidden,
        DespawnOnExit(Screen::InGame),
    ));
}

fn update_preview(
    selection: Res<BuildSelection>,
    assets: Res<PreviewAssets>,
    grid: Res<WorldGrid>,
    mut debug_layer: ResMut<GridDebugLayer>,
    local: Res<LocalSession>,
    transforms: Query<&Transform, Without<BuildPreview>>,
    preview: Single<
        (
            &mut Transform,
            &mut Mesh3d,
            &mut MeshMaterial3d<StandardMaterial>,
            &mut Visibility,
        ),
        With<BuildPreview>,
    >,
) {
    let (mut transform, mut mesh, mut material, mut visibility) = preview.into_inner();
    let Some(target) = construction_target(&local, &transforms, &grid) else {
        *visibility = Visibility::Hidden;
        return;
    };
    let Some((footprint, pose)) =
        selected_placement(selection.kind, selection.quarter_turns, target)
    else {
        *visibility = Visibility::Hidden;
        return;
    };
    let mut preview_transform = pose.transform(footprint);
    preview_transform.translation.y += pose.turn.size(footprint.size()).y as f32 * CELL_SIZE * 0.5;
    transform.set_if_neq(preview_transform);
    debug_layer.0 = pose.start.y;
    mesh.0 = match selection.kind {
        BuildKind::Conveyor | BuildKind::Collector => assets.conveyor.clone(),
        BuildKind::Chest => assets.chest.clone(),
        BuildKind::WoodCube => assets.wood_cube.clone(),
    };
    material.0 = if grid.can_place(footprint, pose) {
        assets.valid.clone()
    } else {
        assets.invalid.clone()
    };
    *visibility = Visibility::Visible;
}

fn build_hotkeys(
    keys: Res<ButtonInput<KeyCode>>,
    gamepads: Query<&Gamepad>,
    mut selection: ResMut<BuildSelection>,
    mut commands: Commands,
    controls: Query<(Entity, &BuildActionComponent)>,
) {
    let gamepad = gamepads.iter().next();
    if gamepad.is_some_and(|pad| pad.just_pressed(GamepadButton::DPadLeft)) {
        selection.kind = selection.kind.previous();
    }
    if gamepad.is_some_and(|pad| pad.just_pressed(GamepadButton::DPadRight)) {
        selection.kind = selection.kind.next();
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
            keys.just_pressed(KeyCode::KeyE)
                || gamepad.is_some_and(|pad| pad.just_pressed(GamepadButton::RightTrigger2)),
            BuildActionKind::Place,
        ),
        (
            keys.just_pressed(KeyCode::KeyR)
                || gamepad.is_some_and(|pad| pad.just_pressed(GamepadButton::East)),
            BuildActionKind::Rotate,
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
