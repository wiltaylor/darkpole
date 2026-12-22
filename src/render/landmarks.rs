//! Regional silhouettes, with cover at street level and tall profiles visible
//! across the ice. All coordinates are local to the foundation.
use super::{figures, mesh::*, models::rune};
use crate::{
    math::*,
    world::Model::{self, *},
};
use glam::{Quat, Vec3, vec3 as v};
use std::f32::consts::{PI, TAU};
const X: Vec3 = Vec3::X;
const Y: Vec3 = Vec3::Y;
const Z: Vec3 = Vec3::Z;
const ZERO: Vec3 = Vec3::ZERO;
const RUST: Paint = 0x045c3726;
const TAR: Paint = 0x022a2223;

pub fn build(m: &mut Mesh, kind: Model, far: bool) {
    match kind {
        Longship | Wreck => ship(m, kind == Wreck, far),
        Woodpile => woodpile(m, far),
        Tannery => tannery(m, far),
        Kiln => kiln(m, far),
        Chimes => chimes(m, far),
        Ossuary => ossuary(m, far),
        _ => unreachable!(),
    }
}

fn ship(m: &mut Mesh, wreck: bool, far: bool) {
    let mut rng = Rng::new(1888);
    let boards = if far { 3 } else { 8 };
    // Curved lapstrake hull, line of shields, and rails rimed with snow.
    let hull = |side: f32, t: f32, row: f32| {
        v(
            t * 9.1,
            1.43 * t * t * t * t - 0.99 + row * 3.67,
            side * (1. - t.abs().powf(2.64)) * (1.18 + row * 1.18),
        )
    };
    for s in [-1., 1.] {
        for j in -8..8 {
            let t = j as f32 / 8.;
            let u = (j + 1) as f32 / 8.;
            for r in 0..boards {
                let a = r as f32 / boards as f32;
                let b = (r + 1) as f32 / boards as f32;
                let color = if r % 3 == 0 { TAR } else { TIMBER };
                m.quad([hull(s, t, a), hull(s, t, b), hull(s, u, b), hull(s, u, a)], color);
                if !far {
                    m.beam(hull(s, t, b), hull(s, u, b), 0.087, 0.107, PLANK);
                }
            }
            let a = hull(s, t, 1.);
            let b = hull(s, u, 1.);
            m.beam(a, b, 0.26, 0.25, TAR);
            m.beam(a + Y * 0.175, b + Y * 0.175, 0.093, 0.21, SNOW);
            if j % 2 == 0 {
                m.beam(hull(s, t, 0.), a, 0.18, 0.19, BARK);
            }
            if (-5..=5).contains(&j) && (!wreck || j % 3 != 2) {
                let p = a - Y * 0.56 + Z * s * 0.129;
                m.tube(
                    p,
                    p + Z * s * 0.139,
                    0.556,
                    0.543,
                    if far { 7 } else { 12 },
                    if j % 2 == 0 { RED } else { CLOTH },
                );
                if !far {
                    m.hoop(p + Z * s * 0.149, Z, 0.532, 0.06, 12, BRASS);
                    m.orb(p + Z * s * 0.173, v(0.186, 0.186, 0.11), 8, STEEL);
                    for k in 0..4 {
                        let a = k as f32 * PI * 0.5 + 0.37;
                        let d = v(a.cos(), a.sin(), 0.);
                        m.beam(
                            p + d * 0.184 + Z * s * 0.132,
                            p + d * 0.49 + Z * s * 0.132,
                            0.052,
                            0.056,
                            BRASS,
                        );
                    }
                }
            }
            if !far {
                for _ in 0..2 {
                    let p = a.lerp(b, rng.unit());
                    m.frustum(p, -rng.range(0.31, 1.32), 0.073, 0., 5, FROST);
                }
            }
            if s > 0. {
                m.quad_n([a, b, hull(-1., u, 1.), hull(-1., t, 1.)], Y, FROST);
            }
        }
        let prow = X * s * 8.99 + Y * 3.53;
        let top = prow + v(s * 0.68, 1.92, 0.);
        let jaw = top + v(-s * 1.26, 0.71, 0.);
        m.tube(prow - Y * 1.91, top, 0.52, 0.29, 6, PLANK);
        m.tube(top, jaw, 0.34, 0.249, 7, PLANK);
        m.tube(jaw, jaw - v(0.59 * s, 0.59, 0.), 0.35, 0.15, 7, BONE);
        m.tube(jaw, jaw + v(0.8 * s, 0.6, 0.), 0.16, 0., 5, BRASS);
        m.orb(jaw, v(0.177, 0.118, 0.35), 7, SOUL);
        for i in 0..3 {
            let pos = top.lerp(jaw, i as f32 / 3.);
            m.tube(pos, pos + v(s * 0.46, 0.96, 0.), 0.16, 0., 5, BLACK);
        }
    }
    let base = Y * 2.56;
    m.at(base, Quat::from_rotation_z(if wreck { 0.84 } else { -0.066 }), |m| {
        let top = Y * 12.07;
        m.tube(ZERO, top, 0.299, 0.143, 10, BARK);
        m.frustum(top, 0.89, 0.155, 0., 6, GOLD);
        for s in [-1., 1.] {
            m.beam(Y * 10., Y * 10. + X * s * 6.32, 0.225, 0.217, TIMBER);
            m.tube(top - Y * 0.6, Y * 10. + X * s * 4.88, 0.038, 0.034, 4, BARK);
        }
        if wreck {
            m.tube(Y * 4.2, Y * 7.1 + X * 1.78, 0.17, 0., 4, BARK);
        }
        let sail = |x: f32, t: f32| {
            v(x, 9.94 - t * (6.91 - 0.53 * (x * 0.47).cos()), 0.22 + (PI * t).sin() * (1.34 - 0.022 * x * x))
        };
        for i in 0..14 {
            let left = i as f32 * 0.8 - 5.6;
            let right = left + 0.8;
            let torn = rng.unit() < if wreck { 0.88 } else { 0.16 };
            let end = if torn { rng.range(0.19, 0.79) } else { 1. };
            let c = if i % 2 == 0 { WINE } else { 0x06716452 };
            for j in 0..6 {
                let a = j as f32 * end / 6.;
                let b = (j + 1) as f32 * end / 6.;
                m.quad([sail(left, a), sail(right, a), sail(right, b), sail(left, b)], c);
            }
            m.tri(sail(left, end), sail(right, end), sail(left + 0.25, end + rng.range(0.04, 0.23)), c);
        }
        if !wreck {
            let center = v(0., 6.75, 1.61);
            m.hoop(center, Z, 1.986, 0.185, 18, LINEN);
            rune(m, center + Z * 0.06, 1.81, LINEN);
        }
        m.tri(top, top - Y * 0.91, top + X * 3.4 - Y * 0.39, RED);
    });
    let top = base + Quat::from_rotation_z(if wreck { 0.84 } else { -0.066 }) * Y * 10.;
    for s in [-1., 1.] {
        m.tube(hull(s, s * 0.81, 1.), top, 0.038, 0.038, 5, LEATHER);
        for sign in [-1., 1.] {
            let a = hull(s, sign * 0.49, 1.);
            let b = top + X * 2.46 * sign;
            m.tube(a, b, 0.041, 0.03, 5, LEATHER);
        }
    }
}

fn woodpile(m: &mut Mesh, far: bool) {
    let mut rng = Rng::new(94);
    for j in 0..4 {
        for i in 0..5 - j {
            let base = v(0., 0.177 + 0.451 * j as f32, (i as f32 + (j as f32 - 4.) * 0.5) * 0.521);
            let width = rng.range(2.7, 3.49);
            m.tube(base - X * width, base + X * width, 0.274, 0.257, if far { 6 } else { 10 }, BARK);
            for s in [-1., 1.] {
                let p = base + X * s * width;
                m.tube(p, p + X * s * 0.011, 0.234, 0.231, 9, OAK);
                if !far {
                    m.hoop(p + X * s * 0.018, X, 0.144, 0.017, 8, PLANK);
                }
            }
            if j == 3 {
                m.beam(base - X * width + Y * 0.28, base + X * width + Y * 0.28, 0.41, 0.161, SNOW);
            }
        }
    }
    for s in [-1., 1.] {
        for i in [-1., 1.] {
            m.rect(v(2.11 * s, 0.67, i * 1.39), 0.24, 1.91, 0.22, TIMBER);
        }
        m.hoop(v(2.11 * s, 0.62, 0.), X, 1.335, 0.059, 6, LEATHER);
    }
}

fn tannery(m: &mut Mesh, far: bool) {
    for s in [-1., 1.] {
        m.cyl(v(2.46 * s, -0.42, 0.), 4.5, 0.146, 7, BARK);
        m.rect(v(2.46 * s, 0.15, 0.), 0.53, 0.3, 1.2, TIMBER);
        m.beam(v(2.46 * s, 1., 0.), v(2.46 * s, 0., 0.74 * s), 0.177, 0.16, BARK);
        for z in [-1., 1.] {
            let a = v(2.46 * s, 2.87, 0.);
            m.tube(a, a + v(0.64 * s, 1.23, z * 0.43), 0.11, 0., 7, BONE);
        }
    }
    m.rect(Y * 3.25, 5.91, 0.27, 0.31, PLANK);
    m.rect(Y * 3.445, 5.89, 0.136, 0.293, SNOW);
    for j in -1..=1 {
        let pos = X * 1.466 * j as f32;
        let center = pos + Y * 1.846;
        let pigment = if j == 0 { 0x0c655442 } else { 0x0c472c26 };
        m.orb(center, v(0.52, 0.94, 0.13), 8, pigment);
        for s in [-1., 1.] {
            for sign in [-1., 1.] {
                let q = center + v(s * 0.645, sign * 1.06, 0.);
                m.tube(center, q, 0.324, 0.109, 6, pigment);
                m.tube(q, q + Y * 0.386, 0.021, 0.019, 4, LEATHER);
            }
        }
        if !far {
            for i in -3..=3 {
                let p = center + v(i as f32 * 0.115, -0.58, 0.);
                m.frustum(p, -0.37 - (i % 2) as f32 * 0.18, 0.111, 0., 5, pigment);
            }
        }
    }
    figures::horns(m, Y * 3.68, 1.42, BONE, far);
    m.orb(Y * 3.66, v(0.343, 0.34, 0.42), 7, BONE);
}

fn kiln(m: &mut Mesh, far: bool) {
    m.rect(Y * 0.5, 5.54, 2.14, 4.6, BRICK);
    m.frustum(Y * 0.84, 4.33, 2.35, 1.91, 8, IRON);
    m.frustum(Y * 5.17, 1.3, 1.91, 0.91, 8, BRICK);
    m.frustum(Y * 6.47, 2.81, 0.91, 0.76, 8, BLACK);
    for i in 0..5 {
        m.cyl(Y * (5.82 + i as f32 * 0.74), 0.25, 1.57 - i as f32 * 0.162, 8, RUST);
    }
    m.cyl(Y * 9.11, 0.26, 0.86, 8, FIRE);
    for s in [-1., 1.] {
        let a = X * s * 2.16 + Y * 0.86;
        let b = a + Y * 4.64;
        let c = Y * 7.7 + X * s;
        m.tube(a, b, 0.31, 0.31, 8, RUST);
        m.tube(b, c, 0.33, 0.33, 8, RUST);
        m.tube(c, Y * 7.7, 0.33, 0.33, 8, RUST);
        for j in 0..5 {
            let p = a.lerp(b, j as f32 / 4.);
            m.cyl(p, 0.142, 0.406, 8, BLACK);
        }
        m.at(ZERO, rotate_y(if s > 0. { 0. } else { PI }), |m| {
            let p = v(0., 2.35, 2.28);
            m.tube(p - Z * 0.36, p, 1.683, 1.68, 12, BLACK);
            m.hoop(p, Z, 1.36, 0.24, 14, RUST);
            m.tube(p, p + Z * 0.079, 1.16, 1.16, 12, FIRE);
            for i in -3..=3 {
                let x = i as f32 * 0.335;
                m.rect(p + v(x, 0., 0.141), 0.146, (1.79 - x * x).sqrt() * 2., 0.12, IRON);
            }
            if !far {
                for j in 0..12 {
                    let a = j as f32 * TAU / 12.;
                    m.orb(p + v(a.sin() * 1.36, a.cos() * 1.36, 0.173), Vec3::splat(0.106), 6, BLACK);
                }
            }
        });
    }
}

fn chimes(m: &mut Mesh, far: bool) {
    for s in [-1., 1.] {
        let p = X * s * 2.16;
        m.rect(p + Y * 3.1, 0.44, 7.52, 0.62, BLACK);
        m.rect(p + Y * 1.04, 0.92, 1.94, 1.18, DARKSTONE);
        m.frustum(p + Y * 6.71, 1.72, 0.41, 0., 5, BRASS);
        m.beam(p + Y * 4.78, Y * 6.14, 0.37, 0.42, TIMBER);
        m.rect(p + Y * 2.01, 1.21, 0.12, 1.3, FROST);
    }
    m.rect(Y * 6.34, 5.99, 0.53, 0.62, TIMBER);
    m.rect(Y * 6.68, 6.07, 0.21, 0.73, FROST);
    for j in -1..=1 {
        let size = if j == 0 { 1. } else { 0.67 };
        let p = X * j as f32 * 1.267 + Y * if j == 0 { 3.35 } else { 2.14 };
        m.beam(p, p + Y * (6.24 - p.y), 0.067, 0.067, IRON);
        m.frustum(p, 1.11 * size, 0.748 * size, 0.451 * size, 10, BRASS);
        m.frustum(p + Y * 1.11 * size, 0.527 * size, 0.451 * size, 0.176 * size, 10, BRASS);
        m.cyl(p, 0.136, 0.84 * size, 10, GOLD);
        m.orb(p - Y * 0.14 * size, Vec3::splat(0.28 * size), 7, BLACK);
        if !far {
            for s in [-1., 1.] {
                rune(m, p + v(0., 0.588, 0.66 * s) * size, 0.337 * size, IRON);
            }
        }
    }
}

fn ossuary(m: &mut Mesh, far: bool) {
    m.rect(Y * 0.55, 3.5, 1.5, 3.16, DARKSTONE);
    m.rect(Y * 1.37, 3.81, 0.29, 3.52, GRANITE);
    m.frustum(Y * 1.45, 5.84, 1.78, 1.33, 4, BLACK);
    m.frustum(Y * 7.24, 3.44, 1.53, 0., 4, STONE);
    m.cyl(Y * 7.14, 0.17, 1.72, 4, BRASS);
    m.cyl(Y * 7.31, 0.18, 1.69, 4, SNOW);
    for j in 0..4 {
        m.at(ZERO, rotate_y((j as f32 + 0.5) * PI * 0.5), |m| {
            m.rect(v(0., 4.27, 1.07), 1.81, 5.59, 0.44, DARKSTONE);
            m.rect(v(0., 4.27, 1.295), 1.45, 5.59, 0.036, BLACK);
            for i in 0..5 {
                let p = v(0., 2.11 + i as f32 * 1.043, 1.261);
                let c = if i % 2 == 0 { BONE } else { 0x07766c60 };
                m.orb(p, v(0.477, 0.457, 0.446), if far { 5 } else { 10 }, c);
                m.rect(p - Y * 0.28 + Z * 0.179, 0.526, 0.44, 0.38, c);
                for side in [-1., 1.] {
                    let eye = p + v(0.21 * side, 0.048, 0.337);
                    m.orb(eye, v(0.177, 0.153, 0.092), 6, BLACK);
                    if i == 4 {
                        m.orb(eye + Z * 0.091, Vec3::splat(0.048), 5, ARCANE);
                    }
                }
                if !far {
                    m.beam(p - Y * 0.51 - X * 0.81, p - Y * 0.51 + X * 0.81, 0.081, 0.241, BRASS);
                }
            }
        });
    }
}
