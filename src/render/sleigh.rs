use super::{Scene, figures::Pose, mesh::*, models::rune};
use crate::{game::*, math::*, world::World};
use glam::{Mat4, Quat, Vec2, Vec3, vec2, vec3 as v, vec4};
const X: Vec3 = Vec3::X;
const Y: Vec3 = Vec3::Y;
const Z: Vec3 = Vec3::Z;
const BLOOD: Paint = 0x06420a12;

fn carriage(m: &mut Mesh) {
    m.rect(Y * 0.61, 2.37, 0.24, 3.91, BLACK);
    m.rect(v(0., 1.02, -1.8), 2.42, 0.82, 0.17, WINE);
    m.rect(v(0., 1.59, 1.83), 2.42, 2.11, 0.21, BLOOD);
    m.rect(v(0., 2.61, 1.83), 2.59, 0.128, 0.25, GOLD);
    for s in [-1., 1.] {
        let axis = X * s;
        let rail = axis * 1.07;
        m.beam(rail + Z * 2.26, rail - Z * 2.23, 0.169, 0.164, GOLD);
        let mut last = rail - Z * 2.23;
        for j in 1..=11 {
            let u = j as f32 * 0.376;
            let next = rail + Y * (1. - u.cos()) * 0.51 - Z * (2.23 + u.sin() * 0.51);
            m.tube(last, next, 0.104, 0.104, 6, GOLD);
            last = next;
        }
        m.tube(last, last + Z * 0.32, 0.16, 0., 7, BONE);
        for d in [-1., 1.] {
            let a = rail + Z * d * 1.51;
            m.beam(a, a + Y * 0.6 - Z * d * 0.49, 0.16, 0.22, IRON);
        }
        let sill = axis * 1.218;
        m.rect(sill + Y * 1.1, 0.177, 1.06, 3.87, BLOOD);
        m.rect(sill + Y * 0.64, 0.217, 0.15, 3.95, GOLD);
        let a = sill + Y * 1.54 - Z * 1.94;
        let b = sill + Y * 1.54 + Z * 1.94;
        let c = b + Y * 1.17;
        m.tri(a, b, c, RED);
        m.beam(a, c, 0.18, 0.14, BRASS);
        m.frustum(c, 0.93, 0.16, 0., 5, GOLD);
        m.orb(c, v(0.22, 0.22, 0.22), 6, EVIL);
        for j in -3..=3 {
            let p = axis * 1.338 + Z * j as f32 * 0.512 + Y * 1.21;
            m.hoop(p, axis, 0.21, 0.044, 5, BRASS);
            m.orb(p + axis * 0.044, Vec3::splat(0.083), 7, EVIL);
        }
        // A cage lantern and an ornate row of spikes along each runner.
        let lamp = a + Y * 0.321;
        m.cyl(lamp - Y * 0.17, 0.42, 0.13, 7, EVIL);
        m.frustum(lamp + Y * 0.21, 0.31, 0.233, 0., 7, BLACK);
        for j in 0..4 {
            let z = 1.65 - j as f32 * 0.64;
            m.frustum(v(1.22 * s, 2.51 - j as f32 * 0.18, z), 0.52, 0.141, 0., 5, BLACK);
        }
    }
    rune(m, v(0., 1.1, -1.914), 0.425, EVIL);
    for j in 0..3 {
        let p = v((j as f32 - 1.) * 0.431, 1.19, j as f32 * 0.71 - 0.83);
        m.at(p, Quat::from_rotation_y(j as f32 * 0.39 - 0.63) * Quat::from_rotation_z(j as f32 * 0.12), |m| {
            m.rect(Vec3::ZERO, 1.12, 1.35, 1.04, if j == 1 { BLOOD } else { IRON });
            m.rect(Vec3::ZERO, 0.154, 1.39, 1.09, GOLD);
            m.rect(Vec3::ZERO, 1.14, 1.4, 0.154, GOLD);
            for s in [-1., 1.] {
                m.hoop(v(0.194 * s, 0.804, 0.), Z, 0.179, 0.054, 6, GOLD);
            }
        });
    }
    for j in -3..=3 {
        let x = j as f32 * 0.311;
        m.frustum(v(x, 2.61, 1.79), 1.42 - x.abs(), 0.161, 0., 6, BLACK);
    }
    m.hoop(v(0., 3., 1.83), Z, 0.62, 0.083, 13, BRASS);
    m.orb(v(0., 3., 1.789), v(0.37, 0.37, 0.37), 7, EVIL);
}

pub fn draw(s: &mut Scene, w: &World, ride: &Procession) {
    let direction = ride.forward;
    let right = direction.perp();
    let yaw = bearing(direction);
    let rot = rotate_y(yaw);
    let t = ride.time;
    let pulse = ((t * 12.).sin() + 1.) * 0.5;
    let path = |p: Vec2| w.ground(p) + Y * 0.084;
    for j in -16..=16 {
        let dist = j as f32 * 2.;
        if dist < ride.offset() - 10. {
            continue;
        }
        let p = ride.center + direction * dist;
        for sign in [-1., 1.] {
            let q = p + right * (sign * HALF_LANE);
            s.moving.tube(path(q), path(q + direction * 1.82), 0.054, 0.037, 4, EVIL);
            if j % 3 == 0 {
                s.moving.tube(path(q), path(q) + Y * (0.42 + 0.47 * pulse), 0.076, 0., 4, EVIL);
                s.glow(path(q), 1.91, v(0.97, 0.022, 0.023));
            }
            if j % 2 == 0 {
                let a = path(p + right * sign * 0.92);
                s.moving.tube(a, path(p + direction * 0.91), 0.081, 0.041, 4, WINDOW);
            }
        }
    }
    let lead = ride.lead();
    let scale = smooth(-0.94, -0.061, t) * (1. - smooth(38., 44., ride.offset()));
    if scale < 0.01 {
        return;
    }
    let lift = 0.61 + (t * 7.).sin() * 0.132;
    let slot = w.ground(lead - direction * 6.74) + Y * lift;
    let posture = rot * Quat::from_rotation_x((t * 5.).sin() * 0.039);
    s.moving.with(Mat4::from_scale_rotation_translation(Vec3::splat(scale), posture, slot), carriage);
    let red = v(3.8, 0.12, 0.03);
    s.light(slot + Y * 1.36, 9.1, red);
    for side in [-1., 1.] {
        let mut trace = slot + rot * v(1.03 * side, 1.08, -1.81);
        for j in [1, 0] {
            let p = lead + right * side * 1.2 - direction * 3.1 * j as f32;
            let stride = t * 19.62 + side * 0.44 + j as f32 * 1.234;
            let pos = w.ground(p) + Y * (lift + 0.13 * stride.cos());
            let mut pose = Pose::idle(Kind::Stag, pos, yaw, t);
            pose.pace = 1.;
            pose.step = stride;
            pose.spectral = true;
            s.moving.with(Mat4::from_scale_rotation_translation(Vec3::splat(scale * 1.22), rot, pos), |m| {
                pose.pos = Vec3::ZERO;
                pose.yaw = 0.;
                pose.draw(m);
            });
            let yoke = pos + rot * v(side * 0.28, 1.21, -0.32);
            let mid = trace.lerp(yoke, 0.5) - Y * 0.16;
            s.moving.tube(trace, mid, 0.042, 0.042, 5, BRASS);
            s.moving.tube(mid, yoke, 0.042, 0.042, 5, BRASS);
            trace = yoke;
            let eyes = pos + rot * v(0., 1.93, -1.062);
            s.glow(eyes, 1.01, red * 0.49);
            s.light(eyes, 4.5, red * 0.67);
        }
        for j in 0..29 {
            let u = (t + j as f32 * 0.035).rem_euclid(1.);
            let p = slot + rot * v(side * (1.1 + u * 0.69), u * u * 2.34, 1.26 + u * 6.);
            s.sprite(p, vec2(0.118, 0.392) * (1. - u), vec4(3.9, 0.14, 0.03, scale), 1.86, side * 0.61, true);
        }
    }
}
