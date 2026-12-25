//! An open-bed six-wheeler on the south road. The same chassis comes to
//! rest in the ditch and stays there as cover after the ambush.
use super::{
    Scene,
    figures::{Pose, horns},
    mesh::*,
    models::{crate_box, rune},
};
use crate::{game::*, math::*, world::*};
use glam::{Quat, Vec3, vec2, vec3 as v};
use std::f32::consts::{PI, TAU};

const X: Vec3 = Vec3::X;
const Y: Vec3 = Vec3::Y;
const Z: Vec3 = Vec3::Z;
const CAB: Paint = 0x03214548;
const TYRE: Paint = 0x03191b21;
const LEAD: Paint = 0x0330353b;
const RUST: Paint = 0x04543124;

fn wheel(m: &mut Mesh, side: f32, z: f32, spin: f32, close: bool) {
    let hub = v(1.095 * side, 0.61, z);
    m.at(hub, Quat::from_rotation_x(-spin), |m| {
        let out = X * side;
        m.tube(-out * 0.254, out * 0.254, 0.587, 0.587, 16, TYRE);
        m.tube(out * 0.239, out * 0.268, 0.378, 0.353, 12, IRON);
        m.tube(out * 0.261, out * 0.35, 0.161, 0.105, 9, BRASS);
        if close {
            for i in 0..20 {
                let angle = i as f32 * TAU / 20.;
                let offset = v(0., angle.cos(), angle.sin());
                m.at(offset * 0.584, Quat::from_rotation_x(angle), |m| {
                    m.rect(Vec3::ZERO, 0.52, 0.078, 0.125, BLACK);
                    if i % 4 == 0 {
                        m.rect(Y * 0.042, 0.52, 0.024, 0.064, STEEL);
                        m.rect(out * 0.264, 0.041, 0.185, 0.054, STEEL);
                    }
                });
                if i % 2 == 0 {
                    m.tube(offset * 0.246 + out * 0.25, offset * 0.246 + out * 0.297, 0.04, 0.031, 5, STEEL);
                }
            }
            m.hoop(out * 0.266, X, 0.48, 0.027, 20, STEEL);
        }
    });
}

fn lantern(m: &mut Mesh, at: Vec3, paint: Paint) {
    m.cyl(at - Y * 0.131, 0.27, 0.095, 8, paint);
    for sign in [-1., 1.] {
        m.cyl(at + Y * (sign * 0.13 - 0.028), 0.056, 0.124, 8, BRASS);
        for z in [-1., 1.] {
            m.cyl(at + v(sign * 0.071, -0.14, 0.071 * z), 0.28, 0.012, 5, BLACK);
        }
    }
    m.frustum(at + Y * 0.15, 0.094, 0.122, 0.043, 8, BLACK);
    m.hoop(at + Y * 0.267, Z, 0.055, 0.012, 9, BRASS);
}

fn chassis(m: &mut Mesh, spin: f32, hit: bool, close: bool) {
    let body = if hit { LEAD } else { CAB };
    // Separate axles, snow chains, steps and forward plough.
    m.rect(v(0., 0.837, 0.), 1.86, 0.576, 7.31, BLACK);
    for z in [-2.72, 1.15, 2.69] {
        m.tube(v(-1.11, 0.57, z), v(1.11, 0.57, z), 0.12, 0.12, 8, IRON);
        for side in [-1., 1.] {
            wheel(m, side, z, spin, close);
        }
    }
    m.rect(v(0., 1.34, -2.96), 2.03, 0.71, 1.43, body);
    m.rect(v(0., 1.61, -1.56), 2.46, 0.686, 1.81, body);
    m.rect(v(0., 2.16, -1.54), 2.28, 0.501, 1.66, 0x030f1924);
    m.rect(v(0., 2.454, -1.54), 2.62, 0.15, 1.924, body);
    m.rect(v(0., 2.532, -1.51), 2.51, 0.06, 1.87, if hit { BLACK } else { FROST });
    m.rect(v(0., 1.291, -3.695), 1.274, 0.76, 0.097, BLACK);
    for j in -5..=5 {
        m.rect(v(j as f32 * 0.113, 1.291, -3.758), 0.041, 0.74, 0.039, IRON);
    }
    for s in [-1., 1.] {
        m.beam(v(0., 0.52, -4.196), v(1.58 * s, 0.52, -3.87), 0.84, 0.16, IRON);
        m.beam(v(0., 0.22, -4.25), v(1.58 * s, 0.22, -3.94), 0.093, 0.19, STEEL);
        m.rect(v(1.17 * s, 1.31, -2.74), 0.7, 0.16, 1.51, body);
        m.rect(v(1.12 * s, 0.77, -1.28), 0.81, 0.12, 1.34, IRON);
        m.tube(v(0.89 * s, 1.54, -3.5), v(0.89 * s, 1.54, -3.746), 0.167, 0.19, 9, IRON);
        m.tube(
            v(0.89 * s, 1.54, -3.75),
            v(0.89 * s, 1.54, -3.785),
            0.146,
            0.133,
            9,
            if hit && s < 0. { LEAD } else { WINDOW },
        );
        for z in [-2.39, -1.61, -0.715] {
            m.rect(v(1.165 * s, 2.1, z), 0.148, 0.66, 0.131, body);
        }
        m.rect(v(1.228 * s, 1.666, -1.54), 0.046, 0.13, 1.78, BRASS);
        m.tube(v(1.25 * s, 1.03, -0.48), v(1.25 * s, 2.72, -0.48), 0.094, 0.085, 9, IRON);
        m.cyl(v(1.25 * s, 2.594, -0.48), 0.071, 0.11, 9, BRASS);
    }
    m.rect(v(0., 1.098, 1.58), 2.65, 0.182, 4.493, IRON);
    // Planks, riveted cargo rails and the yellow ward on the cab window.
    for j in -4..=4 {
        m.rect(v(j as f32 * 0.29, 1.2, 1.58), 0.285, 0.087, 4.49, shade(PLANK, 0.96 + (j % 3) as f32 * 0.07));
    }
    for j in 0..3 {
        let y = 1.329 + j as f32 * 0.19;
        m.rect(v(0., y, 3.74), 2.65, 0.172, 0.115, TIMBER);
        for s in [-1., 1.] {
            m.rect(v(1.284 * s, y, 1.562), 0.093, 0.172, 4.41, if j == 2 { body } else { PLANK });
        }
    }
    for s in [-1., 1.] {
        for z in [-0.62, 0.5, 1.52, 2.6, 3.72] {
            let post = v(1.28 * s, 1.527, z);
            m.rect(post, 0.164, 0.794, 0.13, IRON);
            m.rect(post + Y * 0.325, 0.173, 0.056, 0.146, BRASS);
            if close {
                for y in [-0.18, 0.03, 0.217] {
                    m.tube(post + Y * y - X * 0.105, post + Y * y + X * 0.105, 0.029, 0.029, 6, STEEL);
                }
            }
        }
        m.rect(v(1.09 * s, 1.297, 3.815), 0.261, 0.127, 0.088, EVIL);
        m.rect(v(0.889 * s, 2.134, -0.657), 0.547, 0.504, 0.049, body);
        lantern(m, v(0.83 * s, 2.108, -0.51), if hit { EVIL } else { WINDOW });
        if close {
            crate_box(m, v(s * 0.83, 1.59, -0.066), v(0.744, 0.62, 0.84), false);
            for j in 0..3 {
                let x = (0.097 + j as f32 * 0.2) * s;
                m.rect(v(x, 2.137, -0.67), 0.048, 0.51, 0.052, IRON);
            }
        }
    }
    m.rect(v(0., 2.13, -0.655), 0.457, 0.58, 0.057, if hit { BLACK } else { WINE });
    rune(m, v(0., 2.137, -0.609), 0.229, if hit { RUST } else { GOLD });
    if close {
        // Rolled sleeping skins and buckle straps at the far end of the bed.
        for y in [1.382, 1.637] {
            m.tube(v(-0.426, y, 0.108), v(0.426, y, 0.108), 0.142, 0.142, 9, CLOTH);
            for s in [-1., 1.] {
                m.hoop(v(0.27 * s, y, 0.108), X, 0.142, 0.024, 10, LEATHER);
                m.rect(v(0.27 * s, y, 0.256), 0.067, 0.051, 0.024, BRASS);
            }
        }
    }
}

pub(super) fn medic_hood(m: &mut Mesh, cloth: Paint, far: bool) {
    m.orb(v(0., 0.104, 0.093), v(0.226, 0.246, 0.187), 10, cloth);
    m.tube(v(0., 0.178, 0.06), v(0., 0.265, 0.271), 0.138, 0.037, 8, cloth);
    m.cyl(Y * 0.069, 0.067, 0.206, 10, LINEN);
    m.orb(v(0., 0.1, -0.204), Vec3::splat(0.04), 6, BRASS);
    if far {
        return;
    }
    for s in [-1., 1.] {
        for n in 0..7 {
            let p = v(0.143 * s, 0.043 - n as f32 * 0.041, -0.089 - 0.011 * n as f32);
            m.orb(p, v(0.037, 0.046, 0.04), 6, if n == 5 { GOLD } else { TIMBER });
        }
    }
}

pub(super) fn satchel(m: &mut Mesh) {
    let p = v(0., 0.244, 0.276);
    m.rect(p, 0.427, 0.438, 0.218, LEATHER);
    m.rect(p + Y * 0.09, 0.46, 0.18, 0.26, PLANK);
    m.rect(p + Z * 0.14, 0.23, 0.072, 0.013, SOUL);
    m.rect(p + Z * 0.14, 0.072, 0.23, 0.013, SOUL);
    for side in [-1., 1.] {
        m.cyl(p + v(side * 0.19, -0.13, 0.056), 0.345, 0.056, 8, LINEN);
    }
}

fn crew(s: &mut Scene, w: &World, g: &Game, truck: &Truck) {
    let opening = g.run.opening;
    let t = g.run.seconds;
    for id in 0..2 {
        let medic = id == 0;
        let at = w.ground(SITES[HOME].pos + opening.crew_offset(id));
        let mut pos = at;
        let mut yaw = bearing(s.cam.eye.flat() - at.flat());
        let mut duck = 0.;
        let mut ready = 0.;
        let mut stride = 0.;
        let mut pace = 0.;
        if opening == Opening::Truck {
            // Halvor vaults the side as soon as the truck slews. Birke
            // comes over the tailgate after the player has left the bed.
            let leap = IMPACT + if medic { 1.28 } else { 0.66 };
            let board = if medic {
                v(-0.888, 1.244, mix(1.56, 3.28, smooth(IMPACT + 0.51, leap, t)))
            } else {
                v(0.935, 1.244, 1.14)
            };
            let jump = ((t - leap) / 0.87).clamp(0., 1.);
            let start = if t < leap { truck.point(board) } else { Truck::at(w, leap).point(board) };
            let landing = if medic { at } else { w.ground(SITES[HOME].pos + vec2(0.12, 207.3)) };
            pos = start.lerp(landing, jump) + Y * (jump * (1. - jump) * 4.15);
            let turn = smooth(4.28, 5.28, t);
            yaw = if medic { mix(2.44, 0.95, turn) } else { mix(-1.99, -0.34, turn) };
            yaw += 0.064 * (t * 3.).sin();
            duck = smooth(5.21, 6.01, t) * (1. - smooth(IMPACT + 0.32, leap, t));
            duck += (PI * jump).sin() * 0.63;
            if medic {
                yaw = mix(yaw, 2.8, smooth(IMPACT + 0.23, leap, t)) * (1. - jump);
                duck += smooth(leap + 0.75, DISEMBARK, t);
                stride = board.z * 3.24;
                pace = (smooth(IMPACT + 0.47, leap, t) * PI).sin();
            } else {
                let run = smooth(leap + 0.87, DISEMBARK, t);
                yaw = mix(yaw, bearing(at.flat() - landing.flat()), jump) * (1. - smooth(0.66, 1., run));
                ready = turn * (1. - duck) * (1. - (PI * run).sin());
                if t > leap + 0.87 {
                    let p = landing.flat().lerp(at.flat(), run);
                    pos = w.ground(p);
                    stride = p.distance(landing.flat()) * 3.24;
                    pace = smooth(0., 0.08, run) * (1. - smooth(0.87, 1., run));
                }
            }
        } else if matches!(opening, Opening::Ambush { .. }) {
            if let Some(i) = g.nearest_raider() {
                yaw = bearing(g.actors[i].pos.flat() - at.flat());
            }
            if medic {
                duck = 1.;
            } else {
                ready = 1.;
                if (t - DISEMBARK).rem_euclid(2.75) < 0.062 {
                    let muzzle = at + (heading(yaw) * 1.11).at(1.26);
                    s.glow(muzzle, 0.54, v(0.47, 1.6, 1.68));
                    s.light(muzzle, 3.56, v(1.37, 2.84, 2.71));
                }
            }
        } else if let Opening::Escort { column } = opening {
            let gap = column - (g.run.pos.z - SITES[HOME].pos.y);
            yaw = if gap < -9. { PI } else { 0. };
            stride = -column * 3.24 + id as f32 * 1.57;
            pace = g.motion.escort_pace;
        }
        let d = pos.distance(s.cam.eye);
        if !(0.65..119.).contains(&d) {
            continue;
        }
        let mut pose = Pose::idle(Kind::Musketeer, pos, yaw, t);
        pose.ally = true;
        pose.medic = medic;
        pose.guard = !medic;
        pose.unarmed = medic;
        pose.seed = id + 3;
        pose.far = d > 30.;
        pose.cast = ready;
        pose.duck = duck;
        pose.step = stride;
        pose.pace = pace;
        pose.draw(&mut s.moving);
    }
}

fn watch_fire(s: &mut Scene, pos: Vec3, lit: bool) {
    let m = &mut s.moving;
    m.cyl(pos - Y * 0.07, 0.34, 0.61, 8, DARKSTONE);
    m.frustum(pos + Y * 0.25, 0.68, 0.455, 0.253, 8, STONE);
    for h in [0.29, 0.78] {
        m.cyl(pos + Y * h, 0.057, 0.49 - (h - 0.29) * 0.375, 8, BRASS);
    }
    m.frustum(pos + Y * 0.93, 0.375, 0.26, 0.551, 10, IRON);
    m.cyl(pos + Y * 1.297, 0.086, 0.59, 10, BRASS);
    m.cyl(pos + Y * 1.36, 0.08, 0.49, 10, if lit { FIRE } else { BLACK });
    for n in 0..10 {
        let side = heading(n as f32 * TAU / 10.).at(0.);
        m.tube(pos + Y * 1.14 + side * 0.416, pos + Y * 1.62 + side * 0.63, 0.066, 0., 6, BLACK);
    }
    horns(m, pos + Y * 1.263, 0.88, BONE, false);
    if lit {
        s.flame(pos + Y * 1.38, 1.08);
    }
}

// Trace the rear axle through the skid. Sampling the same trajectory as
// the camera keeps the ruts connected even when a save resumes mid-crash.
fn skid(s: &mut Scene, w: &World, truck: &Truck, t: f32) {
    if truck.speed > 0.4 {
        let mut rng = Rng::new(760);
        let amount = (truck.speed * 0.14).min(1.);
        for n in 0..64 {
            let u = (rng.unit() + t * 1.8).fract();
            let side = if n % 2 == 0 { 1. } else { -1. };
            let x = side * (1.16 + u * rng.range(0.91, 2.1));
            let y = 0.16 + (u * PI).sin() * rng.range(0.48, 1.42);
            let z = if n % 3 == 0 { -2.72 } else { 2.69 };
            let p = truck.point(v(x, y, z + truck.speed * u * 0.5));
            let r = (0.18 + u * 0.77) * amount;
            s.sprite(p, vec2(r, r * 0.86), v(0.58, 0.69, 0.81).extend((1. - u) * 0.53), 1.6, x, false);
        }
    }
    let axle = |chassis: &Truck| {
        [-1.095, 1.095]
            .map(|x| [-0.21, 0.21].map(|dx| w.ground(chassis.point(v(x + dx, 0., 2.69)).flat()) + Y * 0.023))
    };
    let mut prev = axle(truck);
    for i in 1..=59 {
        let age = i as f32 * 0.079;
        let frame = t - age;
        if frame < 0. {
            break;
        }
        let now = axle(&Truck::at(w, frame));
        for ([a, b], [d, c]) in prev.into_iter().zip(now) {
            if a.distance_squared(d) < 0.0001 || a.distance_squared(s.cam.eye) > 70. * 70. {
                continue;
            }
            let color = shade(0x055f7185, 1. + smooth(3.3, 4.6, age) * 0.56);
            s.moving.quad_n([a, b, c, d], Y, color);
        }
        prev = now;
    }
}

pub(super) fn draw(s: &mut Scene, w: &World, g: &Game) {
    let opening = g.run.opening;
    let t = g.run.seconds;
    let riding = opening == Opening::Truck;
    let home = SITES[HOME].pos;
    if s.cam.eye.flat().distance_squared(home) > 490. * 490. {
        return;
    }
    let time = if riding { t } else { DISEMBARK };
    let truck = Truck::at(w, time);
    let distance = truck.pos.distance(s.cam.eye);
    if opening.convoy() && distance < 87. {
        skid(s, w, &truck, time);
    }
    if distance < 238. {
        let hit = !riding || t >= IMPACT;
        let spin = (home.y - truck.pos.z) / 0.62;
        s.moving.at(truck.pos, truck.rotation, |m| chassis(m, spin, hit, distance < 59.));
        if hit {
            if opening.convoy() || opening == Opening::Captain {
                s.flame(truck.point(v(0.31, 1.664, -3.12)), 1.64);
                s.flame(truck.point(v(-0.19, 2.39, -1.59)), 1.14);
            }
        } else {
            s.light(truck.point(v(0., 1.46, -7.32)), 11., v(6.9, 4.5, 1.84));
        }
        if riding {
            let lamp = truck.point(v(-0.2, 2.76, 2.71));
            s.light(lamp, 4.7, v(2.67, 1.27, 0.44));
            s.light(truck.point(v(0.36, 2.79, -0.11)), 3.6, v(0.25, 1.29, 1.34));
            for side in [-1., 1.] {
                s.glow(truck.point(v(side * 0.83, 2.12, -0.44)), 0.79, v(1.81, 0.53, 0.089));
            }
        }
    }
    if opening != Opening::Stationed {
        crew(s, w, g, &truck);
    }
    for (id, offset) in WATCH_FIRES.into_iter().enumerate() {
        let p = w.ground(home + offset);
        if s.cam.eye.distance_squared(p) < 127. * 127. {
            watch_fire(s, p, opening.fire_lit(id));
        }
    }
}
