mod construction;
pub(crate) mod placement;

use bevy::prelude::*;

pub(crate) use construction::{BuildingModels, PlaceBuilding, RemoveBuilding};

pub(super) fn plugin(app: &mut App) {
    app.add_message::<construction::BeltTopologyChanged>()
        .add_systems(Startup, construction::load_building_models)
        .add_systems(
            Update,
            (
                construction::update_conveyor_segments,
                construction::attach_loaded_models,
            )
                .chain(),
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

    pub(crate) fn previous(self) -> Self {
        match self {
            Self::Conveyor => Self::WoodCube,
            Self::Chest => Self::Conveyor,
            Self::Collector => Self::Chest,
            Self::WoodCube => Self::Collector,
        }
    }

    pub(crate) fn next(self) -> Self {
        match self {
            Self::Conveyor => Self::Chest,
            Self::Chest => Self::Collector,
            Self::Collector => Self::WoodCube,
            Self::WoodCube => Self::Conveyor,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn build_selection_cycles_through_the_wood_cube_in_both_directions() {
        assert!(BuildKind::Collector.next() == BuildKind::WoodCube);
        assert!(BuildKind::WoodCube.next() == BuildKind::Conveyor);
        assert!(BuildKind::Conveyor.previous() == BuildKind::WoodCube);
        assert!(BuildKind::WoodCube.previous() == BuildKind::Collector);
    }

    #[test]
    fn demolishing_a_stack_requires_removing_the_supported_piece_first() {
        use bevy::ecs::system::RunSystemOnce;

        use crate::gameplay::{
            factory::inventory::Inventory,
            world::grid::{Footprint, GridPose, GridRayHit, GridTurn, WorldGrid},
        };

        let mut app = App::new();
        app.init_resource::<WorldGrid>()
            .add_message::<construction::BeltTopologyChanged>()
            .add_observer(construction::remove_building);
        let world = app.world_mut();
        let builder = world.spawn(Inventory::default()).id();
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

        let remove = |world: &mut World, cell, entity| {
            world.trigger(RemoveBuilding {
                builder,
                target: GridRayHit {
                    cell,
                    entity: Some(entity),
                    normal: IVec3::Y,
                },
            });
            world.flush();
        };
        remove(world, base, support);
        assert_eq!(world.resource::<WorldGrid>().entity_at(base), Some(support));

        remove(world, top, supported);
        remove(world, base, support);
        let grid = world.resource::<WorldGrid>();
        assert_eq!(grid.entity_at(top), None);
        assert_eq!(grid.entity_at(base), None);
    }
}
