//! Permanent training belongs to the hunter. Individual weapons also have
//! their own build level, independent of XP and workshop ranks.
use super::*;
use serde::{Deserialize, Serialize};

pub const XP_PER_LEVEL: u32 = 260;
pub const FIRST_KILL_XP: u32 = XP_PER_LEVEL / 4;
pub const MILESTONES: [u32; 4] = [5, 12, 25, 40];
pub const CLASSES: [Class; 3] = [Class::Soldier, Class::Marksman, Class::Engineer];

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Class {
    #[default]
    Soldier,
    Marksman,
    Engineer,
}
use Class::*;

impl Class {
    pub fn name(self) -> &'static str {
        match self {
            Soldier => "Soldier",
            Marksman => "Marksman",
            Engineer => "Engineer",
        }
    }
    pub fn ability(self) -> &'static str {
        match self {
            Soldier => "Rally",
            Marksman => "Dead calm",
            Engineer => "Sentry",
        }
    }
    pub fn specialty(self) -> &'static str {
        match self {
            Soldier => "Advance 20% faster while aiming any weapon.",
            Marksman => "Converts the Vigil to a DMR. Headshots hit 30% harder.",
            Engineer => "Grenades and launchers hit 30% harder.",
        }
    }
    pub fn effect(self) -> &'static str {
        match self {
            Soldier => "Reload from reserves, fire 25% faster and take 40% less damage.",
            Marksman => "Mark foes in sight. Aimed shots pierce shields and deal 60% extra damage.",
            Engineer => "Deploy a clockwork gun. It fires at hostiles in sight within 48 m.",
        }
    }
    pub fn perks(self) -> [&'static str; 4] {
        let (first, second) = match self {
            Soldier => ("20% less recoil on all weapons", "Heal 6 HP on each undead kill"),
            Marksman => ("25% faster cycling on sniper rifles", "Return a round on a fatal headshot"),
            Engineer => ("20% larger grenade and shell blasts", "Sentry fires twice as fast"),
        };
        [first, second, "Ability lasts 3 seconds longer", "25% shorter cooldown"]
    }
    pub fn duration(self, level: u32) -> f32 {
        let base = match self {
            Soldier => 10.,
            Marksman => 9.,
            Engineer => 16.,
        };
        base + if level >= MILESTONES[2] { 3. } else { 0. }
    }
    pub fn cooldown(self, level: u32) -> f32 {
        let base = match self {
            Soldier => 36.,
            Marksman => 32.,
            Engineer => 48.,
        };
        base * if level >= MILESTONES[3] { 0.75 } else { 1. }
    }
}

#[derive(Default)]
pub struct XpGain {
    pub amount: u32,
    pub remaining: f32,
    pub levels: u32,
}

#[derive(Debug, Clone, Copy)]
pub struct Growth {
    /// Grenades, allies and other abilities scale with training alone.
    pub damage: f32,
    pub gunnery: f32,
    pub health: f32,
    pub protection: f32,
}
impl Growth {
    pub fn at(level: u32) -> Self {
        // Diminishing returns in long completionist and veteran campaigns
        // keep stacking skills, suits, trophies and food from reaching immunity.
        let n = level.saturating_sub(1) as f32;
        let extra = (n - 40.).max(0.);
        let ranks = n.min(40.) + 40. * extra / (40. + extra);
        // Keep fractional HP like other combat values. Even after the
        // taper a level can improve how much of the next hit we survive.
        Self {
            damage: 1. + 0.03 * ranks,
            gunnery: 1. + 0.005 * ranks,
            health: 2. * ranks,
            protection: 0.005 * ranks,
        }
    }
}

#[derive(Clone, Copy, Serialize, Deserialize, Debug)]
pub struct Sentry {
    pub pos: Vec3,
    pub yaw: f32,
    pub pitch: f32,
    pub cycle: f32,
    pub flash: f32,
}

#[derive(Clone, Copy, Default, Debug, Serialize, Deserialize)]
pub struct Power {
    pub active: f32,
    pub cooldown: f32,
    pub gun: Option<Sentry>,
}
impl Power {
    pub fn end(&mut self) {
        self.active = 0.;
        self.gun = None;
    }
    pub fn valid(&self, w: &World, class: Class) -> bool {
        (0.0..=class.duration(u32::MAX)).contains(&self.active)
            && (0.0..=Engineer.cooldown(1)).contains(&self.cooldown)
            && self.cooldown >= self.active
            && (self.gun.is_some() == (self.active > 0. && class == Engineer))
            && self.gun.is_none_or(|s| {
                s.pos.is_finite()
                    && s.pos.flat().abs().max_element() <= LIMIT
                    && (s.pos.y - w.height(s.pos.flat())).abs() < 0.5
                    && s.yaw.is_finite()
                    && s.pitch.is_finite()
                    && (0.0..=1.).contains(&s.cycle)
                    && (0.0..=0.1).contains(&s.flash)
            })
    }
}

impl Run {
    pub fn level(&self) -> u32 {
        1 + self.xp / XP_PER_LEVEL
    }
    pub fn progress(&self) -> f32 {
        (self.xp % XP_PER_LEVEL) as f32 / XP_PER_LEVEL as f32
    }
    pub fn growth(&self) -> Growth {
        Growth::at(self.level())
    }
    pub fn powered(&self, class: Class) -> bool {
        self.class() == class && self.power.active > 0.
    }
    pub fn trained(&self, class: Class, perk: usize) -> bool {
        self.class() == class && self.level() >= MILESTONES[perk]
    }
    pub fn ordnance(&self) -> f32 {
        if self.class() == Engineer { 1.3 } else { 1. }
    }
    pub fn blast_size(&self) -> f32 {
        if self.trained(Engineer, 0) { 1.2 } else { 1. }
    }

    /// The Vigil's marksman conversion uses a shorter magazine and shares
    /// fittings, supply and ranks. Black Glass remains a separate weapon.
    pub fn issued(&self, id: usize) -> Weapon {
        let mut gun = WEAPONS[id];
        if id == PISTOL {
            gun.sidearm = Some(self.class());
            match self.class() {
                Soldier => (),
                Marksman => {
                    gun.name = "Vesper";
                    gun.class = "Marksman pistol";
                    gun.text =
                        "A suppressed longslide with a 2.4x optic. Slow, accurate shots. Unlimited spares.";
                    gun.damage = 46.;
                    gun.delay = 0.33;
                    gun.spread = 0.009;
                    gun.kick = 0.021;
                    gun.zoom = 2.4;
                    gun.load = 1.42;
                }
                Engineer => {
                    gun.name = "Rivet";
                    gun.class = "Engineer pistol";
                    gun.text =
                        "A suppressed workshop pistol. Heavy bolts, quick magazine changes. Unlimited spares.";
                    gun.damage = 37.;
                    gun.delay = 0.245;
                    gun.spread = 0.018;
                    gun.kick = 0.017;
                    gun.load = 0.89;
                }
            }
        }
        if self.class() == Marksman && id == 0 {
            gun.name = "Vigil DMR";
            gun.class = "Marksman rifle";
            gun.text =
                "The watch rifle with a long optic and a single-shot trigger. Shares Vigil ranks and rounds.";
            gun.style = Style::Long;
            gun.damage = 98.;
            gun.mag = 12;
            gun.delay = 0.67;
            gun.kick = 0.046;
            gun.spread = 0.027;
            gun.zoom = 3.9;
        }
        if gun.style == Style::Launcher {
            gun.damage *= self.ordnance();
        }
        if self.trained(Soldier, 0) {
            gun.kick *= 0.8;
        }
        if self.trained(Marksman, 0) && gun.style == Style::Long {
            gun.delay *= 0.8;
        }
        if self.powered(Soldier) {
            gun.delay *= 0.8;
        }
        gun
    }

    pub(super) fn reload_mag(&mut self) {
        let id = self.weapon();
        let need = self.issued(id).mag - self.mag[id];
        let n = if id == PISTOL { need } else { need.min(self.spare[id]) };
        self.mag[id] += n;
        if id != PISTOL {
            self.spare[id] -= n;
        }
    }
}

impl Game {
    pub fn xp(&mut self, amount: u32) {
        let old = self.run.level();
        let max = self.run.max_hp();
        let before = self.run.points();
        self.run.xp = self.run.xp.saturating_add(amount).min(u32::MAX / 2 - 1);
        let level = self.run.level();
        if self.gain.remaining <= 0. {
            self.gain = XpGain::default();
        }
        self.gain.amount = self.gain.amount.saturating_add(amount);
        self.gain.remaining = 3.2;
        if level == old {
            return;
        }
        self.gain.levels += level - old;
        if self.run.hp > 0. {
            self.run.hp = (self.run.hp + (self.run.max_hp() - max)).min(self.run.max_hp());
        }
        self.cue(Sound::Skill);
        let earned = self.run.points() - before;
        let reward = if earned > 0 {
            format!("+{earned} skill point{}    [{{skills}}]", if earned > 1 { "s" } else { "" })
        } else {
            "Training and armour improved".into()
        };
        self.message(format!("Level {level}    /    {reward}"));
        for (lv, perk) in MILESTONES.into_iter().zip(self.run.class().perks()) {
            if old < lv && lv <= level {
                self.message(format!("{}    /    {}", self.run.class().name(), perk));
            }
        }
        if let Some(id) = SHOP_GUNS.iter().copied().rev().find(|&i| {
            let unlock = u32::from(STOCK_LEVEL[i]);
            old < unlock && unlock <= level && self.run.ranks[i] == 0
        }) {
            self.message(format!("Town shops now carry {}", self.run.issued(id).name));
        }
        self.save_due = true;
    }
    pub(super) fn dead_calm(&self) -> bool {
        self.run.powered(Marksman) && self.hands.ads > 0.7
    }
    pub(super) fn kill_bonus(&mut self, head: bool) {
        if self.run.trained(Soldier, 1) && self.run.hp > 0. {
            self.run.hp = (self.run.hp + 6.).min(self.run.max_hp());
        } else if self.run.trained(Marksman, 1) && head {
            let id = self.run.weapon();
            self.run.mag[id] = (self.run.mag[id] + 1).min(self.run.issued(id).mag);
        }
    }
    fn deploy_sentry(&self, w: &World) -> Option<Sentry> {
        // Don't put a gun behind cover, on a roof above a crypt or at
        // the foot of a lookout with the player twenty metres overhead.
        let yaw = self.run.yaw;
        let ahead = heading(yaw);
        for (distance, side) in [(2.4, 0.8), (2.4, -0.8), (1.5, 0.), (0.9, 0.68), (0.9, -0.68)] {
            let p = self.run.pos.flat() + ahead * distance + ahead.perp() * side;
            let pos = w.ground(p);
            if p.abs().max_element() <= LIMIT
                && w.clear(p, 0.55)
                && (pos.y - self.run.pos.y).abs() < 1.25
                && w.visible(self.eye(), pos + Vec3::Y * 0.94)
            {
                return Some(Sentry { pos, yaw, pitch: 0., cycle: 0.4, flash: 0. });
            }
        }
        None
    }
    fn use_power(&mut self, w: &World) {
        let class = self.run.class();
        if self.run.power.cooldown > 0. {
            self.message(format!(
                "{}    /    Ready in {:.0}s",
                class.ability(),
                self.run.power.cooldown.ceil()
            ));
            return;
        }
        if self.motion.mounted || self.motion.gliding || self.hands.throw > 0. || self.hands.laser.is_some() {
            self.message("Use your class ability on foot with free hands");
            return;
        }
        match class {
            Soldier => {
                self.run.reload_mag();
                self.hands.reload = 0.;
                self.motion.stamina = 100.;
                self.cue(Sound::Reload);
            }
            Marksman => {
                let eye = self.eye();
                let dir = self.direction();
                for &id in &self.active {
                    let a = &self.actors[id];
                    let v = a.center() - eye;
                    if self.alive(id)
                        && !a.kind.passive()
                        && v.normalize_or_zero().dot(dir) > 0.31
                        && w.visible(eye, a.center())
                    {
                        self.actors[id].tagged = a.tagged.max(class.duration(self.run.level()));
                    }
                }
            }
            Engineer => {
                let Some(gun) = self.deploy_sentry(w) else {
                    self.message("Sentry    /    Find clear ground in front of you");
                    return;
                };
                self.run.power.gun = Some(gun);
            }
        }
        let level = self.run.level();
        self.run.power.active = class.duration(level);
        self.run.power.cooldown = class.cooldown(level);
        self.message(format!("{}    /    {:.0}s", class.ability(), self.run.power.active));
        self.cue(Sound::Ability(class));
        self.save_due = true;
    }
    pub(super) fn class_turn(&mut self, w: &World, pressed: bool, dt: f32) {
        let power = &mut self.run.power;
        decay(&mut power.cooldown, dt);
        if power.active > 0. {
            decay(&mut power.active, dt);
            if power.active <= 0. {
                power.end();
                self.save_due = true;
            }
        }
        if pressed && self.run.hp > 0. {
            self.use_power(w);
        }
        if let Some(mut gun) = self.run.power.gun {
            self.operate(w, &mut gun, dt);
            self.run.power.gun = Some(gun);
        }
    }
    fn operate(&mut self, w: &World, gun: &mut Sentry, dt: f32) {
        decay(&mut gun.cycle, dt);
        decay(&mut gun.flash, dt);
        if gun.cycle > 0. || gun.pos.distance_squared(self.run.pos) > 96. * 96. {
            return;
        }
        gun.cycle = 0.15;
        let muzzle = gun.pos + Vec3::Y * 1.14;
        let target = self
            .active
            .iter()
            .copied()
            .filter(|&id| {
                let a = &self.actors[id];
                self.alive(id)
                    && !self.warded(id)
                    && (!a.kind.wild() || (!a.kind.passive() && a.aware()))
                    && a.pos.distance_squared(gun.pos) < 48. * 48.
                    && w.visible(muzzle, a.center())
            })
            .min_by(|&a, &b| {
                self.actors[a]
                    .pos
                    .distance_squared(muzzle)
                    .total_cmp(&self.actors[b].pos.distance_squared(muzzle))
            });
        let Some(id) = target else {
            return;
        };
        let end = self.actors[id].center();
        let dir = (end - muzzle).normalize_or_zero();
        gun.yaw = bearing(dir.flat());
        gun.pitch = dir.y.asin();
        gun.flash = 0.098;
        gun.cycle = if self.run.trained(Engineer, 1) { 0.24 } else { 0.48 };
        let damage = 22. * if self.actors[id].kind.boss() { 0.37 } else { 1. };
        self.traces.push(Trace { a: muzzle + dir * 0.62, b: end, color: vec3(2.4, 1.52, 0.34), life: 0.08 });
        self.sound(Sound::Shot(Style::Smg), muzzle);
        self.ally_shot(w, id, damage, muzzle);
    }
}
