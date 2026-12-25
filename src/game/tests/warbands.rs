use super::*;
use Biome::*;
use Kind::Revenant;

#[test]
fn fixed_danger_ranks_and_local_guard_in_every_district() {
    let w = world();
    let mut g = fresh();
    let initial =
        g.actors.iter().map(|a| (a.kind, a.group, a.level, a.rank, a.max_hp(), a.reward())).collect::<Vec<_>>();
    g.xp(41 * XP_PER_LEVEL);
    g = Game::new(w, g.run.clone());
    assert_eq!(
        initial,
        g.actors.iter().map(|a| (a.kind, a.group, a.level, a.rank, a.max_hp(), a.reward())).collect::<Vec<_>>()
    );
    let mut run = Run::fresh(w);
    run.veteran = true;
    let plus = Game::new(w, run);
    for b in BIOMES {
        let find = |g: &Game| {
            g.actors.iter().position(|a| a.group == Group::Guard(b.seat()) && a.kind == Revenant(b)).unwrap()
        };
        let a = &g.actors[find(&g)];
        let veteran = &plus.actors[find(&plus)];
        assert_eq!(a.rank, Rank::Elite);
        assert_eq!(a.rank.name(), "Elite");
        assert!(a.level > b.level() && a.hp == a.max_hp() && a.hp > b.foe().hp);
        assert_eq!(veteran.level, a.level + VETERAN_LEVELS);
        assert!(veteran.max_hp() > a.max_hp() && veteran.force() > a.force());
        assert!(veteran.reward().0 > a.reward().0 && veteran.reward().1 > a.reward().1);
        assert_eq!(a.name(), b.foe().name);
        assert!(a.name().len() > 5 && !b.foe().counter.is_empty());
        assert!(!BIOMES.iter().any(|&other| b != other && b.foe().name == other.foe().name));
        assert!(!g.actors.iter().any(|mob| mob.kind == Revenant(b) && mob.level != a.level));
    }
    for id in 0..LOCATIONS {
        let b = BIOMES[id / JOBS];
        assert!(g.actors.iter().any(|a| a.group == Group::Detail(id, 2) && a.kind == Revenant(b)));
        if job(id).kind == Errand::Slay {
            let captain = g.actors.iter().find(|a| a.group == Group::Detail(id, 0)).unwrap();
            assert_eq!(captain.rank, Rank::Captain);
            assert_eq!(captain.level, b.level() + 3);
        }
    }
    for rank in [Rank::Common, Rank::Veteran, Rank::Elite, Rank::Captain, Rank::Boss] {
        assert!(g.actors.iter().any(|a| a.rank == rank));
    }
    let mut last = None;
    for b in BIOMES {
        let mut a = Actor::new(Kind::Thrall, Group::Guard(b.seat()), w.ground(SITES[b.seat()].pos), &mut g.rng);
        a.enlist(false);
        assert_eq!(a.level, b.level());
        if let Some((hp, force)) = last {
            assert!(a.max_hp() > hp && a.force() > force);
        }
        last = Some((a.max_hp(), a.force()));
    }
}

// Isolate real weapon and movement simulation in the open lane outside
// the south watch. No protected town, escorts, travel shield or cover.
fn duel(b: Biome) -> Game {
    let w = world();
    let mut g = fresh();
    g.travel(w, SITES[HOME].pos - Vec2::Y * 117., false);
    g.motion.shield = 0.;
    let mut a = Actor::new(Revenant(b), Group::Patrol, w.ground(g.run.pos.flat() - Vec2::Y * 12.), &mut g.rng);
    a.enlist(false);
    a.yaw = PI;
    a.aim = g.run.pos.flat();
    a.sightline = g.run.pos + Vec3::Y * 1.1;
    a.cooldown = 0.;
    a.sense = 0.;
    a.wake(a.aim);
    assert!(w.visible(a.attack_origin(), a.sightline));
    g.actors = vec![a];
    g.scan(w);
    assert!(g.site.is_none() && g.active == [0]);
    g
}

fn physics(g: &mut Game, frames: usize) {
    for _ in 0..frames {
        g.physics(world(), 1. / 60.);
    }
}
#[test]
fn first_kill_xp_is_earned_once_per_district_in_a_campaign() {
    let w = world();
    let mut g = fresh();
    for b in BIOMES {
        let mut arena = duel(b);
        arena.run.stats = g.run.stats.clone();
        arena.run.xp = g.run.xp;
        let base = arena.actors[0].reward().0;
        let before = arena.run.xp;
        let pos = arena.actors[0].center();
        arena.hit_actor(w, 0, arena.actors[0].max_hp(), false, pos);
        assert_eq!(arena.run.stats.revenants[b as usize], 1);
        assert_eq!(arena.run.xp, before + base + FIRST_KILL_XP);
        assert!(arena.save_due && arena.run.valid(w));
        let saved = serde_json::to_vec(&arena.run).unwrap();
        let restored: Run = serde_json::from_slice(&saved).unwrap();
        let mut repeat = duel(b);
        repeat.run = restored;
        repeat.ally_shot(w, 0, repeat.actors[0].max_hp(), pos);
        assert_eq!(repeat.run.stats.revenants[b as usize], 2);
        assert_eq!(repeat.run.xp, before + 2 * base + FIRST_KILL_XP);
        g = repeat;
    }
    assert_eq!(g.run.stats.revenants, [2; BIOMES.len()]);
    assert_eq!(g.run.reprise(w).stats.revenants, [0; BIOMES.len()]);
}

#[test]
fn each_attack_winds_up_and_punishes_a_stationary_target() {
    let w = world();
    for b in BIOMES {
        let mut g = duel(b);
        let hp = g.run.hp;
        g.think(w, 1. / 60.);
        assert_eq!(g.actors[0].windup, b.foe().windup, "{b:?}");
        assert!(g.cues.iter().any(|c| matches!(c.sound, Sound::Windup(area) if area == b)));
        let t = (g.actors[0].windup * 60.).floor() as usize;
        advance(&mut g, Controls::default(), t - 1);
        assert_eq!(g.run.hp, hp, "{b:?}");
        assert!(g.projectiles.is_empty() && g.hazards.is_empty() && g.actors[0].charge == 0.);
        advance(&mut g, Controls::default(), 129);
        assert!(
            g.run.hp < hp,
            "{b:?} missed a standing player, count {}, dist {}",
            g.actors[0].attack_count,
            g.actors[0].pos.distance(g.run.pos)
        );
        assert!(g.run.hp > 0., "{b:?} killed a fresh character in one attack");
    }
}

#[test]
fn missiles_have_specific_impact_and_the_prism_shot_can_be_dodged() {
    let w = world();
    for (b, kind, count) in [
        (Lanternwood, Missile::Ember, 3),
        (Glassfall, Missile::Ice, 1),
        (Whitebark, Missile::Ice, 1),
        (Leviathan, Missile::Harpoon, 1),
        (Choir, Missile::Chime, 1),
        (Rookery, Missile::Saw, 5),
        (Crown, Missile::Ice, 5),
    ] {
        let mut g = duel(b);
        let before = g.actors[0].pos;
        g.attack(w, 0);
        assert_eq!(g.projectiles.len(), count);
        assert!(g.projectiles.iter().all(|p| p.kind == kind));
        if b == Whitebark {
            let p = g.actors[0].pos;
            assert!(
                p.distance(before) > 3. && w.clear(p.flat(), 0.62) && w.dungeon_at(p) == w.dungeon_at(before)
            );
        }
        if b == Glassfall {
            assert!(g.projectiles[0].velocity.length() > 100.);
        }
        physics(&mut g, 54);
        assert!(g.run.hp < g.run.max_hp());
        match b {
            Leviathan => assert!(g.motion.velocity.z < -30. && g.motion.slowing > 0.),
            Choir => assert_eq!(g.motion.stamina, 0.),
            Glassfall | Whitebark => assert!(g.motion.slowing > 0.),
            Crown => {
                g.attack(w, 0);
                assert!(
                    g.projectiles.iter().filter(|p| p.kind == Missile::Ember && p.radius > 1.).count() == 3
                );
            }
            Rookery => {
                g.attack(w, 0);
                assert!(g.actors[0].charge > 0.);
                g.actors[0].pos = g.run.pos - Vec3::Z * 2.;
                g.attack(w, 0);
                assert!(!g.actors[0].charge_attack() && g.actors[0].charge == 0.);
            }
            _ => (),
        }
    }
    let mut g = duel(Glassfall);
    g.think(w, 1. / 60.);
    let locked = g.actors[0].sightline;
    g.run.pos.x += 2.8;
    for _ in 0..78 {
        g.think(w, 1. / 60.);
    }
    let shot = &g.projectiles[0];
    assert!(shot.velocity.normalize().dot((locked - shot.pos).normalize()) > 0.9999);
    physics(&mut g, 26);
    assert_eq!(g.run.hp, g.run.max_hp());
}

#[test]
fn mill_gunner_can_be_staggered_mid_burst() {
    for interrupted in [true, false] {
        let mut g = duel(Foundry);
        let w = world();
        g.attack(w, 0);
        assert_eq!(g.actors[0].burst_left, 4);
        if interrupted {
            g.hit_actor(w, 0, 21., true, g.actors[0].head());
        }
        for _ in 0..47 {
            g.think(w, 1. / 60.);
        }
        assert_eq!(g.actors[0].burst_left, 0);
        assert_eq!(g.projectiles.len(), if interrupted { 1 } else { 5 });
        assert!(g.projectiles.iter().all(|p| p.kind == Missile::Round));
    }
}

#[test]
fn ice_fissures_ruptures_and_spores_only_hit_in_the_marked_zone() {
    let w = world();
    for (b, count, element) in
        [(Drowned, 2, Element::Ice), (Basalt, 4, Element::Fire), (Bloom, 3, Element::Spores)]
    {
        let mut g = duel(b);
        g.attack(w, 0);
        assert_eq!(g.hazards.len(), count);
        assert!(g.hazards.iter().all(|h| h.element == element && h.duration > 0.5));
        assert!(g.hazards.windows(2).all(|p| p[0].duration < p[1].duration));
        g.run.pos.x += 6.;
        physics(&mut g, 199);
        assert_eq!(g.run.hp, g.run.max_hp());
        assert!(g.hazards.is_empty());
    }
    let mut g = duel(Bloom);
    let at = g.actors[0].pos;
    g.hit_actor(w, 0, 2000., false, at);
    assert_eq!(g.hazards.len(), 2);
    g.run.pos = at;
    physics(&mut g, 76);
    let after = g.run.hp;
    assert!(after < g.run.max_hp());
    physics(&mut g, 56);
    assert!(g.run.hp < after && g.hazards.is_empty());
}
#[test]
fn leech_must_hold_sight_and_can_only_recover_damage_taken() {
    let w = world();
    let mut g = duel(Marrow);
    g.actors[0].hp -= 8.;
    g.attack(w, 0);
    assert!(g.run.hp < 100.);
    assert_eq!(g.actors[0].hp, g.actors[0].max_hp());
    g.actors[0].hp -= 80.;
    let was = g.actors[0].hp;
    g.motion.shield = 2.;
    g.attack(w, 0);
    assert_eq!(g.actors[0].hp, was);
    g.motion.shield = 0.;
    let hp = g.run.hp;
    let wall = SITES[HOME].pos;
    g.actors[0].pos = w.ground(wall + vec2(21., -40.));
    g.run.pos = w.ground(wall + vec2(21., -62.));
    assert!(!w.visible(g.actors[0].attack_origin(), g.eye()));
    g.attack(w, 0);
    assert_eq!(g.actors[0].hp, was);
    assert_eq!(g.run.hp, hp);
}

#[test]
fn leech_cannot_feed_on_overkill_or_a_downed_ranger() {
    let w = world();
    let mut g = duel(Marrow);
    g.actors[0].hp = 25.;
    g.run.scout = Some(0);
    g.run.scout_active = true;
    g.rally(w);
    let scout = g.scout.as_mut().unwrap();
    scout.pos = g.run.pos;
    scout.hp = 3.;
    g.actors[0].ally_target = Some(AllyTarget::Scout);
    g.attack(w, 0);
    assert!(g.scout.as_ref().unwrap().down());
    g.attack(w, 0);
    assert!((g.actors[0].hp - 29.8).abs() < 0.001);
    g.actors[0].ally_target = None;
    g.run.hp = 2.;
    g.attack(w, 0);
    assert!(g.run.hp <= 0.);
    assert!((g.actors[0].hp - 33.).abs() < 0.001);
}

#[test]
fn crossing_a_border_reports_the_new_area_without_stomping_a_quest() {
    let w = world();
    let mut g = fresh();
    let end = |g: &mut Game, b: Biome| {
        let site = SITES[b.seat()];
        g.run.pos = w.ground(site.pos + Vec2::Y * 185.);
        g.scan(w);
        assert_eq!(g.biome, b);
    };
    g.banner = None;
    end(&mut g, Glassfall);
    let banner = g.banner.take().unwrap();
    assert_eq!(banner.title, Glassfall.name());
    assert!(banner.line.contains("LEVEL 12"));
    g.scan(w);
    assert!(g.banner.is_none());
    g.announce("Story", "The bell is broken");
    end(&mut g, Bloodthorn);
    assert_eq!(g.banner.as_ref().unwrap().title, "Story");
}
