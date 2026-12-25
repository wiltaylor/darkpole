//! A sale requires a usable counter in the world. Selecting equipment in
//! a field menu, inspecting the model or changing slots cannot spend scrap.
use super::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stock {
    Gun(usize),
    Suit(Armour),
}

/// A quote covers the actual gun in the display case, including any
/// modifications the owner will transfer to the new receiver.
#[derive(Clone, Copy)]
pub struct GunOffer {
    pub gun: Weapon,
    pub level: u8,
    pub price: u32,
    pub locked: bool,
    pub replacement: bool,
}

impl Run {
    pub fn offer(&self, id: usize) -> GunOffer {
        let own = self.gun_levels[id];
        let level =
            if own == 0 { self.stock_level().max(STOCK_LEVEL[id]) } else { self.stock_level().max(own) };
        let replacement = own > 0 && own < level;
        let locked = own == 0 && self.stock_level() < STOCK_LEVEL[id];
        let base = WEAPONS[id].price;
        let premium = (level as u32 - 1) / 5 * 10;
        let price = if own == level {
            0
        } else if replacement {
            (base / 3 + 3 * (level - own) as u32).min(base * 4 / 5) + premium
        } else {
            base + premium
        };
        GunOffer { gun: self.at_level(id, level), level, price, locked, replacement }
    }
}

impl Game {
    pub fn nearest_shop<'a>(&self, w: &'a World) -> &'a Shop {
        let distance = |s: &Shop| s.counter().distance_squared(self.run.pos);
        w.shops
            .iter()
            .filter(|s| self.run.free[s.site])
            .min_by(|a, b| distance(a).total_cmp(&distance(b)))
            .expect("Last Hearth always trades")
    }

    pub fn purchase(&mut self, w: &World, site: usize, item: Stock) -> Result<u32, &'static str> {
        if self.run.free.get(site) != Some(&true)
            || self.run.hp <= 0.
            || self.motion.air
            || self.interaction(w) != Some(Interaction::Shop(site))
        {
            return Err("Visit an open shop in a free town");
        }
        let bill = match item {
            Stock::Gun(i) if !SHOP_GUNS.contains(&i) => return Err("This weapon is not for sale"),
            Stock::Gun(i) => {
                let offer = self.run.offer(i);
                if offer.locked {
                    return Err("Raise your hunter level to unlock this model");
                }
                if offer.price == 0 {
                    return Err("You already own this weapon or better");
                }
                offer.price
            }
            Stock::Suit(suit) if self.run.armour.has(suit) => return Err("You already own this armour"),
            Stock::Suit(suit) => suit.stats().price,
        };
        if self.run.scrap < bill {
            return Err("You need more scrap");
        }
        self.run.scrap -= bill;
        match item {
            Stock::Gun(i) => {
                self.run.acquire(i, self.run.offer(i).level);
            }
            Stock::Suit(suit) => self.run.armour.add(suit),
        }
        self.save_due = true;
        self.cue(Sound::Pickup);
        Ok(bill)
    }
}
