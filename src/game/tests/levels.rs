use super::*;
use Class::*;

fn close(a: f32, b: f32) {
    assert!((a - b).abs() < 0.002, "{a} != {b}");
}

#[test]
fn every_gun_and_coat_tracks_the_wearer_between_workshop_ranks() {
    let mut g = fresh();
    g.run.hp = 55.;
    g.xp(XP_PER_LEVEL - 1);
    assert_eq!((g.run.level(), g.run.points(), g.run.progress()), (1, 0, 259. / 260.));
    assert_eq!(g.run.hp, 55.);
    g.xp(1);
    assert_eq!((g.run.level(), g.run.points(), g.run.progress()), (2, 1, 0.));
    close(g.run.hp, 57.);
    assert!(g.save_due && g.gain.levels == 1 && g.gain.amount == 260);
    for class in CLASSES {
        for level in [1, 2, 4, 11, 25, 39, 40, 59, 96] {
            g.run = Run::stationed(world(), class);
            g.run.xp = (level - 1) * XP_PER_LEVEL;
            let mut next = g.run.clone();
            next.xp += XP_PER_LEVEL;
            for (id, w) in WEAPONS.iter().enumerate() {
                for rank in 1..=3 {
                    g.run.acquire(id, 1);
                    next.acquire(id, 1);
                    g.run.ranks[id] = rank;
                    next.ranks[id] = rank;
                    for kit in Kit::options(w.style) {
                        let base = g.run.fitted(id, kit);
                        let upgraded = next.fitted(id, kit);
                        assert!(upgraded.damage > base.damage);
                        assert_eq!((base.price, base.mag), (upgraded.price, upgraded.mag));
                    }
                }
            }
            for suit in SUITS {
                let a = g.run.armour_stats(suit);
                let b = next.armour_stats(suit);
                assert!(b.reduction > a.reduction && b.health > a.health);
                if level < 41 {
                    close(b.health - a.health, 2.);
                }
                assert!(next.damage_taken(suit) < g.run.damage_taken(suit));
                assert_eq!(b.price, suit.stats().price);
            }
        }
    }
    g.run.hp = 0.;
    g.xp(580);
    assert_eq!(g.run.hp, 0.);
    g.run.xp = u32::MAX / 2 - 8;
    g.xp(99);
    g.run.skills.fill(true);
    assert!(g.run.valid(world()) && g.run.damage_taken(Armour::Bastion) > 0.26);
    assert!(g.run.max_hp() <= 296.);
}

fn range(class: Class, kind: Kind) -> Game {
    let mut g = Game::new(world(), Run::outfitted(world(), class));
    g.motion.shield = 0.;
    let mut actor = Actor::new(kind, Group::Patrol, g.run.pos - Vec3::Z * 12., &mut g.rng);
    actor.yaw = PI;
    g.actors = vec![actor];
    g.scan(world());
    let p = g.actors[0].center();
    aim(&mut g, p);
    g
}
fn fire(g: &mut Game) {
    g.hands = Hands { ads: 1., ..Default::default() };
    g.weapons(world(), Controls { aim: true, shot: true, ..Default::default() }, 0.01);
}

#[test]
fn soldier_reload_only_uses_reserves_and_buffs_end() {
    let mut g = range(Soldier, Kind::Brute);
    g.run.mag[0] = 3;
    g.run.spare[0] = 7;
    g.hands.reload = 0.71;
    let cycle = g.run.gun().delay;
    g.class_turn(world(), true, 0.01);
    assert_eq!((g.run.mag[0], g.run.spare[0], g.hands.reload), (10, 0, 0.));
    close(g.run.gun().delay, cycle * 0.8);
    g.damage(10., Vec3::ZERO, "range");
    close(g.run.hp, 94.);
    g.run.mag[0] = 1;
    g.class_turn(world(), true, 10.1);
    assert!(!g.run.powered(Soldier));
    assert_eq!(g.run.mag[0], 1);
    close(g.run.gun().delay, cycle);
    g.damage(10., Vec3::ZERO, "range");
    close(g.run.hp, 84.);
    g.xp(11 * XP_PER_LEVEL);
    let hp = g.run.hp;
    g.hit_actor(world(), 0, 500., false, g.actors[0].center());
    close(g.run.hp, hp + 6.);
}

#[test]
fn marksman_shares_vigil_ammo_bypasses_shields_and_returns_headshots() {
    let mut g = range(Marksman, Kind::Rimeguard);
    assert!(!g.run.gun().automatic() && g.run.gun().scoped());
    assert_eq!(g.run.gun().range(), SIGHT_RANGE);
    assert_eq!(g.run.ranks[6], 0);
    let hp = g.actors[0].hp;
    fire(&mut g);
    assert!(g.actors[0].hp > hp - 26. && g.deflected > 0.);
    g.actors[0].tagged = 0.;
    g.class_turn(world(), true, 0.1);
    assert!(g.actors[0].tagged > 8.);
    let center = g.actors[0].center();
    aim(&mut g, center);
    fire(&mut g);
    assert!(!g.actors[0].alive());
    let mut g = range(Marksman, Kind::Brute);
    g.xp(11 * XP_PER_LEVEL);
    let q = g.actors[0].head();
    aim(&mut g, q);
    let count = g.run.mag[0];
    fire(&mut g);
    assert!(g.headshot && g.fatal);
    assert_eq!(g.run.mag[0], count);
    assert_eq!(g.run.stats.headshots, 1);
}

#[test]
fn engineer_scales_ordnance_and_places_one_sentry_with_real_cover_and_xp() {
    let w = world();
    let mut g = range(Engineer, Kind::Thrall);
    close(g.grenade(w).damage, 223. * 1.3);
    close(g.run.issued(9).damage, WEAPONS[9].damage * 1.3);
    let r = g.grenade(w).radius;
    assert_eq!(g.run.ranks[9], 0);
    g.xp(4 * XP_PER_LEVEL);
    close(g.grenade(w).radius, r * 1.2);
    g.class_turn(w, true, 0.01);
    let gun = g.run.power.gun.unwrap();
    assert!(w.clear(gun.pos.flat(), 0.55));
    let open = g.actors[0].pos;
    let hidden = (0..24)
        .map(|i| w.ground(gun.pos.flat() + heading(i as f32 * 0.31) * 32.))
        .find(|q| !w.visible(gun.pos + Vec3::Y * 1.14, *q + Vec3::Y * 0.9617))
        .unwrap();
    g.actors[0].pos = hidden;
    g.class_turn(w, true, 0.6);
    close(g.actors[0].hp, g.actors[0].max_hp());
    assert_eq!(g.run.power.gun.unwrap().pos, gun.pos);
    g.actors[0].pos = open;
    g.class_turn(w, false, 0.2);
    assert!(g.actors[0].hp < g.actors[0].max_hp());
    let xp = g.run.xp;
    for _ in 0..6 {
        g.class_turn(w, false, 0.5);
    }
    assert!(!g.actors[0].alive() && g.run.xp > xp);
    assert!(g.run.valid(w));
    g.class_turn(w, true, 14.);
    assert!(g.run.power.gun.is_none() && g.run.power.cooldown > 0.);
    assert!(g.run.squad.is_none() && g.run.beacon_cooldown == 0.);
    g.class_turn(w, true, 34.);
    assert!(g.run.power.gun.is_some());
}

#[test]
fn a_discipline_is_preserved_on_restore_travel_and_new_game_plus() {
    let w = world();
    let mut g = Game::new(w, Run::stationed(w, Engineer));
    let ranks = g.run.ranks;
    g.run.hp = 47.;
    g.run.mag[PISTOL] = 8;
    g.class_turn(w, true, 0.02);
    assert!(g.run.valid(w));
    let restored: Run = serde_json::from_slice(&serde_json::to_vec(&g.run).unwrap()).unwrap();
    assert!(restored.valid(w));
    let mut broken = restored.clone();
    broken.power.gun.as_mut().unwrap().pos.y += 10.;
    assert!(!broken.valid(w));
    broken.power.gun = None;
    assert!(!broken.valid(w));
    let mut tampered = serde_json::to_value(&restored).unwrap();
    tampered["class"] = serde_json::json!(Marksman);
    broken = serde_json::from_value(tampered).unwrap();
    assert!(!broken.valid(w));
    let mut g = Game::new(w, restored);
    assert!(g.run.power.gun.is_some() && g.run.powered(Engineer));
    let cooldown = g.run.power.cooldown;
    assert_eq!(g.run.class(), Engineer);
    assert_eq!(g.run.mag[PISTOL], 8);
    assert_eq!(g.run.hp, 47.);
    assert_eq!(g.run.ranks, ranks);
    assert_eq!(g.run.reprise(w).class(), Engineer);
    assert_eq!(g.run.reprise(w).power.cooldown, 0.);
    g.travel(w, SITES[1].pos, false);
    assert_eq!(g.run.class(), Engineer);
    assert_eq!(g.run.power.cooldown, cooldown);
    let mut old = serde_json::to_value(&g.run).unwrap();
    old.as_object_mut().unwrap().remove("class");
    old.as_object_mut().unwrap().remove("power");
    old["stats"].as_object_mut().unwrap().remove("revenants");
    let legacy: Run = serde_json::from_value(old).unwrap();
    assert!(legacy.valid(w) && legacy.class() == Soldier);
    assert_eq!(legacy.xp, g.run.xp);
    assert_eq!(legacy.stats.revenants, [0; BIOMES.len()]);
    assert_eq!(legacy.mag, g.run.mag);
}

#[test]
fn routing_avoids_red_towns_until_the_hunter_chooses_one() {
    let w = world();
    let mut run = Run::fresh(w);
    run.pos = w.ground(SITES[1].pos);
    run.free[1] = true;
    run.xp = XP_PER_LEVEL * 2;
    let high = Biome::Glassfall.seat();
    assert!(run.open(high));
    assert_eq!(run.objective(), Biome::Bloodthorn.seat());
    run.waypoint = Some(Waypoint::Site(high));
    assert_eq!(run.target(), SITES[high].pos);
    run.waypoint = None;
    run.pos = w.ground(SITES[high].pos);
    assert_eq!(run.objective(), high);
    run.pos = w.ground(SITES[1].pos);
    run.xp = XP_PER_LEVEL * 8;
    assert_eq!(run.objective(), high);
}
