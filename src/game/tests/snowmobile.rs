use super::*;

fn approach(g: &mut Game, id: usize) {
    let w = world();
    let m = w.motor_pools[id];
    if id > 0 {
        assert_eq!(m.site, town_site(id - 1));
    }
    let p = m.pos.flat() - heading(m.yaw).perp() * 2.;
    assert!(w.clear(p, 0.62));
    g.travel(w, p, false);
    aim(g, m.pos + Vec3::Y);
    assert_eq!(g.interaction(w), Some(Interaction::Drive(id)), "{}", SITES[m.site].name);
}
fn board(g: &mut Game, id: usize, tier: Tier) {
    let w = world();
    let m = w.motor_pools[id];
    approach(g, id);
    let wallet = g.run.scrap;
    advance(g, Controls { interact: true, ..Default::default() }, 1);
    assert_eq!(g.signal, Signal::Hire(id));
    g.signal = Signal::None;
    assert!(!g.motion.mounted);
    assert_eq!(g.run.scrap, wallet);
    assert!(g.hire_machine(w, id, tier));
    assert_eq!(g.run.scrap, wallet - tier.specs().price);
    assert!(!g.hire_machine(w, id, tier));
    assert_eq!(g.run.scrap, wallet - tier.specs().price);
    assert!(g.motion.mounted);
    assert_eq!(g.run.driving(), Some(id));
    assert!(g.run.pos.distance(m.pos) < 0.001);
    assert_eq!(g.run.parked_machines(w).count(), TOWNS);
}

#[test]
fn drive_from_every_plaza_out_the_gate_then_park_and_remount() {
    let w = world();
    let mut g = fresh();
    g.run.cold_start = ColdStart::Complete;
    g.run.scrap = 5000;
    g.run.xp = XP_PER_LEVEL * 10;
    assert_eq!(w.motor_pools.len(), TOWNS + 1);
    for (id, &m) in w.motor_pools.iter().enumerate() {
        g.run.free[m.site] = true;
        let tier = TIERS[id % 4];
        board(&mut g, id, tier);
        let balance = g.run.scrap;
        let riding = serde_json::to_string(&g.run).unwrap();
        g = Game::new(w, serde_json::from_str(&riding).unwrap());
        assert!(g.motion.mounted && g.run.valid(w));
        let dist = if id == 0 { 54. } else { 45. };
        for _ in 0..152 {
            advance(&mut g, Controls { movement: Vec2::Y, sprint: true, ..Default::default() }, 1);
            if g.run.pos.distance(m.pos) > dist {
                break;
            }
        }
        assert!(
            g.speed() > (tier.specs().speed as f32 / 3.6) * 0.88 && g.run.pos.distance(m.pos) > dist,
            "blocked at {} {:?}",
            SITES[m.site].name,
            g.run.pos
        );
        advance(&mut g, Controls { crouch: true, ..Default::default() }, 35);
        assert!(g.speed() < 0.25);
        let parked = g.run.pos;
        advance(&mut g, Controls { interact: true, ..Default::default() }, 1);
        assert!(!g.motion.mounted && g.run.driving().is_none());
        assert!(g.run.valid(w));
        g = Game::new(w, g.run.clone());
        assert!(matches!(g.run.snowmobiles[id], Snowmobile::Parked{pos,..} if pos.distance(parked) < 0.04));
        aim(&mut g, parked + Vec3::Y);
        advance(&mut g, Controls { interact: true, ..Default::default() }, 1);
        assert_eq!(g.run.driving(), Some(id));
        assert_eq!(g.run.machine().unwrap().tier, tier);
        assert_eq!(g.run.scrap, balance);
        g.respawn(w);
        assert!(!g.motion.mounted);
        assert_eq!(g.run.snowmobiles[id], Snowmobile::InTown);
    }
}

#[test]
fn towns_must_be_free_before_hiring_steering_and_reversing() {
    let mut g = fresh();
    g.run.cold_start = ColdStart::Complete;
    approach(&mut g, 1);
    g.update_interactions(world(), true);
    assert_eq!(g.signal, Signal::None);
    assert!(!g.hire_machine(world(), 1, Tier::Rook));
    assert_eq!(g.run.scrap, 30);
    g.run.free[1] = true;
    board(&mut g, 1, Tier::Rook);
    let yaw = g.run.yaw;
    advance(&mut g, Controls { movement: Vec2::X, ..Default::default() }, 29);
    assert!(wrap(g.run.yaw - yaw) > 0.92);
    let start = g.run.pos;
    let f = heading(g.run.yaw);
    advance(&mut g, Controls { movement: -Vec2::Y, ..Default::default() }, 26);
    assert!((g.run.pos - start).flat().dot(f) < -1.3);
    assert!(g.run.valid(world()));
    g.run.snowmobiles[2] = Snowmobile::Riding;
    assert!(!g.run.valid(world()));
}

#[test]
fn driving_to_a_dungeon_leaves_a_reusable_machine_at_the_door() {
    let w = world();
    let mut g = fresh();
    let loc = job(0).location;
    let dir = loc.right().perp();
    g.travel(w, loc.at(0., -9.), false);
    g.run.yaw = bearing(dir);
    g.run.cold_start = ColdStart::Complete;
    g.run.free[1] = true;
    g.run.snowmobiles[1] = Snowmobile::Riding;
    g.motion.mounted = true;
    advance(&mut g, Controls { movement: Vec2::Y, sprint: true, ..Default::default() }, 72);
    assert_eq!(w.dungeon_at(g.run.pos), Some(0));
    assert!(g.run.valid(w));
    assert!(!g.motion.mounted);
    let Snowmobile::Parked { pos, .. } = g.run.snowmobiles[1] else { panic!() };
    assert!(w.dungeon_at(pos).is_none());
    g = Game::new(w, g.run.clone());
    advance(&mut g, Controls { interact: true, ..Default::default() }, 1);
    assert!(!g.motion.mounted);
    for _ in 0..180 {
        if loc.local(g.run.pos.flat()).y < -3.8 {
            break;
        }
        advance(&mut g, Controls { movement: -Vec2::Y, ..Default::default() }, 1);
    }
    aim(&mut g, pos + Vec3::Y);
    advance(&mut g, Controls { interact: true, ..Default::default() }, 1);
    assert_eq!(g.run.driving(), Some(1));
    assert!(heading(g.run.yaw).dot(dir) < -0.999);
    advance(&mut g, Controls { movement: Vec2::Y, ..Default::default() }, 36);
    assert!(loc.local(g.run.pos.flat()).y < -9.);
    advance(&mut g, Controls { interact: true, ..Default::default() }, 1);
    g.travel(w, SITES[1].pos, false);
    assert_eq!(g.run.snowmobiles[1], Snowmobile::InTown);
}

#[test]
fn parked_machines_leave_the_aisle_clear_and_can_be_approached_on_foot() {
    let w = world();
    let mut g = fresh();
    for (id, bay) in w.motor_pools.iter().enumerate() {
        let side = heading(bay.yaw).perp();
        let p = bay.pos.flat();
        g.travel(w, p + side * 2.36, false);
        g.run.yaw = bearing(-side);
        for _ in 0..37 {
            g.movement(w, Controls { movement: Vec2::Y, ..Default::default() }, 1. / 60.);
        }
        assert!((0.91..1.04).contains(&g.run.pos.distance(bay.pos)));
        assert_eq!(g.interaction(w), Some(Interaction::Drive(id)));
    }
    for id in 0..LOCATIONS {
        let loc = job(id).location;
        if loc.underground() {
            assert!(w.clear(loc.at(-2.5, -4.1), 1.98), "{}", job(id).place);
        }
    }
}

fn restore(g: &Game) -> Game {
    let w = world();
    let run: Run = serde_json::from_slice(&serde_json::to_vec(&g.run).unwrap()).unwrap();
    assert!(run.valid(w));
    Game::new(w, run)
}

#[test]
fn cold_start_needs_both_visits_and_the_wreck_and_only_pays_once() {
    let w = world();
    let mut g = fresh();
    let rune = ColdStart::Available.target();
    let starter = ColdStart::Searching.target();
    assert_eq!(w.allies[w.machinist()].pos, rune);
    assert!(w.clear(starter, 1.));
    assert!(!w.clear(SITES[HOME].pos + COURIER_HULL, 0.42));
    g.run.scrap = 0;
    let use_rune = |g: &mut Game| {
        g.travel(w, rune + Vec2::Y * 2.1, false);
        aim(g, w.ground(rune) + Vec3::Y);
        g.update_interactions(w, true);
        assert_eq!(g.signal, Signal::Machinist);
        g.signal = Signal::None;
        assert!(g.speak_machinist(w));
    };
    for stage in [ColdStart::Available, ColdStart::Searching, ColdStart::Recovered] {
        approach(&mut g, 0);
        assert_eq!(g.run.cold_start, stage);
        g.update_interactions(w, true);
        assert_eq!(g.signal, Signal::None);
        assert_eq!(g.run.waypoint, Some(Waypoint::ColdStart));
        assert_eq!(g.run.target(), stage.target());
        assert!(!g.hire_machine(w, 0, Tier::Rook));
        assert!(!g.speak_machinist(w));
        assert_eq!(g.run.scrap, 0);
        assert_eq!(g.run.xp, 0);
        g = restore(&g);
        g.travel(w, starter + Vec2::Y * 2.2, false);
        aim(&mut g, w.ground(starter) + Vec3::Y);
        if stage == ColdStart::Searching {
            assert_eq!(g.interaction(w), Some(Interaction::Starter));
            g.update_interactions(w, true);
            assert_eq!(g.run.cold_start, ColdStart::Recovered);
            assert_eq!(g.run.target(), rune);
        } else {
            assert_ne!(g.interaction(w), Some(Interaction::Starter));
            use_rune(&mut g);
        }
    }
    assert_eq!(g.run.cold_start, ColdStart::Complete);
    assert!(!g.speak_machinist(w));
    assert_eq!((g.run.scrap, g.run.xp), (HIRE_PRICE, STARTER_XP));
    assert_eq!(g.run.target(), w.motor_pools[0].pos.flat());
    g = restore(&g);
    board(&mut g, 0, Tier::Rook);
    let plus = g.run.reprise(w);
    assert!(plus.cold_start.complete() && plus.driving().is_none());
    assert!(plus.snowmobiles.iter().all(|m| *m == Snowmobile::InTown));
}

#[test]
fn the_gate_and_price_apply_to_every_tier_and_replacement() {
    let w = world();
    for tier in TIERS {
        let spec = tier.specs();
        let mut g = fresh();
        g.run.xp = (spec.level - 1) * XP_PER_LEVEL;
        g.run.scrap = spec.price;
        approach(&mut g, 0);
        assert!(!g.hire_machine(w, 0, tier));
        g.run.cold_start = ColdStart::Complete;
        assert!(!g.hire_machine(w, 1, tier));
        if spec.level > 1 {
            g.run.xp -= 1;
            assert!(!g.hire_machine(w, 0, tier));
            assert_eq!(g.run.scrap, spec.price);
            g.run.xp += 1;
        }
        g.run.scrap -= 1;
        assert!(!g.hire_machine(w, 0, tier));
        assert_eq!(g.run.scrap, spec.price - 1);
        g.run.scrap += 1;
        assert!(g.hire_machine(w, 0, tier));
        assert_eq!(g.run.scrap, 0);
        assert_eq!(g.run.machine().unwrap().hp, spec.hull as f32);
        g.motion.shield = 0.;
        let hp = g.run.hp;
        g.damage(25., g.run.pos - Vec3::Z, "Ambush");
        assert!((g.run.hp - hp + 5. * g.run.damage_taken(g.run.armour.worn)).abs() < 0.01);
        assert_eq!(g.run.fleet[0].hp, spec.hull as f32 - 20.);
        g = restore(&g);
        g.update_interactions(w, true);
        g = restore(&g);
        assert!(!g.hire_machine(w, 0, tier));
        g.update_interactions(w, true);
        assert_eq!(g.run.machine().unwrap().hp, spec.hull as f32 - 20.);
        assert_eq!(g.run.scrap, 0);
        assert!(g.hit_machine(999.) > 0.);
        assert!(!g.motion.mounted && g.run.driving().is_none());
        assert_eq!(g.run.snowmobiles[0], Snowmobile::InTown);
        assert!(g.run.valid(w));
        approach(&mut g, 0);
        assert!(!g.hire_machine(w, 0, tier));
        g.run.scrap = spec.price;
        board(&mut g, 0, tier);
        assert_eq!(g.run.machine().unwrap().hp, spec.hull as f32);
    }
}

#[test]
fn only_armed_tiers_fire_and_overheat_without_using_the_hunters_ammo() {
    let w = world();
    let mut rounds = vec![];
    for tier in TIERS {
        let mut g = fresh();
        riding(&mut g, tier);
        let target = g.run.pos - Vec3::Z * 13.;
        g.actors = vec![Actor::new(Kind::Thrall, Group::Patrol, target, &mut g.rng)];
        g.scan(w);
        let dest = g.actors[0].center();
        aim(&mut g, dest);
        let before = (g.actors[0].hp, g.run.mag, g.run.spare);
        let trigger = Controls { fire: true, ..Default::default() };
        g.weapons(w, trigger, 0.01);
        let armed = tier.gun().is_some();
        assert_eq!(g.actors[0].hp < before.0, armed);
        assert_eq!(g.traces.len(), usize::from(armed));
        if armed {
            let mut muzzles = vec![];
            for _ in 0..500 {
                let count = g.traces.len();
                g.weapons(w, trigger, 0.01);
                if g.traces.len() > count {
                    muzzles.push(g.run.fleet[0].left);
                }
                if g.run.fleet[0].overheated {
                    break;
                }
            }
            assert!(g.run.fleet[0].overheated);
            assert_eq!(muzzles.windows(2).all(|s| s[0] != s[1]), tier == Tier::Reaver);
            rounds.push(muzzles.len());
            assert!(!g.actors[0].alive());
            assert!(g.run.xp > (tier.specs().level - 1) * XP_PER_LEVEL);
            g = restore(&g);
            for _ in 0..110 {
                g.weapons(w, trigger, 0.01);
            }
            assert!(g.traces.is_empty() && g.run.fleet[0].overheated);
            for _ in 0..180 {
                g.weapons(w, Controls::default(), 0.01);
            }
            assert!(!g.run.fleet[0].overheated);
            g.weapons(w, trigger, 0.01);
            assert_eq!(g.traces.len(), 1);
        }
        assert_eq!((g.run.mag, g.run.spare), (before.1, before.2));
    }
    assert_eq!(rounds.len(), 2);
    assert!(rounds[1] > rounds[0]);
}

#[test]
fn unlicensed_legacy_rides_return_without_moving_or_charging_the_hunter() {
    let w = world();
    let mut old = Run::stationed(w, Class::Engineer);
    old.xp = 3300;
    old.scrap = 71;
    old.snowmobiles[0] = Snowmobile::Riding;
    old.snowmobiles[1] = Snowmobile::Parked { pos: old.pos, yaw: 0. };
    old.waypoint = Some(Waypoint::Snowmobile(1, old.pos.flat()));
    let mut data = serde_json::to_value(&old).unwrap();
    for key in ["fleet", "cold_start"] {
        data.as_object_mut().unwrap().remove(key);
    }
    let run: Run = serde_json::from_value(data).unwrap();
    assert!(run.valid(w));
    let g = Game::new(w, run);
    assert!(g.run.valid(w));
    assert_eq!((g.run.class(), g.run.xp, g.run.pos, g.run.scrap), (Class::Engineer, 3300, old.pos, 71));
    assert_eq!(g.run.waypoint, Some(Waypoint::ColdStart));
    assert!(!g.motion.mounted && !g.run.cold_start.complete());
    assert_eq!(g.run.snowmobiles, [Snowmobile::InTown; TOWNS + 1]);
}

#[test]
fn reject_bad_hull_heat_and_tier_in_saved_vehicles() {
    let mut g = fresh();
    riding(&mut g, Tier::Harrier);
    let valid = g.run.fleet[0];
    for bad in [
        Machine { hp: 0., ..valid },
        Machine { hp: f32::NAN, ..valid },
        Machine { hp: 1000., ..valid },
        Machine { heat: -1., ..valid },
        Machine { heat: 1.1, ..valid },
        Machine { delay: 99., ..valid },
        Machine { overheated: true, ..valid },
        Machine::new(Tier::Reaver),
    ] {
        g.run.fleet[0] = bad;
        assert!(!g.run.valid(world()), "{bad:?}");
    }
}
