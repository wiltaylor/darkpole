//! Each weapon takes one field kit. Craft once, then change fittings for
//! free without touching the weapon's level, magazine or ammunition pool.
use super::{Run, Style, WEAPONS, Weapon};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Default, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[repr(u8)]
pub enum Kit {
    #[default]
    Standard,
    Hush,
    Kindling,
    Shrapnel,
    Lens,
    Brace,
    Ratchet,
}

#[derive(Clone, Copy, Default, Serialize, Deserialize)]
pub struct Fittings {
    pub installed: Kit,
    unlocked: u8,
}

pub const OPTIONS: usize = 5;
impl Kit {
    pub fn options(style: Style) -> [Self; OPTIONS] {
        use Kit::*;
        let special = match style {
            Style::Bow | Style::Crossbow | Style::Pistol => Kindling,
            Style::Launcher => Shrapnel,
            _ => Hush,
        };
        [Standard, special, Lens, Brace, Ratchet]
    }
    pub fn name(self) -> &'static str {
        match self {
            Self::Standard => "Original fittings",
            Self::Hush => "Night shroud",
            Self::Kindling => "Ember tips",
            Self::Shrapnel => "Splinter shell",
            Self::Lens => "Rook glass",
            Self::Brace => "Iron brace",
            Self::Ratchet => "Quicklock",
        }
    }
    pub fn description(self) -> &'static str {
        match self {
            Self::Standard => "Restore the weapon as it left the forge. Crafted kits stay in your pack.",
            Self::Hush => "Suppress flash and cut firing noise to 4 m. The baffles cost 12% damage.",
            Self::Kindling => "Set the first target alight for two seconds. The shot remains silent.",
            Self::Shrapnel => "Increase blast radius by 35%. Stand well back from the target.",
            Self::Lens => "Fit a long scope with 65% more zoom. Halve shot spread when aiming.",
            Self::Brace => "Reduce recoil by 55% and hip spread by 45%.",
            Self::Ratchet => "Reload 25% faster and shorten the firing cycle by 20%. Adds 15% recoil.",
        }
    }
    pub fn cost(self) -> (u32, u32) {
        match self {
            Self::Standard => (0, 0),
            Self::Hush => (50, 0),
            Self::Kindling => (55, 1),
            Self::Shrapnel => (85, 1),
            Self::Lens => (75, 0),
            Self::Brace => (32, 1),
            Self::Ratchet => (65, 1),
        }
    }
    fn bit(self) -> u8 {
        1 << self as u8
    }
}
impl Fittings {
    pub fn has(self, kit: Kit) -> bool {
        kit == Kit::Standard || self.unlocked & kit.bit() != 0
    }
    pub fn valid(self, style: Style, rank: u8) -> bool {
        let allowed =
            if rank > 0 { Kit::options(style).iter().skip(1).fold(0, |mask, k| mask | k.bit()) } else { 0 };
        self.unlocked & !allowed == 0 && self.has(self.installed)
    }
}
impl Run {
    pub fn fit(&mut self, id: usize, kit: Kit) -> Result<(), &'static str> {
        if self.ranks[id] == 0 {
            return Err("Unlock this weapon first");
        }
        if !Kit::options(WEAPONS[id].style).contains(&kit) {
            return Err("Incompatible kit");
        }
        let set = &mut self.fittings[id];
        if !set.has(kit) {
            let (scrap, hides) = kit.cost();
            if self.scrap < scrap || self.hides < hides {
                return Err("You need more scrap or hides");
            }
            self.scrap -= scrap;
            self.hides -= hides;
            set.unlocked |= kit.bit();
        }
        set.installed = kit;
        Ok(())
    }
    /// Both the gunsmith preview and the simulation use these stats.
    pub fn fitted(&self, id: usize, kit: Kit) -> Weapon {
        self.fitted_at(id, kit, self.preview_level(id))
    }
    pub fn at_level(&self, id: usize, level: u8) -> Weapon {
        self.fitted_at(id, self.fittings[id].installed, level)
    }
    fn fitted_at(&self, id: usize, kit: Kit, level: u8) -> Weapon {
        let mut gun = self.issued(id);
        // The receiver does most of the work. Training is a small bonus
        // across the entire arsenal, even on a gun the player has outgrown.
        let n = level.saturating_sub(1) as f32;
        let handling = n / (n + 40.);
        gun.damage *= 1. + 0.046 * n;
        gun.load *= 1. - 0.21 * handling;
        gun.kick *= 1. - 0.32 * handling;
        gun.spread *= 1. - 0.20 * handling;
        gun.load *= self.suit().reload;
        gun.kick *= self.suit().recoil;
        gun.kit = kit;
        match kit {
            Kit::Hush => gun.damage *= 0.88,
            Kit::Lens => gun.zoom *= 1.65,
            Kit::Brace => gun.kick *= 0.45,
            Kit::Ratchet => {
                gun.load *= 0.75;
                gun.delay *= 0.8;
                gun.kick *= 1.15;
            }
            _ => (),
        }
        if self.has(super::Skill::FastHands) {
            gun.load *= 0.68;
        }
        if self.trophy(2) {
            gun.load *= 0.85;
        }
        let rank = self.ranks[id].saturating_sub(1);
        gun.damage *= self.growth().gunnery
            * (1. + rank as f32 * 0.18)
            * if self.has(super::Skill::Rifleman) { 1.2 } else { 1. }
            * if self.stew > 0. { 1.3 } else { 1. };
        gun
    }
    pub fn configured(&self, id: usize) -> Weapon {
        self.fitted(id, self.fittings[id].installed)
    }
}
impl Weapon {
    pub fn cone(&self, aim: f32) -> f32 {
        let hip = if self.kit == Kit::Brace { 0.55 } else { 1. };
        let aimed = if self.pellets > 1 { 0.74 } else { 0.14 } * if self.kit == Kit::Lens { 0.5 } else { 1. };
        self.spread * crate::math::mix(hip, aimed, aim)
    }
}
