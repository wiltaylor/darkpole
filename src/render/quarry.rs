//! The same articulated quadrupeds appear in the journal and in the wild.
//! Keep decorations in animal space so they move with the head and stride.
use super::{
    Camera, Scene,
    figures::{Pose, horns},
    mesh::*,
};
use crate::{game::*, math::*, world::*};
use glam::{Quat, Vec3, vec2, vec3 as v};
use std::f32::consts::{PI, TAU};
const X: Vec3 = Vec3::X;
const Y: Vec3 = Vec3::Y;
const Z: Vec3 = Vec3::Z;
const BLUE: Paint = 0x113ee2fc;
const PURPLE: Paint = 0x11b284ff;
const GARNET: Paint = 0x04812919;
fn tint(r: usize) -> Vec3 {
    [v(2.9, 0.077, 0.023), v(0.14, 1.68, 2.6), v(3.4, 0.6, 0.036), v(1.1, 0.39, 2.)][r]
}
fn bell(m: &mut Mesh, p: Vec3, size: f32) {
    m.hoop(p + Y * 0.51 * size, Z, size * 0.21, size * 0.058, 7, BRASS);
    m.frustum(p - Y * 0.42 * size, size * 0.87, size * 0.51, size * 0.28, 8, GOLD);
    m.cyl(p - Y * 0.46 * size, size * 0.13, size * 0.57, 8, BRASS);
    m.orb(p - Y * size * 0.56, Vec3::splat(0.164 * size), 6, IRON);
}
pub(super) fn regalia(m: &mut Mesh, r: usize, base: Vec3, neck: Vec3, h: f32, t: f32, far: bool) {
    let bright = [EVIL, BLUE, FIRE, PURPLE][r];
    let mask = [BONE, ICE, IRON, BRASS][r];
    let snout = neck - Z * h * 0.62;
    m.orb(snout, v(0.89, 1., 0.82) * h, 8, mask);
    m.tube(snout + Y * 0.55 * h, snout - Z * h * 1.27 - Y * h * 0.22, 0.58 * h, 0.36 * h, 6, mask);
    let jewel = snout + v(0., 0.75, -0.64) * h;
    m.orb(jewel, v(0.31, 0.36, 0.24) * h, 5, GOLD);
    m.orb(jewel - Z * 0.143 * h, v(0.21, 0.26, 0.222) * h, 5, bright);
    if r == 0 {
        let start = neck + Y * 0.144;
        horns(m, start, 1.25, GARNET, far);
        horns(m, start - Z * 0.048, 0.73, BONE, far);
        for side in [-1., 1.] {
            let horn = start + v(side * 0.583, 0.688, 0.128);
            let end = horn + v(0.034 * (t * 1.3).cos(), -0.35, 0.);
            m.beam(horn, end, 0.015, 0.015, BRASS);
            bell(m, end, 0.123);
        }
    }
    for side in [-1., 1.] {
        let eye = snout + v(0.591 * side, 0.224, -0.548) * h;
        m.orb(eye, v(0.38, 0.275, 0.237) * h, 6, BLACK);
        m.orb(eye + v(0.097 * side, 0., -0.112) * h, v(0.246, 0.129, 0.215) * h, 6, bright);
        let tooth = neck + v(side * 0.424, -0.39, -1.46) * h;
        m.tube(tooth, tooth + v(0.051 * side, -0.67, 0.12) * h, h * 0.117, 0., 6, BONE);
        match r {
            0 => {
                for j in 0..6 {
                    let z = -0.414 + j as f32 * 0.138;
                    let p = base + v(side * 0.184, 0.257, z);
                    let q = base + v(side * 0.307, -0.065, z + 0.054);
                    m.tube(p, q, 0.027, 0.018, 5, BONE);
                    m.tube(q, q + v(-side * 0.107, -0.24, 0.031), 0.019, 0., 5, GARNET);
                }
            }
            1 => {
                for i in 0..3 {
                    let a = 0.31 + i as f32 * 0.6;
                    let root = neck + v(side * 0.058, 0.074, -0.027);
                    let p = root + v(side * a.sin(), a.cos(), 0.29) * 0.166;
                    m.tube(root, p, 0.029, 0., 5, ICE);
                    m.tube(p, p + (p - root) * 0.26, 0.007, 0., 5, BLUE);
                }
                m.hoop(base + v(0., 0.087, 0.096), Z, 0.284, 0.009, 26, BRASS);
            }
            2 => {
                for j in 0..7 {
                    let z = -0.396 + j as f32 * 0.109;
                    let p = base + v(side * 0.102, 0.174, z);
                    let q = p + v(side * 0.194, 0.218 - (j as f32) * 0.02, 0.21);
                    m.tube(p, q, 0.084, 0., 5, BLACK);
                    m.tube(p + v(side * 0.031, 0.03, 0.), q + Y * 0.049, 0.019, 0., 5, FIRE);
                    m.beam(p, base + v(side * 0.221, -0.018, z + 0.077), 0.022, 0.017, FIRE);
                }
            }
            _ => {
                let shoulder = base + v(0.459 * side, 0.34, -0.421);
                m.orb(shoulder, v(0.319, 0.282, 0.411), 7, IRON);
                for j in 0..3 {
                    let center = shoulder + v(side * 0.198, -0.076, -0.2 + 0.206 * j as f32);
                    m.tube(center, center + v(0.264 * side, 0.529, 0.144), 0.081, 0., 6, BONE);
                    let q = center
                        + v(0.071 * side, -0.28 - 0.156 * (j % 2) as f32, 0.042 * (t * 2. + j as f32).sin());
                    m.beam(center, q, 0.039, 0.039, GOLD);
                    bell(m, q, 0.202);
                }
            }
        }
    }
}
pub(super) fn aura(s: &mut Scene, a: &Actor, r: usize) {
    let p = a.head();
    let light = tint(r) * (0.37 + if a.windup > 0. { 1. } else { 0. });
    s.light(p + Vec3::Y * 0.27, 3.2, light);
    if a.windup > 0. {
        s.glow(p, 2.3, light * 0.45);
    }
}
pub fn hunt_portrait(aspect: f32, time: f32, r: usize) -> Scene {
    let l = &LEGENDS[r];
    let mut cam = Camera::new(Vec3::ZERO, aspect);
    let screen = 900f32.max(1600. / aspect);
    let unit = [0.00552, 0.00154, 0.00231, 0.00437][r] * l.scale;
    let d = unit * 1774.;
    cam.fov = 2. * (0.5 * screen * unit / d).atan();
    cam.exposure = 1.09;
    cam.time = time;
    let mut s = Scene::new(cam);
    let m = &mut s.moving;
    let center = v(332. * unit, -190. * unit, -d);
    let behind = v(330. * unit, 24. * unit, -d) * 1.7;
    let scale = unit * 1.7;
    m.rect(behind, scale * 5300., scale * 4400., scale * 17., 0x03121a20);
    let halo = behind + Z * scale * 15.;
    for rad in [249., 261., 293., 296.] {
        m.hoop(halo, Z, rad * scale, scale * 0.97, 120, 0x045f4b37);
    }
    for j in 0..64 {
        let theta = j as f32 / 64. * TAU;
        let dir = v(theta.sin(), theta.cos(), 0.);
        m.beam(
            halo + dir * scale * 264.,
            halo + dir * scale * if j % 4 == 0 { 291. } else { 278. },
            scale * 1.4,
            scale,
            BRASS,
        );
        if j % 8 == 0 {
            m.orb(halo + dir * scale * 305., Vec3::splat(scale * 3.8), 6, GOLD);
        }
    }
    m.cyl(center - Y * unit * 46., unit * 40., unit * 321., 48, 0x01212b38);
    m.cyl(center - Y * unit * 14., unit * 5., unit * 325., 48, BRASS);
    m.cyl(center - Y * unit * 9., unit * 9., unit * 325., 48, 0x01576879);
    for r in [279., 304.] {
        m.hoop(center, Y, unit * r, unit * 1.65, 64, BRASS);
    }
    let mut rng = Rng::new(3320234);
    for _ in 0..106 {
        let h = rng.dir() * rng.range(176., 318.);
        m.orb(
            center + h.at(0.) * unit,
            v(rng.range(4., 23.), rng.range(1., 7.), rng.range(5., 27.)) * unit,
            5,
            SNOW,
        );
    }
    let yaw = -2.11 + 0.19 * (time * 0.52).sin();
    let mut pose = Pose::idle(l.kind, center, yaw, time);
    pose.quarry = Some(r);
    pose.draw(m);
    s.light(center + v(-230., 381., 343.) * unit, 1016. * unit, v(2.041, 2.16, 2.37));
    s.light(center + v(269., 318., 59.) * unit, 826. * unit, v(0.56, 0.82, 1.36));
    s.light(center + v(116., 295., -212.) * unit, 950. * unit, tint(r) * 2.57);
    s.light(halo + Z * unit * 308., 1521. * unit, tint(r) * 3.66);
    s.glow(halo + Z * unit * 75., 826. * unit, tint(r) * 0.39);
    for _ in 0..115 {
        let u = (time * rng.range(0.029, 0.133) + rng.unit()).fract();
        let h = rng.range(-400., 400.);
        let point = center + v(h, 511. * u - 37., rng.range(-416., 243.)) * unit;
        s.sprite(
            point,
            vec2(1., 2.) * unit * rng.range(0.34, 1.9),
            tint(r).extend((u * PI).sin()),
            1.11,
            0.34,
            true,
        );
    }
    s
}
/// A trail is visible once a hunter has read its first sign. Its colour
/// pulses along the direction of travel. Ordinary footprints share the
/// same species-specific stamps, deformed to the local snow surface.
pub(super) fn trails(s: &mut Scene, w: &World, g: &Game) {
    let eye = s.cam.eye.flat();
    let time = s.cam.time;
    for (r, stage) in g.run.hunts.iter().enumerate() {
        let Some(n) = stage.clue() else { continue };
        let path = &w.hunt_paths[r];
        if eye.distance_squared(path[n]) > 145. * 145. {
            continue;
        }
        let p = w.ground(path[n]);
        let from = path[n.saturating_sub(1)];
        let to = path[n + 1];
        if n > 0 {
            for (k, segment) in w.hunt_tracks[r][n - 1].windows(3).enumerate() {
                let facing = (segment[2] - segment[0]).normalize_or_zero();
                let pos = segment[1] + facing.perp() * if k % 2 == 0 { 0.263 } else { -0.263 };
                if pos.distance_squared(eye) > 52. * 52. {
                    continue;
                }
                let step = Spoor { pos, facing, species: LEGENDS[r].kind, blood: false, born: 0. };
                let phase = (k as f32 * 0.051 - time * 0.53).rem_euclid(1.);
                super::tracking::footprint(
                    &mut s.moving,
                    w,
                    step,
                    if phase < 0.13 { BLUE } else { 0x1040809e },
                    1.42,
                );
                if phase < 0.19 {
                    s.glow(w.ground(pos) + Y * 0.116, 0.52, v(0.11, 0.51, 0.88) * (1. - phase / 0.19));
                }
            }
        }
        let yaw = bearing(to - from);
        if eye.distance(path[n]) < 74. {
            s.moving.at(p, rotate_y(yaw), |m| sign(m, r, n));
            s.light(p + Y * 0.93, 3.71, v(0.053, 0.64, 1.037));
            for i in 0..21 {
                let d = heading(time * 0.72 + i as f32 * 2.4);
                let u = (time * 0.31 + i as f32 * 0.618).fract();
                let q = p + (d * 0.612 * (1. - u)).at(0.18 + u * 1.53);
                s.sprite(q, vec2(0.009, 0.017), v(0.16, 2., 3.7).extend((PI * u).sin()), 1.11, -0.24, true);
            }
        }
    }
    if eye.distance_squared(SITES[HOME].pos) < 93. * 93. && g.run.hunts.contains(&HuntStage::Taken) {
        let shrine = w.ground(SITES[HOME].pos + vec2(-10., 3.));
        let p = shrine + v(0.49, 3.68, 0.);
        s.moving.at(p, Quat::from_rotation_y(PI * 0.5), |m| trophies(m, &g.run));
        s.light(p + v(1.5, 0.46, 0.), 6., v(2.31, 1.41, 0.91));
    }
}
fn chain(m: &mut Mesh, p: Vec3, n: usize) {
    for i in 0..n {
        let point = p + v((i as f32 * 0.612).sin() * 0.117, 0., i as f32 * 0.131);
        m.hoop(point, if i % 2 == 0 { X } else { Y }, 0.094, 0.019, 8, if i % 2 == 0 { IRON } else { BRASS });
    }
}
fn sign(m: &mut Mesh, r: usize, n: usize) {
    let root = Y * 0.13;
    m.orb(root - Y * 0.134, v(0.94, 0.056, 0.66), 10, 0x0a476b7b);
    match (r, n) {
        (0, 0) => {
            for side in [-1., 1.] {
                let a = root + v(side * 0.079, 0.016, -side * 0.103);
                let b = root + v(side * 0.99, 0.216, -side * 0.078);
                m.beam(a, b, 0.12, 0.216, TIMBER);
                m.beam(b - Y * 0.25, b + Y * 0.41, 0.087, 0.094, PLANK);
                for i in 0..if side > 0. { 4 } else { 5 } {
                    let k = a.lerp(b, (i as f32 + 0.51) / 5.);
                    m.hoop(k, X, 0.153, 0.026, 9, GOLD);
                }
            }
            chain(m, root + v(0.61, 0.08, -0.29), 10);
        }
        (0, 1) => {
            m.cyl(-Y * 0.13, 1.07, 0.18, 7, BARK);
            for side in [-1., 1.] {
                let top = v(side * 0.47, 1.1, side * 0.19);
                m.tube(Y * 0.459, top, 0.097, 0.041, 6, BARK);
                m.beam(top - Y * 0.18, X * 0.82 * side + root, 0.093, 0.025, LEATHER);
                m.hoop(top - Y * 0.18, Z, 0.131, 0.022, 8, GOLD);
            }
        }
        (0, _) => horns(m, root, 1.39, GARNET, false),
        (1, 0) => {
            m.hoop(root, Y, 0.67, 0.043, 12, STEEL);
            m.hoop(root, Z, 0.46, 0.036, 12, IRON);
            for j in 0..16 {
                let d = heading(j as f32 * TAU / 16.).at(0.);
                let q = root + d * 0.67;
                m.tube(q, q - d * 0.1 + Y * 0.213, 0.063, 0., 5, STEEL);
            }
        }
        (1, 1) => {
            for i in 0..19 {
                let dir = heading(i as f32 * 2.41);
                let p = root + (dir * (0.19 + i as f32 * 0.022)).at(-0.074);
                m.tube(
                    p,
                    p + v(0.36, 0.094, 0.141) * ((i % 3 + 1) as f32 * 0.72),
                    0.106,
                    0.,
                    6,
                    if i % 3 == 0 { ICE } else { SNOW },
                );
            }
        }
        (1, _) => {
            for j in 0..8 {
                let u = heading(j as f32 * TAU / 8.).at(0.);
                let p = root + u * 0.587;
                m.tube(p, p + u * 0.307 + Y * 0.57, 0.148, 0., 5, ICE);
                m.orb(p - u * 0.22, Vec3::splat(0.111), 6, BONE);
                m.orb(p - u * 0.275 + Y * 0.077, Vec3::splat(0.046), 6, BLACK);
            }
        }
        (2, 0) => {
            m.hoop(root, Y, 0.541, 0.096, 13, BLACK);
            m.hoop(root + Y * 0.044, Y, 0.621, 0.021, 13, FIRE);
            m.orb(root + Z * 0.671, v(0.176, 0.139, 0.193), 6, BRASS);
        }
        (2, 1) => {
            chain(m, root + v(-0.47, 0., -0.7), 13);
            chain(m, root + v(0.42, 0., -0.53), 8);
            m.hoop(root + Y * 0.18, Z, 0.267, 0.062, 9, STEEL);
        }
        (2, _) => {
            for j in 0..22 {
                let d = heading(j as f32 * 2.4) * j as f32 * 0.036;
                m.orb(root + d.at(0.), v(0.201, 0.149, 0.139), 5, if j % 4 == 0 { FIRE } else { DARKSTONE });
            }
        }
        (3, 0) => {
            for i in 0..9 {
                let a = X * (i as f32 - 4.) * 0.16;
                let b = a + Y * 0.17 - Z * 0.64;
                m.beam(
                    b,
                    a + Y * 0.04 + Z * (0.51 + (i % 3) as f32 * 0.149),
                    0.19,
                    0.07,
                    if i % 4 == 0 { GOLD } else { WINE },
                );
            }
            bell(m, root + v(0., 0.32, -0.59), 0.551);
        }
        (3, 1) => {
            m.at(root + X * 0.27 + Y * 0.304, Quat::from_rotation_z(1.88), |m| bell(m, Vec3::ZERO, 0.93));
            m.hoop(root - X * 0.57, Y, 0.35, 0.066, 9, GOLD);
            chain(m, root + v(-0.56, 0.03, -0.21), 5);
        }
        _ => {
            for j in 0..6 {
                let p = root + Z * (j as f32 * 0.221 - 0.551);
                m.hoop(p, Z, 0.49 - j as f32 * 0.036, 0.042, 9, BONE);
                m.tube(p - Y * 0.19, p + v(0.46, 0.13, -0.04), 0.109, 0., 4, ICE);
            }
        }
    }
}
fn trophies(m: &mut Mesh, run: &Run) {
    m.rect(Vec3::ZERO, 6.13, 0.277, 0.28, TIMBER);
    m.rect(Y * 0.16, 6.21, 0.082, 0.38, SNOW);
    let center = -Y * 0.677;
    for i in 0..4 {
        let offset = (i as f32 - 1.5) * 1.481;
        let hub = center + X * offset;
        m.rect(X * offset, 0.113, 0.294, 0.312, BRASS);
        m.beam(hub, hub + Y * 0.66, 0.041, 0.048, IRON);
        m.tube(hub - Z * 0.12, hub + Z * 0.139, 0.481, 0.557, 8, PLANK);
        m.hoop(hub + Z * 0.137, Z, 0.534, 0.042, 8, if run.trophy(i) { GOLD } else { IRON });
        m.hoop(hub + Z * 0.149, Z, 0.473, 0.014, 8, BRASS);
        let front = hub + Z * 0.19;
        if !run.trophy(i) {
            super::models::rune(m, front, 0.29, IRON);
            continue;
        }
        match i {
            0 => {
                horns(m, front - Y * 0.217, 0.659, GARNET, false);
                m.orb(front - Y * 0.224, v(0.142, 0.18, 0.116), 7, BONE);
                m.orb(front - Y * 0.216 + Z * 0.108, Vec3::splat(0.052), 5, EVIL);
            }
            1 => {
                m.orb(front - Y * 0.122, v(0.241, 0.214, 0.092), 7, STEEL);
                m.orb(front - Y * 0.104 + Z * 0.074, v(0.139, 0.106, 0.047), 6, BLUE);
                for j in 0..4 {
                    let d = j as f32 - 1.5;
                    m.orb(front + v(d * 0.161, 0.261 - d.abs() * 0.073, 0.), v(0.067, 0.094, 0.073), 6, SNOW);
                }
            }
            2 => {
                m.tube(front + v(0.044, 0.319, 0.), front - Y * 0.09, 0.161, 0.112, 7, BONE);
                m.tube(front - Y * 0.09, front + v(-0.181, -0.348, 0.04), 0.112, 0., 6, FIRE);
                m.hoop(front + Y * 0.194, Y, 0.146, 0.023, 9, GOLD);
            }
            _ => {
                m.orb(front, v(0.354, 0.365, 0.092), 7, FROST);
                bell(m, front + Z * 0.199, 0.461);
                m.orb(front + v(0., 0., 0.38), Vec3::splat(0.055), 6, PURPLE);
            }
        }
    }
    for side in [-1., 1.] {
        m.beam(v(side * 2.87, 0., -0.154), v(side * 0.21, -0.99, -0.459), 0.14, 0.123, PLANK);
    }
}
