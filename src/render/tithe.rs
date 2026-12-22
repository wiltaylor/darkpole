//! The King's collectors carry an iron reliquary on red runners. A pair of
//! spectral stags share a yoke, taking a bend ahead of the rigid carriage.
use super::{Scene, figures::Pose, mesh::*, models::rune};
use crate::{game::*, math::*, world::*};
use glam::{Vec2, Vec3, vec2, vec3 as v};
use std::f32::consts::{PI, TAU};
const X: Vec3 = Vec3::X;
const Y: Vec3 = Vec3::Y;
const Z: Vec3 = Vec3::Z;

fn cage(m: &mut Mesh, far: bool, r: usize, lit: bool) {
    let robe = [WINE, 0x06253a57, 0x06793217, 0x06462952][r];
    let light = if lit { FIRE } else { SOUL };
    m.rect(Y * 0.57, 2.22, 0.21, 3.84, TIMBER);
    m.rect(Y * 0.73, 2.27, 0.13, 3.93, BRASS);
    m.rect(Y * 1.13, 2.02, 0.77, 3.68, robe);
    m.rect(Y * 1.54, 2.12, 0.14, 3.81, BLACK);
    m.rect(Y * 1.68, 1.78, 0.31, 3.41, IRON);
    for s in [-1., 1.] {
        let runner = X * s * 0.91 + Y * 0.088;
        m.rect(runner, 0.177, 0.19, 4.4, IRON);
        let mut last = runner - Z * 2.2;
        for j in 1..=9 {
            let angle = j as f32 * 0.287;
            let next = runner - Z * (2.2 + angle.sin() * 0.41) + Y * (1. - angle.cos()) * 0.44;
            m.tube(last, next, 0.092, 0.092, 5, BRASS);
            last = next;
        }
        m.tube(last, last + Z * 0.36 + Y * 0.18, 0.147, 0., 6, BONE);
        m.beam(runner + Z * 1.33, runner + Y * 0.51 + Z * 1.61, 0.19, 0.18, IRON);
        m.beam(runner - Z * 1.31, runner + Y * 0.51 - Z * 1.6, 0.19, 0.18, IRON);
        m.rect(X * s * 1.048 + Y * 1.42, 0.098, 0.079, 3.71, BRASS);
        for k in [-1., 1.] {
            let post = v(s, 0.81, 1.76 * k);
            m.cyl(post, 1.27, 0.145, 6, BLACK);
            m.cyl(post + Y * 1.1, 0.094, 0.156, 6, BRASS);
            m.frustum(post + Y * 1.27, 0.65, 0.161, 0., 6, BLACK);
            if !far {
                m.orb(post + Y * 1.22, Vec3::splat(0.089), 6, light);
                m.hoop(post + Y * 0.29, X * s, 0.219, 0.062, 9, GOLD);
            }
        }
        for j in [-1., 0., 1.] {
            let p = v(1.039 * s, 0.81, j * 1.21);
            m.rect(p + Y * 0.46, 0.101, 0.94, 0.178, BLACK);
            m.beam(p + Y * 0.94, p + Y * 1.1 - X * s * 1.04, 0.12, 0.179, BLACK);
            if !far {
                for d in [0.13, 0.49, 0.898] {
                    m.orb(p + Y * d + X * s * 0.046, Vec3::splat(0.043), 6, GOLD);
                }
            }
        }
        if !far {
            m.at(Z * 1.871 * s + Y * 1.145, rotate_y(if s < 0. { PI } else { 0. }), |m| {
                rune(m, Vec3::ZERO, 0.334, BRASS)
            });
            m.at(X * 1.114 * s + Y * 1.16, rotate_y(-s * PI * 0.5), |m| {
                for k in [-1., 1.] {
                    rune(m, X * 0.6 * k, 0.275, light);
                    m.tri(v(0.37 * k, -0.32, 0.), v(0.89 * k, -0.32, 0.), v(0.72 * k, -0.79, 0.), robe);
                }
            });
        }
    }
    // The bright caged fire is the weak point used by the hit test.
    m.frustum(Y * 1.84, 0.66, 0.67, 0.36, 8, BLACK);
    m.frustum(Y * 2.35, 0.15, 0.48, 0.682, 8, GOLD);
    m.cyl(Y * 2.51, 0.875, 0.51, 8, light);
    m.frustum(Y * 3.38, 0.41, 0.728, 0.23, 8, BLACK);
    m.cyl(Y * 3.369, 0.061, 0.716, 8, BRASS);
    m.frustum(Y * 3.796, 0.76, 0.14, 0., 7, GOLD);
    for j in 0..8 {
        let d = heading(j as f32 * TAU / 8.).at(0.);
        let foot = d * 0.545 + Y * 2.38;
        m.cyl(foot, 1.05, 0.064, 5, BLACK);
        m.tube(foot + Y * 1.01, foot + Y * 1.99 + d * 0.261, 0.076, 0., 5, BLACK);
    }
}

fn memorial(s: &mut Scene, w: &World, g: &Game) {
    if g.run.flames() == 0 || g.run.pos.flat().distance_squared(SITES[HOME].pos) > 162. * 162. {
        return;
    }
    let arch = w.ground(SITES[HOME].pos - Vec2::Y * 47.);
    for (j, t) in g.run.tithes.iter().enumerate() {
        if !t.recovered {
            continue;
        }
        let p = arch + v([-4.41, -2.06, 2.06, 4.41][j], 8.95, 2.21);
        s.moving.beam(p - Y * 0.54, p + Y * 1.21, 0.21, 0.19, GOLD);
        s.moving.hoop(p, Z, 0.65, 0.083, 11, BRASS);
        s.moving.orb(p, v(0.247, 0.51, 0.247), 7, SOUL);
        s.glow(p, 3.96, v(0.18, 0.86, 0.91));
        s.light(p + Z * 0.261, 6.8, v(0.11, 2.2, 1.49));
    }
}

pub fn draw(s: &mut Scene, w: &World, g: &Game) {
    memorial(s, w, g);
    let t = g.run.seconds;
    for (r, haul) in g.run.tithes.iter().enumerate() {
        let dist = haul.pos.distance(s.cam.eye);
        if haul.recovered || dist > if g.zoom() > 1.8 { SIGHT_RANGE + 12. } else { 335. } {
            continue;
        }
        let road = &w.tithe_roads[r];
        let d = haul.distance(road, t);
        let f = road.forward(d);
        let rot = haul.rotation;
        let far = dist > 81. && g.zoom() < 1.81;
        let slot = haul.body();
        s.moving.at(slot, rot, |m| cage(m, far, r, haul.moving()));
        let fire = if haul.moving() { v(4.2, 1.41, 0.28) } else { v(0.42, 2.81, 2.29) };
        let lantern = haul.light();
        s.light(lantern, 8.4, fire);
        s.glow(lantern, 5.27, fire * 0.45);
        for i in 0..if far { 7 } else { 32 } {
            let u = (t * 0.82 + i as f32 * 0.123).fract();
            let off = heading(i as f32 * 12.79);
            let wind = if haul.moving() { f * -4.62 } else { Vec2::X * 0.47 };
            let p = lantern + (off * (0.6 + u * 0.25) + wind * u).at(u * 2.66);
            s.sprite(p, vec2(0.021, 0.09), fire.extend(1. - u), 1.8, 0.24, true);
        }
        if !haul.moving() {
            continue;
        }
        let lead = road.at(d + 4.46);
        let dir = road.forward(d + 4.46);
        let yaw = bearing(dir);
        let team = rotate_y(yaw);
        for side in [-1., 1.] {
            let step = t * 14.94 + side * 1.231;
            let pos = w.ground(lead + dir.perp() * 0.86 * side) + Y * (0.17 + 0.125 * step.cos());
            let mut stag = Pose::idle(Kind::Stag, pos, yaw, t);
            stag.pace = 1.;
            stag.spectral = true;
            stag.far = far;
            stag.step = step;
            stag.draw(&mut s.moving);
            let breast = pos + team * v(0.23 * side, 1.08, -0.131);
            let harness = slot + rot * v(side * 1.007, 1.29, -1.78);
            let mid = harness.lerp(breast, 0.5) - Y * 0.22;
            s.moving.tube(harness, mid, 0.049, 0.049, 5, BRASS);
            s.moving.tube(mid, breast, 0.049, 0.049, 5, BRASS);
            s.moving.hoop(pos + Y * 1.01 - team * Z * 0.211, team * Z, 0.435, 0.076, 8, BRASS);
            let face = pos + team * v(0., 1.51, -0.809);
            s.glow(face, 1.32, v(0.87, 0.035, 0.009));
            if !far {
                s.light(face, 4., v(1.17, 0.03, 0.027));
                for i in 0..16 {
                    let u = (t * 1.22 + i as f32 * 0.0625).fract();
                    let trail = w.ground(road.at(d - u * 7.77) + f.perp() * (side * (1. + u * 0.61)))
                        + Y * (0.09 + u * u * 1.32);
                    s.sprite(
                        trail,
                        Vec2::splat(0.257 + u * 0.91),
                        v(0.42, 0.48, 0.58).extend(0.38 * (1. - u)),
                        2.,
                        side * 0.71,
                        false,
                    );
                }
            }
        }
    }
}
