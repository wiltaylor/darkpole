//! District light, silhouettes and drifting particles. Groves use the narrow
//! tree footprint. Outcrops replace broad boulders. Drifts fit underfoot.
use super::{Scene, mesh::*};
use crate::{math::*, world::*};
use Biome::*;
use glam::{Quat, Vec2, Vec3, Vec4, vec2, vec3 as v, vec4};
use std::f32::consts::TAU;
const X: Vec3 = Vec3::X;
const Y: Vec3 = Vec3::Y;
const Z: Vec3 = Vec3::Z;
const O: Vec3 = Vec3::ZERO;
const SILVER: Paint = 0x09e2e4dd;
const JET: Paint = 0x011a1722;
const ROSE: Paint = 0x0bba2339;
const THORN: Paint = 0x09571823;
const BRINE: Paint = 0x0a1e857e;
const RUST: Paint = 0x03924b31;
const TEAL: Paint = 0x113adad5;
const AMBER: Paint = 0x11ffc134;
const LIME: Paint = 0x106c8922;
const PALE: Paint = 0x11abe7ff;
const BLOOD: Paint = 0x11e70e29;

/// RGB radiance plus fog density, aurora plus ash, and glacial tint plus
/// exposed mineral deposits. Only the camera samples this field each frame.
pub fn light(p: Vec2) -> [Vec4; 3] {
    let mut blend = [Vec4::ZERO; 3];
    for (b, w) in BIOMES.into_iter().zip(Biome::weights(p)) {
        if w <= 0. {
            continue;
        }
        let colors = match b {
            Lanternwood => {
                [vec4(0.097, 0.184, 0.22, 1.), vec4(0.012, 0.153, 0.108, 0.), vec4(0.96, 1., 1., 0.13)]
            }
            Bloodthorn => {
                [vec4(0.324, 0.073, 0.112, 1.12), vec4(0.228, 0.017, 0.074, 0.), vec4(1.19, 0.9, 0.95, 0.54)]
            }
            Whitebark => {
                [vec4(0.16, 0.219, 0.317, 1.46), vec4(0.058, 0.105, 0.274, 0.), vec4(0.96, 1.04, 1.16, 0.18)]
            }
            Glassfall => {
                [vec4(0.044, 0.235, 0.346, 0.91), vec4(0.006, 0.223, 0.316, 0.), vec4(0.84, 1.12, 1.2, 0.6)]
            }
            Leviathan => {
                [vec4(0.321, 0.23, 0.137, 0.88), vec4(0.24, 0.155, 0.039, 0.), vec4(1.18, 1.08, 0.91, 0.65)]
            }
            Drowned => {
                [vec4(0.047, 0.227, 0.163, 1.54), vec4(0.015, 0.271, 0.103, 0.), vec4(0.83, 1.13, 0.962, 0.52)]
            }
            Basalt => {
                [vec4(0.377, 0.062, 0.022, 1.03), vec4(0.304, 0.036, 0.003, 0.45), vec4(1.18, 0.89, 0.8, 0.65)]
            }
            Foundry => {
                [vec4(0.272, 0.149, 0.092, 1.59), vec4(0.184, 0.065, 0.018, 0.77), vec4(1.08, 1., 0.89, 0.49)]
            }
            Bloom => {
                [vec4(0.138, 0.208, 0.044, 1.27), vec4(0.163, 0.253, 0.023, 0.1), vec4(0.98, 1.12, 0.81, 0.45)]
            }
            Choir => {
                [vec4(0.165, 0.086, 0.347, 1.14), vec4(0.128, 0.033, 0.326, 0.), vec4(1.05, 0.91, 1.21, 0.64)]
            }
            Rookery => {
                [vec4(0.131, 0.185, 0.268, 0.79), vec4(0.041, 0.178, 0.247, 0.), vec4(0.91, 1., 1.13, 0.32)]
            }
            Marrow => {
                [vec4(0.283, 0.128, 0.242, 1.31), vec4(0.208, 0.048, 0.133, 0.), vec4(1.13, 0.917, 1.03, 0.57)]
            }
            Crown => {
                [vec4(0.246, 0.033, 0.067, 1.08), vec4(0.203, 0.008, 0.031, 0.24), vec4(1.03, 0.83, 0.93, 0.8)]
            }
        };
        for (to, color) in blend.iter_mut().zip(colors) {
            *to += color * w;
        }
    }
    blend
}

fn chip(m: &mut Mesh, base: Vec3, tip: Vec3, r: f32, c: Paint, far: bool) {
    let split = base.lerp(tip, 0.72);
    let n = if far { 4 } else { 6 };
    m.tube(base, split, r, r * 0.72, n, c);
    m.tube(split, tip, r * 0.72, 0., n, shade(c, 1.37));
    if !far {
        m.tube(base.lerp(tip, 0.91), tip + Y * 0.07, r * 0.24, 0., 5, SNOW);
    }
}
fn mushroom(m: &mut Mesh, p: Vec3, h: f32, r: f32, far: bool) {
    let n = if far { 5 } else { 10 };
    m.frustum(p - Y * 0.6, h + 0.6, r * 0.32, r * 0.21, n, 0x09706434);
    let neck = p + Y * h;
    m.frustum(neck, r * 0.23, r * 0.25, r, n, LIME);
    m.frustum(neck + Y * r * 0.23, r * 0.51, r * 1.03, r * 0.42, n, 0x0b95841d);
    m.frustum(neck + Y * r * 0.46, r * 0.32, r * 0.82, r * 0.31, n, SNOW);
    if !far {
        for j in 0..10 {
            let d = heading(j as f32 * TAU / 10.).at(0.);
            let q = neck + (d * 0.85 + Y * 0.33) * r;
            m.tube(q, q - Y * r * (0.22 + 0.09 * (j as f32).sin()), r * 0.041, 0., 4, 0x0aabb875);
            m.tube(neck, q, r * 0.038, r * 0.017, 4, 0x0b5e6928);
        }
    }
}

fn boughs(m: &mut Mesh, b: Biome, far: bool) {
    let mut rng = Rng::new(439 + b as u32);
    let (bark, leaf, glow) = match b {
        Bloodthorn => (THORN, ROSE, BLOOD),
        Whitebark => (SILVER, 0x0b789db5, PALE),
        _ => (BARK, 0x0b184441, AMBER),
    };
    let n = if far { 4 } else { 8 };
    let high = if b == Whitebark { 13.3 } else { 9.9 };
    m.frustum(-Y * 1.6, high + 1.6, 0.445, 0.131, n, bark);
    if !far && b == Whitebark {
        for i in 0..41 {
            let d = heading(i as f32 * 2.4).at(0.);
            let k = rng.unit();
            m.rect(
                Y * (k * high) + d * (0.32 - 0.221 * k),
                rng.range(0.07, 0.32),
                rng.range(0.031, 0.135),
                rng.range(0.11, 0.29),
                BARK,
            );
        }
    }
    for i in 0..if far { 6 } else { 12 } {
        let f = i as f32 / if far { 6. } else { 12. };
        let d = heading(2.4 * i as f32).at(0.);
        let side = d.cross(Y);
        let p = Y * (1.9 + f * (high - 2.6));
        let q = p + d * (1.6 - 0.7 * f) + Y * rng.range(0.28, 1.73);
        let tip = q + d * rng.range(0.26, 1.14) + Y * rng.range(0.54, 1.85);
        let split = q + side * (if i % 2 == 0 { 1. } else { -1. }) + Y * 0.95;
        if far {
            m.tri(p - Y * 0.22, tip, p + Y * 0.25, bark);
            m.tri(q - Y * 0.36, tip, split, leaf);
            m.tri(tip - Y * 0.39, tip + d * 0.41, split, SNOW);
            continue;
        }
        m.tube(p, q, 0.18, 0.12, 5, bark);
        m.tube(q, tip, 0.14, 0.012, 5, bark);
        m.tube(q, split, 0.11, 0.026, 5, bark);
        m.tube(p + Y * 0.16, q + Y * 0.12, 0.073, 0.055, 4, SNOW);
        if b == Bloodthorn {
            for j in 0..4 {
                let r = p.lerp(q, (j + 1) as f32 * 0.2);
                m.tube(r, r - Y * 0.68 + d * 0.19, 0.081, 0., 4, ROSE);
            }
        }
        for t in [tip, split] {
            let r = if b == Whitebark { 0.54 } else { 0.83 };
            m.orb(t, v(1., 0.64, 0.79) * r, 5, leaf);
            m.orb(t + Y * (r * 0.32), v(0.88, 0.48, 0.74) * r, 5, SNOW);
            if b == Whitebark {
                for j in -2..=2 {
                    let q = t + side * (j as f32 * 0.135);
                    m.tube(q, q - Y * rng.range(0.52, 2.26), 0.054, 0., 4, shade(ICE, 1.34));
                }
            }
        }
        if i % 3 == 0 {
            let end = q - Y * rng.range(0.52, 1.08);
            m.tube(q, end, 0.029, 0.025, 4, bark);
            m.frustum(end - Y * 0.29, 0.29, 0.126, 0.074, 5, glow);
            m.frustum(end - Y * 0.52, 0.23, 0., 0.126, 5, glow);
            m.cyl(end - Y * 0.163, 0.042, 0.119, 6, BRASS);
        }
    }
}
fn mast(m: &mut Mesh, h: f32, r: f32, far: bool) {
    m.frustum(-Y * 2., h + 2., r, r * 0.49, 6, TIMBER);
    let a = Y * (h - 1.52);
    m.beam(a - X * 2.13 - Y * 0.27, a + X * 2.13 + Y * 0.27, 0.18, 0.22, PLANK);
    for s in [-1., 1.] {
        m.beam(a + X * 1.94 * s + Y * 0.25 * s, Y * h, 0.05, 0.05, LEATHER);
        let lamp = a + X * 2. * s + Y * (s * 0.25 - 1.1);
        m.beam(a + X * 2. * s + Y * 0.25 * s, lamp, 0.045, 0.045, IRON);
        m.cyl(lamp - Y * 0.21, 0.42, 0.16, 6, TEAL);
        m.frustum(lamp + Y * 0.21, 0.17, 0.254, 0.05, 5, BLACK);
    }
    let mut rng = Rng::new(725);
    for j in 0..if far { 3 } else { 8 } {
        let x = j as f32 * if far { 1. } else { 0.377 } - 1.5;
        let a = a + X * x + Y * 0.122 * x + Z * 0.124;
        let end = a - Y * rng.range(1.34, 3.7) + Z * rng.range(0.39, 0.82);
        let width = if far { 1. } else { 0.342 };
        m.quad(
            [a, a + X * width + Y * 0.04, end + X * width + Y * 0.45, end],
            if j % 2 == 0 { GREEN } else { 0x06748674 },
        );
    }
    if !far {
        for i in 0..5 {
            m.cyl(Y * (h * 0.43 + i as f32 * 0.12), 0.074, r * 0.82, 8, OAK);
        }
    }
}
fn tusk(m: &mut Mesh, p: Vec3, d: Vec3, h: f32, far: bool) {
    let elbow = p + (Y * 0.42 + d * 0.33) * h;
    let hook = p + (Y * 0.827 + d * 0.26) * h;
    let tip = p + (Y - d * 0.08) * h;
    let n = if far { 4 } else { 7 };
    m.tube(p, elbow, h * 0.061, h * 0.051, n, BONE);
    m.tube(elbow, hook, h * 0.054, h * 0.036, n, shade(BONE, 1.04));
    m.tube(hook, tip, h * 0.038, 0., n, SILVER);
    if !far {
        m.tube(elbow + Y * 0.23, hook + Y * 0.15, h * 0.027, h * 0.025, 4, SNOW);
        m.tube(hook + Y * 0.18, tip, h * 0.024, 0., 4, SNOW);
    }
}
fn sigil(m: &mut Mesh, p: Vec3, r: f32, glow: Paint) {
    for s in [-1., 1.] {
        m.beam(p + Y * r, p + X * r * 0.6 * s, r * 0.11, r * 0.09, glow);
        m.beam(p - Y * r, p + X * r * 0.6 * s, r * 0.11, r * 0.09, glow);
    }
    m.beam(p - Y * r * 1.4, p + Y * r * 1.4, r * 0.12, r * 0.11, glow);
}

pub fn grove(m: &mut Mesh, b: Biome, far: bool) {
    match b {
        Lanternwood | Bloodthorn | Whitebark => boughs(m, b, far),
        Glassfall => chip(m, -Y * 1.5, Y * 8.5 + X * 0.51, 0.57, ICE, far),
        Leviathan => {
            m.frustum(-Y, 5.3, 0.48, 0.39, 5, BONE);
            tusk(m, Y * 3.9, X, 4.8, far);
            if !far {
                tusk(m, Y * 1.6, -X, 3.8, far);
            }
        }
        Drowned => mast(m, 9.1, 0.44, far),
        Basalt => {
            m.frustum(-Y, 9., 0.55, 0.37, 5, JET);
            m.frustum(Y * 7.9, 0.19, 0.43, 0.38, 5, SNOW);
            m.beam(Z * 0.42 + Y * 4.8, Z * 0.33 + Y * 7.6, 0.08, 0.07, FIRE);
            if !far {
                chip(m, Y * 2., X * 1.24 + Y * 6., 0.396, JET, false);
            }
        }
        Foundry => {
            m.cyl(-Y, 9., 0.339, 6, RUST);
            m.cyl(Y * 7.86, 0.33, 0.44, 6, IRON);
            m.cyl(Y * 8.193, 0.08, 0.42, 6, SNOW);
            m.rect(Y * 6.65, 3., 0.25, 0.36, IRON);
            for s in [-1., 1.] {
                m.beam(Y * 5.2, Y * 6.6 + X * s * 1.37, 0.136, 0.19, RUST);
                if !far {
                    m.cyl(Y * 6.72 + X * 1.29 * s, 0.45, 0.137, 5, STEEL);
                }
            }
        }
        Bloom => {
            mushroom(m, O, 7.35, 1.94, far);
            if !far {
                mushroom(m, X * 0.46, 4.62, 1.17, false);
                mushroom(m, -X * 0.33, 2.77, 0.69, false);
            }
        }
        Choir => {
            m.rect(Y * 3.4, 0.68, 9., 0.64, 0x01362d54);
            m.frustum(Y * 7.8, 1.35, 0.45, 0., 4, FROST);
            if !far {
                for s in [-1., 1.] {
                    sigil(m, Y * 5. + Z * 0.343 * s, 0.45, ARCANE);
                    m.cyl(Y * (4.99 + 1.2 * s), 0.136, 0.54, 6, BRASS);
                }
            }
        }
        Rookery => {
            m.frustum(-Y * 1.4, 9., 0.48, 0.32, 5, DARKSTONE);
            m.orb(Y * 7.27, v(1.38, 0.55, 1.), 5, STONE);
            m.orb(Y * 7.66, v(1.21, 0.45, 0.92), 5, SNOW);
        }
        Marrow => {
            m.rect(Y * 3.61, 0.619, 9.4, 0.52, DARKSTONE);
            m.rect(Y * 6., 3.41, 0.68, 0.57, DARKSTONE);
            m.rect(Y * 6.41, 3.49, 0.18, 0.68, SNOW);
            m.rect(Y * 8.36, 0.69, 0.19, 0.61, SNOW);
            if !far {
                m.hoop(Y * 6., Z, 1.15, 0.18, 12, GRANITE);
            }
        }
        Crown => {
            m.frustum(-Y, 9., 0.52, 0.24, 6, BLACK);
            m.frustum(Y * 8., 1.98, 0.42, 0., 6, EVIL);
            m.cyl(Y * 7.75, 0.36, 0.51, 6, GOLD);
        }
    }
}

fn chimney(m: &mut Mesh, far: bool) {
    let n = if far { 6 } else { 11 };
    m.frustum(-Y * 1.54, 6., 2.11, 1.37, n, RUST);
    m.frustum(Y * 4.45, 6., 1.39, 1.14, n, IRON);
    for h in [1.71, 4.18, 8.36, 10.18] {
        m.cyl(Y * h, 0.38, 1.84 - h * 0.053, n, BLACK);
        m.cyl(Y * (h + 0.38), 0.104, 1.78 - h * 0.053, n, SNOW);
    }
    m.cyl(Y * 10.67, 0.05, 1.04, n, FIRE);
    if far {
        return;
    }
    for i in 0..10 {
        let dir = heading(TAU * i as f32 / 10.).at(0.);
        let q = dir * 1.274 + Y * 6.51;
        m.tube(q - Y * 0.84, q + Y * 0.86, 0.076, 0.087, 4, FIRE);
        let p = dir * 1.78 + Y * 1.95;
        m.orb(p, Vec3::splat(0.12), 5, STEEL);
    }
    for s in [-1., 1.] {
        let p = X * 1.85 * s;
        m.cyl(p - Y, 6.7 + s, 0.33, 8, 0x0378452b);
        m.tube(p + Y * (5.63 + s), X * s + Y * (6.41 + s), 0.36, 0.36, 6, IRON);
        m.cyl(p + Y * (4.3 + s), 0.41, 0.417, 8, BLACK);
    }
    let p = Z * 1.72 + Y * 3.09;
    m.hoop(p, Z, 1.48, 0.21, 16, RUST);
    for j in 0..14 {
        m.at(p, Quat::from_rotation_z(TAU * j as f32 / 14.), |m| {
            m.rect(Y * 1.54, 0.26, 0.44, 0.299, IRON);
            if j % 2 == 0 {
                m.rect(Y * 0.767, 0.17, 1.43, 0.21, BLACK);
            }
        });
    }
    m.tube(p - Z * 0.38, p + Z * 0.35, 0.42, 0.42, 10, IRON);
}
fn hand(m: &mut Mesh, far: bool) {
    m.frustum(-Y * 1.4, 4.7, 1.85, 1.08, 6, DARKSTONE);
    m.orb(Y * 3.77, v(1.7, 1.9, 1.18), 7, BONE);
    m.orb(Y * 4.5, v(1.59, 1.28, 1.07), 6, SNOW);
    for (i, h) in [6.21, 7.28, 7.86, 7.32, 6.46].iter().enumerate() {
        let t = i as f32 - 2.;
        let a = Y * 4.21 + X * t * 0.54;
        let b = Y * (*h - 0.42) + X * t * 0.96 + Z * 0.42;
        let c = Y * *h + X * t * 1.11 + Z * 1.134;
        let n = if far { 4 } else { 6 };
        m.tube(a, b, 0.42, 0.29, n, BONE);
        m.tube(b, c, 0.33, 0.22, n, BONE);
        m.tube(c, c + Z * 0.72 - Y * 0.64, 0.24, 0., n, STEEL);
        if !far {
            m.orb(b, Vec3::splat(0.38), 6, SILVER);
            m.tube(b + Y * 0.29, c + Y * 0.27, 0.23, 0.15, 5, SNOW);
        }
    }
    m.cyl(Y * 2.55, 1.07, 1.78, 8, BLACK);
    for y in [2.43, 3.32] {
        m.cyl(Y * y, 0.23, 1.89, 8, BRASS);
    }
    if !far {
        for i in 0..5 {
            m.hoop(
                Z * (1.9 + i as f32 * 0.074) + Y * (2.84 - i as f32 * 0.626),
                if i % 2 == 0 { Z } else { X },
                0.41,
                0.114,
                8,
                IRON,
            );
        }
    }
}
pub fn outcrop(m: &mut Mesh, b: Biome, far: bool) {
    let n = if far { 5 } else { 9 };
    match b {
        Lanternwood | Bloodthorn | Whitebark => {
            let c = match b {
                Bloodthorn => THORN,
                Whitebark => GRANITE,
                _ => BARK,
            };
            m.frustum(-Y * 1.8, 4.71, 2.02, 1.33, n, c);
            m.frustum(Y * 2.8, 0.54, 1.52, 1.33, n, SNOW);
            for i in 0..if far { 3 } else { 8 } {
                let d = heading(i as f32 * 2.4).at(0.);
                m.tube(d * 1.13 + Y * 1.86, d * 2.5 - Y * 0.7, 0.47, 0.45, n, c);
                if b == Bloodthorn {
                    m.tube(d * 1.43 + Y * 1.27, d * 2.69 + Y * 4.43, 0.4, 0., n, ROSE);
                    m.tube(d * 2.02 + Y * 2.63, d * 2.97 + Y * 3.04, 0.22, 0., 4, THORN);
                } else if b == Whitebark {
                    chip(m, d * 1.61 - Y * 0.54, d * 2.21 + Y * 1.99, 0.47, 0x0abdddec, far);
                } else if !far {
                    m.beam(d * 1.49 + Y * 1.75, d * 1.4 + Y * 2.6, 0.17, 0.19, AMBER);
                }
            }
        }
        Glassfall => {
            chip(m, -2. * Y, 7.94 * Y + X * 0.69, 1.98, 0x0a438fbe, far);
            for i in 0..if far { 2 } else { 8 } {
                let d = heading(i as f32 * 2.4).at(0.);
                let h = 3.63 + 2.12 * (i as f32 * 4.18).cos();
                let p = d * 1.13 - Y * 1.3;
                let tip = d * 2.468 + Y * h;
                chip(m, p, tip, 0.77, 0x0a62b4d2, far);
                if !far {
                    m.tube(p + d * 0.73, tip + d * 0.04, 0.046, 0.05, 4, TEAL);
                }
            }
        }
        Leviathan => {
            m.orb(Y, v(2.13, 2.81, 1.46), n, BONE);
            m.orb(Y * 2.6, v(1.98, 1.52, 1.32), n, SNOW);
            for s in [-1., 1.] {
                let eye = X * 1.04 * s + Y * 1.96 + Z * 1.11;
                m.orb(eye, v(0.54, 0.71, 0.31), n, JET);
                tusk(m, X * 1.54 * s - Y * 0.67, X * s, 6.35, far);
                if !far {
                    m.orb(eye + Y * 0.25 - Z * 0.04, v(0.65, 0.18, 0.31), 6, BONE);
                    m.orb(Y * 1.43 + Z * 1.39 + X * 0.25 * s, v(0.16, 0.31, 0.081), 6, JET);
                    for i in 0..4 {
                        let p = X * (i as f32 * 0.41 + 0.18) * s + Z * 1.45 + Y * 1.14;
                        m.tube(p, p - Y * 1.23 + Z * 0.21, 0.21, 0., 6, SILVER);
                    }
                    tusk(m, X * 1.44 * s - Y * 0.57 - Z * 0.97, X * s, 5.73, false);
                }
            }
        }
        Drowned => {
            m.frustum(-Y * 1.07, 4.77, 2., 1.15, n, BRINE);
            m.frustum(Y * 3.66, 0.33, 1.25, 1.03, n, SNOW);
            mast(m, 9.21, 0.681, far);
            if !far {
                for i in 0..6 {
                    let p = Y * (1.27 + i as f32 * 0.43);
                    m.rect(
                        p + Z * 1.3,
                        4.62 - i as f32 * 0.37,
                        0.405,
                        0.23,
                        if i % 2 == 0 { PLANK } else { TIMBER },
                    );
                }
            }
        }
        Basalt => {
            for i in 0..if far { 4 } else { 7 } {
                let d = heading(i as f32 * TAU / 6.).at(0.);
                let p = if i == 0 { O } else { d * 1.68 };
                let h = if i == 0 { 7.3 } else { 3.61 + 1.97 * (i as f32 * 1.74).sin() };
                let r = if i == 0 { 1.68 } else { 0.851 };
                m.frustum(p - 2. * Y, h + 2., r * 1.11, r * 0.9, 6, JET);
                m.cyl(p + Y * (h - 0.67), 0.067, r * 0.95, 6, FIRE);
                m.frustum(p + Y * (h - 0.24), 0.38, r * 0.933, r * 0.8, 6, SNOW);
                if !far {
                    let q = p + d * r;
                    m.tube(q - Y * 0.5, q + Y * h * 0.42, 0.09, 0.046, 5, FIRE);
                    m.tube(q + Y * h * 0.42, q + Y * (h - 0.66) - d * r * 0.121, 0.046, 0.09, 5, EVIL);
                }
            }
        }
        Foundry => chimney(m, far),
        Bloom => {
            m.frustum(-Y * 1.4, 4., 1.86, 1.12, n, 0x014f533e);
            mushroom(m, O, 3.5, 2.21, far);
            for i in 0..if far { 2 } else { 6 } {
                let d = heading(i as f32 * 2.4).at(0.);
                mushroom(m, d * 1.35, 1.54 + 0.75 * (i as f32 * 1.94).cos(), 1.04, far);
            }
        }
        Choir => {
            m.frustum(-Y * 1.73, 8.29, 2., 1.16, 6, 0x01252841);
            m.frustum(Y * 6.68, 1.51, 1.09, 0., 6, 0x0aab98de);
            m.cyl(Y * 6.47, 0.17, 1.19, 6, ARCANE);
            for y in [1.22, 5.9] {
                m.cyl(Y * y, 0.23, 1.94 - y * 0.106, 6, GOLD);
                m.cyl(Y * (y + 0.21), 0.14, 1.95 - y * 0.111, 6, SNOW);
            }
            if !far {
                for i in 0..6 {
                    m.at(O, rotate_y(i as f32 * TAU / 6.), |m| {
                        m.at(Z * 1.304 + Y * 3.75, Quat::from_rotation_x(-0.089), |m| {
                            sigil(m, O, 0.864, ARCANE);
                            m.rect(Y * 1.52, 0.133, 0.35, 0.158, PALE);
                        });
                    });
                }
            }
        }
        Rookery => {
            m.frustum(-Y * 1.8, 6.37, 2.21, 1.21, 7, DARKSTONE);
            m.frustum(Y * 4.56, 4.7, 1.24, 1.97, 7, STONE);
            for (h, r) in [(1.4, 2.23), (3.63, 1.89), (7.81, 2.66), (8.74, 3.17), (9.82, 3.61)] {
                m.frustum(Y * (h - 0.61), 0.73, r * 0.75, r, 7, JET);
                m.frustum(Y * (h + 0.08), 0.53, r * 1.04, r * 0.92, 7, SNOW);
                if !far {
                    for i in 0..8 {
                        let d = heading(i as f32 * TAU / 8.).at(0.);
                        let p = Y * (h + 0.08) + d * r * 0.94;
                        m.tube(p, p - Y * (1.18 + 0.97 * (i as f32 * 3.8 + h).sin()), 0.12, 0., 5, ICE);
                    }
                }
            }
            m.orb(Y * 10.31, v(3.44, 0.77, 3.37), n, SNOW);
        }
        Marrow => hand(m, far),
        Crown => {
            chip(m, -Y * 1.7, Y * 11., 2.11, JET, far);
            m.cyl(Y * 6.83, 1.04, 1.91, 8, BRASS);
            m.cyl(Y * 7.51, 0.35, 1.927, 8, BLACK);
            for j in 0..8 {
                let d = heading(TAU * j as f32 / 8.).at(0.);
                m.tube(d * 1.59 + Y * 7.68, d * 2.54 + Y * (9.86 + 0.94 * (j % 2) as f32), 0.58, 0., 4, GOLD);
                if !far {
                    m.tube(d * 1.95, d * 1.624 + Y * 6.94, 0.06, 0.078, 5, EVIL);
                    m.orb(d * 1.91 + Y * 7.61, v(0.15, 0.36, 0.15), 5, BLOOD);
                }
            }
        }
    }
}

pub fn drift(m: &mut Mesh, b: Biome, far: bool) {
    match b {
        Marrow | Crown => {
            m.at(O, Quat::from_rotation_z(0.3), |m| {
                m.rect(Y * 0.35, 0.71, 1.5, 0.29, GRANITE);
                m.rect(Y * 1.155, 0.78, 0.13, 0.362, SNOW);
                if !far {
                    m.rect(Y * 0.66 + Z * 0.156, 0.067, 0.43, 0.028, JET);
                    m.rect(Y * 0.74 + Z * 0.156, 0.244, 0.061, 0.029, JET);
                }
            });
        }
        Foundry => {
            m.cyl(-Y * 0.5, 1.22, 0.36, 6, RUST);
            m.cyl(Y * 0.57, 0.17, 0.39, 6, BLACK);
            m.cyl(Y * 0.715, 0.1, 0.41, 6, FROST);
        }
        _ => {
            let (c, top) = match b {
                Bloodthorn => (THORN, ROSE),
                Whitebark => (SILVER, FROST),
                Glassfall => (ICE, 0x0a93cde3),
                Leviathan => (0x09745438, 0x09e7cb93),
                Drowned => (0x0b1c473c, BRINE),
                Basalt => (JET, 0x0a942412),
                Bloom => (PINE, 0x0bb8ab32),
                Choir => (0x0a564388, 0x0ab192c9),
                Rookery => (DARKSTONE, FROST),
                _ => (BARK, PINE),
            };
            for i in 0..if far { 4 } else { 9 } {
                let d = heading(i as f32 * 2.4).at(0.);
                let h = 0.37 + (i as f32 * 0.76).cos() * 0.26;
                let p = d * (0.58 - h * 0.51) - Y * 0.17;
                let q = p + d * 0.42 + Y * h * 1.4;
                if far {
                    m.tri(p - X * 0.27, q + Y * 0.26, p + X * 0.27, top);
                } else {
                    m.tube(p, q, 0.132, 0.081, 4, c);
                    m.tube(q - Y * 0.12, q + Y * 0.31, 0.134, 0., 4, top);
                    if i % 3 == 0 {
                        m.tube(q + Y * 0.094, q + Y * 0.33, 0.1, 0., 4, SNOW);
                    }
                }
            }
        }
    }
}

/// Vapour drifts off vents and the ribs of wrecks. Use world-relative
/// phases so a gust never restarts as another stand comes into view.
pub fn effects(s: &mut Scene, prop: Prop, b: Biome, d: f32) {
    let t = s.cam.time;
    let phase = prop.yaw + prop.pos.x * 0.23;
    let fade = 1. - smooth(115., 209., d);
    let h = prop.scale.y;
    let p = |y| prop.pos + Y * (y * h);
    let tall = matches!(prop.model, Model::Outcrop(_));
    if tall && matches!(b, Foundry | Basalt | Bloom | Rookery) {
        let (col, y, spread, wind) = match b {
            Foundry => (v(0.031, 0.024, 0.026), 10.9, 1.4, 9.),
            Basalt => (v(0.168, 0.112, 0.102), 1.9, 0.82, 5.),
            Bloom => (v(0.37, 0.46, 0.14), 1.1, 1.21, 4.),
            _ => (v(0.42, 0.54, 0.7), 10.63, 0.44, 27.),
        };
        for i in 0..6 {
            let life = (phase + t * 0.112 + i as f32 / 6.).rem_euclid(1.);
            let lift = if b == Rookery { 0.87 } else { 12. };
            let offset = X * (wind * life * life) + Z * (phase + life * 4.).cos();
            let a = fade * life * (1. - life) * if b == Foundry { 3.13 } else { 0.84 };
            s.sprite(
                p(y + lift * life) + offset * h,
                vec2(1. + wind * 0.073, 1.) * (1.1 + life * 3.4) * h * spread,
                col.extend(a),
                1.62,
                life * 0.117,
                false,
            );
        }
    }
    if d > 112. {
        return;
    }
    let fade = 1. - smooth(59., 112., d);
    let (y, color) = match b {
        Basalt if tall => (2.18, v(1., 0.113, 0.009)),
        Crown if tall => (7.71, v(1., 0.011, 0.032)),
        Choir if tall => (6.72, v(0.31, 0.084, 0.881)),
        Bloom if tall => (2.98, v(0.41, 0.63, 0.08)),
        Drowned => (6.51, v(0.025, 0.542, 0.41)),
        Lanternwood if !tall => (3.21, v(0.79, 0.34, 0.034)),
        Whitebark if !tall => (1.19, v(0.14, 0.41, 0.84)),
        Bloodthorn if !tall => (2.31, v(0.9, 0.019, 0.05)),
        _ => return,
    };
    let flicker = 0.8 + 0.19 * (phase + t * 1.37).sin();
    if tall {
        s.glow(p(y), 3.81 * h, color * 0.47 * fade * flicker);
    }
    if d < 43. && (tall || prop.yaw < 1.31) {
        s.light(p(y) + X * (if tall { 2. } else { 1. }), 5. * h.sqrt(), color * 2.3 * flicker);
    }
    for i in 0..if tall { 10 } else { 3 } {
        let k = i as f32;
        let a = phase + k * 2.4 + t * 0.11;
        let life = (phase + t * 0.24 + k * 0.37).rem_euclid(1.);
        let off = heading(a).at(0.) * (1.1 + life * 1.55);
        let q = p(0.31 + life * y * 1.23) + off * prop.scale;
        let f = life * (1. - life) * fade * 4.;
        s.glow(q, 0.086 + h * 0.051, color * 1.73 * f);
        if d < 46. {
            s.glow(q, 0.44, color * 0.153 * f * (1. - smooth(26., 46., d)));
        }
    }
}
