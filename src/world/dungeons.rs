//! Walk-in burial works. The same local coordinates drive terrain cuts,
//! masonry, encounters, AI collision and the player's underground map.
//! Local +Z leads down the stairs. All openings sit on the 4 m terrain grid.
use super::*;
use glam::vec3;
use std::f32::consts::{FRAC_PI_2, PI};

pub const DEPTH: f32 = 12.;
pub const STAIR: f32 = 32.;
pub const BAY: f32 = 10.;
pub const LID: f32 = 2.;
pub const DOOR: f32 = 3.1;
pub const SENTRIES: usize = 4;

// Five aisles across, read from the threshold toward the rear of the tomb.
// # walls, + sarcophagi, ! sentries, $ chest, * bindings, @ main objective.
const PLANS: [[&str; 5]; TOWNS * 2] = [
    // Thornwald
    ["$...#", ".#!.*", "!##+.", "*.!#.", ".#+!@"],
    ["*!..#", ".##!$", ".+.#.", "!#.#*", "@.+!."],
    ["#!..*", "$.#+.", "###!.", "!*..#", ".+!.@"],
    [".*..!", "!#.#.", ".#+#$", ".!##.", "@.+!*"],
    ["#...*", ".!##.", "+..!.", "$#!#.", "*.+!@"],
    ["*...$", ".#.#.", "!#+#!", ".!#*.", "@.+.!"],
    // The Pale Mere
    [".!..#", ".##.*", "$!+!.", "##.#.", "@.!.*"],
    ["$...!", "##.#.", "!.+#*", "*#.#.", ".!.!@"],
    ["..!.*", ".#.#.", "!#.#$", "*.+##", "@.!.!"],
    ["#...$", "*!#.#", ".+!.!", ".###+", "*!.@."],
    ["*...#", ".#+#.", "!.!.!", "$##.@", ".!.*#"],
    ["$...*", ".#.#.", "!.+!.", ".#.#*", "@!.!."],
    // Cinder March
    ["#...#", ".!+!.", "*#.#$", ".!#!.", "+.@.*"],
    ["*..##", ".#.!$", "!!##.", "+#.#*", ".!.@."],
    ["#...*", "$!##.", "##.!+", "*#!#.", ".+.@!"],
    ["...#$", "!#.#!", "*#!..", ".+##!", "#..*@"],
    ["!..!*", ".###.", "+$#..", ".#.!#", "#@!+*"],
    ["#...$", "!+#.#", ".#*!!", ".###+", "@!.+*"],
    // The White Spine
    ["!#.#*", ".!..+", "*#.#.", ".#.#$", ".!@!."],
    ["*..+#", ".!#!.", "$#@#.", ".#.#.", "+!.!*"],
    ["##..*", "$!.#.", "+#.#.", ".##!+", ".@!!*"],
    [".#..!", "*#+#.", ".#.#!", ".!.#.", "@*#!$"],
    ["...!$", "!##.#", ".+*#!", "*#.!+", "+##.@"],
    ["#...#", "*!#!*", ".#.#.", "+.!+!", "$#@#."],
];

#[derive(Clone, Copy, Debug)]
pub struct Location {
    pub entrance: Vec2,
    turn: u8,
    plan: Option<usize>,
}

const fn location(x: i32, z: i32, turn: u8, plan: Option<usize>) -> Location {
    Location { entrance: vec2(x as f32, z as f32), turn, plan }
}
pub(super) const fn dungeon(x: i32, z: i32, turn: u8, layout: usize) -> Location {
    location(x, z, turn, Some(layout))
}
pub(super) const fn field(x: i32, z: i32, turn: u8) -> Location {
    location(x, z, turn, None)
}

impl Location {
    pub fn underground(self) -> bool {
        self.plan.is_some()
    }
    pub fn yaw(self) -> f32 {
        self.turn as f32 * FRAC_PI_2
    }
    pub fn right(self) -> Vec2 {
        [Vec2::X, Vec2::Y, Vec2::NEG_X, Vec2::NEG_Y][self.turn as usize]
    }
    pub fn at(self, x: f32, z: f32) -> Vec2 {
        let side = self.right();
        self.entrance + side * x + side.perp() * z
    }
    pub fn local(self, p: Vec2) -> Vec2 {
        let delta = p - self.entrance;
        vec2(self.right().dot(delta), self.right().perp_dot(delta))
    }
    pub fn center(self) -> Vec2 {
        self.at(0., if self.underground() { 44. } else { 0. })
    }
    pub fn room(self, col: i32, row: i32) -> Vec2 {
        self.at((col - 2) as f32 * BAY, STAIR + (row as f32 + 0.5) * BAY)
    }
    pub fn tile(self, col: i32, row: i32) -> u8 {
        if !(0..5).contains(&col) || !(0..5).contains(&row) {
            return b'#';
        }
        let i = self.plan.expect("only dungeons have rooms");
        PLANS[i][row as usize].as_bytes()[col as usize]
    }
    pub fn rooms(self) -> impl Iterator<Item = (i32, i32, u8)> {
        (0..5).flat_map(move |z| (0..5).map(move |x| (x, z, self.tile(x, z))))
    }
    /// Four walkable lanes per open bay. Each crosses a doorway away
    /// from its corner piers and passes to one side of the stone coffer.
    /// Starting in the middle of a room works from either side of cover.
    pub fn route(self, from: Vec2, to: Vec2) -> Vec<Vec2> {
        let lane = BAY * 0.5;
        let cell = |p| {
            let q = self.local(p);
            let x = (q.x / lane + 5.).floor().clamp(0., 9.) as usize;
            let z = ((q.y - STAIR) / lane).floor().clamp(0., 9.) as usize;
            (x + 10 * z, q.y < STAIR)
        };
        let center = |i: usize| {
            self.at((i % 10) as f32 * lane - 4.5 * lane, STAIR + (i / 10) as f32 * lane + 0.5 * lane)
        };
        let (start, down) = cell(from);
        let (goal, up) = cell(to);
        if down && up {
            return vec![from, to];
        }
        let mut queue = std::collections::VecDeque::from([start]);
        let mut parent = [usize::MAX; 100];
        parent[start] = start;
        while let Some(i) = queue.pop_front() {
            if i == goal {
                break;
            }
            for (dx, dz) in [(1, 0), (0, 1), (-1, 0), (0, -1)] {
                let x = (i % 10) as i32 + dx;
                let z = (i / 10) as i32 + dz;
                if x < 0 || z < 0 || self.tile(x / 2, z / 2) == b'#' {
                    continue;
                }
                let next = (x + z * 10) as usize;
                if parent[next] == usize::MAX {
                    parent[next] = i;
                    queue.push_back(next);
                }
            }
        }
        if parent[goal] == usize::MAX {
            return vec![];
        }
        let foot = self.at(0., STAIR + lane * 0.5);
        let mut points = vec![to];
        if up {
            points.push(foot);
        }
        // Keep the turns, dropping intermediate collinear samples.
        let mut current = goal;
        let mut last = None;
        loop {
            let prev = parent[current];
            let direction = current as isize - prev as isize;
            if last != Some(direction) || current == start {
                points.push(center(current));
            }
            if current == start {
                break;
            }
            last = Some(direction);
            current = prev;
        }
        if down {
            points.push(foot);
        }
        points.push(from);
        points.reverse();
        points
    }
    fn marker(self, symbol: u8, index: usize) -> Vec2 {
        let (x, z, _) = self.rooms().filter(|&(_, _, c)| c == symbol).nth(index).unwrap();
        self.room(x, z)
    }
    pub fn objective(self, part: usize, kind: Errand) -> Vec2 {
        if self.underground() {
            if part == 0 { self.marker(b'@', 0) } else { self.marker(b'*', part - 1) }
        } else if kind == Errand::Sever {
            let (x, z) = [(0., 7.), (-9., -4.), (9., -4.)][part];
            self.at(x, z)
        } else {
            self.at(0., 4.)
        }
    }
    pub fn sentry(self, n: usize) -> Vec2 {
        if self.underground() {
            self.marker(b'!', n)
        } else {
            let (x, z) = [(-4., -8.), (5., 2.), (-8., 5.), (9., 9.)][n];
            self.at(x, z)
        }
    }
    /// Test against the excavated space, never the roof above it.
    pub fn contains(self, w: &World, p: Vec3) -> bool {
        if !self.underground() || self.center().distance_squared(p.flat()) > 60. * 60. {
            return false;
        }
        let q = self.local(p.flat());
        p.y < w.height(self.entrance) + LID - 0.1
            && (q.y >= 0. && q.y < STAIR && q.x.abs() <= DOOR + 0.1
                || q.y >= STAIR && q.y <= STAIR + 5. * BAY && q.x.abs() <= 2.5 * BAY)
    }
}

/// Axis-aligned sections in doorway space, shared by the mesh and collision.
/// The thick roof is in short spans above the stairs to preserve headroom.
pub fn barrow_shell(mut block: impl FnMut(Vec3, Vec3)) {
    let mut section = |x0, x1, y0, y1, z0, z1| {
        let a = vec3(x0, y0, z0);
        let b = vec3(x1, y1, z1);
        block((a + b) * 0.5, b - a);
    };
    section(-32., 32., -5., LID, 24., 88.);
    section(-32., 32., -12.4, -5., 82., 88.);
    section(-8., 8., 0.35, LID, 10., 17.);
    section(-8., 8., -2.3, LID, 17., 24.);
    section(-DOOR, DOOR, 4.85, 6.51, -1.2, 1.2);
    for side in [-1., 1.] {
        let (a, b) = if side < 0. { (-32., -25.) } else { (25., 32.) };
        let (c, d) = if side < 0. { (-32., -DOOR) } else { (DOOR, 32.) };
        let (e, f) = if side < 0. { (-8., -DOOR) } else { (DOOR, 8.) };
        section(a, b, -12.4, -5., 32., 82.);
        section(c, d, -12.4, -5., 24., 32.);
        section(e, f, -12.4, LID, 0., 24.);
        let x = (DOOR + 1.25) * side;
        section(x - 1.25, x + 1.25, -0.38, 7.14, -1.3, 1.31);
    }
}

impl World {
    pub fn speaker(&self, n: usize, stage: usize) -> usize {
        self.allies
            .iter()
            .enumerate()
            .filter(|(_, a)| a.site == town_site(n))
            .nth(stage % 2)
            .expect("two speakers in every town")
            .0
    }
    pub fn dungeon_at(&self, pos: Vec3) -> Option<usize> {
        (0..LOCATIONS).find(|&id| job(id).location.contains(self, pos))
    }
    pub(super) fn quest_sites(&mut self) {
        for id in 0..LOCATIONS {
            let location = job(id).location;
            self.clear_site(location);
            if location.underground() {
                self.build_tomb(location, id / JOBS / 3);
            } else {
                self.field_post(location, id);
            }
            let kind = job(id).kind;
            if kind != Errand::Slay {
                for part in 0..kind.count() {
                    self.quest_points[id].push(self.points.len());
                    self.point(PointKind::Quest(id), location.objective(part, kind), location.yaw() + PI);
                }
            }
        }
    }
    fn clear_site(&mut self, loc: Location) {
        let deep = loc.underground();
        let center = loc.center();
        let radius = if deep { 76. } else { 32. };
        let clear = |p: Vec2| {
            let q = loc.local(p);
            if deep {
                q.x.abs() < 40. && (16. ..96.).contains(&q.y) || q.x.abs() < 16. && (-11. ..30.).contains(&q.y)
            } else {
                center.distance_squared(p) < 21. * 21.
            }
        };
        if deep {
            self.terrain.excavate(loc);
        } else {
            self.terrain.foundation(center, 17.);
        }
        // Some trees and rocks stand in the feathered fringe. Move their
        // colliders to the new ground along with their visible roots.
        for index in self.near_tiles(center, radius + 12.) {
            let t = &mut self.tiles[index];
            t.props.retain_mut(|p| {
                let q = p.pos.flat();
                if q.distance_squared(center) > radius * radius {
                    return true;
                }
                if clear(q) {
                    return false;
                }
                p.pos.y = self.terrain.height(q);
                true
            });
            t.solids.retain_mut(|s| {
                let q = s.pos.flat();
                if q.distance_squared(center) > radius * radius {
                    return true;
                }
                if clear(q) {
                    return false;
                }
                s.pos.y = self.terrain.height(q);
                true
            });
        }
    }
    fn build_tomb(&mut self, loc: Location, biome: usize) {
        let y = self.height(loc.entrance);
        let yaw = loc.yaw();
        self.prop(Barrow(biome), loc.entrance, yaw, 1.);
        barrow_shell(|c, size| {
            // Solid::ray extends boxes 70 cm below their origins.
            let base = y + c.y - size.y * 0.5 + 0.7;
            self.solid(loc.at(c.x, c.z).at(base), yaw, size.flat() * 0.5, size.y - 0.7);
        });
        for (x, z, symbol) in loc.rooms() {
            let p = loc.room(x, z);
            if symbol == b'#' {
                self.prop(TombWall, p, yaw, 1.);
                self.solid(self.ground(p), yaw, Vec2::splat(5.), 7.);
                continue;
            }
            self.prop(Gallery(biome), p, yaw, 1.);
            for (dx, dz, rotation) in [(0, 1, 0.), (1, 0, -FRAC_PI_2), (-1, 0, FRAC_PI_2), (0, -1, PI)] {
                if !(x == 2 && z == 0 && dz == -1) && loc.tile(x + dx, z + dz) == b'#' {
                    let wall = (p + loc.room(x + dx, z + dz)) * 0.5;
                    self.prop(Niche(biome), wall, yaw + rotation, 1.);
                }
            }
            if symbol == b'+' {
                self.prop(Sarcophagus, p, yaw, 1.);
                self.solid(self.ground(p), yaw, vec2(1.59, 0.73), 1.19);
            }
            if symbol == b'$' {
                self.point(PointKind::Cache, p, yaw + PI);
            }
            if symbol == b'!' && (x + z) % 2 == 0 {
                self.point(PointKind::Barrel, p + loc.right() * 3., yaw);
            }
        }
        for x in 1..5 {
            for z in 1..5 {
                let p = loc.at((x as f32 - 2.5) * BAY, STAIR + z as f32 * BAY);
                self.solid(self.ground(p), yaw, Vec2::splat(0.56), 7.);
            }
        }
    }
    fn field_post(&mut self, loc: Location, id: usize) {
        let biome = id / JOBS / 3;
        let yaw = loc.yaw();
        // Each clearing has a recognisable skyline from the road. Keep a
        // lane at the back for stealth and a way through the front on foot.
        let (landmark, accent, size) = match id {
            1 => (Woodpile, Tannery, 1.32),
            3 => (Pine, Shrine, 2.58),
            4 => (Tannery, Woodpile, 1.32),
            6 => (Gibbet, Gibbet, 1.78),
            9 => (Tent, Pine, 1.25),
            11 => (Stump, Monument, 2.9),
            12 => (Wreck, Chimes, 0.84),
            14 => (Longship, Wreck, 0.78),
            17 => (Altar, Kiln, 1.4),
            19 => (Hall, Chimes, 1.),
            20 => (Monument, Shrine, 1.1),
            22 => (Chimes, Cairn, 1.49),
            25 => (Market, Chimney, 1.37),
            27 => (Forge, Anvil, 0.91),
            28 => (Kiln, Chimney, 1.57),
            30 => (Chimney, Kiln, 1.27),
            33 => (Wagon, Chimney, 1.15),
            35 => (Kiln, Wagon, 1.1),
            36 => (Chimes, Monument, 1.43),
            38 => (Chapel, Ossuary, 0.81),
            41 => (Spire, Grave, 1.13),
            43 => (Gibbet, Chimes, 1.78),
            44 => (Ossuary, Grave, 1.46),
            46 => (Cairn, Ossuary, 2.26),
            _ => unreachable!("unknown outdoor mission"),
        };
        self.prop(landmark, loc.at(0., 13.5), yaw + PI, size);
        self.prop(accent, loc.at(-12.1, 10.6), yaw + PI * 0.91, if accent == Wreck { 0.53 } else { 1. });
        let material = [Woodpile, Cairn, Anvil, Grave][biome];
        let kind = job(id).kind;
        for s in [-1., 1.] {
            self.prop(Torch, loc.at(s * 3.6, 5.9), yaw, 1.04);
            let flank = loc.at(s * 13.6, 0.5);
            match kind {
                Errand::Rescue => {
                    self.prop(Palisade, flank, yaw + s * FRAC_PI_2, 0.96);
                    self.prop(if s < 0. { Banner } else { Gibbet }, loc.at(s * 5.2, -6.6), yaw, 1.11);
                    self.prop(Barricade, loc.at(s * 8.1, -10.7), yaw + 0.28 * s, 1.);
                }
                Errand::Slay => {
                    self.prop(Tent, flank, yaw - s * FRAC_PI_2, 1.15);
                    self.prop(Banner, loc.at(s * 4.5, 8.3), yaw, 1.39);
                    self.prop(Stakes, loc.at(s * 6.9, -10.6), yaw + 0.46 * s, 1.08);
                    self.prop(Barricade, loc.at(s * 2.7, -1.3), yaw - s * 0.21, 0.77);
                }
                Errand::Sever => {
                    self.prop(Rib, flank, yaw - s * FRAC_PI_2, 1.47);
                    self.prop(Shrine, loc.at(s * 10.5, -10.6), yaw - s * 0.47, 1.2);
                    for i in 0..3 {
                        self.prop(Grave, loc.at(s * (1.9 + i as f32 * 1.8), -11.3), yaw + s * 0.36, 1.19);
                    }
                }
                Errand::Recover => {
                    self.prop(if s < 0. { Wagon } else { Tent }, flank, yaw - s * FRAC_PI_2, 1.);
                    self.prop(Boxes, loc.at(s * 3.65, -2.81), yaw + s * 0.26, 1.14);
                    self.prop(Fence, loc.at(s * 8.5, -9.54), yaw + 0.35 * s, 1.02);
                    self.prop(Lamp, loc.at(s * 2.42, 1.78), yaw, 1.3);
                }
            }
        }
        if kind != Errand::Recover {
            self.prop(Standard, loc.at(0., -11.5), yaw, 1.04);
        }
        if kind != Errand::Slay {
            self.prop(
                if kind == Errand::Sever { Altar } else { material },
                loc.at(-4.2, 0.62),
                yaw + 0.44,
                0.71,
            );
        }
        self.prop(Blood, loc.at(2.3, 1.), yaw, 1.4);
        if landmark == Hall {
            self.point(PointKind::Cache, loc.at(-3.25, 13.5), yaw + PI);
        } else {
            self.point(PointKind::Cache, loc.at(11., 6.), yaw - FRAC_PI_2);
        }
        self.point(PointKind::Barrel, loc.at(4., -5.4), yaw);
        self.point(PointKind::Barrel, loc.at(-6., 2.), yaw);
    }
}
