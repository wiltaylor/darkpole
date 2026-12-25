use super::*;
use Kind::*;
use glam::IVec2;
use std::{cmp::Reverse, collections::BinaryHeap};

/// Local A* guides investigators and combatants around obstacles. Nodes
/// are tested lazily against the same geometry that blocks player movement.
pub(super) fn route(w: &World, start: Vec2, goal: Vec2, r: f32) -> Vec<Vec2> {
    find_path(w, start, goal, r, false)
}

/// A freed prisoner only plans once. Expand the search to include the
/// destination so they can round a whole hill on their way back to town.
pub(super) fn route_home(w: &World, start: Vec2, goal: Vec2) -> Vec<Vec2> {
    find_path(w, start, goal, 0.45, true)
}

fn find_path(w: &World, start: Vec2, goal: Vec2, r: f32, long: bool) -> Vec<Vec2> {
    // A street-size grid can skip a doorway entirely. Use closely spaced
    // samples near a hall, retaining the same search budget in both cases.
    let near_hall = |point: Vec2| {
        w.near_tiles(point, 9.).any(|i| {
            w.tiles[i]
                .props
                .iter()
                .any(|p| p.model == Model::Hall && p.pos.flat().distance_squared(point) <= 81.)
        })
    };
    let indoor = !long && r < 1.05 && (near_hall(start) || near_hall(goal));
    let step = if long {
        1.5
    } else if indoor {
        0.72
    } else {
        1.86
    };
    let pad = if indoor { 0.045 } else { 0.12 };
    let extension = if long { ((goal - start) / step).round().as_ivec2() } else { IVec2::ZERO };
    let size = IVec2::splat(63) + extension.abs();
    let to_id = |q: IVec2| (q.y * size.x + q.x) as usize;
    let to_xy = |id: usize| IVec2::new(id as i32 % size.x, id as i32 / size.x);
    let from = IVec2::splat(31) - extension.min(IVec2::ZERO);
    let origin = start - from.as_vec2() * step;
    let target = ((goal - origin) / step).round().as_ivec2().clamp(IVec2::ZERO, size - IVec2::ONE);
    let index = to_id(from);
    let mut queue = BinaryHeap::new();
    let mut cost = vec![i32::MAX; (size.x * size.y) as usize];
    let mut closed = vec![false; if long { cost.len() } else { 0 }];
    let mut parent = vec![usize::MAX; cost.len()];
    let mut best = index;
    let heuristic = |v: IVec2| {
        let d = (v - target).abs();
        10 * d.max_element() + 4 * d.min_element()
    };
    let mut distance = heuristic(from);
    cost[index] = 0;
    queue.push(Reverse((distance, index)));
    let mut attempts = 0;
    while let Some(Reverse((_, id))) = queue.pop() {
        if long && std::mem::replace(&mut closed[id], true) {
            continue;
        }
        let node = to_xy(id);
        if heuristic(node) < distance {
            distance = heuristic(node);
            best = id;
        }
        if distance <= 10 || attempts >= if long { 28000 } else { 670 } {
            break;
        }
        attempts += 1;
        for x in -1..=1 {
            for y in -1..=1 {
                if x == 0 && y == 0 {
                    continue;
                }
                let next = node + IVec2::new(x, y);
                if next.min_element() < 0 || next.cmpge(size).any() {
                    continue;
                }
                let k = to_id(next);
                let price = cost[id] + if x * y != 0 { 14 } else { 10 };
                if cost[k] <= price || long && closed[k] {
                    continue;
                }
                let p = origin + next.as_vec2() * step;
                let prev = origin + node.as_vec2() * step;
                let margin = if indoor && p.distance_squared(start) < 4. { 0. } else { pad };
                if !w.clear(p, r + margin)
                    || !w.clear((p + prev) * 0.5, r)
                    || long && (1..8).any(|i| !w.clear(prev.lerp(p, i as f32 / 8.), r + margin))
                {
                    continue;
                }
                cost[k] = price;
                parent[k] = id;
                let estimate = heuristic(next);
                let weight = if long { estimate * 3 / 2 } else { estimate };
                queue.push(Reverse((price + weight, k)));
            }
        }
    }
    let mut path = vec![];
    while best != index && best != usize::MAX {
        path.push(origin + to_xy(best).as_vec2() * step);
        best = parent[best];
    }
    path
}

impl Game {
    /// One close sentry goes to investigate. A stone never pulls a keeper,
    /// sends a unit out of its arena or cancels an active fight.
    pub fn distract(&mut self, w: &World, sound: Vec3) {
        self.sound(Sound::Brass, sound);
        self.burst(sound + Vec3::Y * 0.09, vec3(0.8, 0.91, 1.09), 6, 0.058, 1.84);
        let candidate = self
            .active
            .iter()
            .copied()
            .filter(|&id| {
                let a = &self.actors[id];
                self.alive(id)
                    && !a.kind.boss()
                    && !a.kind.wild()
                    && !a.aware()
                    && a.notice < 0.48
                    && a.hunt.is_none()
                    && a.pos.distance_squared(sound) < 28. * 28.
                    && a.home.distance_squared(sound.flat()) < 54. * 54.
                    && a.group.site().is_none_or(|n| SITES[n].pos.distance_squared(sound.flat()) < 79. * 79.)
            })
            .min_by(|&i, &j| {
                let weight =
                    |a: &Actor| a.pos.distance_squared(sound) + if a.investigate > 0. { 300. } else { 0. };
                weight(&self.actors[i]).total_cmp(&weight(&self.actors[j]))
            });
        if let Some(id) = candidate {
            let a = &mut self.actors[id];
            let dest = w.safe_pos(sound.flat(), a.radius() + 0.06);
            a.waypoint = dest;
            a.investigate = 10.;
            a.dwell = 1.5;
            a.route = route(w, a.pos.flat(), dest, a.radius());
            a.repath = 1.4;
            a.tagged = a.tagged.max(10.);
            a.yaw = bearing(dest - a.pos.flat());
        }
    }
    pub fn think(&mut self, w: &World, dt: f32) {
        let player = self.run.pos;
        let eye = self.eye();
        let crouch = self.motion.crouch;
        let suit = self.run.suit();
        let sense =
            (1. - crouch * if self.run.has(Skill::Prowler) { 0.68 } else { 0.47 }) * (1. - self.storm * 0.26);
        let protected = self
            .site
            .is_some_and(|i| self.run.free[i] && player.flat().distance(SITES[i].pos) < SITES[i].radius() - 3.);
        let mut alarm = [false; SITE_COUNT];
        let mut cries = vec![];
        let mut attacks = vec![];
        for idx in 0..self.active.len() {
            let id = self.active[idx];
            if !self.alive(id) {
                let corpse = &mut self.actors[id];
                corpse.death_age += dt;
                // A legendary trophy remains available until it is dressed.
                if corpse.quarry().is_some() {
                    corpse.death_age = corpse.death_age.min(2.);
                }
                continue;
            }
            // Only alerted troops can divert to allies. Commit through the
            // wind-up so a disappearing target never redirects a melee hit.
            // Advance the sensor clock before both target selection and LOS.
            // Otherwise the LOS refresh below resets it before selection can
            // ever see a zero on actors with a staggered initial scan.
            decay(&mut self.actors[id].sense, dt);
            let a = &self.actors[id];
            if a.windup <= 0. && a.charge <= 0. && a.sense <= 0. {
                let mut best = player.distance_squared(a.pos);
                let mut chosen = None;
                if a.aware() && !a.kind.passive() && !a.kind.boss() {
                    for (ally, pos) in self.allies() {
                        let d = pos.distance_squared(a.pos);
                        let cost = d / if a.ally_target == Some(ally) { 1.31 } else { 0.83 };
                        if d < 47. * 47. && cost < best && w.visible(a.head(), pos + Vec3::Y * 1.43) {
                            chosen = Some(ally);
                            best = cost;
                        }
                    }
                }
                self.actors[id].ally_target = chosen;
            }
            let a = &self.actors[id];
            let ally = a.ally_target.and_then(|ally| self.ally_position(ally));
            let (player, eye) = ally.map_or((player, eye), |p| (p, p + Vec3::Y * 1.43));
            let protected = protected && ally.is_none();
            let delta = player.flat() - a.pos.flat();
            // Movement follows the ground, but sight, sound and attack
            // range include height, particularly underneath the glider.
            let dist = player.distance(a.pos);
            let unit = delta.normalize_or_zero();
            // Fire has its own clock. Refreshing the duration with more
            // pellets does not add another tick or delay the next one.
            if self.actors[id].burn > 0. {
                let a = &mut self.actors[id];
                a.burn_tick += dt.min(a.burn);
                if a.burn_tick >= 0.2 - 0.00001 {
                    a.burn_tick -= 0.2;
                    let p = a.center();
                    self.hit_actor(w, id, 9. * self.run.growth().damage, false, p);
                    if !self.alive(id) {
                        continue;
                    }
                }
            }
            let a = &mut self.actors[id];
            let kind = a.kind;
            let boss = kind.boss();
            let prey = kind.passive();
            let wild = kind.wild();
            for t in [
                &mut a.flash,
                &mut a.tagged,
                &mut a.stagger,
                &mut a.cooldown,
                &mut a.dwell,
                &mut a.repath,
                &mut a.burn,
                &mut a.slow,
                &mut a.alert,
                &mut a.investigate,
            ] {
                decay(t, dt);
            }
            let before = a.pos;
            let old_stride = a.stride;
            if let Some(r) = a.quarry() {
                self.move_quarry(w, id, r, dt);
                self.actor_step(id, old_stride);
                self.trail_game(w, id, before, old_stride);
                self.remember_beast(id, r);
                continue;
            }
            if a.hunt.is_some() && self.follow_hunt(w, id, dt) {
                self.actor_step(id, old_stride);
                self.trail_game(w, id, before, old_stride);
                continue;
            }
            let a = &mut self.actors[id];
            // Marks and status effects still expire at sniper ranges. Distant
            // targets that have been hit flee or investigate, including prey.
            if dist > 216. && !a.aware() {
                a.moving = false;
                a.can_see = false;
                a.windup = 0.;
                a.burst_left = 0;
                a.charge = 0.;
                decay(&mut a.notice, dt * 0.66);
                continue;
            }
            if a.sense <= 0. {
                a.sense = self.rng.range(0.12, 0.26);
                a.can_see = dist < 126. && w.visible(a.head(), eye);
                if !a.can_see && dist < 7. {
                    a.can_see = w.sight(a.pos.flat(), player.flat());
                }
            }
            let facing = heading(a.yaw).dot(unit);
            let hearing = if self.motion.mounted {
                53.
            } else if self.motion.sprint {
                16.
            } else if crouch > 0.5 {
                1.31
            } else {
                4.1
            };
            let vision = if boss {
                96.
            } else if kind == Revenant(Biome::Glassfall) {
                98.
            } else if wild {
                if prey { 31. } else { 25. }
            } else if kind.ranged() {
                67.
            } else {
                48.
            };
            let sneaking = ally.is_none() && !self.motion.mounted && !self.motion.gliding;
            let hearing = if sneaking { hearing * suit.noise } else { hearing };
            let sense = if sneaking { sense * suit.visibility } else { sense };
            let detects = dist < hearing
                || (a.can_see
                    && dist < vision * sense
                    && (facing > -0.06 || dist < vision * sense * 0.36 || boss || wild));
            let alert = a.aware();
            if (detects || (alert && a.can_see)) && !protected {
                a.notice = (a.notice
                    + dt * if dist < 5. || boss || self.motion.mounted {
                        5.3
                    } else {
                        1.16 + 0.97 * (1. - dist / vision)
                    })
                .min(1.);
                if a.notice >= 1. || alert {
                    a.wake(player.flat());
                    if !alert && !prey {
                        cries.push((id, a.pos));
                    }
                }
            } else if !alert {
                decay(&mut a.notice, dt * 0.66);
            }
            if protected {
                a.alert = 0.;
                a.notice = 0.;
                a.windup = 0.;
                a.burst_left = 0;
                a.charge = 0.;
            }
            let alert = a.aware();
            if alert && !prey {
                self.combat = self.combat.max(if a.can_see { 4.5 } else { 0.51 });
                if let Some(site) = a.group.site() {
                    if SITES[site].kind == SiteKind::Town && self.run.resistance[site] == Resistance::Unaware {
                        self.run.resistance[site] = Resistance::Alerted;
                    }
                    if dist < 100. {
                        alarm[site] = true;
                    }
                }
            }
            if a.stagger > 0. {
                a.moving = false;
                continue;
            }
            if a.windup > 0. {
                decay(&mut a.windup, dt);
                a.moving = false;
                if a.windup <= 0. {
                    attacks.push(id);
                }
                continue;
            }
            let p = a.pos.flat();
            let mut wish = Vec2::ZERO;
            let mut speed = kind.speed() * if a.slow > 0. { if boss { 0.62 } else { 0.14 } } else { 1. };
            if a.charge > 0. {
                decay(&mut a.charge, dt);
                wish = heading(a.yaw);
                speed = 21.8;
                if dist < 2.74 && a.can_see {
                    attacks.push(id);
                }
            } else if alert {
                let mut dest = a.last_seen;
                let reach = if boss { 3.56 } else { 1.86 + kind.radius() };
                let ranged = kind.ranged();
                let dash = a.charge_attack() && dist < 34. && dist > 6.;
                let ready = dist
                    < if let Revenant(b) = kind {
                        b.foe().reach
                    } else if ranged {
                        if boss { 75. } else { 55. }
                    } else if dash {
                        34.
                    } else {
                        reach
                    };
                if prey {
                    dest = p - unit * 14. + unit.perp() * (a.stride * 0.41).sin() * 6.;
                    if p.distance(a.home) > 102. {
                        dest = a.home - unit.perp() * 26.;
                    }
                } else if a.can_see && a.cooldown <= 0. && ready {
                    a.aim = player.flat();
                    a.sightline = player + Vec3::Y * (eye.y - player.y) * 0.67;
                    a.yaw = bearing(unit);
                    a.windup = if let Revenant(b) = kind {
                        b.foe().windup
                    } else if boss {
                        if kind == Huntsman { 0.76 } else { 0.62 }
                    } else if ranged {
                        0.49
                    } else if kind == Brute || kind == Bear {
                        0.7
                    } else {
                        0.337
                    };
                    a.moving = false;
                    if let Revenant(b) = kind {
                        let origin = a.attack_origin();
                        self.sound(Sound::Windup(b), origin);
                    }
                    continue;
                } else if ranged && a.can_see && dist < if boss { 33. } else { 24. } {
                    let lateral = if id.is_multiple_of(2) { 1. } else { -1. };
                    dest = p + unit.perp() * (self.run.seconds * 0.7 + id as f32).sin() * 6. * lateral;
                    if dist < 12. {
                        dest -= unit * 5.;
                    }
                    speed *= 0.49;
                } else if !ranged && a.can_see && dist < reach * 0.68 {
                    dest = p;
                }
                if let Some(i) = a.group.site() {
                    let offset = dest - SITES[i].pos;
                    dest = SITES[i].pos + offset.clamp_length_max(if boss { 72. } else { 85. });
                }
                if let Group::Escort(r, _) = a.group {
                    let anchor = self.run.tithes[r].pos.flat();
                    dest = anchor + (dest - anchor).clamp_length_max(44.);
                }
                if matches!(a.group, Group::Ambush(_)) {
                    dest = a.home + (dest - a.home).clamp_length_max(50.);
                }
                if let Group::Detail(id, member) = a.group {
                    let leash = if member == 0 {
                        13.
                    } else if job(id).location.underground() {
                        35.
                    } else {
                        43.
                    };
                    dest = a.home + (dest - a.home).clamp_length_max(leash);
                }
                if (!a.can_see || !a.moving)
                    && !prey
                    && a.repath <= 0.
                    && dist > reach
                    && p.distance(dest) > 4.2
                {
                    a.route = route(w, p, dest, kind.radius());
                    a.repath = self.rng.range(0.91, 1.44);
                }
                if a.can_see && a.moving && a.repath < 0.37 {
                    a.route.clear();
                }
                while a.route.last().is_some_and(|q| q.distance(p) < 0.46) {
                    a.route.pop();
                }
                if let Some(next) = a.route.last() {
                    dest = *next;
                }
                if p.distance(dest) > 0.41 {
                    wish = (dest - p).normalize_or_zero();
                }
                if !prey && a.can_see {
                    a.yaw = bearing(unit);
                } else if wish != Vec2::ZERO {
                    a.yaw = bearing(wish);
                }
            } else if a.investigate > 0. {
                // Never learn the thrower's position from an impact. Continue
                // ordinary perception while following the path to the sound.
                if a.waypoint.distance(p) > 1.21 {
                    if a.repath <= 0. && !a.moving {
                        a.route = route(w, p, a.waypoint, kind.radius());
                        a.repath = 1.25;
                    }
                    while a.route.last().is_some_and(|q| q.distance(p) < 0.58) {
                        a.route.pop();
                    }
                    wish = (a.route.last().copied().unwrap_or(a.waypoint) - p).normalize_or_zero();
                    speed *= 0.72;
                    a.yaw += wrap(bearing(wish) - a.yaw) * (dt * 10.).min(1.);
                } else {
                    a.investigate = a.investigate.min(3.3);
                    a.yaw += 0.97 * (a.investigate * 2.62).cos() * dt;
                    a.route.clear();
                }
                if a.notice > 0.2 {
                    a.yaw = bearing(unit);
                    wish = Vec2::ZERO;
                }
                if a.investigate <= dt {
                    a.route.clear();
                    a.dwell = 0.;
                    a.waypoint = p;
                }
            } else {
                speed *= if prey { 0.18 } else { 0.31 };
                if a.waypoint.distance(p) < 1.4 {
                    if a.dwell <= 0. {
                        a.waypoint = a.home
                            + self.rng.offset(if matches!(a.group, Group::Detail(..)) {
                                3.5
                            } else if boss {
                                6.
                            } else if wild {
                                29.
                            } else {
                                15.
                            });
                        a.dwell = self.rng.range(3., 9.);
                    }
                } else {
                    wish = (a.waypoint - p).normalize_or_zero();
                    a.yaw += wrap(bearing(wish) - a.yaw) * (4. * dt).min(1.);
                    if a.dwell <= 0. {
                        a.waypoint = p;
                        a.dwell = 0.85;
                    }
                }
                if a.notice > 0.2 {
                    a.yaw = bearing(unit);
                    wish = Vec2::ZERO;
                }
            }
            if wish.length_squared() > 0.001 {
                let r = kind.radius();
                let mut next = w.slide(p + wish * speed * dt, a.pos.y, r);
                if !prey && (a.pos.y - player.y).abs() < 2.1 && next.distance(player.flat()) < 0.71 + r {
                    next = player.flat() - unit * (0.71 + r);
                    next = w.slide(next, a.pos.y, r);
                }
                if next.distance_squared(p) < 0.032 * (speed * dt).powi(2) {
                    if a.charge > 0. {
                        a.charge = 0.;
                        a.stagger = 0.63;
                    }
                    if !alert {
                        a.waypoint = p;
                        a.dwell = 1.57;
                    }
                    let tangent = wish.perp() * if id.is_multiple_of(2) { 1. } else { -1. };
                    next = w.slide(p + tangent * speed * dt, a.pos.y, r);
                }
                let moved = next.distance(p);
                a.speed = moved / dt;
                a.moving = moved > 0.15 * dt;
                a.stride += moved * (if wild { 4.3 } else { 3.72 }) * (1.64 / kind.height()).clamp(0.62, 1.47);
                a.pos = w.ground(next);
            } else {
                a.speed = 0.;
                a.moving = false;
            }
            self.actor_step(id, old_stride);
            if wild {
                self.trail_game(w, id, before, old_stride);
            }
        }
        for (source, p) in cries {
            self.sound(Sound::Howl, p);
            if !self.actors[source].kind.wild() {
                for &id in &self.active {
                    let a = &mut self.actors[id];
                    if a.alive() && !a.kind.wild() && a.pos.distance(p) < 26. {
                        a.wake(player.flat());
                    }
                }
            }
        }
        for id in attacks {
            self.attack(w, id);
        }
        self.reinforce(w, &alarm, dt);
        self.separate(w);
        if let Some(id) = self.nearest_boss
            && self.actors[id].alive()
        {
            self.boss_phase(w, id);
        }
    }
    fn actor_step(&mut self, id: usize, old_stride: f32) {
        let a = &self.actors[id];
        // Limit overlapping footsteps in a melee, leaving channels for gunfire.
        if self.foot_clock <= 0.
            && a.moving
            && (old_stride / 4.).floor() != (a.stride / 4.).floor()
            && a.pos.distance_squared(self.run.pos) < 23. * 23.
        {
            self.sound(if a.kind.wild() { Sound::Hoof } else { Sound::March }, a.pos);
            self.foot_clock = 0.077;
        }
    }
    fn separate(&mut self, w: &World) {
        let near: Vec<_> = self
            .active
            .iter()
            .copied()
            .filter(|&i| {
                self.actors[i].alive() && self.actors[i].pos.distance_squared(self.run.pos) < 95. * 95.
            })
            .collect();
        for (k, &i) in near.iter().enumerate() {
            for &j in &near[..k] {
                let a = &self.actors[i];
                let b = &self.actors[j];
                let r = a.radius() + b.radius() + 0.057;
                let v = a.pos.flat() - b.pos.flat();
                if v.length_squared() < r * r {
                    let push = if v.length_squared() < 0.0001 {
                        Vec2::X * 0.16
                    } else {
                        v.normalize() * (r - v.length()) * 0.52
                    };
                    let p = w.slide(a.pos.flat() + push, a.pos.y, a.radius());
                    let q = w.slide(b.pos.flat() - push, b.pos.y, b.radius());
                    self.actors[i].pos = w.ground(p);
                    self.actors[j].pos = w.ground(q);
                }
            }
        }
    }
    fn reinforce(&mut self, w: &World, alarm: &[bool; SITE_COUNT], dt: f32) {
        self.alarm_town = None;
        for (i, &danger) in alarm.iter().enumerate().skip(1) {
            if self.run.free[i] || SITES[i].kind != SiteKind::Town {
                continue;
            }
            if !danger {
                self.alarm[i] = 0.;
                continue;
            }
            let Some((point, pt)) = w.alarm(i) else { continue };
            if self.run.used.contains(&point) {
                continue;
            }
            if self.alarm[i] <= 0. {
                self.alarm[i] = 7.2;
                self.sound(Sound::Alarm, pt.pos);
            }
            self.alarm_town = Some(i);
            self.alarm[i] -= dt;
            if self.alarm[i] <= 0. {
                self.run.used.insert(point);
                self.run.raised.insert(point);
                self.run.resistance[i] = Resistance::Reinforced;
                self.alarm_town = None;
                for a in &mut self.actors {
                    if a.group == Group::Reserve(i) && a.hp > 0. {
                        a.enabled = true;
                        a.wake(self.run.pos.flat());
                        a.tagged = 5.;
                    }
                }
                self.cue(Sound::Alarm);
                self.message("The horn sounds    /    reinforcements incoming");
                self.search = 0.;
            }
        }
    }
    pub(super) fn warning(&mut self, w: &World, loc: Vec2, r: f32, delay: f32, damage: f32, cold: bool) {
        self.hazards.push(Hazard {
            pos: w.ground(loc),
            radius: r,
            remaining: delay,
            duration: delay,
            damage,
            element: if cold { Element::Ice } else { Element::Fire },
        });
    }
    fn mend(&mut self, w: &World, id: usize) -> bool {
        let origin = self.actors[id].head();
        let mut healed = 0;
        for &target in &self.active {
            let a = &mut self.actors[target];
            // Cantors cannot sustain one another, wildlife or their bishop.
            if !a.alive() || a.kind.wild() || a.kind.boss() || a.kind == Cantor || a.hp >= a.max_hp() {
                continue;
            }
            let q = a.center();
            if q.distance_squared(origin) > 27. * 27. || !w.visible(origin, q) {
                continue;
            }
            a.hp = (a.hp + 42. * a.toughness()).min(a.max_hp());
            a.tagged = a.tagged.max(1.7);
            self.traces.push(Trace { a: origin, b: q, color: vec3(1.57, 0.68, 4.), life: 0.43 });
            healed += 1;
            if healed == 3 {
                break;
            }
        }
        if healed > 0 {
            self.sound(Sound::Secret, origin);
            self.burst(origin, vec3(0.94, 0.32, 3.71), 16, 0.112, 3.41);
        }
        healed > 0
    }
    pub(super) fn attack(&mut self, w: &World, id: usize) {
        if !self.alive(id) {
            return;
        }
        let ally = self.actors[id].ally_target;
        let (eye, body) = if let Some(target) = ally {
            let Some(p) = self.ally_position(target) else { return };
            (p + Vec3::Y * 1.43, p + Vec3::Y)
        } else {
            (self.eye(), self.run.pos + Vec3::Y * self.standing_eye() * 0.65)
        };
        let a = &mut self.actors[id];
        let k = a.kind;
        let start = a.attack_origin();
        let dist = start.distance(eye);
        let phase = a.phase;
        let shot = a.attack_count;
        let dash = a.charge_attack();
        let scale = a.force();
        let name = a.name();
        if a.charge > 0. {
            a.charge = 0.;
        } else {
            a.attack_count += 1;
        }
        a.cooldown = match k {
            Revenant(b) => b.foe().recovery,
            Musketeer => 1.79,
            Hexer => 2.45,
            Brute | Bear => 1.66,
            Sawyer => 2.31,
            Cantor => 2.74,
            Rimeguard => 1.68,
            Matron => 1.78,
            Founder => 1.97,
            Bishop => 1.8,
            Santa => 1.44,
            Huntsman => 1.24,
            _ => 1.29,
        } * (1. - phase as f32 * 0.106);
        let aim = a.aim;
        if k == Cantor && self.mend(w, id) {
            return;
        }
        if dash && dist >= 3.45 {
            self.actors[id].charge = ((dist + 2.) / 21.8).min(1.49);
            self.sound(Sound::Boss, start);
            return;
        }
        if !k.ranged() || dist < 3.45 {
            let reach = if k.boss() { 4.77 } else { 2.54 + k.radius() };
            if dist <= reach && w.visible(start, eye) {
                let amount = match k {
                    Hound => 10.,
                    Wolf => 12.,
                    Brute => 26.,
                    Bear => 32.,
                    Huntsman => 30.,
                    _ if k.boss() => 26.,
                    _ => 14.,
                } * scale;
                if let Some(ally) = ally {
                    self.hurt_ally(ally, amount);
                } else {
                    if k == Rimeguard && self.motion.shield <= 0. {
                        self.motion.slowing = 1.23;
                    }
                    self.damage(amount, start, name);
                }
            }
            self.sound(Sound::Knife, start);
            return;
        }
        if let Revenant(b) = k {
            self.revenant_attack(w, id, b, start, body);
            return;
        }
        if k == Santa && phase > 0 && shot % 6 == 5 && self.processions.is_empty() {
            self.call_sleigh(start.flat());
            return;
        }
        self.sound(Sound::Arrow, start);
        if (k == Matron || k == Founder || k == Santa) && shot % 3 == 1 {
            let ice = k == Matron;
            let count = if k == Santa {
                8
            } else if ice {
                5
            } else {
                4
            };
            self.warning(w, aim, 5.68, 1.48, 47. * scale, ice);
            for i in 0..count {
                let d = heading(i as f32 * std::f32::consts::TAU / count as f32);
                let q = aim + d * (if ice { 6.9 } else { 9.3 });
                self.warning(w, q, if ice { 4.6 } else { 5.88 }, 1.83 + i as f32 * 0.13, 42. * scale, ice);
            }
            return;
        }
        if k == Bishop && shot % 4 == 1 {
            self.summon(w, id, 2);
            return;
        }
        let (kind, speed, damage, count, radius) = match k {
            Musketeer => (Missile::Round, 52., 12., 1, 0.02),
            Sawyer => (Missile::Saw, 19., 14., 3, 0.211),
            Cantor => (Missile::Hex, 24., 16., 1, 1.37),
            Hexer => (Missile::Hex, 23., 18., 1, 1.96),
            Matron => (Missile::Ice, 26., 14., 5, 0.16),
            Founder => (Missile::Ember, 24., 36., 1, 4.81),
            Bishop => (Missile::Hex, 22., 18., 3, 1.42),
            Santa if phase == 2 => (Missile::Ember, 32., 24., 5, 2.31),
            Santa if shot.is_multiple_of(2) => (Missile::Ice, 31., 17., 7, 0.14),
            _ => (Missile::Volley, 29., 19., 3, 0.1),
        };
        let mut target = body;
        if k == Musketeer {
            target += self.rng.sphere(0.17 + dist * 0.009);
        }
        if k.boss() {
            target += self.motion.velocity * 0.105;
        }
        let dir = (target - start).normalize_or_zero();
        for j in 0..count {
            let offset = j as f32 - (count as f32 - 1.) * 0.5;
            let velocity = glam::Quat::from_rotation_y(offset * 0.128) * dir * speed;
            self.projectiles.push(Projectile {
                kind,
                pos: start,
                velocity,
                life: 4.72,
                damage: damage * scale,
                radius,
            });
        }
    }
    fn summon(&mut self, w: &World, id: usize, n: usize) {
        let site = self.actors[id].group.site().unwrap();
        let alive = self
            .active
            .iter()
            .filter(|&&i| self.actors[i].group == Group::Summoned(site) && self.actors[i].alive())
            .count();
        if alive >= 6 {
            return;
        }
        let p = self.actors[id].pos.flat();
        for j in 0..n {
            let spawn = w.safe_pos(p + self.rng.dir() * 8., 0.68);
            let k = match j {
                0 => Hound,
                2 => Musketeer,
                _ => Thrall,
            };
            let mut a = Actor::new(k, Group::Summoned(site), w.ground(spawn), &mut self.rng);
            a.enlist(self.run.veteran);
            self.burst(a.center(), vec3(1.8, 0.14, 0.12), 31, 0.17, 4.);
            a.wake(self.run.pos.flat());
            self.actors.push(a);
        }
        self.search = 0.;
        self.sound(Sound::Howl, self.actors[id].pos);
    }
    fn boss_phase(&mut self, w: &World, id: usize) {
        let a = &self.actors[id];
        let k = a.kind;
        let ratio = a.hp / a.max_hp();
        let scale = a.force();
        let stage = if ratio < 0.33 {
            2
        } else if ratio < 0.67 {
            1
        } else {
            0
        };
        if stage <= a.phase {
            return;
        }
        let center = a.center();
        let p = a.pos.flat();
        self.actors[id].phase = stage;
        self.burst(center, vec3(4., 0.15, 0.034), 52, 0.27, 9.);
        self.cue(Sound::Boss);
        match k {
            Santa => {
                self.call_sleigh(p);
                self.summon(w, id, if stage == 1 { 3 } else { 4 });
                let line = if stage == 1 {
                    "I know every name carved into this snow. Yours is next."
                } else {
                    "I gave them gifts. Now they give me eternity."
                };
                self.say("Santa  /  The Hollow King", line);
            }
            Bishop => self.summon(w, id, 3),
            Matron => {
                let q = w.safe_pos(p + self.rng.dir() * 19., 1.4);
                self.actors[id].pos = w.ground(q);
                self.warning(w, p, 8., 1.37, 44. * scale, true);
            }
            Founder | Huntsman => {
                for j in 0..10 {
                    let q = p + heading(j as f32 * 0.628) * (if k == Huntsman { 10. } else { 15. });
                    self.warning(w, q, 5.6, 1.83, 46. * scale, false);
                }
            }
            _ => (),
        }
    }
}
