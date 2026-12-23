use super::*;

fn board(g: &mut Game, id: usize) {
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
    advance(g, Controls { interact: true, ..Default::default() }, 1);
    assert!(g.motion.mounted);
    assert_eq!(g.run.driving(), Some(id));
    assert!(g.run.pos.distance(m.pos) < 0.001);
    assert_eq!(g.run.parked_machines(w).count(), TOWNS);
}

#[test]
fn drive_from_every_plaza_out_the_gate_then_park_and_remount() {
    let w = world();
    let mut g = fresh();
    assert_eq!(w.motor_pools.len(), TOWNS + 1);
    for (id, &m) in w.motor_pools.iter().enumerate() {
        g.run.free[m.site] = true;
        board(&mut g, id);
        let riding = serde_json::to_string(&g.run).unwrap();
        g = Game::new(w, serde_json::from_str(&riding).unwrap());
        assert!(g.motion.mounted && g.run.valid(w));
        let dist = if id == 0 { 54. } else { 45. };
        for _ in 0..99 {
            advance(&mut g, Controls { movement: Vec2::Y, sprint: true, ..Default::default() }, 1);
            if g.run.pos.distance(m.pos) > dist {
                break;
            }
        }
        assert!(
            g.speed() > 45. && g.run.pos.distance(m.pos) > dist,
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
        advance(&mut g, Controls { mount: true, ..Default::default() }, 1);
        assert_eq!(g.run.driving(), Some(id));
        g.respawn(w);
        assert!(!g.motion.mounted);
        assert_eq!(g.run.snowmobiles[id], Snowmobile::InTown);
    }
}

#[test]
fn commandeer_a_snowmobile_steer_brake_and_reverse() {
    let mut g = fresh();
    board(&mut g, 1);
    assert!(!g.run.free[1]);
    let yaw = g.run.yaw;
    advance(&mut g, Controls { movement: Vec2::X, ..Default::default() }, 29);
    assert!(wrap(g.run.yaw - yaw) > 0.92);
    let start = g.run.pos;
    let f = heading(g.run.yaw);
    advance(&mut g, Controls { movement: -Vec2::Y, ..Default::default() }, 19);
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
    g.run.snowmobiles[1] = Snowmobile::Riding;
    g.motion.mounted = true;
    advance(&mut g, Controls { movement: Vec2::Y, sprint: true, ..Default::default() }, 72);
    assert_eq!(w.dungeon_at(g.run.pos), Some(0));
    assert!(g.run.valid(w));
    assert!(!g.motion.mounted);
    let Snowmobile::Parked { pos, .. } = g.run.snowmobiles[1] else { panic!() };
    assert!(w.dungeon_at(pos).is_none());
    g = Game::new(w, g.run.clone());
    advance(&mut g, Controls { mount: true, ..Default::default() }, 1);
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
    advance(&mut g, Controls { movement: Vec2::Y, ..Default::default() }, 25);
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
