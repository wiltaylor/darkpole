//! A small solid modelling vocabulary. Materials live in the high byte of
//! the paint word. This also keeps the terrain vertex buffer compact.
use bytemuck::{Pod, Zeroable};
use glam::{Mat4, Quat, Vec3, vec3};
use std::f32::consts::TAU;

pub type Paint = u32;
pub const STONE: Paint = 0x01424a53;
pub const BRICK: Paint = 0x01545555;
pub const DARKSTONE: Paint = 0x012b313a;
pub const GRANITE: Paint = 0x017c8081;
pub const PLANK: Paint = 0x02634634;
pub const TIMBER: Paint = 0x02412e25;
pub const OAK: Paint = 0x02896041;
pub const IRON: Paint = 0x03393e46;
pub const BLACK: Paint = 0x03191c23;
pub const STEEL: Paint = 0x0388949c;
pub const GOLD: Paint = 0x04c78f4e;
pub const BRASS: Paint = 0x0496683e;
pub const SNOW: Paint = 0x05d6e1eb;
pub const FROST: Paint = 0x05abbccc;
pub const RED: Paint = 0x06831b22;
pub const WINE: Paint = 0x0654101a;
pub const GREEN: Paint = 0x06255551;
pub const CLOTH: Paint = 0x062b2b32;
pub const LINEN: Paint = 0x06c6b898;
pub const BONE: Paint = 0x07c7b790;
pub const SKIN: Paint = 0x07b4846b;
pub const DEAD: Paint = 0x078e9885;
pub const BARK: Paint = 0x09393230;
pub const ICE: Paint = 0x0a6899b6;
pub const NEEDLE: Paint = 0x0b1e3436;
pub const PINE: Paint = 0x0b2a4645;
pub const LEATHER: Paint = 0x0c4a332b;
pub const ROOF: Paint = 0x0d29333d;
pub const SHINGLE: Paint = 0x0d503133;
pub const GROUND: Paint = 0x08000000;
pub const WINDOW: Paint = 0x10ffa550;
pub const FIRE: Paint = 0x11ff811d;
pub const SOUL: Paint = 0x1174fbe5;
pub const EVIL: Paint = 0x12ff1b0e;
pub const ARCANE: Paint = 0x118985ff;

pub fn shade(c: Paint, t: f32) -> Paint {
    let [r, g, b, m] = c.to_le_bytes();
    let s = |v: u8| (v as f32 * t) as u8;
    u32::from_le_bytes([s(r), s(g), s(b), m])
}

#[repr(C)]
#[derive(Pod, Zeroable, Clone, Copy)]
pub struct Vertex {
    pub pos: Vec3,
    normal: [i8; 4],
    color: [u8; 4],
}
impl Vertex {
    pub fn new(pos: Vec3, normal: Vec3, c: Paint) -> Self {
        let [m, r, g, b] = c.to_be_bytes();
        let [x, y, z] = (normal * 127.).to_array().map(|v| v.round() as i8);
        Self { pos, normal: [x, y, z, 0], color: [r, g, b, m] }
    }
    pub fn layout() -> wgpu::VertexBufferLayout<'static> {
        const ATTR: [wgpu::VertexAttribute; 3] = wgpu::vertex_attr_array![0=>Float32x3,1=>Snorm8x4,2=>Unorm8x4];
        wgpu::VertexBufferLayout {
            array_stride: size_of::<Self>() as _,
            step_mode: wgpu::VertexStepMode::Vertex,
            attributes: &ATTR,
        }
    }
}

#[derive(Default)]
pub struct Mesh {
    pub v: Vec<Vertex>,
    pub idx: Vec<u32>,
    transform: Mat4,
}
impl Mesh {
    pub fn with(&mut self, transform: Mat4, f: impl FnOnce(&mut Self)) {
        let old = self.transform;
        self.transform *= transform;
        f(self);
        self.transform = old;
    }
    pub fn at(&mut self, origin: Vec3, rotation: Quat, f: impl FnOnce(&mut Self)) {
        self.with(Mat4::from_rotation_translation(rotation, origin), f);
    }
    pub fn vertex(&mut self, p: Vec3, n: Vec3, c: Paint) {
        self.v.push(Vertex::new(
            self.transform.transform_point3(p),
            self.transform.transform_vector3(n).normalize_or_zero(),
            c,
        ));
    }
    pub fn tri(&mut self, a: Vec3, b: Vec3, c: Vec3, color: Paint) {
        self.tri_n(a, b, c, (b - a).cross(c - a), color);
    }
    pub fn tri_n(&mut self, a: Vec3, b: Vec3, c: Vec3, n: Vec3, color: Paint) {
        let index = self.v.len() as u32;
        for p in [a, b, c] {
            self.vertex(p, n, color);
        }
        self.idx.extend([index, index + 1, index + 2]);
    }
    pub fn quad_n(&mut self, v: [Vec3; 4], normal: Vec3, c: Paint) {
        let i = self.v.len() as u32;
        for p in v {
            self.vertex(p, normal, c);
        }
        self.idx.extend([i, i + 1, i + 2, i, i + 2, i + 3]);
    }
    pub fn quad(&mut self, v: [Vec3; 4], c: Paint) {
        self.quad_n(v, (v[1] - v[0]).cross(v[2] - v[0]), c);
    }
    pub fn block(&mut self, p: Vec3, size: Vec3, c: Paint) {
        let half = size * 0.5;
        for (n, u, v) in [(Vec3::X, Vec3::Y, Vec3::Z), (Vec3::Y, Vec3::Z, Vec3::X), (Vec3::Z, Vec3::X, Vec3::Y)]
        {
            let (u, v) = (u * half, v * half);
            for s in [-1., 1.] {
                let center = p + n * half * s;
                let u = u * s;
                self.quad_n([center - u - v, center + u - v, center + u + v, center - u + v], n * s, c);
            }
        }
    }
    pub fn rect(&mut self, p: Vec3, w: f32, h: f32, d: f32, c: Paint) {
        self.block(p, vec3(w, h, d), c);
    }
    pub fn beam(&mut self, a: Vec3, b: Vec3, w: f32, d: f32, c: Paint) {
        let v = b - a;
        if v.length_squared() < 0.0000001 {
            return;
        }
        self.at((a + b) * 0.5, Quat::from_rotation_arc(Vec3::Y, v.normalize()), |m| {
            m.rect(Vec3::ZERO, w, v.length(), d, c)
        });
    }
    pub fn tube(&mut self, a: Vec3, b: Vec3, r: f32, t: f32, n: usize, c: Paint) {
        let d = b - a;
        if d.length_squared() < 0.0000001 {
            return;
        }
        self.at(a, Quat::from_rotation_arc(Vec3::Y, d.normalize()), |m| {
            m.frustum(Vec3::ZERO, d.length(), r, t, n, c);
        });
    }
    pub fn cyl(&mut self, p: Vec3, h: f32, r: f32, n: usize, c: Paint) {
        self.frustum(p, h, r, r, n, c);
    }
    pub fn frustum(&mut self, p: Vec3, h: f32, r: f32, t: f32, n: usize, c: Paint) {
        let q = p + Vec3::Y * h;
        let dir = |i: usize| {
            let a = TAU * i as f32 / n as f32;
            vec3(a.cos(), 0., a.sin())
        };
        let mut a = dir(0);
        for i in 1..=n {
            let b = dir(i);
            let (ar, br, at, bt) = (p + a * r, p + b * r, q + a * t, q + b * t);
            if t == 0. {
                self.tri(ar, q, br, c);
            } else if r == 0. {
                self.tri(p, at, bt, c);
            } else {
                self.quad([ar, at, bt, br], c);
            }
            if r != 0. {
                self.tri_n(p, ar, br, -Vec3::Y, c);
            }
            if t != 0. {
                self.tri_n(q, bt, at, Vec3::Y, c);
            }
            a = b;
        }
    }
    /// Faceted ellipsoid with an arbitrary number of horizontal and vertical segments.
    pub fn orb(&mut self, p: Vec3, r: Vec3, n: usize, c: Paint) {
        let k = (n / 2).max(3);
        let mut a = Vec3::X;
        for i in 1..=n {
            let angle = TAU * i as f32 / n as f32;
            let b = vec3(angle.cos(), 0., angle.sin());
            let prev = Vec3::NEG_Y;
            let mut pa = p + r * prev;
            let mut pb = pa;
            for j in 1..=k {
                let y = std::f32::consts::PI * (j as f32 / k as f32 - 0.5);
                let (s, t) = y.sin_cos();
                let na = p + (a * t + Vec3::Y * s) * r;
                let nb = p + (b * t + Vec3::Y * s) * r;
                if j == 1 {
                    self.tri(pa, na, nb, c);
                } else if j == k {
                    self.tri(pa, na, pb, c);
                } else {
                    self.quad([pa, na, nb, pb], c);
                }
                pa = na;
                pb = nb;
            }
            a = b;
        }
    }
    pub fn hoop(&mut self, p: Vec3, axis: Vec3, r: f32, w: f32, segments: usize, c: Paint) {
        self.at(p, Quat::from_rotation_arc(Vec3::Y, axis.normalize()), |m| {
            let mut a = Vec3::X * r;
            for i in 1..=segments {
                let angle = TAU * i as f32 / segments as f32;
                let b = vec3(angle.cos(), 0., angle.sin()) * r;
                m.beam(a, b, w, w, c);
                a = b;
            }
        })
    }
}

pub fn rotate_y(angle: f32) -> Quat {
    Quat::from_rotation_y(-angle)
}
