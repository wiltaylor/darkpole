//! A suit stays in the arsenal once purchased. Only the worn suit contributes
//! to player stats, even when a different suit is being previewed at a stall.
use super::*;
use serde::{Deserialize, Serialize};

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Armour {
    #[default]
    Watch,
    Courier,
    Veil,
    Gunner,
    Warden,
    Bastion,
}

pub const SUITS: [Armour; 6] =
    [Armour::Watch, Armour::Courier, Armour::Veil, Armour::Gunner, Armour::Warden, Armour::Bastion];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Wardrobe {
    pub worn: Armour,
    owned: [bool; SUITS.len()],
}
impl Default for Wardrobe {
    fn default() -> Self {
        let mut result = Self { worn: Armour::Watch, owned: [false; SUITS.len()] };
        result.add(Armour::Watch);
        result
    }
}
impl Wardrobe {
    pub fn has(&self, suit: Armour) -> bool {
        self.owned[suit as usize]
    }
    pub(super) fn add(&mut self, suit: Armour) {
        self.owned[suit as usize] = true;
    }
    pub(super) fn valid(&self) -> bool {
        self.has(Armour::Watch) && self.has(self.worn)
    }
}

#[derive(Clone, Copy)]
pub struct ArmourStats {
    pub name: &'static str,
    pub description: &'static str,
    pub price: u32,
    pub reduction: f32,
    pub sprint: f32,
    pub stamina_cost: f32,
    pub noise: f32,
    pub visibility: f32,
    pub reload: f32,
    pub recoil: f32,
    pub healing: f32,
    pub recovery: f32,
    pub health: f32,
    pub foot_speed: f32,
}

impl Armour {
    pub const fn stats(self) -> ArmourStats {
        const COAT: ArmourStats = ArmourStats {
            name: "Watch coat",
            description: "The wool coat issued to every living soul who takes the night watch.",
            price: 0,
            reduction: 0.,
            sprint: 1.,
            stamina_cost: 1.,
            noise: 1.,
            visibility: 1.,
            reload: 1.,
            recoil: 1.,
            healing: 0.,
            recovery: 1.,
            health: 0.,
            foot_speed: 1.,
        };
        match self {
            Self::Watch => COAT,
            Self::Courier => ArmourStats {
                name: "Courier mail",
                description: "Light rings sewn into reindeer hide. Made for messengers who outrun the dead.",
                price: 80,
                reduction: 12.,
                sprint: 1.15,
                stamina_cost: 0.7,
                ..COAT
            },
            Self::Veil => ArmourStats {
                name: "Ash veil",
                description: "Soot-dark felt and sealskin soles. Walk between the sentries without stirring a bell.",
                price: 135,
                reduction: 16.,
                noise: 0.65,
                visibility: 0.82,
                ..COAT
            },
            Self::Gunner => ArmourStats {
                name: "Gunner's coat",
                description: "A braced shoulder and brass magazine clips cut from a fallen gunner's belt.",
                price: 190,
                reduction: 20.,
                reload: 0.78,
                recoil: 0.75,
                ..COAT
            },
            Self::Warden => ArmourStats {
                name: "Bloodwarden",
                description: "An old surgeon's cuirass. Its redwort lining draws warmth back into a wound.",
                price: 240,
                reduction: 24.,
                healing: 20.,
                recovery: 1.5,
                ..COAT
            },
            Self::Bastion => ArmourStats {
                name: "Black Bastion",
                description: "Overlapping plates cast from the bells of a ruined chapel. Heavy enough to slow a charge.",
                price: 340,
                reduction: 35.,
                health: 25.,
                foot_speed: 0.88,
                ..COAT
            },
        }
    }
}

impl Run {
    pub fn suit(&self) -> ArmourStats {
        self.armour_stats(self.armour.worn)
    }
    pub fn armour_stats(&self, suit: Armour) -> ArmourStats {
        let mut stats = suit.stats();
        let growth = self.growth();
        stats.reduction += (100. - stats.reduction) * growth.protection;
        stats.health += growth.health;
        stats
    }
    pub fn wear(&mut self, armour: Armour) -> bool {
        if !self.armour.has(armour) {
            return false;
        }
        self.armour.worn = armour;
        // Never heal by toggling between two suits.
        self.hp = self.hp.min(self.max_hp());
        true
    }
    pub fn damage_taken(&self, suit: Armour) -> f32 {
        let grit = if self.has(Skill::Grit) { 0.76 } else { 1. };
        let trophy = if self.trophy(3) { 0.9 } else { 1. };
        (1. - self.armour_stats(suit).reduction * 0.01) * grit * trophy
    }
}

impl Game {
    /// Changing bracers changes the time for the rest of a reload.
    /// Keep the current magazine animation at the same point.
    pub fn change_armour(&mut self, suit: Armour) -> bool {
        let remaining = self.hands.reload / self.run.load_time();
        if !self.run.wear(suit) {
            return false;
        }
        self.hands.reload = remaining * self.run.load_time();
        self.save_due = true;
        true
    }
}
