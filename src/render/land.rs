use super::{gpu::buffer, mesh::*, scene::Scene};
use crate::{math::*, world::*};
use glam::{vec2, vec3};
use std::ops::Range;
use wgpu::{Buffer, BufferUsages as Usage, Device, RenderPass};

const STRIDE: usize = (CELLS + 1) * (CELLS + 1) + 4 * (CELLS + 1);

pub struct Land {
    vertices: Buffer,
    indices: Buffer,
    ranges: [Range<u32>; 4],
}
impl Land {
    pub fn bake(device: &Device, terrain: &Terrain) -> Self {
        let mut vertices = Vec::with_capacity(STRIDE * TILES * TILES);
        let mut indices = vec![];
        let ranges = std::array::from_fn(|lod| {
            let start = indices.len();
            let step = 1 << lod;
            for z in (0..CELLS).step_by(step) {
                for x in (0..CELLS).step_by(step) {
                    let a = (z * (CELLS + 1) + x) as u16;
                    let b = a + step as u16;
                    let c = a + (step * (CELLS + 1)) as u16;
                    let d = c + step as u16;
                    indices.extend([a, c, b, b, c, d]);
                }
            }
            // Skirts hide seams where neighbours use different resolutions.
            for j in 0..4 {
                for k in (0..CELLS).step_by(step) {
                    let a = edge(j, k);
                    let b = edge(j, k + step);
                    let c = ((CELLS + 1) * (CELLS + 1 + j) + k) as u16;
                    let d = c + step as u16;
                    indices.extend([a, c, b, b, c, d]);
                }
            }
            start as u32..indices.len() as u32
        });
        for tile in 0..TILES * TILES {
            let base = vertices.len();
            let origin = tile_origin(tile);
            for k in 0..=CELLS {
                for j in 0..=CELLS {
                    let x = tile % TILES * CELLS + j;
                    let z = tile / TILES * CELLS + k;
                    let p = origin + vec2(j as f32, k as f32) * STEP;
                    let s = terrain.sample(x, z);
                    let dx = terrain.sample(x + 1, z).height - terrain.sample(x.saturating_sub(1), z).height;
                    let dz = terrain.sample(x, z + 1).height - terrain.sample(x, z.saturating_sub(1)).height;
                    let n = vec3(-dx, 2. * STEP, -dz).normalize();
                    let col = GROUND
                        | (((s.road * 255.) as u32) << 16)
                        | (((s.ice * 255.) as u32) << 8)
                        | ((noise(p * 0.043) * 255.) as u32);
                    vertices.push(Vertex::new(p.at(s.height), n, col));
                }
            }
            for j in 0..4 {
                for k in 0..=CELLS {
                    let mut v = vertices[base + edge(j, k) as usize];
                    v.pos.y -= 24.;
                    vertices.push(v);
                }
            }
        }
        Self {
            vertices: buffer(device, &vertices, Usage::VERTEX),
            indices: buffer(device, &indices, Usage::INDEX),
            ranges,
        }
    }
    pub fn draw(&self, pass: &mut RenderPass, scene: &Scene, shadow: bool, webgl: bool) {
        pass.set_vertex_buffer(0, self.vertices.slice(..));
        pass.set_index_buffer(self.indices.slice(..), wgpu::IndexFormat::Uint16);
        for &(idx, lod) in &scene.terrain {
            if !shadow || lod == 0 {
                // WebGL 2 cannot offset indices by a non-zero base vertex.
                let base = if webgl {
                    let offset = idx * STRIDE * size_of::<Vertex>();
                    pass.set_vertex_buffer(0, self.vertices.slice(offset as u64..));
                    0
                } else {
                    (idx * STRIDE) as i32
                };
                pass.draw_indexed(self.ranges[lod].clone(), base, 0..1);
            }
        }
    }
}
fn edge(j: usize, k: usize) -> u16 {
    let n = CELLS + 1;
    (match j {
        0 => k,
        1 => k + n * CELLS,
        2 => k * n,
        _ => k * n + CELLS,
    }) as u16
}
