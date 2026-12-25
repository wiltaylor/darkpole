use super::*;

#[test]
fn each_hunter_starts_with_only_their_pistol_and_never_runs_out_of_spares() {
    let w = world();
    for (class, name) in CLASSES.into_iter().zip(["Mercy", "Vesper", "Rivet"]) {
        let run = Run::new(w, class);
        assert!(run.valid(w));
        assert_eq!(run.gun().name, name);
        assert_eq!(run.gun().style, Style::Pistol);
        assert!(run.gun().quiet());
        assert_eq!(run.gun().scoped(), class == Class::Marksman);
        assert_eq!(run.weapon(), PISTOL);
        assert_eq!(run.slots, [Some(PISTOL), None, None, None]);
        assert_eq!(run.gun_levels, run.ranks);
        assert_eq!(run.ranks.iter().map(|&n| u32::from(n)).sum::<u32>(), 1);
        let mut g = Game::new(w, Run::stationed(w, class));
        for n in [1, 3, 4, usize::MAX] {
            g.weapons(w, Controls { select: Some(n), ..Default::default() }, 0.01);
        }
        g.weapons(w, Controls { scroll: 1, ..Default::default() }, 0.01);
        assert_eq!(g.run.weapon(), PISTOL);
        g.run.spare[PISTOL] = 0;
        g.weapons(w, Controls { fire: true, ..Default::default() }, 0.01);
        assert_eq!(g.run.mag[PISTOL], 11);
        g.run.mag[PISTOL] = 0;
        for _ in 0..150 {
            g.weapons(w, Controls::default(), 0.02);
        }
        assert_eq!(g.run.mag[PISTOL], 12);
        assert_eq!(g.run.spare[PISTOL], 0);
        g.travel(w, SITES[HOME].pos, true);
        assert_eq!(g.run.mag.iter().sum::<u16>(), 12);
        assert!(g.run.valid(w));
    }
}

#[test]
fn scrolling_skips_empty_slots_and_a_full_loadout_sends_new_models_to_the_arsenal() {
    let w = world();
    let mut run = Run::stationed(w, Class::Soldier);
    run.acquire(4, 1);
    assert!(run.equip(4, 3));
    assert_eq!(run.cycle_weapon(1), Some(0));
    assert_eq!(run.cycle_weapon(-1), Some(0));
    let mut g = Game::new(w, run);
    g.weapons(w, Controls { scroll: 1, ..Default::default() }, 0.01);
    assert_eq!(g.run.weapon(), PISTOL);
    g.weapons(w, Controls { scroll: -1, ..Default::default() }, 0.01);
    assert_eq!(g.run.weapon(), 4);
    for id in [2, 3, 8] {
        g.run.drops.push(GunDrop { id, level: 23, pos: g.run.pos });
        g.update_interactions(w, true);
        assert!(g.run.drops.is_empty() && g.run.valid(w));
    }
    assert_eq!(g.run.slots, [PISTOL, 2, 3, 4].map(Some));
    assert_eq!(g.run.weapon(), 4);
    assert!(g.run.equip(8, 1));
    assert_eq!(g.run.weapon(), 8);
    assert_eq!(g.run.gun_levels[8], 23);
}

#[test]
fn pickup_is_distinct_from_the_body_and_survives_a_bell_and_a_checkpoint() {
    let w = world();
    let mut g = Game::new(w, Run::stationed(w, Class::Marksman));
    let i = g.actors.iter().position(|a| a.group == Group::Guard(1) && a.kind == Kind::Musketeer).unwrap();
    g.travel(w, g.actors[i].pos.flat(), false);
    let drop = g.actors[i].gun_drop().unwrap();
    g.hit_actor(w, i, g.actors[i].max_hp(), false, g.actors[i].center());
    assert!(g.save_due && g.actors[i].looted);
    assert_eq!(g.run.drops, [drop]);
    g.liberate(1);
    assert!(g.run.free[1] && !g.actors[i].enabled);
    let saved = serde_json::to_vec(&g.run).unwrap();
    let mut g = Game::new(w, serde_json::from_slice(&saved).unwrap());
    assert_eq!(g.run.drops, [drop]);
    g.run.pitch = -1.2;
    assert_eq!(g.interaction(w), Some(Interaction::Weapon(0)));
    g.update_interactions(w, true);
    assert!(g.run.drops.is_empty() && g.save_due && g.run.valid(w));
    assert_eq!(g.run.gun_levels[drop.id], drop.level);
    assert_eq!(g.run.mag[drop.id], g.run.issued(drop.id).mag);
    assert_ne!(g.interaction(w), Some(Interaction::Weapon(0)));
    assert!(g.run.dead.contains(&i));
}

#[test]
fn higher_level_copies_keep_crafts_and_only_redundant_guns_are_scrapped() {
    let w = world();
    let mut g = fresh();
    g.run.scrap = 1500;
    g.run.hides = 20;
    assert!(g.run.upgrade(0));
    g.run.fit(0, Kit::Brace).unwrap();
    let old = g.run.gun();
    g.xp(18 * XP_PER_LEVEL);
    assert_eq!(g.run.gun_levels[0], 1);
    assert!(g.run.gun().damage < old.damage * 1.1);
    for level in [15, 15, 7] {
        let d = GunDrop { pos: g.run.pos, id: 0, level };
        g.run.drops.push(d);
        let better = d.better(&g.run);
        let scrap = g.run.scrap;
        g.run.mag[0] = 3;
        g.update_interactions(w, true);
        assert_eq!(g.run.scrap - scrap, if better { 7 } else { d.scrap(&g.run) });
        assert_eq!(g.run.gun_levels[0], 15);
        assert_eq!(g.run.ranks[0], 2);
        assert_eq!(g.run.gun().kit, Kit::Brace);
        assert_eq!(g.run.mag[0], if better { 30 } else { 3 });
        assert!(g.run.valid(w));
    }
    let after = g.run.gun();
    assert!(after.damage > old.damage * 1.6 && after.kick < old.kick && after.load < old.load);
    assert!(after.spread < old.spread);
    assert!(g.purchase(w, HOME, Stock::Gun(0)).is_err());
    trade::visit(&mut g, HOME);
    let offer = g.run.offer(0);
    assert!(offer.replacement && !offer.locked && offer.price < WEAPONS[0].price);
    let scrap = g.run.scrap;
    assert_eq!(g.purchase(w, HOME, Stock::Gun(0)), Ok(offer.price));
    assert_eq!(g.run.gun_levels[0], 19);
    assert_eq!(g.run.gun().kit, Kit::Brace);
    assert_eq!(g.run.ranks[0], 2);
    assert_eq!(g.run.gun().damage, offer.gun.damage);
    assert!(g.purchase(w, HOME, Stock::Gun(0)).is_err());
    assert_eq!(g.run.scrap, scrap - offer.price);
    assert_eq!(g.run.weapon(), 0);
}

#[test]
fn drop_tables_cover_ordinary_stock_and_are_reproducible_across_loads() {
    let w = world();
    let first = fresh();
    let second = Game::new(w, first.run.clone());
    let mut counts = [0; FIRST_RELIC];
    for (a, again) in first.actors.iter().zip(&second.actors) {
        let drop = a.gun_drop();
        assert_eq!(drop, again.gun_drop());
        if a.kind.wild() || a.kind.boss() || a.kind == Kind::Hound {
            assert_eq!(drop, None);
        }
        if a.kind == Kind::Musketeer || a.rank == Rank::Captain {
            assert!(drop.is_some());
        }
        if let Some(d) = drop {
            assert!(d.valid() && d.level as u32 >= a.level);
            counts[d.id] += 1;
        }
    }
    println!("Weapon drops in the fixed world {counts:?}");
    assert!(counts.into_iter().all(|n| n > 0));
    assert!(SHOP_GUNS.windows(2).all(|ids| STOCK_LEVEL[ids[0]] <= STOCK_LEVEL[ids[1]]));
}

#[test]
fn malformed_weapon_saves_do_not_reach_the_renderer() {
    let w = world();
    let run = Run::stationed(w, Class::Soldier);
    let mut broken = run.clone();
    broken.selected = 1;
    assert!(!broken.valid(w));
    for id in [PISTOL, 0, WEAPON_COUNT, usize::MAX] {
        let mut broken = run.clone();
        broken.slots[1] = Some(id);
        assert!(!broken.valid(w));
    }
    for level in [0, MAX_GUN_LEVEL + 1] {
        let mut broken = run.clone();
        broken.gun_levels[PISTOL] = level;
        assert!(!broken.valid(w));
    }
    let drop = GunDrop { pos: run.pos, level: 1, id: 0 };
    for d in [
        GunDrop { level: 0, ..drop },
        GunDrop { id: FIRST_RELIC, ..drop },
        GunDrop { id: usize::MAX, ..drop },
        GunDrop { pos: Vec3::NAN, ..drop },
        GunDrop { id: 9, ..drop },
    ] {
        let mut broken = run.clone();
        broken.drops.push(d);
        assert!(!broken.valid(w));
    }
    let mut broken = run;
    broken.drops.resize(DROP_LIMIT + 1, drop);
    assert!(!broken.valid(w));
}

#[test]
fn district_difficulty_outpaces_training_and_rewarding_a_current_rifle_matters() {
    let w = world();
    let mut g = Game::new(w, Run::stationed(w, Class::Soldier));
    let mut target = Actor::new(Kind::Thrall, Group::Patrol, Vec3::ZERO, &mut g.rng);
    let mut previous = (0., 0., 0.);
    for district in BIOMES {
        let level = district.level();
        g.run.xp = (level - 1) * XP_PER_LEVEL;
        target.level = level;
        let hp = target.max_hp();
        let trained = g.run.at_level(0, 1).damage;
        let current = g.run.at_level(0, level as u8).damage;
        let unarmoured = target.force() * g.run.damage_taken(Armour::Watch);
        let effort = hp / current;
        assert!(hp > previous.0 && effort > previous.1 && unarmoured > previous.2);
        previous = (hp, effort, unarmoured);
        let hits = effort.ceil() as u32;
        let old_hits = (hp / trained).ceil() as u32;
        assert!((3..=5).contains(&hits));
        if level == 1 {
            assert_eq!((hits, old_hits), (3, 3));
        } else if district == Biome::Crown {
            assert_eq!((hits, old_hits), (5, 15));
        }
        println!("LV {level}: {hp:.0} HP, {current:.1} per round, {hits} hits on level / {old_hits} with LV 1");
    }
}

#[test]
fn stock_gates_and_prices_match_all_class_previews_and_do_not_consume_cash_on_failure() {
    let w = world();
    for class in CLASSES {
        let mut g = Game::new(w, Run::stationed(w, class));
        trade::visit(&mut g, HOME);
        for id in SHOP_GUNS {
            let min = STOCK_LEVEL[id] as u32;
            if min > 1 {
                g.run.xp = (min - 2) * XP_PER_LEVEL;
                let offer = g.run.offer(id);
                assert!(offer.locked);
                g.run.scrap = 900;
                assert!(g.purchase(w, HOME, Stock::Gun(id)).is_err());
                assert_eq!(g.run.scrap, 900);
            }
            let level = if id == PISTOL { 2 } else { min };
            g.run.xp = (level - 1) * XP_PER_LEVEL;
            let offer = g.run.offer(id);
            assert!(!offer.locked && offer.price > 0);
            g.run.scrap = offer.price - 1;
            assert!(g.purchase(w, HOME, Stock::Gun(id)).is_err());
            assert_eq!(g.run.scrap, offer.price - 1);
            g.run.scrap += 1;
            assert_eq!(g.purchase(w, HOME, Stock::Gun(id)), Ok(offer.price));
            assert_eq!(g.run.scrap, 0);
            assert_eq!(g.run.gun_levels[id], level as u8);
            let bought = g.run.configured(id);
            assert_eq!(bought.name, offer.gun.name);
            assert_eq!(bought.damage, offer.gun.damage);
            assert_eq!(bought.load, offer.gun.load);
            assert_eq!(bought.kick, offer.gun.kick);
            assert_eq!(bought.spread, offer.gun.spread);
            assert!(g.run.valid(w));
        }
    }
}

#[test]
fn tougher_quest_captains_can_replace_a_relic_only_after_the_warden_falls() {
    let w = world();
    let mut g = fresh();
    let captain = g.actors.iter().position(|a| a.rank == Rank::Captain && a.level > 40).unwrap();
    g.drop_weapon(captain);
    assert!(g.run.drops.pop().unwrap().id < FIRST_RELIC);
    for site in towns(0) {
        g.liberate(site);
    }
    g.liberate(keep(0));
    let awarded = g.run.gun_levels[FIRST_RELIC];
    assert!(awarded > g.run.stock_level());
    g.drop_weapon(captain);
    let improved = g.run.drops[0];
    assert_eq!(improved.id, FIRST_RELIC);
    assert!(improved.level > awarded);
    assert!(g.run.valid(w));
    g.collect_weapon(0);
    assert_eq!(g.run.gun_levels[FIRST_RELIC], improved.level);
    assert!(g.run.gun_levels[FIRST_RELIC + 1..].iter().all(|&l| l == 0));
    let veteran = g.run.reprise(w);
    assert_eq!(veteran.gun_levels, g.run.gun_levels);
    assert!(veteran.valid(w) && veteran.drops.is_empty());
}

#[test]
fn crowded_battlefields_preserve_the_best_remaining_upgrade_of_each_model() {
    let w = world();
    let mut g = Game::new(w, Run::stationed(w, Class::Soldier));
    let i = g.actors.iter().position(|a| a.group == Group::Guard(1) && a.kind == Kind::Musketeer).unwrap();
    let best = GunDrop { id: 9, level: MAX_GUN_LEVEL, pos: g.run.pos };
    let salvage = GunDrop { id: PISTOL, level: 1, pos: g.run.pos };
    g.run.drops.push(best);
    g.run.drops.resize(DROP_LIMIT - 1, GunDrop { id: 0, level: 2, pos: g.run.pos });
    g.run.drops.push(salvage);
    g.drop_weapon(i);
    assert_eq!(g.run.drops.len(), DROP_LIMIT);
    assert!(!g.run.drops.contains(&salvage));
    for _ in 0..(DROP_LIMIT * 2) {
        g.drop_weapon(i);
    }
    assert_eq!(g.run.drops.len(), DROP_LIMIT);
    assert!(g.run.drops.contains(&best));
    assert!(g.run.drops.iter().any(|d| d.id == 0 && d.level >= 2));
    assert!(g.run.valid(w));
}
