use bevy::prelude::*;

use crate::{
    gameplay::{
        building::RemoveBuilding,
        player::{ToolId, Toolbelt},
    },
    screens::InGameOverlay,
};

use super::UseTool;

pub(super) fn plugin(app: &mut App) {
    app.add_observer(use_tool);
}

fn use_tool(
    action: On<UseTool>,
    overlay: Res<State<InGameOverlay>>,
    tools: Query<&Toolbelt>,
    mut commands: Commands,
) {
    let player = action.0;
    if *overlay.get() != InGameOverlay::Playing {
        return;
    }
    let Ok(tools) = tools.get(player) else { return };
    if tools.active != ToolId::Demolish {
        return;
    }
    commands.trigger(RemoveBuilding { builder: player });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Resource, Default)]
    struct Removed(Option<Entity>);

    #[test]
    fn demolition_only_emits_while_demolition_is_active() {
        let mut app = App::new();
        app.add_plugins(bevy::state::app::StatesPlugin)
            .init_state::<InGameOverlay>()
            .add_observer(use_tool)
            .add_observer(|event: On<RemoveBuilding>, mut removed: ResMut<Removed>| {
                removed.0 = Some(event.builder);
            })
            .init_resource::<Removed>();
        let player = app.world_mut().spawn(Toolbelt::default()).id();

        app.world_mut().trigger(UseTool(player));
        assert_eq!(app.world().resource::<Removed>().0, None);
        app.world_mut().get_mut::<Toolbelt>(player).unwrap().active = ToolId::Demolish;
        app.world_mut().trigger(UseTool(player));
        app.world_mut().flush();

        assert_eq!(app.world().resource::<Removed>().0, Some(player));
    }
}
