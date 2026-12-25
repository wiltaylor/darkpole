use super::*;
use glam::vec3;
use std::f32::consts::{FRAC_PI_2 as RIGHT, PI, TAU};

pub const SEED: u32 = 0x51a7_0f12;

impl World {
    pub fn new() -> Self {
        let mut world = Self {
            hunt_tracks: Default::default(),
            hunt_paths: Default::default(),
            tithe_roads: Default::default(),
            roads: Default::default(),
            terrain: Terrain::new(),
            tiles: (0..TILES * TILES).map(|_| Tile::default()).collect(),
            points: vec![],
            camps: vec![],
            posts: vec![],
            letters: [0; TOWNS],
            quest_points: std::array::from_fn(|_| vec![]),
            prisons: [0; TOWNS],
            allies: vec![],
            shops: vec![],
            motor_pools: vec![],
            shelters: [Vec3::ZERO; TOWNS],
        };
        let mut rng = Rng::new(SEED);
        world.fortress();
        for i in 1..SITE_COUNT {
            world.settlement(i, &mut rng);
        }
        world.ice_fleet();
        world.lookouts();
        world.wilderness(&mut rng);
        world.hunt_paths = spoor::trails(&world);
        world.hunt_tracks =
            world.hunt_paths.map(|[a, b, c, _]| [spoor::tracks(&world, a, b), spoor::tracks(&world, b, c)]);
        world.tithe_roads = std::array::from_fn(|i| TitheRoad::new(&world, i));
        world.clear_gate_roads();
        world.roads = navigation::Roads::new(&world);
        // Append the new loot after all original point and scout identifiers.
        world.quest_sites();
        world.dress_wilds();
        world.south_road();
        // Keep the wreck off the cart track and its loose starter accessible.
        let courier = world.ground(SITES[HOME].pos + COURIER_HULL);
        world.solid(courier, COURIER_YAW, vec2(0.55, 1.53), 0.86);
        world
    }
    // The supply road climbs the last ridge directly to the south gate.
    // Dress it after the seeded passes so old saves keep their point IDs.
    fn south_road(&mut self) {
        let home = SITES[HOME].pos;
        self.terrain.supply_road();
        let mut remove = vec![];
        for tile in &mut self.tiles {
            tile.props.retain(|prop| {
                let d = prop.pos.flat() - home;
                if (63. ..365.).contains(&d.y) && d.x.abs() < 7. {
                    remove.push(prop.pos);
                    return false;
                }
                true
            });
        }
        for tile in &mut self.tiles {
            tile.solids.retain(|s| !remove.contains(&s.pos));
        }
        let hull = self.ground(home + LORRY_OFFSET);
        self.solid(hull, LORRY_YAW, vec2(1.33, 3.82), 1.65);
        self.solid(hull + (heading(LORRY_YAW) * 1.85).at(0.), LORRY_YAW, vec2(1.27, 1.01), 2.48);
        for offset in WATCH_FIRES {
            self.solid(self.ground(home + offset), 0., vec2(0.48, 0.48), 1.42);
        }
    }
    // Remove stray boulders and trees on the run out from the town arches
    // after generating the wilderness. Skipping them in the random pass
    // changes subsequent placements and breaks old collectible IDs.
    fn clear_gate_roads(&mut self) {
        for bay in &self.motor_pools[1..] {
            let dir = heading(bay.yaw);
            let center = bay.pos.flat() + dir * 43.;
            let mut remove = Vec::new();
            for i in self.near_tiles(center, 44.) {
                for prop in &self.tiles[i].props {
                    if !matches!(prop.model, Rock | Glacier | Stump | Pine | Fir | Snag | Grave | Gibbet) {
                        continue;
                    }
                    let delta = prop.pos.flat() - bay.pos.flat();
                    if (23. ..72.).contains(&delta.dot(dir)) && dir.perp_dot(delta).abs() < 5.5 {
                        remove.push(prop.pos);
                    }
                }
            }
            for i in self.near_tiles(center, 44.) {
                let tile = &mut self.tiles[i];
                tile.props.retain(|p| !remove.contains(&p.pos));
                tile.solids.retain(|s| !remove.contains(&s.pos));
            }
        }
    }
    pub(super) fn solid(&mut self, pos: Vec3, yaw: f32, half: Vec2, height: f32) {
        let solid = Solid { pos, axis: Vec2::from_angle(yaw), half, height };
        for idx in self.near_tiles(pos.flat(), half.length() + 2.5) {
            self.tiles[idx].solids.push(solid);
        }
    }
    fn place(&mut self, model: Model, p: Vec2, yaw: f32, scale: Vec3, tint: f32) {
        let pos = self.ground(p);
        let prop = Prop { model, pos, yaw, scale, tint };
        if let Some((half, height)) = model.bounds() {
            self.solid(pos, yaw, half * scale.flat(), height * scale.y);
            if model == Longship {
                self.solid(pos, yaw, vec2(0.26, 0.26) * scale.flat(), 14.6 * scale.y);
            } else if let Sanctum(site) = model {
                // The tower above the nave intercepts projectiles and gliders.
                let high = match site {
                    4 => 41.,
                    8 => 45.,
                    12 => 49.,
                    16 => 48.,
                    _ => 35.,
                };
                self.solid(
                    pos + Vec3::Y * 16.7 * scale.y,
                    yaw,
                    vec2(4.6, 5.) * scale.flat(),
                    (high - 16.) * scale.y,
                );
            }
        } else if model == Chimes {
            for side in [-1., 1.] {
                let foot = pos + (Vec2::from_angle(yaw) * side * 2.16 * scale.x).at(0.);
                self.solid(foot, yaw, vec2(0.47, 0.56) * scale.flat(), 7. * scale.y);
            }
        } else if model == Stocks {
            for s in [-1., 1.] {
                self.solid(pos + (Vec2::from_angle(yaw) * s * 1.29).at(0.), yaw, vec2(0.15, 0.15), 3.12);
            }
        } else if model == Hall {
            let x = Vec2::from_angle(yaw);
            let z = x.perp();
            let width = 4.65;
            let depth = 4.5;
            for side in [-1., 1.] {
                self.solid(pos + (x * side * width).at(0.), yaw, vec2(0.19, depth), 5.1);
                for sign in [-1., 1.] {
                    self.solid(pos + (z * sign * depth + x * side * 2.92).at(0.), yaw, vec2(1.76, 0.19), 5.1);
                }
                self.solid(pos + (z * side * depth).at(3.89), yaw, vec2(1.16, 0.19), 1.25);
            }
            self.solid(pos + Vec3::Y * 5.4, yaw, vec2(4.8, 4.65), 1.33);
            // Workbench, cot and storage on the walls leave the aisle clear.
            for (dx, dz, half, h) in [
                (-3.78, 1.72, vec2(0.59, 1.71), 1.07),
                (-3.66, -2.12, vec2(0.78, 1.42), 0.66),
                (3.76, -2.48, vec2(0.63, 0.89), 1.44),
                (3.76, 2.48, vec2(0.63, 0.89), 1.44),
            ] {
                self.solid(pos + (x * dx + z * dz).at(0.), yaw, half, h);
            }
        } else if matches!(model, Gate | Arch) {
            for i in [-1., 1.] {
                let wide = if model == Gate { 5.6 } else { 3.3 };
                let delta = Vec2::from_angle(yaw) * i * scale.x * wide;
                let foot = pos + delta.at(0.);
                self.solid(
                    foot,
                    yaw,
                    vec2(1.45, 1.75) * scale.flat(),
                    scale.y * if model == Gate { 10. } else { 6. },
                );
                self.solid(foot, yaw, vec2(1.705, 1.975) * scale.flat(), scale.y * 1.55);
            }
            // Solid masonry above the lane stops bullets and low gliders.
            let (span, base, top) = if model == Gate { (7.15, 9.675, 14.225) } else { (3.3, 5.84, 8.8) };
            self.solid(
                pos + Vec3::Y * (base * scale.y + 0.7),
                yaw,
                vec2(span, 1.74) * scale.flat(),
                (top - base) * scale.y - 0.7,
            );
        }
        self.tiles[tile_idx(p)].props.push(prop);
    }
    pub(super) fn prop(&mut self, model: Model, p: Vec2, yaw: f32, size: f32) {
        self.place(model, p, yaw, Vec3::splat(size), 1.);
    }
    pub(super) fn point(&mut self, kind: PointKind, p: Vec2, yaw: f32) {
        let pos = self.ground(p);
        let id = self.points.len();
        self.points.push(Point { pos, kind, yaw });
        self.tiles[tile_idx(p)].points.push(id);
    }
    // Repurpose a stack of crates. Preserve the exact footprint, all
    // collectible IDs and the procedural layout used by old checkpoints.
    fn counter(&mut self, site: usize, p: Vec2, yaw: f32, size: f32) {
        let pos = self.ground(p);
        let (half, _) = Boxes.bounds().unwrap();
        self.solid(pos, yaw, half * size, 2.55);
        self.shops.push(Shop { site, pos, yaw });
    }
    fn fortress(&mut self) {
        let c = SITES[HOME].pos;
        for side in 0..4 {
            let a = side as f32 * RIGHT;
            let out = heading(a);
            let x = out.perp();
            let g = c + out * 47.;
            self.prop(Gate, g, a, 1.);
            self.prop(Watch, g + x * 9.6, a, 1.16);
            self.prop(Watch, g - x * 9.6, a, 1.16);
            self.prop(Spire, g + x * 47., a, 1.24);
            for s in [-1., 1.] {
                for n in 0..4 {
                    self.prop(Wall, g + x * (s * (12. + 10. * n as f32)), a, 1.);
                }
                self.prop(Lamp, g + x * s * 4.5 - out * 5., a, 1.25);
                self.prop(Banner, g + x * s * 6. - out * 3., a, 1.3);
            }
        }
        // An unobstructed cross of streets through the four gates.
        for (kind, x, y, a, size) in [
            (Chapel, -24., -30., 0., 1.28),
            (Mill, 29., 32., PI, 1.1),
            (Forge, 16., -17., RIGHT, 1.2),
            (Lodge, 30., -31., 0., 1.35),
            (Cabin, 33., -14., RIGHT, 1.15),
            (Spire, 15., -35., 0., 0.95),
            (Lodge, -33., -12., -RIGHT, 1.15),
            (Market, -15., -11., -RIGHT, 1.4),
            (Monument, -11., -28., 0., 0.94),
            (Spire, -37., -34., 0., 1.),
            (Lodge, 13., 28., PI, 1.26),
            (Cabin, -16., 26., PI, 1.3),
            (Chapel, -32., 29., PI, 1.),
            (Cabin, 32., 13., RIGHT, 1.1),
            (Anvil, 7., -9., -0.3, 1.),
            (Market, 12., 11., RIGHT, 1.33),
            (Market, -13., 12., -RIGHT, 1.35),
            (Boxes, 8.6, 12., 0.4, 0.7),
            (Wagon, -19., 7., 1., 1.),
            (Barricade, -9., -17., 0.33, 1.),
            (Wagon, 21., -7., 1.2, 1.),
            (Shrine, -10., 3., 0., 1.),
            (Banner, 6.1, 5., -0.5, 1.),
            (Banner, -6.5, 9., 0.35, 1.),
            (ArrowSign, -3.9, -6., 0., 1.),
            (Pine, -9., 14., 0., 1.8),
            (Pine, 11., 16., 0., 1.56),
            (Fir, 7.4, -24., 0., 1.31),
            (Fir, -10., -8., 0., 1.15),
            (Pine, -8., -35., 0., 1.4),
            (Pine, 32., -23., 0., 1.85),
            (Pine, -33., 9., 0., 1.44),
            (Pine, -13., -22., 0., 1.),
            (Pine, 38., 17., 0., 1.25),
            (Pine, -38., -19., 0., 1.1),
            (Pine, -21., 34., 0., 1.4),
            (Pine, -9., 32., 0., 1.),
            (Torch, -3.8, 13., 0., 1.),
            (Torch, 3.8, 13., 0., 1.),
            (Lamp, 5., -6., 0., 1.),
            (Lamp, 5., -25., 0., 1.),
            (Lamp, -5., -24., PI, 1.),
            (Lamp, -5., -13., PI, 1.),
            (Lamp, 6., 20., 0., 1.),
            (Lamp, -6., 20., PI, 1.),
        ] {
            self.prop(kind, c + vec2(x, y), a, size);
        }
        self.counter(HOME, c + vec2(6.8, 9.2), -0.3, 0.84);
        self.motor_pools.push(MotorPool { site: HOME, pos: self.ground(c + vec2(3.28, 1.8)), yaw: -0.067 });
        self.point(PointKind::Fire, c + POT_OFFSET, 0.);
        self.point(PointKind::Cache, c + SUPPLIES_OFFSET, -0.45);
        for (x, z, name, line) in [
            (
                CAPTAIN_OFFSET.x,
                CAPTAIN_OFFSET.y,
                "Yrsa  /  Captain",
                "My brother stands watch at Briar's End. I buried him last spring. Kill the garrison, then cut the rope on the soul bell.",
            ),
            (
                COOK_OFFSET.x,
                COOK_OFFSET.y,
                "Edda  /  Cook",
                "Dress a stag for meat. Those red berries growing wild are good in a stew. Bring both to my fire.",
            ),
            (
                6.3,
                -11.,
                "Tove  /  Scout",
                "Crouch in the pines. A bolt or a knife leaves no sound for the dead to follow. Cut their red horn wire before they call for help.",
            ),
            (
                RUNE_OFFSET.x,
                RUNE_OFFSET.y,
                "Rune  /  Machinist",
                "The crews know your name now. Use {use} at a snowmobile in any free town. We charge for a fresh machine, never for climbing back on.",
            ),
            (
                3.7,
                -38.,
                "Haakon  /  Watch",
                "Open the atlas with M. Mark a bell to see it on your compass. Once you've taken a town you can travel straight back.",
            ),
            (
                -9.,
                15.,
                "Kari  /  Fifer",
                "Find the four fires on your map. Santa stole them from the hearth and bound them to his tithe sleds. Shoot the lanterns to break the spell.",
            ),
            (
                9.,
                -32.,
                "Tor  /  Keeper",
                "Four wardens, four seals on the King's heart. Free each warden's three towns and they'll come out to fight.",
            ),
        ] {
            self.allies.push(Ally { site: HOME, pos: c + vec2(x, z), name, line });
        }
    }
    fn settlement(&mut self, i: usize, rng: &mut Rng) {
        let s = SITES[i];
        let c = s.pos;
        let town = s.kind == SiteKind::Town;
        let throne = i == CITADEL;
        let angle = if throne { 0. } else { rng.index(8) as f32 * PI * 0.25 };
        let (x, z) = (Vec2::from_angle(angle), Vec2::from_angle(angle).perp());
        let local = |a: f32, b: f32| c + x * a + z * b;
        self.point(PointKind::Seal(i), c, angle);
        for side in [-1., 1.] {
            let foot = self.ground(local(1.43 * side, 0.));
            self.solid(foot, angle, vec2(0.27, 0.27), 5.5);
        }
        self.point(PointKind::Fire, local(-6., 4.), angle);
        self.point(PointKind::Cache, local(-8., 4.), angle);
        if town {
            // Point down the clear lane through the town arch.
            self.motor_pools.push(MotorPool {
                site: i,
                pos: self.ground(local(-3.1, 13.9)),
                yaw: bearing(z + x * 0.146),
            });
            let (name, line) = survivor(i);
            self.allies.push(Ally { site: i, pos: local(-4.34, 5.18), name, line });
            let story = &STORIES[town_number(i).unwrap()];
            self.shelters[town_number(i).unwrap()] = self.ground(local(8.9, 0.12));
            self.allies.push(Ally { site: i, pos: local(6.45, 4.5), name: story.contact, line: story.line });
            let side = if i.is_multiple_of(2) { 1. } else { -1. };
            self.point(PointKind::Alarm(i), local(side * 14., 17.), angle);
            let landmark = match i {
                1 | 6 => Mill,
                2 => Lodge,
                3 => Pine,
                5 => Longship,
                7 | 14 => Chapel,
                9 => Kiln,
                13 => Chimes,
                15 => Ossuary,
                _ => Forge,
            };
            let size = match i {
                3 => 2.66,
                9 => 1.94,
                13 | 15 => 2.,
                _ => 1.3,
            };
            self.prop(landmark, local(0., -26.), angle, size);
            for side in [-1., 1.] {
                for j in 0..4 {
                    let kind = match rng.index(7) {
                        0 if s.region == 2 => Forge,
                        1 => Lodge,
                        2 => Crypt,
                        3 => Tent,
                        _ => Cabin,
                    };
                    let (dist, skew, turn) = match (i - 1) % 4 {
                        0 => (if j == 0 || j == 3 { 26. } else { 20. }, 0., 0.),
                        1 => (
                            if j % 2 == 0 { 32. } else { 24. },
                            side * 3.5,
                            if j == 0 { -0.37 * side } else { 0. },
                        ),
                        _ => (
                            if j == 1 || j == 3 { 28. } else { 22. },
                            if side > 0. { -3. } else { 3. },
                            (j as f32 - 1.) * 0.18 * side,
                        ),
                    };
                    let p = local((dist + rng.range(-0.7, 1.3)) * side, j as f32 * 16. - 23. + skew);
                    let rotation = angle + side * RIGHT + turn + rng.range(-0.12, 0.12);
                    let size = rng.range(0.9, 1.18);
                    if j == 1 && side < 0. || j == 2 && side > 0. {
                        self.prop(Hall, p, rotation, 1.);
                        if side < 0. {
                            self.letters[s.region * 3 + (i - 1) % 4] = self.points.len();
                        }
                        self.point(PointKind::Cache, p + Vec2::from_angle(rotation) * 3.25, rotation);
                    } else {
                        let feature = match (i, j, side > 0.) {
                            (1, 3, _) | (3, 0, false) => Woodpile,
                            (2, 2, false) | (2, 1, true) | (3, 3, true) => Tannery,
                            (5, 3, false) | (6, 3, false) | (7, 0, true) => Wreck,
                            (9, 1, true) | (10, 3, false) | (11, 0, false) | (11, 3, true) => Kiln,
                            (13, 0, _) | (14, 3, false) | (15, 0, true) => Ossuary,
                            (7, 3, false) | (13, 3, true) | (15, 3, false) => Chimes,
                            _ => kind,
                        };
                        self.prop(feature, p, rotation, if feature == Wreck { 0.776 } else { size });
                    }
                }
                self.prop(Palisade, local(11. * side, 34.), angle, 1.14);
                self.prop(Stakes, local(7.7 * side, 36.), angle, 1.);
                self.prop(Torch, local(5.7 * side, 33.), angle, 1.);
                self.prop(Barricade, local(side * 7., 12. * side), angle + side * 0.35, 1.);
                if side > 0. {
                    self.counter(i, local(-9., 13.), angle, 0.89);
                } else {
                    self.prop(Boxes, local(9., -13.), angle, 0.89);
                }
                self.prop(Lamp, local(side * 11., -3.1), angle, 1.);
                self.prop(Grave, local(side * 5., -6.), angle, 1.1);
                let object = match i {
                    1 => Woodpile,
                    2 | 3 => Tannery,
                    5 | 6 => Cairn,
                    7 => Chimes,
                    9 | 10 => Anvil,
                    11 => Kiln,
                    13 | 15 => Ossuary,
                    14 => Monument,
                    _ => Grave,
                };
                self.prop(
                    object,
                    local(side * 10., -15.8),
                    angle + side * 0.29,
                    if object == Kiln { 0.72 } else { 1. },
                );
                if matches!(i, 3 | 7 | 13 | 15) {
                    for n in 0..4 {
                        self.prop(
                            if i == 3 { Stump } else { Grave },
                            local(side * (5. + n as f32 * 1.88), -9.3),
                            angle,
                            0.77,
                        );
                    }
                }
                self.prop(Gibbet, local(side * 5., 23.), angle, 1.15);
                self.point(PointKind::Barrel, local(side * 5.8, 10. * side), angle);
                self.point(PointKind::Barrel, local(side * 11., 22. * side), angle);
                self.prop(Blood, local(side * 4., 23.), angle, 1.3);
            }
            self.prop(Arch, local(0., 34.), angle, 1.35);
            self.prop(Wagon, local(-11., 22.), angle + 0.6, 1.);
            if s.region == 2 {
                for j in 0..3 {
                    self.prop(Chimney, local(16. + j as f32 * 7., -35.), angle, 1.2);
                }
            }
            if s.region == 3 || i == 3 {
                self.prop(Spire, local(-16., -36.), angle, 0.8);
            }
        } else {
            let k = if throne { 1.45 } else { 1. };
            self.prop(Sanctum(i), local(0., -39. * k), angle, 1.6 * k);
            for side in [-1., 1.] {
                self.prop(Spire, local(12. * k * side, -38. * k), angle, 1.8 * k);
                self.prop(Watch, local(22. * k * side, -33. * k), angle, 1.36 * k);
                self.prop(Watch, local(12. * k * side, 35. * k), angle, 1.16 * k);
                for j in 0..4 {
                    self.prop(Wall, local(side * 38. * k, (j as f32 * 10. - 15.) * k), angle + RIGHT, k);
                    self.prop(Monument, local(31. * k * side, (j as f32 * 16. - 24.) * k), angle, 0.87 * k);
                }
                for j in 0..3 {
                    let pos = local((12. + (j % 2) as f32 * 9.) * side, (j as f32 - 1.) * 15.);
                    let kind = if throne { Rib } else { [Snag, Glacier, Chimney, Monument][s.region] };
                    self.prop(kind, pos, angle + side * RIGHT, 1.1);
                    self.prop(Torch, pos - x * 3. * side, angle, 1.25);
                    self.point(PointKind::Barrel, pos + z * 3., angle);
                }
                let detail = if throne { Chimes } else { [Tannery, Glacier, Kiln, Ossuary][s.region] };
                self.prop(detail, local(side * 23. * k, 25. * k), angle + side * 0.61, 1.51 * k);
                self.prop(detail, local(side * 21. * k, -22. * k), angle + side * 0.61, 1.19 * k);
                self.prop(Gibbet, local(side * 6., 28. * k), angle, 1.4 * k);
                self.prop(Altar, local(side * 8., 6.), angle, 1.);
                self.prop(Shrine, local(side * 6., -6.), angle, 1.);
            }
            self.prop(Gate, local(0., 35. * k), angle, k);
        }
        for _ in 0..60 {
            let p = c + rng.dir() * rng.range(s.radius() * 0.74, s.radius() + 12.);
            if self.clear(p, 2.7) && self.terrain.features(p).x < 0.25 {
                let kind = match rng.index(8) {
                    0 => Rock,
                    1 => Grave,
                    2 => Stump,
                    3 => Gibbet,
                    4 => Shrub,
                    _ => [Pine, Glacier, Snag, Fir][s.region],
                };
                self.prop(kind, p, rng.unit() * TAU, rng.range(0.61, 1.36));
            }
        }
    }
    fn ice_fleet(&mut self) {
        // The drowned fleet is trapped beyond the road. Lit prows on the
        // frozen Mere lead to stores of ammunition and lost blue relics.
        for (j, (x, z, angle, size)) in [
            (1379., 1630., -0.52, 1.36),
            (1497., 1547., 0.71, 1.64),
            (1570., 1559., -0.83, 0.95),
            (1651., 1467., 0.34, 1.11),
            (1118., 1431., -0.21, 1.45),
            (1446., 1263., 0.47, 1.26),
            (2438., 2018., 0.19, 1.58),
            (2670., 1890., 1.25, 1.1),
            (820., 461., -0.57, 1.21),
            (984., 370., 0.49, 1.44),
        ]
        .into_iter()
        .enumerate()
        {
            let p = vec2(x, z);
            if self.terrain.features(p).x > 0.16 || self.terrain.features(p).y < 0.64 || !self.clear(p, 21.) {
                continue;
            }
            let full = j % 3 == 1;
            self.prop(if full { Longship } else { Wreck }, p, angle, size);
            let shore = p - heading(angle) * (size * 2.7 + 0.97);
            self.point(if full { PointKind::Relic } else { PointKind::Cache }, shore, angle);
            for s in [-1., 1.] {
                self.prop(
                    Glacier,
                    p + Vec2::from_angle(angle) * (s * 7. * size) + heading(angle) * 1.61,
                    angle,
                    0.68 * size,
                );
            }
        }
    }
    fn lookouts(&mut self) {
        let mut rng = Rng::new(887);
        for (id, site) in SITES.iter().enumerate() {
            let distance = if id == HOME { 139. } else { 167. };
            let mut choices = vec![];
            for n in 0..48 {
                let p = site.pos + heading(n as f32 * TAU / 48.) * distance;
                if self.clear(p, 7.)
                    && self.terrain.features(p).max_element() < 0.06
                    && self.terrain.slope(p).length() < 0.24
                {
                    choices.push(p);
                }
            }
            if let Some(&p) = choices.iter().max_by(|&&a, &&b| self.height(a).total_cmp(&self.height(b))) {
                self.lookout(p, bearing(site.pos - p));
            }
        }
        for i in 0..self.terrain.roads.len() {
            let n = self.terrain.roads[i].len();
            let step = 22;
            for j in (step..n.saturating_sub(14)).step_by(step + 9) {
                let road = self.terrain.roads[i][j];
                let side = (self.terrain.roads[i][j + 1] - road).normalize().perp();
                let p = road + side * if rng.unit() < 0.5 { 18. } else { -18. };
                if self.clear(p, 8.)
                    && self.terrain.features(p).max_element() < 0.06
                    && self.terrain.slope(p).length() < 0.23
                    && SITES.iter().all(|s| p.distance(s.pos) > 266.)
                {
                    self.lookout(p, bearing(road - p));
                }
            }
        }
    }
    fn lookout(&mut self, p: Vec2, yaw: f32) {
        self.terrain.foundation(p, 7.5);
        self.prop(Lookout, p, yaw, 1.);
        self.point(PointKind::Ladder, p - heading(yaw) * 2.88, yaw);
    }
    fn wilderness(&mut self, rng: &mut Rng) {
        // Hand-authored roadside bivouacs cover the early approaches to both routes.
        for p in [vec2(-86., 2020.), vec2(147., 2041.), vec2(-379., 2024.)] {
            self.terrain.foundation(p, 12.);
            self.camp(p);
        }
        // Jittered grid keeps distant valleys populated without regular lines of props.
        for gz in -10..10 {
            for gx in -10..10 {
                let p = vec2(gx as f32 + 0.5, gz as f32 + 0.5) * 306. + rng.offset(97.);
                if SITES.iter().any(|s| s.pos.distance(p) < 158.) || self.terrain.features(p).y > 0.4 {
                    continue;
                }
                let p = (0..20)
                    .map(|_| p + rng.offset(68.))
                    .min_by(|a, b| self.terrain.slope(*a).length().total_cmp(&self.terrain.slope(*b).length()))
                    .unwrap();
                if !self.clear(p, 18.)
                    || self.terrain.features(p).max_element() > 0.15
                    || SITES.iter().any(|s| s.pos.distance(p) < s.radius() + 35.)
                    || self.near_points(p, 29.).next().is_some()
                {
                    continue;
                }
                self.terrain.foundation(p, 13.);
                match rng.index(6) {
                    0 | 1 => self.camp(p),
                    2 | 3 => {
                        self.posts.push(p);
                        self.prop(Tent, p + vec2(-5., -3.), 0., 1.);
                        self.prop(Barricade, p + vec2(-2., 4.), 0., 1.);
                        self.prop(Boxes, p + vec2(4., -4.), 0.3, 1.);
                        self.prop(Torch, p, 0., 1.);
                        self.point(PointKind::Cache, p + vec2(2., -3.), 0.);
                        self.point(PointKind::Barrel, p + vec2(2., 2.), 0.);
                    }
                    4 => {
                        self.prop(Shrine, p - Vec2::Y * 2., 0., 1.6);
                        self.point(PointKind::Relic, p, 0.);
                        for j in 0..7 {
                            let a = j as f32 * TAU / 7.;
                            self.prop(Grave, p + heading(a) * 5., a, 1.4);
                        }
                    }
                    _ => {
                        self.prop(Arch, p, 0., 1.1);
                        self.prop(Crypt, p + vec2(6., -6.), 0., 1.2);
                        self.point(PointKind::Cache, p - Vec2::Y * 4., 0.);
                        self.prop(Fence, p - Vec2::X * 6., RIGHT, 1.);
                    }
                }
            }
        }
        self.prisons();
        // Wild food, nearest the road verges.
        for i in 0..self.terrain.roads.len() {
            for j in 1..self.terrain.roads[i].len() - 1 {
                let p = self.terrain.roads[i][j];
                if SITES.iter().any(|s| s.pos.distance(p) < s.radius() + 10.) {
                    continue;
                }
                let side = (self.terrain.roads[i][j + 1] - p).normalize().perp();
                let q = p + side * (if i % 2 == 0 { 1. } else { -1. }) * rng.range(7.5, 12.);
                if self.terrain.features(q).y < 0.3 && self.clear(q, 1.) {
                    if j % 4 == 0 {
                        self.prop(Cairn, q, 0., 1.1);
                    } else if j % 3 == 0 {
                        self.point(PointKind::Herb, q, 0.);
                    } else {
                        self.prop(Shrub, q, rng.unit() * TAU, 0.9);
                    }
                }
            }
        }
        for _ in 0..455_000 {
            let p = vec2(rng.range(-3300., 3300.), rng.range(-3300., 3300.));
            let f = self.terrain.features(p);
            if f.x > 0.13
                || f.y > 0.35
                || SITES.iter().any(|s| s.pos.distance_squared(p) < (s.radius() + 4.).powi(2))
            {
                continue;
            }
            let r = region(p);
            let forest = noise(p * 0.0053) + noise(p * 0.018) * 0.46;
            let roll = rng.unit();
            let (kind, size) = if roll < 0.10 {
                (
                    if r == 1 && roll < 0.026 { Glacier } else { Rock },
                    if roll < 0.025 { rng.range(1.4, 4.3) } else { rng.range(0.31, 1.4) },
                )
            } else if roll < 0.14 {
                (Shrub, rng.range(0.62, 1.32))
            } else if roll < 0.25 {
                (Grass, rng.range(0.6, 1.57))
            } else if forest > [0.49, 0.98, 0.83, 0.73][r] {
                let kind = match rng.index(10) {
                    0 => Snag,
                    1 => Stump,
                    _ if r == 2 => Snag,
                    2..=5 => Fir,
                    _ => Pine,
                };
                (kind, rng.range(0.44, 1.67))
            } else {
                continue;
            };
            let clearance = if matches!(kind, Rock | Glacier) { size * 1.7 } else { 1.7 };
            if !self.clear(p, clearance) || self.near_points(p, clearance + 1.4).next().is_some() {
                continue;
            }
            if rng.unit() < 0.008 && kind == Shrub {
                self.point(PointKind::Herb, p, 0.);
            }
            self.place(
                kind,
                p,
                rng.unit() * TAU,
                vec3(size, size * rng.range(0.81, 1.22), size),
                rng.range(0.76, 1.07),
            );
        }
    }
    /// Assign each town a different prison detail at an existing patrol camp.
    /// The guards and supply cache remain in play if the prisoner escapes.
    fn prisons(&mut self) {
        let mut assigned = vec![false; self.posts.len()];
        for n in 0..TOWNS {
            let r = n / 3;
            let town = SITES[1 + 4 * r + n % 3].pos;
            let target = if n == 0 { town.lerp(SITES[0].pos, 0.48) } else { town };
            let (i, &p) = self
                .posts
                .iter()
                .enumerate()
                .filter(|(i, p)| !assigned[*i] && region(**p) == r)
                .min_by(|(_, a), (_, b)| a.distance_squared(target).total_cmp(&b.distance_squared(target)))
                .expect("fixed seed has at least three posts in each region");
            assigned[i] = true;
            let spot = p + vec2(5., 1.);
            self.prop(Stocks, spot, 0., 1.);
            self.prisons[n] = self.points.len();
            self.point(PointKind::Prisoner(n), spot, PI);
        }
        for (i, used) in assigned.into_iter().enumerate() {
            if !used {
                self.prop(Gibbet, self.posts[i] + vec2(5., 1.), -1., 1.);
            }
        }
    }
    fn camp(&mut self, p: Vec2) {
        self.camps.push(p);
        self.point(PointKind::Fire, p, 0.);
        self.point(PointKind::Cache, p + vec2(2., -2.), 0.);
        self.point(PointKind::Herb, p + vec2(-3., 1.), 0.);
        self.prop(Tent, p + vec2(-3., -4.), -0.35, 1.);
        self.prop(Banner, p + vec2(4., -1.), 0., 0.84);
    }
}
