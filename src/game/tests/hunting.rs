use super::*;

fn clearing() -> (Game, Vec2, Vec2) {
    let w = world();
    let mut g = fresh();
    let bell = w.points[point_id(PointKind::Seal(1))];
    let f = heading(bell.yaw);
    let p = bell.pos.flat() - f * 16.;
    g.travel(w, p - f * 41., false);
    g.actors.clear();
    g.scan(w);
    (g, p, f)
}
fn add(g: &mut Game, kind: Kind, p: Vec2, group: Group, yaw: f32) {
    let w = world();
    assert!(w.clear(p, kind.radius()));
    let mut a = Actor::new(kind, group, w.ground(p), &mut g.rng);
    a.yaw = yaw;
    a.waypoint = p;
    a.dwell = 10.;
    g.actors.push(a);
    g.scan(w);
}
#[test]
fn wolves_and_bears_maul_a_guard_without_betraying_the_hunter() {
    let w = world();
    for kind in [Kind::Wolf, Kind::Bear] {
        let (mut g, p, f) = clearing();
        add(&mut g, kind, p - f * 11., Group::Wildlife, bearing(f));
        add(&mut g, Kind::Thrall, p + f * 1.19, Group::Guard(1), bearing(f));
        g.place_bait(w, w.ground(p));
        assert!(g.baits.front().unwrap().taken);
        advance(&mut g, Controls { crouch: true, ..Default::default() }, 240);
        assert_eq!(g.run.stats.slain, 1);
        assert_eq!(g.run.stats.stealth, 0);
        assert!(!g.alive(1));
        assert!(g.run.dead.contains(&1));
        assert!(!g.run.free[1]);
        assert!(g.alive(0));
        assert!(g.spoor.iter().any(|s| s.species == kind));
        if kind == Kind::Wolf {
            assert!(g.actors[0].hp < kind.hp(), "The guard must have a chance to fight back");
        }
        assert_eq!(g.run.hp, 100.);
        assert!(!g.danger());
        assert!(g.alarm_town.is_none());
        assert_eq!(g.alarm[1], 0.);
    }
}
#[test]
fn scent_distracts_a_hound_but_cannot_recruit_it() {
    let w = world();
    let (mut g, p, f) = clearing();
    add(&mut g, Kind::Hound, p - f * 10., Group::Guard(1), bearing(f));
    add(&mut g, Kind::Musketeer, p + f * 3., Group::Guard(1), bearing(f));
    g.place_bait(w, w.ground(p));
    advance(&mut g, Controls { crouch: true, ..Default::default() }, 220);
    assert!(g.actors[0].pos.flat().distance(p) < 1.55);
    assert_eq!(g.actors[1].hp, Kind::Musketeer.hp());
    assert!(g.alarm_town.is_none());
    let head = g.actors[0].head();
    g.hit_actor(w, 0, 12., false, head);
    assert!(g.actors[0].hunt.is_none());
    assert!(g.actors[0].aware());
}
#[test]
fn throwing_meat_and_recovering_unused_bait_are_consistent() {
    let w = world();
    let (mut g, p, f) = clearing();
    g.run.pos = w.ground(p);
    g.run.yaw = bearing(f);
    g.run.pitch = -0.92;
    g.scan(w);
    advance(&mut g, Controls { bait: true, hold_bait: true, ..Default::default() }, 31);
    assert_eq!(g.hands.throw, PIN);
    assert_eq!(g.hands.object, Throwable::Bait);
    assert_eq!(g.run.meat, 1);
    advance(&mut g, Controls::default(), 58);
    assert_eq!(g.run.meat, 0);
    assert_eq!(g.run.grenades, 3);
    assert_eq!(g.baits.len(), 1);
    assert!(!g.baits[0].taken);
    let target = g.baits[0].pos;
    assert!(target.distance(g.run.pos) < 3.5);
    aim(&mut g, target + Vec3::Y * 0.39);
    assert_eq!(g.interaction(w), Some(Interaction::Meat(0)));
    g.update_interactions(w, true);
    assert!(g.baits.is_empty());
    assert_eq!(g.run.meat, 1);
}
#[test]
fn wounded_game_leaves_a_temporary_trail() {
    let (mut g, p, f) = clearing();
    add(&mut g, Kind::Stag, p, Group::Wildlife, bearing(f));
    let center = g.actors[0].center();
    g.hit_actor(world(), 0, 12., false, center);
    advance(&mut g, Controls::default(), 84);
    assert!(g.spoor.iter().any(|s| s.species == Kind::Stag && s.blood));
    g.actors[0].enabled = false;
    g.run.seconds += 57.;
    advance(&mut g, Controls::default(), 1);
    assert!(g.spoor.is_empty());
}
