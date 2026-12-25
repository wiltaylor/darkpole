//! Fixed-step single-player simulation. A Run is the persistent campaign.
//! Actors, transients, and presentation cues are rebuilt around it on load.
mod actor;
mod warbands;
pub use warbands::{DANGEROUS_GAP, Rank, SPORE_DELAY, SPORE_INTERVAL};
mod progression;
pub use progression::*;
mod armour;
pub use armour::*;
mod trade;
pub use trade::*;
mod workshop;
pub use workshop::*;
mod tithe;
pub use tithe::*;
mod ai;
mod arsenal;
mod combat;
mod hunt;
mod legends;
pub use hunt::*;
pub use legends::*;
mod heart;
pub use heart::*;
mod interact;
mod movement;
mod opening;
pub use opening::*;
mod snowmobile;
pub use snowmobile::*;
mod quests;
pub use quests::*;
mod rescue;
pub use rescue::Survivor;
mod run;
mod sleigh;
pub use sleigh::*;
mod scout;
mod support;
use crate::{math::*, world::*};
pub use actor::*;
pub use arsenal::*;
use glam::{Vec2, Vec3, vec2, vec3};
pub use interact::*;
pub use run::*;
pub use scout::*;
use std::collections::VecDeque;
pub use support::*;

#[derive(Clone, Copy, Default)]
pub struct Controls {
    pub movement: Vec2,
    pub look: Vec2,
    pub fire: bool,
    pub shot: bool,
    pub aim: bool,
    pub sprint: bool,
    pub crouch: bool,
    pub stone: bool,
    pub hold_stone: bool,
    pub jump: bool,
    pub heal: bool,
    pub reload: bool,
    pub melee: bool,
    pub grenade: bool,
    pub hold_grenade: bool,
    pub bait: bool,
    pub hold_bait: bool,
    pub command_scout: bool,
    pub beacon: bool,
    pub ability: bool,
    pub interact: bool,
    pub scope: bool,
    pub select: Option<usize>,
    pub scroll: i32,
}
impl Controls {
    pub fn held(self) -> Self {
        Self {
            movement: self.movement,
            fire: self.fire,
            aim: self.aim,
            sprint: self.sprint,
            crouch: self.crouch,
            scope: self.scope,
            hold_grenade: self.hold_grenade,
            hold_bait: self.hold_bait,
            hold_stone: self.hold_stone,
            ..Self::default()
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub enum Sound {
    Windup(Biome),
    Ability(Class),
    Shot(Style),
    Reload,
    Click,
    Brass,
    Step,
    IceStep,
    StoneStep,
    March,
    Hoof,
    Land,
    Knife,
    Hit,
    Head,
    Kill,
    Impact,
    Boom,
    Arrow,
    Pickup,
    Heal,
    Skill,
    Bell,
    Howl,
    Boss,
    Bells,
    Alarm,
    Hurt,
    Pulse,
    Death,
    Secret,
    Travel,
    Radio(bool),
    Page,
    Victory,
}
pub struct Cue {
    pub sound: Sound,
    pub gain: f32,
    pub pan: f32,
}
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Signal {
    None,
    Cook,
    Shop(usize),
    Quest(usize),
    Machinist,
    Hire(usize),
    Death,
    Victory,
}
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Missile {
    Harpoon,
    Chime,
    Stone,
    Bait,
    Ice,
    Hex,
    Ember,
    Round,
    Grenade,
    Shell,
    Volley,
    Saw,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Throwable {
    #[default]
    Grenade,
    Bait,
    Stone,
}
pub const THROW_TIME: f32 = 0.596;
pub const PIN: f32 = 0.397;
pub const RELEASE: f32 = 0.293;
pub const GRENADE_GRAVITY: f32 = 15.1;
pub struct Projectile {
    pub kind: Missile,
    pub pos: Vec3,
    pub velocity: Vec3,
    pub life: f32,
    pub damage: f32,
    pub radius: f32,
}
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Element {
    Ice,
    Fire,
    Spores,
}
pub struct Hazard {
    pub pos: Vec3,
    pub radius: f32,
    pub remaining: f32,
    pub duration: f32,
    pub damage: f32,
    pub element: Element,
}
pub struct Particle {
    pub pos: Vec3,
    pub velocity: Vec3,
    pub color: Vec3,
    pub radius: f32,
    pub life: f32,
    pub max: f32,
    pub gravity: f32,
}
pub struct Casing {
    pub pos: Vec3,
    pub velocity: Vec3,
    pub axis: Vec3,
    pub spin: f32,
    pub shell: bool,
    pub landed: bool,
    pub age: f32,
}
pub struct Trace {
    pub a: Vec3,
    pub b: Vec3,
    pub color: Vec3,
    pub life: f32,
}
pub struct Track {
    pub p: Vec2,
    pub forward: Vec2,
    pub age: f32,
    pub sled: bool,
}
pub struct Toast {
    pub text: String,
    pub time: f32,
}
pub struct Announcement {
    pub title: String,
    pub line: String,
    pub time: f32,
}
#[derive(Default)]
pub struct Motion {
    pub velocity: Vec3,
    pub air: bool,
    pub gliding: bool,
    pub mounted: bool,
    pub crouch: f32,
    pub sprint: bool,
    pub walk: f32,
    pub sway: f32,
    pub bob: f32,
    pub slide: f32,
    pub land: f32,
    pub stamina: f32,
    pub slowing: f32,
    pub collision: f32,
    pub shield: f32,
    pub escort_pace: f32,
}
#[derive(Default)]
pub struct Hands {
    pub laser: Option<Laser>,
    pub wait_for_release: bool,
    pub ads: f32,
    pub focus: f32,
    pub kick: f32,
    pub recoil: f32,
    pub cooldown: f32,
    pub reload: f32,
    pub flash: f32,
    pub melee: f32,
    pub switching: f32,
    pub sway: Vec2,
    pub heal: f32,
    pub throw: f32,
    pub object: Throwable,
    pub scoping: bool,
}
/// The bell protects a keeper from shots outside the arena.
pub const WARD_RANGE: f32 = 110.;
pub const SIGHT_RANGE: f32 = 560.;
pub struct Game {
    pub run: Run,
    pub gain: XpGain,
    pub motion: Motion,
    pub hands: Hands,
    pub actors: Vec<Actor>,
    pub scout: Option<Scout>,
    pub escaping: Vec<Survivor>,
    pub baits: VecDeque<Bait>,
    pub spoor: VecDeque<Spoor>,
    pub projectiles: Vec<Projectile>,
    pub hazards: Vec<Hazard>,
    pub processions: Vec<Procession>,
    pub particles: Vec<Particle>,
    pub casings: VecDeque<Casing>,
    pub traces: Vec<Trace>,
    pub tracks: VecDeque<Track>,
    pub signal: Signal,
    pub rng: Rng,
    pub cues: Vec<Cue>,
    pub alarm: [f32; SITE_COUNT],
    pub site: Option<usize>,
    pub dungeon: Option<usize>,
    pub biome: Biome,
    pub timesince_hit: f32,
    pub combat: f32,
    pub hurt: f32,
    pub last_damage: f32,
    pub hit: f32,
    pub deflected: f32,
    pub headshot: bool,
    pub fatal: bool,
    pub shake: f32,
    pub toast: VecDeque<Toast>,
    pub banner: Option<Announcement>,
    pub dialogue: Option<Announcement>,
    pub save_due: bool,
    pub difficulty: f32,
    pub storm: f32,
    pub prompt: Option<Interaction>,
    pub active: Vec<usize>,
    pub markers: Vec<usize>,
    pub nearest_boss: Option<usize>,
    pub alarm_town: Option<usize>,
    pub note: String,
    search: f32,
    step: u32,
    foot_clock: f32,
}
impl Game {
    pub fn new(w: &World, mut run: Run) -> Self {
        for &alarm in &run.raised {
            if let PointKind::Alarm(i) = w.points[alarm].kind {
                run.resistance[i] = Resistance::Reinforced;
            }
        }
        // A pre-quest save may have a free machine on the road.
        // Keep the hunter at their checkpoint and return that fleet to town.
        if !run.cold_start.complete() {
            run.snowmobiles = Default::default();
            run.fleet = Default::default();
            if matches!(run.waypoint, Some(Waypoint::Snowmobile(..))) {
                run.waypoint = run.opening.rune_ready().then_some(Waypoint::ColdStart);
            }
        }
        let actors = populate(w, &run);
        let start = run.seconds == 0.;
        let p = run.pos.flat();
        let floor = w.floor(p, run.pos.y, 0.42);
        // A deck is a valid checkpoint. Midair saves instead use the surface
        // below the player, never a point inside the tower walls.
        if floor > w.height(p) + 0.2 && (w.slide(p, floor, 0.42) - p).length_squared() < 0.0001 {
            run.pos = p.at(floor);
        } else {
            run.pos = w.ground(w.safe_pos(p, 0.43));
        }
        let mounted = run.driving().is_some();
        let mut game = Self {
            run,
            gain: XpGain::default(),
            actors,
            scout: None,
            escaping: vec![],
            motion: Motion { stamina: 100., shield: 2., mounted, ..Default::default() },
            baits: VecDeque::new(),
            spoor: VecDeque::new(),
            hands: Hands::default(),
            projectiles: vec![],
            hazards: vec![],
            processions: vec![],
            particles: vec![],
            casings: VecDeque::new(),
            traces: vec![],
            tracks: VecDeque::new(),
            signal: Signal::None,
            rng: Rng::new(0x8430),
            cues: vec![],
            alarm: [0.; SITE_COUNT],
            site: None,
            dungeon: None,
            biome: Biome::at(p),
            timesince_hit: 10.,
            combat: 0.,
            hurt: 0.,
            last_damage: 0.,
            hit: 0.,
            deflected: 0.,
            headshot: false,
            fatal: false,
            shake: 0.,
            toast: VecDeque::new(),
            banner: None,
            dialogue: None,
            save_due: false,
            difficulty: 1.,
            storm: 0.,
            prompt: None,
            active: vec![],
            markers: vec![],
            nearest_boss: None,
            alarm_town: None,
            note: String::new(),
            search: 0.,
            step: 0,
            foot_clock: 0.,
        };
        game.rally(w);
        game.place_tithes(w, true, 0.);
        for r in 0..4 {
            game.restore_quarry(w, r);
        }
        // Restoring a checkpoint is not a new arrival. Retain spent rounds,
        // charges and active food effects inside liberated settlements.
        let saved_site = closest(game.run.pos.flat(), |_| true);
        if !game.run.opening.convoy()
            && game.run.free[saved_site]
            && game.run.pos.flat().distance(SITES[saved_site].pos) < SITES[saved_site].radius() + 24.
        {
            game.site = Some(saved_site);
        }
        game.resume_convoy(w);
        if game.run.hp <= 0. {
            game.respawn(w);
        }
        game.dungeon = w.dungeon_at(game.run.pos);
        game.scan(w);
        if start && !game.run.opening.convoy() {
            game.announce("Last Hearth", "NORTHERN FRONT     /     THE LAST FREE CITY");
        }
        game
    }
    pub fn weapon_changed(&mut self) {
        self.hands.laser = None;
        self.hands.reload = 0.;
        self.hands.ads = 0.;
        self.hands.switching = 0.27;
        self.hands.cooldown = self.hands.cooldown.max(0.2);
    }
    pub fn standing_eye(&self) -> f32 {
        if self.motion.mounted { 1.73 } else { 1.72 - self.motion.crouch * 0.61 - self.motion.slide * 0.23 }
    }
    pub fn eye(&self) -> Vec3 {
        self.run.pos + Vec3::Y * (self.standing_eye() + self.motion.bob - self.motion.land * 0.105)
    }
    pub fn direction(&self) -> Vec3 {
        look(self.run.yaw, self.run.pitch + self.hands.recoil)
    }
    pub fn speed(&self) -> f32 {
        self.motion.velocity.flat().length()
    }
    pub fn home(&self) -> bool {
        self.site.is_some_and(|i| self.run.free[i])
    }
    pub fn zoom(&self) -> f32 {
        mix(1., self.run.gun().zoom, self.hands.ads) * mix(1., 4.8, self.hands.focus)
    }
    pub fn alive(&self, id: usize) -> bool {
        let a = &self.actors[id];
        a.alive() && a.group.site().is_none_or(|i| self.run.open(i) && !self.run.free[i])
    }
    pub fn warded(&self, id: usize) -> bool {
        let a = &self.actors[id];
        a.kind.boss() && a.pos.distance_squared(self.run.pos) > WARD_RANGE * WARD_RANGE
    }
    pub fn remaining(&self, site: usize) -> usize {
        self.actors.iter().filter(|a| a.alive() && a.group.site() == Some(site)).count()
    }
    pub fn cue(&mut self, sound: Sound) {
        self.cues.push(Cue { sound, gain: 1., pan: 0. });
    }
    pub fn sound(&mut self, sound: Sound, p: Vec3) {
        let off = p - self.run.pos;
        let pan = heading(self.run.yaw).perp().dot(off.flat().normalize_or_zero());
        self.cues.push(Cue { sound, pan, gain: 1. / (1. + off.length() * 0.056) });
    }
    pub fn announce(&mut self, title: impl Into<String>, line: impl Into<String>) {
        self.banner = Some(Announcement { title: title.into(), line: line.into(), time: 4.5 });
    }
    pub fn say(&mut self, title: impl Into<String>, line: impl Into<String>) {
        self.dialogue = Some(Announcement { title: title.into(), line: line.into(), time: 8.2 });
    }
    pub fn message(&mut self, text: impl Into<String>) {
        let text = text.into();
        if self.toast.back().is_some_and(|t| t.text == text) {
            return;
        }
        self.toast.push_back(Toast { text, time: 3.7 });
        if self.toast.len() > 4 {
            self.toast.pop_front();
        }
    }

    fn contracts(&mut self) {
        for (i, n) in self.run.task_progress().into_iter().enumerate() {
            let c = &CONTRACTS[i];
            if !self.run.contracts[i] && n >= c.target {
                self.run.contracts[i] = true;
                self.run.scrap += c.reward;
                self.xp(115);
                self.cue(Sound::Secret);
                self.message(format!("{}    +{} scrap", c.title, c.reward));
                self.save_due = true;
            }
        }
    }
    pub fn update(&mut self, w: &World, input: Controls, dt: f32) {
        if self.signal != Signal::None {
            return;
        }
        let previous = self.run.seconds;
        self.run.seconds += dt;
        self.timesince_hit += dt;
        for t in [
            &mut self.hurt,
            &mut self.gain.remaining,
            &mut self.hit,
            &mut self.deflected,
            &mut self.shake,
            &mut self.combat,
            &mut self.motion.shield,
            &mut self.motion.slowing,
            &mut self.run.broth,
            &mut self.run.tea,
            &mut self.run.stew,
            &mut self.search,
            &mut self.foot_clock,
        ] {
            decay(t, dt);
        }
        for t in &mut self.toast {
            t.time -= dt;
        }
        self.toast.retain(|t| t.time > 0.);
        for b in [&mut self.banner, &mut self.dialogue] {
            if let Some(a) = b {
                a.time -= dt;
                if a.time <= 0. {
                    *b = None;
                }
            }
        }
        self.step = self.step.wrapping_add(1);
        self.place_tithes(w, false, dt);
        if self.run.opening == Opening::Truck {
            self.ride(w, input, previous, dt);
            return;
        }
        self.movement(w, input, dt);
        if self.search <= 0. || w.dungeon_at(self.run.pos) != self.dungeon {
            self.scan(w);
        }
        self.class_turn(w, input.ability, dt);
        self.weapons(w, input, dt);
        self.support_turn(w, dt);
        self.scout_turn(w, input.command_scout, dt);
        self.escape_turn(w, dt);
        while self.baits.front().is_some_and(|b| b.expires <= self.run.seconds) {
            self.baits.pop_front();
        }
        while self.spoor.front().is_some_and(|p| p.born + 56. < self.run.seconds) {
            self.spoor.pop_front();
        }
        self.think(w, dt);
        self.physics(w, dt);
        self.race_sleighs(w, dt);
        self.heartbeat(w, dt);
        if self.run.opening.convoy() && self.run.hp > 0. {
            self.convoy_turn(w, dt);
        }
        self.update_interactions(w, input.interact);
        if input.reload
            && !input.interact
            && self.signal == Signal::None
            && let Some(id) = self.exchange_bay(w)
        {
            self.signal = Signal::Hire(id);
        }
        self.contracts();
        let hp = self.run.max_hp();
        if self.run.hp <= 0. {
            self.die();
        } else if self.timesince_hit > 6. && self.combat <= 0. {
            let limit = if self.run.has(Skill::SecondWind) || self.home() { hp } else { hp * 0.48 };
            if self.run.hp < limit {
                self.run.hp = (self.run.hp + dt * 6. * self.run.suit().recovery).min(limit);
            }
        }
        self.run.hp = self.run.hp.min(hp);
        let f = (self.run.seconds * 0.019 + 0.33).sin() * 0.5 + 0.5;
        self.storm = smooth(0.84, 1., f) * if self.run.free[CITADEL] { 0.23 } else { 0.86 };
    }
    pub fn enter_biome(&mut self, b: Biome) {
        self.biome = b;
        if self.banner.is_none() && self.dungeon.is_none() && self.nearest_boss.is_none() && !self.danger() {
            self.announce(
                b.name(),
                format!(
                    "{}    /    LEVEL {}    /    {}",
                    SITES[b.seat()].name.to_uppercase(),
                    b.danger(self.run.veteran),
                    b.foe().name.to_uppercase()
                ),
            );
        }
    }
    pub fn scan(&mut self, w: &World) {
        self.search = 0.21;
        self.scan_quests(w);
        let p = self.run.pos.flat();
        let eye = self.eye();
        let mut boss = None;
        self.active.clear();
        for (id, a) in self.actors.iter().enumerate() {
            let d = a.pos.flat().distance_squared(p);
            if self.run.opening.convoy() && !matches!(a.group, Group::Ambush(_))
                || d > (SIGHT_RANGE + 15.).powi(2)
                || (!a.enabled)
                || (a.hp <= 0. && (a.looted || a.death_age > 190.))
            {
                continue;
            }
            if let Some(i) = a.group.site()
                && (!self.run.open(i) || self.run.free[i])
            {
                continue;
            }
            // Keep the arch transparent to combat. A sealed roof must
            // block hearing, tags and the radar as well as projectiles.
            if w.dungeon_at(a.pos) != self.dungeon
                && (d > 106. * 106. || !(w.visible(eye, a.head()) || w.visible(eye, a.center())))
            {
                continue;
            }
            self.active.push(id);
            if a.kind.boss() && a.alive() && !self.warded(id) {
                boss = Some(id);
            }
        }
        self.nearest_boss = boss;
        let id = closest(p, |_| true);
        let site = SITES[id];
        let above = self.run.pos.y - w.height(p);
        let inside = !self.run.opening.convoy() && above < 9. && site.pos.distance(p) < site.radius() + 24.;
        if inside && self.site != Some(id) {
            self.run.return_machine(w, id);
            if !self.run.visited[id] {
                self.run.visited[id] = true;
                self.xp(32);
                self.save_due = true;
            }
            let subtitle = if self.run.free[id] {
                self.run.provision();
                "ELVEN HAVEN     /     RESUPPLIED"
            } else if self.run.open(id) {
                if site.kind == SiteKind::Town {
                    "OCCUPIED     /     SEVER THE SOUL BELL"
                } else {
                    "WARD BROKEN     /     SLAY THE KEEPER"
                }
            } else if id == CITADEL {
                "SEALED     /     SLAY THE FOUR WARDENS"
            } else {
                "SEALED     /     FREE ALL THREE TOWNS"
            };
            self.announce(site.name, subtitle);
            if site.boss().is_some() && self.run.open(id) && !self.run.free[id] {
                self.cue(Sound::Boss);
            }
        }
        self.site = inside.then_some(id);
        let area = Biome::at(p);
        if area != self.biome {
            self.enter_biome(area);
        }
        if !self.run.opening.convoy()
            && self.run.waypoint.is_some_and(|wp| {
                !matches!(
                    wp,
                    Waypoint::ColdStart
                        | Waypoint::Tithe(_)
                        | Waypoint::Hunt(..)
                        | Waypoint::Quest(..)
                        | Waypoint::Location(_)
                )
            })
            && self.run.target().distance(p)
                < if matches!(self.run.waypoint, Some(Waypoint::Shop(..) | Waypoint::Snowmobile(..))) {
                    3.
                } else {
                    15.
                }
            && above < 15.
        {
            self.run.waypoint = None;
        }
        self.markers.clear();
        for (i, pt) in w.near_points(p, 110.) {
            if self.run.used.contains(&i) || w.dungeon_at(pt.pos) != self.dungeon {
                continue;
            }
            self.markers.push(i);
            if pt.pos.distance(self.run.pos) < 52. && pt.kind != PointKind::Ladder {
                self.run.discovered.insert(i);
            }
        }
        for (i, &c) in w.camps.iter().enumerate() {
            if above < 9. && p.distance_squared(c) < 24. * 24. && self.run.camps.insert(i) {
                self.run.stats.camps += 1;
                self.message("Camp discovered    /    fast travel available");
                self.xp(25);
                self.save_due = true;
            }
        }
    }
    fn die(&mut self) {
        self.recall_squad();
        self.signal = Signal::Death;
        self.run.hp = 0.;
        self.run.stats.deaths += 1;
        self.cue(Sound::Death);
        self.save_due = true;
    }
    pub fn respawn(&mut self, w: &World) {
        if self.run.opening.convoy() {
            self.convoy_respawn(w);
            return;
        }
        let i = closest(self.run.pos.flat(), |i| self.run.free[i]);
        self.travel(w, SITES[i].pos + vec2(0., if i == HOME { 17. } else { 6. }), true);
    }
    pub fn travel(&mut self, w: &World, to: Vec2, resupply: bool) {
        self.recall_squad();
        self.run.power.end();
        if let Some(id) = self.run.driving() {
            self.run.return_to_pool(id);
        }
        self.return_king(w);
        for &id in &self.active {
            let a = &mut self.actors[id];
            a.end_hunt();
            a.investigate = 0.;
            a.windup = 0.;
            a.burst_left = 0;
            a.charge = 0.;
            a.alert = 0.;
            a.notice = 0.;
        }
        self.run.pos = w.ground(w.safe_pos(to, 0.62));
        self.run.pitch = 0.;
        self.run.yaw = 0.;
        self.hands = Hands::default();
        self.motion = Motion { stamina: 100., shield: 4., ..Default::default() };
        self.combat = 0.;
        self.timesince_hit = 30.;
        self.hurt = 0.;
        self.shake = 0.;
        self.hit = 0.;
        self.deflected = 0.;
        self.baits.clear();
        self.spoor.clear();
        self.escaping.clear();
        self.projectiles.clear();
        self.particles.clear();
        self.hazards.clear();
        self.processions.clear();
        self.casings.clear();
        self.traces.clear();
        self.tracks.clear();
        self.alarm.fill(0.);
        self.alarm_town = None;
        self.toast.clear();
        self.dialogue = None;
        self.banner = None;
        self.signal = Signal::None;
        if resupply {
            self.run.provision();
            self.run.mag = WEAPONS.map(|w| w.mag);
        }
        self.site = None;
        self.rally(w);
        self.scan(w);
        self.prompt = None;
        self.cue(Sound::Travel);
        self.save_due = true;
    }
    pub fn burst(&mut self, p: Vec3, color: Vec3, count: usize, r: f32, speed: f32) {
        for _ in 0..count {
            let v = self.rng.sphere(speed) * self.rng.range(0.4, 1.1) + Vec3::Y * speed * 0.47;
            let life = self.rng.range(0.14, 0.52);
            self.particles.push(Particle {
                pos: p,
                velocity: v,
                color,
                radius: r * self.rng.range(0.56, 1.24),
                life,
                max: life,
                gravity: 8.5,
            });
        }
    }
    pub fn danger(&self) -> bool {
        self.run.heart.is_some() || self.combat > 0. || self.timesince_hit < 4. || self.alarm_town.is_some()
    }
}
fn decay(t: &mut f32, dt: f32) {
    *t = (*t - dt).max(0.);
}

#[cfg(test)]
mod tests;
