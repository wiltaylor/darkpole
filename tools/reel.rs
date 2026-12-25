//! Optional in-engine trailer. Each cut sets up a different part of the
//! campaign, then advances the ordinary simulation with scripted input.
//! Requires ffmpeg. No writes to player files and no audio device needed.
use crate::{
    audio::{Ambience, Synth},
    game::*,
    math::*,
    render::{self, Renderer},
    save::Settings,
    ui::{Canvas, Page, Ui},
    world::*,
};
use glam::{Vec2, Vec3, vec2};
use std::{
    fs::{self, File},
    io::{BufWriter, Write},
    process::{Command, Stdio},
};
const RATE: u32 = 60;
const AUDIO: u32 = 48000;

// Durations in video frames.
const CUTS: &[(&str, u32)] = &[
    ("Title", 150),
    ("Last Hearth", 363),
    ("Atlas", 142),
    ("North gate", 150),
    ("Glider", 163),
    ("Fleet", 155),
    ("Hunt", 157),
    ("Cookfire", 139),
    ("Ambush", 176),
    ("Scout", 189),
    ("Stall", 90),
    ("Ivar", 115),
    ("Armour", 114),
    ("Gunsmith", 156),
    ("Powder", 162),
    ("Beacon", 72),
    ("Frostguard", 204),
    ("Briar", 199),
    ("Bell", 187),
    ("Garran", 139),
    ("Rime", 142),
    ("Voss", 127),
    ("Bishop", 138),
    ("Crown", 213),
    ("King", 108),
    ("End", 130),
];

#[test]
#[ignore = "requires an offscreen GPU and FFmpeg"]
fn gameplay_reel() {
    let folder = std::path::Path::new("captures/reel");
    fs::create_dir_all(folder).unwrap();
    let draft = std::env::var_os("DARKPOLE_DRAFT").is_some();
    let (width, height) = if draft { (960, 540) } else { (1600, 900) };
    let w = World::new();
    let mut gpu = pollster::block_on(Renderer::new(None, &w, width, height, 100)).unwrap();
    let mut hud = Canvas::new(&gpu, &w);
    let mut synth = Synth::new(AUDIO);
    let mut samples = BufWriter::new(File::create(folder.join("music.pcm")).unwrap());
    let mut pixels = Vec::new();
    let settings = Settings::default();
    let duration = CUTS.iter().map(|s| s.1).sum::<u32>() as f32 / RATE as f32;
    let mut encoder = Command::new("ffmpeg")
        .current_dir(folder)
        .stdin(Stdio::piped())
        .args([
            "-hide_banner",
            "-loglevel",
            "error",
            "-y",
            "-f",
            "rawvideo",
            "-pixel_format",
            "rgba",
            "-video_size",
            &format!("{width}x{height}"),
            "-framerate",
            &RATE.to_string(),
            "-i",
            "pipe:0",
            "-vf",
            &format!("fade=in:st=0:d=0.26,fade=out:st={}:d=0.66", duration - 0.7),
            "-pix_fmt",
            "yuv420p",
            "-c:v",
            "libx264",
            "-crf",
            if draft { "23" } else { "21" },
            "-threads",
            "10",
            "-preset",
            if draft { "veryfast" } else { "medium" },
            "frames.mp4",
        ])
        .spawn()
        .unwrap();
    let mut film = encoder.stdin.take().unwrap();
    let mut elapsed = 0;
    for &(name, count) in CUTS {
        let mut shot = Shot::new(name, &w);
        println!("{:.2}s   {name}", elapsed as f32 / RATE as f32);
        for frame in 0..count {
            let t = frame as f32 / RATE as f32;
            shot.step(&w, frame, t);
            let Shot { g, ui, .. } = &mut shot;
            let aspect = width as f32 / height as f32;
            let camera = render::camera(g, aspect, settings.fov, settings.shake);
            let mut scene = ui.scene(&w, g, camera);
            hud.begin(width, height);
            ui.draw(&mut hud, &w, g, &settings, camera);
            gpu.render(&mut scene, Some(&mut pixels), |e, v, d, q| hud.flush(e, v, d, q)).unwrap();
            film.write_all(&pixels).unwrap();
            synth.target = Ambience::in_world(g, &w, &settings, ui.page == Page::Play);
            for cue in g.cues.drain(..) {
                synth.play(cue);
            }
            for _ in 0..AUDIO / RATE {
                let (l, r) = synth.next();
                samples.write_all(&l.to_le_bytes()).unwrap();
                samples.write_all(&r.to_le_bytes()).unwrap();
            }
        }
        println!(
            "        {} slain, {} arrows, {} down, {} m, {} health",
            shot.g.run.stats.slain,
            shot.g.run.mag[3],
            shot.g.actors.iter().filter(|a| !a.alive() && !a.looted && a.enabled).count(),
            shot.g.run.stats.metres,
            shot.g.run.hp
        );
        elapsed += count;
    }
    samples.flush().unwrap();
    drop(film);
    assert!(encoder.wait().unwrap().success());
    let ok = Command::new("ffmpeg")
        .current_dir(folder)
        .args([
            "-hide_banner",
            "-loglevel",
            "error",
            "-y",
            "-i",
            "frames.mp4",
            "-f",
            "f32le",
            "-ar",
            &AUDIO.to_string(),
            "-ac",
            "2",
            "-i",
            "music.pcm",
            "-c:v",
            "copy",
            "-c:a",
            "aac",
            "-b:a",
            "192k",
            "-af",
            &format!("volume=-1.7dB,afade=out:st={}:d=0.8", duration - 0.86),
            "-metadata",
            "title=Darkpole | The Hollow King",
            "-movflags",
            "+faststart",
            "gameplay.mp4",
        ])
        .status()
        .unwrap();
    assert!(ok.success());
}

struct Shot {
    name: &'static str,
    g: Game,
    ui: Ui,
    subject: Option<usize>,
    yaw: f32,
    pitch: f32,
}
fn aim(g: &Game, point: Vec3) -> (f32, f32) {
    let d = (point - g.eye()).normalize_or_zero();
    (bearing(d.flat()), d.y.asin())
}
fn equip(g: &mut Game, weapon: usize) {
    g.run.acquire(weapon, g.run.stock_level());
    assert!(g.run.equip(weapon, 0));
    g.weapon_changed();
    g.hands = Hands::default();
}
impl Shot {
    fn new(name: &'static str, w: &World) -> Self {
        use Page::*;
        let mut g =
            Game::new(w, if name == "Hunt" { Run::fresh(w) } else { Run::outfitted(w, Class::Soldier) });
        let mut ui = Ui::new(Default::default());
        let mut page = Play;
        let mut subject = None;
        g.run.seconds = 7.;
        g.place_tithes(w, false, 0.);
        g.banner = None;
        if matches!(name, "Stall" | "Ivar" | "Armour" | "Gunsmith" | "Powder") {
            g.run.scrap = 588;
            g.run.hides = 5;
            g.run.xp = 1560;
            g.run.pos = w.ground(vec2(6.25, 2171.5));
            (g.run.yaw, g.run.pitch) = aim(&g, w.shop(HOME).unwrap().counter() + Vec3::Y);
            if matches!(name, "Armour" | "Gunsmith" | "Powder") {
                g.purchase(w, HOME, Stock::Gun(6)).unwrap();
                assert!(g.run.equip(6, 0));
            }
            if matches!(name, "Gunsmith" | "Powder") {
                g.purchase(w, HOME, Stock::Suit(Armour::Gunner)).unwrap();
                assert!(g.change_armour(Armour::Gunner));
            }
        }
        match name {
            "Title" | "End" => page = Title,
            "Last Hearth" => {}
            "Atlas" => {
                g.run.waypoint = Some(Waypoint::Site(16));
                page = Map;
            }
            "North gate" => {
                g.run.pos = w.ground(SITES[HOME].pos + vec2(0., -19.));
                crate::capture::on_machine(&mut g, Tier::Wolf);
                g.motion.velocity = heading(0.).at(0.) * 22.;
            }
            "Glider" => {
                let center = SITES[8].pos;
                g.run.free[1..8].fill(true);
                let bell = w.near_points(center, 1.).find(|(_, p)| p.kind == PointKind::Seal(8)).unwrap().1;
                let x = Vec2::from_angle(bell.yaw);
                let z = x.perp();
                let p = center + z * 131. - x * 36.;
                g.run.pos = p.at(bell.pos.y + 51.);
                g.run.yaw = bearing(center - z * 21. - p) - 0.19;
                g.run.pitch = -0.14;
                g.motion.gliding = true;
                g.motion.air = true;
                g.motion.velocity = heading(g.run.yaw).at(0.) * 22.;
            }
            "Fleet" => {
                let ship = w
                    .tiles
                    .iter()
                    .flat_map(|t| &t.props)
                    .filter(|p| p.model == Model::Longship && w.terrain.features(p.pos.flat()).y > 0.67)
                    .min_by(|a, b| {
                        a.pos
                            .flat()
                            .distance_squared(vec2(1497., 1547.))
                            .total_cmp(&b.pos.flat().distance_squared(vec2(1497., 1547.)))
                    })
                    .unwrap();
                let f = heading(ship.yaw);
                let p = ship.pos.flat() - f * 29. - f.perp() * 16.;
                g.run.pos = w.ground(p);
                g.run.yaw = bearing(ship.pos.flat() - p);
                g.run.pitch = 0.183;
                crate::capture::on_machine(&mut g, Tier::Wolf);
                g.motion.velocity = heading(g.run.yaw).at(0.) * 11.;
            }
            "Hunt" => {
                subject = Some(crate::capture::hunting_lane(w, &mut g).unwrap());
            }
            "Ambush" => {
                let haul = g.run.tithes[0];
                let road = &w.tithe_roads[0];
                let f = road.forward(haul.distance(road, g.run.seconds));
                let start = w.safe_pos(haul.pos.flat() + f * 18.5 - f.perp() * 13.9, 0.63);
                g.run.pos = w.ground(start);
                (g.run.yaw, g.run.pitch) = aim(&g, haul.light() - Vec3::Y);
                g.run.waypoint = Some(Waypoint::Tithe(0));
            }
            "Scout" => {
                let captive = w.points[w.prisons[0]].pos;
                let start = captive.flat() + vec2(-1.6, 6.6);
                g.run.pos = w.ground(start);
                g.run.yaw = bearing(captive.flat() - start);
                g.run.pitch = -0.054;
                g.run.waypoint = Some(Waypoint::Rescue(0, captive.flat()));
            }
            "Powder" => {
                let center = SITES[1].pos;
                let seal = w.near_points(center, 1.).find(|(_, p)| p.kind == PointKind::Seal(1)).unwrap().1;
                let f = heading(seal.yaw);
                let keg = w
                    .near_points(center, 32.)
                    .find(|(_, p)| {
                        p.kind == PointKind::Barrel && ((p.pos.flat() - center).dot(f) - 22.).abs() < 0.1
                    })
                    .unwrap()
                    .1;
                g.run.pos = w.ground(w.safe_pos(center + f * 5. - f.perp() * 53., 0.55));
                for (j, a) in
                    g.actors.iter_mut().filter(|a| matches!(a.group, Group::Guard(1))).take(3).enumerate()
                {
                    let p = keg.pos.flat() + f * (j as f32 - 1.) * 1.8 + f.perp() * 1.23;
                    a.pos = w.ground(w.safe_pos(p, 0.52));
                    a.home = a.pos.flat();
                    a.waypoint = a.home;
                    a.yaw = seal.yaw;
                }
                (g.run.yaw, g.run.pitch) = aim(&g, keg.pos + Vec3::Y * 0.63);
            }
            "Cookfire" => {
                let point = w.points.iter().find(|p| p.kind == PointKind::Fire).unwrap();
                g.run.pos = w.ground(point.pos.flat() + vec2(1.1, 1.99));
                (g.run.yaw, g.run.pitch) = aim(&g, point.pos + Vec3::Y * 0.6);
                g.run.meat = 5;
                g.run.herbs = 4;
                page = Cook;
            }
            "Stall" => {
                let s = w.shop(HOME).unwrap();
                let f = heading(s.yaw);
                g.run.pos = w.ground(s.pos.flat() - f * 5.3 - f.perp() * 2.66);
                (g.run.yaw, g.run.pitch) = aim(&g, s.counter() + Vec3::Y * 1.56);
                g.run.yaw += 0.12;
            }
            "Ivar" | "Armour" => page = Trade(HOME),
            "Gunsmith" => page = Arsenal,
            "Beacon" | "Frostguard" => {
                let (_, seal) = w.near_points(SITES[1].pos, 1.).next().unwrap();
                let f = heading(seal.yaw);
                g.run.pos = w.ground(SITES[1].pos - f * 28.);
                g.run.yaw = seal.yaw;
                g.run.pitch = -1.72_f32.atan2(11.);
                g.scan(w);
                g.weapons(w, Controls { beacon: true, ..Default::default() }, 0.01);
                if name == "Frostguard" {
                    g.weapons(w, Controls { shot: true, ..Default::default() }, 0.01);
                    let team = g.run.squad.as_mut().unwrap();
                    team.elapsed = 2.59;
                    let side = heading(team.yaw()).perp();
                    let offset = if side.dot(f.perp()) < 0. { -1. } else { 1. };
                    let camera = team.vehicle() + side * offset * 4.9 + heading(team.yaw()) * 4.42;
                    g.run.pos = w.ground(w.safe_pos(camera, 0.45));
                    team.elapsed = 1.86;
                    g.run.yaw = bearing(team.vehicle() - g.run.pos.flat());
                    g.run.pitch = -0.09;
                }
            }
            "Briar" | "Bell" => {
                let center = SITES[1].pos;
                let seal = w.near_points(center, 1.).find(|(_, p)| p.kind == PointKind::Seal(1)).unwrap().1;
                let f = heading(seal.yaw);
                let clear = name == "Bell";
                g.run.yaw = seal.yaw;
                g.run.pitch = if clear { 0.173 } else { -0.037 };
                g.run.pos = w.ground(center - f * if clear { 10.7 } else { 32. });
                let mut n = 0;
                for (id, a) in g.actors.iter_mut().enumerate() {
                    if a.group.site() != Some(1) {
                        continue;
                    }
                    if clear {
                        a.hp = 0.;
                        a.enabled = false;
                        a.looted = true;
                    } else if matches!(a.group, Group::Guard(1)) {
                        if n < 3 {
                            let p = center - f * (18. - n as f32 * 4.71) + f.perp() * (n as f32 * 1.34 - 1.17);
                            a.pos = w.ground(w.safe_pos(p, 0.52));
                            a.home = a.pos.flat();
                            a.waypoint = a.home;
                            a.yaw = bearing(g.run.pos.flat() - a.home);
                            if n == 0 {
                                subject = Some(id);
                            }
                        }
                        n += 1;
                    }
                }
                if let Some((id, _)) = w.alarm(1) {
                    g.run.used.insert(id);
                }
            }
            _ => {
                let (site, gun) = match name {
                    "Garran" => (4, 2),
                    "Rime" => (8, 10),
                    "Voss" => (12, 11),
                    "Bishop" => (16, 12),
                    _ => (17, 13),
                };
                g.run.free[1..site].fill(true);
                g.run.xp = (SITES[site].challenge(false) - 1) * XP_PER_LEVEL;
                g.run.provision();
                equip(&mut g, gun);
                let center = SITES[site].pos;
                let (id, a) = g
                    .actors
                    .iter_mut()
                    .enumerate()
                    .find(|(_, a)| a.group.site() == Some(site) && a.kind.boss())
                    .unwrap();
                let origin = a.pos.flat();
                let dir = if site == 17 {
                    Vec2::Y
                } else {
                    Vec2::from_angle(
                        w.near_points(center, 1.).find(|(_, p)| p.kind == PointKind::Seal(site)).unwrap().1.yaw,
                    )
                    .perp()
                };
                let pos = if name == "King" {
                    w.safe_pos(center + vec2(8.9, -0.63), 0.5)
                } else {
                    w.safe_pos(origin + dir * if site == 17 { 24. } else { 13.7 } + dir.perp() * 1.72, 0.71)
                };
                a.yaw = bearing(pos - origin);
                a.wake(pos);
                a.can_see = true;
                a.cooldown = 0.047;
                if name == "Crown" {
                    a.hp = a.max_hp() * 0.68;
                }
                if matches!(site, 8 | 12 | 16) {
                    a.attack_count = 1;
                }
                g.run.pos = w.ground(pos);
                g.combat = 5.;
                let point = a.center();
                (g.run.yaw, g.run.pitch) = aim(&g, point);
                subject = Some(id);
            }
        }
        g.scan(w);
        g.banner = None;
        g.toast.clear();
        g.cues.clear();
        ui.in_game = page != Title;
        ui.open(page, &mut g);
        if name == "Title" {
            g.cues.clear();
            g.cue(Sound::Bell);
        }
        if name == "End" {
            g.cues.clear();
            g.cue(Sound::Bells);
        }
        if name == "Cookfire" {
            ui.selected = 2;
        }
        if name == "Gunsmith" {
            ui.inspect(&mut g, 6);
        }
        if name == "Powder" {
            g.run.fit(6, Kit::Hush).unwrap();
        }
        if name == "Armour" {
            let mut cmd = crate::ui::Commands::default();
            cmd.keys.insert(winit::keyboard::KeyCode::Tab);
            ui.input(w, &mut g, &mut crate::save::Settings::default(), &cmd, 0.);
        }
        ui.time = 4.;
        let yaw = g.run.yaw;
        let pitch = g.run.pitch;
        Self { name, g, ui, subject, yaw, pitch }
    }
    fn step(&mut self, w: &World, frame: u32, t: f32) {
        let g = &mut self.g;
        let ui = &mut self.ui;
        ui.time += 1. / RATE as f32;
        let mut input = Controls::default();
        let mut yaw = self.yaw;
        let mut pitch = self.pitch;
        match self.name {
            "Title" | "End" | "Atlas" => return,
            "Gunsmith" => {
                let mut cmd = crate::ui::Commands::default();
                use winit::keyboard::KeyCode::{ArrowDown, Enter};
                if frame == 39 {
                    cmd.keys.insert(ArrowDown);
                }
                if frame == 94 {
                    cmd.keys.insert(Enter);
                }
                ui.input(w, g, &mut Settings::default(), &cmd, 1. / RATE as f32);
                return;
            }
            "Cookfire" | "Ivar" | "Armour" => {
                let mut cmd = crate::ui::Commands::default();
                if self.name == "Armour" && matches!(frame, 12 | 24)
                    || self.name == "Ivar" && matches!(frame, 6 | 12 | 18 | 24 | 30 | 36)
                {
                    cmd.keys.insert(winit::keyboard::KeyCode::ArrowDown);
                }
                if frame == 65 {
                    cmd.keys.insert(winit::keyboard::KeyCode::Enter);
                }
                ui.input(w, g, &mut Settings::default(), &cmd, 1. / RATE as f32);
                return;
            }
            "Last Hearth" => {
                yaw = -0.68 * smooth(0.63, 1.68, t) - 0.23 * smooth(1.65, 5.8, t);
                pitch = 0.05 - 0.166 * smooth(0.45, 1.51, t);
                if t < 1.046 {
                    input.movement = Vec2::Y;
                }
                input.interact = frame == 94;
            }
            "Stall" => {
                let (y, p) = aim(g, w.shop(HOME).unwrap().counter() + Vec3::Y * 1.35);
                yaw += wrap(y - yaw) * smooth(0., 1.23, t);
                pitch += (p - pitch) * smooth(0., 1.24, t);
                if t < 0.9 {
                    input.movement = Vec2::Y * 0.66;
                }
                input.interact = frame == 89;
            }
            "Beacon" => {
                yaw -= 0.119 * (1. - smooth(0.07, 0.76, t));
                input.shot = frame == 62;
            }
            "Frostguard" => {
                let team = g.run.squad.as_ref().unwrap();
                yaw = bearing(team.vehicle() - g.run.pos.flat()) + 0.22 * smooth(0.1, 1.1, t);
                pitch += 0.056 * smooth(1.5, 3.35, t);
            }
            "North gate" => {
                input.movement = Vec2::Y;
                input.sprint = t > 0.47;
                yaw = -0.761 * smooth(1.29, 2.59, t);
                pitch = -0.059 - 0.067 * smooth(1.08, 2.4, t);
            }
            "Glider" => {
                yaw += 0.31 * smooth(-0.45, 3.28, t);
                pitch += 0.203 * smooth(0.13, 2.73, t);
            }
            "Fleet" => {
                input.movement = Vec2::Y * 0.44;
                yaw -= t * 0.255;
                pitch += 0.029 * smooth(0.1, 1.86, t);
            }
            "Hunt" => {
                input.crouch = true;
                input.aim = t > 0.43 && t < 1.44;
                input.shot = frame == 79;
                if let Some(a) = self.subject.map(|id| &g.actors[id]).filter(|a| a.alive()) {
                    (yaw, pitch) = aim(g, a.center());
                } else {
                    pitch = g.run.pitch - 0.04 / RATE as f32;
                    yaw = g.run.yaw;
                    input.movement = Vec2::Y;
                }
            }
            "Ambush" => {
                input.aim = (0.56..1.61).contains(&t);
                input.fire = (1.06..1.44).contains(&t);
                let target = g.run.tithes[0].light();
                let low = 1. - smooth(0.04, 1., t) + smooth(1.56, 2.49, t) * 1.49;
                (yaw, pitch) = aim(g, target - Vec3::Y * low);
                if t > 1.74 {
                    input.movement = vec2(-0.73, -0.52);
                }
            }
            "Scout" => {
                if t < 0.76 {
                    input.movement = Vec2::Y;
                }
                input.interact = frame == 69;
                pitch -= 0.219 * smooth(0.34, 1.09, t) - 0.12 * smooth(1.11, 1.91, t);
                yaw += 0.13 * smooth(1.33, 3.22, t);
            }
            "Powder" => {
                input.aim = (0.42..1.89).contains(&t);
                input.shot = frame == 86;
            }
            "Briar" => {
                if self.subject.is_none_or(|n| !g.alive(n)) {
                    self.subject = g
                        .active
                        .iter()
                        .copied()
                        .filter(|&id| {
                            let a = &g.actors[id];
                            g.alive(id)
                                && a.group.site() == Some(1)
                                && w.visible(g.eye(), a.head())
                                && wrap(bearing(a.pos.flat() - g.run.pos.flat()) - g.run.yaw).abs() < 0.71
                        })
                        .min_by(|&i, &j| {
                            g.actors[i]
                                .pos
                                .distance_squared(g.eye())
                                .total_cmp(&g.actors[j].pos.distance_squared(g.eye()))
                        });
                }
                yaw = g.run.yaw;
                pitch = g.run.pitch;
                if let Some(id) = self.subject {
                    let (y, p) = aim(g, g.actors[id].center());
                    yaw += wrap(y - yaw).clamp(-0.026, 0.026);
                    pitch += (p - pitch).clamp(-0.014, 0.014);
                    input.fire = t > 0.55;
                }
                input.aim = (0.41..1.91).contains(&t);
                input.movement = if t < 1.62 { Vec2::Y } else { vec2(0.28, 0.2) };
            }
            "Bell" => {
                if t < 1.17 {
                    input.movement = Vec2::Y;
                }
                input.interact = frame == 77;
                pitch += 0.127 * smooth(0.13, 1.77, t);
                yaw += 0.26 * smooth(1.53, 2.86, t);
            }
            _ => {
                let actor = &g.actors[self.subject.unwrap()];
                let point = actor.center();
                let (y, p) = aim(g, point);
                yaw = g.run.yaw + wrap(y - g.run.yaw).clamp(-0.019, 0.019);
                pitch = g.run.pitch + (p - g.run.pitch).clamp(-0.011, 0.011);
                match self.name {
                    "Garran" => {
                        input.shot = frame == 37 || frame == 99;
                        input.movement = vec2(if t > 0.43 { 1. } else { 0. }, -0.74);
                    }
                    "Rime" => {
                        input.movement = vec2(1., -0.31);
                        input.shot = frame == 27 || frame == 65 || frame == 99;
                        pitch -= 0.008 * smooth(0.68, 1.6, t);
                    }
                    "Voss" => {
                        input.movement = vec2(0.7, 0.24);
                        input.fire = t > 0.66;
                    }
                    "Bishop" => {
                        input.shot = frame == 34 || frame == 89;
                        input.movement = vec2(-0.72, 0.72);
                    }
                    "Crown" => {
                        input.shot = frame == 29;
                        if t > 2.09 {
                            input.movement = Vec2::X;
                        }
                        pitch -= 0.0014;
                    }
                    "King" => {
                        input.movement = vec2(0.48, 0.19);
                        input.fire = t > 1.29;
                        pitch += 0.004;
                    }
                    _ => unreachable!(),
                }
            }
        }
        input.look = vec2(wrap(yaw - g.run.yaw), g.run.pitch - pitch) * g.zoom().powf(0.82);
        for _ in 0..2 {
            g.update(w, input, 0.5 / RATE as f32);
            input = input.held();
        }
        if self.name == "Stall" {
            ui.signal(g);
        }
        assert!(
            g.signal == Signal::None,
            "{} at frame {frame} ended with {:?} / {}",
            self.name,
            g.signal,
            g.note
        );
    }
}

/// The showcase uses the same hit detection and interactions as a player.
/// Exercise them with no GPU or encoder so changes to layouts are caught.
#[test]
fn recorded_inputs_reach_their_targets() {
    let w = test_world();
    for &(name, count) in CUTS {
        let mut shot = Shot::new(name, w);
        for frame in 0..count {
            shot.step(w, frame, frame as f32 / RATE as f32);
        }
        let g = &shot.g;
        match name {
            "Last Hearth" => assert!(g.dialogue.is_some()),
            "North gate" => assert!(g.run.stats.metres > 85.),
            "Glider" => {
                assert!(g.motion.gliding && g.run.stats.metres > 58.);
                assert_eq!(g.run.objective(), 8);
            }
            "Fleet" => assert!(g.run.stats.metres > 25.),
            "Hunt" => assert!(!g.alive(shot.subject.unwrap())),
            "Ambush" => assert!(!g.run.tithes[0].moving()),
            "Scout" => assert_eq!(g.run.scout, Some(0)),
            "Cookfire" => assert!(g.run.broth > 0.),
            "Gunsmith" => {
                assert_eq!(g.run.fittings[6].installed, Kit::Hush);
                assert_eq!(g.run.scrap, 183);
            }
            "Stall" => assert_eq!(shot.ui.page, Page::Trade(HOME)),
            "Ivar" => {
                assert_eq!(g.run.weapon(), 6);
                assert_eq!(g.run.scrap, 423);
            }
            "Armour" => {
                assert_eq!(g.run.armour.worn, Armour::Gunner);
                assert_eq!(g.run.weapon(), 6);
                assert_eq!(g.run.scrap, 233);
            }
            "Beacon" => assert!(g.run.squad.is_some()),
            "Frostguard" => assert!(g.run.squad.as_ref().unwrap().phase() == Phase::Covering),
            "Powder" => assert!(
                g.run.stats.slain >= 2 && g.run.used.iter().any(|&i| w.points[i].kind == PointKind::Barrel),
                "Powder shot killed {}. Interactions {:?}",
                g.run.stats.slain,
                g.run.used
            ),
            "Briar" => assert!(g.run.stats.slain >= 2),
            "Bell" => assert!(g.run.free[1]),
            "Crown" => assert!(g.actors[shot.subject.unwrap()].phase > 0),
            _ => {}
        }
    }
}
