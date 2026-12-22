//! The seat of each warden sits above a common stone nave. All lengths
//! are in local metres. +Z faces the portal. Material 19 marks votive
//! lights, which change colour with the ownership of this particular keep.
use super::{mesh::*, models::rune, scene::Scene};
use crate::world::{CITADEL, Prop};
use glam::{Mat4, Quat, Vec3, vec2, vec3 as v};
use std::f32::consts::{PI, TAU};

const X: Vec3 = Vec3::X;
const Y: Vec3 = Vec3::Y;
const Z: Vec3 = Vec3::Z;
const AMBER: Paint = 0x13ff5d16;
const BLUE: Paint = 0x1359faff;
const VIOLET: Paint = 0x13d050ff;
const EMBER: Paint = 0x13ff170b;
const IVORY: Paint = 0x07e2c590;

pub fn build(m: &mut Mesh, site: usize, far: bool) {
    match site {
        4 => antlers(m, far),
        8 => crystal(m, far),
        12 => belfry(m, far),
        16 => organ(m, far),
        CITADEL => crown(m, far),
        _ => unreachable!(),
    }
}

fn tower(m: &mut Mesh, height: f32, material: Paint, light: Paint, far: bool) {
    m.rect(Y * (height + 10.) * 0.5, 10., height - 10., 10., material);
    for y in [16., 19.5, height - 1.4] {
        m.rect(Y * y, 11., 0.84, 11., BLACK);
        m.rect(Y * (y + 0.52), 10.96, 0.21, 10.96, FROST);
    }
    for n in 0..4 {
        m.at(Vec3::ZERO, rotate_y(n as f32 * PI * 0.5), |m| {
            for i in [-1., 0., 1.] {
                let a = v(i * 2.45, 20., 5.08);
                let h = height - 23.;
                m.rect(a + Y * h * 0.5, 1.54, h + 0.28, 0.17, BLACK);
                m.rect(a + Y * h * 0.5 + Z * 0.11, 0.76, h, 0.09, light);
                if !far {
                    for j in 0..4 {
                        m.rect(a + v(0., h * j as f32 * 0.25, 0.26), 1.4, 0.19, 0.13, IRON);
                    }
                }
            }
            let p = v(4.91, 12., 4.97);
            m.tube(p, p + Y * (height - 10.), 1.05, 0.72, 6, DARKSTONE);
            m.frustum(p + Y * (height - 10.), 4.34, 0.9, 0., 6, IRON);
        });
    }
}

fn tine(m: &mut Mesh, points: &[(Vec3, f32)], color: Paint) {
    for &[(a, r), (b, t)] in points.array_windows() {
        m.tube(a, b, r, t, 7, color);
        if t > 0.5 {
            m.orb(b, Vec3::splat(t), 6, color);
        }
    }
}

// A bleached caribou mask over a black-timber hunting lodge.
fn antlers(m: &mut Mesh, far: bool) {
    tower(m, 32., TIMBER, AMBER, far);
    let p = v(0., 35.5, 7.6);
    m.tube(p - Z * 8., p, 7.33, 7.82, 12, BARK);
    m.hoop(p, Z, 7.65, 0.8, 16, BRASS);
    m.hoop(p + Z * 0.38, Z, 7.13, 0.23, 16, AMBER);
    m.orb(p + Z * 2., v(5.83, 6.81, 3.76), 12, IVORY);
    m.tube(p + v(0., -3., 3.), p + v(0., -11., 6.3), 3.34, 1.69, 6, IVORY);
    m.tube(p + v(0., -7.16, 5.89), p + v(0., -10.85, 7.42), 0.077, 1.16, 5, BLACK);
    for s in [-1., 1.] {
        let at = |x, y, z| p + v(x * s, y, z);
        let eye = at(3.48, 0., 4.41);
        m.at(eye, Quat::from_rotation_z(0.51 * s), |m| {
            m.orb(Vec3::ZERO, v(2.39, 1.37, 1.04), 10, BLACK);
            m.orb(-X * s * 0.33 + Z, v(0.89, 0.55, 0.4), 8, EMBER);
        });
        m.tube(at(0.4, 0.9, 5.42), at(7., 3.7, 4.), 0.88, 0.49, 5, BONE);
        m.tube(at(5., -1.1, 3.), at(2.36, -6., 4.6), 1.19, 0.31, 5, BONE);
        let a = at(7.9, 8.8, 3.2);
        let b = at(14.5, 12., 4.7);
        let c = at(20.2, 17.6, 6.4);
        tine(m, &[(at(2., 4., 2.), 1.84), (a, 1.66), (b, 1.28), (c, 0.89), (at(22.4, 28.3, 4.1), 0.)], BONE);
        tine(m, &[(a, 1.3), (at(5.6, 14., 3.6), 0.82), (at(6., 19.8, 4.6), 0.)], IVORY);
        tine(m, &[(b, 1.1), (at(12.65, 19., 3.4), 0.83), (at(14.7, 26., 2.6), 0.)], IVORY);
        tine(m, &[(c, 0.84), (at(27., 22.6, 7.2), 0.61), (at(30.3, 29.9, 6.7), 0.)], BONE);
        tine(m, &[(b, 1.), (at(24., 11., 5.), 0.64), (at(30., 15., 4.4), 0.)], BONE);
        if !far {
            for (i, end) in [a, b, c].into_iter().enumerate() {
                let q = end - Y * (8.7 + 3.2 * (i % 2) as f32);
                m.tube(end, q, 0.105, 0.105, 5, BLACK);
                m.hoop(q - Y, Z, 1.03, 0.29, 9, GOLD);
                m.frustum(q - Y * 2.6, 2.3, 0.84, 0.05, 7, AMBER);
                m.frustum(q - Y * 2.6, -4., 0.79, 0., 6, IRON);
            }
            for k in 0..4 {
                let a = at(1.48 + k as f32 * 0.16, -9.9 + k as f32 * 0.63, 6.76);
                m.tube(a, a - Y * 1.21, 0.26, 0.14, 5, IVORY);
            }
        }
    }
    rune(m, p + v(0., 3.31, 5.43), 1.68, EMBER);
}

// Split shards cradle an ice rose, braced against the wind by an iron orrery.
fn crystal(m: &mut Mesh, far: bool) {
    tower(m, 29., ICE, BLUE, far);
    for s in [-1., 1.] {
        for (x, y, z, dx, dy, radius) in [
            (1., 13., -3., 3., 55., 4.7),
            (3., 16., -1., 11., 64., 3.95),
            (3., 12., 4., 21., 53., 3.7),
            (3., 15., 4., 28., 43., 3.12),
            (2., 14., 5., 31., 34., 2.63),
            (1., 15., 6., 19., 25., 2.21),
        ] {
            let a = v(s * x, y, z);
            let c = v(s * dx, dy, z + 3.4);
            let b = a.lerp(c, 0.72);
            m.tube(a, b, radius * 0.42, radius, 5, 0x0a4b8cad);
            m.tube(b, c, radius, 0., 5, 0x0a98d5f3);
            m.tube(b, b.lerp(c, 0.049), radius * 1.025, radius * 0.978, 5, BLUE);
            if !far {
                let f = b + Z * radius;
                m.tube(f, c, 0.21, 0.018, 4, SNOW);
                m.tube(a + Z * (radius * 0.51), f, 0.09, 0.28, 4, FROST);
            }
        }
    }
    let p = v(0., 37., 12.5);
    for r in [10.4, 8.96] {
        m.hoop(p, Z, r, 0.67, 24, STEEL);
    }
    m.hoop(p + Z * 0.34, Z, 10.4, 0.23, 36, BLUE);
    m.tube(p - Z * 8., p, 3.4, 9.3, 12, 0x0a123353);
    for i in 0..12 {
        let large = i % 2 == 0;
        m.at(p, Quat::from_rotation_z(i as f32 * TAU / 12.), |m| {
            m.tube(Z * 0.4, v(0., if large { 15. } else { 9.6 }, 0.4), 0.97, 0.04, 6, BLUE);
            if large {
                for s in [-1., 1.] {
                    m.tube(v(0., 5., 0.59), v(s * 3.1, 8.43, 0.73), 0.4, 0.14, 5, BLUE);
                }
                m.frustum(Y * 9.24, 1.82, 0.92, 0.92, 7, STEEL);
            }
        });
    }
    m.orb(p + Z * 1.23, Vec3::splat(2.38), 7, FROST);
    m.orb(p + Z * 2.64, Vec3::splat(1.62), 7, BLUE);
}

// The foundry is an open ironwork frame. Its great bell moves separately.
fn belfry(m: &mut Mesh, far: bool) {
    tower(m, 28., IRON, AMBER, far);
    for s in [-1., 1.] {
        let f = v(s * 8.5, 17., 7.3);
        m.rect(f + Y * 17., 2.4, 35.5, 4., DARKSTONE);
        m.rect(f + v(0., 19., 2.19), 0.94, 32., 0.54, IRON);
        m.rect(f + v(0., 19., 2.5), 0.31, 28., 0.24, AMBER);
        m.beam(f + Y * 23.4, f + v(-s * 6., 32., 0.), 1.49, 2.19, BLACK);
        m.frustum(f + Y * 35., 4., 1.4, 0., 4, BRASS);
        for j in 0..5 {
            let dx = (j as f32 - 1.7) * 3.41;
            let stack = v((14.9 + dx) * s, 8., -0.64 * dx - 3.2);
            let h = 52. - j as f32 * 5.1;
            let radius = 2.9 - j as f32 * 0.24;
            m.tube(stack, stack + Y * h, radius, radius * 0.78, 8, 0x01694937);
            for k in [0.43, 0.81, 0.94, 1.] {
                m.cyl(stack + Y * (h * k), 1.17, radius, 8, BLACK);
                m.cyl(stack + Y * (h * k + 1.19), 0.37, radius * 0.95, 8, AMBER);
            }
            if !far {
                m.tube(stack + v(0., 7., radius), stack + v(0., h - 6., 0.91 * radius), 0.34, 0.34, 6, IRON);
                let joint = stack + Y * (h * 0.81);
                m.tube(joint, f + Y * (h * 0.52), 0.57, 0.57, 6, BRASS);
            }
        }
    }
    for h in [27.6, 49.9] {
        m.rect(v(0., h, 7.2), 22.1, 2.4, 4.46, BLACK);
        m.rect(v(0., h + 1.26, 7.2), 22.64, 0.39, 4.86, BRASS);
        m.rect(v(0., h, 9.48), 21.7, 0.43, 0.21, AMBER);
        if !far {
            for i in -4..=4 {
                m.orb(v(i as f32 * 2.3, h, 9.7), Vec3::splat(0.46), 7, IRON);
            }
        }
    }
    m.tube(v(-9., 46., 7.), v(9., 46., 7.), 1.16, 1.16, 10, BRASS);
}

fn great_bell(m: &mut Mesh, occupied: bool, far: bool) {
    let light = if occupied { FIRE } else { SOUL };
    let n = if far { 10 } else { 20 };
    m.cyl(-Y * 4., 5., 1.72, n, BLACK);
    for (base, h, r, t, paint) in [
        (-13., 2., 6.65, 5.27, BRASS),
        (-11., 1., 5.27, 4.5, IRON),
        (-10., 5., 4.5, 3.79, BRASS),
        (-5., 2., 3.79, 2.04, GOLD),
    ] {
        m.frustum(Y * base, h, r, t, n, paint);
    }
    for (h, r) in [(-13.3, 6.69), (-11., 5.53), (-5.69, 4.27)] {
        m.cyl(Y * h, 0.5, r, n, light);
        m.cyl(Y * (h + 0.46), 0.62, r + 0.02, n, BLACK);
    }
    for i in 0..10 {
        m.at(Vec3::ZERO, rotate_y(i as f32 * TAU / 10.), |m| {
            m.tube(v(0., -6., 4.), v(0., -10.3, 4.57), 0.25, 0.25, 5, DARKSTONE);
            if !far {
                m.orb(v(0., -7.8, 4.48), v(0.39, 0.7, 0.41), 6, light);
            }
        });
    }
}

// A cathedral built around a relic, its organ pipes capped with bone.
fn organ(m: &mut Mesh, far: bool) {
    tower(m, 36., 0x01312a3e, VIOLET, far);
    for side in [-1., 1.] {
        for k in 0..8 {
            let h = 61.8 - (k as f32 * 0.61).sin() * 6.2 - k as f32 * 2.;
            let x = side * (2.45 + k as f32 * 2.59);
            let q = v(x, 0., -2.3 + k as f32 * 0.75);
            m.frustum(q + Y * 12., h - 12., 1.64, 1.33, 9, 0x037b7281);
            m.cyl(q + Y * (h - 4.), 3.46, 1.53, 8, DARKSTONE);
            m.cyl(q + Y * (h - 0.55), 0.57, 1.69, 8, BRASS);
            m.frustum(q + Y * h, 4.91, 1.64, 0., 8, IVORY);
            m.rect(q + v(0., h - 2.21, 1.52), 0.54, 2.21, 0.18, VIOLET);
            if !far {
                for y in [21., 25., 29., 32.] {
                    m.cyl(q + Y * y, 0.64, 1.68, 8, GOLD);
                }
            }
        }
    }
    let p = v(0., 37., 8.75);
    m.hoop(p, Z, 12., 1.11, 32, BRASS);
    m.hoop(p + Z * 0.6, Z, 11.9, 0.35, 32, VIOLET);
    for i in -8..=8 {
        m.at(p, Quat::from_rotation_z(i as f32 * PI / 16.), |m| {
            let n = if i % 2 == 0 { 7. } else { 4. };
            m.frustum(Y * 7., 5.26 + n, 1.52, 0., 5, BONE);
            m.frustum(Y * 11.26, 4.22, 0.65, 0.08, 5, GOLD);
        });
    }
    m.orb(p + Z, v(8.42, 9.23, 5.31), 12, IVORY);
    m.rect(p + v(0., -5.67, 3.1), 9.8, 4.6, 5.1, BONE);
    m.frustum(p + v(0., -6.3, 5.92), 4.03, 1.53, 0., 5, BLACK);
    for s in [-1., 1.] {
        m.at(p + v(3.45 * s, -0.54, 5.36), Quat::from_rotation_z(s * 0.31), |m| {
            m.orb(Vec3::ZERO, v(3.31, 2.74, 1.81), 10, BLACK);
            m.orb(v(-s * 0.43, 0., 1.58), v(0.56, 1.29, 0.76), 7, VIOLET);
        });
        m.tube(p + v(7.3 * s, -2.8, 3.19), p + v(4.5 * s, -5.17, 4.), 1.49, 0.84, 5, BONE);
        for i in 0..3 {
            let x = s * (0.91 + i as f32 * 1.72);
            let top = p + v(x, -7., 5.3 - 0.12 * x.abs());
            m.tube(top, top - Y * (3.7 - 0.41 * i as f32), 0.94, 0.69, 5, IVORY);
            let rib = p + v(s * 9., -1.7 - 3.4 * i as f32, -1.11);
            let hinge = rib + v(5.3 * s, -4.44, 0.);
            tine(m, &[(rib, 1.2), (hinge, 0.69), (hinge - v(3.15 * s, 5., -1.), 0.)], BONE);
        }
    }
}

// The black sun and spiked coronet echo the King's silhouette at ground level.
fn crown(m: &mut Mesh, far: bool) {
    tower(m, 33., DARKSTONE, EMBER, far);
    m.frustum(Y * 22., 7.6, 8., 14.1, 16, IRON);
    for (height, r) in [(23., 9.5), (27., 12.65), (29., 14.63)] {
        m.cyl(Y * height, 1.03, r, 16, BRASS);
        m.cyl(Y * (height + 0.82), 0.34, r + 0.34, 16, EMBER);
    }
    for i in 0..16 {
        let s = if i % 2 == 0 { 1. } else { 0.51 };
        m.at(Vec3::ZERO, rotate_y(i as f32 * TAU / 16.), |m| {
            let a = v(0., 29.4, 13.);
            let b = a + v(0., 14.8 * s, 6.1 * s);
            m.tube(a, b, 2.9, 0., 5, BLACK);
            m.tube(a + Z * 2.08, b, 0.43, 0., 4, BRASS);
            m.orb(a + Z * 2.36, v(0.89, 1.57, 0.74), 6, EMBER);
            if !far {
                let start = v(0., 27.2, 12.79);
                let end = v(0., 19.4 - 4.11 * s, 12.79);
                m.tube(start, end, 0.084, 0.084, 6, BRASS);
                m.hoop(end, Z, 0.55, 0.19, 8, GOLD);
                m.frustum(end - Y * 0.37, -2.16, 0.33, 0., 5, IRON);
            }
        });
    }
    let p = Y * 49.5;
    m.orb(p, Vec3::splat(8.62), 20, 0x06050206);
    m.hoop(p, Z, 8.96, 0.6, 48, EMBER);
    m.hoop(p, Z, 11., 0.38, 32, GOLD);
    for i in 0..24 {
        m.at(p, Quat::from_rotation_z(i as f32 * TAU / 24.), |m| {
            let r = if i % 3 == 0 { 5.2 } else { 2.4 };
            m.frustum(Y * 10.5, r, 0.86, 0., 4, BRASS);
            m.orb(Y * 11. + Z * 0.56, Vec3::splat(0.39), 5, EMBER);
        });
    }
    rune(m, p + Z * 8.7, 4.69, EMBER);
}

pub fn effects(s: &mut Scene, prop: Prop, site: usize, occupied: bool, far: bool) {
    let t = s.cam.time;
    let mat = Mat4::from_scale_rotation_translation(prop.scale, rotate_y(prop.yaw), prop.pos);
    let point = |q| mat.transform_point3(q);
    let pulse = 0.71 + 0.19 * (t * 1.33).cos();
    let col = if occupied {
        match site {
            4 => v(1.75, 0.11, 0.014),
            8 => v(0.08, 1.21, 1.68),
            12 => v(2.6, 0.51, 0.043),
            16 => v(1.31, 0.038, 1.92),
            _ => v(2.29, 0.039, 0.01),
        }
    } else {
        v(0.1, 1., 0.83)
    };
    if site == 12 {
        let angle = if occupied { 0.24 * (t * 1.52).sin() } else { 0. };
        let hinge = v(0., 46., 7.);
        let swing = Quat::from_rotation_z(angle);
        s.moving.with(mat, |m| {
            m.at(hinge, swing, |m| {
                great_bell(m, occupied, far);
                let end = Quat::from_rotation_z(-angle * 1.9) * (-Y * 9.) - Y * 6.;
                m.tube(-Y * 5., end, 0.48, 0.48, 7, BLACK);
                m.orb(end, Vec3::splat(1.58), 9, if occupied { FIRE } else { SOUL });
            });
        });
        s.glow(point(hinge + swing * v(0., -13., 5.86)), 19., col * pulse);
        if occupied && !far {
            for side in [-1., 1.] {
                for i in 0..5 {
                    let dx = (i as f32 - 1.7) * 3.41;
                    let p = point(v((14.9 + dx) * side, 61.91 - i as f32 * 5.1, -0.64 * dx - 3.2));
                    s.glow(p, 10., col * 0.4);
                    for j in 0..8 {
                        let a = (t * 0.14 + j as f32 * 0.125 + dx).rem_euclid(1.);
                        let q = p + v(22. * a * a, 46. * a, a * 2.);
                        let c = v(0.054, 0.042, 0.06).lerp(v(1.2, 0.17, 0.012), (1. - a).powi(28));
                        s.sprite(q, vec2(4.8, 5.) * (1. + 1.4 * a), c.extend(0.65 * (1. - a)), 1.6, a, false);
                    }
                }
            }
        }
    } else if site == 4 || site == 16 {
        let (z, y) = if site == 4 { (13.5, 35.58) } else { (16.65, 36.45) };
        for side in [-1., 1.] {
            let q = point(v(3.12 * side, y, z));
            s.glow(q, 8.6, col * pulse);
            s.light(q, 14., col * 2.);
        }
    } else {
        let p = if site == 8 { v(0., 37., 16.) } else { v(0., 49.5, 9.) };
        s.glow(point(p), prop.scale.y * 27., col * pulse * 0.51);
        s.light(point(p), 27., col * 3.);
        if !far && occupied {
            for j in 0..47 {
                let v0 = j as f32 * 43.1;
                let a = v0 + t * (0.26 + 0.172 * v0.sin());
                let r = 11.8 + (v0 * 2.).cos() * 1.48;
                let q = point(p + v(a.sin() * r, a.cos() * r, v0.cos() * 2.4 - 1.2));
                s.sprite(q, vec2(0.071, 0.62), col.extend(0.81), 1.4, a, true);
            }
        }
    }
}

pub fn glass(site: usize) -> Paint {
    match site {
        4 => 0x13ffa03c,
        8 => BLUE,
        12 => AMBER,
        16 => VIOLET,
        _ => EMBER,
    }
}

/// Local origin is the middle of the portal threshold. The seals are
/// built into the masonry so that they remain visible under the gable.
pub fn portal(m: &mut Mesh, site: usize, far: bool) {
    let glow = glass(site);
    let raised = matches!(site, 8 | 16);
    let warm = matches!(site, 4 | 12);
    let w = if site == 12 { 3.74 } else { 2.42 };
    let h = if raised { 8.1 } else { 5.67 };
    let trim = match site {
        4 => OAK,
        8 => ICE,
        12 => BRASS,
        16 => BONE,
        _ => GOLD,
    };
    for d in [-1., 1.] {
        let at = |x, y, z| v(x * d, y, z);
        let panel = if site == 4 {
            TIMBER
        } else if site == 8 {
            0x0a244362
        } else {
            BLACK
        };
        m.rect(at(0.5 * w, h * 0.5, 0.041), w - 0.04, h, 0.11, panel);
        m.rect(at(w + 0.15, h * 0.5, 0.15), 0.56, h + 0.26, 0.43, trim);
        m.rect(at(w + 0.15, h * 0.5, 0.39), 0.21, h, 0.18, IRON);
        if raised {
            m.tri_n(v(0., h, 0.1), at(w, h, 0.1), v(0., h + 2.91, 0.1), Z, panel);
            m.beam(at(w + 0.15, h, 0.15), at(0., h + 2.91, 0.15), 0.47, 0.52, trim);
        }
        if !far {
            for j in 0..6 {
                let x = w * (j as f32 + 0.38) / 6.;
                m.rect(at(x, h * 0.48, 0.14), 0.085, h * 0.95, 0.092, if warm { BLACK } else { IRON });
            }
            for y in [h * 0.26, h * 0.73] {
                m.rect(at(w * 0.5, y, 0.23), w + 0.09, 0.19, 0.16, trim);
            }
            m.hoop(at(0.48, h * 0.4, 0.32), Z, 0.29, 0.077, 12, GOLD);
        }
        match site {
            4 => {
                let a = at(5.21, 4., 0.21);
                m.rect(at(4.27, 5., 0.17), 2.22, 10.7, 0.38, BARK);
                for j in 0..3 {
                    m.rect(at(3.49 + j as f32 * 0.72, 5.36, 0.37), 0.36, 6.36, 0.13, glow);
                }
                m.tube(at(5.51, -0.6, 0.3), a, 0.57, 0.43, 7, BONE);
                let b = at(3.26, 9.36, 0.7);
                let c = at(4.96, 12.04, 1.4);
                tine(m, &[(a, 0.48), (b, 0.49), (c, 0.33), (at(6.14, 15.03, 1.), 0.)], BONE);
                tine(m, &[(b, 0.36), (at(2.94, 11.37, 0.91), 0.25), (at(3.08, 14.28, 0.35), 0.)], IVORY);
                m.tube(c, at(8.5, 12.41, 0.64), 0.21, 0., 6, IVORY);
                m.tube(a + Y, at(6.4, 6.86, 0.44), 0.33, 0., 6, IVORY);
            }
            8 => {
                for j in 0..5 {
                    let x = 2.88 + 0.74 * j as f32;
                    let a = at(x - 0.41, -0.55, 0.21);
                    let b = at(x + 0.11, 6.41 - j as f32 * 0.74, 0.32);
                    let tip = at(x + 0.53, 13.8 - j as f32 * 1.37, 0.48);
                    m.tube(a, b, 0.59, 0.41, 5, ICE);
                    m.tube(b, tip, 0.5, 0., 5, FROST);
                    m.tube(a + Z * 0.52, b + Z * 0.44, 0.079, 0.125, 4, glow);
                    m.tube(b + Z * 0.41, tip, 0.145, 0., 4, glow);
                }
                m.tube(at(0., 4., 0.29), at(1.76, 6.55, 0.24), 0.072, 0.11, 4, glow);
                m.tube(at(0., 9.24, 0.29), at(1.76, 6.55, 0.24), 0.082, 0.11, 4, glow);
            }
            12 => {
                m.rect(at(4.79, 4.7, 0.1), 1.45, 10., 0.78, IRON);
                for k in 0..8 {
                    let y = k as f32 * 1.06 + 1.;
                    m.rect(at(4.79, y, 0.15), 1.67, 0.36, 0.88, BRASS);
                    m.rect(at(4.79, y, 0.61), 0.96, 0.15, 0.13, glow);
                }
                m.rect(at(1.99, 7.7, 0.162), 3.98, 3.31, 0.27, BLACK);
                for k in 0..5 {
                    let x = 0.38 + k as f32 * 0.763;
                    m.rect(at(x, 7.7, 0.34), 0.43, 2.6, 0.21, glow);
                }
                for x in [0.65, 1.94, 3.21] {
                    m.rect(at(x, 2.76, 0.22), 0.36, 3.47, 0.106, DARKSTONE);
                }
                m.beam(at(3.64, 5.86, 0.51), at(-3.64, 0.42, 0.51), 0.28, 0.31, BRASS);
            }
            16 => {
                for j in 0..3 {
                    let x = 3.45 + j as f32 * 0.96;
                    let h = 12.35 - j as f32 * 1.59;
                    let p = at(x, -0.45, 0.27);
                    m.cyl(p, h, 0.46, 8, STEEL);
                    m.rect(at(x, 4.3, 0.71), 0.33, h * 0.57, 0.09, glow);
                    for y in [1., 2., 6.86, h - 1.] {
                        m.cyl(p + Y * y, 0.41, 0.49, 8, IRON);
                    }
                    m.frustum(p + Y * h, 1.61, 0.54, 0., 8, IVORY);
                }
                for j in 0..5 {
                    let p = at(2.92, 3. + j as f32 * 1.1, 0.86);
                    let q = p + v(-d * 1.44, -0.31, 0.33);
                    tine(m, &[(p, 0.33), (q, 0.219), (q + v(-d * 0.88, 0.51, 0.19), 0.)], IVORY);
                }
            }
            _ => {
                let bottom = at(4.24, 1.32, 0.22);
                m.rect(at(4.24, 5.91, 0.18), 2.58, 8.53, 0.26, WINE);
                m.frustum(bottom + Y * 0.65, -1.79, 1.35, 0., 4, RED);
                m.rect(at(4.24, 10.33, 0.31), 3.17, 0.29, 0.37, GOLD);
                rune(m, at(4.24, 6.68, 0.37), 1.43, GOLD);
                m.tube(at(2.94, 0., 0.45), at(2.94, 11.63, 0.37), 0.22, 0., 5, glow);
                for i in 0..4 {
                    let p = at(1.21 + i as f32 * 0.36, 4.84, 0.46);
                    m.tube(p, p + v(d * 0.29, 2.59, 0.), 0.157, 0., 4, GOLD);
                }
            }
        }
    }
    let p = v(
        0.,
        if raised {
            12.51
        } else if site == 12 {
            11.82
        } else {
            9.1
        },
        0.33,
    );
    let r = if raised {
        1.92
    } else if site == CITADEL {
        3.03
    } else {
        2.58
    };
    m.tube(p - Z * 0.29, p, r, r, 16, if site == CITADEL { BLACK } else { glow });
    m.hoop(p, Z, r, 0.36, 16, trim);
    if !far {
        m.hoop(p + Z * 0.23, Z, r * 0.91, 0.13, 16, BLACK);
    }
    if site != 12 {
        rune(m, p + Z * 0.31, r * 0.88, if site == CITADEL { glow } else { BLACK });
    } else {
        m.tube(p, p + Z * 0.48, 0.97, 0.84, 10, IRON);
        for n in 0..8 {
            m.at(p, Quat::from_rotation_z(n as f32 * TAU / 8.), |m| {
                m.rect(v(0., r * 0.69, 0.34), 0.61, r * 0.98, 0.49, BLACK)
            });
        }
    }
}
