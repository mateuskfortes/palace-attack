use bevy::prelude::*;

use crate::screens::Screen;

use super::{
    WalkableSurface,
    grid::{Footprint, GRID_WIDTH, GridPose, GridTurn, WorldGrid},
};

#[derive(Resource)]
pub(in crate::gameplay) struct BuildArea(pub(in crate::gameplay) Entity);

pub(super) fn spawn_test_area(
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
                    color: Color::srgb(1.0, 0.93, 0.82),
                    illuminance: 11_000.0,
                    shadow_maps_enabled: true,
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
    commands.insert_resource(BuildArea(area));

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
