use super::{Camera, Scene, figures::Pose, mesh::*, weapon};
use crate::{game::*, math::*, world::*};
use glam::{Vec2, Vec3, vec2, vec3 as v, vec4};
use std::f32::consts::{PI, TAU};

pub fn camera(g: &Game, aspect: f32, fov: f32, shake: f32) -> Camera {
    let eye = g.eye();
    let h = &g.hands;
    let mut cam = Camera::new(eye, aspect);
    let t = g.run.seconds;
    let shake = g.shake * shake;
    cam.yaw = g.run.yaw + shake * (t * 85.).sin() * 0.028;
    cam.pitch = g.run.pitch + h.recoil + shake * (t * 67.).cos() * 0.041;
    cam.pitch = cam.pitch.clamp(-1.551, 1.551);
    cam.roll = shake * (t * 128.).cos() * 0.045
        + if g.motion.mounted {
            h.sway.x * 2.41
        } else if g.motion.gliding {
            h.sway.x * 3.62 + (t * 1.83).sin() * 0.013
        } else {
            g.motion.slide * 0.067
        };
    if g.run.opening == Opening::Truck {
        let skid = smooth(IMPACT, IMPACT + 1.69, t) * smooth(DISEMBARK, IMPACT + 1.72, t);
        cam.roll += skid * -0.112;
        cam.pitch -= skid * 0.074;
    }
    let boost = if g.motion.mounted { g.speed() * 0.19 } else { g.motion.sway * 2.5 };
    cam.fov = 2. * (((fov + boost).to_radians() * 0.5).tan() / g.zoom()).atan();
    cam.hurt = g.hurt * 1.53;
    cam.threat = 1. - smooth(0., 42., g.run.hp);
    cam.storm = g.storm;
    cam.time = t;
    cam.win = if g.run.free[CITADEL] { 1. } else { 0. };
    cam
}

pub fn title(w: &World, time: f32, aspect: f32) -> Scene {
    let base = SITES[CITADEL].pos;
    let p = base + vec2(8., 31.);
    let floor = w.height(p);
    let mut cam = Camera::new(p.at(floor + 3.06), aspect);
    cam.yaw = 0.19 + 0.009 * (time * 0.27).sin();
    cam.pitch = 0.128 + 0.006 * (time * 0.32).sin();
    cam.time = time;
    cam.fov = 46f32.to_radians();
    let f = heading(cam.yaw);
    let r = f.perp();
    let pos = (p + f * 4.61 + r * (0.842 * aspect)).at(floor);
    let yaw = bearing(p - pos.flat()) + 0.32 + (time * 0.47).sin() * 0.044;
    cam.exposure = 0.74;
    let mut scene = Scene::new(cam);
    scene.landscape(w, &[false; SITE_COUNT]);
    let king = Pose::idle(Kind::Santa, pos, yaw, time);
    king.draw(&mut scene.moving);
    let face = pos + v(0., 3.68, 0.);
    scene.light(face + v(-1.47, 0.41, 1.31), 4.21, v(0.68, 0.89, 1.13));
    scene.light(face + v(1.34, 0.46, -1.36), 4.9, v(8.2, 0.48, 0.12));
    scene.light(face + v(0.28, -1.71, 0.95), 3.1, v(0.51, 0.046, 0.023));
    scene.snowfall();
    let mut rng = Rng::new(9842);
    for j in 0..140 {
        let d = rng.offset(3.78);
        let life = (rng.unit() + time * 0.066).fract();
        let q = pos + d.at(0.4 + life * 6.2) + Vec3::X * (life * 4.1 + j as f32 * 3.58).sin() * 0.57;
        scene.sprite(q, vec2(0.005, 0.012), vec4(4., 0.45, 0.086, 1. - life), 1.4, -0.57, true);
    }
    scene
}

pub fn conversation(w: &World, g: &Game, camera: Camera, time: f32, index: usize) -> Scene {
    let ally = &w.allies[index];
    let pos = w.ground(ally.pos);
    let face = (SITES[ally.site].pos - ally.pos).normalize();
    let eye = pos + (face * 1.98).at(1.48);
    let mut cam = Camera::new(eye, camera.aspect);
    cam.fov = 39f32.to_radians();
    cam.yaw = bearing(-face) + (0.49 * camera.aspect.min(16. / 9.) * (cam.fov * 0.5).tan()).atan();
    cam.pitch = -0.112;
    cam.time = time;
    cam.quality = camera.quality;
    cam.win = camera.win;
    cam.exposure = camera.exposure;
    let mut scene = Scene::new(cam);
    scene.landscape(w, &g.run.free);
    friendly(&mut scene, pos, index, super::townsfolk::Resident::get(w, index));
    let side = face.perp().at(0.);
    scene.light(eye + side * 1.19 + Vec3::Y * 0.46, 4.2, v(2.5, 1.11, 0.62));
    scene.light(pos - side * 0.96 - face.at(-1.85) * 0.72, 2.6, v(0.46, 1.26, 1.64));
    scene.snowfall();
    scene
}

pub fn play(w: &World, g: &Game, cam: Camera) -> Scene {
    let mut s = Scene::new(cam);
    s.landscape(w, &g.run.free);
    super::ravens::flock(&mut s, w, &g.run.free);
    escort(w, g, &mut s);
    super::tithe::draw(&mut s, w, g);
    super::support::draw(&mut s, w, g);
    super::convoy::draw(&mut s, w, g);
    let eye = cam.eye;
    let t = cam.time;
    let sight = if g.zoom() > 1.8 { SIGHT_RANGE + 2. } else { 318. };
    for (id, pt) in w.near_points(eye.flat(), sight) {
        if pt.pos.distance_squared(eye) > 196. * 196.
            && !matches!(pt.kind, PointKind::Alarm(_) | PointKind::Barrel | PointKind::Seal(_))
        {
            continue;
        }
        if let PointKind::Quest(i) = pt.kind {
            super::barrows::objective(&mut s, *pt, i, g.run.used.contains(&id));
            continue;
        }
        if g.run.used.contains(&id) {
            continue;
        }
        if pt.kind == PointKind::Seal(CITADEL)
            && let Some(heart) = g.run.heart
        {
            super::heart::draw(&mut s, heart_pos(w), heart);
            continue;
        }
        let model = match pt.kind {
            PointKind::Prisoner(n) => {
                let mut captive = Pose::idle(Kind::Musketeer, pt.pos, pt.yaw, t);
                captive.seed = n;
                captive.ally = true;
                captive.bound = true;
                captive.far = pt.pos.distance(eye) > 26.;
                captive.draw(&mut s.moving);
                let lamp = pt.pos + Vec3::Y * 2.89;
                s.light(lamp + Vec3::Z * 0.85, 6.4, v(0.81, 2.54, 2.16));
                s.glow(lamp, 2., v(0.14, 0.67, 0.69));
                continue;
            }
            PointKind::Ladder | PointKind::Quest(_) => continue,
            PointKind::Fire => Model::Fire,
            PointKind::Relic => Model::Idol,
            PointKind::Cache => Model::Chest,
            PointKind::Herb => Model::Herb,
            PointKind::Barrel => Model::Keg,
            PointKind::Alarm(i) => {
                if g.run.free[i] {
                    continue;
                }
                Model::Alarm
            }
            PointKind::Seal(i) if g.run.free[i] => Model::Beacon,
            PointKind::Seal(i) => {
                if !g.run.open(i) {
                    let c = pt.pos + Vec3::Y * 2.9;
                    for k in 0..3 {
                        let a = t * 0.45 + k as f32 * TAU / 3.;
                        s.moving.hoop(c, v(a.cos(), 0.451, a.sin()), 3.54, 0.057, 38, EVIL);
                    }
                }
                Model::Bell
            }
        };
        if pt.kind == PointKind::Cache && w.letters.contains(&id) && pt.pos.distance_squared(eye) < 51. * 51. {
            super::hearth::envelope(&mut s.moving, pt.pos + Vec3::Y * 0.84, pt.yaw - 0.21);
        }
        s.object(Prop::new(model, pt.pos, pt.yaw, 1.));
    }
    super::support::parked(&mut s, w, g);
    super::outfitter::shops(&mut s, w, g);
    for elf in &g.escaping {
        if elf.pos.distance_squared(eye) < 124. * 124. {
            let mut pose = Pose::idle(Kind::Musketeer, elf.pos, elf.yaw, t);
            pose.ally = true;
            pose.unarmed = true;
            pose.seed = elf.id;
            pose.step = elf.stride;
            pose.pace = elf.pace;
            pose.far = elf.pos.distance(eye) > 28.;
            pose.draw(&mut s.moving);
        }
    }
    for (n, &pos) in w.shelters.iter().enumerate() {
        if pos.distance_squared(eye) < 124. * 124.
            && let Some(id) = g.returned(w, n)
        {
            let mut pose = Pose::idle(Kind::Musketeer, pos, bearing(eye.flat() - pos.flat()), t);
            pose.ally = true;
            pose.unarmed = true;
            pose.seed = id;
            pose.far = pos.distance(eye) > 28.;
            pose.draw(&mut s.moving);
        }
    }
    for (i, ally) in w.allies.iter().enumerate() {
        if g.run.free[ally.site] && ally.pos.distance_squared(eye.flat()) < 124. * 124. {
            friendly(&mut s, w.ground(ally.pos), i, super::townsfolk::Resident::get(w, i));
        }
    }
    for (i, site) in SITES.iter().enumerate().skip(1) {
        if !g.run.free[i] || site.pos.distance(eye.flat()) > 132. {
            continue;
        }
        let yaw =
            w.near_points(site.pos, 1.).find(|(_, p)| p.kind == PointKind::Seal(i)).map_or(0., |(_, p)| p.yaw);
        let f = heading(yaw);
        let r = f.perp();
        for (j, (x, z)) in [(4.6, 4.1), (-3.2, -9.4), (3.2, -23.)].into_iter().enumerate() {
            let p = w.safe_pos(site.pos + r * x + f * z, 0.45);
            friendly(&mut s, w.ground(p), i + j, None);
        }
        // A sentry walks the lane. The short pauses at either end are part
        // of their stride cycle, so there is no foot sliding during turns.
        let phase = t * 0.223 + i as f32 * 1.3;
        let pos = w.ground(site.pos + r * 2.7 + f * (phase.sin() * 7.7 + 1.4));
        let mut guard = Pose::idle(Kind::Musketeer, pos, yaw + PI * smooth(0.12, -0.12, phase.cos()), t);
        guard.ally = true;
        guard.seed = i + 21;
        guard.far = pos.distance(eye) > 28.;
        guard.pace = phase.cos().abs() * 0.94;
        guard.step = phase.sin() * 29.;
        guard.draw(&mut s.moving);
    }
    if let Some(a) = g.scout.as_ref().filter(|a| a.visible() && a.pos.distance(eye) > 0.98) {
        let mut pose = Pose::idle(Kind::Musketeer, a.pos, a.yaw, t);
        pose.ally = true;
        pose.seed = g.run.scout.unwrap_or(0);
        pose.far = a.pos.distance(eye) > 32.;
        pose.step = a.stride;
        pose.pace = a.pace;
        pose.fallen = if a.down() { 1. } else { 0. };
        pose.hurt = a.hurt * 3.;
        if a.aiming {
            pose.cast = 1.;
            if a.cooldown > 1.11 {
                let muzzle = a.eye() + heading(a.yaw).at(-0.052) * 1.12;
                s.light(muzzle, 3.4, v(2.47, 1.25, 0.56));
                s.glow(muzzle, 0.47, v(1.37, 0.71, 0.23));
            }
        }
        pose.draw(&mut s.moving);
    }
    let facing = cam.forward();
    for &id in &g.active {
        let a = &g.actors[id];
        let kind = a.kind;
        let d = a.pos - eye;
        let dist = d.length();
        if d.dot(facing) < -4. || !a.enabled || a.looted || dist > sight && a.tagged <= 0. {
            continue;
        }
        if a.hp <= 0. && a.death_age > 190. {
            continue;
        }
        if let Some(site) = a.group.site()
            && (!g.run.open(site) || g.run.free[site])
        {
            continue;
        }
        let mut pose = Pose::idle(kind, a.pos, a.yaw, t);
        pose.seed = id;
        pose.hal = a.hal;
        pose.fallen = a.death_age;
        pose.quarry = a.quarry();
        if let Some(r) = a.quarry()
            && a.alive()
        {
            super::quarry::aura(&mut s, a, r);
        }
        pose.pace = if a.moving { (a.speed / kind.speed()).min(1.) } else { 0. };
        pose.step = a.stride;
        pose.cast = a.cast();
        pose.hurt = a.flash * 8.8;
        pose.far = dist > 32. * g.zoom().min(4.);
        pose.draw(&mut s.moving);
        if a.alive() {
            if g.warded(id) {
                let pulse = 0.076 + a.flash * 0.38;
                for j in 0..3 {
                    let r = t * 0.62 + j as f32 * TAU / 3.;
                    s.moving.hoop(
                        a.center(),
                        v(r.cos(), 0.4, r.sin()),
                        kind.height() * 0.76,
                        pulse,
                        29,
                        ARCANE,
                    );
                }
                if a.flash > 0. {
                    s.glow(a.center(), 6.37, v(0.58, 0.42, 3.1) * a.flash * 3.);
                }
            }
            let pos = a.head();
            let glow = match kind {
                Kind::Revenant(b) => super::warbands::aura(&mut s, w, a, b),
                Kind::Matron | Kind::Rimeguard => v(0.16, 0.92, 1.44),
                Kind::Cantor => v(0.94, 0.41, 1.98),
                _ => v(1.81, 0.04, 0.013),
            };
            if kind == Kind::Powderman && dist < 52. {
                s.glow(pos + Vec3::Y * 0.27, 1.41, v(0.81, 0.19, 0.01));
            }
            if !kind.wild() && dist < 76. {
                let p = pos + heading(a.yaw).at(0.) * kind.height() * 0.133;
                s.glow(p, kind.height() * 0.138, glow * 0.46);
            }
            if a.windup > 0. {
                s.glow(pos + Vec3::Y * kind.height() * 0.31, 0.42, glow);
                s.light(pos, 3., glow);
            }
            if a.burn > 0. {
                s.flame(a.pos + Vec3::Y * 0.35, 0.89);
            }
            if a.slow > 0. {
                s.glow(a.center(), 1.61, v(0.15, 0.51, 0.83));
            }
            if kind.boss() {
                s.light(a.center() + heading(a.yaw).at(0.) * 1.83, 7.4, glow * 1.83);
            }
        } else if !kind.wild() {
            s.object(Prop::new(Model::Blood, a.pos, a.yaw, 0.67));
        }
    }
    for ride in &g.processions {
        super::sleigh::draw(&mut s, w, ride);
    }
    // Only predict to first contact. The projectile can then bounce before the fuse expires.
    if g.hands.throw == PIN {
        let grenade = g.throwable(w);
        let mut p = grenade.pos;
        for step in 1..=32 {
            let dt = step as f32 * grenade.life / 32.;
            let dest = grenade.pos + grenade.velocity * dt - Vec3::Y * (0.5 * GRENADE_GRAVITY * dt * dt);
            let dir = (dest - p).normalize_or_zero();
            let r = w.ray(p, dir, dest.distance(p));
            let contact = r < dest.distance(p) - 0.0001;
            let q = p + dir * (r - 0.055).max(0.);
            let pulse = 0.59 + 0.34 * (t * 14. - step as f32).sin();
            if contact || step == 32 {
                s.moving.hoop(q, dir, 0.32, 0.054, 12, WINDOW);
                s.glow(q, 1.48, v(0.92, 0.26, 0.034));
                break;
            }
            let size = 0.008 + 0.002 * dt * 25.;
            s.moving.orb(q, Vec3::splat(size), 5, WINDOW);
            s.glow(q, size * 6., v(1.46, 0.61, 0.13) * pulse);
            p = dest;
        }
    }
    for p in &g.projectiles {
        if p.kind == Missile::Stone {
            s.moving.at(p.pos, glam::Quat::from_rotation_x(p.life * 12.), weapon::stone);
            continue;
        }
        if p.kind == Missile::Bait {
            s.moving.at(p.pos, glam::Quat::from_rotation_z(p.life * 13.), weapon::bait);
            continue;
        }
        if p.kind == Missile::Saw {
            let rot = glam::Quat::from_rotation_arc(Vec3::Z, p.velocity.normalize_or_zero());
            s.moving.at(p.pos, rot, |m| super::specialists::saw(m, t, false));
            s.glow(p.pos, 0.64, v(1.41, 0.22, 0.046));
            continue;
        }
        if matches!(p.kind, Missile::Harpoon | Missile::Chime) {
            let dir = p.velocity.normalize_or_zero();
            if p.kind == Missile::Harpoon {
                s.moving.tube(p.pos, p.pos - dir * 1.33, 0.049, 0.04, 6, IRON);
                s.moving.tube(p.pos - dir * 0.28, p.pos + dir * 0.17, 0.146, 0., 4, SOUL);
                for i in 0..4 {
                    s.moving.hoop(p.pos - dir * (0.47 + i as f32 * 0.18), dir, 0.055, 0.026, 6, SOUL);
                }
                s.glow(p.pos, 0.87, v(0.11, 1.59, 1.36));
            } else {
                for i in 0..3 {
                    s.moving.hoop(
                        p.pos - dir * i as f32 * 0.39,
                        dir,
                        0.27 + i as f32 * 0.09,
                        0.038,
                        16,
                        ARCANE,
                    );
                }
                s.glow(p.pos, 0.79, v(0.81, 0.46, 2.14));
            }
            continue;
        }
        let (color, r) = match p.kind {
            Missile::Grenade => (v(2.4, 0.52, 0.17), 0.083),
            Missile::Ice => (v(0.21, 1.69, 3.6), 0.142),
            Missile::Shell | Missile::Ember => (v(3.95, 0.35, 0.074), 0.187),
            Missile::Round => (v(3.74, 2.35, 0.2), 0.046),
            _ => (v(2.24, 0.04, 0.03), 0.147),
        };
        if p.kind == Missile::Grenade {
            s.moving.at(p.pos, glam::Quat::from_rotation_x(p.life * 21.), weapon::grenade);
        } else {
            s.moving.orb(p.pos, Vec3::splat(r), 6, if p.kind == Missile::Ice { SOUL } else { FIRE });
        }
        s.glow(p.pos, r * 6.8, color);
        s.light(p.pos, r * 24., color * 1.54);
        if p.kind != Missile::Grenade {
            s.moving.tube(
                p.pos,
                p.pos - p.velocity.normalize_or_zero() * 0.81,
                r * 0.71,
                0.,
                5,
                if p.kind == Missile::Ice { SOUL } else { EVIL },
            );
        }
    }
    for h in &g.hazards {
        let (c, light) = match h.element {
            Element::Ice => (SOUL, v(0.12, 1.5, 3.)),
            Element::Fire => (EVIL, v(3.2, 0.07, 0.06)),
            Element::Spores => (0x1092be3a, v(0.42, 0.85, 0.039)),
        };
        let r = h.radius;
        let p = h.pos + Vec3::Y * 0.103;
        s.moving.hoop(p, Vec3::Y, (r * h.remaining / h.duration).max(0.15), 0.067, 28, c);
        // The following pulses share this cloud. Only the next one
        // needs lighting and motes. Each still has a timing ring.
        if h.element == Element::Spores && h.duration > SPORE_DELAY && h.remaining > SPORE_INTERVAL {
            continue;
        }
        s.moving.hoop(p, Vec3::Y, r, 0.143, 36, c);
        for i in 0..10 {
            let q = p + heading(t + i as f32 * TAU / 10.).at(0.) * r;
            if h.element == Element::Spores {
                let a = (t * 0.5 + i as f32 * 0.31 + h.duration).fract();
                let q = q.lerp(p, a * 0.47) + Vec3::Y * a * 1.56;
                s.moving.orb(q, Vec3::splat(0.059), 4, c);
                s.glow(q, 1.53, light * (0.14 * (a * PI).sin()));
            } else {
                s.moving.frustum(q, 0.91, 0.108, 0., 4, c);
            }
        }
        s.light(p + Vec3::Y * 0.85, r, light);
    }
    for p in &g.particles {
        let a = p.life / p.max;
        s.sprite(p.pos, Vec2::splat(p.radius * a.sqrt()), p.color.extend(a), 1.44, 0., true);
    }
    for casing in &g.casings {
        if casing.pos.distance_squared(eye) > 16. * 16. {
            continue;
        }
        let axis = glam::Quat::from_axis_angle(v(0.71, 0.48, 0.26).normalize(), casing.spin * casing.age)
            * casing.axis;
        let r = if casing.shell { 0.0128 } else { 0.0089 };
        let p = casing.pos + axis * 0.027;
        let q = casing.pos - axis * 0.027;
        s.moving.tube(q, p, r, r, 6, if casing.shell { RED } else { GOLD });
        s.moving.tube(q - axis * 0.004, q + axis * 0.009, r * 1.18, r * 1.1, 6, BRASS);
        s.moving.tube(p, p + axis * 0.001, r * 0.79, r * 0.81, 6, BLACK);
    }
    for v in &g.traces {
        if g.run.opening == Opening::Truck {
            s.moving.tube(v.a, v.b, 0.037, 0.029, 5, EVIL);
            s.glow(v.b, 1.2, v.color * 0.7);
        } else if v.color.y > 1. && v.color.z > 1. {
            // Frost rounds and friendly tracers share the beacon's teal.
            s.moving.tube(v.a, v.b, 0.008, 0.016, 4, SOUL);
        } else {
            let paint = if v.color.z > 1. { ARCANE } else { WINDOW };
            s.moving.tube(v.a, v.b, 0.0024, 0.011, 4, paint);
        }
    }
    if g.hands.flash > 0. {
        s.light(eye + facing * 0.86, 5.6, v(3.8, 1.61, 0.47) * g.hands.flash * 19.);
    }
    if g.motion.mounted {
        let front = heading(cam.yaw).at(0.);
        s.light(eye + front * 5., 14., v(3.61, 2.39, 1.22));
        s.light(eye + front * 13., 17., v(2.65, 2.04, 1.25));
    }
    tracks(w, g, &mut s);
    super::tracking::draw(&mut s, w, g);
    super::quarry::trails(&mut s, w, g);
    if let Some(gun) = g.run.power.gun {
        super::classes::sentry(&mut s, gun);
    }
    s.snowfall();
    if g.run.opening != Opening::Truck {
        weapon::draw(&mut s.gun, g);
    }
    s
}
fn friendly(s: &mut Scene, pos: Vec3, i: usize, resident: Option<super::townsfolk::Resident>) {
    let d = pos.distance(s.cam.eye);
    if d > 124. {
        return;
    }
    let yaw = if d < 12. { bearing(s.cam.eye.flat() - pos.flat()) } else { (i as f32 * 1.886).sin() * PI };
    let mut pose = Pose::idle(Kind::Musketeer, pos, yaw, s.cam.time);
    pose.ally = true;
    pose.seed = i;
    pose.resident = resident;
    pose.far = d > 28.;
    pose.draw(&mut s.moving);
}

fn tracks(w: &World, g: &Game, s: &mut Scene) {
    let eye = s.cam.eye;
    for track in &g.tracks {
        let d = track.p - eye.flat();
        if d.length_squared() > 62. * 62. || d.dot(s.cam.forward().flat()) < -1. {
            continue;
        }
        if track.p.distance_squared(SITES[HOME].pos) < 46. * 46. && w.terrain.features(track.p).x > 0.55 {
            continue;
        }
        let r = track.forward.perp();
        let fade = smooth(13., 29., track.age);
        let color = shade(0x056d859f, 1. + fade * 0.78);
        let mut mark = |a: Vec2, b: Vec2, half_width: f32, col: Paint| {
            let side = r * half_width;
            let vertices = [a - side, a + side, b + side, b - side].map(|q| w.ground(q) + Vec3::Y * 0.021);
            let normal = (vertices[1] - vertices[0]).cross(vertices[3] - vertices[0]).normalize_or_zero();
            s.moving.quad_n(vertices, if normal.y < 0. { -normal } else { normal }, col);
        };
        if track.sled {
            for side in [-1., 1.] {
                let b = track.p + r * side * 0.41;
                mark(b - track.forward * 0.46, b, 0.074, color);
            }
            mark(track.p - track.forward * 0.428, track.p, 0.177, shade(color, 1.16));
        } else {
            mark(track.p + track.forward * 0.023, track.p + track.forward * 0.191, 0.072, color);
            mark(track.p - track.forward * 0.119, track.p - track.forward * 0.008, 0.058, color);
        }
    }
}

/// The same stretches of road that held patrols now carry living sentries.
fn escort(w: &World, g: &Game, s: &mut Scene) {
    if g.run.seals() == 0 {
        return;
    }
    let origin = s.cam.eye.flat();
    for (i, road) in w.terrain.roads.iter().enumerate() {
        for (j, span) in road.windows(3).enumerate().skip(7).step_by(15) {
            let center = span[1];
            if center.distance_squared(origin) > 161. * 161.
                || !g.run.free[keep(region(center))]
                || SITES.iter().any(|site| site.pos.distance_squared(center) < 147. * 147.)
            {
                continue;
            }
            let d = (span[2] - span[0]).normalize_or_zero();
            let phase = s.cam.time * 0.107 + i as f32 * 9.74 + j as f32 * 6.29;
            for k in 0..2 {
                let f = phase + k as f32 * 0.132;
                let p = center + d * (f.sin() * 16.37) + d.perp() * (k as f32 * 3.1 - 1.55);
                if !w.clear(p, 0.42) {
                    continue;
                }
                let mut a = Pose::idle(
                    Kind::Musketeer,
                    w.ground(p),
                    bearing(d) + PI * smooth(0.12, -0.12, f.cos()),
                    s.cam.time,
                );
                a.step = f.sin() * 62.;
                a.pace = f.cos().abs() * 0.94;
                a.far = p.distance(origin) > 36.;
                a.seed = i + j + k;
                a.ally = true;
                a.draw(&mut s.moving);
            }
        }
    }
}
