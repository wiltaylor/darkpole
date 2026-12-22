//! The Old Hunt. Follow three physical signs in order, bring down the
//! animal, then dress the body. Both injury and the carcass persist.
use super::*;
use serde::{Deserialize, Serialize};
pub struct Legend {
    pub name: &'static str,
    pub kind: Kind,
    pub title: &'static str,
    pub story: &'static str,
    pub warning: &'static str,
    pub trophy: &'static str,
    pub benefit: &'static str,
    pub clues: [&'static str; 3],
    pub lines: [&'static str; 3],
    pub hp: f32,
    pub scale: f32,
}
pub const LEGENDS: [Legend; 4] = [
    Legend {
        name: "Briarheart",
        kind: Kind::Stag,
        title: "The king's lead reindeer",
        story: "The King grew a thorn for every name he struck off the list. When the rack got too heavy, the lead stag tore out its reins and ran into Thornwald.",
        warning: "When the antlers dip, step across the charge. Fire while he turns.",
        trophy: "Red tine",
        benefit: "Sprint and glide 12% faster",
        clues: ["Splintered yoke", "Snagged reins", "Thorn crown"],
        lines: [
            "Nine brass rings. He dragged the whole hitch into the wood.",
            "The last strap snapped here. There are human teeth in the buckle.",
            "A fresh tine, still wet with sap. Listen for the hooves.",
        ],
        hp: 740.,
        scale: 1.57,
    },
    Legend {
        name: "The Ninth Hare",
        kind: Kind::Hare,
        title: "Ghost of the white floes",
        story: "A trapper on the Mere hung eight white pelts at her door. Come dawn there were nine. She took down the black one and her hand went blue to the wrist.",
        warning: "Keep moving out of the ice. The hare blinks to fresh snow after each cast.",
        trophy: "Silver paw",
        benefit: "Tea, broth and stew last 50% longer",
        clues: ["Empty snare", "Blue fur", "Ice nest"],
        lines: [
            "The wire is frozen shut. Tracks lead away from inside it.",
            "Under the white hairs, a layer of ice the colour of a drowned man's lips.",
            "Eight little skulls in the nest. There's room for one more.",
        ],
        hp: 448.,
        scale: 2.27,
    },
    Legend {
        name: "Kilnjaw",
        kind: Kind::Wolf,
        title: "Hound of the slag pits",
        story: "Voss fed a wolf the scraps from his furnace. It ate the ladle, then the hand that held it. The iron behind its ribs is still hot enough to work.",
        warning: "Watch the flanks. The wolf leaves a line of burning ground behind its rush.",
        trophy: "Coal fang",
        benefit: "Reload all weapons 15% faster",
        clues: ["Burnt collar", "Gnawed iron", "Coal bed"],
        lines: [
            "The bell on this collar has melted to a single drop.",
            "Something chewed through a full length of anchor chain.",
            "A wolf sleeps here. Even the snow beneath it burns.",
        ],
        hp: 850.,
        scale: 1.87,
    },
    Legend {
        name: "The Bell Eater",
        kind: Kind::Bear,
        title: "Last bear of the high pass",
        story: "When the monks ran out of food they drew lots to feed the bear outside. It swallowed the last of them in his vestments. You can still hear the bells.",
        warning: "Give the bear space. Its roar sends a wave of frost across the ground.",
        trophy: "Iron hide",
        benefit: "Take 10% less damage",
        clues: ["Torn vestments", "Shattered bell", "Frozen ribs"],
        lines: [
            "Cloth from the high chapel. The dark patches are older than the snow.",
            "A bell cracked in half. Both sides bear the same deep bite.",
            "These are pilgrims. The bear has been eating them one by one.",
        ],
        hp: 1260.,
        scale: 1.67,
    },
];
#[derive(Clone, Copy, Default, Debug, Serialize, Deserialize, PartialEq)]
pub enum HuntStage {
    #[default]
    Trail,
    Track,
    Den,
    Beast {
        pos: Vec2,
        hp: f32,
    },
    Taken,
}
impl HuntStage {
    pub fn clue(self) -> Option<usize> {
        match self {
            Self::Trail => Some(0),
            Self::Track => Some(1),
            Self::Den => Some(2),
            _ => None,
        }
    }
    pub fn target(self, w: &World, r: usize) -> Option<Vec2> {
        match self {
            Self::Beast { pos, .. } => Some(pos),
            Self::Taken => None,
            _ => self.clue().map(|i| w.hunt_paths[r][i]),
        }
    }
    pub fn valid(self, w: &World, r: usize) -> bool {
        match self {
            Self::Beast { pos, hp } => {
                (0.0..=LEGENDS[r].hp).contains(&hp)
                    && pos.is_finite()
                    && pos.abs().max_element() <= LIMIT
                    && pos.distance(w.hunt_paths[r][3]) <= 220.
            }
            _ => true,
        }
    }
    pub fn action(self, r: usize) -> &'static str {
        match self {
            Self::Beast { hp, .. } if hp > 0. => "Hunt the beast",
            Self::Beast { .. } => "Dress the kill",
            Self::Taken => "Trophy claimed",
            _ => LEGENDS[r].clues[self.clue().unwrap()],
        }
    }
}
impl Run {
    pub fn trophy(&self, r: usize) -> bool {
        self.hunts[r] == HuntStage::Taken
    }
    pub fn mark_hunt(&mut self, w: &World, r: usize) -> bool {
        if let Some(p) = self.hunts[r].target(w, r) {
            self.waypoint = Some(Waypoint::Hunt(r, p));
            return true;
        }
        false
    }
}
impl Game {
    pub(super) fn restore_quarry(&mut self, w: &World, r: usize) {
        let HuntStage::Beast { pos, hp } = self.run.hunts[r] else { return };
        let mut rng = Rng::new(0x7307 + r as u32);
        let mut a = Actor::new(LEGENDS[r].kind, Group::Quarry(r), w.ground(pos), &mut rng);
        a.home = w.hunt_paths[r][3];
        a.yaw = bearing(self.run.pos.flat() - pos);
        a.hp = hp;
        a.cooldown = 1.6;
        a.tagged = 15.;
        if hp == 0. {
            a.death_age = 1.;
        }
        self.actors.push(a);
        self.search = 0.;
    }
    pub fn examine(&mut self, w: &World, r: usize) {
        let Some(n) = self.run.hunts[r].clue() else { return };
        let beast = &LEGENDS[r];
        self.say(beast.clues[n], beast.lines[n]);
        self.run.hunts[r] = match n {
            0 => HuntStage::Track,
            1 => HuntStage::Den,
            _ => HuntStage::Beast { pos: w.hunt_paths[r][3], hp: beast.hp },
        };
        self.run.mark_hunt(w, r);
        self.cue(Sound::Secret);
        self.xp(25);
        if n == 2 {
            self.restore_quarry(w, r);
            self.sound(Sound::Howl, w.ground(w.hunt_paths[r][3]));
            self.message(beast.warning);
        } else {
            self.message(format!("{}    /    Sign {} of 3", beast.name, n + 1));
        }
        self.save_due = true;
    }
    pub(super) fn take_trophy(&mut self, r: usize) {
        if !matches!(self.run.hunts[r],HuntStage::Beast{hp,..} if hp==0.) {
            return;
        }
        self.run.hunts[r] = HuntStage::Taken;
        if matches!(self.run.waypoint,Some(Waypoint::Hunt(id,_)) if r==id) {
            self.run.waypoint = None;
        }
        self.xp(185);
        self.run.scrap += 120;
        self.cue(Sound::Victory);
        self.announce(LEGENDS[r].trophy, LEGENDS[r].benefit);
        self.message("Trophy sent to Last Hearth    /    +185 XP    +120 scrap");
        self.save_due = true;
    }
    pub(super) fn remember_beast(&mut self, id: usize, r: usize) {
        let a = &self.actors[id];
        let pos = a.pos.flat();
        self.run.hunts[r] = HuntStage::Beast { pos, hp: a.hp };
        if matches!(self.run.waypoint,Some(Waypoint::Hunt(i,_)) if i==r) {
            self.run.waypoint = Some(Waypoint::Hunt(r, pos));
        }
    }
}

impl Game {
    /// Each attack locks in a bearing or a point during its windup. There's
    /// time to get off that line, even if the quarry has already seen you.
    pub(super) fn move_quarry(&mut self, w: &World, id: usize, r: usize, dt: f32) {
        let hero = self.run.pos;
        let a = &mut self.actors[id];
        a.target_scout = false;
        a.moving = false;
        let origin = a.pos;
        let p = origin.flat();
        let delta = hero.flat() - p;
        let d = origin.distance(hero);
        let dir = delta.normalize_or(heading(a.yaw));
        let engaged = d < 104. && hero.flat().distance(a.home) < 135.;
        let home = a.home;
        if !engaged {
            a.alert = 0.;
            a.windup = 0.;
            a.charge = 0.;
            if p.distance(home) > 4. {
                quarry_step(a, w, home, 5.2, dt);
            }
            return;
        }
        self.combat = self.combat.max(2.4);
        a.wake(hero.flat());
        a.tagged = 3.;
        if a.sense <= 0. {
            a.sense = 0.11;
            a.can_see = w.visible(a.head(), hero + Vec3::Y * 1.35);
        }
        let cast = [33., 52., 23., 14.][r];
        let slow = if a.slow > 0. { 0.42 } else { 1. };
        if a.charge > 0. {
            let velocity = heading(a.yaw) * if r == 0 { 27. } else { 23. } * slow;
            let move_time = dt.min(a.charge);
            a.charge -= move_time;
            let desired = p + velocity * move_time;
            let next = w.slide(desired, origin.y, a.radius());
            if next.distance_squared(desired) > 0.0005 {
                a.charge = 0.;
            }
            pace(a, w, next, dt);
            if next.distance(hero.flat()) < a.radius() + 0.94
                && (hero.y - a.pos.y).abs() < 2.7
                && w.visible(a.center(), hero + Vec3::Y)
            {
                a.charge = 0.;
                self.damage(if r == 0 { 42. } else { 31. }, origin, LEGENDS[r].name);
                self.cue(Sound::Impact);
            }
            return;
        }
        if a.windup > 0. {
            decay(&mut a.windup, dt);
            if a.windup <= 0. {
                self.beast_attack(w, id, r);
            }
            return;
        }
        if a.cooldown <= 0. && d <= cast && a.can_see {
            a.windup = [0.88, 0.68, 0.62, 0.91][r];
            a.yaw = bearing(dir);
            a.aim = hero.flat();
            a.route.clear();
            self.sound(Sound::Howl, origin);
            return;
        }
        // The stag recovers after a missed charge. The wolf circles to
        // start its next lunge from the opposite flank.
        let to = if r == 2 && a.cooldown > 0.4 && d < 17. {
            let side = if a.attack_count.is_multiple_of(2) { 1. } else { -1. };
            hero.flat() + dir.perp() * side * 11.
        } else if a.can_see && d < cast * 0.86 {
            a.yaw += wrap(bearing(dir) - a.yaw) * (dt * 3.71).min(1.);
            return;
        } else {
            hero.flat()
        };
        quarry_step(a, w, to, [8.7, 7.7, 12.9, 6.9][r] * slow, dt);
    }
    fn beast_attack(&mut self, w: &World, id: usize, r: usize) {
        let a = &mut self.actors[id];
        let origin = a.pos;
        let from = origin.flat();
        let facing = heading(a.yaw);
        let aimed = a.aim;
        a.cooldown = [2.72, 2.31, 2.43, 2.95][r];
        a.attack_count += 1;
        match r {
            0 | 2 => {
                let speed = if r == 0 { 27. } else { 23. };
                let range = from.distance(aimed) + 4.;
                a.charge = range / speed;
                if r == 2 {
                    let end = w.ray(origin + Vec3::Y, facing.at(0.), range);
                    for i in 0..=5 {
                        let offset = 3.7 * i as f32;
                        if offset > end {
                            break;
                        }
                        self.warning(w, from + facing * offset, 2.38, 1.21 + offset / speed, 29., false);
                    }
                }
            }
            1 => {
                let mut best = origin;
                for _ in 0..16 {
                    let q = aimed + self.rng.dir() * self.rng.range(15., 27.);
                    if q.distance(a.home) < 92. && w.clear(q, a.radius() + 0.4) && q.distance(from) > 10. {
                        best = w.ground(q);
                        if w.visible(best + Vec3::Y, aimed.at(w.height(aimed) + 1.5)) {
                            break;
                        }
                    }
                }
                a.pos = best;
                a.yaw = bearing(aimed - best.flat());
                a.repath = 0.;
                a.sense = 0.;
                self.warning(w, aimed, 3.9, 1.05, 43., true);
                for p in [best, origin] {
                    self.burst(p + Vec3::Y * 0.63, vec3(0.22, 1.19, 3.5), 48, 0.11, 6.);
                }
                self.sound(Sound::Bell, best);
            }
            _ => {
                self.warning(w, from, 6.2, 0.76, 71., true);
                for i in 0..3 {
                    self.warning(
                        w,
                        from + facing * (6.2 + 4.2 * i as f32),
                        3.29,
                        1.02 + i as f32 * 0.23,
                        47.,
                        true,
                    );
                }
                self.sound(Sound::Boss, origin);
            }
        }
    }
}
fn pace(a: &mut Actor, w: &World, next: Vec2, dt: f32) {
    let dist = next.distance(a.pos.flat());
    a.pos = w.ground(next);
    a.stride += dist * 3.3 / a.scale();
    a.speed = dist / dt;
    a.moving = a.speed > 0.17;
}
fn quarry_step(a: &mut Actor, w: &World, to: Vec2, speed: f32, dt: f32) {
    let p = a.pos.flat();
    if a.repath <= 0. {
        a.route = if w.sight(p, to) { vec![] } else { super::ai::route(w, p, to, a.radius()) };
        a.repath = 0.53;
    }
    while a.route.last().is_some_and(|q| q.distance(p) < 0.64) {
        a.route.pop();
    }
    let aim = a.route.last().copied().unwrap_or(to);
    let dir = (aim - p).normalize_or_zero();
    let step = dir * speed * dt;
    let mut q = w.slide(p + step, a.pos.y, a.radius());
    if q.distance_squared(p) < step.length_squared() * 0.05 {
        a.repath = a.repath.min(0.12);
        q = w.slide(p + step.perp(), a.pos.y, a.radius());
    }
    a.yaw += wrap(bearing(dir) - a.yaw) * (dt * 6.42).min(1.);
    pace(a, w, q, dt);
}
