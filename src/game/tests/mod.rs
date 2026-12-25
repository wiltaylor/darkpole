use super::*;
use crate::save;
use std::f32::consts::PI;
mod campaign;
mod fittings;
mod legends;
mod levels;
mod opening;
mod quests;
mod snowmobile;
mod stealth;
mod support;
mod trade;
mod warbands;
mod weapons;
use crate::world::test_world as world;
fn fresh() -> Game {
    Game::new(world(), Run::outfitted(world(), Class::Soldier))
}
// Fixture for tests that start on the road. Rental and eligibility are
// exercised separately via the physical bays and the campaign navigator.
fn riding(g: &mut Game, tier: Tier) {
    g.run.cold_start = ColdStart::Complete;
    g.run.xp = g.run.xp.max((tier.specs().level - 1) * XP_PER_LEVEL);
    g.run.snowmobiles[0] = Snowmobile::Riding;
    g.run.fleet[0] = Machine::new(tier);
    g.motion.mounted = true;
}
fn advance(g: &mut Game, mut controls: Controls, frames: usize) {
    for _ in 0..frames {
        g.update(world(), controls, 1. / 60.);
        controls = controls.held();
        g.cues.clear();
    }
}
fn aim(g: &mut Game, at: Vec3) {
    let d = (at - g.eye()).normalize();
    g.run.yaw = bearing(d.flat());
    g.run.pitch = d.y.asin() - g.hands.recoil;
}
fn point_id(kind: PointKind) -> usize {
    world().points.iter().position(|p| p.kind == kind).unwrap()
}

#[test]
fn free_city_and_contiguous_frontier() {
    let w = world();
    let g = fresh();
    assert_eq!(g.site, Some(HOME));
    assert_eq!(g.run.free.iter().filter(|s| **s).count(), 1);
    assert_eq!(g.run.objective(), 1);
    assert!(w.clear(g.run.pos.flat(), 0.89));
    assert!(w.allies.len() >= 5);
    eprintln!(
        "Fixed seed world with {} camps, {} outposts, {} lookouts, {} relics and {} initial actors",
        w.camps.len(),
        w.posts.len(),
        w.points.iter().filter(|p| p.kind == PointKind::Ladder).count(),
        w.points.iter().filter(|p| p.kind == PointKind::Relic).count(),
        g.actors.len()
    );
    assert!(w.camps.len() >= 75);
    assert!(w.posts.len() >= 75);
    assert_eq!(SITES.iter().filter(|s| s.kind == SiteKind::Town).count(), TOWNS);
    for region_id in 0..4 {
        assert!(towns(region_id).all(|i| g.run.open(i) && SITES[i].region == region_id));
        assert!(!g.run.open(keep(region_id)));
    }
    assert!(!g.run.open(CITADEL));
    for (i, s) in SITES.iter().enumerate().skip(1) {
        assert!(w.clear(s.pos, 0.74), "{} bell unreachable", s.name);
        assert!(g.remaining(i) >= 4);
        if s.kind == SiteKind::Town {
            let (_, p) = w.alarm(i).unwrap();
            assert!(w.clear(p.pos.flat(), 0.5), "{} horn in structure", s.name);
        }
    }
    for a in &g.actors {
        assert!(w.clear(a.pos.flat(), a.kind.radius() - 0.05), "{:?} stuck at {:?}", a.kind, a.pos);
    }
}
#[test]
fn player_sprints_jumps_rides_and_cannot_pass_walls() {
    let w = world();
    let mut g = fresh();
    let start = g.run.pos;
    advance(&mut g, Controls { movement: Vec2::Y, sprint: true, ..Default::default() }, 180);
    assert!(start.z - g.run.pos.z > 26.);
    assert!(g.motion.stamina < 80.);
    advance(&mut g, Controls { jump: true, ..Default::default() }, 19);
    assert!(g.motion.air);
    assert!(g.run.pos.y > w.height(g.run.pos.flat()) + 1.);
    advance(&mut g, Controls::default(), 61);
    assert!(!g.motion.air);
    riding(&mut g, Tier::Harrier);
    advance(&mut g, Controls { movement: Vec2::Y, ..Default::default() }, 90);
    assert!(g.motion.mounted && g.speed() > 29.);
    assert!(g.run.pos.z < SITES[0].pos.y - 47.);
    g.travel(w, SITES[0].pos + vec2(21., -40.), false);
    let z = g.run.pos.z;
    riding(&mut g, Tier::Harrier);
    advance(&mut g, Controls { movement: Vec2::Y, sprint: true, ..Default::default() }, 111);
    assert!((z - g.run.pos.z) < 7.);
    assert!(g.run.machine().unwrap().hp < Tier::Harrier.specs().hull as f32);
    assert!(w.clear(g.run.pos.flat(), 0.71));
    assert!(!w.sight(SITES[0].pos + vec2(21., -40.), SITES[0].pos + vec2(21., -62.)));
}
#[test]
fn pilot_glides_and_lands() {
    let mut g = fresh();
    g.run.pos.y += 31.;
    g.motion.air = true;
    advance(&mut g, Controls { jump: true, ..Default::default() }, 120);
    assert!(g.motion.gliding && g.run.pos.y > 90.);
    // The new outcrops can change which side of a ridge we clear.
    // Bound the descent even if the glider sails into the lower valley.
    for _ in 0..24 {
        if !g.motion.air {
            break;
        }
        advance(&mut g, Controls::default(), 60);
    }
    assert!(
        !g.motion.air && !g.motion.gliding,
        "At {:?} terrain {}, vy {}, gliding {}",
        g.run.pos,
        world().height(g.run.pos.flat()),
        g.motion.velocity.y,
        g.motion.gliding
    );
    assert!(g.run.hp > 0.);
}
#[test]
fn scope_marks_and_correct_hit_is_registered() {
    let w = world();
    let mut g = fresh();
    g.actors.clear();
    let p = g.run.pos - Vec3::Z * 12.;
    let mut a = Actor::new(Kind::Thrall, Group::Patrol, p, &mut g.rng);
    a.yaw = PI;
    g.actors.push(a);
    g.scan(w);
    let head = g.actors[0].head();
    aim(&mut g, head);
    advance(&mut g, Controls { scope: true, ..Default::default() }, 15);
    assert!(g.actors[0].tagged > 43.);
    advance(&mut g, Controls { aim: true, ..Default::default() }, 28);
    advance(&mut g, Controls { aim: true, fire: true, shot: true, ..Default::default() }, 1);
    assert!(g.headshot);
    assert!(g.actors[0].hp < 29.);
    assert_eq!(g.run.mag[0], 29);
    advance(&mut g, Controls { aim: true, fire: true, ..Default::default() }, 10);
    assert_eq!(g.run.stats.slain, 1);
    assert!(g.actors[0].hp == 0.);
    advance(&mut g, Controls { reload: true, ..Default::default() }, 120);
    assert_eq!(g.run.mag[0], 30);
    assert_eq!(g.run.spare[0], 178);
}
#[test]
fn garrison_alarm_and_sabotage_persist_across_loads() {
    for sneak in [false, true] {
        let w = world();
        let mut g = fresh();
        let site = 1;
        let (alarm, horn) = w.alarm(site).unwrap();
        g.travel(w, horn.pos.flat() + Vec2::Y * 1.71, false);
        let n = g.remaining(site);
        if sneak {
            aim(&mut g, horn.pos + Vec3::Y * 1.45);
            advance(&mut g, Controls { interact: true, ..Default::default() }, 1);
            assert!(g.run.used.contains(&alarm));
            assert_eq!(g.run.stats.alarms, 1);
        }
        g.noise(g.run.pos.flat(), 90.);
        g.motion.shield = 20.;
        advance(&mut g, Controls::default(), 462);
        let total = if sneak { n } else { n + 3 };
        assert_eq!(g.remaining(site), total);
        assert_eq!(g.run.raised.contains(&alarm), !sneak);
        let loaded = Game::new(w, g.run.clone());
        assert_eq!(loaded.remaining(site), total);
        assert_eq!(
            loaded.run.resistance[site],
            if sneak { Resistance::Alerted } else { Resistance::Reinforced }
        );
        assert!(loaded.run.used.contains(&alarm));
    }
}
#[test]
fn buying_slot_swaps_skill_gates_upgrades_and_recipes() {
    let w = world();
    let mut run = Run::outfitted(w, Class::Soldier);
    assert!(!run.equip(7, 1));
    assert!(!run.equip(FIRST_RELIC, 3));
    assert!(!run.can_learn(0));
    run.xp = 520;
    assert!(run.can_learn(0));
    assert!(!run.can_learn(1));
    run.skills[0] = true;
    assert!(run.can_learn(1));
    run.skills[1] = true;
    assert_eq!(run.points(), 0);
    run.scrap = 500;
    assert!(!run.equip(7, 1));
    let mut g = Game::new(w, run);
    trade::visit(&mut g, HOME);
    assert!(g.purchase(w, HOME, Stock::Gun(7)).is_err());
    g.run.xp = 11 * XP_PER_LEVEL;
    let price = g.run.offer(7).price;
    assert_eq!(g.purchase(w, HOME, Stock::Gun(7)), Ok(price));
    let mut run = g.run;
    assert!(run.equip(7, 1));
    assert_eq!(run.scrap, 500 - price);
    assert!(run.equip(7, 0));
    assert_eq!(run.slots, [7, 0, 2, 3].map(Some));
    assert_eq!(run.scrap, 500 - price);
    let amount = run.damage(7);
    assert!(!run.upgrade(7));
    run.hides = 3;
    assert!(run.upgrade(7));
    assert!(run.upgrade(7));
    assert!(!run.upgrade(7));
    assert_eq!(run.hides, 0);
    assert!(run.damage(7) > amount * 1.33);
    run.hp = 15.;
    run.herbs = 10;
    run.meat = 6;
    run.kits = 0;
    for i in 0..RECIPES.len() {
        assert!(run.cook(i));
    }
    assert!(run.broth > 0. && run.stew > 0. && run.tea > 0.);
    assert_eq!(run.hp, 162.); // Level twelve coat and a hot broth.
    assert_eq!(run.kits, 3);
    assert_eq!(run.meat, 0);
    assert!(!run.cook(3));
}
#[test]
fn hunt_harvest_and_open_cooking_menu() {
    let w = world();
    let mut g = fresh();
    let id = g.actors.iter().position(|a| a.kind == Kind::Stag).unwrap();
    let loc = g.actors[id].pos;
    g.travel(w, loc.flat() + vec2(2., 0.), false);
    g.run.selected = 3;
    let aim_at = g.actors[id].center();
    aim(&mut g, aim_at);
    advance(&mut g, Controls { shot: true, ..Default::default() }, 1);
    assert!(g.actors[id].hp <= 0.);
    advance(&mut g, Controls { interact: true, ..Default::default() }, 1);
    assert_eq!(g.run.stats.harvested, 1);
    assert_eq!(g.run.hides, 2);
    let p = w.points[point_id(PointKind::Fire)].pos;
    g.travel(w, p.flat() + vec2(2.3, 0.), false);
    aim(&mut g, p + Vec3::Y);
    advance(&mut g, Controls { interact: true, ..Default::default() }, 1);
    assert!(g.signal == Signal::Cook);
    assert!(g.run.cook(2));
    assert_eq!(g.run.max_hp(), 140.);
}
#[test]
fn lethal_damage_respawn_and_save_recovery() {
    let w = world();
    let mut g = fresh();
    g.motion.shield = 0.;
    g.run.free[1] = true;
    g.run.pos = w.ground(SITES[1].pos + Vec2::Y * 66.);
    g.damage(171., g.run.pos, "Ice");
    advance(&mut g, Controls::default(), 1);
    assert!(g.signal == Signal::Death);
    assert_eq!(g.run.stats.deaths, 1);
    let dir = std::env::temp_dir().join(format!("darkpole-{}-save-test", std::process::id()));
    save::write_run(&dir, &g.run, w).unwrap();
    let loaded = save::read_slot(&dir, w).run.unwrap();
    let mut g = Game::new(w, loaded);
    assert_eq!(g.site, Some(1));
    assert_eq!(g.run.hp, g.run.max_hp());
    g.run.scrap += 777;
    save::write_run(&dir, &g.run, w).unwrap();
    assert_eq!(save::read_slot(&dir, w).run.unwrap().scrap, g.run.scrap);
    std::fs::write(dir.join("campaign.json"), b"{partial").unwrap();
    let backup = save::read_slot(&dir, w).run.expect("backup should survive");
    assert_eq!(backup.scrap + 777, g.run.scrap);
    let mut impossible = g.run.clone();
    impossible.mag[0] = u16::MAX;
    std::fs::write(dir.join("campaign.json"), serde_json::to_vec(&impossible).unwrap()).unwrap();
    assert_eq!(save::read_slot(&dir, w).run.unwrap().scrap, backup.scrap);
    assert!(save::write_run(&dir, &impossible, w).is_err());
    save::write_run(&dir, &g.run, w).unwrap();
    std::fs::remove_file(dir.join("campaign.json")).unwrap();
    assert_eq!(save::read_slot(&dir, w).run.unwrap().scrap, backup.scrap);
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn sled_keeps_ground_contact_in_the_white_spine() {
    let w = world();
    for hz in [50, 100, 180] {
        let mut g = fresh();
        let p = vec2(-1612., -1482.);
        g.travel(w, p, false);
        g.run.yaw = bearing(vec2(72., -88.));
        riding(&mut g, Tier::Reaver);
        let mut ctrl = Controls { movement: Vec2::Y, ..Default::default() };
        for _ in 0..hz * 5 {
            g.update(w, ctrl, 1. / hz as f32);
            ctrl = ctrl.held();
            assert!(g.run.hp >= 99.9 && g.signal == Signal::None);
            assert!(!g.motion.air, "Sled left ground at {:?}", g.run.pos);
        }
        assert!(g.run.stats.metres > 75.);
    }
}
#[test]
fn town_and_wilderness_halls_can_be_entered_from_both_ends() {
    let w = world();
    let mut halls = 0;
    for prop in w.tiles.iter().flat_map(|t| &t.props).filter(|p| p.model == Model::Hall) {
        let pos = prop.pos.flat();
        let z = heading(prop.yaw);
        let x = z.perp();
        for side in [-1., 1.] {
            let entry = pos + z * side * 5.2;
            assert!(w.sight(entry, pos), "Blocked doorway at {:?}", entry);
            assert!(!w.sight(pos, pos + x * side * 5.7), "Missing wall at {:?}", pos);
            for j in 0..21 {
                let q = pos + z * side * (j as f32 / 4.);
                assert!(w.clear(q, 0.52), "Blocked hall floor at {:?}", q);
            }
        }
        assert!(w.near_points(pos, 4.).any(|(_, p)| p.kind == PointKind::Cache));
        halls += 1;
    }
    assert_eq!(halls, TOWNS * 2 + 1);
}
#[test]
fn every_lookout_has_a_working_ladder_and_launch_point() {
    let w = world();
    let mut g = fresh();
    let mut count = 0;
    for (id, pt) in w.points.iter().enumerate().filter(|(_, p)| p.kind == PointKind::Ladder) {
        count += 1;
        let fwd = heading(pt.yaw);
        let q = pt.pos.flat() - fwd;
        g.travel(w, q, false);
        aim(&mut g, pt.pos + Vec3::Y * 1.43);
        assert_eq!(g.interaction(w), Some(Interaction::Point(id)), "Ladder blocked at {:?}", pt.pos);
        advance(&mut g, Controls { interact: true, ..Default::default() }, 1);
        assert!(g.run.discovered.contains(&id));
        assert!((g.run.pos.y - w.height(g.run.pos.flat()) - DECK).abs() < 0.05);
        advance(&mut g, Controls { jump: true, movement: Vec2::Y, ..Default::default() }, 30);
        advance(&mut g, Controls { jump: true, movement: Vec2::Y, ..Default::default() }, 10);
        assert!(g.motion.gliding, "Failed to glide from {:?}", pt.pos);
    }
    assert!(count >= SITE_COUNT);
}

#[test]
fn burn_uses_game_time_independent_of_update_rate() {
    let w = world();
    for hz in [50, 60, 90, 100, 144, 240, 480] {
        let mut g = fresh();
        let mut brute = Actor::new(Kind::Brute, Group::Patrol, g.run.pos + Vec3::X * 3., &mut g.rng);
        brute.burn = 3.8;
        g.actors = vec![brute];
        g.scan(w);
        for _ in 0..hz * 4 {
            g.update(w, Controls::default(), 1. / hz as f32);
        }
        assert_eq!(g.actors[0].hp, Kind::Brute.hp() - 19. * 9., "{hz} Hz");
    }
}
#[test]
fn both_townsfolk_appear_only_after_liberation() {
    let w = world();
    let mut g = fresh();
    let townsfolk = w.allies.iter().enumerate().filter(|(_, a)| a.site != HOME);
    assert_eq!(townsfolk.clone().count(), TOWNS * 2);
    for (id, a) in townsfolk.clone() {
        let p = a.pos + (a.pos - SITES[a.site].pos).normalize() * 2.12;
        g.travel(w, p, true);
        aim(&mut g, w.ground(a.pos) + Vec3::Y * 1.56);
        assert!(!g.run.free[a.site]);
        assert_ne!(g.interaction(w), Some(Interaction::Talk(id)));
    }
    for n in 0..TOWNS {
        g.liberate(town_site(n));
    }
    for (id, a) in townsfolk {
        let p = a.pos + (a.pos - SITES[a.site].pos).normalize() * 2.12;
        g.travel(w, p, true);
        aim(&mut g, w.ground(a.pos) + Vec3::Y * 1.56);
        assert_eq!(g.interaction(w), Some(Interaction::Talk(id)), "{} in {}", a.name, SITES[a.site].name);
        advance(&mut g, Controls { interact: true, ..Default::default() }, 1);
        assert_eq!(g.dialogue.as_ref().unwrap().line, a.line);
        let (alarm, _) = w.alarm(a.site).unwrap();
        g.cut_alarm(a.site, alarm);
        assert!(!g.run.used.contains(&alarm));
    }
    assert_eq!(g.run.towns(), TOWNS);
}
#[test]
fn checkpoint_and_scoped_jump_from_lookout() {
    let w = world();
    let mut g = fresh();
    let id = point_id(PointKind::Ladder);
    let pt = w.points[id];
    g.travel(w, pt.pos.flat() - heading(pt.yaw), false);
    aim(&mut g, pt.pos + Vec3::Y * 1.2);
    advance(&mut g, Controls { interact: true, ..Default::default() }, 1);
    let mut restored = Game::new(w, g.run.clone());
    assert!(restored.run.pos.distance(g.run.pos) < 0.01);
    advance(&mut restored, Controls { scope: true, jump: true, ..Default::default() }, 24);
    assert!(restored.zoom() > 3.);
    advance(&mut restored, Controls { scope: true, jump: true, ..Default::default() }, 1);
    assert!(restored.motion.gliding);
    assert_eq!(restored.zoom(), 1.);
}
mod scouts;

#[test]
fn sled_ram_is_swept_and_costs_momentum() {
    for hz in [50, 100, 240] {
        let w = world();
        let mut g = fresh();
        let p = SITES[HOME].pos - Vec2::Y * 8.;
        g.actors = vec![Actor::new(Kind::Thrall, Group::Patrol, w.ground(p), &mut g.rng)];
        g.scan(w);
        riding(&mut g, Tier::Rook);
        let mut controls = Controls { movement: Vec2::Y, sprint: true, ..Default::default() };
        for _ in 0..hz * 2 {
            let before = g.speed();
            g.update(w, controls, 1. / hz as f32);
            controls = controls.held();
            if !g.actors[0].alive() {
                assert!(g.speed() < before * 0.66);
                assert!(g.motion.collision > 0.);
                break;
            }
        }
        assert!(!g.actors[0].alive());
        assert_eq!(g.run.stats.stealth, 0);
        assert!(g.tracks.len() > 20);
    }
}

#[test]
fn the_black_sleigh_commits_to_a_lane_and_strikes_at_most_once() {
    let w = world();
    for hz in [50, 100, 240] {
        for dodge in [false, true] {
            let mut g = fresh();
            let p = g.run.pos.flat();
            g.motion.shield = 0.;
            g.call_sleigh(p + Vec2::Y * 10.);
            assert!(g.processions[0].threatened(p));
            for _ in 0..hz * 2 {
                g.race_sleighs(w, 1. / hz as f32);
            }
            assert_eq!(g.run.hp, 100., "No damage during windup");
            if dodge {
                g.run.pos = w.ground(p + Vec2::X * 2.87);
            }
            for _ in 0..hz * 4 {
                g.race_sleighs(w, 1. / hz as f32);
            }
            assert_eq!(g.run.hp, if dodge { 100. } else { 57. });
            assert!(g.processions.is_empty());
        }
    }
}

#[test]
fn restoring_a_checkpoint_does_not_resupply() {
    let w = world();
    let mut g = fresh();
    g.run.seconds = 90.;
    for i in [HOME, 2, 5, 10, 15] {
        g.run.free[i] = true;
        g.travel(w, SITES[i].pos + Vec2::Y * 4., true);
        g.run.mag[0] = 11;
        g.run.spare[0] = 87;
        g.run.grenades = 1;
        g.run.kits = 2;
        g.run.hp = 72.;
        g.run.tea = 183.42;
        let saved = g.run.clone();
        g = Game::new(w, saved.clone());
        assert_eq!(g.site, Some(i));
        assert_eq!(g.run.pos, saved.pos);
        assert_eq!(g.run.mag, saved.mag);
        assert_eq!(g.run.spare, saved.spare);
        assert_eq!(g.run.grenades, saved.grenades);
        assert_eq!(g.run.kits, saved.kits);
        assert_eq!(g.run.hp, saved.hp);
        assert_eq!(g.run.tea, saved.tea);
    }
}

#[test]
fn sniper_range_marks_expire_and_keepers_deflect_distant_rounds() {
    let w = world();
    let mut g = fresh();
    // A long firing lane above the landscape isolates scope and hit tests.
    g.run.pos = vec3(0., 690., 470.);
    let p = g.run.pos - Vec3::Z * 463.;
    let mut target = Actor::new(Kind::Huntsman, Group::Patrol, p, &mut g.rng);
    target.yaw = PI;
    g.actors = vec![target];
    g.scan(w);
    let skull = g.actors[0].head();
    aim(&mut g, skull);
    g.weapons(w, Controls { scope: true, ..Default::default() }, 0.02);
    assert!(g.actors[0].tagged > 45.);
    assert!(g.warded(0));
    g.run.acquire(6, 7);
    g.run.slots[0] = Some(6);
    g.hands.ads = 1.;
    g.weapons(w, Controls { shot: true, aim: true, ..Default::default() }, 0.02);
    assert_eq!(g.run.mag[6], 4);
    assert_ne!(g.actors[0].flash, 0.);
    assert_eq!(g.actors[0].hp, Kind::Huntsman.hp());
    g.actors[0].tagged = 0.5;
    for _ in 0..30 {
        g.think(w, 0.02);
    }
    assert_eq!(g.actors[0].tagged, 0.);
    assert_eq!(g.actors[0].flash, 0.);
    g.actors[0].kind = Kind::Brute;
    g.actors[0].level = 7;
    g.actors[0].hp = g.actors[0].max_hp();
    let body = g.actors[0].center();
    g.hands.recoil = 0.;
    aim(&mut g, body);
    g.hands.cooldown = 0.;
    g.weapons(w, Controls { shot: true, aim: true, ..Default::default() }, 0.02);
    assert!(g.actors[0].alive() && g.actors[0].hp < g.actors[0].max_hp());
    assert!(g.actors[0].aware());
    for _ in 0..16 {
        g.think(w, 0.02);
    }
    assert!(g.actors[0].moving);
    g.actors[0].kind = Kind::Huntsman;
    // The target descended to the terrain as it walked towards us. A
    // glider can be inside the horizontal radius yet still above the ward.
    let p = g.actors[0].pos;
    g.run.pos = p + Vec3::Z * 84. + Vec3::Y * 84.;
    assert!(g.warded(0));
    g.scan(w);
    assert_eq!(g.nearest_boss, None);
    g.run.pos.y = p.y;
    assert!(!g.warded(0));
    g.scan(w);
    assert_eq!(g.nearest_boss, Some(0));
    let before = g.actors[0].hp;
    g.hit_actor(w, 0, 5., false, p);
    assert_eq!(g.actors[0].hp, before - 5.);
}

#[test]
fn a_letter_changes_yrsas_story_at_home() {
    let w = world();
    let mut g = fresh();
    let hal = g.actors.iter().find(|a| a.hal).unwrap();
    assert_eq!(hal.group, Group::Guard(1));
    assert_eq!(g.actors.iter().filter(|a| a.hal).count(), 1);
    let talk = |g: &mut Game| {
        g.travel(w, w.allies[0].pos + Vec2::Y * 1.33, false);
        g.update_interactions(w, true);
        g.dialogue.as_ref().unwrap().line.clone()
    };
    assert_eq!(talk(&mut g), w.allies[0].line);
    g.run.used.insert(w.letters[0]);
    assert!(talk(&mut g).contains("Hal"));
    g.run.free[1] = true;
    assert!(talk(&mut g).contains("bringing him home"));
}

#[test]
fn grenade_can_be_aimed_tapped_or_canceled_before_release() {
    for hz in [30, 60, 137] {
        let mut g = fresh();
        let held = Controls { grenade: true, hold_grenade: true, ..Default::default() };
        let dt = 1. / hz as f32;
        g.weapons(world(), held, dt);
        for _ in 0..hz * 2 {
            g.weapons(world(), held.held(), dt);
        }
        assert_eq!(g.run.grenades, 3);
        assert_eq!(g.hands.throw, PIN);
        assert!(g.projectiles.is_empty());
        g.run.pitch = 0.47;
        let expected = g.grenade(world());
        for _ in 0..hz {
            g.weapons(world(), Controls::default(), dt);
        }
        assert_eq!(g.projectiles.len(), 1);
        assert_eq!(g.projectiles[0].velocity, expected.velocity);
        assert_eq!(g.run.grenades, 2);
        g.weapons(world(), Controls { grenade: true, ..Default::default() }, dt);
        for _ in 0..hz {
            g.weapons(world(), Controls::default(), dt);
        }
        assert_eq!(g.run.grenades, 1);
        assert_eq!(g.projectiles.len(), 2);
        g.weapons(world(), held, dt);
        riding(&mut g, Tier::Rook);
        g.weapons(world(), held.held(), dt);
        assert_eq!(g.hands.throw, 0.);
        assert_eq!(g.run.grenades, 1);
    }
}

#[test]
fn four_regional_specialists_have_different_counters() {
    let w = world();
    let mut g = fresh();
    for (r, &kind) in SPECIALISTS.iter().enumerate() {
        assert!(g.actors.iter().any(|a| a.group.site() == Some(keep(r)) && a.kind == kind));
    }
    let p = g.run.pos - Vec3::Z * 11.;
    g.actors.clear();
    for k in SPECIALISTS {
        let mut a = Actor::new(k, Group::Patrol, p, &mut g.rng);
        a.yaw = PI;
        a.wake(g.run.pos.flat());
        g.actors.push(a);
    }
    g.scan(w);
    g.attack(w, 0);
    assert_eq!(g.projectiles.len(), 3);
    assert!(g.projectiles.iter().all(|p| p.kind == Missile::Saw));
    g.projectiles.clear();
    g.actors[0].pos.x += 3.;
    g.actors[2].pos.x -= 2.;
    g.actors[3].pos.z -= 1.;
    for front in [true, false] {
        let hp = g.actors[1].hp;
        g.actors[1].yaw = if front { PI } else { 0. };
        g.hands = Hands { ads: 1., ..Default::default() };
        let pos = g.actors[1].center();
        aim(&mut g, pos);
        g.weapons(w, Controls { aim: true, shot: true, ..Default::default() }, 1. / 60.);
        assert_eq!(g.deflected > 0., front);
        let damage = hp - g.actors[1].hp;
        assert!(if front { damage > 4. && damage < 6. } else { damage > 25. });
    }
    let before = g.actors[1].hp;
    g.actors[3].hp = 15.;
    g.attack(w, 3);
    assert!(g.actors[1].hp > before);
    assert_eq!(g.actors[3].hp, 15.);
    let pos = g.actors[2].center();
    g.hit_actor(w, 2, 300., false, pos);
    assert_eq!(g.projectiles.len(), 1);
    assert_eq!(g.projectiles[0].kind, Missile::Grenade);
    let before = g.actors[1].hp;
    for _ in 0..60 {
        g.physics(w, 1. / 60.);
    }
    assert_eq!(g.actors[1].hp, before);
    for _ in 0..10 {
        g.physics(w, 1. / 60.);
    }
    assert!(g.actors[1].hp < before);
    assert!(!g.actors[3].alive());
}

#[test]
fn a_bound_bell_reveals_only_its_own_living_defenders() {
    let w = world();
    let mut g = fresh();
    let id = point_id(PointKind::Seal(1));
    let bell = w.points[id];
    g.travel(w, bell.pos.flat() - heading(bell.yaw) * 3.65, false);
    g.run.yaw = bell.yaw;
    assert_eq!(g.interaction(w), Some(Interaction::Point(id)));
    g.update_interactions(w, true);
    assert!(!g.run.free[1]);
    assert_eq!(g.remaining(1), 6);
    let mut revealed = 0;
    for a in &g.actors {
        let bound = a.group.site() == Some(1) && a.alive();
        assert_eq!(a.tagged > 0., bound);
        if bound {
            assert_eq!(a.tagged, 24.);
            assert!(!a.aware());
            revealed += 1;
        }
    }
    assert_eq!(revealed, g.remaining(1));
    assert_eq!(g.run.stats.alarms, 0);
    assert!(!g.danger());
}
#[test]
fn town_gates_block_fire_at_the_footing_and_above_the_lane() {
    let w = world();
    let mut count = 0;
    for arch in w.tiles.iter().flat_map(|t| &t.props).filter(|p| matches!(p.model, Model::Arch | Model::Gate)) {
        let x = Vec2::from_angle(arch.yaw);
        let z = x.perp().at(0.);
        let gate = arch.model == Model::Gate;
        let span = if gate { 5.6 } else { 3.3 };
        let dx = arch.scale.x * (span - 1.59);
        let across = |xoff: f32, y: f32| {
            let c = arch.pos + (x * xoff).at(y);
            w.visible(c - z * 3., c + z * 3.)
        };
        assert!(across(0., 1.68));
        assert!(!across(dx, 0.88) && !across(-dx, 0.88));
        assert!(!across(0., arch.scale.y * if gate { 11.5 } else { 6.8 }));
        count += 1;
    }
    assert!(count >= TOWNS);
}

#[test]
fn rangers_and_thralls_can_navigate_all_halls() {
    let w = world();
    for h in w.tiles.iter().flat_map(|t| &t.props).filter(|p| p.model == Model::Hall) {
        for side in [-1., 1.] {
            let f = heading(h.yaw) * side;
            let start = h.pos.flat() - f * 2.3;
            let goal = h.pos.flat() + f * 6.32;
            let trail = ai::route(w, start, goal, 0.38);
            assert!(
                trail.first().is_some_and(|q| q.distance(goal) < 1.43),
                "Hall {:?} to {goal:?}, trail={trail:?}",
                h.pos
            );
        }
    }
    let start = vec2(1509.944, 764.2676);
    let goal = vec2(1506., 760.);
    let trail = ai::route(w, start, goal, 0.38);
    assert!(trail.first().is_some_and(|q| q.distance(goal) < 1.43), "Trapped next to a cot. Route {trail:?}");
}
mod hunting;
mod tithe;

#[test]
fn each_wind_lookout_lifts_a_glider_and_allows_a_controlled_dive() {
    let w = world();
    let mut g = fresh();
    let mut launches = 0;
    for (id, pt) in w.points.iter().enumerate().filter(|(_, p)| p.kind == PointKind::Ladder) {
        g.travel(w, pt.pos.flat() - heading(pt.yaw), false);
        aim(&mut g, pt.pos + Vec3::Y * 1.4);
        let use_key = Controls { interact: true, ..Default::default() };
        advance(&mut g, use_key, 1);
        assert_eq!(g.interaction(w), Some(Interaction::Launch), "Lookout {id}");
        let top = g.run.pos;
        advance(&mut g, use_key, 1);
        assert!(g.motion.air && g.motion.gliding);
        advance(&mut g, Controls::default(), 175);
        assert!(g.run.pos.y > top.y + 66., "Lookout {id}");
        assert!(g.run.pos.flat().distance(top.flat()) > 53.);
        assert!(g.interaction(w).is_none());
        let glide = g.motion.velocity.y;
        advance(&mut g, Controls { sprint: true, ..Default::default() }, 64);
        assert!(g.motion.gliding && g.speed() > 36.);
        assert!(g.motion.velocity.y < glide - 9.);
        advance(&mut g, Controls::default(), 45);
        assert!((g.motion.velocity.y - glide).abs() < 0.01);
        advance(&mut g, Controls { jump: true, ..Default::default() }, 1);
        assert!(g.motion.air && !g.motion.gliding);
        advance(&mut g, Controls { jump: true, ..Default::default() }, 1);
        assert!(g.motion.gliding);
        launches += 1;
    }
    assert_eq!(launches, 35);
}

#[test]
fn all_five_strongholds_intercept_shots_across_the_upper_tower() {
    let w = world();
    let mut found = vec![];
    for building in w.tiles.iter().flat_map(|t| &t.props) {
        if let Model::Sanctum(site) = building.model {
            let across = heading(building.yaw).at(0.) * 18. * building.scale.z;
            let p = building.pos + Vec3::Y * 24. * building.scale.y;
            assert!(!w.visible(p - across, p + across));
            assert!(SITES[site].boss().is_some());
            found.push(site);
        }
    }
    found.sort_unstable();
    assert_eq!(found, [4, 8, 12, 16, CITADEL]);
}

#[test]
fn high_flyovers_preserve_stealth_supplies_and_waypoints() {
    let w = world();
    let mut g = fresh();
    let camp = w.camps[0];
    let p = w.ground(camp);
    g.run.waypoint = Some(Waypoint::Pin(camp));
    g.actors = vec![Actor::new(Kind::Musketeer, Group::Patrol, p, &mut g.rng)];
    g.run.pos = p + Vec3::Y * 100.;
    g.motion.air = true;
    g.motion.gliding = true;
    g.scan(w);
    for _ in 0..60 {
        g.think(w, 1. / 60.);
    }
    assert!(!g.run.camps.contains(&0));
    assert!(!g.danger() && !g.actors[0].aware());
    assert_eq!(g.run.waypoint, Some(Waypoint::Pin(camp)));
    g.run.pos = w.ground(SITES[HOME].pos) + Vec3::Y * 100.;
    g.run.hp = 57.;
    g.scan(w);
    assert!(g.site.is_none());
    assert_eq!(g.run.hp, 57.);
    g.run.pos.y -= 100.;
    g.scan(w);
    assert_eq!(g.site, Some(HOME));
    assert!(g.run.hp > 57.);
    g.run.pos = p;
    g.scan(w);
    assert!(g.run.camps.contains(&0));
    assert_eq!(g.run.waypoint, None);
}
