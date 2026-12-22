//! A sale requires a usable counter in the world. Selecting equipment in
//! a field menu, inspecting the model or changing slots cannot spend scrap.
use super::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stock {
    Gun(usize),
    Suit(Armour),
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
            Stock::Gun(i) if self.run.ranks[i] > 0 => return Err("You already own this weapon"),
            Stock::Gun(i) => WEAPONS[i].price,
            Stock::Suit(suit) if self.run.armour.has(suit) => return Err("You already own this armour"),
            Stock::Suit(suit) => suit.stats().price,
        };
        if self.run.scrap < bill {
            return Err("You need more scrap");
        }
        self.run.scrap -= bill;
        match item {
            Stock::Gun(i) => self.run.ranks[i] = 1,
            Stock::Suit(suit) => self.run.armour.add(suit),
        }
        self.save_due = true;
        self.cue(Sound::Pickup);
        Ok(bill)
    }
}
