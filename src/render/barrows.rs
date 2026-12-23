//! The old burial works and the King's detachment camps.
use super::{Scene, figures::Pose, mesh::*};
use crate::{game::Kind, math::*, world::*};
use glam::{Quat, Vec2, Vec3, vec3 as v};
use std::f32::consts::{FRAC_PI_2, PI, TAU};
const X: Vec3 = Vec3::X;
const Y: Vec3 = Vec3::Y;
const Z: Vec3 = Vec3::Z;

pub fn objective(s: &mut Scene, pt: Point, id: usize, done: bool) {
    let p = pt.pos;
    let time = s.cam.time;
    let d = p.distance(s.cam.eye);
    if d > 121. {
        return;
    }
    match job(id).kind {
        Errand::Rescue => {
            s.moving.at(p, rotate_y(pt.yaw), |m| {
                for sign in [-1., 1.] {
                    let post = X * sign * 1.17;
                    m.rect(post + Y * 1.2, 0.16, 2.4, 0.18, TIMBER);
                    for y in [0.15, 1.14, 2.2] {
                        m.rect(post + Y * y, 0.19, 0.15, 0.21, IRON);
                    }
                    if !done {
                        m.tube(post + Y * 1.14, v(0.09 * sign, 0.9, -0.39), 0.026, 0.026, 6, BRASS);
                    }
                }
                m.rect(Y * 2.17, 2.76, 0.19, 0.21, TIMBER);
                m.rect(Y * 2.48, 0.28, 0.34, 0.24, if done { BLACK } else { SOUL });
                m.rect(Y * 2.68, 0.39, 0.09, 0.34, IRON);
            });
            if !done {
                let mut captive = Pose::idle(Kind::Musketeer, p, pt.yaw + PI, time);
                captive.seed = id;
                captive.ally = true;
                captive.bound = true;
                captive.far = d > 26.;
                captive.draw(&mut s.moving);
                s.light(p + Y * 2.42 - heading(pt.yaw).at(0.) * 0.55, 5.3, v(1.4, 2.87, 2.28));
                s.glow(p + Y * 2.48, 1.81, v(0.24, 0.86, 0.76));
            }
        }
        Errand::Sever => {
            let core = p + Y * 1.42;
            s.moving.at(p, rotate_y(pt.yaw), |m| {
                m.frustum(Vec3::ZERO, 0.35, 0.77, 0.52, 8, DARKSTONE);
                m.cyl(Y * 0.34, 0.11, 0.54, 8, BRASS);
                m.frustum(Y * 0.43, 0.54, 0.5, 0.27, 8, BLACK);
                for i in 0..5 {
                    let a = heading(i as f32 * TAU / 5.).at(0.);
                    let prong = a * 0.61 + Y * if done { 0.74 } else { 1.63 };
                    m.tube(a * 0.35 + Y * 0.43, prong, 0.089, 0.026, 6, IRON);
                    m.tube(prong, prong + Y * 0.31 - a * 0.14, 0.055, 0., 6, BONE);
                }
                if !done {
                    m.orb(Y * 1.42, v(0.38, 0.55, 0.38), 8, EVIL);
                    for sign in [1., -1.] {
                        m.hoop(Y * 1.42, heading(time * 0.84 * sign).at(0.51), 0.66, 0.044, 14, GOLD);
                    }
                }
            });
            if !done {
                s.light(core, 7.4, v(4.8, 0.31, 0.11));
                s.glow(core, 3.51 + (time * 4.).sin() * 0.23, v(1.43, 0.031, 0.007));
            }
        }
        Errand::Recover => {
            s.moving.at(p, rotate_y(pt.yaw), |m| {
                m.rect(Y * 0.38, 1.04, 0.76, 0.86, TIMBER);
                for sign in [-1., 1.] {
                    m.rect(Y * 0.38 + sign * X * 0.39, 0.091, 0.78, 0.9, IRON);
                }
                m.rect(Y * 0.78, 1.15, 0.1, 0.96, IRON);
                if !done {
                    m.rect(Y * 1.03, 0.87, 0.42, 0.51, RED);
                    for y in [0.87, 1.12, 1.24] {
                        m.rect(Y * y, 0.91, 0.04, 0.56, GOLD);
                    }
                    for sign in [-1., 1.] {
                        m.rect(Y * 1.06 + sign * X * 0.29, 0.066, 0.42, 0.57, BRASS);
                    }
                    m.rect(Y * 1.12 + Z * 0.284, 0.14, 0.17, 0.04, WINDOW);
                    m.rect(Y * 1.12 - Z * 0.284, 0.14, 0.17, 0.04, WINDOW);
                    m.rect(Y * 1.29, 0.36, 0.061, 0.103, GOLD);
                }
            });
            if !done {
                s.glow(p + Y * 1.28, 2.6, v(1.08, 0.47, 0.06));
                s.light(p + Y * 1.84, 5.8, v(5.15, 2.94, 0.93));
            }
        }
        Errand::Slay => {}
    }
}

pub fn build(m: &mut Mesh, model: Model, far: bool) {
    match model {
        Model::Barrow(region) => gate(m, region, far),
        Model::TombWall => m.rect(Y * 3.5, BAY, 7.1, BAY, STONE),
        Model::Gallery(r) => gallery(m, r, far),
        Model::Niche(r) => niche(m, r, far),
        Model::Sarcophagus => sarcophagus(m, far),
        _ => unreachable!(),
    }
}

fn gate_tower(m: &mut Mesh, pier: Vec3, side: f32, region: usize) {
    let base = pier + Y * 7.28;
    match region {
        0 => {
            // The old foresters mark the underground sawmills with antlers.
            m.frustum(base, 2.49, 1.31, 0.31, 4, SHINGLE);
            m.frustum(base + Y * 2.48, 0.88, 0.26, 0., 4, BRASS);
            let mut p = base - Z * 1.24;
            for (j, (x, y)) in [(1.66, 0.67), (2.47, 1.61), (2.94, 2.97)].into_iter().enumerate() {
                let q = base + v(side * x, y, -1.24);
                let r = 0.27 - 0.06 * j as f32;
                m.tube(p, q, r, r - 0.06, 7, BONE);
                let joint = p.lerp(q, 0.68);
                m.tube(joint, joint + v(-side * 0.21, 1.24, -0.17), r * 0.51, 0.01, 6, BONE);
                p = q;
            }
        }
        1 => {
            m.frustum(base, 4.91, 1.31, 0., 5, ICE);
            for j in 0..7 {
                let angle = TAU * j as f32 / 7.;
                let p = base + heading(angle).at(0.) * 0.93;
                m.at(p, Quat::from_rotation_y(-angle) * Quat::from_rotation_x(-0.38), |m| {
                    m.frustum(Vec3::ZERO, 2.41 + 0.24 * (j % 4) as f32, 0.51, 0., 5, FROST);
                });
            }
            m.hoop(base + Y * 0.81, Y, 1.45, 0.09, 8, SOUL);
        }
        2 => {
            m.frustum(base, 5., 1.27, 0.85, 9, IRON);
            for j in 0..5 {
                let p = base + Y * (0.51 + j as f32 * 1.11);
                m.cyl(p, 0.23, 1.37 - j as f32 * 0.081, 9, BRASS);
            }
            m.cyl(base + Y * 5.01, 0.15, 0.85, 9, FIRE);
            for j in 0..6 {
                m.rect(base + v(0., 0.83 + j as f32 * 0.37, -1.13), 0.49, 0.16, 0.28, FIRE);
            }
        }
        _ => {
            for x in [-0.89, 0.89] {
                m.rect(base + v(x, 1.62, 0.), 0.32, 3.24, 1.71, GRANITE);
            }
            m.rect(base + Y * 3.12, 2.54, 0.28, 2.32, STONE);
            m.frustum(base + Y * 3.24, 4.17, 1.74, 0.04, 4, ROOF);
            m.frustum(base + Y * 7.41, 0.87, 0.21, 0., 4, GOLD);
            m.cyl(base + Y * 2.34, 0.74, 0.07, 6, IRON);
            let bell = base + Y * 0.93;
            m.frustum(bell, 1.34, 0.74, 0.38, 12, BRASS);
            m.cyl(bell, 0.15, 0.79, 12, GOLD);
            m.orb(bell - Y * 0.29, Vec3::splat(0.19), 7, ARCANE);
        }
    }
}

fn gate(m: &mut Mesh, region: usize, far: bool) {
    barrow_shell(|p, size| m.block(p, size, DARKSTONE));
    // The barrow is a low snowbound cemetery from above. The roof is solid,
    // so a glider may land on it even during an underground encounter.
    for (w, d, z) in [(64., 64., 56.), (16., 14., 17.)] {
        m.rect(v(0., LID, z), w + 0.24, 0.115, d + 0.04, FROST);
        m.rect(v(0., LID - 0.27, z), w + 0.12, 0.32, d + 0.01, BRICK);
    }
    let mut rng = Rng::new(39474);
    for s in [-1., 1.] {
        let pier = v(s * 4.35, 0., 0.);
        for (height, width, depth, col) in [
            (0.31, 3.31, 0.78, STONE),
            (0.92, 2.98, 0.41, GRANITE),
            (4.73, 2.69, 0.31, IRON),
            (5.02, 2.89, 0.21, BRASS),
            (6.92, 2.81, 0.46, STONE),
            (7.21, 2.94, 0.17, SNOW),
        ] {
            m.rect(pier + Y * height, width, depth, width, col);
        }
        gate_tower(m, pier, s, region);
        let name = pier + v(0., 3., -1.38);
        m.rect(name, 1.43, 3.4, 0.16, IRON);
        m.rect(name - Z * 0.12, 1.26, 3.18, 0.11, BLACK);
        super::models::rune(m, name - Z * 0.21, 0.76, FLAME[region]);
        for j in 0..2 {
            let p = v(6.68 * s, 0., 0.94 + j as f32 * 16.);
            m.cyl(p, 2.6, 0.97, 8, STONE);
            m.cyl(p + Y * 2.56, 0.27, 1.13, 8, IRON);
            m.frustum(p + Y * 2.81, 0.47, 0.65, 1.09, 8, BRASS);
            m.cyl(p + Y * 3.25, 0.14, 1.11, 8, IRON);
        }
        if !far {
            for j in 0..6 {
                let a = v(s * 8., 1., 2.2 + j as f32 * 4.21);
                m.rect(a, 0.64, 2.1, 0.64, STONE);
                m.rect(a + Y * 1.12, 0.83, 0.16, 0.81, SNOW);
            }
            for i in 0..10 {
                let p = v(31.99 * s, 0.9, 27. + i as f32 * 6.42);
                m.rect(p, 0.79, 2.35, 1.26, STONE);
                m.rect(p + Y * 1.26, 0.91, 0.29, 1.36, SNOW);
            }
            for j in 0..5 {
                let p = v((10. + j as f32 * 5.21) * s, 0.98, 24.);
                m.rect(p, 1.84, 2.11, 0.71, STONE);
                m.rect(p + Y * 1.09, 2., 0.15, 0.81, FROST);
            }
        }
    }
    m.rect(v(0., 6.57, 0.), 7.16, 0.21, 2.61, SNOW);
    for s in [-1., 1.] {
        m.beam(v(0., 8.71, 0.), v(s * 3.8, 6.22, 0.), 0.65, 2.31, STONE);
        m.beam(v(0., 9.08, 0.), v(s * 3.82, 6.59, 0.), 0.23, 2.51, SNOW);
        m.tri(v(0., 8.78, -0.94), v(s * 3.4, 6.44, -0.94), v(0., 6.41, -0.94), IRON);
        m.beam(v(s * 2.99, 3.44, -0.92), v(s * 1.28, 5.04, -0.92), 0.31, 0.74, STONE);
    }
    let seal = v(0., 6.41, -1.32);
    m.hoop(seal, Z, 1.46, 0.156, 16, BRASS);
    m.hoop(seal, Z, 1.25, 0.05, 16, FLAME[region]);
    deathmask(m, seal - Z * 0.34, 0.99, FLAME[region]);
    m.rect(v(0., 2.12, 10.12), 6.4, 0.37, 0.69, IRON);
    // Treads are shallow enough to leave the camera on a continuous slope.
    if far {
        m.at(v(0., -6., 16.), Quat::from_rotation_x((DEPTH / STAIR).atan()), |m| {
            m.rect(Vec3::ZERO, 6.2, 0.08, STAIR.hypot(DEPTH), BRICK);
        });
        return;
    }
    for i in 0..64 {
        let h = -(i as f32) * 0.1875;
        let p = v(0., h, i as f32 * 0.5);
        m.rect(p + v(0., -0.11, 0.25), 6.22, 0.286, 0.512, shade(BRICK, rng.range(0.82, 1.22)));
        m.rect(p + v(0., 0.034, 0.441), 6.18, 0.016, 0.071, STONE);
        for s in [-1., 1.] {
            m.rect(p + v(2.51 * s, 0.041, 0.25), 0.11, 0.021, 0.51, if i % 4 == 0 { BRASS } else { IRON });
        }
    }
    for s in [-1., 1.] {
        m.rect(v(5.56 * s, 2., 5.), 5., 0.137, 10., SNOW);
        for j in 0..8 {
            let z = 2. + j as f32 * 4.;
            let floor = -z * DEPTH / STAIR;
            let top = if z <= 10. {
                2.
            } else if z <= 17. {
                0.42
            } else if z <= 24. {
                -2.2
            } else {
                -4.97
            };
            let a = v(3.04 * s, floor - 0.18, z);
            m.rect(a + Y * ((top - floor) * 0.5), 0.43, top - floor + 0.43, 0.65, STONE);
            m.rect(a + Y * 0.41, 0.68, 0.63, 0.99, GRANITE);
            if j % 2 == 1 {
                m.rect(a + v(-0.21 * s, 2.54, 0.), 0.47, 0.31, 0.73, BLACK);
                m.frustum(a + v(-0.32 * s, 2.67, 0.), 0.24, 0.11, 0.33, 8, BRASS);
            }
        }
        for j in 0..26 {
            let x = s * (0.13 + j as f32 * 0.097);
            m.frustum(v(x, 4.891, -1.19), -rng.range(0.17, 0.84), 0.057, 0., 5, ICE);
        }
    }
    // A brass funerary wheel can be sighted from the glider.
    let hub = v(0., 2.09, 56.);
    for r in [4., 8., 16., 18.] {
        m.hoop(hub, Y, r, 0.16, 48, IRON);
    }
    for j in 0..16 {
        let d = heading(j as f32 * TAU / 16.).at(0.);
        m.beam(hub + d * 4., hub + d * 20., 0.18, 0.14, BRASS);
        m.orb(hub + d * 24.6 - Y * 0.22, v(3.68, 0.46, 3.47), 7, FROST);
    }
}

fn deathmask(m: &mut Mesh, pos: Vec3, k: f32, eyes: Paint) {
    m.orb(pos + Y * 0.21 * k, v(0.71, 0.73, 0.44) * k, 10, BONE);
    m.rect(pos - Y * 0.34 * k, 0.76 * k, 0.64 * k, 0.53 * k, BONE);
    for sign in [-1., 1.] {
        let p = pos + v(sign * 0.286, 0.16, -0.39) * k;
        m.orb(p, v(0.227, 0.191, 0.101) * k, 8, BLACK);
        m.orb(p - Z * 0.095 * k, v(0.127, 0.076, 0.063) * k, 7, eyes);
        let tip = pos + v(1.24 * sign, 0.58, -0.02) * k;
        m.tube(pos + X * sign * 0.51 * k, tip, 0.244 * k, 0.124 * k, 7, BRASS);
        m.tube(tip, tip + v(0.23 * sign, 0.79, -0.13) * k, 0.127 * k, 0., 7, BONE);
    }
    m.tri(
        pos + v(0., 0., -0.461) * k,
        pos + v(0.093, -0.244, -0.43) * k,
        pos + v(-0.093, -0.244, -0.43) * k,
        BLACK,
    );
    for j in -2..=2 {
        m.rect(pos + v(j as f32 * 0.128, -0.553, -0.29) * k, 0.043 * k, 0.22 * k, 0.061 * k, BLACK);
    }
}

const MASONRY: [Paint; 4] = [TIMBER, ICE, IRON, GRANITE];
const FLAME: [Paint; 4] = [WINDOW, SOUL, FIRE, ARCANE];
const GLOW: [Vec3; 4] = [v(1., 0.49, 0.14), v(0.16, 0.88, 0.97), v(1., 0.15, 0.043), v(0.45, 0.34, 1.)];

fn gallery(m: &mut Mesh, r: usize, far: bool) {
    let edge = MASONRY[r];
    let color = FLAME[r];
    let stone = [0x01403936, 0x01546670, 0x01483936, 0x01484351][r];
    m.rect(Y * -0.04, BAY, 0.184, BAY, stone);
    // Coffered, ribbed vaults. Each bay owns a quarter of each pier.
    m.rect(Y * 6.95, BAY, 0.18, BAY, DARKSTONE);
    for side in 0..4 {
        m.at(Vec3::ZERO, rotate_y(side as f32 * FRAC_PI_2), |m| {
            m.rect(v(4.756, 3.4, 4.756), 0.488, 7., 0.488, edge);
            m.rect(v(4.689, 0.42, 4.689), 0.622, 0.824, 0.622, STONE);
            m.rect(v(4.654, 3.71, 4.654), 0.692, 0.28, 0.692, BRASS);
            m.rect(v(4.602, 3.99, 4.602), 0.796, 0.31, 0.796, edge);
            m.rect(v(0., 0.056, 4.14), 8.36, 0.015, 0.14, BLACK);
            m.rect(v(0., 0.061, 4.27), 8.61, 0.016, 0.034, BRASS);
            for s in [-1., 1.] {
                let mut a = v(4.71 * s, 3.94, 4.77);
                for j in 1..=4 {
                    let t = j as f32 * 0.25;
                    let b = v(s * (1. - t * t) * 4.7, 3.94 + t * 2.86, 4.77);
                    m.beam(a, b, 0.48, 0.414, if j % 2 == 0 { edge } else { shade(edge, 0.84) });
                    a = b;
                }
            }
            if far {
                return;
            }
            m.beam(v(4.7, 4.1, 4.7), v(3.4, 5.84, 3.4), 0.21, 0.19, edge);
            m.beam(v(3.4, 5.84, 3.4), v(0., 6.82, 0.), 0.22, 0.19, edge);
            m.rect(v(4.476, 2.41, 4.476), 0.17, 1.41, 0.17, BRASS);
            m.rect(v(4.453, 2.47, 4.453), 0.16, 0.79, 0.16, color);
            for y in [0.83, 1.83, 3.1] {
                m.rect(v(4.72, y, 4.72), 0.56, 0.131, 0.56, IRON);
            }
            for j in -3..=3 {
                m.rect(v(j as f32 * 1.098, 0.076, 4.14), 0.083, 0.02, 0.37, BRASS);
            }
            match r {
                0 => {
                    for dx in [0., 0.27] {
                        let a = v(4.54 - dx, 5.85, 4.45);
                        let b = v(3.94 - dx, 4.63, 3.88);
                        m.tube(a, b, 0.14, 0.094, 6, BARK);
                        m.tube(b, b + v(0.08, -1.21, 0.38), 0.096, 0., 6, BARK);
                    }
                }
                1 => {
                    for j in 0..10 {
                        let x = (j as f32 - 4.5) * 0.53;
                        m.frustum(
                            v(x, 6.74 - x.abs() * 0.31, 4.8),
                            -0.42 - (j as f32 * 3.71).sin().abs() * 0.89,
                            0.134,
                            0.,
                            5,
                            ICE,
                        );
                    }
                }
                2 => {
                    m.rect(v(0., 0.063, 3.91), 5.28, 0.023, 0.29, 0x11e9420b);
                    for k in -11..=11 {
                        m.rect(v(k as f32 * 0.241, 0.086, 3.91), 0.139, 0.04, 0.44, IRON);
                    }
                    m.tube(v(-5., 6.52, 2.4), v(5., 6.52, 2.4), 0.17, 0.17, 8, BRASS);
                }
                _ => {
                    m.hoop(v(4.29, 2.44, 4.29), v(1., 0., 1.), 0.34, 0.058, 10, BRASS);
                    m.frustum(v(4.376, 1.76, 4.376), -0.87, 0.124, 0., 6, BONE);
                }
            }
        });
    }
    m.cyl(Y * 5.31, 1.58, 0.046, 6, IRON);
    m.frustum(Y * 4.67, 0.44, 0.54, 0.37, 8, color);
    m.frustum(Y * 5.09, 0.31, 0.62, 0.14, 8, IRON);
    m.frustum(Y * 4.43, 0.25, 0.16, 0.59, 8, BRASS);
    if !far {
        m.hoop(Y * 4.9, Y, 0.85, 0.071, 16, BRASS);
        for i in 0..8 {
            let a = heading(i as f32 * TAU / 8.).at(0.);
            m.tube(Y * 5.8, a * 0.84 + Y * 4.91, 0.026, 0.036, 5, BRASS);
            m.frustum(Y * 4.88 + a * 0.84, -0.45, 0.069, 0., 5, edge);
        }
    }
}

fn sarcophagus(m: &mut Mesh, far: bool) {
    for (y, w, h, d, col) in [
        (0.19, 3.18, 0.37, 1.46, DARKSTONE),
        (0.7, 2.84, 0.72, 1.26, BRICK),
        (0.98, 3.01, 0.108, 1.39, BRASS),
        (1.11, 3.16, 0.16, 1.45, STONE),
    ] {
        m.rect(Y * y, w, h, d, col);
    }
    if !far {
        for s in [-1., 1.] {
            m.rect(X * s * 1.05 + Y * 0.76, 0.16, 0.92, 1.47, IRON);
            m.hoop(v(0., 0.699, s * 0.66), Z, 0.154, 0.044, 9, GOLD);
        }
        m.at(Y * 1.226, Quat::from_rotation_x(-FRAC_PI_2), |m| {
            super::models::rune(m, Vec3::ZERO, 0.48, BRASS);
        });
    }
}

// Niches face local -Z into the aisle.
fn niche(m: &mut Mesh, r: usize, far: bool) {
    m.rect(v(0., 0.251, -0.063), 8.93, 0.53, 0.24, DARKSTONE);
    m.rect(v(0., 4.9, -0.073), 7.2, 0.36, 0.28, MASONRY[r]);
    m.rect(v(0., 2.49, -0.077), 2.27, 4.12, 0.197, BLACK);
    for s in [-1., 1.] {
        m.rect(v(s * 1.16, 2.48, -0.14), 0.22, 4.51, 0.33, MASONRY[r]);
        m.beam(v(s * 1.22, 4.51, -0.14), v(0., 5.46, -0.14), 0.27, 0.33, MASONRY[r]);
        m.rect(v(s * 3., 2.44, -0.062), 2.22, 3.97, 0.148, IRON);
        m.rect(v(s * 3., 2.36, -0.152), 1.87, 3.49, 0.07, BLACK);
    }
    let light = FLAME[r];
    m.rect(v(0., 1.21, -0.133), 0.72, 1.4, 0.59, IRON);
    m.frustum(v(0., 1.86, -0.32), 0.37, 0.21, 0.51, 8, BRASS);
    m.frustum(v(0., 2.22, -0.32), 0.58, 0.347, 0.025, 7, light);
    if far {
        return;
    }
    if r == 3 || r == 0 {
        deathmask(m, v(0., 3.53, -0.31), 0.61, light);
    } else {
        m.hoop(v(0., 3.41, -0.22), Z, 0.81, 0.081, 13, BRASS);
        super::models::rune(m, v(0., 3.42, -0.29), 0.68, light);
    }
    for s in [-1., 1.] {
        let x = 3. * s;
        match r {
            0 => {
                for i in -2..=2 {
                    let sign = if i % 2 == 0 { 1. } else { -1. };
                    let a = v(x + i as f32 * 0.32, 0.71, -0.22);
                    let b = a + v(sign * 0.18, 3.45, 0.);
                    m.tube(a, b, 0.168, 0.124, 5, BARK);
                }
                for y in [1.08, 2.7, 3.76] {
                    m.rect(v(x, y, -0.369), 2.16, 0.129, 0.091, BRASS);
                }
                for i in -2..=2 {
                    m.tube(
                        v(x + i as f32 * 0.338, 1.1, -0.476),
                        v(x + i as f32 * 0.338, 3.79, -0.476),
                        0.023,
                        0.027,
                        5,
                        IRON,
                    );
                }
            }
            1 => {
                for i in -3..=3 {
                    let a = v(x + i as f32 * 0.281, 0.5, -0.172);
                    let k = (i as f32 * 1.59 + s * 0.75).sin();
                    m.tube(a, a + v(0.25 * k, 2.17 + k, -0.23), 0.238, 0., 6, ICE);
                    m.frustum(a + Y * 3.91, -0.81 + k * 0.34, 0.156, 0., 5, FROST);
                }
                m.hoop(v(x, 2.93, -0.237), Z, 0.7, 0.044, 12, SOUL);
            }
            2 => {
                m.rect(v(x, 1.82, -0.19), 1.5, 2., 0.052, 0x11d83a0a);
                for i in -3..=3 {
                    m.rect(v(x + i as f32 * 0.241, 1.82, -0.25), 0.133, 2.3, 0.121, IRON);
                }
                for i in 0..4 {
                    m.rect(v(x, 0.83 + i as f32 * 0.678, -0.32), 1.79, 0.12, 0.19, IRON);
                }
                m.hoop(v(x, 3.46, -0.29), Z, 0.38, 0.059, 10, BRASS);
            }
            _ => {
                m.rect(v(x, 2.51, -0.25), 1.24, 3.27, 0.064, WINE);
                super::models::rune(m, v(x, 2.79, -0.34), 0.73, GOLD);
                for j in -3..=3 {
                    let height = 0.43 + 0.21 * (j as f32 * 0.89).sin();
                    let a = v(x + 0.225 * j as f32, 0.59, -0.372);
                    m.cyl(a, height, 0.067, 5, BONE);
                    m.frustum(a + Y * height, 0.14, 0.049, 0., 5, WINDOW);
                }
            }
        }
    }
}

pub fn entrance_lights(s: &mut Scene, prop: Prop, r: usize) {
    let p = prop.pos;
    let x = Vec2::from_angle(prop.yaw);
    let z = x.perp();
    for side in [-1., 1.] {
        for d in [0.94, 16.94] {
            s.flame(p + (x * side * 6.68 + z * d).at(3.37), 1.82);
        }
        let seal = p + (x * side * 4.35 - z * 1.92).at(3.);
        s.glow(seal, 3.38, GLOW[r] * 0.43);
        s.light(seal, 4., GLOW[r] * 1.87);
        if r == 2 {
            s.flame(p + (x * side * 4.35).at(12.34), 2.04);
        }
        for i in 0..4 {
            let d = 6. + 8. * i as f32;
            let a = p + (x * 2.72 * side + z * d).at(2.74 - d * DEPTH / STAIR);
            s.flame(a, 0.86);
        }
    }
    let sigil = p + (-z * 2.16).at(6.36);
    s.glow(sigil, 5., GLOW[r] * 0.81);
    s.light(sigil, 8.34, GLOW[r] * 4.92);
}

pub fn lamp(s: &mut Scene, floor: Vec3, r: usize) {
    let p = floor + Y * 4.81;
    let flicker = 1. + 0.09 * (s.cam.time * 5.16 + p.x + p.z * 9.2).sin();
    s.glow(p, 4.74, GLOW[r] * 0.48);
    s.light(p - Y * 0.65, 10.8, GLOW[r] * 6.1 * flicker + v(0.66, 0.87, 1.26));
}
pub fn sconce(s: &mut Scene, prop: Prop, r: usize) {
    let p = prop.pos + heading(prop.yaw).at(2.44);
    if r == 0 || r == 2 {
        s.flame(p - (heading(prop.yaw) * 0.6).at(0.16), 0.79);
    } else {
        s.glow(p, 2.71, GLOW[r] * 0.76);
        s.light(p, 7.2, GLOW[r] * 3.24);
    }
}
