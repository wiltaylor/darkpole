use super::*;

pub(super) fn visit(g: &mut Game, site: usize) {
    let w = world();
    let s = w.shop(site).unwrap();
    let f = heading(s.yaw);
    let p = s.counter().flat() - f * 1.36 - f.perp() * 1.27;
    assert!(w.clear(p, 0.49), "blocked stall at {}", SITES[site].name);
    g.travel(w, p, false);
    aim(g, s.counter() + Vec3::Y);
    assert_eq!(g.interaction(w), Some(Interaction::Shop(site)), "{}", SITES[site].name);
}

#[test]
fn thirteen_physical_counters_open_with_their_towns() {
    let w = world();
    assert_eq!(w.shops.len(), 13);
    let mut merchants = std::collections::HashSet::new();
    for (site, s) in SITES.iter().enumerate() {
        if site != HOME && s.kind != SiteKind::Town {
            assert!(w.shop(site).is_none());
            continue;
        }
        let mut g = fresh();
        let shop = w.shop(site).unwrap();
        assert!(merchants.insert(shop.merchant()));
        // Clear the defenders and their salvage. A nearby takedown or
        // body rightly takes priority while the bell is still bound.
        for a in &mut g.actors {
            if a.group.site() == Some(site) {
                a.hp = 0.;
                a.looted = true;
            }
        }
        visit(&mut g, site);
        let item = Stock::Gun(4);
        g.run.scrap = WEAPONS[4].price;
        if site != HOME {
            g.update_interactions(w, true);
            assert_eq!(g.signal, Signal::None);
            assert!(g.purchase(w, site, item).is_err());
            assert_eq!(g.nearest_shop(w).site, HOME);
            g.liberate(site);
            assert!(g.purchase(w, HOME, item).is_err());
        }
        assert_eq!(g.nearest_shop(w).site, site);
        let wallet = g.run.scrap;
        g.update_interactions(w, true);
        assert_eq!(g.signal, Signal::Shop(site));
        assert_eq!(g.purchase(w, site, item), Ok(WEAPONS[4].price));
        assert_eq!(g.run.scrap, wallet - WEAPONS[4].price);
        assert!(g.run.equip(4, 3));
        assert!(g.save_due);
    }
}

#[test]
fn a_purchase_requires_cash_life_and_a_nearby_visible_open_stall_on_foot() {
    let w = world();
    let mut g = fresh();
    g.run.xp = 3 * XP_PER_LEVEL;
    let gun = Stock::Gun(5);
    let coat = Stock::Suit(Armour::Veil);
    g.run.scrap = 1000;
    let expect_denied = |g: &mut Game| {
        let wallet = g.run.scrap;
        assert!(!g.run.equip(5, 0));
        assert!(!g.run.wear(Armour::Veil));
        assert!(g.purchase(w, HOME, gun).is_err());
        assert!(g.purchase(w, HOME, coat).is_err());
        assert_eq!((g.run.ranks[5], g.run.armour, g.run.scrap), (0, Wardrobe::default(), wallet));
    };
    expect_denied(&mut g);
    let s = w.shop(HOME).unwrap();
    g.travel(w, s.pos.flat() + heading(s.yaw) * 1.78, false);
    aim(&mut g, s.counter() + Vec3::Y);
    assert!(g.run.pos.distance(s.counter()) < 3.65);
    expect_denied(&mut g);
    visit(&mut g, HOME);
    g.motion.mounted = true;
    expect_denied(&mut g);
    g.motion.mounted = false;
    g.motion.air = true;
    expect_denied(&mut g);
    g.motion.air = false;
    g.run.hp = 0.;
    expect_denied(&mut g);
    g.run.hp = g.run.max_hp();
    for stock in [Stock::Gun(9), Stock::Gun(FIRST_RELIC), Stock::Gun(usize::MAX), Stock::Suit(Armour::Watch)] {
        assert!(g.purchase(w, HOME, stock).is_err());
    }
    assert!(g.purchase(w, usize::MAX, coat).is_err());
    assert_eq!(g.run.scrap, 1000);
    g.run.scrap = WEAPONS[5].price - 1;
    expect_denied(&mut g);
    g.run.scrap = 500;
    for (item, price) in [(gun, WEAPONS[5].price), (coat, Armour::Veil.stats().price)] {
        assert_eq!(g.purchase(w, HOME, item), Ok(price));
        assert!(g.purchase(w, HOME, item).is_err());
    }
    g.travel(w, SITES[1].pos, false);
    assert!(g.run.equip(5, 1));
    assert!(g.run.wear(Armour::Veil));
    assert_eq!(g.run.scrap, 500 - WEAPONS[5].price - Armour::Veil.stats().price);
}

#[test]
fn the_last_hearth_cache_offers_a_real_choice_at_the_first_shop() {
    let w = world();
    let mut g = fresh();
    let (id, cache) = w.near_points(SITES[HOME].pos, 12.).find(|(_, p)| p.kind == PointKind::Cache).unwrap();
    g.travel(w, cache.pos.flat() + Vec2::Y * 1.65, false);
    aim(&mut g, cache.pos + Vec3::Y * 0.56);
    assert_eq!(g.interaction(w), Some(Interaction::Point(id)));
    g.update_interactions(w, true);
    assert!(g.run.used.contains(&id));
    assert_eq!(g.run.scrap, 90);
    visit(&mut g, HOME);
    for (item, remaining) in [(Stock::Gun(4), 5), (Stock::Suit(Armour::Courier), 10)] {
        let mut restored = Game::new(w, g.run.clone());
        restored.purchase(w, HOME, item).unwrap();
        assert_eq!(restored.run.scrap, remaining);
        assert!(restored.purchase(w, HOME, Stock::Gun(4)).is_err());
        assert!(restored.purchase(w, HOME, Stock::Suit(Armour::Courier)).is_err());
    }
}

#[test]
fn older_saves_default_to_watch_and_owned_suits_persist_across_reprise() {
    let w = world();
    let mut data = serde_json::to_value(Run::fresh(w)).unwrap();
    data.as_object_mut().unwrap().remove("armour");
    let run: Run = serde_json::from_value(data).unwrap();
    assert!(run.valid(w));
    assert_eq!(run.armour, Wardrobe::default());
    let mut g = Game::new(w, run);
    visit(&mut g, HOME);
    g.run.scrap = 5000;
    for &s in &SUITS[1..] {
        assert_eq!(g.purchase(w, HOME, Stock::Suit(s)), Ok(s.stats().price));
        assert!(g.run.wear(s));
    }
    g.run.xp = 28 * XP_PER_LEVEL;
    for id in 4..FIRST_RELIC {
        let price = g.run.offer(id).price;
        assert_eq!(g.purchase(w, HOME, Stock::Gun(id)), Ok(price));
    }
    g.run.waypoint = Some(Waypoint::Shop(HOME, w.shop(HOME).unwrap().counter().flat()));
    g.run.hp = g.run.max_hp();
    let mut data = serde_json::to_value(&g.run).unwrap();
    let restored: Run = serde_json::from_value(data.clone()).unwrap();
    for r in [&restored, &restored.reprise(w)] {
        assert!(r.valid(w));
        assert_eq!(r.armour, g.run.armour);
        assert_eq!(r.armour.worn, Armour::Bastion);
        assert_eq!(r.ranks, g.run.ranks);
        assert_eq!(r.gun_levels, g.run.gun_levels);
        assert_eq!(r.hp, 181.);
    }
    data["armour"]["owned"][5] = serde_json::json!(false);
    assert!(!serde_json::from_value::<Run>(data).unwrap().valid(w));
}

fn dressed(s: Armour) -> Game {
    let mut g = fresh();
    g.run.armour.add(s);
    assert!(g.run.wear(s));
    g.motion.shield = 0.;
    g
}
fn close(a: f32, b: f32) {
    assert!((a - b).abs() < 0.002, "{a} != {b}");
}

#[test]
fn only_the_worn_suit_reduces_incoming_damage_and_stacks_multiplicatively() {
    for (s, percent) in SUITS.into_iter().zip([0, 12, 16, 20, 24, 35]) {
        let mut g = dressed(s);
        let factor = 1. - percent as f32 / 100.;
        // An owned plate set must never secretly contribute to a lighter coat.
        g.run.armour.add(Armour::Bastion);
        let origin = g.run.pos + Vec3::Z * 3.;
        g.damage(40., origin, "Frostbite");
        close(g.run.hp, 100. - 40. * factor);
        g.run.skills[Skill::Grit as usize] = true;
        g.run.hunts[3] = HuntStage::Taken;
        g.damage(50., origin, "Musketeer");
        close(g.run.hp, 100. - 40. * factor - 50. * factor * 0.76 * 0.9);
    }
}

#[test]
fn courier_sprint_and_heavy_plate_penalty_only_apply_on_foot() {
    let travel = |s, mounted, sprint| {
        let mut g = dressed(s);
        if mounted {
            riding(&mut g, Tier::Rook);
        }
        let controls = Controls { movement: Vec2::Y, sprint, ..Default::default() };
        for _ in 0..24 {
            g.movement(world(), controls, 1. / 60.);
        }
        (g.motion.velocity.flat().length(), 100. - g.motion.stamina)
    };
    let (base, cost) = travel(Armour::Watch, false, true);
    let (quick, low) = travel(Armour::Courier, false, true);
    close(quick, base * 1.15);
    close(low, cost * 0.7);
    close(travel(Armour::Bastion, false, false).0, travel(Armour::Watch, false, false).0 * 0.88);
    for s in [Armour::Bastion, Armour::Courier] {
        assert_eq!(travel(s, true, true), travel(Armour::Watch, true, true));
    }
}

#[test]
fn gunner_shortens_actual_reload_and_dampens_a_fired_shot() {
    let shoot_and_load = |s| {
        let mut g = dressed(s);
        g.weapons(world(), Controls { shot: true, ..Default::default() }, 0.01);
        let kick = g.hands.recoil;
        g.hands.cooldown = 0.;
        g.weapons(world(), Controls { reload: true, ..Default::default() }, 0.01);
        assert!(kick > 0. && g.hands.reload > 0.);
        (kick, g.hands.reload)
    };
    let (base, slow) = shoot_and_load(Armour::Watch);
    let (kick, fast) = shoot_and_load(Armour::Gunner);
    close(kick, base * 0.75);
    close(fast, slow * 0.78);
}

#[test]
fn medical_bonus_and_plate_health_cannot_be_farmed_by_repeated_swaps() {
    for (s, healed, regen) in [(Armour::Watch, 55., 6.), (Armour::Warden, 75., 9.)] {
        let mut g = dressed(s);
        g.run.hp = 10.;
        let n = g.run.kits;
        g.weapons(world(), Controls { heal: true, ..Default::default() }, 0.01);
        close(g.run.hp, 10. + healed);
        assert_eq!(g.run.kits, n - 1);
        g.timesince_hit = 8.;
        advance(&mut g, Controls::default(), 60);
        close(g.run.hp, 10. + healed + regen);
    }
    let mut g = dressed(Armour::Bastion);
    assert_eq!(g.run.max_hp(), 125.);
    g.run.hp = 120.;
    assert!(g.run.wear(Armour::Watch));
    assert_eq!(g.run.hp, 100.);
    g.run.hp = 54.;
    for _ in 0..5 {
        assert!(g.run.wear(Armour::Bastion) && g.run.wear(Armour::Watch));
    }
    assert_eq!(g.run.hp, 54.);
}

#[test]
fn ash_veil_changes_sentry_vision_and_hearing_but_cannot_hide_a_sled() {
    // Keep the guard's sight test fixed for a single AI step. Each distance
    // is within the base sense radius and just outside the reduced one.
    let notices = |s, visible, mounted| {
        let mut g = dressed(s);
        let dist = if visible { 44. } else { 14. };
        let mut sentry = Actor::new(Kind::Thrall, Group::Patrol, g.run.pos - Vec3::Z * dist, &mut g.rng);
        sentry.yaw = PI;
        sentry.sense = 0.5;
        sentry.can_see = visible;
        g.actors = vec![sentry];
        g.active = vec![0];
        g.site = None;
        g.storm = 0.;
        g.motion.sprint = true;
        if mounted {
            riding(&mut g, Tier::Rook);
        }
        g.think(world(), 1. / 60.);
        g.actors[0].notice > 0.
    };
    for visible in [false, true] {
        assert!(notices(Armour::Watch, visible, false));
        assert!(!notices(Armour::Veil, visible, false));
        assert!(notices(Armour::Veil, visible, true));
    }
}
