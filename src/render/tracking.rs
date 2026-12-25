use super::{Scene, mesh::*, weapon};
use crate::{game::*, math::*, world::*};
use glam::{Mat4, Quat, Vec3};
use std::f32::consts::TAU;

pub fn draw(s: &mut Scene, w: &World, g: &Game) {
    // Small gold wisps are visible across a courtyard. Only build the full
    // weapon mesh at inspection distance, especially in a crowded garrison.
    for drop in &g.run.drops {
        let delta = drop.pos - s.cam.eye;
        let d2 = delta.length_squared();
        if d2 > 36. * 36. || delta.dot(s.cam.forward()) < -0.85 {
            continue;
        }
        let wanted = drop.better(&g.run);
        let t = g.run.seconds + drop.pos.x;
        let ember = Vec3::new(1.67, 0.67, 0.07);
        let p = drop.pos + Vec3::Y * (0.47 + 0.046 * (t * 2.).sin());
        if wanted {
            s.glow(p, 0.74, ember * 0.54);
            for n in 0..5 {
                let phase = (0.47 * t + n as f32 * 0.2).rem_euclid(1.);
                let path = heading(phase * TAU + t + n as f32) * (0.18 * (1. - phase));
                s.glow(p + path.at(phase * 0.94 - 0.28), 0.076, ember * (1. - phase));
            }
            if d2 < 10. * 10. {
                s.light(p + Vec3::Y * 0.23, 1.9, ember);
            }
        }
        if d2 < if wanted { 17. * 17. } else { 7. * 7. } {
            super::bench::display_gun(
                &mut s.moving,
                p,
                g.run.issued(drop.id),
                1,
                glam::vec2((-delta.x).atan2(-delta.z) + 0.46 * (0.83 * t).sin(), -0.12),
                0.52,
            );
        }
    }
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
