//! The four stolen hearth flames. The scripted road and campaign clock give
//! every moving sled a deterministic position. Once a player stops one, its
//! exact location and surviving escorts become part of their checkpoint.
use super::*;
use glam::Quat;
use serde::{Deserialize, Serialize};

pub const TITHE_HP: f32 = 210.;
pub const TITHE_SPEED: f32 = 10.2;
pub const LANTERN: f32 = 2.93;
pub const FLAMES: [&str; 4] = ["Flame of pine", "Flame of salt", "Flame of iron", "Flame of bone"];

#[derive(Clone, Copy, Default, Serialize, Deserialize)]
pub struct Tithe {
    pub damage: f32,
    pub stopped: Option<f32>,
    defeated: u8,
    pub recovered: bool,
    #[serde(skip)]
    pub pos: Vec3,
    #[serde(skip)]
    pub rotation: Quat,
    #[serde(skip)]
    pub lift: f32,
}
impl Tithe {
    pub fn valid(&self, road: &TitheRoad) -> bool {
        (0.0..=TITHE_HP).contains(&self.damage)
            && self.stopped.is_none_or(|d| (0.0..=road.length).contains(&d))
            && self.defeated < 8
            && (!self.recovered || self.defeated == 7)
            && if self.moving() {
                self.defeated == 0 && self.damage < TITHE_HP
            } else {
                self.damage == TITHE_HP
            }
    }
    pub fn moving(&self) -> bool {
        self.stopped.is_none()
    }
    pub fn remaining(&self) -> u32 {
        3 - self.defeated.count_ones()
    }
    pub fn distance(&self, road: &TitheRoad, t: f32) -> f32 {
        self.stopped.unwrap_or_else(|| (t * TITHE_SPEED + road.length * 0.197).rem_euclid(road.length))
    }
    pub fn body(&self) -> Vec3 {
        self.pos + Vec3::Y * self.lift
    }
    pub fn light(&self) -> Vec3 {
        self.body() + self.rotation * Vec3::Y * LANTERN
    }
    fn orient(&mut self, w: &World, road: &TitheRoad, d: f32, t: f32) {
        let f = road.forward(d);
        let p = self.pos.flat();
        let rise = w.height(p + f * 1.88) - w.height(p - f * 1.88);
        let pitch = rise.atan2(3.76).clamp(-0.56, 0.56);
        self.rotation = Quat::from_rotation_y(-bearing(f)) * Quat::from_rotation_x(pitch);
        self.lift = if self.moving() { 0.11 + 0.064 * (t * 13.).sin() } else { 0. };
    }
    fn escort_fell(&mut self, j: usize) {
        self.defeated |= 1 << j;
    }
}
impl Game {
    pub(crate) fn place_tithes(&mut self, w: &World, load: bool, dt: f32) {
        for r in 0..4 {
            let loot = &mut self.run.tithes[r];
            if loot.recovered {
                continue;
            }
            let road = &w.tithe_roads[r];
            let d = loot.distance(road, self.run.seconds);
            loot.pos = w.ground(road.at(d));
            let pos = loot.pos;
            if self.run.free[CITADEL] {
                // With the curse broken no new enemies may rise, but the
                // flames remain obtainable for players exploring after dawn.
                loot.damage = TITHE_HP;
                loot.stopped = Some(d);
                loot.defeated = 7;
            }
            loot.orient(w, road, d, self.run.seconds);
            if loot.moving() {
                let t = self.run.seconds + r as f32 * 0.68;
                if t.rem_euclid(3.23) < dt && pos.distance_squared(self.run.pos) < 84. * 84. {
                    self.sound(Sound::Bells, pos);
                }
            } else if load && loot.remaining() > 0 {
                self.drop_escort(w, r, false);
            }
        }
    }
    fn drop_escort(&mut self, w: &World, r: usize, alarm: bool) {
        let haul = self.run.tithes[r];
        let f = w.tithe_roads[r].forward(haul.stopped.unwrap());
        let mut rng = Rng::new(0x3141da + r as u32);
        for (j, kind) in [SPECIALISTS[r], Kind::Musketeer, Kind::Hound].into_iter().enumerate() {
            if haul.defeated & (1 << j) != 0 {
                continue;
            }
            let dest = haul.pos.flat() + f * [2.6, -3.1, 4.7][j] + f.perp() * [2.9, -2.2, -1.6][j];
            let p = w.ground(w.safe_pos(dest, kind.radius() + 0.31));
            let mut a = Actor::new(kind, Group::Escort(r, j), p, &mut rng);
            a.enlist(self.run.veteran);
            a.tagged = 35.;
            if alarm {
                a.stagger = 0.63;
                a.yaw = bearing(self.run.pos.flat() - p.flat());
                if self.run.pos.distance(p) < 82. {
                    a.wake(self.run.pos.flat());
                }
                self.burst(p + Vec3::Y * 0.67, vec3(1.4, 0.18, 0.06), 23, 0.173, 3.32);
            }
            self.actors.push(a);
        }
        self.search = 0.;
    }
    pub(super) fn escort_fell(&mut self, r: usize, j: usize) {
        let haul = &mut self.run.tithes[r];
        haul.escort_fell(j);
        if haul.remaining() == 0 {
            self.message("Escort slain    /    reclaim the flame at the sled");
            self.cue(Sound::Secret);
        }
        self.save_due = true;
    }
    pub(crate) fn hit_tithe(&mut self, w: &World, r: usize, damage: f32) {
        let loot = &mut self.run.tithes[r];
        if !loot.moving() {
            return;
        }
        loot.damage = (loot.damage + damage).min(TITHE_HP);
        let pos = loot.pos + Vec3::Y * 1.61;
        let broken = loot.damage >= TITHE_HP;
        if broken {
            loot.stopped = Some(loot.distance(&w.tithe_roads[r], self.run.seconds));
            loot.lift = 0.;
        }
        self.hit = 0.21;
        self.fatal = broken;
        self.headshot = false;
        self.combat = self.combat.max(3.);
        self.burst(
            pos,
            vec3(3.1, 1.65, 0.17),
            if broken { 56 } else { 9 },
            if broken { 0.28 } else { 0.081 },
            6.94,
        );
        if broken {
            self.sound(Sound::Boom, pos);
            self.drop_escort(w, r, true);
            self.announce("Tithe sled broken", "SLAY THE ESCORT     /     RECLAIM THE FLAME");
            self.save_due = true;
        } else {
            self.cue(Sound::Brass);
        }
    }
    pub(crate) fn take_flame(&mut self, r: usize) {
        let haul = &mut self.run.tithes[r];
        if haul.recovered || haul.moving() || haul.remaining() != 0 {
            return;
        }
        haul.recovered = true;
        if self.run.waypoint == Some(Waypoint::Tithe(r)) {
            self.run.waypoint = None;
        }
        self.run.scrap += 105;
        self.run.hides += 2;
        self.run.hp = self.run.max_hp();
        self.xp(135);
        self.cue(Sound::Bells);
        self.announce(
            FLAMES[r],
            format!("{} / 4 RETURNED TO LAST HEARTH     /     +5 MAX HEALTH", self.run.flames()),
        );
        self.message("+105 scrap    +2 hides    +135 XP");
        self.save_due = true;
    }
    pub(super) fn tithe_hit(&self, w: &World, o: Vec3, dir: Vec3, mut stop: f32) -> Option<(f32, usize, bool)> {
        let mut hit = None;
        for (r, s) in self.run.tithes.iter().enumerate() {
            if !s.moving() || s.pos.distance_squared(o) > (stop + 8.).powi(2) {
                continue;
            }
            let road = &w.tithe_roads[r];
            let d = s.distance(road, self.run.seconds);
            let center = s.body() + s.rotation * Vec3::Y * 1.17;
            let forward = s.rotation * Vec3::Z;
            for (p, radius, lamp) in [
                (s.light(), 0.71, true),
                (center, 1.16, false),
                (center + forward, 0.97, false),
                (center - forward, 0.97, false),
            ] {
                if let Some(t) = ray_sphere(o, dir, p, radius)
                    && t < stop
                {
                    stop = t;
                    hit = Some((t, r, lamp));
                }
            }
            let head = road.at(d + 4.46);
            let right = road.forward(d + 4.46).perp();
            for side in [-1., 1.] {
                let p = w.ground(head + right * side * 0.86) + Vec3::Y * 1.05;
                if let Some(t) = ray_sphere(o, dir, p, 0.84)
                    && t < stop
                {
                    stop = t;
                    hit = Some((t, r, false));
                }
            }
        }
        hit
    }
}
