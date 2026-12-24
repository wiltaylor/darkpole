//! Class portraits and the Engineer's clockwork gun.
use super::{Scene, bench, mesh::*, outfitter};
use crate::{game::*, math::*};
use glam::{Quat, Vec3, vec2, vec3 as v};
use std::f32::consts::TAU;
const X: Vec3 = Vec3::X;
const Y: Vec3 = Vec3::Y;
const Z: Vec3 = Vec3::Z;
const O: Vec3 = Vec3::ZERO;
const COPPER: Paint = 0x04b45b3c;

pub fn sentry(s: &mut Scene, gun: Sentry) {
    if s.cam.eye.distance_squared(gun.pos) > 128. * 128. {
        return;
    }
    let t = s.cam.time;
    let yaw = if gun.cycle <= 0.15 { gun.yaw + 0.086 * (t * 2.1).sin() } else { gun.yaw };
    let rot = rotate_y(yaw) * Quat::from_rotation_x(gun.pitch);
    let pivot = gun.pos + Y * 1.14;
    s.moving.at(gun.pos, Quat::IDENTITY, |m| {
        for j in 0..3 {
            let d = heading(TAU * j as f32 / 3.).at(0.);
            m.tube(Y * 0.68, d * 0.61 - Y * 0.08, 0.072, 0.045, 7, IRON);
            m.tube(Y * 0.37, d * 0.307 + Y * 0.306, 0.024, 0.031, 6, GOLD);
            m.cyl(d * 0.61 - Y * 0.18, 0.27, 0.106, 6, BLACK);
        }
        m.cyl(Y * 0.58, 0.547, 0.113, 9, STEEL);
        m.cyl(Y * 0.61, 0.116, 0.154, 9, COPPER);
        m.cyl(Y * 0.87, 0.107, 0.184, 9, BRASS);
        m.cyl(Y * 0.95, 0.048, 0.184, 9, SOUL);
    });
    s.moving.at(pivot, rot, |m| {
        m.rect(O, 0.383, 0.31, 0.58, GREEN);
        m.rect(Z * 0.28, 0.386, 0.306, 0.096, IRON);
        for i in -2..3 {
            m.rect(Z * 0.331 + X * (i as f32 * 0.063), 0.04, 0.144, 0.018, GOLD);
        }
        for side in [-1., 1.] {
            let p = X * 0.19 * side;
            m.tube(p, p + X * 0.117 * side, 0.164, 0.164, 10, BRASS);
            m.tube(p, p + X * 0.124 * side, 0.091, 0.091, 10, BLACK);
            m.tube(p, p + X * 0.13 * side, 0.042, 0.042, 10, SOUL);
        }
        for (z, length, r, col) in [
            (0.2, 0.27, 0.118, BLACK),
            (0.47, 0.31, 0.071, STEEL),
            (0.67, 0.126, 0.093, COPPER),
            (0.794, 0.01, 0.06, BLACK),
        ] {
            m.tube(-Z * z, -Z * (z + length), r, r, 9, col);
        }
        m.rect(Y * 0.187, 0.148, 0.091, 0.29, BLACK);
        m.rect(Y * 0.194 - Z * 0.147, 0.117, 0.058, 0.02, SOUL);
        m.rect(Y * 0.194 + Z * 0.147, 0.118, 0.058, 0.02, SOUL);
        m.cyl(Y * 0.134 + X * 0.127 + Z * 0.201, 0.416, 0.012, 5, STEEL);
        m.orb(v(0.127, 0.56, 0.201), Vec3::splat(0.036), 6, SOUL);
    });
    s.glow(pivot + Y * 0.58, 0.24, v(0.09, 0.51, 0.42));
    if gun.flash > 0. {
        let p = pivot - rot * Z * 0.832;
        s.light(p, 4., v(4.1, 1.68, 0.12) * gun.flash * 10.);
        s.glow(p, 0.82, v(2.1, 0.89, 0.15) * gun.flash * 10.);
    }
}

pub fn class_preview(aspect: f32, time: f32, choice: Option<Class>) -> Scene {
    let offset = if choice.is_some() { -46. } else { 81. };
    bench::studio(aspect, time, vec2(0., offset), |m, center| {
        if let Some(class) = choice {
            portrait(m, center, 0.19 * (time * 0.65).sin() - 0.229, time, class);
        } else {
            // Screen positions align with the three focus targets, including
            // on wide screens where the studio and menu share a letterbox.
            for (i, class) in CLASSES.into_iter().enumerate() {
                let side = i as f32 - 1.;
                let at = center + X * (side * 488. * 0.00232);
                let yaw = -side * 0.486 + 0.104 * (time * 0.65 + side).sin();
                let transform =
                    glam::Mat4::from_scale_rotation_translation(Vec3::splat(0.63), Quat::IDENTITY, at);
                m.with(transform, |m| portrait(m, O, yaw, time + side, class));
            }
        }
    })
}

fn portrait(m: &mut Mesh, center: Vec3, yaw: f32, time: f32, class: Class) {
    let suit = match class {
        Class::Soldier => Armour::Bastion,
        Class::Marksman => Armour::Veil,
        Class::Engineer => Armour::Gunner,
    };
    m.at(center - Y * 0.143, Quat::from_rotation_y(yaw), |m| {
        outfitter::armour(m, suit);
        mantle(m, class);
        m.at(Y * 0.511 + Z * 0.022, Quat::from_rotation_y((time * 0.71).cos() * 0.086), |m| mask(m, class));
        m.cyl(-Y * 0.466, 0.071, 0.331, 24, BLACK);
        m.cyl(-Y * 0.452, 0.016, 0.337, 24, BRASS);
        m.cyl(-Y * 0.395, 0.012, 0.313, 24, IRON);
    });
}

// A ceremonial effigy on the armourer's stand. Masks identify each
// discipline even in a monochrome silhouette.
fn mask(m: &mut Mesh, class: Class) {
    use Class::*;
    let trim = match class {
        Soldier => GOLD,
        Marksman => STEEL,
        Engineer => COPPER,
    };
    let n = 14;
    m.orb(O, v(0.134, 0.182, 0.129), n, BLACK);
    m.frustum(-Y * 0.173, 0.144, 0.106, 0.129, n, CLOTH);
    m.orb(v(0., -0.061, 0.064), v(0.109, 0.115, 0.086), 12, IRON);
    for side in [-1., 1.] {
        let p = X * side;
        m.at(
            v(0.057 * side, 0.023, 0.113),
            Quat::from_rotation_y(side * 0.373) * Quat::from_rotation_z(side * 0.26),
            |m| {
                m.rect(O, 0.102, 0.053, 0.038, BLACK);
                m.rect(Z * 0.021, 0.069, 0.011, 0.01, if class == Soldier { WINDOW } else { SOUL });
                m.rect(Y * 0.027 + Z * 0.012, 0.123, 0.018, 0.039, trim);
            },
        );
        m.tube(p * 0.115 - Y * 0.016, p * 0.212 + Y * 0.087, 0.055, 0.004, 7, trim);
        m.tube(p * 0.115 - Y * 0.026 + Z * 0.022, p * 0.196 + Y * 0.069 + Z * 0.008, 0.037, 0., 6, BLACK);
    }
    match class {
        Soldier => {
            m.orb(Y * 0.072, v(0.158, 0.147, 0.154), 14, IRON);
            m.frustum(Y * 0.056, 0.025, 0.178, 0.157, n, trim);
            m.frustum(Y * 0.081, 0.038, 0.165, 0.158, n, WINE);
            m.frustum(Y * 0.119, 0.012, 0.16, 0.151, n, GOLD);
            for i in 0..16 {
                let a = TAU * i as f32 / 16.;
                let p = heading(a).at(0.) * 0.162 + Y * 0.098;
                m.orb(p, Vec3::splat(0.01), 6, GOLD);
                let t = i as f32 / 15.;
                let q = v(0., 0.206 - 0.15 * t * t, 0.091 - 0.228 * t);
                m.tube(
                    q,
                    q + v(0., 0.062 + 0.059 * t, -0.057 * t),
                    0.021,
                    0.029,
                    6,
                    if i % 3 == 0 { WINE } else { RED },
                );
            }
            m.beam(Y * 0.183 + Z * 0.121, Y * 0.058 + Z * 0.17, 0.052, 0.018, BRASS);
            m.beam(Y * 0.071 + Z * 0.164, -Y * 0.038 + Z * 0.173, 0.026, 0.029, GOLD);
            for i in -3..=3 {
                let p = v(i as f32 * 0.022, -0.077, 0.148 - (i as f32).powi(2) * 0.0027);
                m.rect(
                    p,
                    0.016,
                    0.128 - (i as f32).abs() * 0.014,
                    0.03,
                    if i % 2 == 0 { BRASS } else { STEEL },
                );
            }
        }
        Marksman => {
            m.orb(v(0., 0.031, -0.055), v(0.163, 0.211, 0.153), 13, 0x06203740);
            m.tube(v(0., 0.193, -0.112), v(-0.074, 0.291, -0.17), 0.091, 0., 8, GREEN);
            for side in [-1., 1.] {
                let p = X * side * 0.132 + Z * 0.083;
                m.beam(p + Y * 0.029, v(0., 0.142, 0.14), 0.117, 0.114, GREEN);
                m.beam(p + Y * 0.047, p - Y * 0.15, 0.083, 0.136, 0x06234449);
                m.beam(p + Y * 0.023 + Z * 0.068, v(0., 0.121, 0.201), 0.012, 0.012, trim);
            }
            let eye = v(-0.056, 0.028, 0.142);
            for (r, z, c) in
                [(0.046, 0.026, IRON), (0.041, 0.047, STEEL), (0.033, 0.061, BLACK), (0.025, 0.062, SOUL)]
            {
                m.tube(eye, eye + Z * z, r, r, 12, c);
            }
            for j in 0..6 {
                let pos = Y * (-0.155 + 0.022 * j as f32) + Z * 0.043;
                m.at(pos, Quat::from_rotation_z(if j % 2 == 0 { 0.17 } else { -0.1 }), |m| {
                    m.cyl(O, 0.031, 0.142 - j as f32 * 0.003, 12, if j % 3 == 0 { GREEN } else { CLOTH });
                });
            }
        }
        Engineer => {
            m.orb(Y * 0.082, v(0.151, 0.141, 0.145), n, 0x03905332);
            m.cyl(Y * 0.092, 0.041, 0.16, 14, IRON);
            m.cyl(Y * 0.069, 0.023, 0.172, 14, GOLD);
            m.tube(Y * 0.151 + Z * 0.105, Y * 0.151 + Z * 0.169, 0.051, 0.047, 10, BLACK);
            m.tube(Y * 0.151 + Z * 0.165, Y * 0.151 + Z * 0.176, 0.032, 0.032, 10, WINDOW);
            for side in [-1., 1.] {
                let p = X * side * 0.064 + Y * 0.021 + Z * 0.126;
                for (r, z, c) in [
                    (0.066, 0.036, LEATHER),
                    (0.058, 0.052, GOLD),
                    (0.048, 0.057, BLACK),
                    (0.037, 0.059, 0x10964a21),
                ] {
                    m.tube(p - Z * 0.036, p + Z * z, r, r, 12, c);
                }
                let q = X * side * 0.084 - Y * 0.086 + Z * 0.13;
                m.tube(q - X * side * 0.04, q + X * side * 0.072, 0.053, 0.062, 8, COPPER);
                m.tube(q + X * side * 0.071, q + X * side * 0.077, 0.048, 0.048, 8, IRON);
                m.beam(q, q + X * side * 0.066 - Z * 0.14 - Y * 0.113, 0.042, 0.051, LEATHER);
            }
            m.tube(Z * 0.132 - Y * 0.083, Z * 0.196 - Y * 0.083, 0.068, 0.059, 10, BLACK);
            for i in -2..=2 {
                m.rect(Z * 0.199 - Y * (0.083 + i as f32 * 0.017), 0.088, 0.009, 0.008, BRASS);
            }
        }
    }
}

fn mantle(m: &mut Mesh, class: Class) {
    let (cloth, trim) = match class {
        Class::Soldier => (WINE, GOLD),
        Class::Marksman => (GREEN, STEEL),
        Class::Engineer => (LEATHER, COPPER),
    };
    for i in 0..20 {
        let d = heading(i as f32 * TAU / 20.).at(0.);
        let q = d * v(0.181, 0., 0.113) + Y * 0.305;
        let r = d * v(0.36, 0., 0.199) + Y * (0.196 + 0.056 * (i as f32).cos());
        m.tube(q, r, 0.068, 0.041, 6, if i % 3 == 0 { shade(cloth, 1.33) } else { cloth });
        m.tube(r + Y * 0.013, r + d * 0.061 - Y * 0.117, 0.057, 0., 6, cloth);
        m.orb(q, Vec3::splat(0.063), 6, if i % 3 == 0 { shade(LINEN, 0.67) } else { shade(LINEN, 0.84) });
    }
    let p = v(0., 0.209, 0.203);
    m.tube(p - Z * 0.048, p, 0.087, 0.085, 12, trim);
    m.tube(p, p + Z * 0.009, 0.071, 0.071, 12, BLACK);
    super::models::rune(m, p + Z * 0.011, 0.046, trim);
}
