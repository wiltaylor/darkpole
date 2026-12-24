use super::*;

fn toggle(g: &mut Game) {
    advance(g, Controls { beacon: true, ..Default::default() }, 1);
}
fn click(g: &mut Game) {
    advance(g, Controls { fire: true, shot: true, ..Default::default() }, 1);
}
fn called() -> Game {
    let w = world();
    let mut g = fresh();
    let q = g.run.pos.flat() - Vec2::Y * 10.;
    aim(&mut g, w.ground(q));
    toggle(&mut g);
    let beam = g.hands.laser.unwrap();
    assert!(beam.landing.is_ok(), "{:?} at {:?}", beam.landing.err(), beam.point);
    assert!(beam.point.flat().distance(q) < 0.03);
    click(&mut g);
    assert!(g.hands.laser.is_none() && g.run.valid(w));
    assert!(g.run.squad.as_ref().unwrap().landing.mark.distance(q) < 0.03);
    g
}

#[test]
fn laser_miss_obstacle_and_cancel_cost_nothing() {
    let w = world();
    let mut g = fresh();
    let mag = g.run.mag;
    g.run.pitch = 1.2;
    toggle(&mut g);
    click(&mut g);
    assert!(g.hands.laser.unwrap().landing.is_err());
    let feet = g.run.pos;
    aim(&mut g, feet - Vec3::Z * 2.);
    click(&mut g);
    assert!(g.hands.laser.unwrap().landing.is_err());
    let hall = w.tiles.iter().flat_map(|t| &t.props).find(|p| p.model == Model::Hall).unwrap();
    let side = heading(hall.yaw).perp();
    let wall = Laser::cast(w, &g, hall.pos + side.at(1.7) * 0.9, side.at(-0.06).normalize());
    assert!(wall.landing.is_err() && wall.point.distance(hall.pos) < 6.);
    let roof = Laser::cast(
        w,
        &g,
        hall.pos + Vec3::Y * 15. - side.at(0.) * 8.,
        (side.at(0.) * 8. - Vec3::Y * 10.).normalize(),
    );
    assert!(roof.landing.is_err());
    toggle(&mut g);
    assert!(g.hands.laser.is_none() && g.run.squad.is_none());
    assert_eq!(g.run.beacon_cooldown, 0.);
    assert_eq!(g.run.mag, mag);
    riding(&mut g, Tier::Rook);
    toggle(&mut g);
    assert!(g.motion.mounted && g.hands.laser.is_none());
}

#[test]
fn keep_the_snowmobile_clear_of_friendly_traffic() {
    let w = world();
    let mut g = fresh();
    let origin = g.eye();
    let laser = |g: &Game, p| Laser::cast(w, g, origin, (w.ground(p) - origin).normalize());
    let mark = origin.flat() - Vec2::Y * 10.;
    let approach = laser(&g, mark).landing.unwrap();
    let obstruction = approach.mark + approach.lane * 0.43;
    g.run.cold_start = ColdStart::Complete;
    g.run.snowmobiles[0] = Snowmobile::Parked { pos: w.ground(obstruction), yaw: 0. };
    assert!(laser(&g, obstruction).landing.is_err());
    if let Ok(rerouted) = laser(&g, mark).landing {
        for i in 0..=100 {
            let p = rerouted.mark + rerouted.lane * (i as f32 / 100.);
            assert!(p.distance(obstruction) >= 2.79);
        }
    }
    assert!(laser(&g, w.allies[0].pos).landing.is_err());
    assert_eq!(g.run.beacon_cooldown, 0.);
}

#[test]
fn squad_rides_to_the_mark_remounts_leaves_and_recharges_once() {
    let w = world();
    let mut g = called();
    let start = g.run.squad.as_ref().unwrap();
    assert!(start.vehicle().distance(start.landing.mark) > 10.);
    assert_eq!(start.phase(), Phase::Inbound);
    let mut last = start.vehicle();
    let mut holding = 0;
    let mut left_on_vehicle = false;
    let mag = g.run.mag;
    for frame in 0..3600 {
        let Some(team) = &g.run.squad else {
            break;
        };
        assert!(team.vehicle().distance(last) < 0.52);
        assert!(w.clear(team.vehicle(), 0.79));
        last = team.vehicle();
        match team.phase() {
            Phase::Inbound => assert_eq!(g.allies().count(), 0),
            Phase::Covering => {
                holding += 1;
                assert!(team.vehicle().distance(team.landing.mark) < 0.001);
                assert_eq!(g.allies().count(), GUARDS);
                for i in 0..GUARDS {
                    assert!(w.clear(team.guards[i].post.flat(), 0.38));
                    assert_eq!(team.on_foot(i), 1.);
                }
            }
            Phase::Leaving => {
                assert_eq!(g.allies().count(), 0);
                if team.speed() > 1. {
                    left_on_vehicle = true;
                    assert_eq!(team.on_foot(0), 0.);
                }
            }
        }
        // A held trigger after clicking and repeated attempts during all
        // phases must not fire a shot, restart the timer or stack calls.
        advance(&mut g, Controls { fire: true, beacon: frame % 107 == 0, ..Default::default() }, 1);
        assert!(g.hands.laser.is_none());
    }
    assert_eq!(mag, g.run.mag);
    assert!((holding as f32 / 60. - COVER_TIME).abs() < 0.03);
    assert!(left_on_vehicle && g.run.squad.is_none());
    assert_eq!(g.run.beacon_cooldown, BEACON_COOLDOWN);
    toggle(&mut g);
    assert!(g.hands.laser.is_none());
    g.signal = Signal::Cook;
    let remaining = g.run.beacon_cooldown;
    advance(&mut g, Controls::default(), 60);
    assert_eq!(g.run.beacon_cooldown, remaining);
    g.signal = Signal::None;
    advance(&mut g, Controls::default(), 60 * BEACON_COOLDOWN as usize);
    assert_eq!(g.run.beacon_cooldown, 0.);
    toggle(&mut g);
    click(&mut g);
    assert!(g.run.squad.is_some());
}

#[test]
fn a_rejected_call_does_not_reset_the_clock_or_fire_the_rifle() {
    let mut g = called();
    let mag = g.run.mag;
    let request = Controls { beacon: true, fire: true, shot: true, ..Default::default() };
    for deployed in [true, false] {
        if !deployed {
            g.recall_squad();
        }
        for _ in 0..4 {
            advance(&mut g, request, 1);
            advance(&mut g, request.held(), 28);
            advance(&mut g, Controls::default(), 1);
        }
        assert!(g.hands.laser.is_none());
        assert_eq!(g.run.mag, mag);
        if deployed {
            assert!((g.run.squad.as_ref().unwrap().elapsed - 2.).abs() < 0.02);
        } else {
            assert!(g.run.squad.is_none());
            assert!((g.run.beacon_cooldown - (BEACON_COOLDOWN - 2.)).abs() < 0.003);
        }
    }
    click(&mut g);
    assert_eq!(g.run.mag[0], mag[0] - 1);
}

#[test]
fn call_and_cooldown_survive_save_load_death_and_travel() {
    let mut g = called();
    let w = world();
    let mut old = serde_json::to_value(Run::fresh(w)).unwrap();
    old.as_object_mut().unwrap().remove("squad");
    old.as_object_mut().unwrap().remove("beacon_cooldown");
    let legacy: Run = serde_json::from_value(old).unwrap();
    assert!(legacy.valid(w) && legacy.squad.is_none() && legacy.beacon_cooldown == 0.);
    for frames in [72, 330, 2690] {
        advance(&mut g, Controls::default(), frames);
        let before = g.run.squad.as_ref().unwrap();
        let run: Run = serde_json::from_slice(&serde_json::to_vec(&g.run).unwrap()).unwrap();
        assert!(run.valid(w));
        let after = run.squad.as_ref().unwrap();
        assert_eq!(before.vehicle(), after.vehicle());
        assert_eq!(before.remaining(), after.remaining());
        let mut broken = run.clone();
        broken.squad.as_mut().unwrap().landing.lane = Vec2::ZERO;
        assert!(!broken.valid(w));
        g = Game::new(w, run);
        toggle(&mut g);
        assert!(g.hands.laser.is_none());
    }
    g.travel(w, SITES[0].pos, true);
    assert!(g.run.squad.is_none());
    assert_eq!(g.run.beacon_cooldown, BEACON_COOLDOWN);
    advance(&mut g, Controls::default(), 120);
    let left = g.run.beacon_cooldown;
    g = Game::new(w, serde_json::from_slice(&serde_json::to_vec(&g.run).unwrap()).unwrap());
    g.respawn(w);
    assert_eq!(g.run.beacon_cooldown, left);
    toggle(&mut g);
    assert!(g.hands.laser.is_none());
    let mut g = called();
    g.die();
    g.respawn(w);
    assert!(g.run.squad.is_none() && g.run.beacon_cooldown == BEACON_COOLDOWN);
}

#[test]
fn team_fires_on_hostiles_shares_kills_and_respects_cover_and_wards() {
    let w = world();
    let mut g = called();
    let mark = g.run.squad.as_ref().unwrap().landing.mark;
    g.actors.clear();
    g.active.clear();
    for (kind, pos) in [
        (Kind::Thrall, mark - Vec2::Y * 10.),
        (Kind::Hare, mark),
        (Kind::Brute, mark - Vec2::Y * 20.),
        (Kind::Santa, mark - Vec2::Y * 7.),
    ] {
        let mut a = Actor::new(kind, Group::Patrol, w.ground(pos), &mut g.rng);
        if kind == Kind::Brute {
            a.pos = w
                .tiles
                .iter()
                .flat_map(|t| &t.props)
                .find(|p| p.model == Model::Cabin && p.pos.flat().distance(mark) < 50.)
                .unwrap()
                .pos;
        }
        g.actors.push(a);
    }
    g.scan(w);
    // Outside the boss ward, leave the elves at the beacon.
    g.run.pos.z += 115.;
    let mut shots = [false; GUARDS];
    for step in 0..1200 {
        g.support_turn(w, 0.01);
        if step < 450 {
            assert_eq!(g.actors[0].hp, Kind::Thrall.hp());
        }
        for (slot, elf) in shots.iter_mut().zip(&g.run.squad.as_ref().unwrap().guards) {
            *slot |= elf.flash > 0.;
        }
    }
    assert!(shots.into_iter().all(|shot| shot));
    assert!(!g.actors[0].alive());
    assert!(g.actors[1..].iter().all(|a| a.hp == a.kind.hp()));
    assert!(g.run.xp > 0);
    assert_eq!(g.run.stats.slain, 1);
    assert_eq!(g.run.stats.stealth, 0);
    assert_eq!(g.hit, 0.);
}

#[test]
fn enemies_can_target_pin_and_lose_the_guard_without_losing_the_scout() {
    let w = world();
    let mut g = called();
    g.rescue(w, w.prisons[0], 0);
    g.actors.clear();
    g.active.clear();
    advance(&mut g, Controls::default(), 310);
    let guard = AllyTarget::Guard(0);
    let pos = g.ally_position(guard).unwrap();
    let mut brute = Actor::new(Kind::Brute, Group::Patrol, pos + Vec3::X, &mut g.rng);
    brute.wake(pos.flat());
    brute.sense = 0.;
    g.actors.push(brute);
    g.scan(w);
    g.think(w, 0.01);
    assert_eq!(g.actors[0].ally_target, Some(guard));
    g.attack(w, 0);
    assert!(g.run.squad.as_ref().unwrap().guards[0].condition() < 1.);
    g.projectiles.push(Projectile {
        kind: Missile::Round,
        pos: pos + Vec3::Y + Vec3::X,
        velocity: -Vec3::X * 80.,
        life: 1.,
        damage: 100.,
        radius: 0.02,
    });
    g.physics(w, 0.01);
    assert!(g.ally_position(guard).is_none());
    assert!(g.ally_position(AllyTarget::Scout).is_some());
    g.attack(w, 0);
    assert_eq!(g.run.hp, g.run.max_hp());
    for _ in 0..610 {
        g.support_turn(w, 0.01);
    }
    assert!(g.ally_position(guard).is_some());
    g.recall_squad();
    assert!(g.ally_position(guard).is_none() && g.ally_position(AllyTarget::Scout).is_some());
}

#[test]
fn a_clear_beacon_route_exists_at_every_settlement() {
    let w = world();
    let mut g = fresh();
    for (i, site) in SITES.iter().enumerate() {
        let forward = w
            .near_points(site.pos, 1.)
            .find(|(_, p)| p.kind == PointKind::Seal(i))
            .map_or(-Vec2::Y, |(_, seal)| heading(seal.yaw));
        let mut calls = 0;
        for meters in (8..=38).step_by(3) {
            let mark = site.pos - forward * meters as f32;
            let start = mark - forward * 9.;
            if !w.clear(start, 0.46) {
                continue;
            }
            g.run.pos = w.ground(start);
            aim(&mut g, w.ground(mark));
            g.weapons(w, Controls { beacon: true, ..Default::default() }, 0.01);
            if g.hands.laser.unwrap().landing.is_err() {
                g.weapons(w, Controls { beacon: true, ..Default::default() }, 0.01);
                continue;
            }
            g.weapons(w, Controls { shot: true, ..Default::default() }, 0.01);
            let team = g.run.squad.take().unwrap();
            let saved: Squad = serde_json::from_slice(&serde_json::to_vec(&team).unwrap()).unwrap();
            assert!(saved.valid(w), "Invalid support checkpoint at {}", site.name);
            assert!(team.landing.mark.distance(mark) < 0.05);
            for j in 0..=300 {
                let p = team.landing.mark + team.landing.lane * (j as f32 / 300.);
                assert!(w.clear(p, 0.79), "Snowmobile collision at {} {p:?}", site.name);
            }
            for (j, guard) in team.guards.iter().enumerate() {
                assert!(w.clear(guard.post.flat(), 0.38));
                assert!(guard.post.flat().distance(mark) > 1., "Blocked dismount at {}", site.name);
                for other in &team.guards[..j] {
                    assert!(guard.post.distance(other.post) > 0.82);
                }
            }
            calls += 1;
        }
        assert!(calls > 0, "No reachable support at {}", site.name);
    }
}

#[test]
fn the_real_briars_end_garrison_fights_the_squad() {
    let w = world();
    let mut g = fresh();
    let (_, seal) = w.near_points(SITES[1].pos, 1.).find(|(_, pt)| pt.kind == PointKind::Seal(1)).unwrap();
    let forward = heading(seal.yaw);
    let mark = seal.pos.flat() - forward * 17.;
    g.travel(w, mark - forward * 11., false);
    aim(&mut g, w.ground(mark));
    toggle(&mut g);
    click(&mut g);
    let mag = g.run.mag;
    let before = g.remaining(1);
    assert!(before >= 5);
    let mut attacked = false;
    // Hold position, remaining vulnerable, without firing the player's weapon.
    // The normal patrol, alarm, projectile, melee and damage updates all run.
    for _ in 0..1200 {
        advance(&mut g, Controls { crouch: true, ..Default::default() }, 1);
        attacked |= g.actors.iter().any(|a| matches!(a.ally_target, Some(AllyTarget::Guard(_))));
        if attacked && !g.run.dead.is_empty() || g.run.hp <= 0. {
            break;
        }
    }
    assert!(attacked, "No defender turned toward an arriving guard");
    assert!(g.run.dead.iter().any(|&id| g.actors[id].group.site() == Some(1)));
    assert_eq!(g.run.mag, mag);
    assert_eq!(g.run.stats.stealth, 0);
    assert_ne!(g.run.resistance[1], Resistance::Unaware);
    assert!(g.run.valid(w));
}
