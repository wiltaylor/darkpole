//! The Pole is built once from a fixed seed. Geometry, collision, AI, the atlas
//! and save identifiers all refer to this same, immutable world.
mod biomes;
pub use biomes::*;
mod build;
mod collision;
mod dungeons;
pub use dungeons::*;
mod quests;
pub use quests::*;
mod navigation;
pub use navigation::Trail;
mod sites;
mod spoor;
mod terrain;
mod tithe;
use crate::math::*;
use glam::{Vec2, Vec3, vec2};
pub use sites::*;
pub use terrain::*;
pub use tithe::TitheRoad;

#[derive(Debug, Copy, Clone, Eq, PartialEq, Hash)]
pub enum Model {
    Grove(Biome),
    Outcrop(Biome),
    Drift(Biome),
    Pine,
    Fir,
    Snag,
    Rock,
    Glacier,
    Shrub,
    Grass,
    Cairn,
    Stump,
    Wall,
    Gate,
    Watch,
    Spire,
    Chapel,
    Sanctum(usize),
    Mill,
    Cabin,
    Lodge,
    Forge,
    Crypt,
    Monument,
    Arch,
    Palisade,
    Rib,
    Chimney,
    Wagon,
    Grave,
    Gibbet,
    Lamp,
    Torch,
    Boxes,
    Fence,
    Barricade,
    Banner,
    Stakes,
    Tent,
    Altar,
    Fire,
    Chest,
    Herb,
    Idol,
    Keg,
    Shrine,
    Bell,
    Beacon,
    Alarm,
    Market,
    Anvil,
    Blood,
    ArrowSign,
    Lookout,
    Hall,
    Standard,
    Stocks,
    Longship,
    Wreck,
    Woodpile,
    Tannery,
    Kiln,
    Chimes,
    Ossuary,
    Barrow(usize),
    Gallery(usize),
    TombWall,
    Sarcophagus,
    Niche(usize),
}
use Model::*;
impl Model {
    /// Local half-width, half-depth and full height. The mesh's origin sits on the ground.
    pub fn bounds(self) -> Option<(Vec2, f32)> {
        let (w, d, h) = match self {
            Pine | Fir | Grove(_) => (0.30, 0.30, 8.),
            Outcrop(b) => (
                1.65,
                1.4,
                match b {
                    Biome::Lanternwood | Biome::Bloodthorn | Biome::Whitebark => 3.2,
                    Biome::Leviathan | Biome::Bloom => 4.2,
                    Biome::Foundry | Biome::Rookery | Biome::Crown => 10.6,
                    _ => 7.3,
                },
            ),
            Snag => (0.32, 0.32, 5.),
            Rock => (1.65, 1.4, 2.1),
            Glacier => (1.42, 1.38, 6.8),
            Stump => (0.58, 0.58, 0.88),
            Cairn => (0.55, 0.55, 1.8),
            Lookout => (2.2, 2.2, DECK),
            Longship | Wreck => (8.56, 2.16, 2.65),
            Woodpile => (3.13, 1.34, 1.82),
            Tannery => (2.51, 0.23, 3.31),
            Kiln => (2.41, 2.27, 5.54),
            Ossuary => (1.49, 1.49, 8.6),
            Wall => (5., 1.55, 12.),
            Watch => (3.2, 3.2, 19.),
            Spire => (3.7, 3.7, 26.),
            Chapel => (6., 9., 14.),
            Sanctum(_) => (6., 9., 16.),
            Mill => (5., 6., 9.),
            Cabin => (4.5, 3.5, 5.7),
            Lodge => (5.5, 4., 8.3),
            Forge => (5., 4., 7.4),
            Crypt => (3., 3.9, 5.5),
            Monument => (2., 2., 12.),
            Palisade => (4., 0.48, 3.1),
            Rib => (0.65, 0.65, 6.),
            Chimney => (2.4, 2.4, 22.),
            Wagon => (1.3, 2.35, 1.88),
            Grave => (0.47, 0.24, 1.2),
            Gibbet => (0.28, 0.28, 4.),
            Lamp => (0.15, 0.15, 4.),
            Torch => (0.33, 0.33, 1.8),
            Boxes => (1.35, 0.85, 1.65),
            Fence => (2.7, 0.14, 1.05),
            Barricade => (2.5, 0.49, 1.28),
            Banner => (0.14, 0.14, 6.),
            Stakes => (2.2, 0.72, 1.85),
            Tent => (2.2, 2.7, 2.5),
            Altar => (1.6, 0.82, 1.23),
            Shrine => (0.9, 0.9, 3.7),
            Market => (2.3, 1.5, 2.7),
            Anvil => (0.7, 0.42, 0.93),
            ArrowSign => (0.18, 0.18, 2.8),
            Chest => (0.61, 0.38, 0.74),
            _ => return None,
        };
        Some((vec2(w, d), h))
    }
    pub fn visibility(self) -> f32 {
        match self {
            Grass | Shrub | Herb | Blood | Drift(_) => 80.,
            Grove(_) => 560.,
            Outcrop(_) => 880.,
            Gallery(_) | TombWall | Sarcophagus | Niche(_) => 145.,
            Stump | Grave | Fence | Torch | ArrowSign | Boxes | Gibbet | Stocks | Shrine | Keg | Stakes
            | Barricade | Tent | Wagon | Cairn | Lamp | Altar | Market | Anvil | Fire | Chest | Idol
            | Alarm => 222.,
            Woodpile | Tannery | Chimes | Fir | Pine | Snag | Rock | Rib | Palisade | Banner | Standard
            | Glacier => 560.,
            _ => 1450.,
        }
    }
}
#[derive(Clone, Copy, Debug)]
pub struct Prop {
    pub pos: Vec3,
    pub model: Model,
    pub yaw: f32,
    pub scale: Vec3,
    pub tint: f32,
}
impl Prop {
    pub fn new(model: Model, pos: Vec3, yaw: f32, size: f32) -> Self {
        Self { model, pos, yaw, scale: Vec3::splat(size), tint: 1. }
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum PointKind {
    Fire,
    Cache,
    Relic,
    Herb,
    Barrel,
    Alarm(usize),
    Seal(usize),
    Ladder,
    Prisoner(usize),
    Quest(usize),
}
#[derive(Clone, Copy, Debug)]
pub struct Point {
    pub kind: PointKind,
    pub pos: Vec3,
    pub yaw: f32,
}
#[derive(Clone, Copy)]
pub struct Solid {
    pos: Vec3,
    half: Vec2,
    height: f32,
    axis: Vec2,
}
pub const DECK: f32 = 19.;

#[derive(Default)]
pub struct Tile {
    pub props: Vec<Prop>,
    pub solids: Vec<Solid>,
    pub points: Vec<usize>,
}
pub struct Ally {
    pub site: usize,
    pub pos: Vec2,
    pub name: &'static str,
    pub line: &'static str,
}

#[derive(Clone, Copy, Debug)]
pub struct MotorPool {
    pub site: usize,
    pub pos: Vec3,
    pub yaw: f32,
}

/// A tradesman's stall faces local +Z. The counter is outside the solid
/// base so the same line-of-sight check works as for a chest or survivor.
#[derive(Debug, Clone, Copy)]
pub struct Shop {
    pub site: usize,
    pub pos: Vec3,
    pub yaw: f32,
}
impl Shop {
    pub fn counter(self) -> Vec3 {
        self.pos - heading(self.yaw).at(0.) * 0.88
    }
    pub fn merchant(self) -> &'static str {
        sites::shopkeeper(self.site).0
    }
    pub fn greeting(self) -> &'static str {
        sites::shopkeeper(self.site).1
    }
}
impl Ally {
    pub fn given_name(&self) -> &'static str {
        self.name.split_whitespace().next().unwrap_or("Scout")
    }
}

pub struct World {
    roads: navigation::Roads,
    pub terrain: Terrain,
    pub tithe_roads: [TitheRoad; 4],
    pub tiles: Vec<Tile>,
    pub points: Vec<Point>,
    pub camps: Vec<Vec2>,
    pub posts: Vec<Vec2>,
    pub prisons: [usize; TOWNS],
    pub letters: [usize; TOWNS],
    pub quest_points: [Vec<usize>; LOCATIONS],
    pub allies: Vec<Ally>,
    pub shops: Vec<Shop>,
    pub motor_pools: Vec<MotorPool>,
    pub shelters: [Vec3; TOWNS],
    pub hunt_tracks: [[Vec<Vec2>; 2]; 4],
    pub hunt_paths: [[Vec2; 4]; 4],
}
impl World {
    pub fn machinist(&self) -> usize {
        self.allies
            .iter()
            .position(|a| a.site == HOME && a.given_name() == "Rune")
            .expect("Last Hearth machinist")
    }
    pub fn shop(&self, site: usize) -> Option<&Shop> {
        self.shops.iter().find(|s| s.site == site)
    }
    pub fn ground(&self, p: Vec2) -> Vec3 {
        self.terrain.ground(p)
    }
    pub fn height(&self, p: Vec2) -> f32 {
        self.terrain.height(p)
    }
    pub fn near_tiles(&self, p: Vec2, r: f32) -> impl Iterator<Item = usize> + use<> {
        let lo = tile_idx(p - r);
        let hi = tile_idx(p + r);
        (lo / TILES..=hi / TILES).flat_map(move |z| (lo % TILES..=hi % TILES).map(move |x| z * TILES + x))
    }
    pub fn near_points(&self, p: Vec2, r: f32) -> impl Iterator<Item = (usize, &Point)> {
        self.near_tiles(p, r)
            .flat_map(|idx| self.tiles[idx].points.iter().copied())
            .map(|i| (i, &self.points[i]))
            .filter(move |(_, t)| t.pos.flat().distance_squared(p) <= r * r)
    }
    pub fn alarm(&self, site: usize) -> Option<(usize, &Point)> {
        self.near_points(SITES[site].pos, 65.).find(|(_, p)| p.kind == PointKind::Alarm(site))
    }
}

#[cfg(test)]
pub(crate) fn test_world() -> &'static World {
    static WORLD: std::sync::OnceLock<World> = std::sync::OnceLock::new();
    WORLD.get_or_init(World::new)
}
