use super::arsenal::*;
use crate::{math::*, world::*};
use glam::{Vec2, Vec3, vec2};
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

/// The highest alert raised by the defending garrison remains in the
/// campaign even after a retreat. An alarm counts when reserves arrive.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Resistance {
    #[default]
    Unaware,
    Alerted,
    Reinforced,
}
impl Resistance {
    pub fn record(self) -> &'static str {
        match self {
            Self::Unaware => "Silent liberation",
            Self::Alerted => "No reinforcements",
            Self::Reinforced => "Full assault",
        }
    }
    pub fn bounty(self) -> (u32, u32) {
        match self {
            Self::Unaware => (55, 75),
            Self::Alerted => (25, 35),
            Self::Reinforced => (0, 0),
        }
    }
}

#[derive(Clone, Default, Serialize, Deserialize)]
pub struct Statistics {
    pub slain: u32,
    #[serde(default)]
    pub revenants: [u32; BIOMES.len()],
    pub headshots: u32,
    pub stealth: u32,
    pub harvested: u32,
    pub caches: u32,
    pub relics: u32,
    pub meals: u32,
    pub deaths: u32,
    pub metres: f32,
    pub alarms: u32,
    pub camps: u32,
}

#[derive(Clone, Copy, Serialize, Deserialize, PartialEq, Debug)]
pub enum Waypoint {
    Site(usize),
    Shop(usize, Vec2),
    Snowmobile(usize, Vec2),
    ColdStart,
    Tithe(usize),
    Pin(Vec2),
    Rescue(usize, Vec2),
    Hunt(usize, Vec2),
    Quest(usize, Vec2),
    Location(usize),
}
#[derive(Clone, Serialize, Deserialize)]
pub struct Run {
    pub version: u32,
    #[serde(default)]
    pub quests: [super::TownQuest; TOWNS],
    #[serde(default)]
    pub cold_start: super::ColdStart,
    #[serde(default)]
    pub opening: super::Opening,
    #[serde(default)]
    pub snowmobiles: [super::Snowmobile; TOWNS + 1],
    #[serde(default)]
    pub fleet: [super::Machine; TOWNS + 1],
    #[serde(default)]
    pub hunts: [super::HuntStage; 4],
    #[serde(default)]
    pub tithes: [super::Tithe; 4],
    #[serde(default)]
    pub veteran: bool,
    pub pos: Vec3,
    pub yaw: f32,
    pub pitch: f32,
    pub hp: f32,
    pub seconds: f32,
    #[serde(default)]
    pub resistance: [Resistance; SITE_COUNT],
    pub free: [bool; SITE_COUNT],
    pub visited: [bool; SITE_COUNT],
    pub waypoint: Option<Waypoint>,
    pub raised: BTreeSet<usize>,
    pub used: BTreeSet<usize>,
    pub dead: BTreeSet<usize>,
    pub camps: BTreeSet<usize>,
    pub discovered: BTreeSet<usize>,
    pub xp: u32,
    #[serde(default)]
    class: super::Class,
    #[serde(default)]
    pub power: super::Power,
    pub skills: [bool; SKILL_COUNT],
    #[serde(default)]
    pub fittings: [super::Fittings; WEAPON_COUNT],
    #[serde(default)]
    pub armour: super::Wardrobe,
    pub slots: [Option<usize>; 4],
    pub selected: usize,
    pub ranks: [u8; WEAPON_COUNT],
    #[serde(default)]
    pub gun_levels: [u8; WEAPON_COUNT],
    #[serde(default)]
    pub drops: Vec<super::GunDrop>,
    pub mag: [u16; WEAPON_COUNT],
    pub spare: [u16; WEAPON_COUNT],
    pub scrap: u32,
    pub hides: u32,
    pub meat: u32,
    pub herbs: u32,
    pub kits: u32,
    pub grenades: u32,
    pub tea: f32,
    pub broth: f32,
    pub stew: f32,
    pub stats: Statistics,
    pub contracts: [bool; 6],
    #[serde(default)]
    pub heart: Option<super::Heart>,
    #[serde(default)]
    pub last_letter: Option<usize>,
    #[serde(default)]
    pub scout: Option<usize>,
    #[serde(default)]
    pub scout_active: bool,
    #[serde(default)]
    pub squad: Option<super::Squad>,
    #[serde(default)]
    pub beacon_cooldown: f32,
}
pub struct Contract {
    pub title: &'static str,
    pub task: &'static str,
    pub target: u32,
    pub reward: u32,
}
pub const CONTRACTS: [Contract; 6] = [
    Contract { title: "Winter stores", task: "Dress wild animals", target: 4, reward: 90 },
    Contract { title: "A quiet night", task: "Kill unaware undead", target: 8, reward: 135 },
    Contract { title: "The lost saints", task: "Recover blue relics", target: 5, reward: 180 },
    Contract { title: "Deafening silence", task: "Disable town alarms", target: 4, reward: 120 },
    Contract { title: "The long watch", task: "Discover wilderness camps", target: 8, reward: 150 },
    Contract { title: "A hot meal", task: "Prepare meals at a fire", target: 5, reward: 125 },
];
impl Run {
    pub fn class(&self) -> super::Class {
        self.class
    }
    #[cfg(test)]
    pub fn fresh(world: &World) -> Self {
        Self::stationed(world, super::Class::Soldier)
    }
    /// Range fixture with a rifle, pistol, shotgun and bow ready for use.
    #[cfg(test)]
    pub fn outfitted(world: &World, class: super::Class) -> Self {
        let mut run = Self::stationed(world, class);
        for id in 0..4 {
            run.acquire(id, 1);
        }
        run.slots = [0, 1, 2, 3].map(Some);
        run
    }
    pub fn new(world: &World, class: super::Class) -> Self {
        let mut run = Self::stationed(world, class);
        run.opening = super::Opening::Truck;
        run.pos = super::Truck::at(world, 0.).passenger(world);
        run.pitch = -0.11;
        run.visited[HOME] = false;
        run
    }
    /// Starting loadout for the class preview, veteran campaigns and scene captures.
    pub fn stationed(world: &World, class: super::Class) -> Self {
        let mut run = Self {
            version: 2,
            quests: Default::default(),
            cold_start: Default::default(),
            opening: Default::default(),
            snowmobiles: Default::default(),
            fleet: Default::default(),
            hunts: Default::default(),
            veteran: false,
            tithes: Default::default(),
            pos: world.ground(SITES[HOME].pos + vec2(0., 17.)),
            yaw: 0.,
            pitch: 0.055,
            hp: 100.,
            seconds: 0.,
            resistance: Default::default(),
            free: [false; SITE_COUNT],
            visited: [false; SITE_COUNT],
            waypoint: None,
            raised: BTreeSet::new(),
            used: BTreeSet::new(),
            dead: BTreeSet::new(),
            camps: BTreeSet::new(),
            discovered: BTreeSet::new(),
            fittings: Default::default(),
            armour: Default::default(),
            xp: 0,
            class,
            power: Default::default(),
            skills: [false; SKILL_COUNT],
            slots: [Some(PISTOL), None, None, None],
            selected: 0,
            ranks: [0; WEAPON_COUNT],
            gun_levels: [0; WEAPON_COUNT],
            drops: Vec::new(),
            mag: [0; WEAPON_COUNT],
            spare: [0; WEAPON_COUNT],
            scrap: 30,
            hides: 0,
            meat: 1,
            herbs: 1,
            kits: 3,
            grenades: 3,
            tea: 0.,
            broth: 0.,
            stew: 0.,
            stats: Statistics::default(),
            contracts: [false; 6],
            scout: None,
            heart: None,
            last_letter: None,
            scout_active: false,
            squad: None,
            beacon_cooldown: 0.,
        };
        run.free[HOME] = true;
        run.visited[HOME] = true;
        run.acquire(PISTOL, 1);
        run
    }
    pub fn reprise(&self, w: &World) -> Self {
        let mut run = Self::stationed(w, self.class);
        run.veteran = true;
        if self.cold_start.complete() {
            run.cold_start = self.cold_start;
        }
        run.ranks = self.ranks;
        run.gun_levels = self.gun_levels;
        run.fill_magazines();
        run.fittings = self.fittings;
        run.armour = self.armour;
        run.skills = self.skills;
        run.xp = self.xp;
        run.slots = self.slots;
        run.selected = self.selected;
        run.provision();
        run
    }
    /// A JSON document can parse and still be impossible to play. Validate
    /// indices and magazine sizes before the renderer or reload logic sees it.
    pub fn valid(&self, world: &World) -> bool {
        let resources = [self.scrap, self.meat, self.herbs, self.hides, self.kits, self.grenades];
        let timers = [self.tea, self.broth, self.stew, self.seconds, self.stats.metres];
        self.version == 2
            && self.armour.valid()
            && self.valid_quests(world)
            && self.valid_opening()
            && self.pos.is_finite()
            && self.pos.flat().abs().max_element() <= LIMIT + 1.
            && self.pos.y.abs() < 4_000.
            && self.valid_machines(world)
            && self.yaw.is_finite()
            && self.pitch.is_finite()
            && (0.0..=self.max_hp() + 0.01).contains(&self.hp)
            && timers.iter().all(|n| (0.0..=1.0e10).contains(n))
            && self.seconds <= 1.0e8
            && self.xp < u32::MAX / 2
            && self.power.valid(world, self.class)
            && self.task_progress().iter().all(|&n| n < u32::MAX / 2)
            && [self.stats.slain, self.stats.headshots, self.stats.deaths].iter().all(|&n| n < u32::MAX / 2)
            && self.fittings.iter().enumerate().all(|(i, f)| f.valid(WEAPONS[i].style, self.ranks[i]))
            && resources.iter().all(|&n| n <= u32::MAX / 2)
            && self.hunts.iter().enumerate().all(|(r, h)| h.valid(world, r))
            && self.tithes.iter().zip(&world.tithe_roads).all(|(s, road)| s.valid(road))
            && self.selected < 4
            && self.slots[self.selected].is_some()
            && self.ranks[PISTOL] > 0
            && self.free[HOME]
            && self.slots.iter().enumerate().all(|(k, slot)| {
                slot.is_none_or(|id| id < WEAPON_COUNT && self.ranks[id] > 0 && !self.slots[..k].contains(slot))
            })
            && self.drops.len() <= super::DROP_LIMIT
            && self.drops.iter().all(|d| d.valid() && (d.id < FIRST_RELIC || self.ranks[d.id] > 0))
            && self.ranks.iter().all(|&r| r <= 3)
            && (0..WEAPON_COUNT).all(|i| {
                if self.ranks[i] > 0 {
                    (1..=super::MAX_GUN_LEVEL).contains(&self.gun_levels[i])
                        && self.mag[i] <= self.issued(i).mag
                        && self.spare[i] <= self.capacity(i)
                } else {
                    self.gun_levels[i] == 0 && self.mag[i] == 0 && self.spare[i] == 0
                }
            })
            && self.heart.is_none_or(|h| {
                self.open(CITADEL)
                    && !self.free[CITADEL]
                    && h.remaining > 0.
                    && h.remaining <= super::HEART_TIME
                    && h.hp > 0.
                    && h.hp <= super::HEART_HP
            })
            && self.last_letter.is_none_or(|i| i < TOWNS && self.used.contains(&world.letters[i]))
            && self.scout.is_none_or(|n| n < TOWNS && self.used.contains(&world.prisons[n]))
            && (!self.scout_active || self.scout.is_some())
            && (0.0..=super::BEACON_COOLDOWN).contains(&self.beacon_cooldown)
            && self.squad.as_ref().is_none_or(|s| self.beacon_cooldown == 0. && s.valid(world))
            && (0..SITE_COUNT).all(|i| !self.free[i] || self.open(i))
            && self.camps.iter().all(|&id| id < world.camps.len())
            && self.discovered.union(&self.used).all(|&id| id < world.points.len())
            && self
                .raised
                .iter()
                .all(|id| self.used.contains(id) && matches!(world.points[*id].kind, PointKind::Alarm(_)))
            && match self.waypoint {
                Some(Waypoint::Quest(n, p)) => {
                    n < TOWNS
                        && self.free[town_site(n)]
                        && self.quests[n].stage < CHAPTER
                        && p.is_finite()
                        && p.abs().max_element() <= LIMIT
                }
                Some(Waypoint::Location(id)) => id < LOCATIONS,
                Some(Waypoint::ColdStart) => self.opening.rune_ready() && !self.cold_start.complete(),
                Some(Waypoint::Site(i)) => i < SITE_COUNT,
                Some(Waypoint::Shop(i, p)) => {
                    world.shop(i).is_some_and(|s| self.free[i] && p.distance_squared(s.counter().flat()) < 0.01)
                }
                Some(Waypoint::Snowmobile(i, p)) => {
                    self.motor_pool_target(world, i).is_some_and(|q| p.distance_squared(q) < 0.01)
                }
                Some(Waypoint::Hunt(r, p)) => {
                    r < 4 && self.hunts[r].target(world, r).is_some_and(|q| q.distance_squared(p) < 0.25)
                }
                Some(Waypoint::Tithe(r)) => r < 4 && !self.tithes[r].recovered,
                Some(Waypoint::Rescue(n, p)) => {
                    n < TOWNS && p.distance_squared(world.points[world.prisons[n]].pos.flat()) < 0.01
                }
                Some(Waypoint::Pin(p)) => p.is_finite() && p.abs().max_element() <= LIMIT + 1.,
                None => true,
            }
    }
    pub fn rescued(&self, w: &World) -> usize {
        w.prisons.iter().filter(|id| self.used.contains(id)).count()
    }
    pub fn scout_health(&self, w: &World) -> f32 {
        90. + self.rescued(w) as f32 * 8.
    }
    pub fn towns(&self) -> usize {
        (0..4).map(|r| self.town_count(r)).sum()
    }
    pub fn town_count(&self, r: usize) -> usize {
        towns(r).filter(|&i| self.free[i]).count()
    }
    pub fn seals(&self) -> usize {
        (0..4).filter(|&r| self.free[keep(r)]).count()
    }
    pub fn open(&self, i: usize) -> bool {
        let site = SITES[i];
        match site.kind {
            SiteKind::Keep => self.town_count(site.region) == 3,
            SiteKind::Throne => self.seals() == 4,
            _ => true,
        }
    }
    pub fn objective(&self) -> usize {
        if self.free[CITADEL] {
            return HOME;
        }
        if self.seals() == 4 {
            return CITADEL;
        }
        // Don't point a new hunter at a red district just because
        // another region's border happens to be close. Walking into
        // a town or placing any waypoint still overrides this advice.
        let p = self.pos.flat();
        let mut best = (u32::MAX, f32::INFINITY);
        let mut guide = HOME;
        for (i, site) in SITES.iter().enumerate().skip(1) {
            if self.free[i] || !self.open(i) {
                continue;
            }
            let d = p.distance_squared(site.pos);
            if d < (site.radius() + 24.).powi(2) {
                return i;
            }
            let risk = site.challenge(self.veteran).saturating_sub(self.level() + super::DANGEROUS_GAP - 1);
            if (risk, d) < best {
                best = (risk, d);
                guide = i;
            }
        }
        guide
    }
    pub fn target(&self) -> Vec2 {
        if self.guiding_opening() {
            return self.opening_target();
        }
        match self.waypoint {
            Some(Waypoint::ColdStart) => self.cold_start.target(),
            Some(Waypoint::Location(id)) => job(id).location.entrance,
            Some(Waypoint::Quest(_, p)) => p,
            Some(Waypoint::Tithe(r)) => self.tithes[r].pos.flat(),
            Some(Waypoint::Site(i)) => SITES[i].pos,
            Some(
                Waypoint::Pin(p)
                | Waypoint::Rescue(_, p)
                | Waypoint::Hunt(_, p)
                | Waypoint::Shop(_, p)
                | Waypoint::Snowmobile(_, p),
            ) => p,
            None => SITES[self.objective()].pos,
        }
    }
    pub fn location_name(&self) -> &'static str {
        if self.opening.convoy() { "South road" } else { SITES[closest(self.pos.flat(), |_| true)].name }
    }

    pub fn target_name(&self) -> &'static str {
        if self.guiding_opening() {
            return self.opening.title();
        }
        match self.waypoint {
            Some(Waypoint::Location(id)) => job(id).place,
            Some(Waypoint::Quest(n, _)) => self.quest_title(n),
            Some(Waypoint::Tithe(r)) => super::FLAMES[r],
            Some(Waypoint::Site(i)) => SITES[i].name,
            Some(Waypoint::Shop(i, _)) => SITES[i].name,
            Some(Waypoint::Snowmobile(..)) => "Snowmobile",
            Some(Waypoint::ColdStart) => "Cold Start",
            Some(Waypoint::Hunt(r, _)) => super::LEGENDS[r].name,
            Some(Waypoint::Pin(_)) => "Waypoint",
            Some(Waypoint::Rescue(n, _)) => SCOUTS[n],
            None => SITES[self.objective()].name,
        }
    }
    pub fn task_progress(&self) -> [u32; 6] {
        [
            self.stats.harvested,
            self.stats.stealth,
            self.stats.relics,
            self.stats.alarms,
            self.stats.camps,
            self.stats.meals,
        ]
    }
    pub fn points(&self) -> u32 {
        (self.level() - 1)
            .min(SKILL_COUNT as u32)
            .saturating_sub(self.skills.iter().filter(|b| **b).count() as u32)
    }
    pub fn has(&self, skill: Skill) -> bool {
        self.skills[skill as usize]
    }
    pub fn can_learn(&self, i: usize) -> bool {
        self.points() > 0 && !self.skills[i] && (i.is_multiple_of(5) || self.skills[i - 1])
    }
    pub fn weapon(&self) -> usize {
        self.slots[self.selected].expect("selected weapon slot must be occupied")
    }
    pub fn slot_name(&self, slot: usize) -> &'static str {
        self.slots[slot].map_or("Empty", |i| self.issued(i).name)
    }
    pub fn cycle_weapon(&self, scroll: i32) -> Option<usize> {
        if scroll == 0 {
            return None;
        }
        let n = self.slots.len() as i32;
        (1..n)
            .map(|step| (self.selected as i32 + step * scroll.signum()).rem_euclid(n) as usize)
            .find(|&i| self.slots[i].is_some())
    }
    pub fn gun(&self) -> Weapon {
        self.configured(self.weapon())
    }
    pub fn flames(&self) -> usize {
        self.tithes.iter().filter(|s| s.recovered).count()
    }
    pub fn max_hp(&self) -> f32 {
        100. + self.suit().health
            + 5. * self.flames() as f32
            + if self.has(Skill::Toughness) { 35. } else { 0. }
            + if self.broth > 0. { 40. } else { 0. }
    }
    pub fn max_kits(&self) -> u32 {
        if self.has(Skill::Medicine) { 8 } else { 5 }
    }
    pub fn max_grenades(&self) -> u32 {
        if self.has(Skill::Saboteur) { 10 } else { 5 }
    }
    pub fn capacity(&self, id: usize) -> u16 {
        let n = WEAPONS[id].reserve;
        if self.has(Skill::Bandolier) { n + n / 2 } else { n }
    }
    pub fn load_time(&self) -> f32 {
        self.gun().load
    }
    pub fn damage(&self, id: usize) -> f32 {
        self.configured(id).damage
    }
    pub fn ammo(&mut self, fraction: f32) {
        for (i, w) in WEAPONS.iter().enumerate() {
            if self.ranks[i] == 0 {
                continue;
            }
            self.spare[i] = (self.spare[i] + (w.reserve as f32 * fraction).ceil() as u16).min(self.capacity(i));
        }
    }
    pub(super) fn fill_magazines(&mut self) {
        for i in 0..WEAPON_COUNT {
            self.mag[i] = if self.ranks[i] > 0 { self.issued(i).mag } else { 0 };
        }
    }
    pub fn provision(&mut self) {
        self.ammo(2.);
        self.kits = self.kits.max(3);
        self.grenades = self.grenades.max(3);
        self.hp = self.max_hp();
    }
    pub fn upgrade_price(&self, id: usize) -> (u32, u32) {
        let rank = self.ranks[id] as u32;
        (65 * rank, rank)
    }
    pub fn equip(&mut self, id: usize, slot: usize) -> bool {
        if slot >= self.slots.len() || id >= WEAPON_COUNT || self.ranks[id] == 0 {
            return false;
        }
        if let Some(old) = self.slots.iter().position(|&k| k == Some(id)) {
            self.slots.swap(old, slot);
        } else {
            self.slots[slot] = Some(id);
        }
        self.selected = slot;
        true
    }
    pub fn upgrade(&mut self, id: usize) -> bool {
        let (price, hides) = self.upgrade_price(id);
        if self.ranks[id] == 0 || self.ranks[id] >= 3 || self.scrap < price || self.hides < hides {
            return false;
        }
        self.scrap -= price;
        self.hides -= hides;
        self.ranks[id] += 1;
        true
    }
    pub fn can_cook(&self, id: usize) -> bool {
        if self.crew_meal(id) {
            return true;
        }
        let recipe = RECIPES[id];
        self.meat >= recipe.meat
            && self.herbs >= recipe.herbs
            && match id {
                0 => self.hp < self.max_hp() || self.kits < self.max_kits(),
                4 => self.kits < self.max_kits(),
                _ => true,
            }
    }
    pub(super) fn cook(&mut self, id: usize) -> bool {
        if !self.can_cook(id) {
            return false;
        }
        let recipe = RECIPES[id];
        if !self.crew_meal(id) {
            self.meat -= recipe.meat;
            self.herbs -= recipe.herbs;
        }
        let duration = if self.trophy(1) { 1.5 } else { 1. };
        match id {
            0 => {
                self.hp = (self.hp + 65.).min(self.max_hp());
                self.kits += 1;
            }
            1 => self.tea += 360. * duration,
            2 => {
                self.broth += 480. * duration;
                self.hp = self.max_hp();
            }
            3 => self.stew += 300. * duration,
            _ => self.kits += 2,
        }
        self.kits = self.kits.min(self.max_kits());
        self.stats.meals += 1;
        true
    }
}
