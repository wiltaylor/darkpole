use super::*;

#[test]
fn rescue_and_reload_at_each_prison() {
    let w = world();
    let mut g = fresh();
    advance(&mut g, Controls { command_scout: true, ..Default::default() }, 1);
    assert!(matches!(g.run.waypoint,Some(Waypoint::Rescue(_,p)) if p.distance(g.run.pos.flat())<950.));
    for (n, id) in w.prisons.iter().copied().enumerate() {
        let pt = w.points[id];
        assert_eq!(pt.kind, PointKind::Prisoner(n));
        assert_eq!(region(pt.pos.flat()), n / 3);
        assert!(w.clear(pt.pos.flat(), 0.5));
        let q = pt.pos.flat() + heading(pt.yaw) * 2.49;
        assert!(w.clear(q, 0.45));
        g.travel(w, q, true);
        aim(&mut g, pt.pos + Vec3::Y * 1.36);
        // Guards can be stationed right in front of the captive. Remove
        // them with standard silent takedowns before cutting the bonds.
        for _ in 0..6 {
            if !matches!(g.interaction(w), Some(Interaction::Takedown(_) | Interaction::Loot(_))) {
                break;
            }
            advance(&mut g, Controls { interact: true, ..Default::default() }, 1);
        }
        assert_eq!(g.interaction(w), Some(Interaction::Point(id)), "{} is blocked", SCOUTS[n]);
        advance(&mut g, Controls { interact: true, ..Default::default() }, 1);
        assert!(g.run.used.contains(&id));
        assert!(g.run.valid(w));
        assert_eq!(g.run.rescued(w), n + 1);
        assert_eq!(g.run.scout, Some(n));
        assert!(g.run.scout_active);
        g = Game::new(w, g.run.clone());
        assert_eq!(g.scout.as_ref().unwrap().name, SCOUTS[n]);
        assert_ne!(g.interaction(w), Some(Interaction::Point(id)));
    }
}

fn with_scout() -> Game {
    let w = world();
    let mut g = fresh();
    g.rescue(w, w.prisons[0], 0);
    g.actors.clear();
    g.active.clear();
    g.travel(w, SITES[HOME].pos - Vec2::Y * 110., true);
    g.scout.as_mut().unwrap().pos = w.ground(g.run.pos.flat() - Vec2::Y * 3.);
    g
}
#[test]
fn ranger_respects_stealth_and_provides_cover() {
    let mut g = with_scout();
    let w = world();
    let mut brute =
        Actor::new(Kind::Brute, Group::Patrol, w.ground(g.run.pos.flat() - Vec2::Y * 15.), &mut g.rng);
    brute.yaw = 0.;
    g.actors.push(brute);
    g.scan(w);
    for _ in 0..120 {
        g.scout_turn(w, false, 1. / 60.);
    }
    assert_eq!(g.actors[0].hp, Kind::Brute.hp());
    g.actors[0].wake(g.run.pos.flat());
    g.motion.crouch = 1.;
    for _ in 0..120 {
        g.scout_turn(w, false, 1. / 60.);
    }
    assert_eq!(g.actors[0].hp, Kind::Brute.hp(), "must hold fire while crouching");
    g.motion.crouch = 0.;
    g.scout_turn(w, false, 1. / 60.);
    assert_eq!(g.actors[0].hp, Kind::Brute.hp() - 26.);
    assert!(g.scout.as_ref().unwrap().aiming);
    assert_eq!(g.hit, 0.);
}
#[test]
fn scout_takes_enemy_fire_and_can_be_revived() {
    let mut g = with_scout();
    let w = world();
    let p = g.run.pos.flat();
    let mut elf = Actor::new(Kind::Musketeer, Group::Patrol, w.ground(p - Vec2::Y * 14.), &mut g.rng);
    elf.wake(p);
    elf.cooldown = 0.;
    elf.sense = 0.;
    g.actors.push(elf);
    g.scan(w);
    advance(&mut g, Controls { crouch: true, ..Default::default() }, 63);
    let a = g.scout.as_ref().unwrap();
    assert_eq!(g.actors[0].ally_target, Some(AllyTarget::Scout));
    assert!(a.hp < g.run.scout_health(w));
    g.hurt_scout(200.);
    assert!(g.scout.as_ref().unwrap().down());
    let pos = g.scout.as_ref().unwrap().eye();
    aim(&mut g, pos);
    assert_eq!(g.interaction(w), Some(Interaction::Revive));
    let kits = g.run.kits;
    advance(&mut g, Controls { interact: true, ..Default::default() }, 1);
    assert_eq!(g.run.kits, kits - 1);
    assert_eq!(g.scout.as_ref().unwrap().hp, g.run.scout_health(w));
    g.actors[0].enabled = false;
    g.hurt_scout(200.);
    advance(&mut g, Controls::default(), 920);
    assert!(g.scout.as_ref().unwrap().targetable());
}
#[test]
fn scout_regroups_after_transport_and_dismissal() {
    let mut g = with_scout();
    let w = world();
    riding(&mut g, Tier::Rook);
    advance(&mut g, Controls { movement: Vec2::Y, sprint: true, ..Default::default() }, 135);
    assert!(!g.scout.as_ref().unwrap().visible());
    // The scout takes its first step after the interaction dismounts the rider.
    advance(&mut g, Controls { interact: true, ..Default::default() }, 2);
    let ally = g.scout.as_ref().unwrap();
    assert!(ally.targetable());
    assert!(ally.pos.distance(g.run.pos) < 8.);
    let toggle = Controls { command_scout: true, ..Default::default() };
    advance(&mut g, toggle, 1);
    assert!(g.scout.is_none());
    assert!(!g.run.scout_active);
    g = Game::new(w, g.run);
    assert!(g.scout.is_none());
    advance(&mut g, toggle, 1);
    assert!(g.scout.is_some());
    assert!(g.run.scout_active);
}
