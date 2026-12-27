use bevy::{
    image::{ImageAddressMode, ImageLoaderSettings, ImageSampler, ImageSamplerDescriptor},
    prelude::*,
};

use crate::{gameplay::collision::MovementBounds, screens::Screen};

use super::{
    chunks::CHUNK_SIDE,
    grid::{GRID_SIDE, GRID_WIDTH, WorldGrid},
    terrain::Terrain,
    terrain_visuals::TerrainVisuals,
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
    let terrain = Terrain::test_hill();
    let grass_texture = asset_server
        .load_builder()
        .with_settings(|settings: &mut ImageLoaderSettings| {
            let mut sampler = ImageSamplerDescriptor::linear();
            sampler.address_mode_u = ImageAddressMode::Repeat;
            sampler.address_mode_v = ImageAddressMode::Repeat;
            settings.sampler = ImageSampler::Descriptor(sampler);
        })
        .load("textures/world/terrain/meadow/grass_base_color.png");
    let terrain_material = materials.add(StandardMaterial {
        base_color_texture: Some(grass_texture),
        ..default()
    });
    let marker = meshes.add(Cylinder::new(0.24, 2.8));
    let marker_material = materials.add(Color::srgb_u8(0x28, 0x69, 0x83));
    let edge = GRID_WIDTH * 0.5;
    let mut visuals = TerrainVisuals::default();

    let area = commands
        .spawn((
            Name::new("Área de construção"),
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

            let tree_xz = Vec2::new(6.0, -10.0);
            let tree_height = terrain.height_at(tree_xz).unwrap();
            let tree = area
                .spawn((
                    Name::new("Árvore ornamental"),
                    WorldAssetRoot(
                        asset_server.load(
                            GltfAssetLabel::Scene(0)
                                .from_asset("models/final/cozy_ornamental_tree.glb"),
                        ),
                    ),
                    Transform::from_xyz(tree_xz.x, tree_height, tree_xz.y),
                ))
                .id();
            visuals
                .decorations
                .entry(Terrain::locate(tree_xz).unwrap().0)
                .or_default()
                .push((tree, 0.0));

            for z in 0..GRID_SIDE / CHUNK_SIDE {
                for x in 0..GRID_SIDE / CHUNK_SIDE {
                    let chunk = UVec2::new(x, z);
                    let entity = area
                        .spawn((
                            Name::new("Chunk de terreno"),
                            Mesh3d(meshes.add(terrain.chunk_mesh(chunk))),
                            MeshMaterial3d(terrain_material.clone()),
                        ))
                        .id();
                    visuals.chunks.insert(chunk, entity);
                }
            }

            for (x, z) in [(-edge, 0.0), (edge, 0.0), (0.0, -edge), (0.0, edge)] {
                let position = Vec2::new(x, z);
                let height = terrain.height_at(position).unwrap();
                let offset = 1.4;
                let entity = area
                    .spawn((
                        Mesh3d(marker.clone()),
                        MeshMaterial3d(marker_material.clone()),
                        Transform::from_xyz(x, height + offset, z),
                    ))
                    .id();
                visuals
                    .decorations
                    .entry(Terrain::locate(position).unwrap().0)
                    .or_default()
                    .push((entity, offset));
            }
        })
        .id();
    commands.insert_resource(BuildArea(area));
    commands.insert_resource(visuals);
    commands.insert_resource(MovementBounds(Rect::from_center_size(
        Vec2::ZERO,
        Vec2::splat(GRID_WIDTH),
    )));
    grid.terrain = Some(terrain);
}
