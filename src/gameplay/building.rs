mod construction;
pub(crate) mod placement;

use bevy::prelude::*;

pub(crate) use construction::{PlaceBuilding, RemoveBuilding};

#[cfg(test)]
pub(crate) use construction::tests::construction_app;

#[derive(SystemSet, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) struct ConveyorTopology;

pub(super) fn plugin(app: &mut App) {
    app.add_message::<construction::BeltTopologyChanged>()
        .add_systems(
            Update,
            construction::update_conveyor_segments.in_set(ConveyorTopology),
        )
        .add_observer(construction::place_building)
        .add_observer(construction::remove_building);
}

#[derive(Component, Clone, Copy, Default, PartialEq, Eq)]
pub(crate) enum BuildKind {
    #[default]
    Conveyor,
    Chest,
    Collector,
    WoodCube,
}

impl BuildKind {
    pub(crate) fn label(self) -> &'static str {
        match self {
            Self::Conveyor => "Esteira",
            Self::Chest => "Baú",
            Self::Collector => "Coletor de esteira",
            Self::WoodCube => "Cubo de madeira",
        }
    }

    pub(crate) fn supports_construction(self) -> bool {
        match self {
            Self::WoodCube => true,
            Self::Conveyor | Self::Chest | Self::Collector => false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn demolishing_a_stack_requires_removing_the_supported_piece_first() {
        use bevy::ecs::system::RunSystemOnce;

        use crate::gameplay::{
            factory::inventory::Inventory,
            player::PlayerAim,
            world::grid::{Footprint, GridPose, GridTurn, WorldGrid},
        };

        let mut app = App::new();
        app.init_resource::<WorldGrid>()
            .add_message::<construction::BeltTopologyChanged>()
            .add_observer(construction::remove_building);
        let world = app.world_mut();
        let mut aim = PlayerAim::default();
        aim.pitch = -std::f32::consts::FRAC_PI_2;
        let builder = world.spawn((Transform::from_xyz(0.5, 1.0, 0.5), aim)).id();
        let non_player = world
            .spawn((Transform::from_xyz(0.5, 1.0, 0.5), Inventory::default()))
            .id();
        let base = UVec3::new(16, 0, 16);
        let top = base + UVec3::Y;
        let [support, supported] = world
            .run_system_once(move |mut commands: Commands, mut grid: ResMut<WorldGrid>| {
                let footprint = Footprint::rectangle(UVec3::ONE).unwrap();
                [base, top].map(|start| {
                    grid.place(
                        &mut commands,
                        &footprint,
                        GridPose {
                            start,
                            turn: GridTurn::Zero,
                        },
                        true,
                        BuildKind::WoodCube,
                    )
                    .unwrap()
                })
            })
            .unwrap();

        let remove = |world: &mut World, builder| {
            world.trigger(RemoveBuilding { builder });
            world.flush();
        };
        remove(world, non_player);
        assert_eq!(
            world.resource::<WorldGrid>().entity_at(top),
            Some(supported)
        );

        world.get_mut::<Transform>(builder).unwrap().translation.y = 10.0;
        remove(world, builder);
        assert_eq!(
            world.resource::<WorldGrid>().entity_at(top),
            Some(supported)
        );

        world.get_mut::<Transform>(builder).unwrap().translation.y = 0.0;
        remove(world, builder);
        assert_eq!(world.resource::<WorldGrid>().entity_at(base), Some(support));
        assert_eq!(
            world.resource::<WorldGrid>().entity_at(top),
            Some(supported)
        );

        world.get_mut::<Transform>(builder).unwrap().translation.y = 1.0;
        remove(world, builder);
        assert_eq!(world.resource::<WorldGrid>().entity_at(top), None);
        remove(world, builder);
        let grid = world.resource::<WorldGrid>();
        assert_eq!(grid.entity_at(top), None);
        assert_eq!(grid.entity_at(base), None);
    }

    #[test]
    fn demolition_checks_the_rotated_support_cells() {
        use bevy::ecs::system::RunSystemOnce;

        use crate::gameplay::{
            PLAYER_HEIGHT,
            player::PlayerAim,
            world::grid::{Footprint, GridPose, GridTurn, WorldGrid},
        };

        let (mut app, builder) = construction_app();
        let world = app.world_mut();
        *world.get_mut::<PlayerAim>(builder).unwrap() = PlayerAim::default();
        world.get_mut::<Transform>(builder).unwrap().translation =
            Vec3::new(0.5, 0.5 - PLAYER_HEIGHT, 2.5);

        let required = UVec3::new(16, 0, 16);
        let optional = required + UVec3::Z;
        let top = required + UVec3::Y;
        let machine = world
            .run_system_once(move |mut commands: Commands, mut grid: ResMut<WorldGrid>| {
                let cube = Footprint::rectangle(UVec3::ONE).unwrap();
                for start in [required, optional] {
                    grid.place(
                        &mut commands,
                        &cube,
                        GridPose {
                            start,
                            turn: GridTurn::Zero,
                        },
                        true,
                        BuildKind::WoodCube,
                    )
                    .unwrap();
                }

                let machine = Footprint::rectangle(UVec3::new(2, 1, 1))
                    .unwrap()
                    .with_support_cells(vec![UVec3::ZERO])
                    .unwrap();
                grid.place(
                    &mut commands,
                    &machine,
                    GridPose {
                        start: top,
                        turn: GridTurn::Clockwise90,
                    },
                    false,
                    BuildKind::Collector,
                )
                .unwrap()
            })
            .unwrap();

        // Aim along the floor so the ray hits the blocks beneath the machine.
        world.trigger(RemoveBuilding { builder });
        world.flush();
        assert_eq!(world.resource::<WorldGrid>().entity_at(optional), None);

        world.trigger(RemoveBuilding { builder });
        world.flush();
        let grid = world.resource::<WorldGrid>();
        assert!(grid.entity_at(required).is_some());
        assert_eq!(grid.entity_at(top), Some(machine));
        assert_eq!(grid.entity_at(top + UVec3::Z), Some(machine));
    }
}
