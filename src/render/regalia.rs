//! Distinct silhouettes and equipment for the five lords of the dead.
//! Head, chest and hand pieces are built in the corresponding bone's space.
use super::{figures::Pose, mesh::*, models::rune};
use crate::game::Kind::*;
use glam::{Quat, Vec3, vec3 as v};
use std::f32::consts::{PI, TAU};
const X: Vec3 = Vec3::X;
const Y: Vec3 = Vec3::Y;
const Z: Vec3 = Vec3::Z;
const BURNISHED: Paint = 0x04bd7248;
const SOOT: Paint = 0x03232329;
const RIME: Paint = 0x0a77bfdc;
const GILT: Paint = 0x04dbc27c;
const COLD: Paint = 0x1081d8ff;

fn death_mask(m: &mut Mesh, p: Vec3, size: f32) {
    m.orb(p, v(0.081, 0.076, 0.062) * size, 7, BONE);
    m.rect(p - Y * 0.051 * size, 0.098 * size, 0.068 * size, 0.096 * size, BONE);
    for s in [-1., 1.] {
        m.orb(p + v(0.034 * s, 0., -0.054) * size, Vec3::splat(0.026 * size), 5, SOOT);
    }
    m.tri(
        p + v(0.01, -0.048, -0.057) * size,
        p - v(0.01, 0.048, 0.057) * size,
        p - v(0., 0.022, 0.071) * size,
        SOOT,
    );
}
pub fn head(m: &mut Mesh, p: &Pose) {
    match p.kind {
        Huntsman => {
            // Hollow deer mask with an elongated nasal bone.
            m.tube(v(0., 0.144, -0.084), v(0., 0.036, -0.164), 0.152, 0.059, 6, BONE);
            m.tube(v(0., 0.047, -0.166), v(0., -0.192, -0.256), 0.061, 0.053, 6, BONE);
            for s in [-1., 1.] {
                let a = v(s * 0.148, 0.094, -0.128);
                m.beam(a, v(s * 0.024, 0.037, -0.184), 0.071, 0.057, BONE);
                m.tube(a, v(s * 0.162, -0.057, -0.131), 0.047, 0.026, 5, BONE);
                m.tube(v(s * 0.156, -0.05, -0.137), v(s * 0.044, -0.192, -0.248), 0.035, 0.027, 6, BONE);
                m.orb(v(s * 0.029, -0.187, -0.289), v(0.017, 0.033, 0.019), 6, SOOT);
                m.beam(a, v(s * 0.241, 0.29, 0.123), 0.092, 0.089, BONE);
            }
        }
        Matron => {
            let p = v(0., 0.127, -0.173);
            for j in -4..=4 {
                let t = j as f32 / 4.;
                let a = p + v(t * 0.151, -t.abs() * 0.034, t * t * 0.084);
                let b =
                    a + v(t * 0.156, 0.214 + (1. - t.abs()) * 0.13 + if j % 2 == 0 { 0.082 } else { 0. }, 0.02);
                m.tube(a, b, 0.052, 0., 4, if j % 2 == 0 { RIME } else { FROST });
                m.orb(a - Z * 0.024, Vec3::splat(0.021), 5, COLD);
            }
            for s in [-1., 1.] {
                m.tube(v(s * 0.103, -0.043, -0.138), v(s * 0.141, -0.261, -0.188), 0.031, 0., 5, RIME);
            }
        }
        Founder => {
            // Plate helmet, glowing slit visor and riveted furnace grille.
            m.rect(v(0., 0.081, -0.146), 0.394, 0.115, 0.124, SOOT);
            m.rect(v(0., -0.106, -0.156), 0.331, 0.164, 0.105, IRON);
            m.rect(v(0., 0., -0.153), 0.316, 0.036, 0.084, FIRE);
            for j in -3..=3 {
                let x = j as f32 * 0.042;
                m.rect(v(x, -0.106, -0.211), 0.018, 0.093, 0.013, if j % 2 == 0 { FIRE } else { BLACK });
                m.orb(v(x, 0.089, -0.211), Vec3::splat(0.012), 6, BRASS);
            }
            for s in [-1., 1.] {
                let a = v(s * 0.178, 0., -0.013);
                m.cyl(a - Y * 0.125, 0.241, 0.049, 7, BURNISHED);
                m.tube(a, v(s * 0.286, -0.134, 0.097), 0.046, 0.03, 6, IRON);
            }
        }
        Bishop => {
            let center = Y * 0.087 + Z * 0.322;
            m.hoop(center, Z, 0.463, 0.037, 32, GILT);
            m.hoop(center, Z, 0.385, 0.019, 28, BRASS);
            for j in 0..19 {
                let a = j as f32 * TAU / 19.;
                let dir = v(a.cos(), a.sin(), 0.);
                let n = center + dir * 0.465;
                m.tube(n, n + dir * (if j % 3 == 0 { 0.211 } else { 0.115 }), 0.037, 0., 5, BRASS);
                if !p.far {
                    m.orb(n - Z * 0.029, Vec3::splat(0.021), 5, ARCANE);
                }
            }
            for s in [-1., 1.] {
                let left = v(s * 0.164, 0.13, -0.154);
                let right = v(0., 0.74, 0.);
                m.tri(left, right, v(-s * 0.164, 0.13, -0.154), WINE);
                m.beam(left, right, 0.045, 0.039, GILT);
            }
            rune(m, v(0., 0.319, -0.143), 0.121, GILT);
        }
        _ => (),
    }
}

pub fn mantle(m: &mut Mesh, p: &Pose) {
    let motion = p.time;
    for s in [-1., 1.] {
        match p.kind {
            Huntsman => {
                for i in 0..5 {
                    let a = v(s * (0.137 + i as f32 * 0.063), 0.51, -0.159 + i as f32 * 0.036);
                    m.tube(a, a + v(0.21 * s, -0.37 + 0.071 * (i % 3) as f32, 0.069), 0.128, 0., 5, 0x06625344);
                }
                for j in 0..3 {
                    let a = v(s * (0.11 + 0.066 * j as f32), 0.35, 0.26);
                    let tip = a + v(s * 0.2, 0.72 + 0.069 * j as f32, 0.13);
                    m.tube(a, tip, 0.012, 0.009, 5, OAK);
                    m.tube(tip - Y * 0.143, tip, 0.047, 0.01, 4, WINE);
                }
                if !p.far {
                    death_mask(m, v(0.297 * s, 0.51, -0.19), 1.21);
                }
            }
            Matron => {
                for i in 0..7 {
                    let t = i as f32 / 6.;
                    let a = v(s * (0.157 + 0.166 * t), 0.421, 0.222 - t * 0.231);
                    let b = a + v(s * (0.222 + t * 0.367), 0.841 - t * 0.61, 0.162);
                    m.tube(a, b, 0.123, 0., 4, if i % 2 == 0 { RIME } else { ICE });
                    m.tube(a, b.lerp(a, 0.26), 0.032, 0., 4, COLD);
                    m.tube(a, a + v(0.194 * s, -0.591 + t * 0.242, 0.145), 0.077, 0., 5, FROST);
                }
                for j in 0..4 {
                    let d = v(s * (0.08 + 0.068 * j as f32), 0.06, -0.232 + 0.021 * j as f32);
                    m.tube(d, d + v(0.133 * s, -0.695 + (j % 2) as f32 * 0.29, -0.122), 0.064, 0., 4, RIME);
                }
            }
            Founder => {
                let base = v(0.372 * s, 0.26, 0.229);
                let top = base + v(0.147 * s, 0.974, 0.182);
                m.tube(base, top, 0.144, 0.102, 8, SOOT);
                for j in 0..4 {
                    let height = 0.48 + j as f32 * 0.152;
                    let pos = base.lerp(top, height);
                    m.tube(pos, pos + Y * 0.043, 0.139, 0.137, 8, if j == 3 { FIRE } else { BURNISHED });
                }
                m.tube(top, top + Y * 0.041, 0.134, 0.134, 8, IRON);
                m.frustum(top + Y * 0.042, 0.19 + 0.053 * (motion * 17. + s).cos(), 0.071, 0., 6, FIRE);
                m.orb(v(0.385 * s, 0.493, -0.045), v(0.219, 0.165, 0.233), 8, SOOT);
                for j in 0..5 {
                    let x = (j as f32 - 2.) * 0.05;
                    m.rect(v((0.385 + x) * s, 0.5, -0.272 + x * x * 1.71), 0.026, 0.104, 0.029, BURNISHED);
                }
                m.beam(v(0.332 * s, 0.17, -0.093), v(0.182 * s, 0.42, -0.201), 0.156, 0.17, IRON);
            }
            Bishop => {
                let joint = v(0.29 * s, 0.51, -0.038);
                for j in 0..5 {
                    let h = j as f32 * 0.102;
                    let tip = joint + v(s * (0.39 - h * 0.54), h, -0.071);
                    m.tube(joint, tip, 0.055, 0.017, 5, BONE);
                }
                death_mask(m, joint - Z * 0.089, 1.47);
                for j in 0..7 {
                    let p = v(0.148 * s, 0.489 - j as f32 * 0.189, -0.214 - (j as f32 * 0.007));
                    m.rect(p, 0.108, 0.203, 0.028, 0x06382136);
                    m.rect(p + X * s * 0.055, 0.012, 0.199, 0.022, GILT);
                    m.hoop(p - Z * 0.016, Z, 0.035, 0.012, 4, BRASS);
                }
            }
            Santa => {
                for j in 0..4 {
                    let x = 0.163 + j as f32 * 0.059;
                    let a = v(x * s, 0.048, -0.281 + x * x * 0.86);
                    let b = a - Y * (0.158 + 0.031 * (motion * 2.5 + j as f32).sin());
                    m.tube(a, b, 0.012, 0.01, 4, BRASS);
                    if j % 2 == 0 {
                        death_mask(m, b, 0.59);
                    } else {
                        m.frustum(b - Y * 0.062, 0.077, 0.054, 0.027, 6, GOLD);
                        m.orb(b - Y * 0.064, Vec3::splat(0.021), 6, EVIL);
                    }
                }
            }
            _ => (),
        }
    }
    if p.kind == Founder {
        let p = v(0., 0.334, -0.291);
        m.hoop(p, Z, 0.193, 0.041, 14, BURNISHED);
        m.orb(p, v(0.178, 0.177, 0.073), 8, FIRE);
        for j in -2..=2 {
            let x = j as f32 * 0.057;
            m.rect(p + v(x, 0., -0.086), 0.023, 0.329, 0.027, BLACK);
        }
    }
}

pub fn hammer(m: &mut Mesh, hand: Vec3, cast: f32) {
    let rot = Quat::from_rotation_x((cast - 0.09) * PI * 0.41);
    m.at(hand, rot, |m| {
        m.cyl(Y * -0.32, 1.41, 0.044, 8, BLACK);
        m.cyl(Y * 0.36, 0.41, 0.053, 8, BRASS);
        m.rect(Y * 0.941, 0.33, 0.31, 0.57, IRON);
        for s in [-1., 1.] {
            m.rect(Y * 0.941 + Z * s * 0.301, 0.351, 0.33, 0.081, BURNISHED);
            m.rect(Y * 0.941 + Z * s * 0.329, 0.341, 0.304, 0.068, SOOT);
            m.rect(Y * 0.941 + Z * s * 0.216, 0.34, 0.32, 0.018, FIRE);
        }
        rune(m, v(0., 0.937, -0.374), 0.131, GOLD);
    });
}
