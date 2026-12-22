use super::*;

#[test]
fn a_free_stone_draws_one_sentry_without_giving_away_the_player() {
    let mut g = fresh();
    let w = world();
    g.run.meat = 0;
    g.run.grenades = 0;
    g.actors.clear();
    let mut man = Actor::new(Kind::Thrall, Group::Patrol, g.run.pos - Vec3::Z * 9., &mut g.rng);
    man.yaw = 0.;
    g.actors.push(man);
    for (kind, distance) in [(Kind::Musketeer, 5.), (Kind::Huntsman, 20.), (Kind::Hare, 20.)] {
        let p = g.run.pos - Vec3::Z * distance;
        g.actors.push(Actor::new(kind, Group::Patrol, p, &mut g.rng));
    }
    g.scan(w);
    g.run.pitch = 0.;
    advance(&mut g, Controls { stone: true, hold_stone: true, ..Default::default() }, 55);
    assert!(g.projectiles.is_empty());
    assert_eq!(g.hands.throw, PIN);
    assert_eq!(g.throwable(w).kind, Missile::Stone);
    advance(&mut g, Controls::default(), 90);
    assert!(g.projectiles.is_empty());
    let mut which = g.actors.iter().filter(|a| a.investigate > 0.);
    let guard = which.next().expect("sentry heard impact");
    assert_eq!(guard.kind, Kind::Thrall);
    assert!(which.next().is_none());
    let dest = guard.waypoint;
    let first = guard.pos.flat().distance(dest);
    assert!(dest.distance(g.run.pos.flat()) > 16.);
    advance(&mut g, Controls::default(), 145);
    let guard = &g.actors[0];
    assert!(!guard.aware() && guard.pos.flat().distance(dest) < first - 3.);
    assert!(guard.tagged > 4.);
    assert_eq!(g.run.hp, 100.);
    assert_eq!((g.run.meat, g.run.grenades), (0, 0));
    advance(&mut g, Controls::default(), 620);
    assert!(g.actors.iter().all(|a| a.investigate == 0.));
}

#[test]
fn stones_cannot_cancel_combat_or_a_warden_attack() {
    let w = world();
    let mut g = fresh();
    g.actors.clear();
    let p = g.run.pos - Vec3::Z * 8.;
    for k in [Kind::Huntsman, Kind::Musketeer, Kind::Bear] {
        g.actors.push(Actor::new(k, Group::Patrol, p, &mut g.rng));
    }
    g.scan(w);
    g.actors[0].windup = 0.6;
    g.actors[1].wake(g.run.pos.flat());
    g.distract(w, p + Vec3::X);
    assert_eq!(g.actors[0].windup, 0.6);
    assert!(g.actors[1].aware());
    assert!(g.actors.iter().all(|a| a.investigate == 0.));
}

#[test]
fn a_town_awards_one_bounty_at_the_worst_alert_ever_reached() {
    let w = world();
    for risk in [Resistance::Unaware, Resistance::Alerted, Resistance::Reinforced] {
        let mut g = fresh();
        let site = 1;
        if risk != Resistance::Unaware {
            let (_, horn) = w.alarm(site).unwrap();
            g.travel(w, horn.pos.flat() + Vec2::Y * 1.71, false);
            g.noise(g.run.pos.flat(), 90.);
            g.motion.shield = 20.;
            advance(&mut g, Controls::default(), if risk == Resistance::Alerted { 60 } else { 455 });
            g.respawn(w);
        }
        let serialized = serde_json::to_vec(&g.run).unwrap();
        let mut g = Game::new(w, serde_json::from_slice(&serialized).unwrap());
        assert_eq!(g.run.resistance[site], risk);
        let (scrap, xp) = risk.bounty();
        let expected = (g.run.scrap + 90 + scrap, g.run.xp + 170 + xp);
        g.liberate(site);
        g.liberate(site);
        assert!(g.run.free[site]);
        assert_eq!((g.run.scrap, g.run.xp), expected);
        assert!(g.run.valid(w));
    }
}
