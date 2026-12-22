//! Deterministic sampling shared by the world builder, simulation and renderer.
use glam::{Vec2, Vec3, vec2, vec3};

pub trait Planar {
    fn flat(self) -> Vec2;
}
impl Planar for Vec3 {
    fn flat(self) -> Vec2 {
        vec2(self.x, self.z)
    }
}
pub trait Ground {
    fn at(self, height: f32) -> Vec3;
}
impl Ground for Vec2 {
    fn at(self, height: f32) -> Vec3 {
        vec3(self.x, height, self.y)
    }
}

pub fn heading(yaw: f32) -> Vec2 {
    vec2(yaw.sin(), -yaw.cos())
}
pub fn bearing(v: Vec2) -> f32 {
    v.x.atan2(-v.y)
}
pub fn wrap(a: f32) -> f32 {
    (a + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU) - std::f32::consts::PI
}
pub fn look(yaw: f32, pitch: f32) -> Vec3 {
    (heading(yaw) * pitch.cos()).at(pitch.sin())
}
pub fn smooth(lo: f32, hi: f32, x: f32) -> f32 {
    let t = ((x - lo) / (hi - lo)).clamp(0., 1.);
    t * t * (3. - 2. * t)
}
pub fn mix(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

pub fn hash(mut x: u32) -> u32 {
    x ^= x >> 16;
    x = x.wrapping_mul(0x7feb352d);
    x ^= x >> 15;
    x = x.wrapping_mul(0x846ca68b);
    x ^ (x >> 16)
}
fn lattice(x: i32, z: i32) -> f32 {
    hash((x as u32).wrapping_mul(1973) ^ (z as u32).wrapping_mul(9277)) as f32 / u32::MAX as f32
}
pub fn noise(p: Vec2) -> f32 {
    let i = p.floor().as_ivec2();
    let f = p - p.floor();
    let s = f * f * (Vec2::splat(3.) - 2. * f);
    mix(
        mix(lattice(i.x, i.y), lattice(i.x + 1, i.y), s.x),
        mix(lattice(i.x, i.y + 1), lattice(i.x + 1, i.y + 1), s.x),
        s.y,
    )
}
#[derive(Clone, Debug)]
pub struct Rng(u32);
impl Rng {
    pub fn new(seed: u32) -> Self {
        Self(seed)
    }
    pub fn unit(&mut self) -> f32 {
        self.0 = self.0.wrapping_add(0x9e3779b9);
        (hash(self.0) >> 8) as f32 / 16777216.
    }
    pub fn range(&mut self, l: f32, h: f32) -> f32 {
        mix(l, h, self.unit())
    }
    pub fn index(&mut self, n: usize) -> usize {
        (self.unit() * n as f32) as usize
    }
    pub fn dir(&mut self) -> Vec2 {
        heading(self.unit() * std::f32::consts::TAU)
    }
    pub fn offset(&mut self, r: f32) -> Vec2 {
        self.dir() * (self.unit().sqrt() * r)
    }
    pub fn sphere(&mut self, r: f32) -> Vec3 {
        let z = self.range(-1., 1.);
        (self.dir() * (1. - z * z).sqrt()).at(z) * r
    }
}
/// Distance to a finite 3D sphere along a unit ray.
pub fn ray_sphere(origin: Vec3, dir: Vec3, c: Vec3, r: f32) -> Option<f32> {
    let v = c - origin;
    let along = dir.dot(v);
    let off2 = (v - dir * along).length_squared();
    if off2 > r * r {
        return None;
    }
    let delta = (r * r - off2).sqrt();
    (along + delta >= 0.).then(|| (along - delta).max(0.))
}
