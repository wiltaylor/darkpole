//! A weapon belongs to its model, with one permanent build level per copy.
//! Fallen weapons outlive the actor list, including a bell or a checkpoint.
use super::*;
use serde::{Deserialize, Serialize};

pub const MAX_GUN_LEVEL: u8 = 150;
pub const DROP_LIMIT: usize = 64;

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct GunDrop {
    pub pos: Vec3,
    pub id: usize,
    pub level: u8,
}

impl GunDrop {
    pub fn valid(&self) -> bool {
        let min = STOCK_LEVEL.get(self.id).copied().unwrap_or(1);
        self.id < WEAPON_COUNT
            && (min..=MAX_GUN_LEVEL).contains(&self.level)
            && self.pos.is_finite()
            && self.pos.flat().abs().max_element() <= LIMIT + 1.
            && self.pos.y.abs() < 4000.
    }

    pub fn better(&self, run: &Run) -> bool {
        self.level > run.gun_levels[self.id]
    }

    pub fn scrap(&self, run: &Run) -> u32 {
        if self.better(run) { 7 } else { 15 + self.level as u32 / 4 }
    }

    pub fn prompt(&self, run: &Run) -> String {
        let name = run.issued(self.id).name;
        let previous = run.gun_levels[self.id];
        if previous == 0 {
            format!("Take {name}   /   LV {}", self.level)
        } else if self.better(run) {
            let before = run.configured(self.id);
            let after = run.at_level(self.id, self.level);
            let gain = ((after.damage - before.damage) * after.pellets as f32).round();
            format!("{name}   /   LV {previous} > {}   /   +{gain} DMG", self.level)
        } else {
            format!("Salvage {name}   /   +{} scrap & ammo", self.scrap(run))
        }
    }
}

impl Actor {
    pub fn gun_drop(&self) -> Option<GunDrop> {
        if self.kind.wild()
            || self.kind.boss()
            || self.kind == Kind::Hound
            || matches!(self.group, Group::Summoned(_))
        {
            return None;
        }
        if let Group::Ambush(n) = self.group {
            // The last rifleman stands directly on the way to the gate.
            return (n == 3).then_some(GunDrop { pos: self.pos, id: 0, level: 1 });
        }

        // Use the original post, not the death position or the combat RNG.
        // Reloading a checkpoint never rerolls the contents of a patrol.
        let seed = hash(self.home.x.to_bits() ^ self.home.y.to_bits().rotate_left(13));
        let (chance, bonus) = match self.rank {
            Rank::Captain => (100, 3),
            Rank::Elite => (100, 2),
            Rank::Veteran => (46, 1),
            _ => (17, 0),
        };
        if self.kind != Kind::Musketeer && seed % 100 >= chance {
            return None;
        }
        // Loot is tied to local danger, including the veteran campaign.
        // High ranks can yield a gun a few levels ahead of the local shop.
        let level =
            (self.level + self.level.saturating_sub(1) / 6 + bonus).clamp(1, MAX_GUN_LEVEL as u32) as u8;
        let count = SHOP_GUNS.iter().take_while(|&&i| STOCK_LEVEL[i] <= level).count();
        let id = SHOP_GUNS[hash(seed) as usize % count];
        Some(GunDrop { pos: self.pos, id, level })
    }
}

impl Run {
    pub fn stock_level(&self) -> u8 {
        self.level().min(MAX_GUN_LEVEL as u32) as u8
    }

    pub fn relic_level(&self, region: usize) -> u8 {
        self.stock_level()
            .max(SITES[keep(region)].challenge(self.veteran) as u8)
            .saturating_add(4)
            .min(MAX_GUN_LEVEL)
    }

    pub fn preview_level(&self, id: usize) -> u8 {
        match self.gun_levels[id] {
            0 if id >= FIRST_RELIC => self.relic_level(id - FIRST_RELIC),
            0 => self.stock_level().max(STOCK_LEVEL[id]),
            own => own,
        }
    }

    /// Ranks, kits, and slot assignments stay on the same model. No downgrade
    /// or free refill from re-equipping something already in the arsenal.
    pub fn acquire(&mut self, id: usize, level: u8) -> bool {
        if id >= WEAPON_COUNT || level <= self.gun_levels[id] || level > MAX_GUN_LEVEL {
            return false;
        }
        self.gun_levels[id] = level;
        self.ranks[id] = self.ranks[id].max(1);
        self.mag[id] = self.issued(id).mag;
        self.spare[id] = self.capacity(id);
        true
    }

    /// Loot should never switch weapons mid-fight or displace an occupied slot.
    pub(super) fn stow(&mut self, id: usize) -> Option<usize> {
        if let Some(slot) = self.slots.iter().position(|&s| s == Some(id)) {
            return Some(slot);
        }
        let slot = self.slots.iter().position(Option::is_none)?;
        self.slots[slot] = Some(id);
        Some(slot)
    }

    fn leave_gun(&mut self, drop: GunDrop) {
        self.drops.push(drop);
        if self.drops.len() > DROP_LIMIT {
            // Keep the best unclaimed copy of every model, even if the
            // player hasn't gone back to a distant battlefield yet.
            let mut best = [None; WEAPON_COUNT];
            for (i, d) in self.drops.iter().enumerate() {
                if d.better(self) && best[d.id].is_none_or(|old: usize| self.drops[old].level <= d.level) {
                    best[d.id] = Some(i);
                }
            }
            let i = self
                .drops
                .iter()
                .position(|d| !d.better(self))
                .or_else(|| self.drops.iter().enumerate().position(|(i, d)| best[d.id] != Some(i)))
                .expect("more drops than weapon models");
            self.drops.remove(i);
        }
    }
}

impl Game {
    pub(super) fn drop_weapon(&mut self, id: usize) {
        let actor = &mut self.actors[id];
        if let Some(mut drop) = actor.gun_drop().filter(GunDrop::valid) {
            // After a warden falls, tougher quest captains can supply new
            // copies of its relic. Never unlock one ahead of its boss.
            if actor.rank == Rank::Captain
                && let Some(id) = (FIRST_RELIC..WEAPON_COUNT)
                    .filter(|&id| (1..drop.level).contains(&self.run.gun_levels[id]))
                    .min_by_key(|&id| self.run.gun_levels[id])
            {
                drop.id = id;
            }
            // Gun and ordinary salvage share one pickup.
            actor.looted = true;
            self.run.leave_gun(drop);
            self.save_due = true;
        }
    }

    pub(super) fn salvage(&mut self, scrap: u32) {
        self.run.ammo(0.11);
        self.run.scrap += scrap;
        if self.rng.unit() < 0.22 && self.run.kits < self.run.max_kits() {
            self.run.kits += 1;
            self.message(format!("Ammunition    +{scrap} scrap    +1 medkit"));
        } else {
            self.message(format!("Ammunition    +{scrap} scrap"));
        }
    }

    pub(super) fn collect_weapon(&mut self, index: usize) {
        let drop = self.run.drops.remove(index);
        self.cue(Sound::Pickup);
        self.salvage(drop.scrap(&self.run));
        self.save_due = true;
        if self.run.acquire(drop.id, drop.level) {
            let name = self.run.issued(drop.id).name;
            let dest = self
                .run
                .stow(drop.id)
                .map_or_else(|| "[I] Arsenal".to_owned(), |slot| format!("Slot {}", slot + 1));
            self.message(format!("{name}   /   LV {}   /   {dest}", drop.level));
        }
    }
}
