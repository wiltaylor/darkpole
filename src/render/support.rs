//! Tracked snowmobiles for the towns and the three-man Frostguard patrol.
//! Keep the ski runners, passengers and lights in the same terrain frame.
use super::{Scene, figures::Pose, mesh::*, models::rune, weapon};
use crate::{
    game::*,
    math::*,
    world::{COURIER_HULL, COURIER_YAW, HOME, SITES, World},
};
use glam::{Quat, Vec2, Vec3, vec2, vec3 as v};
use std::f32::consts::TAU;

const X: Vec3 = Vec3::X;
const Y: Vec3 = Vec3::Y;
const Z: Vec3 = Vec3::Z;
const ENAMEL: Paint = 0x03185a59;
const LAMP: Vec3 = v(0.24, 1.48, 1.37);

pub(super) fn enamel(id: usize) -> Paint {
    if id == 0 { 0x03a32228 } else { [0x034c7956, 0x03387fb0, 0x03c35b29, 0x0387719f][(id - 1) / 3] }
}

fn machine(m: &mut Mesh, travel: f32, close: bool, town: Option<usize>) {
    let paint = town.map_or(ENAMEL, enamel);
    // Caterpillar drive with sprung bogies and ribbed traction plates.
    m.rect(v(0., 0.253, 0.411), 0.584, 0.401, 1.85, BLACK);
    for j in 0..13 {
        let z = (j as f32 * 0.147 + travel.rem_euclid(0.147)) - 0.54;
        m.rect(v(0., 0.061, z), 0.644, 0.093, 0.087, IRON);
    }
    if close {
        for i in 0..5 {
            let p = v(0., 0.252, -0.37 + 0.39 * i as f32);
            m.tube(p - X * 0.309, p + X * 0.309, 0.189, 0.189, 9, IRON);
            m.tube(p - X * 0.33, p + X * 0.33, 0.104, 0.104, 8, BLACK);
            m.tube(p - X * 0.35, p + X * 0.35, 0.047, 0.047, 7, BRASS);
        }
    }
    m.rect(v(0., 0.522, 0.32), 0.891, 0.129, 2.396, IRON);
    m.rect(v(0., 0.644, 0.12), 0.448, 0.23, 2.375, paint);
    for f in SEATS {
        if town.is_some() && f < -0.51 {
            continue;
        }
        m.rect(v(0., 0.786, -f), 0.441, 0.143, 0.604, LEATHER);
        m.orb(v(0., 0.844, -f), v(0.216, 0.071, 0.284), 8, CLOTH);
    }
    // Reinforced prow, sloping engine cowl, headlamps and steering bar.
    m.rect(v(0., 0.653, -1.141), 0.872, 0.451, 0.935, BLACK);
    m.beam(v(0., 0.717, -1.64), v(0., 1.013, -0.805), 0.944, 0.163, paint);
    m.rect(v(0., 0.524, -1.596), 0.931, 0.088, 0.149, STEEL);
    m.rect(v(0., 0.774, -1.621), 0.516, 0.128, 0.067, WINDOW);
    m.rect(v(0., 0.901, -1.179), 0.952, 0.057, 0.046, GOLD);
    m.tube(v(0., 0.788, -0.941), v(0., 1.219, -0.868), 0.081, 0.046, 7, IRON);
    m.rect(v(0., 1.207, -0.864), 0.92, 0.053, 0.055, STEEL);
    for side in [-1., 1.] {
        let ski = v(side * 0.635, 0.069, -1.005);
        m.rect(ski, 0.193, 0.094, 1.291, BLACK);
        let tip = ski - Z * 0.639;
        m.beam(tip, tip - Z * 0.348 + Y * 0.194, 0.18, 0.092, IRON);
        m.tube(tip + Y * 0.039, tip - Z * 0.349 + Y * 0.238, 0.022, 0.026, 6, GOLD);
        for sign in [-1., 1.] {
            let strut = ski + Z * sign * 0.317;
            m.tube(strut, v(side * 0.244, 0.599, -1.139), 0.043, 0.059, 6, STEEL);
        }
        m.tube(ski, ski + v(-side * 0.201, 0.675, 0.), 0.066, 0.051, 6, BRASS);
        m.rect(v(side * 0.353, 1.211, -0.861), 0.229, 0.081, 0.086, LEATHER);
        m.rect(v(side * 0.453, 0.54, 0.22), 0.038, 0.041, 2.469, GOLD);
        let p = v(side * 0.362, 0.83, -1.523);
        m.tube(p, p - Z * 0.159, 0.118, 0.11, 9, BRASS);
        m.tube(p - Z * 0.16, p - Z * 0.18, 0.091, 0.091, 9, SOUL);
        m.rect(v(side * 0.384, 0.702, 1.191), 0.284, 0.344, 0.418, BLACK);
        m.rect(v(side * 0.384, 0.738, 1.412), 0.231, 0.079, 0.034, EVIL);
        m.rect(v(side * 0.384, 0.869, 1.191), 0.31, 0.046, 0.473, BRASS);
        if !close {
            continue;
        }
        m.at(v(side * 0.445, 0.688, -1.152), rotate_y(side * TAU * 0.25), |m| {
            m.rect(Vec3::ZERO, 0.841, 0.29, 0.039, paint);
            rune(m, -Z * 0.023, 0.13, GOLD);
            for j in 0..4 {
                let a = -X * (0.156 + j as f32 * 0.067) * side - Z * 0.03;
                m.beam(a - Y * 0.103, a + Y * 0.097 + X * side * 0.067, 0.034, 0.021, IRON);
            }
        });
    }
    if let Some(id) = town {
        // Roll of canvas, freight panniers and a tally for the home town.
        m.rect(v(0., 0.837, 0.941), 0.692, 0.317, 0.771, paint);
        m.rect(v(0., 0.999, 0.941), 0.729, 0.057, 0.799, IRON);
        let roll = v(0., 1.143, 0.99);
        m.tube(roll - X * 0.413, roll + X * 0.413, 0.151, 0.151, 10, LINEN);
        for side in [-1., 1.] {
            let strap = roll + X * side * 0.24;
            m.tube(strap - X * 0.038, strap + X * 0.038, 0.163, 0.163, 10, LEATHER);
            let bag = v(side * 0.406, 0.788, 0.553);
            m.rect(bag, 0.217, 0.381, 0.53, LEATHER);
            m.rect(bag + Y * 0.088, 0.244, 0.18, 0.562, paint);
            m.rect(bag + X * side * 0.125, 0.034, 0.089, 0.101, GOLD);
            m.beam(v(side * 0.28, 0.826, -1.62), v(side * 0.28, 1.106, -0.825), 0.053, 0.024, GOLD);
        }
        for j in 0..if id == 0 { 4 } else { (id - 1) % 3 + 1 } {
            let p = v(j as f32 * 0.083 - 0.13, 0.894, 1.343);
            m.beam(p, p - Y * 0.143 + X * 0.069, 0.045, 0.019, SOUL);
        }
    } else {
        m.tube(v(0., 0.873, 1.328), v(0., 1.082, 1.328), 0.181, 0.181, 8, CLOTH);
    }
    m.rect(v(0., 0.965, 1.474), 0.26, 0.091, 0.045, SOUL);
    m.tube(v(-0.427, 0.733, 1.155), v(-0.427, 1.982, 1.314), 0.024, 0.012, 6, BLACK);
    m.orb(v(-0.427, 1.982, 1.314), Vec3::splat(0.04), 6, SOUL);
}

// The town fleet shares a chassis. Add armour, runners, and the same
// gun assembly to the parked model and the motor pool turntable.
fn outfitted(m: &mut Mesh, id: usize, tier: Tier, close: bool) {
    machine(m, 0., close, Some(id));
    if tier == Tier::Rook {
        return;
    }
    let armour = match tier {
        Tier::Wolf => 0x03b0c6cd,
        Tier::Harrier => 0x03315c58,
        _ => 0x0359292e,
    };
    for side in [-1., 1.] {
        m.beam(v(side * 0.37, 0.846, -1.5), v(side * 0.37, 1.094, -0.87), 0.192, 0.066, armour);
        m.rect(v(side * 0.642, 0.136, -1.05), 0.148, 0.05, 1.18, armour);
        m.beam(v(side * 0.518, 0.98, 1.31), v(side * 0.518, 1.17, 0.73), 0.086, 0.45, armour);
        if tier == Tier::Wolf {
            m.tube(v(side * 0.503, 0.49, 0.163), v(side * 0.503, 0.58, 1.526), 0.083, 0.114, 9, STEEL);
            m.tube(v(side * 0.503, 0.58, 1.525), v(side * 0.503, 0.58, 1.54), 0.084, 0.084, 9, SOUL);
            continue;
        }
        m.rect(v(side * 0.467, 0.772, -1.08), 0.112, 0.381, 0.93, armour);
        m.rect(v(side * 0.494, 0.645, -1.08), 0.085, 0.051, 0.967, BRASS);
        if tier == Tier::Reaver {
            for j in 0..4 {
                let p = v(side * 0.526, 0.781, -1.379 + j as f32 * 0.178);
                m.tube(p, p + X * side * 0.129, 0.082, 0., 6, STEEL);
            }
            m.rect(v(side * 0.431, 0.667, -1.636), 0.29, 0.096, 0.154, BRASS);
        }
        if side > 0. || tier == Tier::Reaver {
            let base = v(side * 0.542, 1.154, -1.16);
            m.beam(v(side * 0.37, 0.734, -1.266), base, 0.127, 0.181, IRON);
            m.cyl(base - Y * 0.078, 0.08, 0.152, 9, BRASS);
            m.at(base, Quat::IDENTITY, |m| mounted_gun(m, side, 0., false));
        }
    }
}

pub(super) fn mounted_gun(m: &mut Mesh, side: f32, heat: f32, flash: bool) {
    m.rect(Vec3::ZERO, 0.188, 0.19, 0.557, BLACK);
    m.rect(Y * 0.087, 0.213, 0.08, 0.463, IRON);
    m.rect(Z * 0.28, 0.191, 0.184, 0.031, BRASS);
    m.rect(Z * 0.306, 0.139, 0.051, 0.036, if heat > 0.72 { EVIL } else { SOUL });
    m.rect(X * side * 0.16 - Y * 0.05, 0.17, 0.202, 0.267, STEEL);
    m.rect(X * side * 0.16 + Y * 0.051, 0.19, 0.021, 0.284, BRASS);
    m.tube(-Z * 0.232, -Z * 0.936, 0.075, 0.052, 10, STEEL);
    for j in 0..6 {
        let z = -Z * (0.297 + j as f32 * 0.074);
        m.tube(z, z - Z * 0.034, 0.09, 0.09, 10, if heat > 0.7 { EVIL } else { IRON });
    }
    m.tube(-Z * 0.847, -Z * 1.027, 0.088, 0.077, 9, BLACK);
    m.tube(-Z * 0.949, -Z * 0.977, 0.086, 0.086, 9, BRASS);
    if flash {
        m.orb(-Z * 1.075, v(0.093, 0.093, 0.206), 7, WINDOW);
        for d in [X, -X, Y, -Y] {
            m.tube(-Z * 1.081, -Z * 1.216 + d * 0.208, 0.05, 0., 5, WINDOW);
        }
    }
}

pub fn machine_preview(aspect: f32, time: f32, id: usize, tier: Tier) -> Scene {
    super::bench::studio(aspect, time, vec2(226., 40.), |m, center| {
        let spin = 2.286 + (time * 0.47).sin() * 0.265;
        let transform = glam::Mat4::from_scale_rotation_translation(
            Vec3::splat(0.401),
            Quat::from_rotation_x(0.246) * rotate_y(spin),
            center,
        );
        m.with(transform, |m| m.at(v(0., -0.86, 0.29), Quat::IDENTITY, |m| outfitted(m, id, tier, true)));
    })
}

// A stripped courier machine lies half buried beyond the fortress wall.
// The loose starter is the only part that can be salvaged.
fn wreck(s: &mut Scene, w: &World, stage: ColdStart) {
    let at = ColdStart::Searching.target();
    if at.distance_squared(s.cam.eye.flat()) > 132. * 132. {
        return;
    }
    let pos = w.ground(at);
    let hull = w.ground(SITES[HOME].pos + COURIER_HULL) - Y * 0.14;
    let rot = rotate_y(COURIER_YAW) * Quat::from_rotation_z(0.91) * Quat::from_rotation_x(0.23);
    s.moving.at(hull, rot, |m| machine(m, 0., hull.distance(s.cam.eye) < 34., None));
    if matches!(stage, ColdStart::Available | ColdStart::Searching) {
        s.moving.at(pos, rotate_y(-0.38), |m| {
            m.rect(Y * 0.143, 0.79, 0.33, 0.59, BLACK);
            m.rect(Y * 0.265, 0.82, 0.056, 0.61, BRASS);
            m.rect(Y * 0.325, 0.71, 0.109, 0.53, IRON);
            m.tube(v(-0.29, 0.49, 0.), v(0.29, 0.49, 0.), 0.16, 0.16, 10, 0x04b45b3c);
            for x in [-0.27, -0.11, 0.11, 0.27] {
                m.tube(v(x - 0.03, 0.49, 0.), v(x + 0.03, 0.49, 0.), 0.186, 0.186, 10, GOLD);
            }
            for x in [-0.19, 0., 0.19] {
                m.tube(v(x - 0.028, 0.49, 0.), v(x + 0.028, 0.49, 0.), 0.167, 0.167, 10, WINDOW);
            }
        });
        if stage == ColdStart::Searching {
            let light = pos + Y * 0.76;
            s.glow(light, 0.47, v(1.18, 0.59, 0.12));
            s.light(light, 3.1, v(1.82, 0.79, 0.21));
        }
    }
}

// The ski guides and brass inlay stay behind when the machine leaves.
// Keep the surface flush so a driver can approach from either side.
fn service_bay(m: &mut Mesh, light: Paint) {
    for j in 0..15 {
        let z = (j as f32 - 7.) * 0.31;
        let wood = if j % 3 == 0 { PLANK } else { TIMBER };
        m.rect(v(0., 0.007, z), 2.46, 0.064, 0.3, wood);
    }
    for sign in [-1., 1.] {
        let x = sign * 1.105;
        m.rect(v(x, 0.045, 0.), 0.214, 0.04, 4.72, IRON);
        m.rect(v(x, 0.069, 0.), 0.044, 0.016, 3.86, BRASS);
        for z in [-2.09, 2.09] {
            m.rect(v(x, 0.071, z), 0.28, 0.066, 0.4, BLACK);
            m.rect(v(x, 0.111, z), 0.198, 0.044, 0.317, GOLD);
            m.rect(v(x, 0.14, z), 0.134, 0.036, 0.246, light);
        }
        for z in [-1.46, -0.96, 0.96, 1.46] {
            m.beam(v(x - 0.065, 0.086, z), v(x + 0.065, 0.086, z), 0.04, 0.016, STEEL);
        }
    }
    m.at(Y * 0.072, Quat::from_rotation_x(-TAU / 4.), |m| rune(m, Vec3::ZERO, 0.67, GOLD));
}

pub(super) fn parked(s: &mut Scene, w: &World, g: &Game) {
    wreck(s, w, g.run.cold_start);
    for bay in &w.motor_pools {
        if bay.pos.distance_squared(s.cam.eye) <= 74. * 74. {
            let light = if !g.run.free[bay.site] {
                EVIL
            } else if g.run.cold_start.complete() {
                SOUL
            } else {
                WINDOW
            };
            s.moving.at(bay.pos, rotate_y(bay.yaw), |m| service_bay(m, light));
        }
    }
    for (id, ground, yaw) in g.run.parked_machines(w) {
        let d = ground.distance(s.cam.eye);
        if d > 128. {
            continue;
        }
        let normal = (-w.terrain.slope(ground.flat())).at(1.).normalize();
        let rot = Quat::from_rotation_arc(Y, normal) * rotate_y(yaw);
        s.moving.at(ground, rot, |m| outfitted(m, id, g.run.fleet[id].tier, d < 34.));
        if d < 54. {
            let lamp = ground + rot * v(0., 0.83, -1.74);
            s.light(lamp, 4.3, v(1.41, 1.06, 0.71));
            s.glow(lamp, 0.48, v(0.83, 0.53, 0.24));
            s.glow(ground + rot * v(-0.427, 1.982, 1.314), 0.41, LAMP);
        }
    }
}

fn powder(s: &mut Scene, pos: Vec3, rot: Quat, team: &Squad) {
    let speed = team.speed();
    let spray = (0.12 * speed).min(1.);
    if speed < 0.2 {
        return;
    }
    // Eject powder from the belt and the two runners. A curtain of blowing
    // snow masks the far end of the route when the team appears and leaves.
    let mut rng = Rng::new(770);
    for i in 0..86 {
        let t = (rng.unit() + s.cam.time * 1.47).fract();
        let x = rng.range(-1., 1.);
        let rear = i % 3 == 0;
        let z = if rear { 1.1 } else { -0.44 };
        let side = if rear { x * 0.27 } else { x.signum() * 0.65 };
        let drift = v(side + x * t * 1.7, 0.13 + (t * 3.1).sin() * rng.range(0.11, 1.), z + speed * t * 0.54);
        let a = pos + rot * drift;
        let r = (0.112 + t * 0.55) * spray;
        s.sprite(a, vec2(r, r * 0.89), v(0.59, 0.74, 0.83).extend(0.46 * (1. - t)), 1.37, x, false);
    }
}

fn riders(w: &World, g: &Game, s: &mut Scene, team: &Squad, base: Vec3, rot: Quat) {
    for (i, guard) in team.guards.iter().enumerate() {
        let walk = team.on_foot(i);
        let seat = base + rot * v(0., 0.219, -SEATS[i]);
        let dest = guard.post;
        let mut pos = seat.lerp(dest, walk);
        let mut yaw = team.yaw();
        let moving = walk > 0. && walk < 1.;
        let jumping = (walk * 2.).min(1.);
        if moving {
            let air = (jumping * TAU * 0.5).sin();
            pos.y = mix(seat.y, w.height(pos.flat()), jumping) + air * 0.28;
            let outward = bearing((dest - seat).flat());
            let towards = if team.phase() == Phase::Leaving { outward + TAU * 0.5 } else { outward };
            yaw += wrap(towards - yaw) * jumping;
        }
        yaw += wrap(guard.yaw - yaw) * smooth(0.72, 1., walk);
        let d = pos.distance(s.cam.eye);
        if d < 0.88 {
            continue;
        }
        let mut pose = Pose::idle(Kind::Musketeer, pos, yaw, s.cam.time);
        pose.ally = true;
        pose.guard = true;
        pose.seed = i;
        pose.far = d > 32.;
        pose.riding = 1. - jumping;
        pose.step = walk * seat.distance(dest) * 3.81;
        pose.pace = if moving { jumping * smooth(1., 0.86, walk) } else { 0. };
        if team.phase() == Phase::Covering {
            pose.duck = smooth(0., 0.39, guard.pinned);
            pose.hurt = guard.hurt * 2.1;
            if let Some(a) = guard.target.and_then(|id| g.actors.get(id)) {
                let delta = a.center() - (pos + Y * 1.24);
                pose.elevation = delta.y.atan2(delta.flat().length()).clamp(-0.58, 0.56);
                pose.cast = 1.;
            }
            if guard.flash > 0. {
                let tip = guard.muzzle();
                s.light(tip, 4.3, v(4.1, 1.39, 0.39));
                s.glow(tip, 0.72, v(2.76, 0.83, 0.186));
            }
        }
        if pose.riding > 0. {
            let tilt = rot * rotate_y(-team.yaw());
            let origin = pose.pos;
            pose.pos = Vec3::ZERO;
            s.moving.at(origin, Quat::IDENTITY.slerp(tilt, pose.riding), |m| pose.draw(m));
        } else {
            pose.draw(&mut s.moving);
        }
    }
}

fn transport(s: &mut Scene, w: &World, g: &Game, team: &Squad) {
    let p = team.vehicle();
    let d = p.distance(s.cam.eye.flat());
    if d > 318. {
        return;
    }
    let ground = w.ground(p);
    let normal = (-w.terrain.slope(p)).at(1.).normalize();
    let rot = Quat::from_rotation_arc(Y, normal) * rotate_y(team.yaw());
    let travel = p.distance(team.landing.mark);
    s.moving.at(ground, rot, |m| machine(m, travel, d < 34., None));
    riders(w, g, s, team, ground, rot);
    for side in [-1., 1.] {
        let lamp = ground + rot * v(side * 0.362, 0.83, -1.73);
        s.glow(lamp, 0.53, LAMP * 0.63);
    }
    let lamp = ground + rot * v(0., 0.82, -1.71);
    s.light(lamp, 4.2, LAMP * 0.7);
    if team.phase() != Phase::Covering {
        s.glow(lamp, 0.72, v(0.84, 0.51, 0.29));
        s.light(lamp - rot * Z * 3.4, 8., v(2.15, 1.74, 1.23));
        powder(s, ground, rot, team);
        let whiteout = smooth(0.71, 1., travel / team.landing.lane.length());
        if whiteout > 0. {
            let far = w.ground(team.landing.mark + team.landing.lane);
            let mut rng = Rng::new(112);
            for _ in 0..26 {
                let cloud = far + rng.sphere(2.54) + Y * rng.range(0.2, 1.47);
                let size = rng.range(2., 4.2);
                s.sprite(
                    cloud,
                    vec2(size * 1.7, size),
                    v(0.31, 0.43, 0.54).extend(0.69 * whiteout),
                    2.,
                    0.,
                    false,
                );
            }
        }
    }
}

fn marker(s: &mut Scene, w: &World, landing: Landing) {
    let t = s.cam.time;
    let p = w.ground(landing.mark);
    let pulse = (t * 5.).sin() * 0.5 + 0.5;
    let ground = |d: Vec2| w.ground(landing.mark + d) + Y * 0.064;
    // Broken ring lies on the ground, including across triangle edges.
    let scale = 1.85 + 0.12 * pulse;
    for i in 0..48 {
        if i % 12 < 2 {
            continue;
        }
        let angle = i as f32 * TAU / 48. + t * 0.34;
        let a = ground(heading(angle) * scale);
        let b = ground(heading(angle + TAU / 48.) * scale);
        s.moving.beam(a, b, 0.045, 0.047, SOUL);
    }
    let dir = landing.lane.normalize();
    for j in 0..3 {
        let p = dir * (2.22 + j as f32 * 0.52 - (t * 1.42).fract() * 0.52);
        for side in [-1., 1.] {
            let q = p + dir * 0.27 + dir.perp() * side * 0.38;
            s.moving.beam(ground(p), ground(q), 0.054, 0.064, SOUL);
        }
    }
    s.light(p + Y * 0.58, 3.1, LAMP * (1.34 + pulse));
    s.glow(p + Y * 0.149, 1.07, LAMP);
    for j in 0..12 {
        let h = (j as f32 * 0.382 + t * 0.74).fract();
        let offset = heading(j as f32 * 2.4 + t) * (0.42 + h * 0.64);
        s.sprite(p + offset.at(h * 2.36), vec2(0.013, 0.181), LAMP.extend(1. - h), 1.24, 0., true);
    }
}

pub fn draw(s: &mut Scene, w: &World, g: &Game) {
    if let Some(laser) = g.hands.laser {
        // The hands have their own fixed FOV. Unproject the emitter into
        // world space so the beam stays on the lens at any zoom and FOV.
        let f = (s.cam.fov * 0.5).tan() / (super::scene::HAND_FOV * 0.5).tan();
        let source = weapon::emitter(g) * v(f, f, 1.);
        let start = s.cam.view().inverse().transform_point3(source);
        let dist = laser.point.distance(s.cam.eye);
        let end = laser.point - s.cam.forward() * 0.021;
        let (ink, color) = if let Ok(landing) = laser.landing {
            marker(s, w, landing);
            (SOUL, LAMP)
        } else {
            (EVIL, v(1.9, 0.126, 0.02))
        };
        if dist > 0.7 {
            s.moving.tube(start, end, 0.00169 * f, 0.0029 + dist * 0.00086, 5, ink);
            s.glow(start, 0.102, color * 0.56);
        }
        if dist < BEACON_RANGE - 0.01 {
            s.glow(end, 0.19 + dist * 0.014, color);
            s.moving.orb(end, Vec3::splat(0.022 + dist * 0.0019), 7, ink);
        }
    }
    if let Some(team) = &g.run.squad {
        if team.phase() == Phase::Inbound && team.speed() > 1.4 {
            marker(s, w, team.landing);
        }
        transport(s, w, g, team);
    }
}
