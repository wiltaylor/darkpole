//! Last Hearth's Frostguard. A call fixes a landing point and a clear run
//! for the snowmobile. Everyone uses the same clock, including after a save.
use super::*;
use serde::{Deserialize, Serialize};
use std::f32::consts::PI;

pub const BEACON_RANGE: f32 = 160.;
pub const BEACON_COOLDOWN: f32 = 120.;
pub const COVER_TIME: f32 = 45.;
pub const GUARDS: usize = 3;
pub const SEATS: [f32; GUARDS] = [0.42, -0.23, -0.88];
const RIDE: f32 = 3.4;
const DISEMBARK: f32 = 1.35;
const FIGHT: f32 = RIDE + DISEMBARK;
const REGROUP: f32 = FIGHT + COVER_TIME;
const TURN: f32 = REGROUP + DISEMBARK;
const PULL_AWAY: f32 = TURN + 0.94;
const END: f32 = PULL_AWAY + RIDE;
const MIN_RUN: f32 = 12.;
const MAX_RUN: f32 = 60.;
const RANGE: f32 = 62.;
const ARMOUR: f32 = 80.;

#[derive(Clone, Copy)]
pub struct Laser {
    origin: Vec3,
    dir: Vec3,
    pub point: Vec3,
    pub landing: Result<Landing, &'static str>,
}

#[derive(Clone, Copy, Serialize, Deserialize)]
pub struct Landing {
    pub mark: Vec2,
    // Vector from the mark out along the run. Reverse it for the approach.
    pub lane: Vec2,
}

fn parkable(w: &World, p: Vec2) -> bool {
    p.abs().max_element() < LIMIT - 2.4
        && w.dungeon_at(w.ground(p)).is_none()
        && w.terrain.slope(p).length_squared() < 0.52 * 0.52
        && w.clear(p, 2.15)
        && w.ray(w.ground(p) + Vec3::Y * 0.1, Vec3::Y, 8.) >= 8.
}

fn lane_length(w: &World, p: Vec2, dir: Vec2) -> f32 {
    // Include a two metre nose/tail beyond the spawn and extra clearance
    // between consecutive samples. The same run is used for extraction.
    let mut y = w.height(p);
    for step in 1..=MAX_RUN as i32 + 2 {
        let q = p + dir * step as f32;
        let height = w.height(q);
        if q.abs().max_element() > LIMIT - 1.1 || !w.clear(q, 1.08) || (height - y).abs() > 0.79 {
            return (step - 3).max(0) as f32;
        }
        y = height;
    }
    MAX_RUN
}

impl Laser {
    pub(super) fn cast(w: &World, g: &Game, eye: Vec3, dir: Vec3) -> Self {
        let range = w.ray(eye, dir, BEACON_RANGE);
        let point = eye + dir * range;
        let mark = point.flat();
        let parked = || {
            g.run.parked_machines(w).map(|(_, p, _)| p.flat()).chain(g.motion.parked.map(|(pos, _)| pos.flat()))
        };
        let residents = || w.allies.iter().filter(|a| g.run.free[a.site]).map(|a| a.pos);
        let landing = if w.dungeon_at(g.run.pos).is_some() {
            Err("Frostguard needs open sky")
        } else if range >= BEACON_RANGE {
            Err("Aim at ground within 160 m")
        } else if mark.distance_squared(eye.flat()) < 5. * 5. {
            Err("Aim at least 5 m away")
        } else if parked().any(|p| mark.distance_squared(p) < 3.8 * 3.8) {
            Err("Move the mark clear of your sled")
        } else if residents().any(|p| mark.distance_squared(p) < 2.5 * 2.5) {
            Err("Keep clear of the townsfolk")
        } else if (point.y - w.height(mark)).abs() > 0.04 || !parkable(w, mark) {
            Err("Find open, level ground")
        } else {
            // Prefer an approach across the player's field of view. Try
            // narrower town streets in both directions before refusing.
            let yaw = bearing(dir.flat());
            let mut best = MIN_RUN - 0.1;
            let mut result = Err("No clear snowmobile approach");
            for angle in [0.73, -0.73, 0., 1.29, -1.29, 0.36, -0.36, 1.76, -1.76, 2.22, -2.22, 2.72, -2.72, PI]
            {
                let out = heading(yaw + angle);
                let length = lane_length(w, mark, out);
                if length <= best {
                    continue;
                }
                let distance = |p: Vec2| {
                    let closest = mark + out * (p - mark).dot(out).clamp(0., length);
                    closest.distance_squared(p)
                };
                if distance(eye.flat()) < 2.5 * 2.5
                    || parked().any(|p| distance(p) < 2.8 * 2.8)
                    || residents().any(|p| distance(p) < 1.4 * 1.4)
                {
                    continue;
                }
                // Reconstruct the direction exactly as checkpoint validation
                // does. Rounding at a tight corner can change a clearance test.
                let lane = out * length;
                if lane.normalize() != out && lane_length(w, mark, lane.normalize()) < length {
                    continue;
                }
                result = Ok(Landing { mark, lane });
                best = length;
                if length == MAX_RUN {
                    break;
                }
            }
            result
        };
        Self { origin: eye, dir, point, landing }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase {
    Inbound,
    Covering,
    Leaving,
}

#[derive(Clone, Serialize, Deserialize)]
pub struct Guard {
    pub post: Vec3,
    pub yaw: f32,
    pub hurt: f32,
    pub armour: f32,
    pub pinned: f32,
    pub flash: f32,
    pub reload: f32,
    #[serde(skip)]
    pub target: Option<usize>,
    #[serde(skip)]
    scan: f32,
}

impl Guard {
    pub fn muzzle(&self) -> Vec3 {
        self.post + heading(self.yaw).at(1.31)
    }
    pub fn condition(&self) -> f32 {
        self.armour / ARMOUR
    }
    fn hit(&mut self, damage: f32) -> f32 {
        let lost = damage.min(self.armour);
        self.armour -= lost;
        self.hurt = 0.25;
        self.reload = self.reload.max(0.35);
        if self.armour <= 0. {
            self.pinned = 6.;
            self.target = None;
            self.flash = 0.;
        }
        lost
    }
}

#[derive(Clone, Serialize, Deserialize)]
pub struct Squad {
    pub landing: Landing,
    pub elapsed: f32,
    pub guards: [Guard; GUARDS],
}

impl Squad {
    fn new(w: &World, landing: Landing) -> Self {
        let forward = -landing.lane.normalize();
        let guards = std::array::from_fn(|i| {
            // Fan out from the driver and the two pillion seats. Keep a
            // straight, walkable line back to the vehicle for each elf.
            let (side, depth) = [(1., 0.88), (-1., 0.23), (1., -0.78)][i];
            let dir = (forward * depth + forward.perp() * side).normalize();
            let origin = landing.mark + forward * SEATS[i];
            let mut p = origin;
            for j in 1..=14 {
                let q = origin + dir * (j as f32 * 0.4);
                if q.abs().max_element() > LIMIT - 0.5
                    || !w.clear(q, 0.49)
                    || (w.height(q) - w.height(p)).abs() > 0.3
                {
                    break;
                }
                p = q;
            }
            Guard {
                post: w.ground(p),
                yaw: bearing(dir),
                armour: ARMOUR,
                hurt: 0.,
                pinned: 0.,
                flash: 0.,
                reload: 0.15 + i as f32 * 0.23,
                target: None,
                scan: 0.,
            }
        });
        Self { landing, guards, elapsed: 0. }
    }
    pub fn valid(&self, w: &World) -> bool {
        let Landing { mark, lane } = self.landing;
        (0.0..END).contains(&self.elapsed)
            && mark.is_finite()
            && lane.is_finite()
            && parkable(w, mark)
            && (MIN_RUN - 0.01..=MAX_RUN + 0.01).contains(&lane.length())
            && lane_length(w, mark, lane.normalize()) + 0.01 >= lane.length()
            && self.guards.iter().all(|elf| {
                elf.post.is_finite()
                    && elf.post.flat().distance_squared(mark) < 7. * 7.
                    && (elf.post.y - w.height(elf.post.flat())).abs() < 0.02
                    && w.clear(elf.post.flat(), 0.38)
                    && elf.yaw.is_finite()
                    && (0.0..=ARMOUR).contains(&elf.armour)
                    && (0.0..=6.).contains(&elf.pinned)
                    && [elf.hurt, elf.flash, elf.reload].into_iter().all(|x| (0.0..=2.).contains(&x))
            })
    }
    pub fn phase(&self) -> Phase {
        if self.elapsed < FIGHT {
            Phase::Inbound
        } else if self.elapsed < REGROUP {
            Phase::Covering
        } else {
            Phase::Leaving
        }
    }
    pub fn remaining(&self) -> f32 {
        let until = match self.phase() {
            Phase::Inbound => FIGHT,
            Phase::Covering => REGROUP,
            Phase::Leaving => END,
        };
        (until - self.elapsed).max(0.)
    }
    pub fn progress(&self) -> f32 {
        let duration = match self.phase() {
            Phase::Inbound => FIGHT,
            Phase::Covering => COVER_TIME,
            Phase::Leaving => END - REGROUP,
        };
        self.remaining() / duration
    }
    /// Travel slows to a stop at the exact mark. The driver turns in the
    /// cleared circle after the last passenger has climbed back aboard.
    fn travel(&self) -> f32 {
        ((RIDE - self.elapsed).max(self.elapsed - PULL_AWAY) / RIDE).clamp(0., 1.)
    }
    pub fn vehicle(&self) -> Vec2 {
        let t = self.travel();
        self.landing.mark + self.landing.lane * (t * t * (1.5 - t * 0.5))
    }
    pub fn speed(&self) -> f32 {
        let t = self.travel();
        self.landing.lane.length() * t * (3. - 1.5 * t) / RIDE
    }
    pub fn yaw(&self) -> f32 {
        bearing(-self.landing.lane) + PI * smooth(TURN, PULL_AWAY, self.elapsed)
    }
    pub fn on_foot(&self, i: usize) -> f32 {
        let t = (self.elapsed - RIDE).min(TURN - self.elapsed) - i as f32 * 0.1;
        smooth(0., DISEMBARK - 0.2, t)
    }
}

impl Game {
    /// Consume the trigger in laser mode. A held mouse button must never
    /// become automatic gunfire as the designator is put away.
    pub(super) fn beacon(&mut self, w: &World, input: Controls) -> bool {
        if (input.beacon || self.hands.laser.is_some()) && w.dungeon_at(self.run.pos).is_some() {
            self.hands.laser = None;
            self.hands.wait_for_release |= input.shot || input.fire;
            self.message("Frostguard needs open sky");
            return true;
        }
        if input.beacon {
            if self.hands.laser.take().is_some() {
                self.hands.wait_for_release = input.fire;
                self.cue(Sound::Click);
                return true;
            }
            let rejection = if self.run.squad.is_some() {
                Some("Frostguard already deployed".to_owned())
            } else if self.run.beacon_cooldown > 0. {
                Some(format!("Frostguard resupplying    /    {:.0} s", self.run.beacon_cooldown.ceil()))
            } else {
                None
            };
            if let Some(message) = rejection {
                // A quick L + click can arrive in the same frame. Reject
                // the call without turning that click into a rifle shot.
                self.message(message);
                self.hands.wait_for_release |= input.shot;
                return true;
            }
            self.hands.reload = 0.;
            self.hands.recoil = 0.;
            self.hands.focus = 0.;
            self.hands.ads = 0.;
            self.hands.scoping = false;
            self.cue(Sound::Click);
        } else if self.hands.laser.is_none() {
            return false;
        }
        if input.scroll != 0
            || input.select.is_some()
            || input.melee
            || input.heal
            || input.grenade
            || input.stone
            || input.bait
            || input.reload
        {
            self.hands.laser = None;
            self.hands.wait_for_release = input.fire || input.shot;
            return false;
        }

        let (origin, dir) = (self.eye(), self.direction());
        let beam = self
            .hands
            .laser
            .filter(|l| l.origin == origin && l.dir == dir)
            .unwrap_or_else(|| Laser::cast(w, self, origin, dir));
        self.hands.laser = Some(beam);
        if input.shot {
            self.hands.wait_for_release = input.fire;
            if let Ok(landing) = beam.landing {
                self.run.squad = Some(Squad::new(w, landing));
                self.hands.laser = None;
                self.hands.switching = 0.24;
                self.cue(Sound::Radio(true));
                self.message("Frostguard inbound    /    three rifles");
                self.save_due = true;
            } else {
                self.cue(Sound::Click);
            }
        }
        true
    }

    pub(super) fn recall_squad(&mut self) {
        self.hands.laser = None;
        if self.run.squad.take().is_some() {
            self.run.beacon_cooldown = BEACON_COOLDOWN;
            self.save_due = true;
        }
    }

    pub(super) fn support_turn(&mut self, w: &World, dt: f32) {
        if self.run.beacon_cooldown > 0. {
            decay(&mut self.run.beacon_cooldown, dt);
            if self.run.beacon_cooldown == 0. {
                self.cue(Sound::Radio(true));
                self.message("Frostguard ready    /    {beacon} laser beacon");
                self.save_due = true;
            }
        }
        let Some(mut team) = self.run.squad.take() else { return };
        let old_phase = team.phase();
        let last = team.vehicle();
        let before = team.elapsed;
        team.elapsed += dt;
        if team.elapsed >= END {
            self.run.beacon_cooldown = BEACON_COOLDOWN;
            self.save_due = true;
            return;
        }
        let mark = team.landing.mark;
        let here = team.vehicle();
        if before < RIDE && team.elapsed >= RIDE {
            self.sound(Sound::Land, w.ground(mark));
            self.burst(w.ground(mark), vec3(0.66, 0.86, 1.), 24, 0.19, 4.2);
            // A vehicle entering a town draws attention, even if the
            // player remains out of view. Alarm wires still matter.
            self.noise(mark, 40.);
        }
        if old_phase != team.phase() {
            match team.phase() {
                Phase::Covering => {
                    self.cue(Sound::Radio(true));
                    self.message("Frostguard in position    /    45 s of cover");
                }
                Phase::Leaving => {
                    self.cue(Sound::Radio(false));
                    self.message("Frostguard moving out");
                }
                _ => (),
            }
            self.save_due = true;
        }
        if here != last && w.terrain.features(here).y < 0.91 {
            let passed = |p: Vec2| (p.distance(mark) / 0.43).floor();
            if passed(here) != passed(last) {
                self.tracks.push_back(Track { p: here, forward: heading(team.yaw()), age: 0., sled: true });
            }
        }
        if team.phase() == Phase::Covering {
            for (i, elf) in team.guards.iter_mut().enumerate() {
                self.guard_turn(w, elf, i, dt);
            }
        }
        self.run.squad = Some(team);
    }

    fn guard_turn(&mut self, w: &World, elf: &mut Guard, i: usize, dt: f32) {
        for timer in [&mut elf.reload, &mut elf.flash, &mut elf.hurt, &mut elf.scan, &mut elf.pinned] {
            decay(timer, dt);
        }
        if elf.pinned > 0. {
            return;
        }
        if elf.armour <= 0. {
            elf.armour = ARMOUR;
            elf.reload = 0.5;
        }
        let from = elf.post + Vec3::Y * 1.31;
        let eligible = |id: usize| {
            let a = &self.actors[id];
            self.alive(id)
                && !self.warded(id)
                && (!a.kind.wild() || (!a.kind.passive() && a.aware()))
                && a.pos.distance_squared(elf.post) < RANGE * RANGE
        };
        // A guard scans at human reaction speed, then tracks the target
        // between scans. Check cover again at the instant of the shot.
        if elf.scan <= 0. {
            elf.scan = 0.24 + i as f32 * 0.029;
            elf.target = self
                .active
                .iter()
                .copied()
                .filter(|&id| eligible(id) && w.visible(from, self.actors[id].center()))
                .min_by(|&a, &b| {
                    self.actors[a]
                        .pos
                        .distance_squared(from)
                        .total_cmp(&self.actors[b].pos.distance_squared(from))
                });
        }
        let Some(id) = elf.target.filter(|&id| eligible(id)) else {
            elf.target = None;
            return;
        };
        let end = self.actors[id].center();
        let delta = wrap(bearing(end.flat() - elf.post.flat()) - elf.yaw);
        elf.yaw = wrap(elf.yaw + delta.clamp(-dt * 10., dt * 10.));
        if delta.abs() > 0.1 || elf.reload > 0. || !w.visible(from, end) {
            return;
        }
        elf.reload = [1.19, 0.93, 1.53][i];
        elf.flash = 0.09;
        let damage = [18., 14., 24.][i] * if self.actors[id].kind.boss() { 0.28 } else { 1. };
        self.traces.push(Trace { a: elf.muzzle(), b: end, color: vec3(0.34, 1.6, 2.3), life: 0.088 });
        self.sound(Sound::Shot(Style::Pistol), elf.muzzle());
        self.ally_shot(w, id, damage, elf.post);
    }
}

/// An enemy can commit to one living elf during its attack wind-up.
/// The ranger can be present at the same time as all three guards.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum AllyTarget {
    Scout,
    Guard(usize),
}

impl Game {
    pub(super) fn ally_position(&self, ally: AllyTarget) -> Option<Vec3> {
        match ally {
            AllyTarget::Scout => self.scout.as_ref().filter(|s| s.targetable()).map(|s| s.pos),
            AllyTarget::Guard(i) => {
                let team = self.run.squad.as_ref()?;
                let guard = team.guards.get(i)?;
                (team.phase() == Phase::Covering && guard.pinned <= 0.).then_some(guard.post)
            }
        }
    }

    pub(super) fn allies(&self) -> impl Iterator<Item = (AllyTarget, Vec3)> + '_ {
        std::iter::once(AllyTarget::Scout)
            .chain((0..GUARDS).map(AllyTarget::Guard))
            .filter_map(|id| self.ally_position(id).map(|p| (id, p)))
    }

    /// A leech can only take what the ranger or guard has left.
    pub(super) fn hurt_ally(&mut self, ally: AllyTarget, damage: f32) -> f32 {
        match ally {
            AllyTarget::Scout => self.hurt_scout(damage),
            AllyTarget::Guard(i) => {
                self.run.squad.as_mut().map_or(0., |s| s.guards[i].hit(damage * self.difficulty))
            }
        }
    }
}
