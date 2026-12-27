use std::time::Duration;

use bevy::ecs::system::RunSystemOnce;

use crate::gameplay::{
    building::{BuildKind, placement::footprint_for},
    world::grid::{GridPose, GridTurn},
};

use super::*;

fn place(app: &mut App, x: u32, kind: BuildKind, bundle: impl Bundle) -> Entity {
    let mut bundle = Some(bundle);
    app.world_mut()
        .run_system_once(move |mut commands: Commands, mut grid: ResMut<WorldGrid>| {
            grid.place(
                &mut commands,
                footprint_for(kind),
                GridPose {
                    start: UVec3::new(x, 0, 0),
                    turn: GridTurn::Zero,
                },
                kind,
                bundle.take().unwrap(),
            )
            .unwrap()
        })
        .unwrap()
}

fn tick(app: &mut App, ticks: usize) {
    for _ in 0..ticks {
        app.world_mut()
            .resource_mut::<Time<Fixed>>()
            .advance_by(Duration::from_millis(250));
        app.world_mut().run_schedule(FixedUpdate);
    }
}

fn count(app: &App, entity: Entity) -> u32 {
    let inventory = app.world().get::<Inventory>(entity).unwrap();
    (0..inventory.slot_count())
        .filter_map(|index| inventory.slot(index))
        .map(|stack| u32::from(stack.amount()))
        .sum()
}

#[test]
fn unit_flow_respects_direction_through_collectors_and_waits_for_space() {
    let mut app = App::new();
    app.init_resource::<WorldGrid>().add_plugins(plugin);
    app.init_resource::<Time<Fixed>>();

    let mut inventory = Inventory::with_slots(1);
    assert_eq!(inventory.add(ItemId::Wood, 10), 0);
    let source = place(&mut app, 0, BuildKind::Chest, (StorageChest, inventory));
    place(&mut app, 2, BuildKind::Collector, BeltCollector(IVec2::X));
    let first = place(&mut app, 3, BuildKind::Conveyor, ConveyorBelt::new(0));
    let collector = place(&mut app, 4, BuildKind::Collector, BeltCollector(IVec2::X));
    let last = place(&mut app, 5, BuildKind::Conveyor, ConveyorBelt::new(2));
    place(&mut app, 6, BuildKind::Collector, BeltCollector(IVec2::X));

    tick(&mut app, 1);
    assert_eq!(count(&app, source), 9);
    tick(&mut app, 1);
    assert_eq!(count(&app, source), 9);
    tick(&mut app, 30);
    assert!(app.world().get::<TransportLoad>(last).unwrap().is_empty());
    app.world_mut()
        .entity_mut(last)
        .insert(ConveyorBelt::new(0));
    assert!(app.world().get::<TransportLoad>(collector).is_none());

    tick(&mut app, 30);
    let load = |app: &App, entity| {
        app.world()
            .get::<TransportLoad>(entity)
            .unwrap()
            .items
            .len() as u32
    };
    let stored = count(&app, source);
    assert!(stored > 0);
    assert_eq!(stored + load(&app, first) + load(&app, last), 10);
    assert_eq!(
        app.world().get::<TransportLoad>(last).unwrap().items[0].progress,
        1.0
    );

    let mut full = Inventory::with_slots(1);
    assert_eq!(full.add(ItemId::Wood, 99), 0);
    let destination = place(&mut app, 7, BuildKind::Chest, (StorageChest, full));
    tick(&mut app, 10);
    assert_eq!(count(&app, source), stored);
    assert_eq!(count(&app, destination), 99);
    app.world_mut()
        .get_mut::<Inventory>(destination)
        .unwrap()
        .take_one();
    tick(&mut app, 1);
    assert_eq!(count(&app, destination), 99);
    assert_eq!(
        count(&app, source) + load(&app, first) + load(&app, last),
        9
    );
}

#[test]
fn chest_exchange_requires_a_collector() {
    let mut app = App::new();
    app.init_resource::<WorldGrid>().add_plugins(plugin);
    app.init_resource::<Time<Fixed>>();

    let mut inventory = Inventory::with_slots(1);
    assert_eq!(inventory.add(ItemId::Wood, 10), 0);
    let chest = place(&mut app, 0, BuildKind::Chest, (StorageChest, inventory));
    let belt = place(&mut app, 2, BuildKind::Conveyor, ConveyorBelt::new(0));

    tick(&mut app, 8);
    assert_eq!(count(&app, chest), 10);
    assert!(app.world().get::<TransportLoad>(belt).unwrap().is_empty());

    app.world_mut()
        .get_mut::<TransportLoad>(belt)
        .unwrap()
        .receive(ItemId::Wood);
    app.world_mut()
        .entity_mut(belt)
        .insert(ConveyorBelt::new(2));
    tick(&mut app, 8);
    assert_eq!(count(&app, chest), 10);
    assert_eq!(
        app.world().get::<TransportLoad>(belt).unwrap().items.len(),
        1
    );
}
