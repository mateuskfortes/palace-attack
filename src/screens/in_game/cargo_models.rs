use std::collections::HashMap;

use bevy::prelude::*;

use crate::gameplay::{
    factory::logistics::{
        belts::{ConveyorBelt, MODEL_HEIGHT},
        flow::TransportLoad,
    },
    world::grid::CELL_SIZE,
};

const CARGO_SIZE: f32 = 0.20;

#[derive(Resource)]
struct WoodVisual(Handle<Mesh>, Handle<StandardMaterial>);

#[derive(Component)]
struct CargoModel;

pub(super) fn plugin(app: &mut App) {
    app.add_systems(Startup, load_wood)
        .add_systems(Update, sync_cargo);
}

fn load_wood(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    commands.insert_resource(WoodVisual(
        meshes.add(Cuboid::new(CARGO_SIZE, CARGO_SIZE, CARGO_SIZE)),
        materials.add(StandardMaterial {
            base_color: Color::srgb(0.66, 0.38, 0.19),
            perceptual_roughness: 0.9,
            ..default()
        }),
    ));
}

fn sync_cargo(
    mut commands: Commands,
    wood: Res<WoodVisual>,
    carriers: Query<
        (Entity, &Transform, &TransportLoad, Option<&ConveyorBelt>),
        Without<CargoModel>,
    >,
    mut transforms: Query<&mut Transform, With<CargoModel>>,
    mut visuals: Local<HashMap<Entity, Vec<Entity>>>,
) {
    visuals.retain(|carrier, models| {
        if carriers
            .get(*carrier)
            .is_ok_and(|(_, _, load, _)| !load.is_empty())
        {
            return true;
        }
        for &model in models.iter() {
            commands.entity(model).try_despawn();
        }
        false
    });
    for (carrier, transform, load, belt) in &carriers {
        if load.is_empty() {
            continue;
        }
        let models = visuals.entry(carrier).or_default();
        let mut count = 0;
        for (index, (_, progress)) in load.progress().enumerate() {
            let translation = transform.translation + cargo_offset(belt, progress);
            if let Some(&model) = models.get(index) {
                if let Ok(mut transform) = transforms.get_mut(model) {
                    transform.translation = translation;
                }
            } else {
                models.push(
                    commands
                        .spawn((
                            CargoModel,
                            Mesh3d(wood.0.clone()),
                            MeshMaterial3d(wood.1.clone()),
                            Transform::from_translation(translation),
                        ))
                        .id(),
                );
            }
            count = index + 1;
        }
        for model in models.drain(count..) {
            commands.entity(model).try_despawn();
        }
    }
}

fn cargo_offset(belt: Option<&ConveyorBelt>, progress: f32) -> Vec3 {
    let Some(belt) = belt else {
        return Vec3::Y * ((1.0 - progress) * (CELL_SIZE - CARGO_SIZE) + CARGO_SIZE * 0.5);
    };
    let edge =
        |direction: IVec2| Vec3::new(direction.x as f32, 0.0, direction.y as f32) * CELL_SIZE * 0.5;
    let start = -edge(belt.input_xz());
    let end = edge(belt.direction_xz);
    let position = start
        .lerp(Vec3::ZERO, progress)
        .lerp(Vec3::ZERO.lerp(end, progress), progress);
    position + Vec3::Y * (MODEL_HEIGHT + CARGO_SIZE * 0.5)
}
