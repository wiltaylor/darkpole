//! The dead wear what the weather left them. Pieces attach to the same
//! animated joints in the atlas and in the field. Keep the big shapes
//! visible even beyond the point where small trim disappears.
use super::{
    Scene,
    figures::{Pose, horns},
    mesh::*,
    models::rune,
};
use crate::{
    game::Actor,
    math::*,
    world::{Biome, World},
};
use Biome::*;
use glam::{Quat, Vec3, vec3 as v};
use std::f32::consts::TAU;

const X: Vec3 = Vec3::X;
const Y: Vec3 = Vec3::Y;
const Z: Vec3 = Vec3::Z;
const O: Vec3 = Vec3::ZERO;
const COPPER: Paint = 0x04a3613b;
const LICHEN: Paint = 0x11b0dc3e;
const BLOOD: Paint = 0x11ed2359;
const CAP: Paint = 0x07717e31;
const GLASS: Paint = 0x0a618bbf;
const CRIMSON: Paint = 0x039d2225;

pub fn cloth(b: Biome) -> Paint {
    match b {
        Lanternwood => 0x06793a10,
        Bloodthorn => WINE,
        Whitebark => 0x068fadb0,
        Glassfall => 0x06225172,
        Leviathan => 0x06225a52,
        Drowned => 0x061f3a41,
        Basalt => 0x06612e18,
        Foundry => 0x0690481c,
        Bloom => 0x06455519,
        Choir => 0x063c2857,
        Rookery => 0x06172031,
        Marrow => 0x06651c38,
        Crown => 0x0691142b,
    }
}

fn radiance(b: Biome) -> Vec3 {
    match b {
        Lanternwood | Foundry | Basalt => v(2.32, 0.47, 0.028),
        Bloodthorn | Rookery | Crown => v(2.13, 0.046, 0.019),
        Whitebark | Glassfall => v(0.19, 0.89, 2.61),
        Leviathan | Drowned => v(0.044, 1.38, 0.93),
        Bloom => v(0.78, 1.55, 0.05),
        Choir => v(0.74, 0.38, 2.14),
        Marrow => v(2.18, 0.057, 0.47),
    }
}

pub fn aura(scene: &mut Scene, w: &World, a: &Actor, b: Biome) -> Vec3 {
    let glow = radiance(b);
    if a.windup > 0. && b == Glassfall {
        // The trace and fast frost round use the same point, locked
        // the moment the eye starts winding up.
        let start = a.attack_origin();
        let dir = (a.sightline - start).normalize_or_zero();
        let end = start + dir * w.ray(start, dir, 109.);
        let pulse = (a.cast() * 1.9).max(0.37);
        scene.moving.tube(start, end, 0.013 * pulse, 0.008 * pulse, 5, SOUL);
        scene.glow(start, 0.49, glow * pulse);
        scene.glow(end, 0.34, glow);
    }
    if a.windup > 0. && matches!(b, Marrow | Drowned | Bloom | Choir) {
        let p = a.center() + heading(a.yaw).at(0.) * 0.39;
        let c = match b {
            Marrow => BLOOD,
            Bloom => LICHEN,
            Choir => ARCANE,
            _ => SOUL,
        };
        scene.moving.hoop(p, heading(a.yaw).at(0.), 0.67 - a.cast() * 0.55, 0.026, 14, c);
        scene.glow(p, 0.72, glow * a.cast());
    }
    glow
}

fn lid(m: &mut Mesh, metal: Paint, trim: Paint) {
    m.frustum(Y * 0.058, 0.187, 0.204, 0.102, 9, metal);
    m.cyl(Y * 0.047, 0.042, 0.213, 10, trim);
}

fn bell(m: &mut Mesh, base: Vec3, size: f32) {
    let rim = base + Y * (0.067 * size);
    m.frustum(base, 0.088 * size, 0.24 * size, 0.153 * size, 10, GOLD);
    m.frustum(rim, 0.232 * size, 0.165 * size, 0.131 * size, 10, BRASS);
    m.cyl(base + Y * (0.091 * size), 0.02 * size, 0.17 * size, 10, ARCANE);
    m.frustum(base + Y * (0.294 * size), 0.086 * size, 0.134 * size, 0.056 * size, 9, GOLD);
    m.orb(base - Y * (0.031 * size), Vec3::splat(0.077 * size), 6, ARCANE);
}

fn fungus(m: &mut Mesh, c: Vec3, r: f32, far: bool) {
    m.frustum(c, r * 0.26, r * 0.57, r, 9, LICHEN);
    m.frustum(c + Y * (r * 0.25), r * 0.39, r * 1.064, r * 0.61, 9, CAP);
    m.frustum(c + Y * (r * 0.637), r * 0.16, r * 0.62, r * 0.17, 9, 0x0790a440);
    if !far {
        for i in 0..6 {
            let at = c + (heading(i as f32 * TAU / 6.).at(0.67)) * r * 0.77;
            m.orb(at, Vec3::splat(0.115 * r), 5, LICHEN);
        }
    }
}

pub fn mask(m: &mut Mesh, b: Biome, p: &Pose) {
    match b {
        Lanternwood => {
            // A soot-black lamplighter's hat and wick.
            m.frustum(Y * 0.088, 0.246, 0.163, 0.196, 8, BLACK);
            m.cyl(Y * 0.069, 0.03, 0.296, 10, BLACK);
            m.cyl(Y * 0.112, 0.059, 0.181, 8, COPPER);
            m.orb(v(0., 0.158, -0.178), Vec3::splat(0.04), 6, FIRE);
            for s in [-1., 1.] {
                m.tube(v(s * 0.153, 0.12, 0.), v(s * 0.268, 0.435, 0.106), 0.035, 0., 5, GOLD);
            }
        }
        Bloodthorn => {
            lid(m, CRIMSON, BLACK);
            m.at(Y * 0.083, Quat::from_rotation_x(-0.43 - 0.948 * p.cast), |m| {
                horns(m, Z * 0.043, 0.69, CRIMSON, p.far);
            });
            for s in [-1., 1.] {
                m.tube(v(s * 0.15, 0.097, -0.098), v(s * 0.06, -0.12, -0.23), 0.055, 0.018, 4, BLACK);
                m.tube(v(s * 0.055, -0.139, -0.16), v(s * 0.116, -0.245, -0.351), 0.038, 0., 5, STEEL);
                m.tube(v(s * 0.051, 0.16, -0.102), v(s * 0.163, 0.18, -0.433), 0.045, 0., 5, EVIL);
            }
        }
        Whitebark => {
            // A hollow birch split at the face, flaking in strips.
            m.frustum(v(0., 0.062, 0.037), 0.177, 0.207, 0.146, 8, SNOW);
            for s in [-1., 1.] {
                let p = v(s * 0.141, 0.11, 0.042);
                m.tube(p, p + v(s * 0.142, 0.459, 0.14), 0.073, 0.008, 5, SNOW);
                m.tube(p + v(s * 0.08, 0.18, 0.08), p + v(s * 0.267, 0.302, 0.006), 0.041, 0., 5, FROST);
                m.tube(p, p + v(s * 0.06, -0.437, -0.086), 0.09, 0.051, 6, FROST);
                for j in 0..3 {
                    let a = v(s * (0.149 + j as f32 * 0.018), 0.128 - j as f32 * 0.121, -0.039);
                    m.beam(a - X * 0.05, a + X * 0.045, 0.024, 0.054, BARK);
                }
            }
            m.rect(v(0., 0.018, -0.177), 0.2, 0.022, 0.026, SOUL);
        }
        Glassfall => {
            lid(m, GLASS, STEEL);
            m.orb(v(0., -0.014, -0.149), v(0.16, 0.12, 0.069), 8, BLACK);
            m.tube(-Z * 0.196, -Z * 0.261, 0.098, 0.072, 8, STEEL);
            m.tube(-Z * 0.252, -Z * 0.268, 0.049, 0.051, 6, SOUL);
            for s in [-1., 1.] {
                m.tube(v(s * 0.127, 0.076, 0.), v(s * 0.32, 0.375, 0.137), 0.077, 0., 4, ICE);
                m.tube(v(s * 0.106, 0.088, -0.026), v(s * 0.246, 0.267, -0.21), 0.067, 0., 5, GLASS);
            }
        }
        Leviathan => {
            // Brass diving helm with a caged green porthole.
            m.orb(O, v(0.242, 0.277, 0.222), 10, BRASS);
            m.cyl(-Y * 0.21, 0.074, 0.257, 9, COPPER);
            m.tube(-Z * 0.149, -Z * 0.244, 0.18, 0.178, 10, GOLD);
            m.tube(-Z * 0.233, -Z * 0.25, 0.141, 0.136, 10, 0x1112998a);
            for i in -1..=1 {
                m.rect(v(i as f32 * 0.073, 0., -0.26), 0.021, 0.285, 0.029, BLACK);
            }
            m.rect(-Z * 0.26, 0.302, 0.022, 0.034, BLACK);
            for s in [-1., 1.] {
                m.tube(v(s * 0.172, -0.167, -0.147), v(s * 0.292, 0.118, -0.321), 0.063, 0., 6, BONE);
            }
        }
        Drowned => {
            m.orb(v(0., 0.105, 0.096), v(0.224, 0.23, 0.206), 8, cloth(b));
            m.frustum(Y * 0.065, 0.061, 0.239, 0.214, 9, 0x03648486);
            for i in 0..9 {
                let a = heading(i as f32 * TAU / 9.).at(0.);
                let pos = a * 0.194 + Y * 0.092;
                m.tube(pos, pos + a * 0.121 + Y * (0.176 + 0.129 * (i % 2) as f32), 0.05, 0., 5, SOUL);
                if i != 0 {
                    let tip = pos + a * 0.125 - Y * (0.51 + (i % 3) as f32 * 0.12);
                    m.tube(pos, tip, 0.064, 0., 5, cloth(b));
                }
            }
            m.orb(v(0., -0.079, -0.181), v(0.047, 0.081, 0.024), 6, ICE);
        }
        Basalt => {
            lid(m, DARKSTONE, IRON);
            m.frustum(-Y * 0.206, 0.263, 0.174, 0.237, 7, DARKSTONE);
            m.cyl(-Y * 0.024, 0.043, 0.226, 8, FIRE);
            for i in -2..=2 {
                let x = i as f32 * 0.073;
                m.rect(v(x, -0.125, -0.206 + x.abs() * 0.334), 0.021, 0.103, 0.022, EVIL);
            }
            m.frustum(Y * 0.14, 0.204, 0.165, 0.112, 6, BLACK);
        }
        Foundry => {
            lid(m, IRON, COPPER);
            m.rect(v(0., -0.092, -0.149), 0.257, 0.133, 0.121, IRON);
            for s in [-1., 1.] {
                let at = v(s * 0.084, 0.009, -0.176);
                m.tube(at + Z * 0.068, at - Z * 0.05, 0.081, 0.071, 8, COPPER);
                m.tube(at - Z * 0.049, at - Z * 0.059, 0.044, 0.044, 8, FIRE);
                m.tube(v(s * 0.08, -0.084, -0.157), v(s * 0.252, -0.156, -0.206), 0.074, 0.081, 6, BLACK);
            }
        }
        Bloom => {
            fungus(m, Y * 0.068, 0.425, p.far);
            for s in [-1., 1.] {
                fungus(m, v(s * 0.139, -0.092, -0.119), 0.104, p.far);
            }
        }
        Choir => {
            bell(m, Y * 0.056, 1.23);
            m.hoop(Y * 0.579, Z, 0.087, 0.026, 10, BRASS);
            for s in [-1., 1.] {
                m.tube(v(s * 0.192, 0.08, 0.), v(s * 0.213, -0.279, 0.032), 0.044, 0.044, 6, BRASS);
                m.orb(v(s * 0.213, -0.269, 0.032), Vec3::splat(0.048), 5, ARCANE);
            }
        }
        Rookery => {
            lid(m, BLACK, STEEL);
            // Riveted iron beak and crest.
            m.tube(v(0., -0.066, -0.089), v(0., -0.099, -0.373), 0.112, 0.052, 5, IRON);
            m.tube(v(0., -0.099, -0.373), v(0., -0.204, -0.407), 0.056, 0., 5, STEEL);
            for j in 0..4 {
                let q = v(0., 0.152, j as f32 * 0.046 - 0.086);
                m.tube(q, q + v(0., 0.304 - j as f32 * 0.043, 0.301), 0.068, 0., 4, CRIMSON);
            }
        }
        Marrow => {
            m.orb(v(0., 0.092, 0.059), v(0.218, 0.212, 0.187), 9, cloth(b));
            for s in [-1., 1.] {
                for i in 0..3 {
                    let a = v(s * (0.092 + 0.042 * i as f32), 0.204 - 0.05 * i as f32, -0.091);
                    let mid = a + v(s * 0.115, 0.251, 0.12);
                    m.tube(a, mid, 0.045, 0.032, 5, BONE);
                    m.tube(mid, mid + v(-s * 0.042, 0.094, -0.11), 0.036, 0., 5, BONE);
                }
                m.tube(v(s * 0.076, -0.08, -0.156), v(s * 0.044, -0.32, -0.203), 0.026, 0., 4, BONE);
            }
            m.orb(v(0., 0.127, -0.135), v(0.049, 0.079, 0.048), 5, BLOOD);
        }
        Crown => {
            lid(m, CRIMSON, GOLD);
            m.frustum(Y * 0.21, 0.107, 0.119, 0.164, 8, GOLD);
            for i in 0..7 {
                let d = heading(i as f32 * TAU / 7.).at(0.);
                let b = Y * 0.267 + d * 0.127;
                m.tube(b, b + Y * (0.179 + (i % 2) as f32 * 0.107) + d * 0.112, 0.058, 0., 5, GOLD);
                m.orb(b + d * 0.061, Vec3::splat(0.028), 5, EVIL);
            }
            m.rect(v(0., -0.077, -0.19), 0.043, 0.243, 0.028, GOLD);
        }
    }
}

pub fn mantle(m: &mut Mesh, b: Biome, p: &Pose) {
    // A read from behind matters when lining up a takedown.
    if b == Basalt {
        let q = v(0., 0.357, -0.302);
        m.tube(q + Z * 0.07, q - Z * 0.061, 0.204, 0.154, 8, BLACK);
        m.tube(q - Z * 0.062, q - Z * 0.07, 0.127, 0.127, 8, EVIL);
        for j in -1..=1 {
            m.rect(q - Z * 0.08 + X * (j as f32 * 0.067), 0.022, 0.254, 0.034, IRON);
        }
    }
    if b == Crown {
        m.hoop(v(0., 0.731, 0.277), Z, 0.427, 0.027, 18, GOLD);
        m.hoop(v(0., 0.731, 0.277), Z, 0.401, 0.013, 18, EVIL);
    }
    for s in [-1., 1.] {
        let q = v(0.331 * s, 0.5, 0.);
        match b {
            Lanternwood => {
                let a = v(s * 0.21, 0.293, 0.266);
                m.cyl(a - Y * 0.309, 0.693, 0.107, 7, COPPER);
                for h in [0., 0.29] {
                    m.cyl(a + Y * h, 0.067, 0.119, 7, IRON);
                }
                m.hoop(a + Y * 0.463, Z, 0.091, 0.022, 7, BRASS);
                m.beam(v(s * 0.192, 0.46, -0.155), v(s * 0.091, -0.066, -0.237), 0.031, 0.033, GOLD);
            }
            Bloodthorn => {
                for j in 0..4 {
                    let a = v(s * (0.184 + j as f32 * 0.03), 0.64 - j as f32 * 0.072, 0.147);
                    m.tube(a, a + v(s * (0.17 + j as f32 * 0.04), 0.3, 0.06), 0.068, 0., 5, CRIMSON);
                }
            }
            Whitebark | Drowned => {
                for j in 0..4 {
                    let a = q + v(s * (-0.154 + j as f32 * 0.054), 0.064, 0.122);
                    let end = a + v(
                        s * 0.167,
                        -0.956 - j as f32 * 0.09,
                        0.426 + 0.09 * (p.time * 2. + j as f32).sin(),
                    );
                    m.tube(
                        a,
                        end,
                        0.097,
                        0.01,
                        5,
                        if j % 2 == 0 {
                            cloth(b)
                        } else if b == Drowned {
                            0x06286262
                        } else {
                            FROST
                        },
                    );
                    if b == Drowned {
                        m.tube(a, a + v(s * 0.15, 0.233, 0.136), 0.069, 0., 4, ICE);
                    } else {
                        let tip = a + v(s * 0.314, 0.32 + j as f32 * 0.102, 0.251);
                        m.tube(a, tip, 0.049, 0., 5, SNOW);
                    }
                }
            }
            Glassfall => {
                for j in 0..4 {
                    let a = q + v(-0.101 * s, 0.061 - j as f32 * 0.044, 0.067);
                    m.tube(
                        a,
                        a + v(s * (0.099 + 0.064 * j as f32), 0.4 - j as f32 * 0.055, 0.16),
                        0.099,
                        0.,
                        4,
                        if j % 2 == 0 { GLASS } else { ICE },
                    );
                }
            }
            Leviathan => {
                for j in 0..3 {
                    let a = q + v(0., 0.067 - j as f32 * 0.074, 0.059);
                    let mid = a + v(s * 0.231, 0.095, 0.062);
                    let tip = mid + v(s * 0.078, 0.257 - j as f32 * 0.064, -0.139);
                    m.tube(a, mid, 0.08, 0.041, 6, BONE);
                    m.tube(mid, tip, 0.046, 0., 5, BONE);
                }
                for k in 0..6 {
                    let a = v(s * 0.24, 0.184 + 0.068 * k as f32, -0.173);
                    m.hoop(a, if k % 2 == 0 { Z } else { X }, 0.046, 0.018, 6, BRASS);
                }
            }
            Basalt | Foundry => {
                let a = v(0.245 * s, 0.203, 0.236);
                let end = a + v(0.192 * s, if b == Basalt { 0.851 } else { 0.734 }, 0.109);
                m.tube(a, end, 0.138, 0.107, 7, if b == Basalt { DARKSTONE } else { IRON });
                let d = (end - a).normalize();
                m.tube(end - d * 0.129, end + d * 0.016, 0.139, 0.136, 7, COPPER);
                m.tube(end, end + d * 0.021, 0.099, 0.099, 7, BLACK);
                m.tube(end - d * 0.219, end - d * 0.172, 0.142, 0.138, 7, FIRE);
                if b == Basalt {
                    m.tube(end, end + d * (0.183 + 0.056 * (p.time * 16. + s).sin()), 0.073, 0., 5, FIRE);
                    for j in 0..3 {
                        m.frustum(
                            q - Y * (0.034 * j as f32),
                            0.198 - 0.045 * j as f32,
                            0.244,
                            0.186,
                            5,
                            if j == 1 { FIRE } else { DARKSTONE },
                        );
                    }
                } else if !p.far {
                    for i in 0..6 {
                        let a = v(0.197 * s, 0.263 + (i % 3) as f32 * 0.08, 0.323 + 0.088 * (i / 3) as f32);
                        m.tube(a, a + X * s * 0.28, 0.052, 0.052, 6, COPPER);
                        m.tube(a + X * s * 0.28, a + X * s * 0.354, 0.052, 0., 6, STEEL);
                    }
                }
            }
            Bloom => {
                for j in 0..3 {
                    let a = v(s * (0.199 + j as f32 * 0.091), 0.514, 0.068 + j as f32 * 0.053);
                    let c = a + v(0., 0.381 - j as f32 * 0.136, 0.083);
                    m.tube(a, c, 0.09, 0.052, 6, CAP);
                    fungus(m, c, 0.162 - j as f32 * 0.016, p.far);
                }
            }
            Choir => {
                for j in 0..3 {
                    let a = v(s * (0.273 + 0.112 * j as f32), 0.417, 0.24);
                    m.tube(Y * 0.26, a + Y * 0.19, 0.049, 0.028, 6, BRASS);
                    let h = 0.34 + j as f32 * 0.111;
                    m.cyl(a, h, 0.047, 6, STEEL);
                    m.cyl(a + Y * h, 0.047, 0.065, 6, GOLD);
                    m.cyl(a + Y * 0.216, 0.028, 0.051, 6, ARCANE);
                    bell(m, a - Y * 0.187, 0.382);
                }
            }
            Rookery => {
                let elbow = v(s * 0.631, 1.076, 0.213);
                let wingtip = elbow + v(0.278 * s, -0.462 + p.cast * 0.39, 0.232);
                m.tube(q, elbow, 0.131, 0.064, 5, BLACK);
                m.tube(elbow, wingtip, 0.067, 0.033, 5, STEEL);
                let n = if p.far { 5 } else { 11 };
                for i in 0..n {
                    let t = i as f32 / n as f32;
                    let a = elbow.lerp(wingtip, t);
                    let tip = a + v(-0.3 * (1. - t) * s, -0.927 + t * 0.173, 0.197);
                    m.tube(
                        a,
                        tip,
                        if p.far { 0.16 } else { 0.094 },
                        0.,
                        4,
                        if i % 2 == 0 { BLACK } else { IRON },
                    );
                }
            }
            Marrow => {
                for i in 0..5 {
                    let a = v(s * 0.046, 0.641 - i as f32 * 0.096, 0.155);
                    let k = 0.341 - i as f32 * 0.026;
                    let curve = a + v(s * k, 0.069, -0.254);
                    let tip = v(s * 0.04, a.y - 0.071, -0.286);
                    m.tube(a, curve, 0.048, 0.04, 6, BONE);
                    m.tube(curve, tip, 0.04, 0.016, 6, BONE);
                }
                m.orb(v(s * 0.036, 0.44, -0.251), v(0.062, 0.108, 0.046), 6, BLOOD);
            }
            Crown => {
                m.orb(q + Y * 0.031, v(0.19, 0.156, 0.192), 7, CRIMSON);
                m.cyl(q, 0.042, 0.196, 9, GOLD);
                m.beam(v(s * 0.198, 0.57, -0.166), v(s * 0.224, -0.57, -0.337), 0.114, 0.037, WINE);
                m.beam(v(s * 0.164, 0.57, -0.187), v(s * 0.187, -0.57, -0.369), 0.022, 0.022, GOLD);
                for j in 0..4 {
                    let a = q + v(s * (j as f32 * 0.059 - 0.059), 0.069, 0.);
                    m.tube(a, a + v(s * 0.064, 0.293, 0.129), 0.056, 0., 6, GOLD);
                }
            }
        }
    }
}

fn firearm(m: &mut Mesh, b: Biome, p: &Pose) {
    m.rect(v(0., 0.074, 0.004), 0.145, 0.141, 0.556, if b == Foundry { IRON } else { GLASS });
    if b == Glassfall {
        let barrel = Y * 0.125;
        m.tube(barrel, barrel - Z * 1.047, 0.048, 0.036, 8, STEEL);
        m.tube(barrel - Z * 0.866, barrel - Z * 1.056, 0.066, 0.056, 6, BLACK);
        m.tube(barrel - Z * 0.949, barrel - Z * 0.972, 0.068, 0.068, 6, SOUL);
        m.rect(v(0., 0.175, -0.045), 0.09, 0.147, 0.196, IRON);
        m.tube(v(0., 0.239, 0.111), v(0., 0.239, -0.233), 0.055, 0.077, 8, BLACK);
        m.tube(v(0., 0.239, -0.23), v(0., 0.239, -0.244), 0.057, 0.057, 8, SOUL);
        m.rect(v(0., 0.005, -0.265), 0.061, 0.123, 0.352, BLACK);
    } else {
        let q = v(0., 0.111, -0.245);
        m.tube(q + Z * 0.119, q - Z * 0.158, 0.166, 0.159, 9, COPPER);
        m.tube(q - Z * 0.106, q - Z * 0.159, 0.169, 0.169, 9, FIRE);
        m.tube(q - Z * 0.161, q - Z * 0.226, 0.172, 0.167, 9, IRON);
        for i in 0..6 {
            let angle = i as f32 * TAU / 6. + p.time * (1. + p.cast * 4.);
            let off = v(angle.cos(), angle.sin(), 0.) * 0.105;
            let a = q + off;
            m.tube(a, a - Z * 0.678, 0.042, 0.039, 6, STEEL);
            m.tube(a - Z * 0.677, a - Z * 0.683, 0.026, 0.026, 6, BLACK);
        }
        for z in [0.393, 0.578] {
            m.hoop(q - Z * z, Z, 0.14, 0.038, 10, BRASS);
        }
        m.tube(-X * 0.161, X * 0.169, 0.149, 0.149, 9, BLACK);
        m.hoop(X * 0.169, X, 0.127, 0.022, 9, COPPER);
    }
}

pub fn weapon(m: &mut Mesh, b: Biome, hand: Vec3, p: &Pose) {
    match b {
        Lanternwood | Marrow => {
            // A hanging lamp, or the red censer that feeds a leech.
            let flame = if b == Lanternwood { FIRE } else { BLOOD };
            let metal = if b == Lanternwood { COPPER } else { BONE };
            let a = hand + v(0.063, 0., -0.154);
            m.hoop(a + Z * 0.046, Z, 0.094, 0.014, 9, metal);
            let q = a + v((p.time * 2.2).sin() * 0.063, -0.389, -0.03 - p.cast * 0.172);
            for i in 0..5 {
                let d = heading(i as f32 * TAU / 5.).at(0.) * 0.135;
                m.tube(a, q + Y * 0.166 + d, 0.014, 0.009, 5, metal);
                m.tube(q + Y * 0.17 + d, q - Y * 0.142 + d, 0.019, 0.016, 5, BLACK);
            }
            m.frustum(q + Y * 0.127, 0.091, 0.183, 0.112, 8, metal);
            m.frustum(q - Y * 0.189, 0.067, 0.089, 0.176, 8, metal);
            m.orb(q, v(0.117, 0.187, 0.117) * (1. + p.cast * 0.26), 7, flame);
            m.tube(q - Y * 0.156, q - Y * 0.33, 0.063, 0., 6, metal);
        }
        Bloodthorn => {
            for k in -1..=1 {
                let a = hand + X * (k as f32 * 0.046);
                m.tube(a, a + v(k as f32 * 0.079, 0.067, -0.441), 0.051, 0., 4, CRIMSON);
            }
        }
        Glassfall | Foundry => {
            m.at(hand, Quat::from_rotation_x(-0.362 + p.cast * 0.522), |m| firearm(m, b, p));
        }
        Leviathan => {
            let dir = v(0.139, 0.877 - 0.871 * p.cast, -0.619).normalize();
            let tip = hand + dir * 1.213;
            m.tube(hand - dir * 0.689, tip, 0.039, 0.034, 6, OAK);
            m.tube(tip - dir * 0.397, tip, 0.071, 0.041, 6, IRON);
            m.tube(tip - dir * 0.106, tip + dir * 0.249, 0.116, 0., 4, SOUL);
            for s in [-1., 1.] {
                m.tube(tip, tip - dir * 0.29 + X * (s * 0.148), 0.068, 0., 5, STEEL);
            }
        }
        Basalt => {
            let d = v(0.253, 0.716 + p.cast * 0.54, -0.397).normalize();
            let q = hand + d * 0.788;
            m.tube(hand - d * 0.49, q + d * 0.211, 0.051, 0.057, 7, IRON);
            m.rect(q, 0.346, 0.36, 0.661, DARKSTONE);
            m.rect(q, 0.351, 0.368, 0.156, FIRE);
            for s in [-1., 1.] {
                m.rect(q + Z * (s * 0.266), 0.423, 0.446, 0.163, BLACK);
                m.rect(q + Z * (s * 0.343), 0.311, 0.316, 0.042, COPPER);
            }
            rune(m, q - Z * 0.369, 0.116, FIRE);
        }
        Rookery => {
            m.at(hand + v(0.125, 0., -0.18), Quat::from_rotation_y(0.35), |m| {
                super::specialists::saw(m, p.time * 0.41, p.far);
                m.hoop(-Z * 0.039, Z, 0.163, 0.024, 11, EVIL);
            });
        }
        _ => {
            let q = hand + v(0.126, 0.971, -0.141);
            m.tube(
                hand - v(0.084, 0.672, -0.105),
                q,
                0.04,
                0.027,
                6,
                if b == Whitebark { SNOW } else { BLACK },
            );
            match b {
                Choir => bell(m, q - Y * 0.207, 1.),
                Bloom => fungus(m, q, 0.231, p.far),
                Whitebark | Drowned => {
                    for j in -1..=1 {
                        let a = q + X * (j as f32 * 0.138);
                        m.tube(q - Y * 0.229, a, 0.042, 0.036, 6, FROST);
                        m.tube(a, a + Y * (if j == 0 { 0.374 } else { 0.181 }), 0.048, 0., 5, SOUL);
                    }
                }
                Crown => {
                    m.hoop(q, Z, 0.217, 0.028, 12, GOLD);
                    m.orb(q, Vec3::splat(0.087), 8, EVIL);
                    for j in 0..6 {
                        let a = j as f32 * TAU / 6. + p.time;
                        let d = v(a.cos(), a.sin(), 0.);
                        m.tube(q + d * 0.177, q + d * 0.342, 0.053, 0., 5, SOUL);
                    }
                }
                _ => unreachable!(),
            }
        }
    }
}

pub fn enemy_portrait(aspect: f32, time: f32, b: Biome) -> Scene {
    super::bench::studio(aspect, time, glam::vec2(0., -17.), |m, center| {
        let origin = center - Y * 0.577;
        // Reserve the title above the figure for its tallest animated
        // part (a raised pike, the antlers or the top of a bell).
        let height = match b {
            Whitebark | Drowned | Crown => 0.83,
            Bloodthorn | Choir | Marrow => 0.89,
            Bloom | Leviathan | Basalt => 0.932,
            _ => 0.986,
        };
        let size = height / b.foe().height;
        m.cyl(origin - Y * 0.047, 0.046, 0.41, 28, BLACK);
        m.cyl(origin - Y * 0.034, 0.009, 0.416, 28, BRASS);
        m.hoop(origin, Y, 0.382, 0.009, 32, GOLD);
        let yaw = std::f32::consts::PI + (time * 0.54).sin() * 0.51 - 0.225;
        let mut pose = Pose::idle(crate::game::Kind::Revenant(b), O, yaw, time);
        pose.cast = 0.08 + 0.195 * ((time * 1.67).sin() + 1.) * 0.5;
        m.with(glam::Mat4::from_scale_rotation_translation(Vec3::splat(size), Quat::IDENTITY, origin), |m| {
            pose.draw(m)
        });
    })
}
