use bevy::{
    asset::RenderAssetUsages,
    mesh::{Indices, PrimitiveTopology},
    prelude::*,
};

use super::{
    chunks::CHUNK_SIDE,
    grid::{CELL_SIZE, GRID_SIDE, GRID_WIDTH},
};

const SAMPLE_SIDE: usize = GRID_SIDE as usize + 1;
const GRASS_TEXTURE_TILE_SIZE: f32 = 2.0;

pub(super) struct Terrain {
    heights: Box<[f32]>,
}

impl Terrain {
    pub(super) fn test_hill() -> Self {
        let mut heights = Vec::with_capacity(SAMPLE_SIDE * SAMPLE_SIDE);
        for z in 0..=GRID_SIDE {
            for x in 0..=GRID_SIDE {
                let point = Self::world_xz(UVec2::new(x, z));
                let height = [
                    (Vec2::new(0.0, -9.0), 2.0, 2.5, 9.0),
                    (Vec2::new(-9.0, 8.0), 3.0, 2.0, 8.0),
                    (Vec2::new(9.0, 6.0), 2.0, 1.5, 6.5),
                ]
                .into_iter()
                .map(|(center, peak, plateau, radius)| {
                    Self::rounded_hill(point, center, peak, plateau, radius)
                })
                .fold(0.0, f32::max);
                heights.push(height);
            }
        }
        Self {
            heights: heights.into_boxed_slice(),
        }
    }

    fn rounded_hill(point: Vec2, center: Vec2, peak: f32, plateau: f32, radius: f32) -> f32 {
        let distance = point.distance(center);
        let slope = ((radius - distance) / (radius - plateau)).clamp(0.0, 1.0);
        peak * slope * slope * (3.0 - 2.0 * slope)
    }

    pub(super) fn world_xz(sample: UVec2) -> Vec2 {
        sample.as_vec2() * CELL_SIZE - Vec2::splat(GRID_WIDTH * 0.5)
    }

    fn index(sample: UVec2) -> usize {
        sample.y as usize * SAMPLE_SIDE + sample.x as usize
    }

    pub(super) fn height(&self, sample: UVec2) -> f32 {
        self.heights[Self::index(sample)]
    }

    pub(super) fn set_height(&mut self, sample: UVec2, height: f32) -> bool {
        let current = &mut self.heights[Self::index(sample)];
        if *current == height {
            return false;
        }
        *current = height;
        true
    }

    pub(super) fn samples(cell: UVec2) -> [UVec2; 4] {
        [cell, cell + UVec2::X, cell + UVec2::Y, cell + UVec2::ONE]
    }

    pub(super) fn corners(&self, cell: UVec2) -> [f32; 4] {
        Self::samples(cell).map(|point| self.height(point))
    }

    fn triangles([a, b, c, d]: [f32; 4]) -> [(f32, Vec2); 2] {
        // The mesh splits each cell along the edge between b and c.
        [
            (a, Vec2::new(b - a, c - a)),
            (b + c - d, Vec2::new(d - c, d - b)),
        ]
    }

    pub(super) fn locate(position: Vec2) -> Option<(UVec2, Vec2)> {
        let local = (position + Vec2::splat(GRID_WIDTH * 0.5)) / CELL_SIZE;
        if !local.cmpge(Vec2::ZERO).all() || !local.cmple(Vec2::splat(GRID_SIDE as f32)).all() {
            return None;
        }
        let cell = local.as_uvec2().min(UVec2::splat(GRID_SIDE - 1));
        Some((cell, local - cell.as_vec2()))
    }

    pub(super) fn interpolate(corners: [f32; 4], offset: Vec2) -> f32 {
        let (height, gradient) = Self::triangles(corners)[usize::from(offset.element_sum() > 1.0)];
        height + gradient.dot(offset)
    }

    pub(super) fn height_at(&self, position: Vec2) -> Option<f32> {
        let (cell, offset) = Self::locate(position)?;
        Some(Self::interpolate(self.corners(cell), offset))
    }

    pub(super) fn ray_height(
        &self,
        cell: UVec2,
        origin: Vec3,
        direction: Vec3,
        entry: f32,
        limit: f32,
    ) -> Option<f32> {
        let offset = (origin.xz() - Self::world_xz(cell)) / CELL_SIZE;
        let horizontal = direction.xz() / CELL_SIZE;
        let mut closest = limit;
        let mut hit = None;
        for (index, (height, gradient)) in
            Self::triangles(self.corners(cell)).into_iter().enumerate()
        {
            let approach = direction.y - gradient.dot(horizontal);
            if approach >= 0.0 {
                continue;
            }
            let distance = (height + gradient.dot(offset) - origin.y) / approach;
            if distance < entry || distance > closest {
                continue;
            }
            let diagonal = (offset + horizontal * distance).element_sum();
            if (index == 0 && diagonal <= 1.0) || (index == 1 && diagonal >= 1.0) {
                closest = distance;
                hit = Some(height + gradient.dot(offset + horizontal * distance));
            }
        }
        hit
    }

    pub(super) fn chunk_mesh(&self, chunk: UVec2) -> Mesh {
        let start = chunk * CHUNK_SIDE;
        let side = CHUNK_SIDE + 1;
        let mut positions = Vec::new();
        let mut normals = Vec::new();
        let mut uvs = Vec::new();
        let mut colors = Vec::new();
        let mut indices = Vec::new();
        let meadow_dark = Color::srgb_u8(0x70, 0x8C, 0x60).to_linear();
        let meadow_light = Color::srgb_u8(0xC2, 0xC9, 0x8A).to_linear();
        let soil = Color::srgb_u8(0xA9, 0x86, 0x62).to_linear();
        let stone = Color::srgb_u8(0x9B, 0x94, 0x86).to_linear();
        for z in 0..side {
            for x in 0..side {
                let sample = start + UVec2::new(x, z);
                let xz = Self::world_xz(sample);
                let height = self.height(sample);
                positions.push([xz.x, height, xz.y]);
                uvs.push([
                    xz.x / GRASS_TEXTURE_TILE_SIZE,
                    xz.y / GRASS_TEXTURE_TILE_SIZE,
                ]);
                let slope = [UVec2::X, UVec2::Y].map(|axis| {
                    let before = sample.saturating_sub(axis);
                    let after = (sample + axis).min(UVec2::splat(GRID_SIDE));
                    (self.height(after) - self.height(before))
                        / ((after - before).element_sum() as f32 * CELL_SIZE)
                });
                normals.push(Vec3::new(-slope[0], 1.0, -slope[1]).normalize().to_array());
                let patch = (0.5
                    + 0.5
                        * (xz.x * 0.43 + (xz.y * 0.2).sin()).sin()
                        * (xz.y * 0.37 - (xz.x * 0.17).cos()).cos())
                .clamp(0.0, 1.0);
                let grass = Self::mix_color(meadow_dark, meadow_light, patch * 0.62);
                let soil_mix = (0.32 - height * 0.08 + (0.45 - patch) * 0.12).clamp(0.0, 0.28);
                let rocky_slope = ((slope[0].hypot(slope[1]) - 0.55) * 0.9).clamp(0.0, 0.45);
                let color =
                    Self::mix_color(Self::mix_color(grass, soil, soil_mix), stone, rocky_slope);
                colors.push([color.red, color.green, color.blue, 1.0]);
                if x < CHUNK_SIDE && z < CHUNK_SIDE {
                    let a = z * side + x;
                    let (b, c, d) = (a + 1, a + side, a + side + 1);
                    indices.extend([a, c, b, b, c, d]);
                }
            }
        }

        Mesh::new(
            PrimitiveTopology::TriangleList,
            RenderAssetUsages::default(),
        )
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions)
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
        .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, uvs)
        .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, colors)
        .with_inserted_indices(Indices::U32(indices))
    }

    fn mix_color(from: LinearRgba, to: LinearRgba, amount: f32) -> LinearRgba {
        let amount = amount.clamp(0.0, 1.0);
        LinearRgba::new(
            from.red + (to.red - from.red) * amount,
            from.green + (to.green - from.green) * amount,
            from.blue + (to.blue - from.blue) * amount,
            1.0,
        )
    }
}
