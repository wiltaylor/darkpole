use super::*;

#[test]
fn kits_are_paid_for_once_and_carried_into_new_game_plus() {
    let w = world();
    let mut run = Run::outfitted(w, Class::Soldier);
    run.scrap = 10_000;
    run.hides = 100;
    assert!(run.fit(6, Kit::Hush).is_err());
    assert!(run.fit(0, Kit::Kindling).is_err());
    assert_eq!((run.scrap, run.hides), (10_000, 100));
    for i in 0..WEAPON_COUNT {
        run.acquire(i, 1);
    }
    for (id, weapon) in WEAPONS.iter().enumerate() {
        for kit in Kit::options(weapon.style) {
            let (cost, hides) = kit.cost();
            let before = (run.scrap, run.hides);
            run.fit(id, kit).unwrap();
            run.fit(id, Kit::Standard).unwrap();
            run.fit(id, kit).unwrap();
            assert_eq!((run.scrap, run.hides), (before.0 - cost, before.1 - hides));
            assert!(run.valid(w));
        }
    }
    let json = serde_json::to_string(&run).unwrap();
    let loaded = serde_json::from_str::<Run>(&json).unwrap();
    let mut veteran = loaded.reprise(w);
    assert!(loaded.valid(w) && veteran.valid(w));
    for (id, weapon) in WEAPONS.iter().enumerate() {
        assert_eq!(veteran.fittings[id].installed, Kit::Ratchet);
        for kit in Kit::options(weapon.style) {
            veteran.fit(id, kit).unwrap();
        }
    }
    assert_eq!(veteran.scrap, Run::fresh(w).scrap);
    veteran.fittings[0].installed = Kit::Kindling;
    assert!(!veteran.valid(w));
    let mut old = serde_json::to_value(&run).unwrap();
    old.as_object_mut().unwrap().remove("fittings");
    let legacy: Run = serde_json::from_value(old).unwrap();
    assert!(legacy.valid(w) && legacy.gun().kit == Kit::Standard);
}

#[test]
fn real_shots_use_the_selected_kit() {
    let w = world();
    let mut g = fresh();
    g.run.scrap = 1000;
    g.run.hides = 10;
    let mut actor = Actor::new(Kind::Brute, Group::Patrol, g.run.pos - Vec3::Z * 12., &mut g.rng);
    actor.yaw = PI;
    g.actors = vec![actor];
    g.scan(w);
    let fire = |g: &mut Game| {
        g.hands = Hands { ads: 1., ..Default::default() };
        g.weapons(w, Controls { aim: true, shot: true, ..Default::default() }, 0.01);
    };
    g.run.pitch = 1.;
    g.run.fit(0, Kit::Hush).unwrap();
    fire(&mut g);
    assert!(!g.actors[0].aware() && g.hands.flash == 0.);
    let suppressed = g.run.damage(0);
    g.run.fit(0, Kit::Standard).unwrap();
    assert!(g.run.damage(0) > suppressed);
    fire(&mut g);
    assert!(g.actors[0].aware() && g.hands.flash > 0.);
    let recoil = g.hands.recoil;
    let cycle = g.hands.cooldown;
    let reload = g.run.load_time();
    let basic = g.run.gun();
    g.run.fit(0, Kit::Lens).unwrap();
    let scoped = g.run.gun();
    assert!(scoped.scoped() && scoped.zoom > basic.zoom * 1.6 && scoped.cone(1.) < basic.cone(1.) * 0.51);
    g.run.fit(0, Kit::Brace).unwrap();
    fire(&mut g);
    assert!(g.hands.recoil < recoil * 0.46 && g.run.gun().cone(0.) < basic.cone(0.) * 0.56);
    g.run.fit(0, Kit::Ratchet).unwrap();
    fire(&mut g);
    assert!(g.hands.cooldown < cycle * 0.81 && g.run.load_time() < reload * 0.76 && g.hands.recoil > recoil);
    g.run.selected = 1;
    g.run.fit(1, Kit::Kindling).unwrap();
    let p = g.actors[0].center();
    g.hands = Hands::default();
    aim(&mut g, p);
    fire(&mut g);
    assert!(g.actors[0].burn > 1.99 && g.actors[0].hp > 0.);
    g.run.acquire(9, 1);
    assert!(g.run.equip(9, 1));
    g.run.fit(9, Kit::Shrapnel).unwrap();
    fire(&mut g);
    assert!(g.projectiles.iter().any(|p| p.kind == Missile::Shell && p.radius > 11.5));
}
