//! Counter and field wardrobe. Browsing stock has no economic side effects.
//! The player must explicitly confirm the transaction on the details panel.
use super::*;

pub(super) fn initial_row(r: &Run, suits: bool) -> usize {
    if suits {
        SUITS.iter().position(|&s| !r.armour.has(s)).unwrap_or(r.armour.worn as usize)
    } else {
        SHOP_GUNS
            .iter()
            .position(|&id| {
                let offer = r.offer(id);
                !offer.locked && offer.price > 0
            })
            .unwrap_or(0)
    }
}

#[derive(Default)]
pub(super) struct Display {
    pub suits: bool,
    pub slot: Option<usize>,
    pub drag: Option<f32>,
    pub yaw: Option<f32>,
}

impl Display {
    pub fn angle(&self, t: f32) -> f32 {
        self.yaw.unwrap_or_else(|| (t * 0.77).sin() * 0.35)
    }
}

impl Ui {
    pub(super) fn stock(&self) -> Stock {
        if self.shop.suits { Stock::Suit(SUITS[self.selected]) } else { Stock::Gun(SHOP_GUNS[self.selected]) }
    }

    fn destination(&self, run: &Run) -> usize {
        let Stock::Gun(i) = self.stock() else { return run.selected };
        self.shop
            .slot
            .or_else(|| run.slots.iter().position(|&s| s == Some(i)))
            .or_else(|| run.slots.iter().position(Option::is_none))
            .unwrap_or(run.selected)
    }

    pub(super) fn shop_input(&mut self, input: &Commands, dx: i32, confirm: bool) -> Option<Action> {
        if input.key(Key::KeyF) && self.page == Outfit {
            return Some(Action::FindShop(None));
        }
        if input.key(Key::Tab) || dx != 0 {
            return Some(if self.page == Outfit { Action::Back } else { Action::StockTab(!self.shop.suits) });
        }
        if !self.shop.suits {
            for (i, key) in [Key::Digit1, Key::Digit2, Key::Digit3, Key::Digit4].into_iter().enumerate() {
                if input.key(key) {
                    self.shop.slot = Some(i);
                }
            }
        }
        let p = &input.pointer;
        if p.click && (494.0..1096.).contains(&p.pos.x) && (171.0..686.).contains(&p.pos.y) {
            self.shop.drag = Some(p.pos.x);
        }
        if let Some(x) = self.shop.drag {
            self.shop.yaw = Some(self.shop.angle(self.time) + (p.pos.x - x) * 0.011);
            self.shop.drag = p.held.then_some(p.pos.x);
        }
        if p.right {
            self.shop.yaw = None;
            self.shop.drag = None;
        }
        confirm.then_some(Action::Checkout)
    }

    pub(super) fn find_shop(&mut self, w: &World, g: &mut Game, site: Option<usize>) {
        let shop = if let Some(i) = site {
            let Some(shop) = w.shop(i).filter(|s| g.run.free[s.site]) else {
                self.hint("Liberate the town to reopen its shop");
                return;
            };
            shop
        } else {
            g.nearest_shop(w)
        };
        g.run.waypoint = Some(Waypoint::Shop(shop.site, shop.counter().flat()));
        g.message(format!("{}    /    {}'s shop marked", SITES[shop.site].name, shop.merchant()));
        self.save_requested = true;
        self.open(Play, g);
    }

    pub(super) fn checkout(&mut self, w: &World, g: &mut Game) {
        let item = self.stock();
        let slot = self.destination(&g.run);
        let owned = match item {
            Stock::Suit(s) if s == g.run.armour.worn => return,
            Stock::Gun(i) if g.run.offer(i).price == 0 && g.run.selected == slot && g.run.weapon() == i => {
                return;
            }
            Stock::Gun(i) => g.run.offer(i).price == 0,
            Stock::Suit(s) => g.run.armour.has(s),
        };
        let paid = if owned {
            0
        } else if let Trade(site) = self.page {
            match g.purchase(w, site, item) {
                Ok(price) => price,
                Err(note) => {
                    g.cue(Sound::Click);
                    self.hint(note);
                    return;
                }
            }
        } else {
            self.hint("Visit a shop in Last Hearth or a free town to buy armour");
            return;
        };
        let mut note = match item {
            Stock::Gun(i) => {
                if !g.run.equip(i, slot) {
                    return;
                }
                self.shop.slot = None;
                g.weapon_changed();
                format!("{} LV {}    /    slot {}", g.run.issued(i).name, g.run.gun_levels[i], slot + 1)
            }
            Stock::Suit(suit) => {
                if !g.change_armour(suit) {
                    return;
                }
                format!("Wearing {}", suit.stats().name)
            }
        };
        if paid > 0 {
            note.push_str(&format!("    /    −{paid} scrap"));
        }
        g.save_due = true;
        g.cue(Sound::Reload);
        self.hint(note);
    }

    pub(super) fn draw_stock(&mut self, c: &mut Canvas, w: &World, g: &Game) {
        let run = &g.run;
        let field = self.page == Outfit;
        let start = -c.origin;
        c.fade(start, v(c.screen.x, c.origin.y + 295.), INK, alpha(INK, 0.), false);
        c.fade(v(start.x, 626.), v(c.screen.x, c.origin.y + 274.), alpha(INK, 0.), INK, false);
        for (x, end) in [(start.x, 500.), (1100., 1600. + c.origin.x)] {
            c.rect(x, start.y, end - x, c.screen.y, alpha(INK, 0.92));
        }
        c.fade(v(500., start.y), v(114., c.screen.y), alpha(INK, 0.92), alpha(INK, 0.), true);
        c.fade(v(986., start.y), v(114., c.screen.y), alpha(INK, 0.), alpha(INK, 0.92), true);
        c.crest(v(95., 73.), 34., GOLD);
        if let Trade(site) = self.page {
            let shop = w.shop(site).expect("town counter");
            c.heading(149., 62., &format!("{}'s shop", shop.merchant()), 36., IVORY);
            c.label(152., 97., &SITES[site].name.to_uppercase(), 15., GOLD);
            if self.feedback.is_none() {
                let line = if site == HOME && run.stats.caches == 0 && run.scrap < Armour::Courier.stats().price
                {
                    "The watch left sixty scrap in the chest beside my stall. It's yours."
                } else {
                    shop.greeting()
                };
                c.center(800., 817., &format!("“{line}”"), 19., SILVER);
            }
            for (suits, label, x) in [(false, "GUNS", 568.), (true, "ARMOUR", 812.)] {
                let action = Action::StockTab(suits);
                let active = self.shop.suits == suits;
                let col = if active {
                    GOLD
                } else if self.hovered == Some(action) {
                    IVORY
                } else {
                    SILVER
                };
                c.center_label(x + 109., 74., label, 22., col);
                if active {
                    c.rect(x + 11., 116., 196., 3.2, GOLD);
                }
                self.button(v(x, 36.), v(219., 82.), action);
            }
        } else {
            c.heading(149., 62., "Armour", 36., IVORY);
            c.label(152., 97., "FIELD LOADOUT", 15., GOLD);
            c.center_label(800., 73., "ARSENAL    /    ARMOUR", 20., SILVER);
        }
        c.icon(Glyph::Coin, v(1330., 75.), 16., GOLD);
        c.right(1520., 75., &format!("{} scrap", run.scrap), 27., IVORY);
        c.edge(68., 119., 1460., FAINT);
        let suits = self.shop.suits;
        let list_title = if suits { "ARMOUR" } else { "FIREARMS" };
        c.label(77., 169., list_title, 17., GOLD);
        if suits {
            c.right(465., 169., if field { "Ownership" } else { "Stock" }, 19., GREY);
        } else {
            c.right(465., 169., &format!("Hunter LV {}", run.level()), 19., SILVER);
        }
        let step = if suits { 94. } else { 61. };
        for i in 0..self.count() {
            let y = 201. + step * i as f32;
            let h = step - 4.;
            let cy = y + h * 0.5;
            let action = Action::Choice(i);
            let active = self.selected == i;
            if active || self.hovered == Some(action) {
                c.fade(
                    v(62., y),
                    v(424., h),
                    alpha(WINE, if active { 0.72 } else { 0.23 }),
                    alpha(WINE, 0.04),
                    true,
                );
            }
            if active {
                c.rect(62., y, 3., h, GOLD);
            }
            let col = if active { IVORY } else { SILVER };
            let (cost, owned, wearing, lock) = if suits {
                let suit = SUITS[i];
                let stats = run.armour_stats(suit);
                c.icon(Glyph::Shield, v(115., cy), 23., if active { GOLD } else { GREY });
                c.diamond(v(115., cy - 3.), 5.5, col);
                c.bold(174., cy - 14., stats.name, 23., col);
                let info = format!(
                    "{:.1}% block   /   {} HP",
                    stats.reduction,
                    super::classes::extra_hp(stats.health)
                );
                c.text(174., cy + 15., &info, 18., if active { SILVER } else { GREY });
                (stats.price, run.armour.has(suit), run.armour.worn == suit, None)
            } else {
                let id = SHOP_GUNS[i];
                let offer = run.offer(id);
                let hue = if offer.locked && !active { GREY } else { col };
                super::menus::silhouette(c, v(115., cy), 0.35, offer.gun.style, hue);
                c.bold(169., cy, offer.gun.name, 21., hue);
                if offer.replacement {
                    c.right(378., cy, &format!("{} > {}", run.gun_levels[id], offer.level), 17., TEAL);
                }
                (
                    offer.price,
                    offer.price == 0,
                    offer.price == 0 && run.slots.contains(&Some(id)),
                    offer.locked.then_some(offer.level),
                )
            };
            if let Some(level) = lock {
                c.right(465., cy, &format!("LV {level}"), 18., GREY);
            } else if wearing {
                c.right(465., cy, "Equipped", 19., TEAL);
            } else if owned {
                c.right(465., cy, "Owned", 19., SILVER);
            } else {
                c.icon(Glyph::Coin, v(400., cy + 1.), 10., GOLD);
                c.right(465., cy, &cost.to_string(), 21., if cost <= run.scrap { GOLD } else { GREY });
            }
            c.edge(74., y + h, 401., alpha(FAINT, 0.59));
            self.button(v(61., y), v(427., h), action);
        }

        let item = self.stock();
        let (name, category, desc, price, owned, equipped, level, locked, replacement) = match item {
            Stock::Gun(i) => {
                let offer = run.offer(i);
                (
                    offer.gun.name,
                    offer.gun.class,
                    offer.gun.text,
                    offer.price,
                    offer.price == 0,
                    offer.price == 0 && run.selected == self.destination(run) && run.weapon() == i,
                    offer.level as u32,
                    offer.locked,
                    offer.replacement,
                )
            }
            Stock::Suit(s) => {
                let a = s.stats();
                (
                    a.name,
                    "Body armour",
                    a.description,
                    a.price,
                    run.armour.has(s),
                    run.armour.worn == s,
                    run.level(),
                    false,
                    false,
                )
            }
        };
        c.center_label(800., 174., &format!("{}    /    LEVEL {}", category.to_uppercase(), level), 17., GOLD);
        c.title(800., 226., name, 40., IVORY);
        let x = 1125.;
        c.label(x, 169., if suits { "PROTECTION" } else { "WEAPON STATS" }, 17., GOLD);
        c.wrapped(x, 215., desc, 22., 384., SILVER);
        match item {
            Stock::Suit(suit) => self.armour_stats(c, run, suit),
            Stock::Gun(id) => self.gun_stats(c, run, id),
        }
        let spin = if self.touch { "Drag to turn" } else { "Drag to turn    /    Right click to reset" };
        c.center(800., 665., spin, 18., SILVER);
        if suits {
            c.center_label(800., 729., "WORN", 15., GOLD);
            c.center(
                800.,
                762.,
                &format!(
                    "{}    /    {:.1}% reduction    /    {} HP",
                    run.suit().name,
                    run.suit().reduction,
                    super::classes::extra_hp(run.suit().health)
                ),
                21.,
                IVORY,
            );
        } else {
            c.center_label(800., 705., "EQUIP IN SLOT", 15., GOLD);
            for i in 0..4 {
                let on = i == self.destination(run);
                let pos = v(514. + i as f32 * 145., 730.);
                let col = if on { GOLD } else { SILVER };
                c.rect(pos.x, pos.y, 137., 55., if on { alpha(WINE, 0.7) } else { DARK });
                c.outline(pos.x, pos.y, 137., 55., if on { GOLD } else { FAINT });
                c.center(pos.x + 68., pos.y + 28., &format!("{}  {}", i + 1, run.slot_name(i)), 17., col);
                self.button(pos, v(137., 55.), Action::Slot(i));
            }
        }

        if field && !owned {
            c.text(x, 676., "For sale at an open town shop.", 20., SILVER);
            self.command(c, v(x, 727.), 387., "F", "Mark nearest shop", Action::FindShop(None), true);
        } else {
            let can = !locked && (owned || price <= run.scrap);
            let prompt = if locked {
                format!("Unlocks at level {level}")
            } else if equipped {
                "Equipped".to_string()
            } else if owned {
                "Equip".into()
            } else if replacement {
                format!("Upgrade    /    {price} scrap")
            } else {
                format!("Buy and equip    /    {price} scrap")
            };
            let line = if locked {
                format!("Gain {} more levels to buy", level - run.level())
            } else if equipped {
                "Currently equipped".to_string()
            } else if owned {
                "Already owned    /    Free to equip".to_string()
            } else if !can {
                format!("You need {} more scrap", price - run.scrap)
            } else if replacement {
                "Keeps your rank and fittings".to_string()
            } else {
                format!("{} scrap left after purchase", run.scrap - price)
            };
            c.bold(x, 677., &line, 20., if can { SILVER } else { RED });
            self.command(c, v(x, 727.), 387., "E", &prompt, Action::Checkout, can && !equipped);
        }
        c.edge(68., 836., 1460., FAINT);
        c.key(75., 865., "ESC", IVORY);
        c.bold(136., 865., if field { "Arsenal" } else { "Leave shop" }, 19., SILVER);
        self.button(v(70., 839.), v(265., 53.), Action::Back);
        let actions = if self.touch {
            "Tap an item to preview    /    Tap the button to equip"
        } else if field {
            "W / S    Select       /       E    Equip       /       F    Find shop"
        } else {
            "Tab    Guns or armour       /       W / S    Select       /       E    Confirm"
        };
        c.right(1516., 865., actions, 18., SILVER);
    }

    fn armour_stats(&self, c: &mut Canvas, r: &Run, s: Armour) {
        let a = r.armour_stats(s);
        let change = a.reduction - r.suit().reduction;
        let col = match change.total_cmp(&0.) {
            std::cmp::Ordering::Greater => TEAL,
            std::cmp::Ordering::Less => RED,
            _ => IVORY,
        };
        stat(c, 320., "Damage reduction", &format!("{:.1}%", a.reduction), col);
        stat(c, 360., "With skills and trophies", &format!("{:.1}%", 100. * (1. - r.damage_taken(s))), IVORY);
        stat(c, 400., "Max health from armour", &super::classes::extra_hp(a.health), TEAL);
        c.label(1125., 458., "SUIT TRAITS", 16., GOLD);
        let percent = |f: f32| format!("{:+.0}%", (f - 1.) * 100.);
        let lines = match s {
            Armour::Watch => [("Standard issue", "Light wool".into()), ("", "".into())],
            Armour::Courier => [("Sprint speed", percent(a.sprint)), ("Stamina cost", percent(a.stamina_cost))],
            Armour::Veil => {
                [("Footstep range", percent(a.noise)), ("Enemy sight range", percent(a.visibility))]
            }
            Armour::Gunner => [("Reload time", percent(a.reload)), ("Recoil", percent(a.recoil))],
            Armour::Warden => {
                [("Health per medkit", format!("+{:.0}", a.healing)), ("Health recovery", percent(a.recovery))]
            }
            Armour::Bastion => {
                [("Plate health included", "+25".into()), ("Speed on foot", percent(a.foot_speed))]
            }
        };
        for (i, (label, text)) in lines.iter().enumerate() {
            if !label.is_empty() {
                stat(
                    c,
                    505. + i as f32 * 44.,
                    label,
                    text,
                    if s == Armour::Watch {
                        SILVER
                    } else if s == Armour::Bastion && i == 1 {
                        RED
                    } else {
                        TEAL
                    },
                );
            }
        }
        if change != 0. {
            c.text(1125., 612., &format!("{change:+.1} points of protection vs worn armour"), 19., col);
        }
    }
    fn gun_stats(&self, c: &mut Canvas, r: &Run, id: usize) {
        let offer = r.offer(id);
        let gun = offer.gun;
        let damage = if gun.pellets > 1 {
            format!("{:.0} x {}", gun.damage, gun.pellets)
        } else {
            format!("{:.0}", gun.damage)
        };
        for (n, (label, value)) in [
            ("Damage", damage),
            ("Rate of fire", format!("{:.0} rpm", 60. / gun.delay)),
            ("Magazine", format!("{} rounds", gun.mag)),
            ("Reload", format!("{:.2} sec", gun.load)),
            ("Reserve", if id == PISTOL { "Unlimited".into() } else { format!("{} rounds", r.capacity(id)) }),
        ]
        .iter()
        .enumerate()
        {
            stat(c, 341. + n as f32 * 48., label, value, IVORY);
        }
        if offer.replacement {
            let current = r.configured(id);
            let damage = (gun.damage - current.damage) * gun.pellets as f32;
            c.bold(
                1125.,
                606.,
                &format!("LV {} > {}    /    +{damage:.0} damage", r.gun_levels[id], offer.level),
                21.,
                TEAL,
            );
        } else {
            c.text(
                1125.,
                606.,
                &format!("Slot {}    /    {}", self.destination(r) + 1, r.slot_name(self.destination(r))),
                20.,
                GOLD,
            );
        }
    }
}
fn stat(c: &mut Canvas, y: f32, label: &str, value: &str, col: Color) {
    c.text(1125., y, label, 21., SILVER);
    c.right(1512., y, value, 22., col);
    c.edge(1125., y + 22., 387., alpha(FAINT, 0.58));
}
