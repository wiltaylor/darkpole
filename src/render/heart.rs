//! A broken bell frame suspends the lich's heart in the throne courtyard.
use super::{Scene, mesh::*, models::rune};
use crate::game::{HEART_HP, Heart};
use glam::{Quat, Vec3, vec3 as v};
use std::f32::consts::{PI, TAU};
const X: Vec3 = Vec3::X;
const Y: Vec3 = Vec3::Y;
const Z: Vec3 = Vec3::Z;
const RED_GLASS: Paint = 0x06b91324;

pub fn draw(s: &mut Scene, p: Vec3, h: Heart) {
    let remaining = if h.remaining < 8. { h.remaining * 2. } else { h.remaining };
    let phase = (1. - remaining.fract()) * TAU;
    let pulse = phase.sin().max(0.).powf(6.) + 0.44 * (phase - 1.52).sin().max(0.).powf(8.);
    let time = s.cam.time;
    let m = &mut s.moving;
    for sign in [-1., 1.] {
        let foot = p + v(sign * 1.43, -3., 0.);
        m.rect(foot + Y * 2.5, 0.43, 5.6, 0.48, BLACK);
        m.rect(foot + Y * 0.38, 0.74, 0.93, 0.78, DARKSTONE);
        m.beam(foot + Y * 3.96, p + Y * 3.05, 0.31, 0.39, IRON);
        m.frustum(foot + Y * 5.23, 1.29, 0.31, 0., 5, BRASS);
        for k in [0.93, 2.01, 4.3, 5.12] {
            m.rect(foot + Y * k, 0.55, 0.102, 0.61, BRASS);
        }
        let begin = p + X * sign * 1.41 + Y * 1.22;
        for j in 0..7 {
            let t = j as f32 / 7.;
            let point = begin.lerp(p + X * sign * 0.46 + Y * 0.21, t) - Y * 0.21 * (t * PI).sin();
            m.hoop(point, if j % 2 == 0 { Z } else { v(sign, -1., 0.) }, 0.134, 0.043, 7, IRON);
        }
    }
    m.rect(p + Y * 1.77, 3.64, 0.41, 0.47, BRASS);
    rune(m, p + v(0., 2.74, 0.31), 0.77, EVIL);
    m.cyl(p + Y * 1.41, 0.31, 0.21, 8, IRON);
    for i in 0..5 {
        let a = i as f32 * TAU / 5. + time * 0.57;
        let pos = p + v(a.sin(), 0.14 * (a * 3. + time * 2.).sin(), a.cos()) * 1.86;
        m.at(pos, rotate_y(a) * Quat::from_rotation_x(0.47), |m| {
            m.frustum(-Y * 0.137, 0.324, 0.096, 0., 5, BRASS);
            m.frustum(-Y * 0.291, 0.171, 0., 0.096, 5, EVIL);
        });
    }
    let center = p + Y * 0.074 * (time * 2.1).sin();
    let q = rotate_y(0.26 * (time * 1.4).sin()) * Quat::from_rotation_z(0.11);
    m.at(center, q, |m| {
        let size = 0.91 + 0.124 * pulse;
        let tip = v(-0.18, -0.97, 0.) * size;
        for sign in [-1., 1.] {
            let lobe = v(sign * 0.404, 0.289, 0.) * size;
            m.orb(lobe, v(0.587, 0.642, 0.71) * size, 11, RED_GLASS);
            m.tube(lobe, tip, 0.624 * size, 0.089, 10, RED_GLASS);
            let stem = lobe + v(sign * 0.13, 0.721, 0.);
            m.tube(lobe, stem, 0.181, 0.139, 7, WINE);
            m.tube(stem, stem + v(sign * 0.19, 0.093, 0.), 0.139, 0.101, 7, WINE);
            m.cyl(stem - Y * 0.14, 0.066, 0.14, 8, GOLD);
            for k in [-1., 1.] {
                let a = lobe + Z * 0.699 * k * size;
                let b = v(sign * 0.13, -0.19, k * 0.531) * size;
                m.tube(a, b, 0.031, 0.051, 4, EVIL);
                m.tube(b, tip + Z * k * 0.061, 0.049, 0.009, 4, EVIL);
                if h.hp < HEART_HP * 0.69 {
                    m.tube(b, lobe + v(sign * 0.331, 0.136, k * 0.548) * size, 0.053, 0.009, 4, WINDOW);
                }
            }
        }
        m.orb(-Y * 0.094, v(0.56, 0.607, 0.645) * size, 9, RED_GLASS);
        rune(m, v(0., 0.051, 0.712) * size, 0.247, WINDOW);
    });
    s.light(p + Z * 1.88, 11., v(6.91, 0.21, 0.09) * (1. + pulse));
    s.light(p - Z * 1.88, 11., v(6.91, 0.21, 0.09) * (1. + pulse));
    s.glow(p, 3.58 + pulse, v(0.84, 0.049, 0.013));
}
