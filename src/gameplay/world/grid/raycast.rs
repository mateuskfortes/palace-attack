use super::*;

const TERRAIN_BOUNDARY_EPSILON: f32 = 1e-5;

impl WorldGrid {
    pub(crate) fn raycast(
        &self,
        origin: Vec3,
        direction: Vec3,
        max_distance: f32,
    ) -> Option<GridRayHit> {
        let direction = direction.normalize_or_zero();
        if !origin.is_finite()
            || direction == Vec3::ZERO
            || max_distance <= 0.0
            || !max_distance.is_finite()
        {
            return None;
        }

        let local = (origin + Vec3::new(GRID_WIDTH * 0.5, 0.0, GRID_WIDTH * 0.5)) / CELL_SIZE;
        let grid_direction = direction / CELL_SIZE;
        let limits = IVec3::new(GRID_SIDE as i32, GRID_HEIGHT as i32, GRID_SIDE as i32);
        let Some((mut entry, mut normal)) = grid_entry(local, grid_direction, limits, max_distance)
        else {
            return if self.terrain.is_none() {
                self.ground_hit(origin, direction, max_distance)
            } else {
                None
            };
        };
        let mut cell = (local + grid_direction * entry)
            .floor()
            .as_ivec3()
            .clamp(IVec3::ZERO, limits - IVec3::ONE);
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

        while cell.cmpge(IVec3::ZERO).all() && cell.cmplt(limits).all() {
            let axis = if next.x <= next.y && next.x <= next.z {
                0
            } else if next.y <= next.z {
                1
            } else {
                2
            };
            let limit = next[axis].min(max_distance);
            if let Some(hit) = self.construction_hit(
                cell.as_uvec3(),
                normal,
                local.y,
                grid_direction.y,
                entry,
                limit,
            ) {
                return Some(hit);
            }

            if let Some(height) = self.terrain.as_ref().and_then(|terrain| {
                // The stepped cell boundary and the terrain plane can round differently.
                let terrain_limit = if axis == 1 {
                    (limit + TERRAIN_BOUNDARY_EPSILON).min(max_distance)
                } else {
                    limit
                };
                terrain.ray_height(
                    cell.as_uvec3().xz(),
                    origin,
                    direction,
                    entry,
                    terrain_limit,
                )
            }) {
                return Some(GridRayHit {
                    cell: UVec3::new(
                        cell.x as u32,
                        (height / CELL_SIZE).ceil() as u32,
                        cell.z as u32,
                    ),
                    normal: IVec3::Y,
                    entity: None,
                    terrain_y: Some(height),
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

    fn construction_hit(
        &self,
        cell: UVec3,
        entry_face: IVec3,
        origin_y: f32,
        direction_y: f32,
        entry: f32,
        limit: f32,
    ) -> Option<GridRayHit> {
        let occupant = self.occupant(cell)?;
        let normal = construction_hit_normal(
            cell.y,
            occupant.aim_top_fraction,
            entry_face,
            origin_y,
            direction_y,
            entry,
            limit,
        )?;
        Some(GridRayHit {
            cell,
            normal,
            entity: Some(occupant.entity),
            terrain_y: None,
        })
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
            terrain_y: Some(0.0),
        })
    }
}

fn grid_entry(
    origin: Vec3,
    direction: Vec3,
    limits: IVec3,
    max_distance: f32,
) -> Option<(f32, IVec3)> {
    if origin.cmpge(Vec3::ZERO).all() && origin.cmplt(limits.as_vec3()).all() {
        return Some((0.0, IVec3::ZERO));
    }
    let mut entry = 0.0;
    let mut exit = max_distance;
    let mut normal = IVec3::ZERO;
    for axis in 0..3 {
        let position = origin[axis];
        let speed = direction[axis];
        let end = limits[axis] as f32;
        if speed == 0.0 {
            if position < 0.0 || position >= end {
                return None;
            }
            continue;
        }
        let near = -position / speed;
        let far = (end - position) / speed;
        if near.min(far) >= entry {
            entry = near.min(far);
            normal = IVec3::ZERO;
            normal[axis] = if speed > 0.0 { -1 } else { 1 };
        }
        exit = exit.min(near.max(far));
    }
    (exit >= entry).then_some((entry, normal))
}

fn construction_hit_normal(
    cell_y: u32,
    top_fraction: f32,
    entry_face: IVec3,
    origin_y: f32,
    direction_y: f32,
    entry: f32,
    limit: f32,
) -> Option<IVec3> {
    let top = cell_y as f32 + top_fraction;
    if entry_face != IVec3::ZERO && (top_fraction == 1.0 || origin_y + direction_y * entry <= top) {
        return Some(entry_face);
    }

    // The ray can enter the reserved cell before reaching the visible top.
    if direction_y < 0.0 {
        let distance = (top - origin_y) / direction_y;
        return (distance > entry && distance <= limit).then_some(IVec3::Y);
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn downward_aim_hits_flat_terrain_across_ray_steps() {
        let mut terrain = Terrain::test_hill();
        for z in 0..=GRID_SIDE {
            for x in 0..=GRID_SIDE {
                terrain.set_height(UVec2::new(x, z), 0.0);
            }
        }
        let grid = WorldGrid {
            terrain: Some(terrain),
            ..default()
        };
        let origin = Vec3::new(0.35, 1.65, 0.65);
        for step in 0..120 {
            let direction = Vec3::new(step as f32 * 0.013, -1.0, -0.43).normalize();
            let point = origin + direction * (-origin.y / direction.y);
            let expected = WorldGrid::floor_target(point.xz()).unwrap().cell;
            let hit = grid.raycast(origin, direction, 8.0);
            assert_eq!(hit.map(|hit| hit.cell), Some(expected), "{direction:?}");
            assert!(
                grid.raycast(origin, direction, origin.distance(point) - 0.001)
                    .is_none()
            );
        }
    }

    #[test]
    fn low_construction_only_hits_its_side_or_top_within_the_cell_interval() {
        let side = IVec3::NEG_X;
        let top = 0.5;
        assert_eq!(
            construction_hit_normal(0, top, side, 0.75, 0.0, 0.25, 1.25),
            None
        );
        assert_eq!(
            construction_hit_normal(0, top, side, 0.25, 0.0, 0.25, 1.25),
            Some(side)
        );
        assert_eq!(
            construction_hit_normal(0, top, side, 0.75, -0.25, 0.25, 1.0),
            Some(IVec3::Y)
        );
        assert_eq!(
            construction_hit_normal(0, top, side, 0.75, -0.25, 0.25, 0.9),
            None
        );
    }
}
