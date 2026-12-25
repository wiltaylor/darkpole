use super::*;

fn region_orders() -> Vec<[usize; 4]> {
    fn visit(order: &mut [usize; 4], start: usize, result: &mut Vec<[usize; 4]>) {
        if start == order.len() {
            result.push(*order);
            return;
        }
        for next in start..order.len() {
            order.swap(start, next);
            visit(order, start + 1, result);
            order.swap(start, next);
        }
    }
    let mut orders = Vec::new();
    visit(&mut [0, 1, 2, 3], 0, &mut orders);
    assert_eq!(orders.len(), 24);
    orders
}

#[test]
fn every_region_in_any_order_and_final_king() {
    let w = world();
    for order in region_orders() {
        let mut g = fresh();
        for (k, r) in order.into_iter().enumerate() {
            let site = keep(r);
            assert!(!g.run.open(CITADEL));
            g.liberate(CITADEL);
            assert!(!g.run.free[CITADEL]);
            for i in towns(r) {
                assert!(!g.run.open(site));
                let pos = SITES[i].pos;
                g.travel(w, pos + Vec2::Y * 2.4, true);
                let guards: Vec<usize> = g
                    .actors
                    .iter()
                    .enumerate()
                    .filter(|(_, a)| a.alive() && a.group.site() == Some(i))
                    .map(|(id, _)| id)
                    .collect();
                assert!(guards.len() >= 6);
                let target = w.points[point_id(PointKind::Seal(i))].pos;
                aim(&mut g, target + Vec3::Y * 1.4);
                advance(&mut g, Controls { interact: true, ..Default::default() }, 1);
                assert!(!g.run.free[i]);
                for id in guards {
                    g.hit_actor(w, id, g.actors[id].max_hp(), true, g.actors[id].head());
                }
                assert_eq!(g.remaining(i), 0);
                assert!(!g.run.free[i]);
                advance(&mut g, Controls { interact: true, ..Default::default() }, 1);
                assert!(g.run.free[i], "Failed to sever {}: {:?}", SITES[i].name, g.prompt);
            }
            assert!(g.run.open(site));
            assert_eq!(g.run.town_count(r), 3);
            g.travel(w, SITES[site].pos + Vec2::Y * 4., true);
            let id = g.nearest_boss.unwrap();
            assert_eq!(g.actors[id].kind.name(), WARDENS[r]);
            g.hit_actor(w, id, g.actors[id].max_hp(), true, g.actors[id].head());
            assert!(g.run.free[site]);
            assert_eq!(g.run.ranks[FIRST_RELIC + r], 1);
            assert_eq!(g.run.seals(), k + 1);
            g = Game::new(w, g.run.clone());
        }
        assert_eq!(g.run.towns(), TOWNS);
        assert!(g.run.open(CITADEL));
        g.travel(w, SITES[CITADEL].pos + Vec2::Y * 9., true);
        let id = g.nearest_boss.unwrap();
        assert_eq!(g.actors[id].kind, Kind::Santa);
        let hit = g.actors[id].max_hp() * 0.34;
        for stage in 1..=2 {
            g.hit_actor(w, id, hit, false, g.actors[id].center());
            advance(&mut g, Controls::default(), 1);
            assert_eq!(g.actors[id].phase, stage);
            assert_eq!(g.processions.len(), stage as usize);
        }
        g.hit_actor(w, id, hit, false, g.actors[id].center());
        assert!(g.run.heart.is_some() && !g.run.free[CITADEL]);
        assert!(g.signal == Signal::None);
        let heart = heart_pos(w);
        aim(&mut g, heart);
        advance(&mut g, Controls { aim: true, shot: true, fire: true, ..Default::default() }, 110);
        assert!(g.run.free[CITADEL]);
        assert!(g.signal == Signal::Victory);
        assert!(g.run.free.iter().all(|free| *free));
        let loaded = Game::new(w, g.run.clone());
        assert!(loaded.nearest_boss.is_none());
        assert_eq!(loaded.run.objective(), HOME);
    }
}

// Controller smoke test. No teleports, damage injection, or inventory edits.
// An omniscient navigator picks a route. All movement, shots, kills and
// interactions must go through the same Controls passed in by the desktop.
use glam::IVec2;
use std::{
    cmp::Reverse,
    collections::{BinaryHeap, HashMap},
};
pub(super) fn plot(w: &World, start: Vec2, goal: Vec2, clearance: f32) -> Vec<Vec2> {
    approach(w, start, goal, clearance, false)
}
fn approach(w: &World, start: Vec2, goal: Vec2, clearance: f32, seek: bool) -> Vec<Vec2> {
    // Tight doorways need a finer search than several kilometres of forest.
    // A player against the wall can leave with their actual walking radius,
    // even if the margin we prefer on the open road is unavailable.
    let close = goal.distance(start) < 64.;
    let cell = if close { 0.72 } else { 2.75 };
    let clearance = if close { 0.42_f32.min(clearance) } else { clearance };
    let mut open = BinaryHeap::new();
    let mut path = HashMap::new();
    let position = |x: i32, z: i32| start + IVec2::new(x, z).as_vec2() * cell;
    let score = |x: i32, z: i32| ((position(x, z) - goal).length() * 18. / cell) as i32;
    let passable = |a: Vec2, b: Vec2| {
        let steps = (a.distance(b) / 0.62).ceil() as u32;
        (1..=steps).all(|j| {
            let p = a.lerp(b, j as f32 / steps as f32);
            w.clear(p, clearance.min(0.406 + p.distance(start) * 0.009))
        })
    };
    path.insert((0, 0), (0, 0, 0));
    open.push(Reverse((score(0, 0), 0, 0, 0)));
    let mut best = (0, 0);
    while let Some(Reverse((_, cost, x, z))) = open.pop() {
        if path[&(x, z)].0 < cost {
            continue;
        }
        let p = position(x, z);
        if score(x, z) < score(best.0, best.1) {
            best = (x, z);
        }
        // A guard can fit between the cot and the far wall of a hall.
        // Route through its doors to a firing position. The nearest spot
        // as the crow flies may be on the wrong side of the wall.
        if seek && p.distance(goal) < 10. && w.sight(p, goal) {
            best = (x, z);
            break;
        }
        if (!seek && p.distance(goal) < cell * 1.35) || path.len() > 42_000 {
            break;
        }
        for i in -1..=1 {
            for j in -1..=1 {
                if i == 0 && j == 0 {
                    continue;
                }
                let (nx, nz) = (x + i, z + j);
                let next = position(nx, nz);
                let price = cost + if i * j != 0 { 14 } else { 10 };
                if path.get(&(nx, nz)).is_some_and(|&(c, _, _)| c <= price) || !passable(p, next) {
                    continue;
                }
                path.insert((nx, nz), (price, x, z));
                open.push(Reverse((score(nx, nz) + price, price, nx, nz)));
            }
        }
    }
    let mut trail = vec![];
    let (mut x, mut z) = best;
    while (x, z) != (0, 0) {
        let p = position(x, z);
        if trail.len() > 1 && passable(p, trail[trail.len() - 2]) {
            trail.pop();
        }
        trail.push(p);
        let (_, a, b) = path[&(x, z)];
        x = a;
        z = b;
    }
    trail
}
#[test]
fn journey_from_the_convoy_to_the_throne() {
    let w = world();
    for class in CLASSES {
        // No skills in the first run. The Soldier and Marksman replace
        // the convoy rifle at counters. The Engineer scavenges in the field.
        let mut g = Game::new(w, Run::new(w, class));
        opening::first_orders(&mut g);
        journey(&mut g);

        // Spend the actual campaign earnings at Ivar's counter before
        // taking this character and the purchases into the second war.
        let (gun, armour) = match class {
            Class::Soldier => (4, Armour::Bastion),
            Class::Marksman => (6, Armour::Veil),
            Class::Engineer => (8, Armour::Gunner),
        };
        trade::visit(&mut g, HOME);
        if g.run.offer(gun).price > 0 {
            g.purchase(w, HOME, Stock::Gun(gun)).unwrap();
        }
        g.purchase(w, HOME, Stock::Suit(armour)).unwrap();
        assert!(g.change_armour(armour) && g.run.equip(gun, 0));
        for i in 0..SKILL_COUNT {
            assert!(g.run.can_learn(i));
            g.run.skills[i] = true;
        }
        let run = g.run.reprise(w);
        assert!(run.valid(w) && run.veteran);
        assert_eq!((run.weapon(), run.armour.worn, run.class()), (gun, armour, class));
        assert_eq!(run.level(), g.run.level());
        let mut second = Game::new(w, run);
        journey(&mut second);
        assert!(second.run.level() > g.run.level());
        assert!(second.run.max_hp() > g.run.max_hp());
        assert!(second.run.damage(gun) > g.run.damage(gun));
    }
}
pub(super) fn approach_and_use(g: &mut Game, goal: Vec2, expected: Interaction) {
    let w = world();
    let mut path = plot(w, g.run.pos.flat(), goal, 0.48);
    for _ in 0..1900 {
        let pos = g.run.pos.flat();
        while path.last().is_some_and(|q| q.distance(pos) < 0.6) {
            path.pop();
        }
        let next = if pos.distance(goal) < 4. && w.sight(pos, goal) {
            goal
        } else {
            path.last().copied().unwrap_or(goal)
        };
        let look = vec2(wrap(bearing(next - pos) - g.run.yaw), g.run.pitch + 0.09);
        let use_now = g.interaction(w) == Some(expected) && next == goal;
        g.update(
            w,
            Controls {
                look,
                interact: use_now,
                movement: if use_now { Vec2::ZERO } else { Vec2::Y },
                ..Default::default()
            },
            1. / 50.,
        );
        if use_now {
            return;
        }
    }
    panic!(
        "No approach from {:?} to {goal:?} for {expected:?}, prompt {:?}, signal {:?}",
        g.run.pos, g.prompt, g.signal
    );
}
fn journey(g: &mut Game) {
    let w = world();
    let rune = Interaction::Talk(w.machinist());
    if !g.run.cold_start.complete() {
        approach_and_use(g, ColdStart::Available.target(), rune);
        assert_eq!(g.signal, Signal::Machinist);
        g.signal = Signal::None;
        assert!(g.speak_machinist(w));
        approach_and_use(g, g.run.target(), Interaction::Starter);
        assert_eq!(g.run.cold_start, ColdStart::Recovered);
        approach_and_use(g, g.run.target(), rune);
        assert_eq!(g.signal, Signal::Machinist);
        g.signal = Signal::None;
        assert!(g.speak_machinist(w));
    }
    assert!(g.run.cold_start.complete());
    let class = g.run.class();
    let power = class != Class::Soldier || g.run.veteran;
    let scavenge = class == Class::Engineer && !g.run.veteran;
    let mut recoveries = 0;
    let mode = if g.run.veteran { "NG+" } else { "War" };
    let mut purchases = 0;
    let mut casts = 0;
    let mut steps = 0_u32;
    let mut shots = 0;
    let mut reloads = 0;
    let mut deaths = 0;
    for s in [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17] {
        let site = SITES[s];
        assert!(g.run.open(s));
        if scavenge && s > 1 {
            let level = g.run.gun_levels[g.run.weapon()];
            if SITES[s - 1].kind == SiteKind::Keep {
                let id = FIRST_RELIC + SITES[s - 1].region;
                if g.run.gun_levels[id] > level && g.run.issued(id).pellets == 1 {
                    assert!(g.run.equip(id, 1));
                    g.weapon_changed();
                }
            } else if let Some((index, d)) = g
                .run
                .drops
                .iter()
                .copied()
                .enumerate()
                .filter(|(_, d)| {
                    d.level > level
                        && matches!(d.id, 0 | 4 | 5 | 6 | 8)
                        && d.pos.distance(g.run.pos) < 66.
                        && w.clear(d.pos.flat(), 0.45)
                })
                .max_by_key(|(_, d)| d.level)
            {
                approach_and_use(g, d.pos.flat(), Interaction::Weapon(index));
                assert_eq!(g.run.gun_levels[d.id], d.level);
                assert!(g.run.equip(d.id, 1));
                g.weapon_changed();
                recoveries += 1;
            }
        }
        let weapon = g.run.weapon();
        if let Some((id, bay)) = w.motor_pools.iter().enumerate().find(|(_, bay)| bay.site == s - 1) {
            let shop = w.shop(s - 1).unwrap();
            if !scavenge {
                let offer = g.run.offer(weapon);
                if offer.replacement && offer.level - g.run.gun_levels[weapon] >= 3 {
                    approach_and_use(g, shop.counter().flat(), Interaction::Shop(s - 1));
                    assert_eq!(g.signal, Signal::Shop(s - 1));
                    g.signal = Signal::None;
                    assert_eq!(g.purchase(w, s - 1, Stock::Gun(weapon)), Ok(offer.price));
                    g.weapon_changed();
                    assert_eq!(g.run.gun_levels[weapon], offer.level);
                    purchases += 1;
                }
            }
            approach_and_use(g, bay.pos.flat(), Interaction::Drive(id));
            assert_eq!(g.signal, Signal::Hire(id));
            g.signal = Signal::None;
            assert!(g.hire_machine(w, id, Tier::Rook));
        }
        let mut path = vec![];
        let mut next_target = site.pos;
        let mut last_pos = g.run.pos.flat();
        let mut stuck = 0.;
        let mut stage_steps = 0;

        while !g.run.free[s] {
            let pos = g.run.pos.flat();
            let dist = pos.distance(site.pos);
            let mut ctrl = Controls::default();
            let mut target = None;
            let mut cover_goal = None;
            let mut nearest = f32::MAX;
            let mut threat = f32::MAX;
            for &id in &g.active {
                let a = &g.actors[id];
                if !g.alive(id) || a.kind.passive() {
                    continue;
                }
                let d = a.pos.distance(g.run.pos);
                if a.group.site() == Some(s) && d < nearest {
                    nearest = d;
                    cover_goal = Some(a.pos.flat());
                }
                if (a.group.site() == Some(s) && d < 76.) || (d < 36. && a.aware()) {
                    let score = d + if a.kind.boss() { 11. } else { 0. };
                    if score < threat && w.visible(g.eye(), a.head()) {
                        threat = score;
                        target = Some(a.head());
                    }
                }
            }
            if g.run.heart.is_some() && w.visible(g.eye(), heart_pos(w)) {
                target = Some(heart_pos(w));
                threat = 0.;
            }
            let clear = g.remaining(s) == 0;
            let goal = if dist > 76. || clear { site.pos } else { cover_goal.unwrap_or(site.pos) };
            let seek = target.is_none() && !clear && pos.distance(goal) < 12.;
            if stage_steps == 0 || goal.distance(next_target) > 5.5 || stuck > 0.86 {
                next_target = goal;
                path = approach(w, pos, goal, if dist < 86. { 0.58 } else { 1.12 }, seek);
                stuck = 0.;
            }
            while path.last().is_some_and(|to| {
                pos.distance(*to)
                    < if g.motion.mounted {
                        2.5
                    } else if seek {
                        0.32
                    } else {
                        0.84
                    }
            }) {
                path.pop();
            }
            let dest = path.last().copied().unwrap_or(goal);
            ctrl.interact = g.motion.mounted && (dist < 77. || target.is_some() || stuck > 0.57);
            ctrl.heal = g.run.hp < 52. && g.run.kits > 0;
            let mut go = dest - pos;
            let mut look_point = go.at(0.);
            if let Some(q) = target {
                ctrl.ability = power && !g.motion.mounted && g.run.power.cooldown == 0.;
                ctrl.aim = true;
                ctrl.fire = true;
                ctrl.shot = true;
                look_point = q - g.eye();
                if threat < 59. || g.motion.mounted {
                    go = Vec2::ZERO;
                }

                if g.run.mag[weapon] == 0 && g.hands.reload <= 0. {
                    reloads += 1;
                }
            } else if clear && dist < 4.2 {
                go = Vec2::ZERO;
                look_point = w.ground(site.pos) + Vec3::Y - g.eye();
                ctrl.interact = true;
            } else if g.run.mag[weapon] < g.run.gun().mag * 2 / 5 && dist < 70. {
                ctrl.reload = true;
            }
            let target_yaw = bearing(look_point.flat());
            let target_pitch = look_point.normalize_or_zero().y.asin() - g.hands.recoil;
            ctrl.look = vec2(wrap(target_yaw - g.run.yaw), g.run.pitch - target_pitch) * g.zoom().powf(0.82);
            if go.length_squared() > 0.01 {
                let f = heading(target_yaw);
                let dir = go.normalize();
                ctrl.movement = vec2(dir.dot(f.perp()), dir.dot(f));
                if ctrl.movement.y > 0.98 && g.motion.mounted && go.length() < 7. {
                    ctrl.crouch = true;
                }
                ctrl.sprint = !g.motion.mounted || go.length() > 14.;
            }
            let moving = go.length_squared() > 0.01;
            if stage_steps % 20 == 0 {
                if moving && last_pos.distance(pos) < 0.24 {
                    stuck += 0.4;
                } else {
                    stuck = 0.;
                }
                last_pos = pos;
            }
            if stuck > 0.52 {
                ctrl.jump = true;
                ctrl.interact = g.motion.mounted;
            }
            g.update(w, ctrl, 1. / 50.);
            if ctrl.ability && g.run.power.active > 0. {
                casts += 1;
            }
            shots += g.cues.iter().filter(|c| matches!(c.sound, Sound::Shot(_))).count();
            g.cues.clear();
            if g.signal == Signal::Death {
                deaths += 1;
                eprintln!(
                    "Fell near {} at {:?} from {}. Target {:?}, goal {:?}, next {:?}. {} remaining. Mag {} reserve {}. Nearby {:?}",
                    site.name,
                    pos,
                    g.note,
                    target,
                    goal,
                    dest,
                    g.remaining(s),
                    g.run.mag[weapon],
                    g.run.spare[weapon],
                    g.active
                        .iter()
                        .filter(|&&j| g.alive(j) && g.actors[j].pos.distance(g.run.pos) < 14.)
                        .map(|&j| (g.actors[j].kind, g.actors[j].hp, g.actors[j].pos))
                        .collect::<Vec<_>>()
                );
                assert!(deaths <= 6, "Repeated deaths at {}", site.name);
                g.respawn(w);
                next_target = Vec2::splat(-6800.);
            }
            if g.signal == Signal::Cook {
                g.signal = Signal::None;
            }
            steps += 1;
            stage_steps += 1;
            if stage_steps > 56000 {
                panic!(
                    "stalled at {} pos={pos:?} goal={goal:?} next={dest:?} distance={dist}, moving={moving} vel={:?}, sled={} hp={} mag={} stock={} guards={} prompt={:?} target={target:?}",
                    site.name,
                    g.speed(),
                    g.motion.mounted,
                    g.run.hp,
                    g.run.mag[weapon],
                    g.run.spare[weapon],
                    g.remaining(s),
                    g.prompt
                );
            }
        }
        println!(
            "{class:?} {mode}  {:22}  {:4.0}s   {:.1}km    {} shots   {} deaths   Lv {}  {} XP   {} LV {}   {} scrap",
            site.name,
            stage_steps as f32 / 50.,
            g.run.stats.metres / 1000.,
            shots,
            deaths,
            g.run.level(),
            g.run.xp,
            g.run.gun().name,
            g.run.gun_levels[weapon],
            g.run.scrap
        );
    }
    if scavenge {
        assert_eq!(purchases, 0);
        assert!(recoveries >= 7, "{recoveries} salvaged upgrades");
    } else {
        assert!(purchases >= 8, "{purchases} counter upgrades");
    }
    assert!(steps > 1000 && shots > 150);
    if !g.run.veteran {
        assert!(reloads > 2);
    }
    assert!(!power || casts >= 10);
    assert!(g.signal == Signal::Victory);
    assert!(g.run.free.iter().all(|f| *f));
}

#[test]
fn the_last_bell_survives_a_reload_and_can_resurrect_santa() {
    let w = world();
    let mut g = fresh();
    g.run.free[1..CITADEL].fill(true);
    g.travel(w, SITES[CITADEL].pos + vec2(0., 3.), true);
    let king = g.nearest_boss.unwrap();
    let heart = heart_pos(w);
    let before = g.run.stats.slain;
    g.hit_actor(w, king, g.actors[king].max_hp(), false, g.actors[king].head());
    g.strike_heart(w, 51.);
    g.heartbeat(w, 8.);
    let save = serde_json::to_string(&g.run).unwrap();
    let run: Run = serde_json::from_str(&save).unwrap();
    assert!(run.valid(w));
    assert_eq!(run.heart.unwrap().hp, HEART_HP - 51.);
    assert_eq!(run.heart.unwrap().remaining, HEART_TIME - 8.);
    g = Game::new(w, run);
    assert!(!g.alive(king));
    g.liberate(CITADEL);
    assert!(!g.run.free[CITADEL]);
    g.heartbeat(w, HEART_TIME);
    assert!(g.alive(king) && g.run.heart.is_none());
    assert_eq!(g.run.stats.slain, before);
    g.hit_actor(w, king, g.actors[king].max_hp(), false, g.actors[king].head());
    assert!(g.run.heart.is_some());
    aim(&mut g, heart);
    let seal = point_id(PointKind::Seal(CITADEL));
    assert_eq!(g.interaction(w), Some(Interaction::Point(seal)));
    advance(&mut g, Controls { interact: true, ..Default::default() }, 1);
    assert!(g.run.heart.is_none() && g.run.free[CITADEL]);
    assert!(g.signal == Signal::Victory);
    assert_eq!(g.run.stats.slain, before + 1);
    assert!(g.run.valid(w));
}
