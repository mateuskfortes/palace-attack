use bevy::{
    input_focus::{FocusCause, InputFocus, InputFocusVisible, tab_navigation::TabIndex},
    prelude::*,
};

use crate::controls::ActiveGamepad;

use super::InventorySlot;

pub(super) fn navigate(
    keyboard: Res<ButtonInput<KeyCode>>,
    gamepad: ActiveGamepad,
    slots: Query<(Entity, &InventorySlot, &TabIndex)>,
    mut focus: ResMut<InputFocus>,
    mut visible: ResMut<InputFocusVisible>,
) {
    let mut directions = [
        (KeyCode::ArrowUp, GamepadButton::DPadUp, IVec2::NEG_Y),
        (KeyCode::ArrowDown, GamepadButton::DPadDown, IVec2::Y),
        (KeyCode::ArrowLeft, GamepadButton::DPadLeft, IVec2::NEG_X),
        (KeyCode::ArrowRight, GamepadButton::DPadRight, IVec2::X),
    ]
    .into_iter()
    .filter(|&(key, button, _)| keyboard.just_pressed(key) || gamepad.just_pressed(button));
    let Some((_, _, direction)) = directions.next() else {
        return;
    };
    if directions.next().is_some() {
        return;
    }

    let current = focus.get().and_then(|entity| slots.get(entity).ok());
    let next = if let Some((_, slot, tab)) = current {
        let row = slot.index / slot.columns;
        let column = slot.index % slot.columns;
        let target = slots
            .iter()
            .filter(|(_, candidate, _)| candidate.inventory == slot.inventory)
            .filter(|(_, candidate, _)| {
                let candidate_row = candidate.index / slot.columns;
                let candidate_column = candidate.index % slot.columns;
                if direction.y != 0 {
                    row.checked_add_signed(direction.y as isize) == Some(candidate_row)
                } else {
                    candidate_row == row
                        && column.checked_add_signed(direction.x as isize) == Some(candidate_column)
                }
            })
            .min_by_key(|(_, candidate, _)| column.abs_diff(candidate.index % slot.columns));

        target.or_else(|| {
            if direction.x == 0 {
                return None;
            }
            slots
                .iter()
                .filter(|(_, candidate, candidate_tab)| {
                    Some(candidate.inventory) == slot.transfer_to
                        && (candidate_tab.0 > tab.0) == (direction.x > 0)
                })
                .min_by_key(|(_, candidate, _)| {
                    let candidate_row = candidate.index / candidate.columns;
                    let candidate_column = candidate.index % candidate.columns;
                    let edge_distance = if direction.x > 0 {
                        candidate_column
                    } else {
                        candidate.columns - candidate_column - 1
                    };
                    (row.abs_diff(candidate_row), edge_distance, candidate_row)
                })
        })
    } else {
        slots.iter().min_by_key(|(_, _, tab)| tab.0)
    };

    if let Some((entity, _, _)) = next {
        focus.set(entity, FocusCause::Navigated);
        visible.0 = true;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn arrows_follow_rows_and_cross_to_the_other_panel_at_the_edge() {
        let mut app = App::new();
        app.add_plugins(crate::controls::ControlsPlugin)
            .init_resource::<ButtonInput<KeyCode>>()
            .init_resource::<InputFocus>()
            .init_resource::<InputFocusVisible>()
            .add_systems(Update, navigate);
        let world = app.world_mut();
        let player = world.spawn_empty().id();
        let chest = world.spawn_empty().id();
        let player_slots: Vec<_> = (0..9)
            .map(|index| {
                world
                    .spawn((
                        InventorySlot {
                            inventory: player,
                            transfer_to: Some(chest),
                            index,
                            columns: 3,
                        },
                        TabIndex(index as i32),
                    ))
                    .id()
            })
            .collect();
        let chest_slots: Vec<_> = (0..27)
            .map(|index| {
                world
                    .spawn((
                        InventorySlot {
                            inventory: chest,
                            transfer_to: Some(player),
                            index,
                            columns: 9,
                        },
                        TabIndex((9 + index) as i32),
                    ))
                    .id()
            })
            .collect();
        world
            .resource_mut::<InputFocus>()
            .set(player_slots[1], FocusCause::Navigated);

        for (key, target) in [
            (KeyCode::ArrowDown, player_slots[4]),
            (KeyCode::ArrowRight, player_slots[5]),
            (KeyCode::ArrowRight, chest_slots[9]),
            (KeyCode::ArrowDown, chest_slots[18]),
            (KeyCode::ArrowDown, chest_slots[18]),
            (KeyCode::ArrowLeft, player_slots[8]),
        ] {
            let mut keys = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
            keys.reset_all();
            keys.press(key);
            app.update();
            assert_eq!(app.world().resource::<InputFocus>().get(), Some(target));
        }
    }
}
