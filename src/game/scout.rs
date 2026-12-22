//! A rescued ranger follows the player on foot. Only a visible, alerted
//! threat draws fire. This leaves infiltration and target selection to the player.
use super::*;

pub struct Scout {
    pub name: &'static str,
    pub pos: Vec3,
    pub yaw: f32,
    pub stride: f32,
    pub pace: f32,
    pub hp: f32,
    pub cooldown: f32,
    pub hurt: f32,
    pub aiming: bool,
    pub travelling: bool,
    route: Vec<Vec2>,
    repath: f32,
    recovery: f32,
}
impl Scout {
    pub fn eye(&self) -> Vec3 {
        self.pos + Vec3::Y * 1.43
    }
    pub fn down(&self) -> bool {
        self.hp <= 0.
    }
    pub fn visible(&self) -> bool {
        !self.travelling
    }
    pub fn targetable(&self) -> bool {
        self.visible() && !self.down()
    }
}
impl Game {
    pub fn rally(&mut self, w: &World) {
        self.scout = None;
        if let Some(id) = self.run.scout
            && self.run.scout_active
        {
            let p = self.run.pos.flat() - heading(self.run.yaw + 0.49) * 3.1;
            self.scout = Some(Scout {
                name: SCOUTS[id],
                pos: w.ground(w.safe_pos(p, 0.48)),
                yaw: self.run.yaw,
                hp: self.run.scout_health(w),
                stride: 0.,
                pace: 0.,
                cooldown: 0.68,
                hurt: 0.,
                aiming: false,
                travelling: false,
                route: vec![],
                repath: 0.,
                recovery: 0.,
            });
        }
    }
    fn signal_scout(&mut self, w: &World) {
        if self.run.scout.is_none() {
            let (n, q) = w
                .prisons
                .iter()
                .enumerate()
                .map(|(n, &id)| (n, w.points[id].pos.flat()))
                .min_by(|(_, a), (_, b)| {
                    a.distance_squared(self.run.pos.flat()).total_cmp(&b.distance_squared(self.run.pos.flat()))
                })
                .unwrap();
            self.run.waypoint = Some(Waypoint::Rescue(n, q));
            self.message("Captive scout marked    /    press {use} to cut their bonds");
        } else if self.danger() {
            self.message("Regroup outside combat");
            return;
        } else {
            self.run.scout_active = !self.run.scout_active;
            self.rally(w);
            self.message(if self.run.scout_active {
                "Ranger called to your side"
            } else {
                "Ranger sent back to Last Hearth"
            });
        }
        self.save_due = true;
        self.cue(Sound::Click);
    }
    pub fn rescue(&mut self, w: &World, point: usize, id: usize) {
        if !self.run.used.insert(point) {
            return;
        }
        if matches!(self.run.waypoint,Some(Waypoint::Rescue(n,_)) if n==id) {
            self.run.waypoint = None;
        }
        self.run.scout = Some(id);
        self.run.scout_active = true;
        self.run.scrap += 45;
        self.run.kits = (self.run.kits + 1).min(self.run.max_kits());
        self.rally(w);
        if let Some(ally) = &mut self.scout {
            ally.pos = w.points[point].pos;
            ally.yaw = bearing(self.run.pos.flat() - ally.pos.flat());
        }
        self.xp(110);
        self.cue(Sound::Secret);
        self.announce(
            SCOUTS[id],
            format!("SCOUT FREED     /     {} OF {TOWNS}     /     +45 SCRAP", self.run.rescued(w)),
        );
        self.say(format!("{}  /  Ranger",SCOUTS[id]),"They cut our names into the cages. I'll fight beside you. Crouch and I'll hold fire. Signal with {scout} to send me home or call me back.");
        self.save_due = true;
    }
    pub fn hurt_scout(&mut self, damage: f32) {
        if let Some(ally) = &mut self.scout
            && ally.targetable()
        {
            ally.hp = (ally.hp - damage * self.difficulty).max(0.);
            ally.hurt = 0.21;
            ally.recovery = 9.;
            if ally.down() {
                ally.aiming = false;
                ally.pace = 0.;
                self.message("Ranger down    /    {use} with a medkit or leave combat");
            }
        }
    }
    pub fn revive(&mut self, w: &World) {
        if let Some(ally) = &mut self.scout
            && ally.down()
            && ally.visible()
        {
            if self.run.kits == 0 {
                self.message("Out of medkits    /    ranger recovers outside combat");
                return;
            }
            ally.hp = self.run.scout_health(w);
            ally.cooldown = 0.76;
            ally.recovery = 0.;
            self.run.kits -= 1;
            self.cue(Sound::Heal);
            self.message("Ranger revived");
            self.save_due = true;
        }
    }
    pub fn scout_turn(&mut self, w: &World, signal: bool, dt: f32) {
        if signal {
            self.signal_scout(w);
        }
        if self.scout.is_none() {
            return;
        }
        let player = self.run.pos.flat();
        let face = heading(self.run.yaw);
        let danger = self.danger();
        let s = self.scout.as_mut().unwrap();
        for t in [&mut s.repath, &mut s.hurt, &mut s.cooldown] {
            decay(t, dt);
        }
        if !danger {
            decay(&mut s.recovery, dt);
            if s.recovery <= 0. {
                let health = self.run.scout_health(w);
                if s.down() {
                    s.hp = health * 0.55;
                }
                s.hp = (s.hp + dt * 13.).min(health);
            }
        }
        s.travelling = self.motion.mounted || self.motion.gliding;
        if s.travelling || s.down() {
            return;
        }
        let mut p = s.pos.flat();
        let behind = player - face * 3.5 + face.perp() * 2.4;
        if p.distance_squared(player) > 64. * 64. {
            p = w.safe_pos(behind, 0.52);
            s.pos = w.ground(p);
            s.route.clear();
            s.repath = 0.;
        }
        // If another enemy hears a fight, a ranger may shoot back. Passive
        // game, enemies that have not noticed us, and sleeping wards are safe.
        let target = if self.motion.crouch < 0.25 {
            self.active
                .iter()
                .copied()
                .filter(|&id| {
                    let a = &self.actors[id];
                    a.alive()
                        && a.aware()
                        && (!a.kind.passive() || a.quarry().is_some())
                        && a.pos.distance_squared(s.pos) < 59. * 59.
                        && w.visible(s.eye(), a.center())
                })
                .min_by(|&a, &b| {
                    self.actors[a]
                        .pos
                        .distance_squared(s.pos)
                        .total_cmp(&self.actors[b].pos.distance_squared(s.pos))
                })
        } else {
            None
        };
        let distance = p.distance(player);
        let mut goal = if distance > if target.is_some() { 14. } else { 6. } { behind } else { p };
        let in_way = distance < 1.9 || (distance < 5. && (p - player).normalize_or_zero().dot(face) > 0.93);
        if in_way {
            goal = player + face.perp() * 3.27 - face * 0.2;
        }
        if goal == p || w.sight(p, goal) {
            s.route.clear();
        } else if s.repath <= 0. {
            s.route = super::ai::route(w, p, goal, 0.38);
            s.repath = 0.71;
        }
        while s.route.last().is_some_and(|v| p.distance(*v) < 0.44) {
            s.route.pop();
        }
        if let Some(&q) = s.route.last() {
            goal = q;
        }
        let step = (goal - p).clamp_length_max(
            dt * if distance > 11. {
                13.8
            } else if in_way {
                4.5
            } else {
                6.2
            },
        );
        let next = w.slide(p + step, s.pos.y, 0.38);
        let advance = next.distance(p);
        s.stride += advance * 3.81;
        s.pace = (advance / (dt * 4.2)).clamp(0., 1.);
        s.pos = w.ground(next);
        s.aiming = target.is_some();
        if let Some(id) = target {
            let end = self.actors[id].center();
            s.yaw = bearing(end.flat() - next);
            if s.cooldown <= 0. {
                s.cooldown = 1.19;
                let start = s.eye() + heading(s.yaw).at(-0.052) * 0.91;
                self.traces.push(Trace { a: start, b: end, color: vec3(0.36, 1.4, 1.5), life: 0.079 });
                self.sound(Sound::Shot(Style::Pistol), start);
                // Award the player shared XP but leave their hit marker intact.
                let marker = (self.hit, self.headshot, self.fatal);
                self.hit_actor(w, id, 26., false, end);
                (self.hit, self.headshot, self.fatal) = marker;
            }
        } else {
            let look = if advance > 0.0001 { bearing(next - p) } else { self.run.yaw };
            s.yaw += wrap(look - s.yaw) * (dt * 7.).min(1.);
        }
    }
}
