use super::campaign::approach_and_use;
use super::*;
use Opening::*;

fn reload(g: &mut Game) {
    let bytes = serde_json::to_vec(&g.run).unwrap();
    let restored: Run = serde_json::from_slice(&bytes).unwrap();
    assert!(restored.valid(world()), "invalid save at {:?}", g.run.opening);
    let phase = g.run.opening;
    *g = Game::new(world(), restored);
    assert_eq!(g.run.opening, phase);
}

fn launch(class: Class) -> Game {
    Game::new(world(), Run::new(world(), class))
}

// Drive the existing input path. No damage injection or warping between
// objectives. The campaign navigator continues from here to the throne.
fn fire_at_nearest(g: &mut Game) {
    let id = g.nearest_raider().expect("each ambush has live opponents");
    let delta = g.actors[id].head() - g.eye();
    let pitch = delta.normalize().y.asin() - g.hands.recoil;
    let look = vec2(wrap(bearing(delta.flat()) - g.run.yaw), g.run.pitch - pitch) * g.zoom().powf(0.82);
    advance(g, Controls { look, aim: true, fire: true, shot: true, ..Default::default() }, 1);
}

fn repel(g: &mut Game) {
    for _ in 0..900 {
        if !matches!(g.run.opening, Ambush { .. }) {
            break;
        }
        fire_at_nearest(g);
    }
    assert_eq!(g.run.stats.slain, 4);
    assert!(matches!(g.run.opening, Escort { .. }));
    assert!(g.run.hp > 0. && g.run.mag[PISTOL] < g.run.gun().mag);
}

fn march(g: &mut Game) {
    for _ in 0..2700 {
        let Escort { column } = g.run.opening else { break };
        assert!(!g.motion.mounted && !g.motion.gliding);
        for (i, name) in CREW.iter().enumerate() {
            let p = SITES[HOME].pos + g.run.opening.crew_offset(i);
            assert!(world().clear(p, 0.39), "elf {name} blocked at {p:?}");
            assert!(p.distance(g.run.pos.flat()) < 12., "left the escort at {column}");
        }
        advance(
            g,
            Controls {
                movement: Vec2::Y,
                sprint: g.run.class() != Class::Marksman,
                look: vec2(-g.run.yaw, g.run.pitch) * g.zoom().powf(0.82),
                ..Default::default()
            },
            1,
        );
    }
    assert_eq!(g.run.opening, Captain);
    assert_eq!(g.site, Some(HOME));
    assert!(g.run.visited[HOME]);
}

fn speaker(g: &Game) -> Interaction {
    Interaction::Talk(world().allies.iter().position(|a| g.run.opening.speaker(a)).unwrap())
}

fn fixture_point(offset: Vec2) -> Interaction {
    let at = SITES[HOME].pos + offset;
    let (id, _) = world().near_points(at, 1.).find(|(_, p)| p.pos.flat() == at).unwrap();
    Interaction::Point(id)
}

fn use_goal(g: &mut Game, action: Interaction) {
    let phase = g.run.opening;
    let mut at = g.run.target();
    if let Interaction::WatchFire(i) = action {
        at.x -= WATCH_FIRES[i].x.signum() * 1.22;
    }
    approach_and_use(g, at, action);
    assert!(g.run.valid(world()));
    if g.signal == Signal::None && action != Interaction::Starter {
        assert_ne!(g.run.opening, phase);
    }
}

pub(super) fn first_orders(g: &mut Game) {
    assert_eq!(g.run.opening, Truck);
    advance(g, Controls::default(), 550);
    repel(g);
    assert_eq!(g.run.drops.len(), 1);
    let rifle = g.run.drops[0];
    assert_eq!((rifle.id, rifle.level), (0, 1));
    approach_and_use(g, rifle.pos.flat(), Interaction::Weapon(0));
    assert_eq!(g.run.slots, [Some(PISTOL), Some(0), None, None]);
    assert!(g.run.drops.is_empty());
    assert_eq!(g.run.weapon(), PISTOL);
    advance(g, Controls { select: Some(1), ..Default::default() }, 1);
    assert_eq!(g.run.weapon(), 0);
    march(g);
    use_goal(g, speaker(g));
    assert_eq!(g.run.opening, Supplies);
    use_goal(g, fixture_point(SUPPLIES_OFFSET));
    assert_eq!(g.run.opening, Medic);
    use_goal(g, Interaction::Crew(0));
    assert_eq!(g.run.opening, Cook);
    use_goal(g, speaker(g));
    assert_eq!(g.run.opening, Broth);
    use_goal(g, fixture_point(POT_OFFSET));
    assert_eq!(g.signal, Signal::Cook);
    g.signal = Signal::None;
    assert!(g.prepare_meal(BROTH));
    assert!(g.run.broth > 0.);
    assert_eq!(g.run.opening, Guard);
    use_goal(g, Interaction::Crew(1));
    assert_eq!(g.run.opening, Watch { lit: 0 });
    for _ in 0..2 {
        let i = g.run.watch_target();
        use_goal(g, Interaction::WatchFire(i));
        assert!(g.run.opening.fire_lit(i));
    }
    assert_eq!(g.run.opening, Rune);
    assert_eq!(g.run.waypoint, Some(Waypoint::ColdStart));
    assert_eq!(g.run.cold_start, ColdStart::Available);
}

#[test]
fn from_the_truck_through_cold_start_to_briars_end_in_each_class() {
    let w = world();
    for class in CLASSES {
        let mut g = launch(class);
        first_orders(&mut g);
        reload(&mut g);
        let rune = Interaction::Talk(w.machinist());
        for stage in [ColdStart::Searching, ColdStart::Complete] {
            use_goal(&mut g, rune);
            assert_eq!(g.signal, Signal::Machinist);
            g.signal = Signal::None;
            assert!(g.speak_machinist(w));
            assert_eq!(g.run.cold_start, stage);
            if stage == ColdStart::Searching {
                use_goal(&mut g, Interaction::Starter);
                assert_eq!(g.run.cold_start, ColdStart::Recovered);
            }
        }
        reload(&mut g);
        assert_eq!(g.run.class(), class);
        assert!(!g.run.on_orders());
        assert_eq!(g.run.target(), SITES[1].pos);
        assert!(g.run.level() >= 2);
        assert!(g.run.scrap >= HIRE_PRICE && g.run.driving().is_none());
    }
}

#[test]
fn truck_look_impact_and_skid_survive_a_checkpoint() {
    let w = world();
    let mut g = launch(Class::Engineer);
    let base = g.run.pos;
    let controls = Controls {
        movement: Vec2::X,
        look: vec2(0.76, -0.07),
        fire: true,
        ability: true,
        beacon: true,
        interact: true,
        jump: true,
        ..Default::default()
    };
    advance(&mut g, controls, 344);
    assert_eq!(g.run.opening, Truck);
    assert!(g.run.yaw > 0.7 && base.z - g.run.pos.z > 80.);
    assert!(g.hands.laser.is_none() && g.run.power.gun.is_none());
    assert_eq!(g.run.mag[PISTOL], g.run.gun().mag);
    assert!(!g.traces.is_empty());
    let mut explosions = 0;
    for frame in 0..262 {
        if matches!(frame, 0 | 68 | 149) {
            let p = g.run.pos;
            reload(&mut g);
            assert!(p.distance(g.run.pos) < 0.001);
        }
        g.update(w, Controls::default(), 1. / 60.);
        explosions += g.cues.iter().filter(|q| matches!(q.sound, Sound::Boom)).count();
        g.cues.clear();
        assert!(g.run.valid(w));
    }
    assert_eq!(explosions, 1);
    assert_eq!(g.run.opening, Ambush { fallen: 0 });
    assert!(w.clear(g.run.pos.flat(), 0.6));
    assert_eq!(g.active.len(), 4);
    let wreck = SITES[HOME].pos + LORRY_OFFSET;
    assert!(!w.clear(wreck, 0.42));
    assert!(!w.sight(wreck - Vec2::X * 3., wreck + Vec2::X * 3.));
}

#[test]
fn fallen_raiders_stay_down_and_death_cannot_skip_the_escort() {
    let w = world();
    let mut g = launch(Class::Soldier);
    advance(&mut g, Controls::default(), 552);
    for _ in 0..180 {
        if g.run.stats.slain == 1 {
            break;
        }
        fire_at_nearest(&mut g);
    }
    assert_eq!(g.run.stats.slain, 1);
    let killed = g.run.opening;
    let earned = g.run.xp;
    reload(&mut g);
    assert_eq!(g.active.len(), 3);
    assert!(g.active.iter().all(|&id| g.actors[id].aware()));
    // Halvor holds them off but doesn't finish them on his own.
    advance(&mut g, Controls::default(), 60 * 45);
    assert_eq!(g.signal, Signal::Death);
    assert_eq!(g.run.opening, killed);
    let mut from_disk = Game::new(w, g.run.clone());
    g.respawn(w);
    for g in [&mut g, &mut from_disk] {
        assert_eq!(g.run.hp, g.run.max_hp());
        assert!(!g.run.visited[HOME] && g.site.is_none());
        assert_eq!(g.run.xp, earned);
        assert_eq!(g.active.len(), 3);
        assert_eq!(g.run.opening, killed);
        repel(g);
        advance(
            g,
            Controls {
                movement: Vec2::Y,
                look: vec2(-g.run.yaw, g.run.pitch) * g.zoom().powf(0.82),
                ..Default::default()
            },
            734,
        );
        let before = g.run.pos.flat();
        reload(g);
        assert!(matches!(g.run.opening, Escort { .. }));
        assert!(before.distance(g.run.pos.flat()) < 0.1);
        g.motion.shield = 0.;
        g.damage(1000., g.eye(), "Frost");
        advance(g, Controls::default(), 1);
        g.respawn(w);
        assert!(before.distance(g.run.pos.flat()) < 5.);
        assert!(!g.run.visited[HOME] && g.site.is_none());
        march(g);
    }
}

#[test]
fn the_green_chest_can_be_emptied_first_and_the_cook_supplies_exactly_one_meal() {
    let w = world();
    let mut g = fresh();
    g.run.opening = Captain;
    let home = SITES[HOME].pos;
    let rune = ColdStart::Available.target();
    approach_and_use(&mut g, rune, Interaction::Talk(w.machinist()));
    assert_eq!(g.signal, Signal::None);
    assert_eq!(g.run.opening, Captain);
    assert!(!g.speak_machinist(w));
    assert_eq!(g.run.target(), home + CAPTAIN_OFFSET);
    assert!(!g.hire_machine(w, 0, Tier::Rook));
    g.liberate(1);
    assert!(!g.run.free[1]);
    approach_and_use(&mut g, home + SUPPLIES_OFFSET, fixture_point(SUPPLIES_OFFSET));
    assert_eq!(g.run.opening, Captain);
    reload(&mut g);
    let captain = speaker(&g);
    use_goal(&mut g, captain);
    assert_eq!(g.run.opening, Medic);
    use_goal(&mut g, Interaction::Crew(0));
    let cook = speaker(&g);
    use_goal(&mut g, cook);
    assert_eq!(g.run.opening, Broth);
    g.run.meat = 0;
    g.run.herbs = 0;
    g.travel(w, home + vec2(0., 17.), false);
    assert!(!g.prepare_meal(BROTH));
    reload(&mut g);
    use_goal(&mut g, fixture_point(POT_OFFSET));
    assert_eq!(g.signal, Signal::Cook);
    g.signal = Signal::None;
    let (scrap, xp) = (g.run.scrap, g.run.xp);
    assert!(g.prepare_meal(BROTH));
    assert_eq!(g.run.hp, g.run.max_hp());
    assert_eq!(g.run.broth, 480.);
    assert_eq!(g.run.opening, Guard);
    reload(&mut g);
    assert!(!g.prepare_meal(BROTH));
    assert_eq!(g.run.stats.meals, 1);
    assert_eq!((g.run.scrap, g.run.xp), (scrap + 10, xp + 25));
}

#[test]
fn either_watch_fire_can_be_lit_first_and_an_ember_survives_quitting() {
    let w = world();
    for first in [0, 1] {
        let mut g = fresh();
        g.run.opening = Watch { lit: 0 };
        let at = SITES[HOME].pos + WATCH_FIRES[first];
        g.travel(w, at + Vec2::Y * 2.3, false);
        aim(&mut g, w.ground(at) + Vec3::Y * 1.1);
        assert_eq!(g.interaction(w), Some(Interaction::WatchFire(first)));
        let (scrap, xp) = (g.run.scrap, g.run.xp);
        g.update_interactions(w, true);
        assert_eq!(g.run.opening, Watch { lit: 1 << first });
        reload(&mut g);
        g.update_interactions(w, true);
        assert_eq!(g.run.opening, Watch { lit: 1 << first });
        assert_eq!((g.run.scrap, g.run.xp), (scrap, xp));
        assert_eq!(g.run.watch_target(), 1 - first);
        use_goal(&mut g, Interaction::WatchFire(1 - first));
        assert_eq!(g.run.opening, Rune);
        assert_eq!(g.run.target(), ColdStart::Available.target());
        assert_eq!((g.run.scrap, g.run.xp), (scrap + 10, xp + 25));
        assert!(g.run.opening.fire_lit(0) && g.run.opening.fire_lit(1));
    }
}

#[test]
fn old_slots_keep_their_progress_and_impossible_opening_checkpoints_are_rejected() {
    let w = world();
    for stage in [ColdStart::Available, ColdStart::Searching, ColdStart::Recovered, ColdStart::Complete] {
        let mut old = Run::stationed(w, Class::Marksman);
        old.cold_start = stage;
        old.seconds = 4927.;
        old.xp = 2753;
        old.waypoint = (!stage.complete()).then_some(Waypoint::ColdStart);
        let mut value = serde_json::to_value(&old).unwrap();
        value.as_object_mut().unwrap().remove("opening").unwrap();
        let run: Run = serde_json::from_value(value).unwrap();
        assert!(run.valid(w));
        let g = Game::new(w, run);
        assert_eq!(g.run.opening, Stationed);
        assert_eq!(g.run.cold_start, stage);
        assert_eq!(g.run.pos, old.pos);
        assert_eq!(g.run.xp, old.xp);
        assert_eq!(g.run.class(), old.class());
        assert!(!g.run.on_orders());
    }
    let mut run = Run::new(w, Class::Engineer);
    run.seconds = DISEMBARK;
    for phase in [
        Truck,
        Ambush { fallen: 15 },
        Ambush { fallen: 16 },
        Escort { column: 0. },
        Escort { column: f32::NAN },
        Watch { lit: 3 },
        Watch { lit: 4 },
    ] {
        run.opening = phase;
        assert!(!run.valid(w), "accepted {phase:?}");
    }
    run.opening = Captain;
    run.waypoint = Some(Waypoint::ColdStart);
    assert!(!run.valid(w));
    run.waypoint = None;
    run.cold_start = ColdStart::Complete;
    assert!(!run.valid(w));
}

#[test]
fn survivors_wait_if_the_player_leaves_the_road_then_rejoin_at_the_courtyard() {
    let w = world();
    let home = SITES[HOME].pos;
    let mut run = Run::new(w, Class::Soldier);
    run.seconds = 37.;
    run.opening = Escort { column: 150. };
    run.pos = w.ground(home + vec2(0., 166.));
    let mut g = Game::new(w, run);
    advance(&mut g, Controls::default(), 94);
    assert_eq!(g.motion.escort_pace, 0.);
    assert_eq!(g.run.convoy_warning(), Some("Return to the survivors"));
    assert_eq!(g.field_target(w), home + vec2(0., 150.));
    assert!(!g.run.visited[HOME]);
    advance(&mut g, Controls { movement: Vec2::Y, ..Default::default() }, 240);
    assert!(g.run.convoy_warning().is_none());
    assert!(g.motion.escort_pace > 0.9);
    let Escort { column } = g.run.opening else { panic!() };
    g.travel(w, home + vec2(20., column - 12.), false);
    advance(&mut g, Controls::default(), 80);
    assert_eq!(g.run.opening, Escort { column });
    assert_eq!(g.run.convoy_warning(), Some("Return to the survivors"));
    // Outrunning the column into the city can't trigger the arrival early.
    g.travel(w, home + vec2(0., 9.), false);
    advance(&mut g, Controls::default(), 30);
    assert_eq!(g.run.convoy_warning(), Some("Wait for the survivors"));
    assert!(!g.run.visited[HOME] && g.site.is_none());
    assert!(g.motion.escort_pace > 0.9);
    let before = g.run.scrap;
    advance(&mut g, Controls::default(), 960);
    assert_eq!(g.run.opening, Captain);
    assert_eq!(g.run.scrap, before + 10);
    assert!(g.run.visited[HOME] && g.site == Some(HOME));
    assert_eq!(g.run.location_name(), SITES[HOME].name);
    reload(&mut g);
    assert_eq!(g.run.scrap, before + 10);
}
