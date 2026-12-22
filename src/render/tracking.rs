use super::{Scene, mesh::*, weapon};
use crate::{game::*, math::*, world::*};
use glam::{Mat4, Quat, Vec3};
use std::f32::consts::TAU;

pub fn draw(s: &mut Scene, w: &World, g: &Game) {
    for meal in &g.baits {
        if s.cam.eye.distance_squared(meal.pos) > 150. * 150. {
            continue;
        }
        let scale = if meal.taken { smooth(0., 32., meal.expires - g.run.seconds) } else { 1. };
        let transform = Mat4::from_scale_rotation_translation(
            Vec3::splat(1.42 * scale),
            Quat::from_rotation_z(1.48),
            meal.pos + Vec3::Y * 0.139,
        );
        s.moving.with(transform, weapon::bait);
    }
    let forward = s.cam.forward().flat();
    for step in &g.spoor {
        let d = step.pos - s.cam.eye.flat();
        if d.length_squared() > 42. * 42. || d.dot(forward) < -0.73 {
            continue;
        }
        let stale = smooth(16., 55., g.run.seconds - step.born);
        let color = shade(0x054c6781, 1. + stale * 1.42);
        footprint(&mut s.moving, w, *step, color, 1.);
    }
}
pub(super) fn footprint(m: &mut Mesh, w: &World, step: Spoor, color: Paint, scale: f32) {
    let f = step.facing;
    let side = f.perp();
    let size = scale
        * match step.species {
            Kind::Bear => 1.46,
            Kind::Hare => 0.61,
            _ => 1.,
        };
    let mut pad = |x: f32, y: f32, rx: f32, ry: f32, paint| {
        let p = step.pos + (side * x + f * y) * size;
        let lift = Vec3::Y * 0.022;
        let center = w.ground(p) + lift;
        let mut last = w.ground(p + side * rx * size) + lift;
        for j in 1..=7 {
            let u = j as f32 * TAU / 7.;
            let q = p + (side * (rx * u.cos()) + f * (ry * u.sin())) * size;
            let point = w.ground(q) + lift;
            m.tri_n(center, last, point, Vec3::Y, paint);
            last = point;
        }
    };
    match step.species {
        Kind::Stag => {
            for k in [-1., 1.] {
                pad(k * 0.046, 0., 0.035, 0.121, color);
                pad(k * 0.056, -0.15, 0.022, 0.024, color);
            }
        }
        Kind::Hare => {
            for k in [-1., 1.] {
                pad(k * 0.114, 0., 0.045, 0.152, color);
                pad(k * 0.057, -0.233, 0.038, 0.071, color);
            }
        }
        _ => {
            pad(0., -0.053, 0.091, 0.07, color);
            for dx in [-1.5_f32, -0.5, 0.5, 1.5] {
                pad(dx * 0.061, 0.098 - dx.abs() * 0.031, 0.022, 0.039, color);
            }
        }
    }
    if step.blood {
        pad(-0.137, -0.321, 0.051, 0.077, 0x06451318);
        pad(-0.081, -0.178, 0.019, 0.027, 0x06651716);
    }
}
