use super::*;
fn interact_at(g: &mut Game, p: Vec2) {
    let w = world();
    g.travel(w, p + Vec2::Y * 1.65, true);
    aim(g, w.ground(p) + Vec3::Y * 0.79);
    advance(g, Controls { interact: true, ..Default::default() }, 1);
}
fn quarry(g: &Game, r: usize) -> usize {
    g.actors.iter().position(|a| a.quarry() == Some(r)).expect("quarry")
}
fn load(g: &Game) -> Game {
    let run: Run = serde_json::from_slice(&serde_json::to_vec(&g.run).unwrap()).unwrap();
    assert!(run.valid(world()));
    Game::new(world(), run)
}
#[test]
fn every_hunt_has_three_reachable_signs_a_scaled_target_and_one_persistent_trophy() {
    let w = world();
    let mut g = fresh();
    for (r, legend) in LEGENDS.iter().enumerate() {
        let path = w.hunt_paths[r];
        println!("{} at {:?}", legend.name, path);
        for track in &w.hunt_tracks[r] {
            for pair in track.windows(2) {
                assert!(pair[0].distance(pair[1]) < 2.7);
                for k in 0..=8 {
                    let at = pair[0].lerp(pair[1], k as f32 / 8.);
                    assert!(w.clear(at, 0.68), "{} prints obstructed at {at:?}", legend.name);
                }
            }
        }
        assert!(g.run.mark_hunt(w, r));
        let mut last = SITES[closest(path[0], |_| true)].pos + Vec2::Y * 3.6;
        for (i, &p) in path[..3].iter().enumerate() {
            assert_eq!(region(p), r);
            assert!(w.clear(p, 2.1));
            let route = campaign::plot(w, last, p, 0.51);
            assert!(route[0].distance(p) < 5., "Stuck before {} at {:?}", legend.clues[i], route[0]);
            last = p;
            assert_eq!(g.run.hunts[r].clue(), Some(i));
            assert_eq!(g.run.target(), p);
            interact_at(&mut g, p);
            g = load(&g);
        }
        let id = quarry(&g, r);
        let a = &g.actors[id];
        assert_eq!(a.name(), legend.name);
        assert_eq!(a.hp, legend.hp);
        assert_eq!(a.max_hp(), legend.hp);
        assert!(a.radius() > legend.kind.radius());
        let source = g.eye();
        let target = a.head();
        assert!(w.visible(source, target), "No sight line from {} den", legend.name);
        let (t, head) = a.ray(source, (target - source).normalize()).unwrap();
        assert!(head && t < source.distance(target));
        aim(&mut g, target);
        advance(&mut g, Controls { shot: true, fire: true, aim: true, ..Default::default() }, 2);
        let hp = g.actors[id].hp;
        assert!(hp < legend.hp);
        g = load(&g);
        let id = quarry(&g, r);
        assert_eq!(g.actors[id].hp, hp);
        g.hit_actor(w, id, hp * 2., false, g.actors[id].center());
        assert!(g.save_due);
        g = load(&g);
        let id = quarry(&g, r);
        assert!(!g.actors[id].alive());
        let corpse = g.actors[id].pos.flat();
        assert_eq!(g.run.target(), corpse);
        let scrap = g.run.scrap;
        interact_at(&mut g, corpse);
        assert!(g.run.trophy(r));
        // The fourth kill also fulfills Winter Stores.
        let bonus = if r == 3 { CONTRACTS[0].reward } else { 0 };
        assert_eq!(g.run.scrap, scrap + 120 + bonus);
        assert!(g.run.waypoint.is_none());
        assert!(!g.run.mark_hunt(w, r));
        g = load(&g);
        assert!(g.actors.iter().all(|a| a.quarry() != Some(r)));
    }
    assert_eq!(g.run.towns(), 0);
    assert_eq!(g.run.stats.harvested, 4);
    assert!(g.run.hunts.iter().all(|h| *h == HuntStage::Taken));
}

#[test]
fn legendary_attacks_charge_blink_burn_and_shake_the_ground() {
    let w = world();
    for (r, beast) in LEGENDS.iter().enumerate() {
        let mut g = fresh();
        let origin = w.ground(w.hunt_paths[r][3]);
        let at = w.safe_pos(origin.flat() + (w.hunt_paths[r][2] - origin.flat()).normalize() * 6.5, 1.);
        g.travel(w, at, false);
        g.actors.clear();
        g.run.hunts[r] = HuntStage::Beast { pos: origin.flat(), hp: beast.hp };
        g.restore_quarry(w, r);
        g.scan(w);
        let id = quarry(&g, r);
        g.actors[id].cooldown = 0.;
        advance(&mut g, Controls::default(), 21);
        assert!(g.actors[id].windup > 0., "{} sees player = {}", beast.name, g.actors[id].can_see);
        for _ in 0..100 {
            advance(&mut g, Controls::default(), 1);
            if g.actors[id].attack_count > 0 {
                break;
            }
        }
        assert_eq!(g.actors[id].attack_count, 1);
        match r {
            0 => assert!(g.actors[id].charge > 0. && g.hazards.is_empty()),
            1 => assert!(g.actors[id].pos.distance(origin) > 9. && g.hazards[0].element == Element::Ice),
            2 => assert!(g.actors[id].charge > 0. && g.hazards[0].element == Element::Fire),
            _ => assert!(g.hazards.len() == 4 && g.hazards.iter().all(|h| h.element == Element::Ice)),
        }
        advance(&mut g, Controls::default(), 470);
        assert!(g.run.valid(w));
    }
}
#[test]
fn trophies_grant_movement_meal_reload_and_damage_bonuses() {
    let mut g = fresh();
    let mut base = fresh();
    let before = g.run.load_time();
    g.run.hunts.fill(HuntStage::Taken);
    let sprint = Controls { movement: Vec2::Y, sprint: true, ..Default::default() };
    advance(&mut g, sprint, 51);
    advance(&mut base, sprint, 51);
    assert!((g.speed() / base.speed() - 1.12).abs() < 0.01);
    assert!((g.run.load_time() / before - 0.85).abs() < 0.0001);
    g.run.herbs = 9;
    g.run.meat = 9;
    for i in 1..=3 {
        assert!(g.run.cook(i));
    }
    assert_eq!((g.run.tea, g.run.broth, g.run.stew), (540., 720., 450.));
    g.motion.shield = 0.;
    g.damage(30., g.run.pos - Vec3::X, "A test");
    assert_eq!(g.run.hp, 113.);
}

#[test]
fn from_first_tracks_to_a_trophy_with_the_service_rifle() {
    let w = world();
    for (r, beast) in LEGENDS.iter().enumerate() {
        let mut g = fresh();
        // Start on foot near the first sign with a fresh campaign's supplies.
        // Everything from there to dressing the kill uses desktop controls.
        g.travel(w, w.hunt_paths[r][0] + Vec2::Y * 1.9, false);
        assert!(g.run.mark_hunt(w, r));
        let mut stage = None;
        let mut prints = Vec::new();
        let mut shots = 0;
        for frame in 0..7500 {
            if g.run.trophy(r) {
                break;
            }
            let p = g.run.pos.flat();
            let phase = g.run.hunts[r];
            let goal = g.run.target();
            let mut keys = Controls::default();
            let living = matches!(phase,HuntStage::Beast{hp,..} if hp>0.);
            let mut look = w.ground(goal) + Vec3::Y * 0.8;
            let mut forward = true;
            if living {
                let a = &g.actors[quarry(&g, r)];
                look = a.head();
                if w.visible(g.eye(), look) {
                    keys.aim = true;
                    keys.fire = true;
                    forward = false;
                }
            } else if goal.distance(p) < 3.15 {
                keys.interact = true;
                forward = false;
            }
            if forward {
                if let Some(n) = phase.clue() {
                    if stage != Some(n) && n > 0 {
                        prints = w.hunt_tracks[r][n - 1].iter().rev().copied().collect();
                        stage = Some(n);
                    }
                } else if frame % 24 == 0 || prints.is_empty() {
                    prints = campaign::plot(w, p, goal, 0.45);
                }
                while prints.last().is_some_and(|q| q.distance(p) < 0.96) {
                    prints.pop();
                }
                let to = prints.last().copied().unwrap_or(goal);
                look = w.ground(to) + Vec3::Y * 1.55;
                keys.movement.y = 1.;
            }
            let dir = (look - g.eye()).normalize_or_zero();
            let pitch = dir.y.asin() - g.hands.recoil;
            keys.look = vec2(wrap(bearing(dir.flat()) - g.run.yaw), g.run.pitch - pitch) * g.zoom().powf(0.82);
            keys.heal = g.run.hp < 48.;
            g.update(w, keys, 1. / 60.);
            shots += g.cues.iter().filter(|c| matches!(c.sound, Sound::Shot(_))).count();
            g.cues.clear();
            assert!(g.signal == Signal::None, "{} stopped near {:?}, stage {:?}", beast.name, p, phase);
            assert!(g.run.valid(w));
        }
        println!("{}    {:.0}m    {:.1}s    {} shots", beast.name, g.run.stats.metres, g.run.seconds, shots);
        assert!(
            g.run.trophy(r),
            "{} stalled near {:?} in {:?} next {:?}",
            beast.name,
            g.run.pos,
            g.run.hunts[r],
            prints.last()
        );
        assert!(shots > 0 && g.run.stats.harvested == 1);
    }
}
