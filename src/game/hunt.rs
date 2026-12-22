//! Game trails, bait, and fights between a lured predator and the occupiers.
//! Nothing is spawned by spending meat. Hounds follow a scent, but are still
//! loyal to their garrison. Wolves and bears can turn on the dead.
use super::*;
use Kind::*;

#[derive(Clone, Copy)]
pub struct Spoor {
    pub pos: Vec2,
    pub facing: Vec2,
    pub species: Kind,
    pub blood: bool,
    pub born: f32,
}
#[derive(Clone, Copy)]
pub struct Bait {
    pub pos: Vec3,
    pub expires: f32,
    pub taken: bool,
}
#[derive(Clone, Copy)]
pub struct Hunt {
    pub lure: Vec2,
    pub until: f32,
    pub rival: Option<usize>,
}

impl Actor {
    pub(super) fn end_hunt(&mut self) {
        if self.hunt.take().is_some() {
            self.windup = 0.;
            self.sense = 0.;
            self.repath = 0.;
            self.route.clear();
            self.waypoint = self.home;
        }
    }
    fn follow_scent(&mut self, hunt: Hunt) {
        self.end_hunt();
        self.alert = 0.;
        self.notice = 0.;
        self.windup = 0.;
        self.target_scout = false;
        self.route.clear();
        self.repath = 0.;
        self.sense = 0.;
        self.hunt = Some(hunt);
    }
}
impl Game {
    pub(super) fn place_bait(&mut self, w: &World, impact: Vec3) {
        let p = w.slide(impact.flat(), impact.y, 0.26);
        let pos = w.ground(p);
        let expires = self.run.seconds + 43.;
        let hunt = Hunt { lure: p, until: expires, rival: None };
        let radius = if self.run.has(Skill::Tracker) { 264. } else { 193. };
        // Work in distance order so a distant pack can't monopolise a lure.
        let mut nearby: Vec<_> = self
            .active
            .iter()
            .copied()
            .filter(|&i| {
                let a = &self.actors[i];
                if !self.alive(i) || a.aware() || a.quarry().is_some() || a.hunt.is_some() {
                    return false;
                }
                match a.kind {
                    Hound => {
                        a.pos.distance(pos) < 66.
                            && a.group.site().is_none_or(|j| SITES[j].pos.distance(p) < 79.)
                    }
                    Bear | Wolf => a.pos.distance(pos) < radius,
                    _ => false,
                }
            })
            .collect();
        nearby.sort_by(|&a, &b| {
            self.actors[a].pos.distance_squared(pos).total_cmp(&self.actors[b].pos.distance_squared(pos))
        });
        let n = nearby.len().min(3);
        for &id in nearby.iter().take(n) {
            let a = &mut self.actors[id];
            a.follow_scent(hunt);
            a.tagged = a.tagged.max(22.);
        }
        let taken = n > 0;
        if let Some(&id) = nearby.first() {
            let a = &self.actors[id];
            let origin = a.pos;
            let name = a.name();
            self.sound(Sound::Howl, origin);
            self.message(if n == 1 {
                format!("{name} took the scent")
            } else {
                format!("{n} beasts took the scent")
            });
        } else {
            self.message("No takers    /    recover bait with {use}");
        }
        self.sound(Sound::Land, pos);
        self.baits.push_back(Bait { pos, expires, taken });
        if self.baits.len() > 12 {
            self.baits.pop_front();
        }
    }
    /// A dedicated AI target prevents fights at bait from raising a town
    /// alarm or giving a guard knowledge of where the player is hiding.
    pub(super) fn follow_hunt(&mut self, w: &World, id: usize, dt: f32) -> bool {
        let a = &self.actors[id];
        let Some(mut hunt) = a.hunt else { return false };
        let pos = a.pos;
        let kind = a.kind;
        let predator = matches!(kind, Bear | Wolf);
        if self.run.seconds >= hunt.until || pos.distance_squared(self.run.pos) > 338. * 338. {
            self.actors[id].end_hunt();
            return false;
        }
        if let Some(enemy) = hunt.rival
            && !self.alive(enemy)
        {
            if !predator {
                self.actors[id].end_hunt();
                return false;
            }
            hunt.rival = None;
        }
        if predator && hunt.rival.is_none() && a.sense <= 0. {
            hunt.rival = self
                .active
                .iter()
                .copied()
                .filter(|&k| {
                    let b = &self.actors[k];
                    self.alive(k)
                        && !b.kind.wild()
                        && !b.kind.boss()
                        && b.pos.distance_squared(pos) < 21. * 21.
                        && b.pos.flat().distance_squared(hunt.lure) < 24. * 24.
                        && w.visible(a.head(), b.center())
                })
                .min_by(|&x, &y| {
                    self.actors[x]
                        .pos
                        .distance_squared(pos)
                        .total_cmp(&self.actors[y].pos.distance_squared(pos))
                });
        }
        let victim = hunt.rival.map(|k| &self.actors[k]);
        let target = victim.map_or(hunt.lure, |v| v.pos.flat());
        let delta = target - pos.flat();
        let d = delta.length();
        let can_hit = victim.is_some_and(|v| w.visible(a.head(), v.center()));
        let ranged = kind.ranged();
        let reach = if ranged { 27. } else { 2.07 + kind.radius() };
        let a = &mut self.actors[id];
        a.hunt = Some(hunt);
        a.alert = 0.;
        a.notice = 0.;
        a.can_see = false;
        if a.sense <= 0. {
            a.sense = 0.19;
        }
        a.moving = false;
        if a.stagger > 0. {
            return true;
        }
        if a.windup > 0. {
            decay(&mut a.windup, dt);
            if a.windup <= 0.
                && d <= reach + 0.33
                && can_hit
                && let Some(k) = hunt.rival
            {
                a.cooldown = if predator { 0.71 } else { 1.1 };
                self.clash(w, id, k, hunt);
            }
            return true;
        }
        if can_hit && d < reach {
            a.yaw = bearing(delta);
            if a.cooldown <= 0. {
                a.windup = if ranged || kind == Bear { 0.52 } else { 0.31 };
            }
            return true;
        }
        if hunt.rival.is_none() && d < 1.45 {
            // After reaching a meal the animal stays distracted for a few
            // seconds. Beyond that a hunter still needs to keep their distance.
            hunt.until = hunt.until.min(self.run.seconds + 9.);
            a.hunt = Some(hunt);
            a.yaw = bearing(delta);
            return true;
        }
        if a.repath <= 0. {
            a.route = if w.sight(pos.flat(), target) {
                vec![]
            } else {
                super::ai::route(w, pos.flat(), target, kind.radius())
            };
            a.repath = 0.81;
        }
        while a.route.last().is_some_and(|q| q.distance(pos.flat()) < 0.45) {
            a.route.pop();
        }
        let next = a.route.last().copied().unwrap_or(target);
        let wish = (next - pos.flat()).normalize_or_zero();
        let speed = kind.speed()
            * if a.slow > 0. {
                0.14
            } else if predator {
                1.36
            } else {
                1.
            };
        let step = wish * speed * dt;
        let mut q = w.slide(pos.flat() + step, pos.y, kind.radius());
        if q.distance_squared(pos.flat()) < step.length_squared() * 0.05 {
            a.repath = a.repath.min(0.15);
            q = w.slide(pos.flat() + step.perp(), pos.y, kind.radius());
        }
        let moved = q.distance(pos.flat());
        a.stride += moved * 3.92;
        a.speed = moved / dt;
        a.moving = moved > 0.15 * dt;
        a.yaw = bearing(wish);
        a.pos = w.ground(q);
        true
    }
    fn clash(&mut self, w: &World, source: usize, victim: usize, hunt: Hunt) {
        let a = &self.actors[source];
        let k = a.kind;
        let origin = a.center();
        let end = self.actors[victim].center();
        if k.ranged() {
            self.traces.push(Trace { a: origin, b: end, color: vec3(2.21, 0.65, 0.1), life: 0.09 });
            self.sound(Sound::Shot(Style::Rifle), origin);
        } else {
            self.sound(Sound::Impact, end);
        }
        let damage = match k {
            Bear => 85.,
            Wolf => 47.,
            Brute | Rimeguard => 33.,
            _ => 21.,
        };
        let v = &mut self.actors[victim];
        v.hp = (v.hp - damage).max(0.);
        v.flash = 0.13;
        v.tagged = v.tagged.max(4.);
        let killed = v.hp == 0.;
        if !killed && v.hunt.is_none_or(|h| h.rival.is_none()) {
            v.follow_scent(Hunt { rival: Some(source), until: self.run.seconds + 12., ..hunt });
        }
        self.burst(end, vec3(0.91, 0.02, 0.01), 7, 0.06, 2.8);
        if killed {
            self.finish_kill(w, victim, false, false, true);
        }
    }
    pub(super) fn trail_game(&mut self, w: &World, id: usize, before: Vec3, old_stride: f32) {
        let a = &self.actors[id];
        let p = a.pos.flat();
        if !a.kind.wild()
            || !a.moving
            || a.pos.distance_squared(self.run.pos) > 142. * 142.
            || (old_stride / 3.78).floor() == (a.stride / 3.78).floor()
            || w.terrain.features(p).y > 0.89
        {
            return;
        }
        let facing = (p - before.flat()).normalize_or_zero();
        if facing == Vec2::ZERO {
            return;
        }
        let side = if ((a.stride / 3.78) as u32).is_multiple_of(2) { 1. } else { -1. };
        self.spoor.push_back(Spoor {
            pos: p + facing.perp() * side * a.radius() * 0.37,
            facing,
            species: a.kind,
            blood: a.hp < a.max_hp(),
            born: self.run.seconds,
        });
        if self.spoor.len() > 640 {
            self.spoor.pop_front();
        }
    }
}
