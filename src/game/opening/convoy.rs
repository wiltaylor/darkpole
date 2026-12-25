use super::*;
use glam::Quat;

pub const IMPACT: f32 = 6.6;
pub const DISEMBARK: f32 = IMPACT + 2.4;
const LEAP: f32 = IMPACT + 1.04;
const BRAKE: f32 = 1.95;
const SPEED: f32 = 16.;
const DROP: Vec2 = vec2(0., CONVOY_END);
const RAIDERS: [(Kind, Vec2); 4] = [
    (Kind::Thrall, vec2(0., 191.)),
    (Kind::Thrall, vec2(-6.9, 183.)),
    (Kind::Musketeer, vec2(8.4, 186.)),
    (Kind::Musketeer, vec2(-2.7, 174.)),
];
pub const ALL_RAIDERS: u8 = (1 << RAIDERS.len()) - 1;

/// Use the same chassis transform for the bed, passengers, lights and camera.
/// Time is campaign time during the ride so a save can resume mid-skid.
pub struct Truck {
    pub pos: Vec3,
    pub rotation: Quat,
    pub speed: f32,
    pub jump: f32,
}
impl Truck {
    pub fn at(w: &World, t: f32) -> Self {
        let coast = (1. - (t - IMPACT) / BRAKE).clamp(0., 1.);
        let slide = smooth(IMPACT, IMPACT + BRAKE, t);
        let yaw = LORRY_YAW * slide;
        let runout = SPEED * ((IMPACT - t).max(0.) + 0.5 * BRAKE * coast * coast);
        let p = SITES[HOME].pos + vec2(LORRY_OFFSET.x * slide, LORRY_OFFSET.y + runout);
        let a = heading(yaw) * 2.5;
        let b = a.perp() * 0.44;
        let pitch = ((w.height(p + a) - w.height(p - a)) / 5.).atan();
        let roll = ((w.height(p + b) - w.height(p - b)) / 2.2).atan() - slide * 0.117;
        let rotation = Quat::from_rotation_y(-yaw) * Quat::from_rotation_x(pitch) * Quat::from_rotation_z(roll);
        let bounce = (t * 14.).sin() * 0.023 + (t * 22.).sin() * 0.009;
        Self {
            pos: w.ground(p) + Vec3::Y * (bounce * coast - slide * 0.12),
            rotation,
            speed: SPEED * coast,
            jump: ((t - LEAP) / (DISEMBARK - LEAP)).clamp(0., 1.),
        }
    }
    pub fn point(&self, p: Vec3) -> Vec3 {
        self.pos + self.rotation * p
    }
    pub fn passenger(&self, w: &World) -> Vec3 {
        // After takeoff the chassis continues to slide away under us.
        let seat = vec3(0., 1.24, 2.95);
        if self.jump == 0. {
            return self.point(seat);
        }
        let from = Self::at(w, LEAP).point(seat);
        from.lerp(w.ground(SITES[HOME].pos + DROP), self.jump) + Vec3::Y * (self.jump * (1. - self.jump) * 4.8)
    }
}

fn raider(w: &World, i: usize, rng: &mut Rng) -> Actor {
    let (kind, at) = RAIDERS[i];
    let mut a = Actor::new(kind, Group::Ambush(i), w.ground(SITES[HOME].pos + at), rng);
    a.hp = a.max_hp();
    a.yaw = bearing(DROP - at);
    a.cooldown = 2.6 + i as f32 * 0.55;
    a.tagged = 5.;
    a
}

impl Run {
    pub(in crate::game) fn add_raiders(&self, w: &World, actors: &mut Vec<Actor>, rng: &mut Rng) {
        let fallen = match self.opening {
            Opening::Truck => 0,
            Opening::Ambush { fallen } => fallen,
            _ => return,
        };
        for i in 0..RAIDERS.len() {
            if fallen & (1 << i) == 0 {
                actors.push(raider(w, i, rng));
            }
        }
    }

    pub fn convoy_warning(&self) -> Option<&'static str> {
        let delta = self.pos.flat() - SITES[HOME].pos;
        match self.opening {
            Opening::Ambush { .. } if delta.distance(DROP) > 32. => Some("Stay near the truck"),
            Opening::Escort { column } if delta.x.abs() > 15. || delta.y > column + 14. => {
                Some("Return to the survivors")
            }
            Opening::Escort { column } if delta.y < column - 14. => Some("Wait for the survivors"),
            _ => None,
        }
    }

    pub(in crate::game) fn convoy_limit(&self, p: Vec2) -> Vec2 {
        let home = SITES[HOME].pos;
        match self.opening {
            Opening::Ambush { .. } => home + DROP + (p - home - DROP).clamp_length_max(43.),
            Opening::Escort { .. } => home + (p - home).clamp(vec2(-31., 3.), vec2(31., 251.)),
            _ => p,
        }
    }
}

impl Game {
    pub(in crate::game) fn resume_convoy(&mut self, w: &World) {
        match self.run.opening {
            Opening::Truck => {
                self.run.pos = Truck::at(w, self.run.seconds).passenger(w);
                self.ride_dialogue();
            }
            Opening::Ambush { .. } => self.ready_raiders(),
            Opening::Escort { .. } => self.escort_dialogue(),
            _ => (),
        }
    }

    fn ride_dialogue(&mut self) {
        let t = self.run.seconds;
        if t < 4.8 {
            self.say(
                "Birke  /  Medic",
                "See the fire on the wall? Last Hearth. The only city Santa hasn't taken.",
            );
        } else if t < IMPACT {
            self.say("Halvor  /  Rifleman", "Dead ahead! Get down!");
        } else {
            self.say("Birke  /  Medic", "The driver's gone! Jump!");
        }
    }

    pub(in crate::game) fn ride(&mut self, w: &World, input: Controls, previous: f32, dt: f32) {
        let t = self.run.seconds;
        let truck = Truck::at(w, t);
        self.run.pos = truck.passenger(w);
        let recenter = (dt / (DISEMBARK - previous).clamp(0.001, 1.)).min(1.) * truck.jump;
        self.run.yaw = wrap(self.run.yaw + input.look.x) * (1. - recenter);
        self.run.pitch = mix((self.run.pitch - input.look.y).clamp(-1.36, 1.37), -0.135, recenter);
        let crosses = |event| t >= event && previous < event;
        if crosses(4.8) || crosses(IMPACT) {
            self.ride_dialogue();
        }
        for (i, when) in [(2, 5.17), (3, 5.66), (2, 6.15), (3, IMPACT)] {
            if !crosses(when) {
                continue;
            }
            let from = w.ground(SITES[HOME].pos + RAIDERS[i].1) + Vec3::Y * 1.26;
            let side = if i == 2 { -1. } else { 1. };
            let target = if when == IMPACT {
                truck.point(vec3(0.06, 2.44, -1.48))
            } else {
                truck.point(vec3(side * 1.24, 2.23 + (IMPACT - t) * 0.9, 0.24))
            };
            self.cue(Sound::Arrow);
            self.traces.push(Trace { a: from, b: target, color: vec3(5., 0.21, 0.04), life: 0.24 });
            self.burst(target, vec3(4., 0.62, 0.08), 17, 0.068, 4.6);
            if when == IMPACT {
                self.burst(target, vec3(6., 1.4, 0.19), 78, 0.21, 11.);
                self.cue(Sound::Boom);
                self.shake = 0.92;
            } else {
                self.cue(Sound::Impact);
                self.shake = 0.14;
            }
        }
        if t >= IMPACT && truck.speed > 0.1 {
            self.burst(truck.point(vec3(1.34, 0.48, -2.69)), vec3(0.74, 0.84, 0.95), 2, 0.2, 6.);
        }
        self.physics(w, dt);
        if t >= DISEMBARK {
            self.run.opening = Opening::Ambush { fallen: 0 };
            self.motion.land = 1.;
            self.cue(Sound::Land);
            self.hands.switching = 0.26;
            self.run.yaw = 0.;
            self.run.pitch = -0.135;
            self.run.waypoint = None;
            self.scan(w);
            self.ready_raiders();
            self.save_due = true;
        }
    }

    fn ready_raiders(&mut self) {
        self.motion.shield = 3.;
        for a in &mut self.actors {
            if matches!(a.group, Group::Ambush(_)) && a.alive() {
                a.wake(self.run.pos.flat());
            }
        }
        self.say("Halvor  /  Rifleman", "Keep them off Birke! I'll cover you.");
    }

    pub fn nearest_raider(&self) -> Option<usize> {
        self.active
            .iter()
            .copied()
            .filter(|&id| {
                let a = &self.actors[id];
                matches!(a.group, Group::Ambush(_)) && a.alive()
            })
            .min_by(|&a, &b| {
                self.actors[a]
                    .pos
                    .distance_squared(self.run.pos)
                    .total_cmp(&self.actors[b].pos.distance_squared(self.run.pos))
            })
    }

    pub(in crate::game) fn raider_down(&mut self, index: usize) {
        let Opening::Ambush { fallen } = self.run.opening else { return };
        let fallen = fallen | (1 << index);
        self.save_due = true;
        if fallen == ALL_RAIDERS {
            self.run.opening = Opening::Escort { column: CONVOY_END };
            self.run.waypoint = None;
            self.escort_dialogue();
            self.cue(Sound::Radio(true));
        } else {
            self.run.opening = Opening::Ambush { fallen };
        }
    }

    fn escort_dialogue(&mut self) {
        self.say(
            "Birke  /  Medic",
            if self.run.drops.iter().any(|d| d.id == 0) {
                "Take that rifle. Look for the gold marker. Then stay with us to the south gate."
            } else {
                "That's all of them. Stay with us. Straight up the road, through the south gate."
            },
        );
    }

    pub(in crate::game) fn convoy_turn(&mut self, w: &World, dt: f32) {
        match self.run.opening {
            Opening::Ambush { .. } => {
                // Halvor pins a raider with covering fire. The hunter still
                // has to finish the fight, even if they wait behind cover.
                let cadence = (self.run.seconds - DISEMBARK).rem_euclid(2.75);
                if cadence < dt
                    && let Some(id) = self.nearest_raider()
                {
                    let from = w.ground(SITES[HOME].pos + self.run.opening.crew_offset(1)) + Vec3::Y * 1.28;
                    let enemy = &self.actors[id];
                    let to = enemy.center();
                    if w.visible(from, to) {
                        let damage = ((enemy.hp - 1.) / self.run.growth().damage).clamp(0., 12.);
                        self.sound(Sound::Shot(Style::Rifle), from);
                        self.traces.push(Trace { a: from, b: to, color: vec3(0.41, 1.79, 1.84), life: 0.13 });
                        if damage > 0. {
                            self.ally_shot(w, id, damage, from);
                        }
                    }
                }
                for &id in &self.active {
                    let a = &mut self.actors[id];
                    if a.alive() && matches!(a.group, Group::Ambush(_)) {
                        a.tagged = 5.;
                    }
                }
            }
            Opening::Escort { column } => {
                let p = self.run.pos.flat() - SITES[HOME].pos;
                let dest = if p.x.abs() <= 15. { (p.y - 2.7).max(MUSTER) } else { column };
                let next = (column - dt * 11.6).max(dest).min(column);
                // The column can be catching up to a stationary player or
                // waiting for a moving one who has strayed from the road.
                let speed = (column - next) / dt.max(0.001);
                self.motion.escort_pace =
                    mix(self.motion.escort_pace, smooth(0., 4., speed), (dt * 14.).min(1.));
                self.run.opening = Opening::Escort { column: next };
                if column > 136. && next <= 136. {
                    self.say("Halvor  /  Rifleman", "Keep moving. The King rings his bells and every grave on the hill spits out a soldier.");
                }
                if column > 64. && next <= 64. {
                    self.say(
                        "Birke  /  Medic",
                        "I can see the captain! Meet us inside the gate, by the torches.",
                    );
                }
                if next == MUSTER && p.x.abs() <= 15. && p.y <= MUSTER + 3. && !self.motion.air {
                    self.next_order(Opening::Captain);
                    self.scan(w);
                    self.say("Halvor  /  Rifleman", "We made it. Tell Captain Yrsa what happened on the road.");
                }
            }
            _ => (),
        }
    }

    pub(in crate::game) fn convoy_respawn(&mut self, w: &World) {
        if matches!(self.run.opening, Opening::Ambush { .. }) {
            // Keep earned kills, but restore the surviving raiders to their
            // positions rather than respawning on top of an attacking elf.
            for a in &mut self.actors {
                if let Group::Ambush(i) = a.group
                    && a.alive()
                {
                    *a = raider(w, i, &mut self.rng);
                }
            }
        }
        let point = match self.run.opening {
            Opening::Escort { column } => vec2(0., column),
            _ => DROP,
        };
        self.travel(w, SITES[HOME].pos + point, true);
        self.resume_convoy(w);
    }
}
