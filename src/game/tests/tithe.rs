use super::*;

fn restore(run: &Run) -> Game {
    let w = world();
    assert!(run.valid(w));
    let json = serde_json::to_vec(run).unwrap();
    let checkpoint: Run = serde_json::from_slice(&json).unwrap();
    assert!(checkpoint.valid(w));
    Game::new(w, checkpoint)
}
fn escort(g: &Game, r: usize) -> Vec<usize> {
    g.actors
        .iter()
        .enumerate()
        .filter_map(|(id, a)| (a.alive() && matches!(a.group,Group::Escort(k,_) if r==k)).then_some(id))
        .collect()
}

#[test]
fn a_moving_target_and_its_escort_survive_checkpoints() {
    let w = world();
    let mut g = fresh();
    for (r, &specialist) in SPECIALISTS.iter().enumerate() {
        let road = &w.tithe_roads[r];
        let haul = g.run.tithes[r];
        let f = road.forward(haul.distance(road, g.run.seconds));
        g.travel(w, haul.pos.flat() + f.perp() * 3.11, false);
        g.run.waypoint = Some(Waypoint::Tithe(r));
        let p = g.run.target();
        advance(&mut g, Controls::default(), 18);
        assert!((2.8..3.23).contains(&p.distance(g.run.target())));
        // Two rounds strike the actual light while in motion.
        let damage = g.run.gun().damage;
        for _ in 0..2 {
            let mark = g.run.tithes[r].light();
            aim(&mut g, mark);
            g.hands.ads = 1.;
            g.weapons(w, Controls { shot: true, aim: true, ..Default::default() }, 1. / 60.);
            advance(&mut g, Controls::default(), 9);
        }
        assert!((g.run.tithes[r].damage - damage * 6.).abs() < 0.01);
        let before = g.run.target();
        g = restore(&g.run);
        assert!(before.distance(g.run.target()) < 0.01);
        let mark = g.run.tithes[r].light();
        aim(&mut g, mark);
        g.hands.ads = 1.;
        g.weapons(w, Controls { shot: true, aim: true, ..Default::default() }, 1. / 60.);
        assert!(!g.run.tithes[r].moving());
        let stop = g.run.target();
        advance(&mut g, Controls::default(), 10);
        assert_eq!(g.run.target(), stop);
        let ids = escort(&g, r);
        assert_eq!(ids.len(), 3);
        assert_eq!(g.actors[ids[0]].kind, specialist);
        for left in (0..3).rev() {
            g.take_flame(r);
            assert!(!g.run.tithes[r].recovered);
            let id = escort(&g, r)[0];
            g.hit_actor(w, id, 1000., false, g.actors[id].center());
            g = restore(&g.run);
            assert_eq!(escort(&g, r).len(), left);
            assert_eq!(g.run.tithes[r].remaining(), left as u32);
            assert_eq!(g.run.target(), stop);
        }
        g.travel(w, stop - f.perp() * 2.34, false);
        aim(&mut g, stop.at(w.height(stop) + 1.2));
        assert_eq!(g.interaction(w), Some(Interaction::Tithe(r)));
        let scrap = g.run.scrap;
        g.update_interactions(w, true);
        g.take_flame(r);
        assert!(g.run.waypoint.is_none());
        assert_eq!(g.run.flames(), r + 1);
        assert_eq!(g.run.max_hp() - g.run.growth().health, 105. + 5. * r as f32);
        assert_eq!(g.run.scrap, scrap + 105);
        g = restore(&g.run);
        assert!(g.run.tithes[r].recovered);
        assert!(escort(&g, r).is_empty());
    }
}
#[test]
fn boosted_iron_sled_and_rocket_can_each_break_the_carriage() {
    let w = world();
    for rocket in [false, true] {
        let mut g = fresh();
        let haul = g.run.tithes[0];
        let f = w.tithe_roads[0].forward(haul.distance(&w.tithe_roads[0], g.run.seconds));
        g.travel(w, haul.pos.flat() - f * 6.3, false);
        let mut input = Controls::default();
        if rocket {
            g.run.acquire(9, 1);
            assert!(g.run.equip(9, 0));
            aim(&mut g, haul.pos + Vec3::Y * 1.24);
            input.shot = true;
        } else {
            g.motion.velocity = f.at(0.) * 51.;
            g.run.yaw = bearing(f);
            riding(&mut g, Tier::Reaver);
            input.movement = Vec2::Y;
            input.sprint = true;
        }
        advance(&mut g, input, 22);
        assert!(!g.run.tithes[0].moving(), "Rocket = {rocket}");
        assert_eq!(escort(&g, 0).len(), 3);
    }
}
#[test]
fn all_flames_remain_obtainable_after_the_king_falls() {
    let w = world();
    let mut g = fresh();
    g.run.free.fill(true);
    g = restore(&g.run);
    for r in 0..4 {
        assert!(!g.run.tithes[r].moving());
        assert_eq!(g.run.tithes[r].remaining(), 0);
        assert!(escort(&g, r).is_empty());
        g.take_flame(r);
    }
    assert_eq!(g.run.flames(), 4);
    assert!(g.run.valid(w));
}
