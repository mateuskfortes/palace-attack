use bevy::prelude::*;

#[derive(Resource)]
pub(super) struct MovementBounds(pub(super) Rect);

impl MovementBounds {
    pub(super) fn resolve(&self, next: Vec2, radius: f32) -> Vec2 {
        let margin = Vec2::splat(radius).min(self.0.half_size());
        // shortcut: only the rectangular perimeter is solid, add obstacles when the map needs them.
        next.clamp(self.0.min + margin, self.0.max - margin)
    }
}
