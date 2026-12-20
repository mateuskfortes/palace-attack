use bevy::prelude::*;
use bevy::{
    animation::AnimationPlayer,
    animation::graph::{AnimationGraph, AnimationGraphHandle, AnimationNodeIndex},
    input_focus::tab_navigation::TabIndex,
    ui_widgets::{Activate, observe},
    world_serialization::WorldInstanceReady,
};
use std::f32::consts::FRAC_PI_2;

use crate::gameplay::{
    factory::{inventory::Inventory, storage::chest},
    world::{
        WalkableSurface,
        grid::{CELL_SIZE, Footprint, GRID_WIDTH, GridPose, GridTurn, WorldGrid},
    },
};

use super::{
    InGameOverlay, Screen,
    menu_button::{MenuButton, menu_button},
};

pub(super) struct InGamePlugin;

impl Plugin for InGamePlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<BuildSelection>()
            .init_resource::<BuildArea>()
            .add_observer(start_conveyor_animation)
            .add_systems(
                OnEnter(Screen::InGame),
                (
                    prepare_conveyor_animation,
                    spawn_test_area,
                    spawn_build_controls,
                    spawn_preview,
                ),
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

#[derive(Resource)]
struct ConveyorAnimation {
    graph: Handle<AnimationGraph>,
    node: AnimationNodeIndex,
}

fn prepare_conveyor_animation(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    mut graphs: ResMut<Assets<AnimationGraph>>,
) {
    let clip = asset_server
        .load(GltfAssetLabel::Animation(0).from_asset("models/final/cozy_conveyor_belt.glb"));
    let (graph, node) = AnimationGraph::from_clip(clip);
    commands.insert_resource(ConveyorAnimation {
        graph: graphs.add(graph),
        node,
    });
}

fn start_conveyor_animation(
    ready: On<WorldInstanceReady>,
    names: Query<&Name>,
    children: Query<&Children>,
    mut players: Query<(Entity, &mut AnimationPlayer)>,
    animation: Res<ConveyorAnimation>,
    mut commands: Commands,
) {
    let Ok(name) = names.get(ready.entity) else {
        return;
    };
    if name.as_str() != "Esteira" {
        return;
    }

    for child in children.iter_descendants(ready.entity) {
        if let Ok((entity, mut player)) = players.get_mut(child) {
            player.play(animation.node).repeat();
            commands
                .entity(entity)
                .insert(AnimationGraphHandle(animation.graph.clone()));
        }
    }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
enum BuildKind {
    #[default]
    Conveyor,
    Chest,
    Collector,
}

impl BuildKind {
    fn previous(self) -> Self {
        match self {
            Self::Conveyor => Self::Collector,
            Self::Chest => Self::Conveyor,
            Self::Collector => Self::Chest,
        }
    }

    fn next(self) -> Self {
        match self {
            Self::Conveyor => Self::Chest,
            Self::Chest => Self::Collector,
            Self::Collector => Self::Conveyor,
        }
    }
}

#[derive(Resource, Default)]
struct BuildSelection {
    kind: BuildKind,
    quarter_turns: u8,
}

#[derive(Resource, Default)]
struct BuildArea(Option<Entity>);

#[derive(Resource)]
struct PreviewAssets {
    conveyor: Handle<Mesh>,
    chest: Handle<Mesh>,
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

fn spawn_test_area(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut grid: ResMut<WorldGrid>,
) {
    let tile_width = GRID_WIDTH / 8.0;
    let tile = meshes.add(Plane3d::default().mesh().size(tile_width, tile_width));
    let tiles = [
        materials.add(Color::srgb_u8(0xDF, 0xDA, 0xD9)),
        materials.add(Color::srgb_u8(0xF2, 0xE9, 0xE1)),
    ];
    let marker = meshes.add(Cylinder::new(0.24, 2.8));
    let marker_material = materials.add(Color::srgb_u8(0x28, 0x69, 0x83));
    let edge = GRID_WIDTH * 0.5;
    let rise: f32 = 1.2;
    let ramp_footprint = Footprint::rectangle(UVec2::new(6, 6)).unwrap();
    let platform_footprint = Footprint::rectangle(UVec2::new(6, 4)).unwrap();
    let ramp_base = ramp_footprint.world_size();
    let ramp_size = Vec2::new(ramp_base.x, ramp_base.y.hypot(rise));
    let platform_size = platform_footprint.world_size();
    let ramp = meshes.add(Plane3d::default().mesh().size(ramp_size.x, ramp_size.y));
    let platform = meshes.add(
        Plane3d::default()
            .mesh()
            .size(platform_size.x, platform_size.y),
    );
    let raised_floor = materials.add(Color::srgb_u8(0x90, 0x7A, 0xA9));

    let area = commands
        .spawn((
            Name::new("Área de teste de caminhada"),
            Transform::default(),
            Visibility::default(),
            DespawnOnExit(Screen::InGame),
        ))
        .with_children(|area| {
            area.spawn((
                DirectionalLight {
                    illuminance: 15_000.0,
                    ..default()
                },
                Transform::from_rotation(Quat::from_euler(EulerRot::YXZ, -0.6, -0.9, 0.0)),
            ));

            area.spawn((
                WalkableSurface {
                    size: Vec2::splat(GRID_WIDTH),
                },
                Transform::default(),
            ));

            area.spawn((
                Name::new("Árvore ornamental"),
                WorldAssetRoot(asset_server.load(
                    GltfAssetLabel::Scene(0).from_asset("models/final/cozy_ornamental_tree.glb"),
                )),
                Transform::from_xyz(6.0, 0.0, -10.0),
            ));

            for x in -4_i32..4 {
                for z in -4_i32..4 {
                    area.spawn((
                        Mesh3d(tile.clone()),
                        MeshMaterial3d(tiles[(x + z).rem_euclid(2) as usize].clone()),
                        Transform::from_xyz(
                            tile_width * (x as f32 + 0.5),
                            0.0,
                            tile_width * (z as f32 + 0.5),
                        ),
                    ));
                }
            }

            for (x, z) in [(-edge, 0.0), (edge, 0.0), (0.0, -edge), (0.0, edge)] {
                area.spawn((
                    Mesh3d(marker.clone()),
                    MeshMaterial3d(marker_material.clone()),
                    Transform::from_xyz(x, 1.4, z),
                ));
            }
        })
        .id();
    commands.insert_resource(BuildArea(Some(area)));

    grid.place(
        &mut commands,
        &ramp_footprint,
        GridPose {
            start: UVec2::new(13, 8),
            turn: GridTurn::Zero,
            height: rise * 0.5,
            local_rotation: Quat::from_rotation_x(rise.atan2(ramp_base.y)),
        },
        (
            ChildOf(area),
            Name::new("Rampa"),
            WalkableSurface { size: ramp_size },
            Mesh3d(ramp),
            MeshMaterial3d(raised_floor.clone()),
        ),
    )
    .expect("a rampa de teste cabe na grade");
    grid.place(
        &mut commands,
        &platform_footprint,
        GridPose {
            start: UVec2::new(13, 4),
            turn: GridTurn::Zero,
            height: rise,
            local_rotation: Quat::IDENTITY,
        },
        (
            ChildOf(area),
            Name::new("Plataforma"),
            WalkableSurface {
                size: platform_size,
            },
            Mesh3d(platform),
            MeshMaterial3d(raised_floor),
        ),
    )
    .expect("a plataforma de teste cabe na grade e não sobrepõe a rampa");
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
                ("Colocar · E / RT", BuildActionKind::Place, 3),
                ("Girar · R / B", BuildActionKind::Rotate, 4),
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
    assets: Res<AssetServer>,
    mut grid: ResMut<WorldGrid>,
    area: Res<BuildArea>,
    camera_parents: Query<&ChildOf, With<Camera3d>>,
    bodies: Query<&Transform, Without<BuildPreview>>,
) {
    let Ok(action) = action.get(event.entity) else {
        return;
    };
    match action.0 {
        BuildActionKind::Select(kind) => selection.kind = kind,
        BuildActionKind::Rotate => selection.quarter_turns = (selection.quarter_turns + 1) % 4,
        BuildActionKind::Place => {
            let Some(area) = area.0 else {
                return;
            };
            let Ok(parent) = camera_parents.single() else {
                return;
            };
            let Ok(body) = bodies.get(parent.parent()) else {
                return;
            };
            let Some((footprint, pose)) = selected_placement(&selection, body) else {
                return;
            };
            let (model, name) = match selection.kind {
                BuildKind::Conveyor => ("models/final/cozy_conveyor_belt.glb", "Esteira"),
                BuildKind::Chest => ("models/final/cozy_storage_chest.glb", "Baú"),
                BuildKind::Collector => (
                    "models/final/factory/logistics/collectors/wooden_belt_collector/wooden_belt_collector.glb",
                    "Coletor de esteira",
                ),
            };
            let scene = GltfAssetLabel::Scene(0).from_asset(model);
            if let Ok(entity) = grid.place(
                &mut commands,
                &footprint,
                pose,
                (
                    ChildOf(area),
                    Name::new(name),
                    WorldAssetRoot(assets.load(scene)),
                ),
            ) && selection.kind == BuildKind::Chest
            {
                commands.entity(entity).insert((
                    chest::StorageChest,
                    Inventory::with_slots(chest::SLOT_COUNT),
                ));
            }
        }
    }
}

fn selected_placement(
    selection: &BuildSelection,
    body: &Transform,
) -> Option<(Footprint, GridPose)> {
    let size = match selection.kind {
        BuildKind::Conveyor => UVec2::ONE,
        BuildKind::Chest => UVec2::splat(2),
        BuildKind::Collector => UVec2::ONE,
    };
    let turn = match selection.quarter_turns {
        0 => GridTurn::Zero,
        1 => GridTurn::Clockwise90,
        2 => GridTurn::Clockwise180,
        _ => GridTurn::Clockwise270,
    };
    let rotated_size = match selection.quarter_turns % 2 {
        0 => size,
        _ => UVec2::new(size.y, size.x),
    };
    let target = body.translation + body.rotation * Vec3::NEG_Z * 2.0;
    let target_cell = (target.xz() + Vec2::splat(GRID_WIDTH * 0.5)) / CELL_SIZE;
    let target_cell = target_cell.floor();
    if !target_cell.cmpge(Vec2::ZERO).all()
        || !target_cell.cmplt(Vec2::splat(GRID_WIDTH / CELL_SIZE)).all()
    {
        return None;
    }
    let Some(start) = target_cell.as_uvec2().checked_sub(rotated_size / 2) else {
        return None;
    };

    Some((
        Footprint::rectangle(size).ok()?,
        GridPose {
            start,
            turn,
            height: 0.0,
            local_rotation: Quat::IDENTITY,
        },
    ))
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
    let conveyor = meshes.add(Plane3d::default().mesh().size(0.94, 0.94));
    let chest = meshes.add(Plane3d::default().mesh().size(1.94, 1.94));
    commands.insert_resource(PreviewAssets {
        conveyor: conveyor.clone(),
        chest,
        valid: valid.clone(),
        invalid,
    });
    commands.spawn((
        Name::new("Prévia de construção"),
        BuildPreview,
        Mesh3d(conveyor),
        MeshMaterial3d(valid),
        Transform::from_xyz(0.0, 0.035, 0.0),
        Visibility::Hidden,
        DespawnOnExit(Screen::InGame),
    ));
}

fn update_preview(
    selection: Res<BuildSelection>,
    assets: Res<PreviewAssets>,
    grid: Res<WorldGrid>,
    camera_parents: Query<&ChildOf, With<Camera3d>>,
    bodies: Query<&Transform, Without<BuildPreview>>,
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
    let Ok(parent) = camera_parents.single() else {
        *visibility = Visibility::Hidden;
        return;
    };
    let Ok(body) = bodies.get(parent.parent()) else {
        *visibility = Visibility::Hidden;
        return;
    };
    let Some((footprint, pose)) = selected_placement(&selection, body) else {
        *visibility = Visibility::Hidden;
        return;
    };
    let size = footprint.world_size();
    let turn = -(selection.quarter_turns as f32) * FRAC_PI_2;
    let center = (pose.start.as_vec2() + Vec2::splat(0.5)) * CELL_SIZE
        + (size - Vec2::ONE) * 0.5 * CELL_SIZE
        - Vec2::splat(GRID_WIDTH * 0.5);
    transform.translation.x = center.x;
    transform.translation.z = center.y;
    transform.rotation = Quat::from_rotation_y(turn);
    mesh.0 = match selection.kind {
        BuildKind::Conveyor | BuildKind::Collector => assets.conveyor.clone(),
        BuildKind::Chest => assets.chest.clone(),
    };
    material.0 = if grid.can_place(&footprint, pose) {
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
