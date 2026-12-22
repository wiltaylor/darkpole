//! Furnishings for the two-sided halls. All art is built in local metres.
use super::{mesh::*, models::rune};
use glam::{Vec3, vec3 as v};
use std::f32::consts::{FRAC_PI_2, PI};
const X: Vec3 = Vec3::X;
const Y: Vec3 = Vec3::Y;
const Z: Vec3 = Vec3::Z;

pub fn envelope(m: &mut Mesh, p: Vec3, angle: f32) {
    m.at(p, rotate_y(angle), |m| {
        m.rect(Vec3::ZERO, 0.39, 0.014, 0.242, LINEN);
        for s in [-1., 1.] {
            m.beam(v(0.186 * s, 0.009, -0.115), v(0., 0.009, 0.042), 0.006, 0.006, TIMBER);
        }
        m.cyl(v(0., 0.011, 0.04), 0.016, 0.039, 7, RED);
        m.cyl(v(0., 0.027, 0.04), 0.005, 0.021, 6, BRASS);
    });
}
fn candle(m: &mut Mesh, p: Vec3, h: f32) {
    m.cyl(p, 0.052, 0.121, 8, BRASS);
    m.cyl(p + Y * 0.05, h, 0.066, 8, BONE);
    m.frustum(p + Y * (h + 0.05), 0.137, 0.044, 0., 6, WINDOW);
}
pub fn furnish(m: &mut Mesh) {
    m.rect(Y * 0.079, 3.47, 0.018, 8.54, WINE);
    for side in [-1., 1.] {
        m.rect(v(side * 1.63, 0.096, 0.), 0.048, 0.009, 8.49, BRASS);
        for j in 0..7 {
            let p = v(side * 1.38, 0.097, j as f32 * 1.18 - 3.52);
            for z in [-1., 1.] {
                m.beam(p - X * 0.133, p + Z * z * 0.32, 0.022, 0.022, LINEN);
                m.beam(p + X * 0.133, p + Z * z * 0.32, 0.022, 0.022, LINEN);
            }
        }
        // A beaten brass hearth rune and tattered wool wall hanging.
        let at = v(side * 4.18, 2.93, 0.);
        m.at(at, rotate_y(side * FRAC_PI_2), |m| {
            m.rect(Vec3::ZERO, 1.81, 2.68, 0.08, WINE);
            m.rect(Y * 1.36, 2.12, 0.13, 0.11, BRASS);
            for i in [-1., 1.] {
                m.rect(X * i * 0.79, 0.051, 2.62, 0.103, GOLD);
            }
            m.tri(v(-0.9, -1.33, 0.), v(0., -1.98, 0.), v(0.9, -1.33, 0.), WINE);
            rune(m, Z * 0.083, 0.69, BRASS);
        });
        // Book ledges and boxes line the chest wall.
        let x = X * 3.76 + Z * side * 2.48;
        for y in [0.1, 0.76, 1.41] {
            m.rect(x + Y * y, 1.25, 0.122, 1.81, TIMBER);
        }
        for z in [-0.87, 0.87] {
            m.rect(x + Y * 0.786 + Z * z, 1.27, 1.44, 0.102, OAK);
        }
        for j in 0..9 {
            let book = x - X * 0.42 + Z * (j as f32 * 0.169 - 0.68);
            let h = [0.49, 0.37, 0.32, 0.48, 0.44][j % 5];
            let color = [WINE, LEATHER, GREEN, TIMBER, BLUE_CLOTH][j % 5];
            m.rect(book + Y * (0.83 + h * 0.5), 0.345, h, 0.155, color);
            for y in [0.89, 0.76 + h] {
                m.rect(book + Y * y, 0.356, 0.024, 0.16, BRASS);
            }
        }
        for z in [-0.4, 0.4] {
            m.rect(x + Y * 0.39 + Z * z, 1.04, 0.49, 0.74, PLANK);
            m.rect(x + Y * 0.51 + Z * z, 1.09, 0.089, 0.75, IRON);
        }
        for k in 0..4 {
            let p = x + Z * (k as f32 * 0.21 - 0.41) + Y * 1.49 - X * 0.24;
            candle(m, p, [0.24, 0.41, 0.33, 0.19][k]);
        }
    }
    // A desk still set for the midnight post.
    let desk = v(-3.78, 0., 1.72);
    m.rect(desk + Y, 1.18, 0.136, 3.42, PLANK);
    for side in [-1., 1.] {
        m.rect(desk + Y * 0.56 + Z * 1.57 * side, 1.08, 1., 0.185, TIMBER);
        m.rect(desk + Y * 0.52 + Z * 1.57 * side, 1.15, 0.14, 0.204, BRASS);
        m.rect(desk + Y * 0.786 + X * side * 0.49, 0.175, 0.27, 3.35, TIMBER);
        candle(m, desk + v(-0.24, 1.07, side * 1.24), 0.39);
        candle(m, desk + v(-0.28, 1.07, side * 1.), 0.26);
    }
    for j in 0..6 {
        let center = desk + v(0.03, 1.08 + 0.019 * j as f32, 0.82 + j as f32 * 0.071);
        envelope(m, center, j as f32 * 1.4);
    }
    m.at(desk + v(0.1, 1.08, 0.), rotate_y(-0.23), |m| {
        m.rect(Vec3::ZERO, 0.61, 0.014, 0.83, LINEN);
        for i in 0..10 {
            m.rect(
                v(0.21 - 0.048 * i as f32, 0.008, 0.),
                0.009,
                0.004,
                if i == 9 { 0.37 } else { 0.66 },
                LEATHER,
            );
        }
    });
    let ink = desk + v(-0.14, 1.07, -0.673);
    m.frustum(ink, 0.214, 0.13, 0.079, 8, BLACK);
    m.cyl(ink + Y * 0.194, 0.04, 0.084, 8, BRASS);
    m.beam(ink + Y * 0.2, ink + v(0.14, 0.74, -0.11), 0.026, 0.023, LINEN);
    m.tri(ink + Y * 0.34, ink + v(0.14, 0.74, -0.11), ink + v(0.06, 0.61, -0.196), BONE);
    // Empty cot with a rolled blanket and iron foot rail.
    let bed = v(-3.66, 0., -2.12);
    m.rect(bed + Y * 0.31, 1.54, 0.36, 2.81, PLANK);
    m.rect(bed + Y * 0.58, 1.48, 0.21, 2.66, LINEN);
    m.rect(bed + v(0., 0.65, 0.36), 1.52, 0.184, 1.92, BLUE_CLOTH);
    for j in 0..4 {
        m.rect(bed + v(0., 0.68, -0.52 + 0.12 * j as f32), 1.55, 0.147, 0.054, GREEN);
    }
    m.tube(bed + v(-0.62, 0.78, -1.), bed + v(0.62, 0.78, -1.), 0.179, 0.179, 9, BONE);
    for s in [-1., 1.] {
        m.rect(bed + Z * s * 1.36 + Y * 0.47, 1.57, 0.84, 0.144, TIMBER);
        m.at(bed + Z * s * 1.45 + Y * 0.57, rotate_y(if s < 0. { PI } else { 0. }), |m| {
            rune(m, Vec3::ZERO, 0.28, IRON)
        });
    }
}
const BLUE_CLOTH: Paint = 0x06203841;
