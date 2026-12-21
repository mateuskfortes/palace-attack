use super::*;

impl WorldGrid {
    pub(crate) fn raycast(
        &self,
        origin: Vec3,
        direction: Vec3,
        max_distance: f32,
    ) -> Option<GridRayHit> {
        let direction = direction.normalize_or_zero();
        if direction == Vec3::ZERO || max_distance <= 0.0 || !max_distance.is_finite() {
            return None;
        }

        let local = (origin + Vec3::new(GRID_WIDTH * 0.5, 0.0, GRID_WIDTH * 0.5)) / CELL_SIZE;
        let grid_direction = direction / CELL_SIZE;
        let mut cell = local.floor().as_ivec3();
        let limits = IVec3::new(GRID_SIDE as i32, GRID_HEIGHT as i32, GRID_SIDE as i32);
        let mut step = IVec3::ZERO;
        let mut delta = Vec3::splat(f32::INFINITY);
        let mut next = delta;
        for axis in 0..3 {
            let speed = grid_direction[axis];
            if speed != 0.0 {
                step[axis] = speed.signum() as i32;
                delta[axis] = speed.abs().recip();
                let boundary = cell[axis] + i32::from(speed > 0.0);
                next[axis] = (boundary as f32 - local[axis]) / speed;
            }
        }

        let mut entry = 0.0;
        let mut normal = IVec3::ZERO;
        while cell.cmpge(IVec3::ZERO).all() && cell.cmplt(limits).all() {
            let axis = if next.x <= next.y && next.x <= next.z {
                0
            } else if next.y <= next.z {
                1
            } else {
                2
            };
            let limit = next[axis].min(max_distance);
            if let Some(occupant) = self.occupant(cell.as_uvec3()) {
                let top = cell.y as f32 + occupant.aim_top_fraction;
                let hit_normal = if normal != IVec3::ZERO
                    && (occupant.aim_top_fraction == 1.0
                        || local.y + grid_direction.y * entry <= top)
                {
                    Some(normal)
                } else if grid_direction.y < 0.0 {
                    // The ray can enter the reserved cell before reaching the visible top.
                    let distance = (top - local.y) / grid_direction.y;
                    (distance > entry && distance <= limit).then_some(IVec3::Y)
                } else {
                    None
                };
                if let Some(normal) = hit_normal {
                    return Some(GridRayHit {
                        cell: cell.as_uvec3(),
                        normal,
                        entity: Some(occupant.entity),
                    });
                }
            }

            if let Some(height) = self.terrain.as_ref().and_then(|terrain| {
                terrain.ray_height(cell.as_uvec3().xz(), origin, direction, entry, limit)
            }) {
                return Some(GridRayHit {
                    cell: UVec3::new(
                        cell.x as u32,
                        (height / CELL_SIZE).ceil() as u32,
                        cell.z as u32,
                    ),
                    normal: IVec3::Y,
                    entity: None,
                });
            }

            entry = next[axis];
            if entry > max_distance {
                break;
            }
            cell[axis] += step[axis];
            next[axis] += delta[axis];
            normal = IVec3::ZERO;
            normal[axis] = -step[axis];
        }

        if self.terrain.is_some() {
            return None;
        }
        self.ground_hit(origin, direction, max_distance)
    }

    fn ground_hit(&self, origin: Vec3, direction: Vec3, max_distance: f32) -> Option<GridRayHit> {
        if direction.y >= 0.0 {
            return None;
        }
        let distance = -origin.y / direction.y;
        if !(0.0..=max_distance).contains(&distance) {
            return None;
        }
        Self::floor_target((origin + direction * distance).xz())
    }

    pub(crate) fn floor_target(position: Vec2) -> Option<GridRayHit> {
        let cell = ((position + Vec2::splat(GRID_WIDTH * 0.5)) / CELL_SIZE).floor();
        if !cell.cmpge(Vec2::ZERO).all() || !cell.cmplt(Vec2::splat(GRID_SIDE as f32)).all() {
            return None;
        }
        Some(GridRayHit {
            cell: UVec3::new(cell.x as u32, 0, cell.y as u32),
            normal: IVec3::Y,
            entity: None,
        })
    }
}
