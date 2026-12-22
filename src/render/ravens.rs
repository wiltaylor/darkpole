//! Ravens circle the occupied spires, slipping between beats into a glide.
use super::{Scene, mesh::*};
use crate::{math::*, world::*};
use glam::{Quat, Vec3, vec3 as v};
use std::f32::consts::TAU;
const INK: Paint = 0x060e1019;
const WING: Paint = 0x06171923;
const TIP: Paint = 0x0608080d;
const X: Vec3 = Vec3::X;
const Y: Vec3 = Vec3::Y;
const Z: Vec3 = Vec3::Z;
pub fn flock(s: &mut Scene, w: &World, free: &[bool; SITE_COUNT]) {
    let t = s.cam.time;
    for (i, site) in SITES.iter().enumerate() {
        if (free[i] && i != HOME) || site.pos.distance_squared(s.cam.eye.flat()) > 371. * 371. {
            continue;
        }
        let count = if i == HOME {
            4
        } else if site.kind == SiteKind::Town {
            8
        } else {
            13
        };
        let mut rng = Rng::new(i as u32 * 359 + 139);
        let p = w.ground(site.pos);
        for j in 0..count {
            let theta = rng.unit() * TAU;
            let r = rng.range(27., 52.);
            let speed = rng.range(8.8, 11.3);
            let sign = if j % 4 == 0 { -1. } else { 1. };
            let glide = t * 1.88 + theta * 3.3;
            let angle = theta + sign * speed / r * t;
            let dir = heading(angle);
            let y = if i == HOME { 27. } else { 21. };
            let height = y + rng.range(-4., 9.) + 1.8 * (angle * 2.7).sin() + 0.36 * glide.sin();
            let b = p + dir.at(0.) * r + Y * height;
            let distance = b.distance(s.cam.eye);
            if distance > 336. || s.cam.forward().dot(b - s.cam.eye) < 0. {
                continue;
            }
            let bank = sign * 0.32 + (glide * 0.38).sin() * 0.11;
            let pitch = 0.07 * (angle * 2.7).cos() * sign;
            let yaw = angle + sign * TAU * 0.25;
            let rot = rotate_y(yaw) * Quat::from_rotation_x(pitch) * Quat::from_rotation_z(-bank);
            let beat = t * 23.4 + theta * 4.;
            let power = smooth(-0.46, 0.31, glide.sin());
            let width = rng.range(0.91, 1.21);
            s.moving.at(b, rot, |m| bird(m, beat, power, width, distance > 100.));
        }
    }
}
fn bird(m: &mut Mesh, beat: f32, power: f32, width: f32, far: bool) {
    if !far {
        m.tube(Z * 0.28, -Z * 0.2, 0.044, 0.097, 6, INK);
        m.orb(v(0., 0.043, -0.225), v(0.083, 0.089, 0.097), 6, INK);
        m.tube(v(0., 0.044, -0.285), v(0., 0.024, -0.403), 0.048, 0., 5, TIP);
    } else {
        m.tri(v(-0.13, 0., 0.28), -Z * 0.33, v(0.13, 0., 0.28), INK);
    }
    m.quad([Z * 0.09 - X * 0.058, Z * 0.09 + X * 0.058, Z * 0.454 + X * 0.121, Z * 0.454 - X * 0.121], TIP);
    for sign in [-1., 1.] {
        let shoulder = X * sign * 0.051;
        let elbow = shoulder
            + Quat::from_rotation_z(sign * (0.19 + power * 0.81 * beat.sin())) * X * sign * 0.397 * width;
        let end = elbow
            + Quat::from_rotation_z(sign * (-0.11 + power * 0.99 * (beat - 0.94).sin()))
                * X
                * sign
                * 0.494
                * width
            + Z * 0.067;
        let a = elbow - Z * 0.131;
        let b = elbow + Z * 0.148;
        m.quad([shoulder - Z * 0.13, a, b, shoulder + Z * 0.191], WING);
        m.quad([a, end - Z * 0.064, end + Z * 0.19, b], INK);
        if !far {
            for k in 0..5 {
                let u = k as f32 / 5.;
                m.tri(
                    end + Z * (u * 0.28 - 0.084),
                    end + Z * (u * 0.28 - 0.016),
                    end + Z * (u * 0.413 - 0.104) + X * sign * (0.122 - u * 0.049),
                    TIP,
                );
            }
        }
    }
}
