use bevy::prelude::*;
use bevy::{
    input_focus::tab_navigation::TabIndex,
    ui_widgets::{Activate, observe},
};

use crate::gameplay::world::{
    WalkableSurface,
    grid::{Footprint, GRID_WIDTH, GridPose, GridTurn, WorldGrid},
};

use super::{
    Screen,
    menu_button::{MenuButton, menu_button},
};

pub(super) struct InGamePlugin;

impl Plugin for InGamePlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<BuildSelection>()
            .init_resource::<BuildArea>()
            .add_systems(
                OnEnter(Screen::InGame),
                (spawn_test_area, spawn_build_controls),
            )
            .add_systems(Update, build_hotkeys.run_if(in_state(Screen::InGame)));
    }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
enum BuildKind {
    #[default]
    Conveyor,
    Chest,
}

#[derive(Resource, Default)]
struct BuildSelection {
    kind: BuildKind,
    quarter_turns: u8,
}

#[derive(Resource, Default)]
struct BuildArea(Option<Entity>);

#[derive(Clone, Copy, Component)]
struct BuildActionComponent(BuildActionKind);

#[derive(Clone, Copy, PartialEq, Eq)]
enum BuildActionKind {
    Conveyor,
    Chest,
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
                flex_direction: FlexDirection::Row,
                column_gap: px(8),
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
                ("Esteira · 1×1", BuildActionKind::Conveyor, 0),
                ("Baú · 2×2", BuildActionKind::Chest, 1),
                ("Colocar · E", BuildActionKind::Place, 2),
                ("Girar · R", BuildActionKind::Rotate, 3),
            ] {
                root.spawn((
                    menu_button(label, font.clone(), MenuButton::Secondary),
                    BuildActionComponent(action),
                    TabIndex(index),
                    observe(on_build_control),
                ));
            }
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
    bodies: Query<&Transform>,
) {
    let Ok(action) = action.get(event.entity) else {
        return;
    };
    match action.0 {
        BuildActionKind::Conveyor => selection.kind = BuildKind::Conveyor,
        BuildActionKind::Chest => selection.kind = BuildKind::Chest,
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
            let direction = body.rotation * Vec3::NEG_Z;
            let target = body.translation + direction * 2.0;
            let target_cell = (target.xz() + Vec2::splat(GRID_WIDTH * 0.5)).floor();
            if !target_cell.cmpge(Vec2::ZERO).all()
                || !target_cell.cmplt(Vec2::splat(GRID_WIDTH)).all()
            {
                return;
            }
            let target_cell = target_cell.as_uvec2();
            let (size, model, name) = match selection.kind {
                BuildKind::Conveyor => {
                    (UVec2::ONE, "models/final/cozy_conveyor_belt.glb", "Esteira")
                }
                BuildKind::Chest => (
                    UVec2::splat(2),
                    "models/final/cozy_storage_chest.glb",
                    "Baú",
                ),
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
            let Some(start) = target_cell.checked_sub(rotated_size / 2) else {
                return;
            };
            let footprint = Footprint::rectangle(size).expect("footprinto válido");
            let scene = GltfAssetLabel::Scene(0).from_asset(model);
            let _ = grid.place(
                &mut commands,
                &footprint,
                GridPose {
                    start,
                    turn,
                    height: 0.0,
                    local_rotation: Quat::IDENTITY,
                },
                (
                    ChildOf(area),
                    Name::new(name),
                    WorldAssetRoot(assets.load(scene)),
                ),
            );
        }
    }
}

fn build_hotkeys(
    keys: Res<ButtonInput<KeyCode>>,
    gamepads: Query<&Gamepad>,
    mut commands: Commands,
    controls: Query<(Entity, &BuildActionComponent)>,
) {
    let gamepad = gamepads.iter().next();
    let actions = [
        (
            keys.just_pressed(KeyCode::Digit1)
                || gamepad.is_some_and(|pad| pad.just_pressed(GamepadButton::DPadLeft)),
            BuildActionKind::Conveyor,
        ),
        (
            keys.just_pressed(KeyCode::Digit2)
                || gamepad.is_some_and(|pad| pad.just_pressed(GamepadButton::DPadRight)),
            BuildActionKind::Chest,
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
