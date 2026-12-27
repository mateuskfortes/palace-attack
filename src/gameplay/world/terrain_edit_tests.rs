use std::f32::consts::FRAC_PI_2;

use bevy::ecs::system::RunSystemOnce;

use super::*;
use crate::gameplay::{
    building::BuildKind,
    world::grid::{Footprint, GridPose, GridTurn},
};

fn area(min: UVec2, max: UVec2, height: f32) -> App {
    let mut app = App::new();
    let mut terrain = Terrain::test_hill();
    for z in min.y..=max.y {
        for x in min.x..=max.x {
            terrain.set_height(UVec2::new(x, z), height);
        }
    }
    app.init_resource::<WorldGrid>()
        .init_resource::<TerrainChanges>()
        .add_observer(apply);
    app.world_mut().resource_mut::<WorldGrid>().terrain = Some(terrain);
    app
}

fn center(cell: UVec2) -> Vec2 {
    Terrain::world_xz(cell) + Vec2::splat(CELL_SIZE * 0.5)
}

fn aimed_player(app: &mut App, cell: UVec2, feet: f32) -> Entity {
    let xz = center(cell);
    let mut aim = PlayerAim::default();
    aim.pitch = -FRAC_PI_2;
    app.world_mut()
        .spawn((
            Transform::from_xyz(xz.x, feet, xz.y),
            aim,
            Toolbelt {
                active: ToolId::Terrain,
            },
        ))
        .id()
}

fn preview(app: &App, player: Entity, direction: TerrainDirection) -> Option<TerrainPreview> {
    let world = app.world();
    let body = world.get::<Transform>(player).unwrap();
    let (origin, aim) = world.get::<PlayerAim>(player).unwrap().ray(body);
    terrain_preview(
        world.resource::<WorldGrid>(),
        origin,
        aim,
        direction,
        std::iter::once(body.translation),
    )
}

fn edit(app: &mut App, player: Entity, direction: TerrainDirection) {
    app.world_mut().trigger(EditTerrain { player, direction });
    app.world_mut().flush();
}

fn grid(app: &App) -> &WorldGrid {
    app.world().resource::<WorldGrid>()
}

fn place(app: &mut App, column: UVec2, y: u32) {
    app.world_mut()
        .run_system_once(move |mut grid: ResMut<WorldGrid>, mut commands: Commands| {
            grid.place(
                &mut commands,
                &Footprint::rectangle(UVec3::ONE).unwrap(),
                GridPose {
                    start: UVec3::new(column.x, y, column.y),
                    turn: GridTurn::Zero,
                },
                BuildKind::Collector,
                (),
            )
            .unwrap();
        })
        .unwrap();
}

#[test]
fn preview_and_edit_use_the_fractional_ray_hit_then_step_at_an_integer() {
    let cell = UVec2::splat(15);
    let mut app = area(cell - UVec2::ONE, cell + UVec2::splat(2), 2.6);
    let player = aimed_player(&mut app, cell, 4.0);
    let lower = preview(&app, player, TerrainDirection::Lower).unwrap();
    let raise = preview(&app, player, TerrainDirection::Raise).unwrap();
    assert_eq!((lower.level, raise.level), (2, 3));
    assert_eq!(lower.blocked, None);

    edit(&mut app, player, TerrainDirection::Lower);
    let terrain = grid(&app).terrain.as_ref().unwrap();
    assert_eq!(terrain.corners(cell), [2.0; 4]);
    assert_eq!(terrain.corners(cell + UVec2::X), [2.0, 2.6, 2.0, 2.6]);
    assert_eq!(
        preview(&app, player, TerrainDirection::Lower)
            .unwrap()
            .level,
        1
    );
    assert_eq!(
        preview(&app, player, TerrainDirection::Raise)
            .unwrap()
            .level,
        3
    );
    assert!(grid(&app).can_place(
        &Footprint::rectangle(UVec3::ONE).unwrap(),
        GridPose {
            start: UVec3::new(cell.x, 2, cell.y),
            turn: GridTurn::Zero
        },
        BuildKind::Collector,
    ));
}

#[test]
fn rays_enter_from_above_and_edits_stop_at_both_height_limits() {
    let cell = UVec2::splat(GRID_SIDE - 1);
    let mut app = area(cell, cell + UVec2::ONE, MAX_LEVEL as f32);
    let player = aimed_player(&mut app, cell, MAX_LEVEL as f32);
    let raise = preview(&app, player, TerrainDirection::Raise).unwrap();
    assert_eq!(raise.level, MAX_LEVEL as u32);
    assert_eq!(raise.blocked, Some(TerrainBlock::Limit));
    edit(&mut app, player, TerrainDirection::Lower);
    assert_eq!(
        grid(&app).terrain_height(center(cell)),
        Some(MAX_LEVEL as f32 - 1.0)
    );

    let cell = UVec2::ZERO;
    let mut app = area(cell, cell + UVec2::ONE, 0.0);
    let player = aimed_player(&mut app, cell, 1.0);
    let lower = preview(&app, player, TerrainDirection::Lower).unwrap();
    assert_eq!((lower.level, lower.blocked), (0, Some(TerrainBlock::Limit)));
    edit(&mut app, player, TerrainDirection::Lower);
    assert_eq!(grid(&app).terrain_height(center(cell)), Some(0.0));
}

#[test]
fn a_neighboring_building_blocks_both_lost_support_and_intersection() {
    let cell = UVec2::splat(16);
    let mut app = area(cell - UVec2::ONE, cell + UVec2::splat(2), 2.0);
    place(&mut app, cell + UVec2::X, 2);
    let player = aimed_player(&mut app, cell, 4.0);
    for direction in [TerrainDirection::Lower, TerrainDirection::Raise] {
        assert_eq!(
            preview(&app, player, direction).unwrap().blocked,
            Some(TerrainBlock::Building)
        );
        edit(&mut app, player, direction);
        assert_eq!(grid(&app).terrain.as_ref().unwrap().corners(cell), [2.0; 4]);
    }
    place(&mut app, cell, 2);
    assert!(preview(&app, player, TerrainDirection::Lower).is_none());
}

#[test]
fn raising_cannot_put_soil_above_a_players_feet() {
    let cell = UVec2::splat(16);
    let mut app = area(cell, cell + UVec2::ONE, 0.0);
    let player = aimed_player(&mut app, cell, 0.5);
    assert_eq!(
        preview(&app, player, TerrainDirection::Raise)
            .unwrap()
            .blocked,
        Some(TerrainBlock::Player)
    );
    edit(&mut app, player, TerrainDirection::Raise);
    assert_eq!(grid(&app).terrain_height(center(cell)), Some(0.0));

    app.world_mut()
        .get_mut::<Transform>(player)
        .unwrap()
        .translation
        .y = REACH;
    assert!(preview(&app, player, TerrainDirection::Raise).is_none());
}
