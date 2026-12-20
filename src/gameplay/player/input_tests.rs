use super::*;

#[test]
fn stick_deadzone_removes_small_input_and_preserves_scaled_input() {
    assert_eq!(apply_deadzone(Vec2::new(0.1, 0.0)), Vec2::ZERO);

    let scaled = apply_deadzone(Vec2::new(0.59, 0.0));
    assert!((scaled.x - 0.5).abs() < 0.001);
    assert_eq!(scaled.y, 0.0);
}

#[test]
fn xbox_sticks_map_forward_and_upward_look_in_expected_directions() {
    assert_eq!(gamepad_movement(Vec2::new(0.0, 1.0)), Vec2::Y);
    assert_eq!(gamepad_look(Vec2::new(0.0, 1.0)), Vec2::NEG_Y);
}
