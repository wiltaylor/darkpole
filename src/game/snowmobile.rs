//! The fortress and each town have their own machine. A bike left near a
//! trailhead stays there until the player returns to its home settlement.
use super::*;
use serde::{Deserialize, Serialize};

pub const HIRE_PRICE: u32 = 25;
pub const STARTER_XP: u32 = 65;

// Saved as names so invalid tier indices never reach movement or rendering.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Tier {
    Rook,
    Wolf,
    Harrier,
    Reaver,
}
pub const TIERS: [Tier; 4] = [Tier::Rook, Tier::Wolf, Tier::Harrier, Tier::Reaver];

pub struct Specs {
    pub name: &'static str,
    pub level: u32,
    pub price: u32,
    /// Maximum forward speed in km/h with boost held.
    pub speed: u32,
    pub hull: u32,
    pub weapons: &'static str,
}
impl Tier {
    pub fn specs(self) -> Specs {
        match self {
            Self::Rook => {
                Specs { name: "Rook", level: 1, price: HIRE_PRICE, speed: 120, hull: 100, weapons: "Unarmed" }
            }
            Self::Wolf => {
                Specs { name: "Winter Wolf", level: 3, price: 55, speed: 152, hull: 165, weapons: "Unarmed" }
            }
            Self::Harrier => {
                Specs { name: "Harrier", level: 6, price: 105, speed: 184, hull: 235, weapons: "Machine gun" }
            }
            Self::Reaver => {
                Specs { name: "Reaver", level: 10, price: 170, speed: 216, hull: 330, weapons: "Twin guns" }
            }
        }
    }

    pub fn gun(self) -> Option<Weapon> {
        let (damage, delay) = match self {
            Self::Harrier => (23., 0.116),
            Self::Reaver => (27., 0.069),
            _ => return None,
        };
        // Use Furnace's ballistics. Mounted guns have their own heat limit.
        Some(Weapon { damage, delay, ..WEAPONS[8] })
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Machine {
    pub tier: Tier,
    pub hp: f32,
    pub heat: f32,
    pub overheated: bool,
    pub delay: f32,
    pub left: bool,
}

impl Default for Machine {
    fn default() -> Self {
        Self::new(Tier::Rook)
    }
}

impl Machine {
    pub fn new(tier: Tier) -> Self {
        Self { tier, hp: tier.specs().hull as f32, heat: 0., overheated: false, delay: 0., left: false }
    }
    fn valid(self) -> bool {
        self.hp > 0.
            && self.hp <= self.tier.specs().hull as f32
            && (0. ..=1.).contains(&self.heat)
            && (0. ..=0.12).contains(&self.delay)
            && (!self.overheated || self.heat > 0.2)
            && (self.tier.gun().is_some() || (self.heat == 0. && self.delay == 0.))
    }
    pub fn muzzle(self) -> f32 {
        if self.left { -1. } else { 1. }
    }
    pub fn pristine(self, tier: Tier) -> bool {
        self.tier == tier && self.hp == tier.specs().hull as f32
    }
}

#[derive(Default, Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ColdStart {
    #[default]
    Available,
    Searching,
    Recovered,
    Complete,
}

impl ColdStart {
    pub fn complete(self) -> bool {
        self == Self::Complete
    }
    pub fn goal(self) -> &'static str {
        match self {
            Self::Available => "Speak to Rune at Last Hearth",
            Self::Searching => "Find the starter beyond the north gate",
            Self::Recovered => "Return the starter to Rune",
            Self::Complete => "Snowmobiles unlocked",
        }
    }
    pub fn target(self) -> Vec2 {
        SITES[HOME].pos + if self == Self::Searching { WRECK_OFFSET } else { RUNE_OFFSET }
    }
}

#[derive(Default, Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub enum Snowmobile {
    #[default]
    InTown,
    Riding,
    Parked {
        pos: Vec3,
        yaw: f32,
    },
}

impl Run {
    /// A capsule around the hull leaves room to walk beside the runners.
    /// You can still jump over the seat or turn around against a wall.
    pub(super) fn avoid_machines(&self, w: &World, mut p: Vec2, feet: f32, radius: f32) -> Vec2 {
        for (_, pos, yaw) in self.parked_machines(w) {
            let delta = p - pos.flat();
            if delta.length_squared() > 9. || feet > pos.y + 1.03 || feet + 1.82 < pos.y {
                continue;
            }
            let axis = heading(yaw);
            let normal = delta - axis * delta.dot(axis).clamp(-1.01, 1.17);
            let reach = radius + 0.51;
            if normal.length_squared() < reach * reach {
                p += normal.normalize_or(axis.perp()) * reach - normal;
            }
        }
        p
    }
    pub fn driving(&self) -> Option<usize> {
        self.snowmobiles.iter().position(|s| *s == Snowmobile::Riding)
    }

    pub fn machine(&self) -> Option<Machine> {
        self.driving().map(|id| self.fleet[id])
    }

    pub fn driving_from(&self, w: &World, site: usize) -> bool {
        self.driving().is_some_and(|id| w.motor_pools[id].site == site)
    }

    pub fn motor_pool_target(&self, w: &World, site: usize) -> Option<Vec2> {
        self.motor_pool_markers(w)
            .find(|&(id, _, _)| w.motor_pools[id].site == site)
            .map(|(_, pos, _)| pos.flat())
    }

    pub fn parked_machines<'a>(&'a self, w: &'a World) -> impl Iterator<Item = (usize, Vec3, f32)> + 'a {
        self.motor_pool_markers(w).filter(|&(id, _, _)| self.snowmobiles[id] != Snowmobile::Riding)
    }

    /// While driving, the empty bay is the place to return for an exchange.
    /// Once parked, the marker follows the paid machine instead.
    pub fn motor_pool_markers<'a>(&'a self, w: &'a World) -> impl Iterator<Item = (usize, Vec3, f32)> + 'a {
        self.snowmobiles.iter().enumerate().map(|(id, &state)| match state {
            Snowmobile::InTown | Snowmobile::Riding => {
                let home = w.motor_pools[id];
                (id, home.pos, home.yaw)
            }
            Snowmobile::Parked { pos, yaw } => (id, pos, yaw),
        })
    }

    pub(super) fn valid_machines(&self, w: &World) -> bool {
        let mut riding = 0;
        for (id, machine) in self.snowmobiles.iter().copied().enumerate() {
            let bike = self.fleet[id];
            if !bike.valid()
                || bike.tier.specs().level > self.level()
                || machine == Snowmobile::InTown && bike != Machine::default()
                || self.cold_start.complete()
                    && machine != Snowmobile::InTown
                    && !self.free[w.motor_pools[id].site]
            {
                return false;
            }
            match machine {
                Snowmobile::InTown => {}
                Snowmobile::Riding => {
                    riding += 1;
                    if riding > 1 || w.dungeon_at(self.pos).is_some() {
                        return false;
                    }
                }
                Snowmobile::Parked { pos, yaw } => {
                    if !pos.is_finite()
                        || !yaw.is_finite()
                        || pos.flat().abs().max_element() > LIMIT
                        || (pos.y - w.floor(pos.flat(), pos.y, 0.74)).abs() > 0.5
                        || w.dungeon_at(pos).is_some()
                    {
                        return false;
                    }
                }
            }
        }
        true
    }

    pub(super) fn return_to_pool(&mut self, id: usize) {
        self.snowmobiles[id] = Snowmobile::InTown;
        self.fleet[id] = Machine::default();
    }

    pub(super) fn return_machine(&mut self, w: &World, site: usize) {
        let Some(id) = w.motor_pools.iter().position(|m| m.site == site) else { return };
        if let Snowmobile::Parked { pos, .. } = self.snowmobiles[id]
            && pos.distance_squared(self.pos) > 120. * 120.
        {
            self.return_to_pool(id);
            if matches!(self.waypoint, Some(Waypoint::Snowmobile(i, _)) if site == i) {
                self.waypoint = Some(Waypoint::Snowmobile(site, w.motor_pools[id].pos.flat()));
            }
        }
    }
}

impl Game {
    pub fn track_cold_start(&mut self) {
        if !self.run.opening.rune_ready() {
            self.run.waypoint = None;
            self.message(format!("{}    /    {}", self.run.opening.title(), self.run.opening.goal()));
            self.save_due = true;
        } else if !self.run.cold_start.complete() {
            self.run.waypoint = Some(Waypoint::ColdStart);
            self.message(format!("Cold Start    /    {}", self.run.cold_start.goal()));
            self.save_due = true;
        }
    }

    pub fn speak_machinist(&mut self, w: &World) -> bool {
        if !self.run.opening.rune_ready()
            || self.motion.air
            || self.run.hp <= 0.
            || self.interaction(w) != Some(Interaction::Talk(w.machinist()))
        {
            return false;
        }
        match self.run.cold_start {
            ColdStart::Available | ColdStart::Searching => {
                self.run.cold_start = ColdStart::Searching;
                self.track_cold_start();
            }
            ColdStart::Recovered => {
                self.run.cold_start = ColdStart::Complete;
                self.run.scrap += HIRE_PRICE;
                self.xp(STARTER_XP);
                self.announce("Cold Start", "QUEST COMPLETE     /     SNOWMOBILES UNLOCKED");
                if self.run.opening == Opening::Rune {
                    self.run.waypoint = None;
                    self.message(format!("+{HIRE_PRICE} scrap    /    +{STARTER_XP} XP"));
                    self.say("Rune  /  Machinist", "There's enough pay for a Rook across the road. Briar's End is north through the pines. Cut their alarm wire first.");
                } else {
                    self.run.waypoint = Some(Waypoint::Snowmobile(HOME, w.motor_pools[0].pos.flat()));
                    self.message(format!(
                        "+{HIRE_PRICE} scrap    /    +{STARTER_XP} XP    /    Snowmobile marked"
                    ));
                }
                self.cue(Sound::Skill);
                self.save_due = true;
            }
            ColdStart::Complete => return false,
        }
        true
    }

    pub(super) fn recover_starter(&mut self) {
        if self.run.cold_start == ColdStart::Searching {
            self.run.cold_start = ColdStart::Recovered;
            self.cue(Sound::Pickup);
            self.track_cold_start();
        }
    }

    pub(super) fn request_machine(&mut self, w: &World, id: usize) {
        if !self.run.free[w.motor_pools[id].site] {
            self.message("Liberate this town to open its motor pool");
        } else if !self.run.cold_start.complete() {
            self.track_cold_start();
        } else if self.run.snowmobiles[id] == Snowmobile::InTown {
            self.hands.laser = None;
            self.signal = Signal::Hire(id);
        } else {
            self.board_machine(w, id, None);
        }
    }

    pub fn hire_machine(&mut self, w: &World, id: usize, tier: Tier) -> bool {
        self.board_machine(w, id, Some(tier))
    }

    /// A driver can trade up or replace a damaged machine at its original bay.
    pub fn exchange_bay(&self, w: &World) -> Option<usize> {
        let id = self.run.driving()?;
        let bay = w.motor_pools[id];
        (self.motion.mounted
            && !self.motion.air
            && self.speed() < 0.75
            && self.run.pos.distance_squared(bay.pos) <= 7. * 7.
            && self.run.free[bay.site]
            && self.run.cold_start.complete())
        .then_some(id)
    }

    // Recheck both location and inventory when the confirmation is accepted.
    // Only a new issue costs scrap. A parked machine is already paid for.
    fn board_machine(&mut self, w: &World, id: usize, hire: Option<Tier>) -> bool {
        let Some(bay) = w.motor_pools.get(id) else { return false };
        if self.run.hp <= 0. || self.motion.air || !self.run.cold_start.complete() || !self.run.free[bay.site] {
            return false;
        }
        if self.run.snowmobiles[id] == Snowmobile::Riding {
            if self.exchange_bay(w) != Some(id) || hire.is_none_or(|tier| self.run.fleet[id].pristine(tier)) {
                return false;
            }
        } else if self.interaction(w) != Some(Interaction::Drive(id)) {
            return false;
        }
        let (pos, yaw) = match (self.run.snowmobiles[id], hire) {
            (Snowmobile::InTown | Snowmobile::Riding, Some(tier)) => {
                let spec = tier.specs();
                if self.run.scrap < spec.price || self.run.level() < spec.level {
                    return false;
                }
                self.run.scrap -= spec.price;
                self.run.fleet[id] = Machine::new(tier);
                (bay.pos, bay.yaw)
            }
            (Snowmobile::Parked { pos, yaw }, None) => (pos, yaw),
            _ => return false,
        };
        self.run.snowmobiles[id] = Snowmobile::Riding;
        if matches!(self.run.waypoint, Some(Waypoint::Snowmobile(site, _)) if bay.site == site) {
            self.run.waypoint = None;
        }
        self.run.pos = pos;
        self.run.yaw = yaw;
        self.run.pitch = -0.062;
        self.motion.mounted = true;
        self.motion.velocity = Vec3::ZERO;
        self.motion.slide = 0.;
        self.hands = Hands::default();
        self.prompt = None;
        self.cue(Sound::Click);
        let spec = self.run.fleet[id].tier.specs();
        if hire.is_some() {
            self.message(format!("{}    /    -{} scrap    /    {} hull", spec.name, spec.price, spec.hull));
        }
        self.message("{look} to steer    /    {sprint} to boost");
        self.save_due = true;
        true
    }

    pub(super) fn park(&mut self, w: &World, pos: Vec3, yaw: f32) {
        if let Some(id) = self.run.driving() {
            if matches!(self.run.waypoint, Some(Waypoint::Snowmobile(site, _)) if w.motor_pools[id].site == site)
            {
                self.run.waypoint = None;
            }
            self.run.snowmobiles[id] = Snowmobile::Parked { pos, yaw };
            self.save_due = true;
        }
        self.motion.mounted = false;
        self.hands = Hands { wait_for_release: true, ..Default::default() };
    }

    /// Hull damage from a collision or incoming fire. Return the amount
    /// absorbed so a lethal hit can still harm the rider.
    pub(super) fn hit_machine(&mut self, amount: f32) -> f32 {
        let Some(id) = self.run.driving() else { return 0. };
        let bike = &mut self.run.fleet[id];
        let taken = bike.hp.min(amount);
        bike.hp -= taken;
        if bike.hp <= 0. {
            self.run.return_to_pool(id);
            self.motion.mounted = false;
            self.motion.velocity *= 0.12;
            self.hands = Hands { wait_for_release: true, ..Default::default() };
            self.burst(self.run.pos + Vec3::Y * 0.74, vec3(2.7, 0.62, 0.16), 37, 0.14, 7.);
            self.cue(Sound::Impact);
            self.message("Snowmobile destroyed    /    Hire another in a free town");
            self.save_due = true;
        }
        taken
    }

    pub(super) fn machine_guns(&mut self, w: &World, input: Controls, dt: f32) {
        let shooting = (input.fire || input.shot) && !self.hands.wait_for_release;
        // Parked guns cool too. Parking or reloading a save can't bypass a jam.
        for (state, bike) in self.run.snowmobiles.iter().zip(&mut self.run.fleet) {
            if bike.heat <= 0. && bike.delay <= 0. {
                continue;
            }
            decay(&mut bike.delay, dt);
            if bike.overheated || !shooting || *state != Snowmobile::Riding {
                decay(&mut bike.heat, dt * 0.37);
                if bike.heat <= 0.2 {
                    bike.overheated = false;
                }
            }
        }
        if !shooting {
            return;
        }
        let Some(id) = self.run.driving() else {
            return;
        };
        let bike = &mut self.run.fleet[id];
        let Some(gun) = bike.tier.gun() else {
            return;
        };
        if bike.overheated || bike.delay > 0. {
            return;
        }
        bike.delay = gun.delay;
        bike.heat = (bike.heat + if bike.tier == Tier::Reaver { 0.023 } else { 0.042 }).min(1.);
        bike.overheated = bike.heat >= 1.;
        bike.left = bike.tier == Tier::Reaver && !bike.left;
        let side = bike.muzzle();
        self.hands.flash = 0.058;
        self.hands.kick = (self.hands.kick + 0.18).min(0.63);
        let o = self.eye();
        let dir = self.direction();
        let right = heading(self.run.yaw).perp().at(0.);
        let start = o + dir * 1.55 + right * (side * 0.46) - right.cross(dir) * 0.27;
        let damage = gun.damage * self.run.growth().damage;
        let end = self.round(w, o, dir, gun, damage);
        self.traces.push(Trace { a: start, b: end, color: vec3(2.8, 1.02, 0.18), life: 0.058 });
        self.noise(o.flat(), 112.);
        self.cue(Sound::Shot(gun.style));
    }
}
