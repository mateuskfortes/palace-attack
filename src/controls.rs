use bevy::{
    ecs::system::SystemParam,
    input::{
        InputSystems,
        mouse::{AccumulatedMouseMotion, AccumulatedMouseScroll},
    },
    prelude::*,
    window::{CursorGrabMode, CursorOptions, PrimaryWindow},
};

pub(crate) struct ControlsPlugin;

#[derive(SystemSet, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) struct SelectGamepad;

impl Plugin for ControlsPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<SelectedGamepad>()
            .init_resource::<PromptDevice>()
            .add_systems(
                PreUpdate,
                select_gamepad.in_set(SelectGamepad).after(InputSystems),
            )
            .add_systems(PreUpdate, update_prompt_device.after(SelectGamepad));
    }
}

#[derive(Clone, Copy, Default, PartialEq, Eq, Resource)]
pub(crate) enum PromptDevice {
    #[default]
    KeyboardMouse,
    Xbox,
}

fn update_prompt_device(
    gamepad: ActiveGamepad,
    keys: Option<Res<ButtonInput<KeyCode>>>,
    mouse: Option<Res<ButtonInput<MouseButton>>>,
    motion: Option<Res<AccumulatedMouseMotion>>,
    scroll: Option<Res<AccumulatedMouseScroll>>,
    mut stick_active: Local<bool>,
    mut device: ResMut<PromptDevice>,
) {
    if !gamepad.window.single().is_ok_and(|window| window.focused) {
        return;
    }
    let pad = gamepad.get();
    let stick_moved = pad.is_some_and(|pad| {
        pad.left_stick()
            .length_squared()
            .max(pad.right_stick().length_squared())
            > 0.35_f32.powi(2)
    });
    let stick_started = stick_moved && !*stick_active;
    *stick_active = stick_moved;

    if pad.is_some_and(|pad| pad.get_just_pressed().next().is_some()) {
        device.set_if_neq(PromptDevice::Xbox);
    } else if pad.is_none()
        || keys.is_some_and(|keys| keys.get_just_pressed().next().is_some())
        || mouse.is_some_and(|mouse| mouse.get_just_pressed().next().is_some())
        || motion.is_some_and(|motion| motion.delta.length_squared() >= 4.0)
        || scroll.is_some_and(|scroll| scroll.delta != Vec2::ZERO)
    {
        device.set_if_neq(PromptDevice::KeyboardMouse);
    } else if stick_started {
        device.set_if_neq(PromptDevice::Xbox);
    }
}

#[derive(Resource, Default)]
struct SelectedGamepad(Option<Entity>);

fn select_gamepad(selected: ResMut<SelectedGamepad>, gamepads: Query<Entity, With<Gamepad>>) {
    if selected.0.is_some_and(|entity| gamepads.contains(entity)) {
        return;
    }
    let previous = selected.0;
    let current = gamepads.iter().min();
    if selected
        .map_unchanged(|selected| &mut selected.0)
        .set_if_neq(current)
    {
        debug!(?previous, ?current, "Controle ativo alterado");
    }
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
        debug!(
            ?grab_mode,
            visible = !captured,
            "Captura do cursor alterada"
        );
        cursor.grab_mode = grab_mode;
        cursor.visible = !captured;
    }
}
