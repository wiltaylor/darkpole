use super::*;

#[test]
fn the_frontier_has_distinct_reachable_quest_sites() {
    let w = world();
    let mut places = std::collections::HashSet::new();
    let mut titles = std::collections::HashSet::new();
    let mut layouts = std::collections::HashSet::new();
    for n in 0..TOWNS {
        let site = town_site(n);
        assert_eq!(town_number(site), Some(n));
        assert_ne!(w.speaker(n, 0), w.speaker(n, 1));
        let mut crypts = 0;
        for k in 0..JOBS {
            let task = job(n * JOBS + k);
            let loc = task.location;
            crypts += usize::from(loc.underground());
            assert!(places.insert(task.place));
            assert!(titles.insert(task.title));
            assert_eq!(region(loc.entrance), n / 3);
            assert!(loc.entrance.distance(SITES[site].pos) < 610.);
            assert!(w.clear(loc.entrance, 0.92), "blocked path at {}", task.place);
            for j in 0..SENTRIES {
                assert!(w.clear(loc.sentry(j), 0.89), "sentry {j} at {}", task.place);
            }
            for part in 0..task.kind.count() {
                let p = loc.objective(part, task.kind);
                assert!(w.clear(p, 1.4), "object at {}", task.place);
                assert_eq!(w.dungeon_at(w.ground(p)).is_some(), loc.underground());
            }
            if loc.underground() {
                // Compare walls alone, even with the plan reflected. Moving
                // a chest or guard doesn't make a new dungeon.
                let walls = |flip| {
                    loc.rooms().fold(0u32, |mask, (x, z, t)| {
                        let col = if flip { 4 - x } else { x };
                        mask | (u32::from(t == b'#') << (z * 5 + col))
                    })
                };
                assert!(layouts.insert(walls(true).min(walls(false))), "duplicate plan at {}", task.place);
                let start = w.ground(loc.room(2, 0));
                let end = start + Vec3::Y * 19.;
                assert!(!w.visible(start + Vec3::Y, end));
                assert!(!w.visible(end, start + Vec3::Y));
                assert!((w.floor(start.flat(), end.y, 0.42) - start.y - DEPTH - LID).abs() < 0.01);
                assert_eq!(w.dungeon_at(end), None);
                for (x, z, symbol) in loc.rooms() {
                    let q = loc.room(x, z);
                    assert_eq!(w.clear(q, 0.6), !matches!(symbol, b'#' | b'+'));
                    assert!((w.height(q) - start.y).abs() < 0.01);
                }
            }
        }
        assert_eq!(crypts, 2);
    }
}

#[test]
fn every_stair_is_walkable_both_ways_without_a_transition() {
    let w = world();
    let mut g = fresh();
    for id in 0..LOCATIONS {
        let loc = job(id).location;
        if !loc.underground() {
            continue;
        }
        g.travel(w, loc.at(0., -6.), false);
        let h = g.run.pos.y;
        g.run.yaw = bearing(loc.right().perp());
        for direction in [1., -1.] {
            let input = Controls { movement: Vec2::Y * direction, ..Default::default() };
            for _ in 0..540 {
                let old = g.run.pos;
                g.movement(w, input, 1. / 60.);
                assert!(old.distance(g.run.pos) < 0.13, "jump at {} {old:?}", job(id).place);
                assert!(!g.motion.air);
                assert!(g.run.pos.y <= h + 0.01);
                let depth = loc.local(g.run.pos.flat()).y;
                if direction > 0. && depth > 37. || direction < 0. && depth < -6. {
                    break;
                }
            }
            if direction > 0. {
                assert!(
                    (g.run.pos.y - h + DEPTH).abs() < 0.02,
                    "{} at {:?}, threshold {h}",
                    job(id).place,
                    g.run.pos
                );
                assert_eq!(w.dungeon_at(g.run.pos), Some(id));
                assert!(loc.local(g.run.pos.flat()).y > STAIR);
                let saved = Game::new(w, g.run.clone());
                assert!(saved.run.pos.distance(g.run.pos) < 0.01);
            } else {
                assert_eq!(w.dungeon_at(g.run.pos), None);
                assert!((g.run.pos.y - h).abs() < 0.02);
                assert!(loc.local(g.run.pos.flat()).y < -4.);
            }
        }
    }
}

fn speaker(g: &mut Game, n: usize) {
    let w = world();
    let index = w.speaker(n, g.run.quests[n].stage);
    let npc = &w.allies[index];
    let p = npc.pos + (SITES[npc.site].pos - npc.pos).normalize() * 1.82;
    g.travel(w, p, false);
    aim(g, w.ground(npc.pos) + Vec3::Y * 1.3);
    assert_eq!(g.interaction(w), Some(Interaction::Talk(index)), "{}", npc.name);
    g.update_interactions(w, true);
    assert_eq!(g.signal, Signal::Quest(n));
    g.signal = Signal::None;
    assert!(g.speak_quest(w, n));
}

fn objective(g: &mut Game, id: usize) {
    let w = world();
    let loc = job(id).location;
    let here = loc.objective(0, job(id).kind);
    g.travel(w, here + loc.right() * 2.5, false);
    if job(id).kind == Errand::Slay {
        let officer = g.actors.iter().position(|a| a.group == Group::Detail(id, 0)).unwrap();
        assert_eq!(g.actors[officer].name(), job(id).target);
        g.hit_actor(w, officer, g.actors[officer].max_hp(), true, g.actors[officer].head());
    } else {
        for &point in &w.quest_points[id] {
            let pos = w.points[point].pos;
            g.travel(w, pos.flat() - loc.right().perp() * 2.3, false);
            aim(g, pos + Vec3::Y);
            assert_eq!(g.interaction(w), Some(Interaction::Point(point)), "{}", job(id).place);
            g.update_interactions(w, true);
            assert!(g.run.used.contains(&point));
        }
    }
    assert!(g.run.job_done(w, id));
}

fn reload(g: &mut Game) {
    let w = world();
    assert!(g.run.valid(w));
    let data = serde_json::to_string(&g.run).unwrap();
    *g = Game::new(w, serde_json::from_str(&data).unwrap());
    assert!(g.run.valid(w));
}

#[test]
fn a_campaign_can_play_all_sixty_quests_through_physical_speakers() {
    let w = world();
    let mut g = fresh();
    g.liberate(1);
    for n in 0..TOWNS {
        for k in 0..JOBS {
            let id = n * JOBS + k;
            assert_eq!(g.run.quest_state(w, n), QuestState::Offer);
            speaker(&mut g, n);
            assert_eq!(g.run.quest_state(w, n), QuestState::Underway);
            assert_eq!(g.run.tracking(), Some(n));
            if job(id).location.underground() {
                assert_eq!(g.run.target(), job(id).location.entrance);
            }
            objective(&mut g, id);
            assert!(!g.speak_quest(w, n), "no remote claims");
            assert_eq!(g.run.quest_state(w, n), QuestState::Return);
            assert_eq!(g.run.target(), w.allies[w.speaker(n, k)].pos);
            reload(&mut g);
            assert_eq!(g.run.quest_state(w, n), QuestState::Return);
            let before = g.run.scrap;
            let reward = g.run.quest_reward(n);
            speaker(&mut g, n);
            assert_eq!(g.run.scrap, before + reward.0);
            assert_eq!(g.run.quests[n].stage, k + 1);
            assert!(!g.speak_quest(w, n), "next giver is across the square");
        }
        speaker(&mut g, n);
        if n + 1 < TOWNS {
            reload(&mut g);
            let next = town_site(n + 1);
            assert_eq!(g.run.next_town(n), next);
            assert_eq!(g.run.target(), SITES[next].pos);
            g.liberate(next);
        }
        assert_eq!(g.run.quest_state(w, n), QuestState::Complete);
        assert!(g.run.valid(w));
        assert_eq!(g.run.quest_count(), (n + 1) * CHAPTER);
    }
    reload(&mut g);
    assert_eq!(g.run.quest_count(), 60);
    assert_eq!(g.run.reprise(w).quest_count(), 0);
}

#[test]
fn every_objective_and_side_room_has_a_route_back_through_the_door() {
    let w = world();
    let mut g = fresh();
    for id in 0..LOCATIONS {
        let loc = job(id).location;
        if !loc.underground() {
            continue;
        }
        let start = loc.at(0., -4.);
        for (x, z, t) in loc.rooms() {
            if matches!(t, b'#' | b'+') {
                continue;
            }
            let end = loc.room(x, z);
            for (from, to) in [(start, end), (end, start)] {
                let path = loc.route(from, to);
                assert_eq!(path.first(), Some(&from));
                assert_eq!(path.last(), Some(&to));
                for pair in path.windows(2) {
                    let count = (pair[0].distance(pair[1]) / 0.2).ceil() as i32;
                    for i in 0..=count {
                        let p = pair[0].lerp(pair[1], i as f32 / count.max(1) as f32);
                        assert!(w.clear(p, 0.54), "{} at {:?}", job(id).place, loc.local(p));
                    }
                }
            }
            if !matches!(t, b'@' | b'*' | b'$') {
                continue;
            }
            g.travel(w, start, false);
            for target in [end, start] {
                for step in loc.route(g.run.pos.flat(), target).into_iter().skip(1) {
                    for _ in 0..700 {
                        let off = step - g.run.pos.flat();
                        if off.length() < 0.32 {
                            break;
                        }
                        g.run.yaw = bearing(off);
                        g.movement(w, Controls { movement: Vec2::Y, ..Default::default() }, 1. / 60.);
                    }
                    assert!(
                        g.run.pos.flat().distance(step) < 0.35,
                        "{} blocked at {:?}, aiming at {:?}",
                        job(id).place,
                        loc.local(g.run.pos.flat()),
                        loc.local(step)
                    );
                }
            }
        }
    }
}

#[test]
fn every_released_captive_can_walk_all_the_way_home() {
    let w = world();
    let mut g = fresh();
    let mut rescued = 0;
    for id in 0..LOCATIONS {
        if job(id).kind != Errand::Rescue {
            continue;
        }
        let n = id / JOBS;
        g.liberate(town_site(n));
        assert_eq!(g.returned(w, n), None);
        let loc = job(id).location;
        let door = if loc.underground() { loc.at(0., -6.) } else { loc.objective(0, Errand::Rescue) };
        let target = w.shelters[n].flat();
        let path = ai::route_home(w, door, target);
        assert!(
            path.first().is_some_and(|q| q.distance(target) < 3.),
            "{} at {:?}, expected {target:?}, start {door:?}",
            job(id).target,
            path.first()
        );
        objective(&mut g, id);
        assert_eq!(g.returned(w, n), None);
        assert_eq!(g.escaping.len(), 1);
        let mut last = g.escaping[0].pos;
        let mut exited = false;
        for _ in 0..6200 {
            g.escape_turn(w, 1. / 30.);
            let Some(elf) = g.escaping.first() else { break };
            assert!(last.distance(elf.pos) < 0.6, "{} at {:?} from {last:?}", job(id).target, elf.pos);
            assert!(
                w.clear(elf.pos.flat(), 0.33),
                "{} blocked at {:?} in {}",
                job(id).target,
                elf.pos,
                job(id).place
            );
            if w.dungeon_at(elf.pos).is_none() {
                exited = true;
            }
            last = elf.pos;
        }
        let home = w.shelters[n];
        assert!(exited && last.distance(home) < 0.28, "{} at {last:?}, expected {home:?}", job(id).target);
        assert_eq!(g.returned(w, n), Some(id));
        reload(&mut g);
        let p = home.flat().lerp(SITES[town_site(n)].pos, 0.23);
        g.travel(w, p, false);
        aim(&mut g, home + Vec3::Y);
        assert_eq!(g.interaction(w), Some(Interaction::Survivor(id)));
        g.update_interactions(w, true);
        assert_eq!(g.dialogue.as_ref().unwrap().line, STORIES[n].homecoming);
        rescued += 1;
    }
    assert_eq!(rescued, TOWNS);
}

#[test]
fn the_vault_roof_blocks_discovery_hearing_tags_and_gunfire() {
    let w = world();
    let mut g = fresh();
    let loc = job(0).location;
    let p = loc.sentry(0);
    g.run.pos = w.ground(p) + Vec3::Y * (DEPTH + LID);
    g.scan(w);
    assert_eq!(g.dungeon, None);
    let guard = g.actors.iter().position(|a| a.group == Group::Detail(0, 1)).unwrap();
    assert!(!g.active.contains(&guard));
    assert!(!g.markers.iter().any(|&i| w.dungeon_at(w.points[i].pos).is_some()));
    g.noise(p, 93.);
    assert!(!g.actors[guard].aware());
    assert!(!w.visible(g.eye(), g.actors[guard].head()));
    let checkpoint = Game::new(w, g.run.clone());
    assert_eq!(checkpoint.dungeon, None);
    assert_eq!(checkpoint.run.pos, g.run.pos);
    g.travel(w, loc.at(0., 12.), false);
    assert_eq!(g.dungeon, Some(0));
    assert!(g.active.contains(&guard));
    let ammo = g.run.mag;
    advance(&mut g, Controls { beacon: true, shot: true, fire: true, ..Default::default() }, 4);
    assert!(g.run.squad.is_none() && g.hands.laser.is_none());
    assert_eq!(g.run.beacon_cooldown, 0.);
    assert_eq!(g.run.mag, ammo);
}

// Use the radar lanes under the vault and the game's navigation grid
// outside. Walk and fight continuously from the approach to the exit.
fn advance_to(g: &mut Game, id: usize, goal: Vec2) {
    let w = world();
    let loc = job(id).location;
    let from = g.run.pos.flat();
    let path = if loc.underground() {
        loc.route(from, goal)
    } else {
        let mut route = ai::route(w, from, goal, 0.52);
        route.reverse();
        route.push(goal);
        route
    };
    for turn in path {
        for _ in 0..960 {
            let to = turn - g.run.pos.flat();
            let enemy = g
                .active
                .iter()
                .copied()
                .filter(|&i| {
                    let a = &g.actors[i];
                    g.alive(i)
                        && !a.kind.passive()
                        && a.pos.distance(g.run.pos) < 62.
                        && w.visible(g.eye(), a.head())
                })
                .min_by(|&a, &b| {
                    g.actors[a].pos.distance(g.run.pos).total_cmp(&g.actors[b].pos.distance(g.run.pos))
                });
            let mut input = Controls {
                reload: g.run.mag[0] == 0 && g.hands.reload <= 0.,
                heal: g.run.hp < 51. && g.hands.heal <= 0.,
                ..Default::default()
            };
            if let Some(i) = enemy {
                let head = g.actors[i].head();
                aim(g, head);
                input.aim = true;
                input.shot = true;
                input.fire = true;
            } else if to.length() > 0.29 {
                g.run.yaw = bearing(to);
                g.run.pitch = 0.;
                input.movement = Vec2::Y;
            } else {
                break;
            }
            advance(g, input, 1);
            assert_eq!(g.signal, Signal::None, "{} at {:?}: {}", job(id).place, g.run.pos, g.note);
        }
        assert!(
            g.run.pos.flat().distance(turn) < 0.32,
            "{} stopped at {:?}, aiming at {turn:?}",
            job(id).place,
            g.run.pos
        );
    }
}

#[test]
fn all_sites_can_be_fought_through_with_a_local_level_rifle() {
    let w = world();
    for (n, biome) in BIOMES.iter().take(TOWNS).enumerate() {
        let mut g = fresh();
        g.liberate(town_site(n));
        let level = biome.level();
        g.run.xp = (level - 1) * XP_PER_LEVEL;
        g.run.acquire(0, level as u8);
        g.run.provision();
        for k in 0..JOBS {
            let id = n * JOBS + k;
            let j = job(id);
            speaker(&mut g, n);
            let loc = j.location;
            let start = loc.at(0., if loc.underground() { -7. } else { -18. });
            g.travel(w, start, false);
            g.motion.shield = 0.;
            let before = g.run.stats.slain;
            for part in 0..j.kind.count() {
                advance_to(&mut g, id, loc.objective(part, j.kind));
                if j.kind != Errand::Slay {
                    let point = w.quest_points[id][part];
                    if !g.run.used.contains(&point) {
                        aim(&mut g, w.points[point].pos + Vec3::Y);
                        advance(&mut g, Controls { interact: true, ..Default::default() }, 1);
                    }
                    assert!(g.run.used.contains(&point), "{} objective {part}", j.place);
                }
            }
            assert_eq!(g.run.quest_state(w, n), QuestState::Return, "{}", j.place);
            assert!(g.run.valid(w));
            advance_to(&mut g, id, start);
            assert!(g.dungeon.is_none());
            assert!(g.run.stats.slain > before && g.run.quests[n].slain[k] != 0, "{}", j.place);
            reload(&mut g);
            assert!(!g.actors.iter().any(
                |a| matches!(a.group,Group::Detail(j,m) if id==j && g.run.quests[n].slain[k] & (1<<m)!=0)
            ));
            speaker(&mut g, n);
            assert_eq!(g.run.quests[n].stage, k + 1);
        }
    }
}

#[test]
fn evidence_survives_death_and_other_towns_can_advance_independently() {
    let w = world();
    let mut g = fresh();
    // Rescue and retrieve before dealing with the first two garrisons.
    objective(&mut g, 1);
    objective(&mut g, 0);
    assert_eq!(g.run.quest_count(), 0);
    assert!(g.returned(w, 0).is_none());
    reload(&mut g);
    g.liberate(1);
    assert_eq!(g.returned(w, 0), Some(1));
    let cash = g.run.scrap;
    speaker(&mut g, 0);
    assert_eq!(g.run.scrap, cash);
    assert_eq!(g.run.quest_state(w, 0), QuestState::Return);
    g.liberate(2);
    speaker(&mut g, 1);
    assert_eq!(g.run.tracking(), Some(1));
    assert_eq!(g.run.quest_state(w, 1), QuestState::Underway);
    assert_eq!(g.run.quest_state(w, 0), QuestState::Return);
    g.motion.shield = 0.;
    g.damage(888., g.run.pos, "A bad turn");
    advance(&mut g, Controls::default(), 1);
    assert_eq!(g.signal, Signal::Death);
    g.respawn(w);
    reload(&mut g);
    assert_eq!(g.run.tracking(), Some(1));
    assert_eq!(g.run.quest_state(w, 0), QuestState::Return);
    speaker(&mut g, 0);
    speaker(&mut g, 0);
    speaker(&mut g, 0);
    assert_eq!(g.run.quest_count(), 2);
    assert!(g.run.quests[1].accepted);
    for id in 2..4 {
        objective(&mut g, id);
        speaker(&mut g, 0);
        speaker(&mut g, 0);
    }
    speaker(&mut g, 0);
    assert_eq!(g.run.next_town(0), 3);
    // Taking an unrelated town cannot change an accepted order.
    g.liberate(5);
    assert_eq!(g.run.next_town(0), 3);
    assert_eq!(g.run.quest_count(), 4);
    g.pin_quest(w, 1);
    let before = g.run.scrap;
    g.liberate(3);
    assert_eq!(g.run.scrap, before + 90 + 55 + 95);
    assert_eq!(g.run.quest_count(), 5);
    assert_eq!(g.run.tracking(), Some(1));
    assert_eq!(g.run.quest_state(w, 0), QuestState::Complete);
    assert!(g.run.valid(w));
}

#[test]
fn legacy_campaigns_and_untrusted_quest_state() {
    let w = world();
    let mut old = serde_json::to_value(Run::fresh(w)).unwrap();
    let obj = old.as_object_mut().unwrap();
    obj.remove("quests");
    obj.remove("snowmobiles");
    let run: Run = serde_json::from_value(old).unwrap();
    assert!(run.valid(w));
    assert_eq!(run.quest_count(), 0);
    assert_eq!(run.parked_machines(w).count(), 13);
    for q in [
        TownQuest { stage: usize::MAX, ..Default::default() },
        TownQuest { stage: CHAPTER, accepted: true, ..Default::default() },
        TownQuest { stage: JOBS, accepted: true, destination: Some(usize::MAX), ..Default::default() },
        TownQuest { stage: JOBS, accepted: true, destination: Some(1), ..Default::default() },
        TownQuest { stage: JOBS, accepted: true, ..Default::default() },
        TownQuest { stage: 1, ..Default::default() },
        TownQuest { slain: [32, 0, 0, 0], ..Default::default() },
        TownQuest { slain: [1, 0, 0, 0], ..Default::default() },
    ] {
        let mut bad = run.clone();
        bad.free[1] = true;
        bad.quests[0] = q;
        assert!(!bad.valid(w), "{q:?}");
    }
    let mut run = run;
    run.quests[0].accepted = true;
    assert!(!run.valid(w));
    run.free[1] = true;
    assert!(run.valid(w));
    run.waypoint = Some(Waypoint::Quest(TOWNS, Vec2::ZERO));
    assert!(!run.valid(w));
    run.waypoint = Some(Waypoint::Location(LOCATIONS));
    assert!(!run.valid(w));
    run.waypoint = None;
    run.snowmobiles[0] = Snowmobile::Parked { pos: Vec3::NAN, yaw: 0. };
    assert!(!run.valid(w));
}

#[test]
fn an_unclaimed_field_site_shows_the_objective_without_taking_over_a_pin() {
    let w = world();
    let mut g = fresh();
    for id in 0..LOCATIONS {
        let loc = job(id).location;
        if loc.underground() {
            continue;
        }
        g.travel(w, loc.at(0., -8.), false);
        g.run.waypoint = Some(Waypoint::Site(HOME));
        g.scan(w);
        assert_eq!(g.field_target(w), SITES[HOME].pos);
        assert_eq!(g.local_job(w), None);
        g.run.waypoint = Some(Waypoint::Location(id));
        g.scan(w);
        assert_eq!(g.run.waypoint, None);
        assert_eq!(g.local_job(w), Some(id));
        assert_eq!(g.field_target(w), g.job_target(w, id));
        objective(&mut g, id);
        assert_eq!(g.local_job(w), None);
    }
}

#[test]
fn shot_blast_and_hand_cut_each_count_once_and_survive_a_checkpoint() {
    let w = world();
    for underground in [true, false] {
        let mut g = fresh();
        let id = (0..LOCATIONS)
            .find(|&id| job(id).kind == Errand::Sever && job(id).location.underground() == underground)
            .unwrap();
        let loc = job(id).location;
        let parts = &w.quest_points[id];
        let a = w.points[parts[0]].pos;
        g.travel(w, a.flat() - loc.right().perp() * 3., false);
        aim(&mut g, a + 1.42 * Vec3::Y);
        advance(&mut g, Controls { shot: true, fire: true, ..Default::default() }, 1);
        assert!(g.run.used.contains(&parts[0]));
        assert_eq!(g.run.job_count(w, id), 1);
        reload(&mut g);
        g.take_quest_point(w, parts[0]);
        assert_eq!(g.run.job_count(w, id), 1);
        let b = w.points[parts[1]].pos;
        g.projectiles.push(Projectile { pos: b + Vec3::Y, velocity: Vec3::ZERO, life: 0.001, ..g.grenade(w) });
        advance(&mut g, Controls::default(), 2);
        assert_eq!(g.run.job_count(w, id), 2);
        assert!(g.run.used.contains(&parts[1]));
        reload(&mut g);
        let c = w.points[parts[2]].pos;
        g.travel(w, c.flat() - loc.right().perp() * 2.24, false);
        aim(&mut g, c + Vec3::Y);
        advance(&mut g, Controls { interact: true, ..Default::default() }, 1);
        assert!(g.run.job_done(w, id));
        reload(&mut g);
        assert!(g.run.job_done(w, id));
    }
}

#[test]
fn after_the_king_only_a_commissioned_detachment_wakes_and_allied_kills_count() {
    let w = world();
    let mut run = Run::fresh(w);
    run.free.fill(true);
    let mut g = Game::new(w, run);
    let awake =
        |g: &Game| g.actors.iter().filter(|a| matches!(a.group, Group::Detail(..)) && a.alive()).count();
    assert_eq!(awake(&g), 0);
    for id in 0..=2 {
        speaker(&mut g, 0);
        let officer = job(id).kind == Errand::Slay;
        assert_eq!(awake(&g), SENTRIES + usize::from(officer));
        if officer {
            let target = g.actors.iter().position(|a| a.group == Group::Detail(id, 0)).unwrap();
            let pos = g.actors[target].pos;
            g.ally_shot(w, target, 2000., pos + Vec3::X * 4.);
        } else {
            objective(&mut g, id);
        }
        assert_eq!(g.run.quest_state(w, 0), QuestState::Return);
        reload(&mut g);
        assert_eq!(awake(&g), SENTRIES);
        speaker(&mut g, 0);
        assert_eq!(awake(&g), 0);
    }
}
