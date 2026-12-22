//! Reproducible, off-screen captures run the real renderer without a window,
//! audio, input grabs or changes to the player's campaign.
use crate::{game::*, math::*, render::*, save::Settings, ui::*, world::*};
use glam::{Vec2, vec2};
use std::{path::Path, time::Instant};
pub fn capture(
    folder: &Path,
    w: u32,
    h: u32,
    only: Option<&str>,
    benchmark: usize,
    scale: u32,
) -> Result<(), String> {
    let start = Instant::now();
    let world = World::new();
    let mut gpu = pollster::block_on(Renderer::new(None, &world, w, h, scale))?;
    let mut canvas = Canvas::new(&gpu, &world);
    let settings = Settings { render_scale: scale, ..Settings::default() };
    let aspect = w as f32 / h as f32;
    std::fs::create_dir_all(folder).map_err(|e| e.to_string())?;
    println!("Ready in {:.2}s", start.elapsed().as_secs_f32());
    let mut shots = vec![
        ("title", Page::Title),
        ("briarheart", Page::Hunts),
        ("ninth", Page::Hunts),
        ("kilnjaw", Page::Hunts),
        ("eater", Page::Hunts),
        ("stag_den", Page::Play),
        ("ice_den", Page::Play),
        ("wolf_den", Page::Play),
        ("bear_den", Page::Play),
        ("trophies", Page::Play),
        ("sign", Page::Play),
        ("sign2", Page::Play),
        ("spoor", Page::Play),
        ("quarry_map", Page::Map),
        ("fortress", Page::Play),
        ("stall", Page::Play),
        ("counter", Page::Play),
        ("courier_field", Page::Play),
        ("veil_field", Page::Play),
        ("medic_field", Page::Play),
        ("bastion_field", Page::Play),
        ("trader", Page::Play),
        ("shut", Page::Play),
        ("shop", Page::Trade(HOME)),
        ("courier", Page::Trade(HOME)),
        ("veil", Page::Trade(HOME)),
        ("gunner", Page::Trade(HOME)),
        ("warden_mail", Page::Trade(HOME)),
        ("armour", Page::Trade(HOME)),
        ("outfit", Page::Outfit),
        ("trade_map", Page::Map),
        ("beacon", Page::Play),
        ("blocked", Page::Play),
        ("snowmobile", Page::Play),
        ("dismount", Page::Play),
        ("frostguard", Page::Play),
        ("withdraw", Page::Play),
        ("cooldown", Page::Play),
        ("hearth", Page::Play),
        ("atlas", Page::Map),
        ("arsenal", Page::Arsenal),
        ("bench", Page::Arsenal),
        ("silencer", Page::Arsenal),
        ("smith", Page::Arsenal),
        ("skills", Page::Skills),
        ("journal", Page::Journal),
        ("letter", Page::Journal),
        ("post", Page::Journal),
        ("cook", Page::Cook),
        ("guide", Page::Help),
        ("bestiary", Page::Help),
        ("survival", Page::Help),
        ("campaign", Page::Help),
        ("legion", Page::Play),
        ("settings", Page::Settings),
        ("bindings", Page::Settings),
        ("wilds", Page::Help),
        ("bait", Page::Play),
        ("tracks", Page::Play),
        ("pause", Page::Pause),
        ("town", Page::Play),
        ("taken", Page::Play),
        ("free", Page::Play),
        ("guard", Page::Play),
        ("stone", Page::Play),
        ("shroud", Page::Play),
        ("glasswork", Page::Play),
        ("mere", Page::Play),
        ("foundry", Page::Play),
        ("bishop", Page::Play),
        ("hunt", Page::Play),
        ("scope", Page::Play),
        ("sled", Page::Play),
        ("warden", Page::Play),
        ("king", Page::Play),
        ("court", Page::Play),
        ("basilica", Page::Play),
        ("vespers", Page::Play),
        ("choir", Page::Play),
        ("crown", Page::Play),
        ("crown_free", Page::Play),
        ("court_door", Page::Play),
        ("basilica_door", Page::Play),
        ("vespers_door", Page::Play),
        ("choir_door", Page::Play),
        ("crown_door", Page::Play),
        ("medkit", Page::Play),
        ("pin", Page::Play),
        ("hall", Page::Play),
        ("lookout", Page::Play),
        ("wind", Page::Play),
        ("wind_map", Page::Map),
        ("launch", Page::Play),
        ("dive", Page::Play),
        ("perch", Page::Play),
        ("street", Page::Play),
        ("pass", Page::Play),
        ("camp", Page::Play),
        ("memorial", Page::Play),
        ("tithe", Page::Play),
        ("ambush", Page::Play),
        ("flames", Page::Map),
        ("vista", Page::Play),
        ("cinder", Page::Play),
        ("aim", Page::Play),
        ("dawn", Page::Won),
        ("day", Page::Play),
        ("return", Page::Play),
        ("plus", Page::Confirm),
        ("campaigns", Page::Campaigns),
        ("hostage", Page::Play),
        ("ranger", Page::Play),
        ("scouts", Page::Map),
        ("sleigh", Page::Play),
        ("heart", Page::Play),
        ("blackride", Page::Play),
        ("icefall", Page::Play),
        ("fleet", Page::Play),
        ("northroad", Page::Map),
        ("drive", Page::Play),
        ("ward", Page::Play),
        ("glasswick", Page::Play),
        ("scoria", Page::Play),
        ("ossuary", Page::Play),
        ("wolfcross", Page::Play),
        ("choirfell", Page::Play),
    ];
    let weapon_names = [
        "rifle",
        "mercy",
        "undertaker",
        "bow",
        "icicle",
        "hangman",
        "glass",
        "knell",
        "furnace",
        "ruin",
        "hart",
        "rime",
        "brimstone",
        "rites",
    ];
    if only.is_some() {
        shots.extend(weapon_names.iter().map(|&name| (name, Page::Play)));
    }
    if let Some(names) = only {
        for name in names.split(',') {
            if !shots.iter().any(|(n, _)| *n == name) {
                return Err(format!("Unknown scene '{name}'"));
            }
        }
    }
    let mut pixels = Vec::new();
    for (name, page) in shots {
        if only.is_some_and(|selected| !selected.split(',').any(|n| n == name)) {
            continue;
        }
        if benchmark > 0 && only.is_none() && !matches!(name, "fortress" | "town" | "vista" | "title") {
            continue;
        }
        let mut g = Game::new(&world, Run::fresh(&world));
        let mut ui = Ui::new(Default::default());
        ui.time = 6.;
        ui.in_game = page != Page::Title;
        g.run.seconds = 7.;
        g.place_tithes(&world, false, 0.);
        g.banner = None;
        if let Some(id) = weapon_names.iter().position(|n| *n == name) {
            g.run.ranks[id] = 1;
            g.run.equip(id, 0);
        }
        match name {
            "stall" | "trader" | "shut" | "counter" | "shop" | "courier" | "veil" | "gunner"
            | "warden_mail" | "armour" | "outfit" | "courier_field" | "veil_field" | "medic_field"
            | "bastion_field" => {
                let site = usize::from(matches!(name, "trader" | "shut"));
                let shop = world.shop(site).unwrap();
                g.run.free[site] = name != "shut";
                let near = !matches!(name, "stall" | "trader" | "shut");
                let f = heading(shop.yaw);
                let p = if near {
                    shop.counter().flat() - f * 1.36 - f.perp() * 1.27
                } else {
                    shop.pos.flat() - f * 5.3 - f.perp() * if site == HOME { 2.66 } else { 0.9 }
                };
                g.run.pos = world.ground(p);
                g.run.yaw = bearing(shop.pos.flat() - p) + if near { 0. } else { 0.12 };
                g.run.pitch = if near { -0.18 } else { -0.03 };
                g.run.scrap = 395;
                let suit = match name {
                    "outfit" | "counter" => Armour::Gunner,
                    "courier_field" => Armour::Courier,
                    "veil_field" => Armour::Veil,
                    "medic_field" => Armour::Warden,
                    "bastion_field" => Armour::Bastion,
                    _ => Armour::Watch,
                };
                if suit != Armour::Watch {
                    g.purchase(&world, HOME, Stock::Suit(suit))?;
                    g.change_armour(suit);
                    if name.ends_with("_field") {
                        g.travel(&world, SITES[HOME].pos + Vec2::Y * 15., true);
                        g.run.yaw = -0.33;
                    }
                }
            }
            "trade_map" => {
                g.run.free[1] = true;
                g.run.waypoint = Some(Waypoint::Site(1));
            }
            "beacon" | "blocked" | "snowmobile" | "dismount" | "frostguard" | "withdraw" | "cooldown" => {
                let (_, seal) = world.near_points(SITES[1].pos, 1.).next().unwrap();
                let forward = heading(seal.yaw);
                let at = SITES[1].pos - forward * 17.;
                g.run.pos = world.ground(at - forward * 11.);
                g.run.yaw = seal.yaw;
                g.run.pitch = if name == "blocked" { 0.17 } else { -1.72_f32.atan2(11.) };
                g.scan(&world);
                g.weapons(&world, Controls { beacon: true, ..Default::default() }, 0.01);
                if !matches!(name, "beacon" | "blocked") {
                    g.weapons(&world, Controls { shot: true, ..Default::default() }, 0.01);
                    let team = g.run.squad.as_mut().ok_or("Frostguard could not land at Briar's End")?;
                    team.elapsed = match name {
                        "snowmobile" => 2.59,
                        "dismount" => 4.13,
                        "frostguard" => 0.,
                        "withdraw" => 52.25,
                        "cooldown" => {
                            team.elapsed = team.remaining() + COVER_TIME;
                            team.elapsed + team.remaining()
                        }
                        _ => unreachable!(),
                    };
                    if matches!(name, "snowmobile" | "withdraw") {
                        let q = team.vehicle();
                        let side = heading(team.yaw()).perp();
                        let offset = if side.dot(forward.perp()) < 0. { -1. } else { 1. };
                        let camera = q + side * offset * 4.9 + heading(team.yaw()) * 4.42;
                        g.run.pos = world.ground(world.safe_pos(camera, 0.45));
                        g.run.yaw = bearing(q - g.run.pos.flat()) + 0.24;
                    }
                    g.run.pitch = -0.09;
                    g.toast.clear();
                    if name == "frostguard" {
                        for _ in 0..390 {
                            g.update(&world, Controls { crouch: true, ..Default::default() }, 1. / 60.);
                            if g.traces.iter().any(|t| t.color.y > 1. && t.color.z > 1.) {
                                break;
                            }
                        }
                    } else {
                        g.hands.switching = if matches!(name, "snowmobile" | "withdraw") { 0.18 } else { 0. };
                        g.update(&world, Controls::default(), 0.01);
                    }
                }
            }
            "briarheart" | "ninth" | "kilnjaw" | "eater" => {
                let r = ["briarheart", "ninth", "kilnjaw", "eater"].iter().position(|&s| s == name).unwrap();
                if r > 0 {
                    g.run.hunts[0] = HuntStage::Taken;
                }
                g.run.mark_hunt(&world, r);
            }
            "quarry_map" => {
                g.run.mark_hunt(&world, 3);
            }
            "stag_den" | "ice_den" | "wolf_den" | "bear_den" => {
                let r =
                    ["stag_den", "ice_den", "wolf_den", "bear_den"].iter().position(|&s| s == name).unwrap();
                let [_, _, den, origin] = world.hunt_paths[r];
                g.travel(&world, den, false);
                g.run.hunts[r] = HuntStage::Den;
                g.examine(&world, r);
                g.dialogue = None;
                g.toast.clear();
                let desired = [8.8, 4.1, 7.4, 8.1][r];
                let p = origin + (den - origin).normalize() * desired;
                g.run.pos = world.ground(p);
                g.run.yaw = bearing(origin - p);
                let y = world.height(origin) + LEGENDS[r].scale * LEGENDS[r].kind.height() * 0.62;
                g.run.pitch = (y - g.eye().y).atan2(desired);
                let animal = g.actors.iter_mut().find(|a| a.quarry() == Some(r)).unwrap();
                animal.yaw = bearing(p - origin) - 0.71;
            }
            "sign" | "sign2" | "spoor" => {
                let r = if name == "sign2" { 3 } else { 0 };
                let [a, b, _, _] = world.hunt_paths[r];
                g.run.hunts[r] = if name == "spoor" { HuntStage::Track } else { HuntStage::Trail };
                let dir = (b - a).normalize();
                let p = a - dir * if name == "spoor" { 0.6 } else { 3.15 };
                g.travel(&world, p, false);
                g.run.mark_hunt(&world, r);
                g.run.yaw = bearing(dir);
                g.run.pitch = -0.27;
                g.prompt = g.interaction(&world);
            }
            "trophies" => {
                g.run.hunts.fill(HuntStage::Taken);
                g.run.pos = world.ground(SITES[HOME].pos + vec2(-3., 1.));
                g.run.yaw = -1.88;
                g.run.pitch = 0.18;
            }
            "heart" => {
                g.run.free[1..CITADEL].fill(true);
                g.run.pos = world.ground(SITES[CITADEL].pos + vec2(0., 6.5));
                g.run.pitch = 0.195;
                let king = g.actors.iter().position(|a| a.kind == Kind::Santa).unwrap();
                g.hit_actor(&world, king, 9999., false, g.actors[king].center());
                g.particles.clear();
                g.hit = 0.;
            }
            "sleigh" | "blackride" => {
                let c = SITES[CITADEL].pos;
                let q = c + vec2(if name == "sleigh" { 0. } else { -6. }, 26.);
                let center = c + vec2(0., 23.);
                let direction = vec2(0.137, 0.99).normalize();
                g.run.pos = world.ground(q);
                g.run.free[1..CITADEL].fill(true);
                g.run.yaw = bearing(center - direction * 10. - q);
                g.run.pitch = 0.049;
                let mut team = Procession::new(center, direction);
                team.time = if name == "sleigh" { 1.018 } else { 0.981 };
                g.processions.push(team);
                g.combat = 4.;
            }
            "icefall" => {
                let p = SITES[8].pos;
                g.run.free[1..8].fill(true);
                g.run.pos = world.ground(p + vec2(9., -0.63));
                let boss = g.actors.iter_mut().find(|a| a.kind == Kind::Matron).unwrap();
                boss.yaw = bearing(g.run.pos.flat() - boss.pos.flat());
                boss.windup = 0.27;
                g.run.yaw = bearing(boss.pos.flat() - g.run.pos.flat());
                g.run.pitch = -0.042;
                for j in 0..6 {
                    let pos = if j == 0 {
                        g.run.pos.flat()
                    } else {
                        g.run.pos.flat() + heading(j as f32 * 1.257) * 6.9
                    };
                    g.hazards.push(Hazard {
                        pos: world.ground(pos),
                        radius: 4.6,
                        remaining: 0.41 + 0.24 * j as f32,
                        duration: 1.83,
                        cold: true,
                        damage: 42.,
                    });
                }
                g.combat = 3.;
            }
            "hostage" | "ranger" | "scouts" => {
                let id = world.prisons[0];
                let post = world.points[id];
                let p = post.pos.flat() + vec2(-1.6, 5.8);
                g.run.pos = world.ground(p);
                g.run.yaw = bearing(post.pos.flat() - p);
                g.run.pitch = -0.067;
                if name == "ranger" {
                    g.rescue(&world, id, 0);
                    g.dialogue = None;
                }
                if name == "scouts" {
                    g.run.waypoint = Some(Waypoint::Rescue(0, post.pos.flat()));
                }
            }
            "legion" => {
                let (_, seal) =
                    world.near_points(SITES[1].pos, 1.).find(|(_, p)| p.kind == PointKind::Seal(1)).unwrap();
                let front = heading(seal.yaw);
                let player = seal.pos.flat() - front * 24.;
                g.run.pos = world.ground(player);
                g.run.pitch = -0.073;
                g.run.yaw = seal.yaw;
                let mut group = vec![];
                for (j, k) in SPECIALISTS.into_iter().enumerate() {
                    let pos = player + front * 4.57 + front.perp() * (j as f32 - 1.5) * 1.74;
                    let mut a = Actor::new(k, Group::Guard(1), world.ground(pos), &mut g.rng);
                    a.yaw = bearing(player - pos);
                    group.push(a);
                }
                g.actors = group;
            }
            "medkit" => {
                g.hands.heal = 0.489;
                g.run.hp = 69.;
            }
            "taken" | "free" | "guard" | "pin" | "stone" | "shroud" | "glasswork" => {
                let center = SITES[1].pos;
                let (_, seal) = world.near_points(center, 1.).next().unwrap();
                let f = heading(seal.yaw);
                if name == "pin" {
                    g.hands.throw = PIN;
                }
                if name == "stone" {
                    g.hands.throw = PIN;
                    g.hands.object = Throwable::Stone;
                }
                if matches!(name, "shroud" | "glasswork") {
                    g.run.scrap = 100;
                    g.run.fit(0, if name == "shroud" { Kit::Hush } else { Kit::Lens }).unwrap();
                }
                let street = if name == "guard" { 15. } else { 31.5 };
                let start = world.safe_pos(center - f * street + f.perp() * 0.4, 0.53);
                g.run.pos = world.ground(start);
                g.run.yaw = seal.yaw;
                g.run.pitch = if name == "stone" { -0.019 } else { 0.187 };
                if name == "free" {
                    g.run.free[1] = true;
                }
            }
            "town" => {
                g.run.pos = world.ground(SITES[1].pos + vec2(0., 16.));
                g.run.pitch = -0.067;
                let mut a = Actor::new(
                    Kind::Thrall,
                    Group::Guard(1),
                    world.ground(SITES[1].pos + vec2(-1., 10.)),
                    &mut g.rng,
                );
                a.yaw = std::f32::consts::PI;
                a.wake(g.run.pos.flat());
                a.can_see = true;
                g.actors.push(a);
                g.combat = 5.5;
            }
            "bait" | "tracks" => {
                let id = hunting_lane(&world, &mut g)?;
                if name == "bait" {
                    g.hands.throw = PIN;
                    g.hands.object = Throwable::Bait;
                } else {
                    let f = heading(g.run.yaw);
                    let a = &mut g.actors[id];
                    for j in 1..=19 {
                        let d = j as f32;
                        let pos = g.run.pos.flat()
                            + f * d
                            + f.perp() * ((d * 0.51).sin() * 0.58 + if j % 2 == 0 { 0.097 } else { -0.097 });
                        g.spoor.push_back(Spoor { pos, facing: f, species: Kind::Stag, born: 4., blood: true });
                    }
                    a.pos = world.ground(g.run.pos.flat() + f * 20.);
                    a.yaw = g.run.yaw + 0.84;
                    a.hp *= 0.52;
                    g.run.pitch = -0.53;
                }
            }
            "hunt" | "scope" => {
                hunting_lane(&world, &mut g)?;
                if name == "scope" {
                    g.run.ranks[6] = 1;
                    g.run.equip(6, 0);
                    g.hands.ads = 1.;
                }
            }
            "aim" => {
                g.hands.ads = 1.;
                g.run.pitch = -0.025;
            }
            "drive" => {
                g.motion.mounted = true;
                g.run.pos = world.ground(SITES[0].pos - vec2(0., 44.));
                g.motion.velocity = heading(0.).at(0.) * 36.;
                g.run.pitch = -0.059;
            }
            "northroad" => g.run.waypoint = Some(Waypoint::Site(16)),
            "ward" => {
                let id = g.actors.iter().position(|a| a.kind == Kind::Matron).unwrap();
                g.run.free[1..8].fill(true);
                let head = g.actors[id].head();
                let seal =
                    world.near_points(SITES[8].pos, 1.).find(|(_, p)| p.kind == PointKind::Seal(8)).unwrap().1;
                g.run.pos = world.ground(SITES[8].pos - heading(seal.yaw) * 130.) + glam::Vec3::Y * 24.;
                g.run.yaw = bearing(head.flat() - g.run.pos.flat());
                g.run.pitch = (head - g.eye()).normalize().y.asin();
                g.run.ranks[6] = 1;
                g.run.equip(6, 0);
                g.hands.ads = 1.;
                g.actors[id].tagged = 4.;
            }
            "sled" => {
                g.run.pos = world.ground(vec2(1482., 1642.));
                g.motion.mounted = true;
                g.run.yaw = 0.48;
                g.motion.velocity = heading(0.48).at(0.) * 37.;
            }
            "court" | "basilica" | "vespers" | "choir" | "crown" | "crown_free" | "court_door"
            | "basilica_door" | "vespers_door" | "choir_door" | "crown_door" => {
                let site = match name.trim_end_matches("_door") {
                    "court" => 4,
                    "basilica" => 8,
                    "vespers" => 12,
                    "choir" => 16,
                    _ => CITADEL,
                };
                let center = SITES[site].pos;
                let scale = if site == CITADEL { 1.45 } else { 1. };
                let bell = world.points.iter().find(|p| p.kind == PointKind::Seal(site)).unwrap();
                let x = Vec2::from_angle(bell.yaw);
                let z = x.perp();
                let pos = center + (z * 90. - x * 3.) * scale;
                g.run.free[1..site].fill(true);
                g.run.free[site] = name == "crown_free";
                g.run.pos = pos.at(bell.pos.y + 34.6 * scale);
                g.motion.air = true;
                g.motion.gliding = true;
                g.run.yaw = bearing(center - z * 25. * scale - pos);
                g.run.pitch = 0.116;
                g.motion.velocity = heading(g.run.yaw).at(-0.14).normalize() * 22.;
                if name.ends_with("_door") {
                    g.motion = Motion::default();
                    let pos = world.safe_pos(center + (z * 10. - x * 4.) * scale, 0.52);
                    g.run.pos = world.ground(pos);
                    g.run.yaw = bearing(center - z * 18. * scale - pos);
                    g.run.pitch = 0.189;
                    g.combat = 4.;
                }
            }
            "king" | "warden" | "mere" | "foundry" | "bishop" => {
                let i = match name {
                    "king" => 17,
                    "mere" => 8,
                    "foundry" => 12,
                    "bishop" => 16,
                    _ => 4,
                };
                g.run.free[1..i].fill(true);
                let p = SITES[i].pos;
                let actor = g.actors.iter_mut().find(|a| a.kind.boss() && a.group.site() == Some(i)).unwrap();
                let target = actor.pos;
                let q = world.safe_pos(p + vec2(if name == "king" { 7.8 } else { 5.7 }, -0.63), 0.5);
                actor.yaw = bearing(q - target.flat());
                actor.wake(q);
                actor.can_see = true;
                g.run.pos = world.ground(q);
                g.run.yaw = bearing(target.flat() - q);
                g.run.pitch = 0.11;
                g.combat = 4.;
            }
            "wind" | "wind_map" | "launch" | "dive" => {
                let id = world.points.iter().position(|pt| pt.kind == PointKind::Ladder).unwrap();
                g.travel(&world, world.points[id].pos.flat(), false);
                g.climb(&world, id);
                g.run.pitch = -0.63;
                g.update_interactions(&world, matches!(name, "launch" | "dive"));
                if g.motion.gliding {
                    let span = if name == "dive" { 392 } else { 193 };
                    for k in 0..span {
                        g.update(&world, Controls { sprint: k >= 297, ..Default::default() }, 1. / 100.);
                    }
                    g.run.pitch = -0.49;
                }
            }
            "lookout" | "perch" => {
                let tp = world.points.iter().find(|p| p.kind == PointKind::Ladder).unwrap();
                let dir = heading(tp.yaw);
                if name == "perch" {
                    g.run.pos = world.ground(tp.pos.flat() + dir * 2.88) + glam::Vec3::Y * DECK;
                    g.run.yaw = tp.yaw;
                    g.run.pitch = -0.16;
                } else {
                    g.run.pos = world.ground(tp.pos.flat() - dir * 16.);
                    g.run.yaw = tp.yaw;
                    g.run.pitch = 0.38;
                }
            }
            "hall" | "street" => {
                let hall = world
                    .tiles
                    .iter()
                    .flat_map(|t| t.props.iter())
                    .find(|p| p.model == Model::Hall && p.pos.flat().distance(SITES[1].pos) < 50.)
                    .unwrap();
                let dir = heading(hall.yaw);
                if name == "street" {
                    g.run.pos = world.ground(hall.pos.flat() - dir * 15.);
                    g.run.yaw = hall.yaw;
                    g.run.pitch = 0.13;
                } else {
                    g.run.pos = world.ground(hall.pos.flat() + dir * 3.95);
                    g.run.yaw = hall.yaw + 3.01;
                    g.run.pitch = 0.;
                }
            }
            "pass" => {
                g.run.pos = world.ground(vec2(-1697., -1238.));
                g.run.yaw = 2.81;
                g.run.pitch = 0.026;
            }
            "fleet" => {
                let ship = world
                    .tiles
                    .iter()
                    .flat_map(|t| &t.props)
                    .filter(|p| p.model == Model::Longship && world.terrain.features(p.pos.flat()).y > 0.67)
                    .min_by(|a, b| {
                        a.pos
                            .flat()
                            .distance_squared(vec2(1497., 1547.))
                            .total_cmp(&b.pos.flat().distance_squared(vec2(1497., 1547.)))
                    })
                    .unwrap();
                let delta = -heading(ship.yaw) * 31. + heading(ship.yaw).perp() * 15.;
                let p = ship.pos.flat() + delta;
                g.run.pos = world.ground(p);
                g.run.yaw = bearing(-delta);
                g.run.pitch = 0.204;
                g.motion.mounted = true;
            }
            "glasswick" | "scoria" | "ossuary" | "wolfcross" | "choirfell" => {
                let i = match name {
                    "glasswick" => 5,
                    "wolfcross" => 2,
                    "scoria" => 9,
                    "ossuary" => 15,
                    _ => 13,
                };
                let center = SITES[i].pos;
                let (_, seal) = world.near_points(center, 1.).next().unwrap();
                let dir = heading(seal.yaw);
                let start = world.safe_pos(center + dir * 5.07 + dir.perp() * 1.41, 0.55);
                g.run.pos = world.ground(start);
                g.run.yaw = bearing(center + dir * 26. - start);
                g.run.pitch = 0.217;
            }
            "camp" => {
                let p = world.posts[0];
                g.run.pos = world.ground(p + vec2(0., 13.));
                g.run.pitch = 0.;
            }
            "memorial" => {
                g.run.free.fill(true);
                g.run.pos = world.ground(SITES[HOME].pos - vec2(0., 25.));
                g.run.pitch = 0.305;
                g = Game::new(&world, g.run);
                for i in 0..4 {
                    g.take_flame(i);
                }
                g.toast.clear();
            }
            "flames" => g.run.waypoint = Some(Waypoint::Tithe(1)),
            "tithe" | "ambush" => {
                let road = &world.tithe_roads[0];
                let cart = g.run.tithes[0];
                let d = cart.distance(road, g.run.seconds);
                let f = road.forward(d);
                let p = world.safe_pos(cart.pos.flat() + f * 7.8 - f.perp() * 9.93, 0.68);
                g.run.pos = world.ground(p);
                let point = cart.pos + glam::Vec3::Y * 1.68 + f.at(0.) * 1.68;
                let dir = (point - g.eye()).normalize();
                g.run.yaw = bearing(dir.flat());
                g.run.pitch = dir.y.asin() + 0.019;
                if name == "ambush" {
                    g.hit_tithe(&world, 0, TITHE_HP);
                    g.particles.clear();
                    g.hit = 0.;
                }
            }
            "hearth" => {
                // The browser loads behind this view of Last Hearth.
                let p = SITES[0].pos + vec2(79., 115.);
                g.run.pos = p.at(world.height(p) + 37.);
                g.run.yaw = -0.93;
                g.run.pitch = -0.109;
            }
            "vista" => {
                let p = SITES[0].pos + vec2(66., 122.);
                g.run.pos = p.at(world.height(p) + 55.);
                g.run.yaw = -0.63;
                g.run.pitch = -0.2;
                g.motion.gliding = true;
                g.motion.air = true;
                g.motion.velocity = heading(g.run.yaw).at(-0.16) * 22.;
            }
            "cinder" => {
                let p = SITES[10].pos + vec2(-56., 74.);
                g.run.pos = p.at(world.height(p) + 16.);
                g.run.yaw = 0.61;
                g.run.pitch = -0.114;
            }
            "dawn" | "day" | "return" | "plus" | "campaigns" => {
                g.run.free.fill(true);
                g.run.visited.fill(true);
                g = Game::new(&world, g.run);
                if name == "return" {
                    g.run.pos = world.ground(SITES[1].pos + vec2(0., -296.));
                    g.run.yaw = 0.4;
                    g.run.pitch = 0.047;
                }
                if matches!(name, "plus" | "campaigns") {
                    ui.in_game = false;
                    g.run.seconds = 10809.;
                    g.run.xp = 6867;
                    g.run.pos = world.ground(SITES[CITADEL].pos);
                    ui.campaigns.slots[0].run = Some(g.run.clone());
                    let mut other = g.run.reprise(&world);
                    other.seconds = 4856.;
                    other.pos = world.ground(SITES[4].pos);
                    other.free[1..=5].fill(true);
                    ui.campaigns.slots[1].run = Some(other);
                }
            }
            "skills" | "arsenal" | "cook" => {
                g.run.xp = 1441;
                g.run.scrap = 364;
                g.run.hides = 4;
                g.run.herbs = 6;
                g.run.meat = 4;
            }
            _ => (),
        }
        g.scan(&world);
        if name == "counter" {
            g.update_interactions(&world, false);
        }
        if name == "scouts" {
            let pos = world.points[world.prisons[0]].pos.flat();
            g.run.waypoint = Some(Waypoint::Rescue(0, pos));
        }
        g.banner = None;
        ui.open(page, &mut g);
        if page == Page::Trade(HOME) {
            if name == "shop" {
                ui.selected = 2;
            } else {
                let mut cmd = Commands::default();
                cmd.keys.insert(winit::keyboard::KeyCode::Tab);
                ui.input(&world, &mut g, &mut settings.clone(), &cmd, 0.);
                ui.selected = match name {
                    "courier" => 1,
                    "veil" => 2,
                    "gunner" => 3,
                    "warden_mail" => 4,
                    _ => 5,
                };
            }
        }
        if name == "plus" {
            ui.open(Page::Campaigns, &mut g);
            ui.selected = 2;
            let mut cmd = Commands::default();
            cmd.keys.insert(winit::keyboard::KeyCode::KeyG);
            ui.input(&world, &mut g, &mut settings.clone(), &cmd, 0.);
        }
        for _ in 0..match name {
            "wilds" => 4,
            "bestiary" => 3,
            "survival" => 2,
            "campaign" => 1,
            _ => 0,
        } {
            let mut input = Commands::default();
            input.keys.insert(winit::keyboard::KeyCode::ArrowRight);
            ui.input(&world, &mut g, &mut settings.clone(), &input, 0.);
        }
        if matches!(name, "bench" | "silencer" | "smith") {
            g.run.scrap = 162;
            g.run.hides = 3;
            let id = match name {
                "smith" => 3,
                "silencer" => 5,
                _ => 0,
            };
            g.run.ranks[id] = 2;
            ui.inspect(&mut g, id);
            ui.selected = 1;
        }
        if name == "bindings" {
            let mut input = Commands::default();
            input.keys.insert(winit::keyboard::KeyCode::Tab);
            ui.input(&world, &mut g, &mut settings.clone(), &input, 0.);
        }
        if matches!(name, "post" | "letter") {
            for i in [0, 1, 4, 7, 9] {
                g.run.used.insert(world.letters[i]);
            }
            g.run.last_letter = Some(0);
            let mut input = Commands::default();
            input.keys.insert(winit::keyboard::KeyCode::Tab);
            ui.input(&world, &mut g, &mut settings.clone(), &input, 0.);
            if name == "post" {
                ui.selected = 8;
            }
        }
        if name == "scouts" || name == "wind_map" {
            let mut input = Commands::default();
            input.keys.insert(winit::keyboard::KeyCode::KeyC);
            ui.input(&world, &mut g, &mut settings.clone(), &input, 0.);
            if name == "wind_map" {
                let mut input = Commands::default();
                input.pointer.pos = vec2(744., 483.);
                input.pointer.moved = true;
                ui.input(&world, &mut g, &mut settings.clone(), &input, 0.);
            }
        }
        let frames = benchmark.max(1);
        let mut timer = Instant::now();
        for frame in 0..frames {
            if frame == 3 {
                gpu.wait()?;
                timer = Instant::now();
            }
            g.run.seconds += 1. / 60.;
            let cam = camera(&g, aspect, settings.fov, settings.shake);
            let mut scene = ui.scene(&world, &g, cam);
            canvas.begin(w, h);
            if name == "hearth" {
                scene.gun = Default::default();
            } else {
                ui.draw(&mut canvas, &world, &g, &settings, cam);
            }
            gpu.render(&mut scene, (benchmark == 0).then_some(&mut pixels), |e, v, d, q| {
                canvas.flush(e, v, d, q)
            })?;
        }
        gpu.wait()?;
        if benchmark > 0 {
            println!("{name}   {:.1} fps", frames.saturating_sub(3) as f32 / timer.elapsed().as_secs_f32());
        } else {
            let path = folder.join(format!("{name}.png"));
            image::save_buffer(&path, &pixels, w, h, image::ColorType::Rgba8)
                .map_err(|e| format!("Could not write {}. {e}", path.display()))?;
            println!("Saved {name}.png");
        }
    }
    Ok(())
}

pub(crate) fn hunting_lane(world: &World, g: &mut Game) -> Result<usize, String> {
    for (id, stag) in g.actors.iter().enumerate().filter(|(_, a)| a.kind == Kind::Stag) {
        let p = stag.pos.flat();
        if !world.clear(p, 2.82) {
            continue;
        }
        let side = heading(stag.yaw).perp();
        let candidates = [0., 0.28, -0.28, 0.58, -0.58].map(|a| Vec2::from_angle(a).rotate(side) * 17.);
        for delta in candidates {
            for q in [p + delta, p - delta] {
                if !(1..=12).all(|i| world.clear(p.lerp(q, i as f32 / 12.), 3.16)) {
                    continue;
                }
                let pos = world.ground(q);
                if !world.visible(pos + glam::Vec3::Y * 1.72, stag.center()) {
                    continue;
                }
                g.run.pos = pos;
                g.run.yaw = bearing(p - q);
                g.run.pitch = (stag.center() - g.eye()).normalize().y.asin();
                g.run.selected = 3;
                return Ok(id);
            }
        }
    }
    Err("No open hunting lane in this world".into())
}
