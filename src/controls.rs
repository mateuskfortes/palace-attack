use bevy::{
    ecs::system::SystemParam,
    input::InputSystems,
    prelude::*,
    window::{CursorGrabMode, CursorOptions, PrimaryWindow},
};

pub(crate) struct ControlsPlugin;

#[derive(SystemSet, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) struct SelectGamepad;

impl Plugin for ControlsPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<SelectedGamepad>().add_systems(
            PreUpdate,
            select_gamepad.in_set(SelectGamepad).after(InputSystems),
        );
    }
}

#[derive(Resource, Default)]
struct SelectedGamepad(Option<Entity>);

fn select_gamepad(selected: ResMut<SelectedGamepad>, gamepads: Query<Entity, With<Gamepad>>) {
    if selected.0.is_some_and(|entity| gamepads.contains(entity)) {
        return;
    }
    selected
        .map_unchanged(|selected| &mut selected.0)
        .set_if_neq(gamepads.iter().min());
}

#[derive(SystemParam)]
pub(crate) struct ActiveGamepad<'w, 's> {
    selected: Res<'w, SelectedGamepad>,
    gamepads: Query<'w, 's, &'static Gamepad>,
    window: Query<'w, 's, &'static Window, With<PrimaryWindow>>,
}

impl ActiveGamepad<'_, '_> {
    pub(crate) fn get(&self) -> Option<&Gamepad> {
        if !self.window.single().ok()?.focused {
            return None;
        }
        self.selected
            .0
            .and_then(|entity| self.gamepads.get(entity).ok())
    }

    pub(crate) fn just_pressed(&self, button: GamepadButton) -> bool {
        self.get().is_some_and(|pad| pad.just_pressed(button))
    }
}

pub(crate) fn capture_cursor(cursor: Option<Single<&mut CursorOptions, With<PrimaryWindow>>>) {
    if let Some(cursor) = cursor {
        set_cursor_captured(cursor.into_inner(), true);
    }
}

pub(crate) fn release_cursor(cursor: Option<Single<&mut CursorOptions, With<PrimaryWindow>>>) {
    if let Some(cursor) = cursor {
        set_cursor_captured(cursor.into_inner(), false);
    }
}

pub(crate) fn set_cursor_captured(mut cursor: Mut<CursorOptions>, captured: bool) {
    let grab_mode = if captured {
        CursorGrabMode::Locked
    } else {
        CursorGrabMode::None
    };
    if cursor.grab_mode != grab_mode || cursor.visible == captured {
        cursor.grab_mode = grab_mode;
        cursor.visible = !captured;
    }
}
