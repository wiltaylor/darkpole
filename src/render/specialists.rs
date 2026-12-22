use super::{figures::Pose, mesh::*, models::rune};
use crate::game::Kind::*;
use glam::{Quat, Vec3, vec3 as v};
use std::f32::consts::TAU;
const X: Vec3 = Vec3::X;
const Y: Vec3 = Vec3::Y;
const Z: Vec3 = Vec3::Z;
const O: Vec3 = Vec3::ZERO;

pub fn saw(m: &mut Mesh, t: f32, far: bool) {
    let blades = if far { 8 } else { 15 };
    m.at(O, Quat::from_rotation_z(t * 18.4), |m| {
        m.tube(-Z * 0.018, Z * 0.018, 0.255, 0.255, blades, IRON);
        m.tube(-Z * 0.027, Z * 0.027, 0.198, 0.198, blades, STEEL);
        m.tube(-Z * 0.061, Z * 0.061, 0.081, 0.081, 7, BRASS);
        for j in 0..blades {
            let a = j as f32 * TAU / blades as f32;
            let d = v(a.cos(), a.sin(), 0.);
            let tangent = v(-a.sin(), a.cos(), 0.);
            m.tri(d * 0.228 - tangent * 0.073, d * 0.241 + tangent * 0.076, d * 0.32 + tangent * 0.084, STEEL);
            if !far && j % 3 == 0 {
                m.tube(d * 0.142 - Z * 0.029, d * 0.142 + Z * 0.029, 0.024, 0.024, 5, BLACK);
            }
        }
    });
}
pub fn equipment(m: &mut Mesh, p: &Pose) {
    match p.kind {
        Rimeguard => {
            // Kite shield below the eye line. The open crown exposes the head.
            m.at(v(-0.086, 0.054, -0.442), Quat::from_rotation_x(0.117), |m| {
                let rim = [
                    v(0., 0.508, 0.),
                    v(0.48, 0.397, 0.),
                    v(0.42, -0.174, 0.),
                    v(0., -0.662, 0.),
                    v(-0.42, -0.174, 0.),
                    v(-0.48, 0.397, 0.),
                ];
                for i in 0..6 {
                    let a = rim[i];
                    let b = rim[(i + 1) % 6];
                    m.tri(a, b, -Z * 0.093, if i % 2 == 0 { 0x032e5675 } else { 0x03395977 });
                    m.beam(a, b, 0.047, 0.061, STEEL);
                    m.beam(a, b, 0.018, 0.073, SOUL);
                    if !p.far {
                        m.orb(a - Z * 0.041, Vec3::splat(0.037), 6, GOLD);
                    }
                }
                m.tube(-Z * 0.081, -Z * 0.153, 0.184, 0.124, 8, STEEL);
                m.at(-Z * 0.171, rotate_y(std::f32::consts::PI), |m| rune(m, O, 0.115, SOUL));
            });
            for side in [-1., 1.] {
                m.tube(v(side * 0.31, 0.57, 0.041), v(side * 0.53, 1.09, 0.27), 0.105, 0., 5, ICE);
            }
        }
        Sawyer => {
            for side in [-1., 1.] {
                m.beam(v(side * 0.157, -0.09, -0.242), v(side * 0.136, 0.58, -0.176), 0.056, 0.044, 0x06b28447);
                m.orb(v(side * 0.25, 0.49, -0.035), v(0.149, 0.118, 0.151), 7, LEATHER);
            }
            m.at(v(0., 0.66, 0.215), Quat::IDENTITY, |m| saw(m, 0., true));
        }
        Powderman => {
            let keg = v(0., 0.32, 0.357);
            m.tube(keg - X * 0.481, keg + X * 0.481, 0.283, 0.283, 10, WINE);
            for i in [-1., 1.] {
                for t in [0.224, 0.433] {
                    let c = keg + X * i * t;
                    m.tube(c - X * 0.032, c + X * 0.032, 0.297, 0.297, 10, BRASS);
                }
                let band = v(i * 0.15, 0.271, -0.234);
                m.rect(band, 0.047, 0.446, 0.028, RED);
                for k in 0..3 {
                    let center = band + v(i * 0.048, 0.04, (k as f32 - 1.) * 0.074);
                    m.cyl(center - Y * 0.163, 0.274, 0.049, 7, WINE);
                    m.cyl(center + Y * 0.104, 0.062, 0.052, 7, GOLD);
                    m.cyl(center + Y * 0.157, 0.033, 0.029, 6, EVIL);
                }
                let tip = keg + v(i * 0.421, 0.682, 0.021);
                m.tube(keg + X * i * 0.28, tip, 0.031, 0.026, 5, LINEN);
                let height = 0.223 + 0.045 * (p.time * 24. + i).sin();
                m.frustum(tip - Y * 0.053, height, 0.069, 0., 5, FIRE);
            }
        }
        Cantor => {
            let crown = Y * 0.766 + Z * 0.234;
            m.hoop(crown, -Z, 0.354, 0.026, 14, BRASS);
            for j in -4..=4 {
                let a = j as f32 * 0.344;
                let d = v(a.sin(), a.cos(), 0.);
                let tip = crown + d * (0.51 + 0.065 * (j % 2) as f32);
                m.tube(crown + d * 0.304, tip, 0.026, 0.014, 5, BONE);
                m.orb(tip, Vec3::splat(0.031), 6, ARCANE);
            }
            for s in [-1., 1.] {
                m.beam(v(s * 0.196, 0.54, -0.169), v(s * 0.145, -0.645, -0.298), 0.109, 0.028, LINEN);
                for i in 0..5 {
                    let a = i as f32 * 0.25;
                    m.rect(v(s * (0.15 + a * 0.04), -0.562 + a, -0.32 + a * 0.1), 0.068, 0.027, 0.027, RED);
                }
            }
        }
        _ => (),
    }
}
