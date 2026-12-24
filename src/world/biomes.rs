//! One catchment for each town and a thirteenth under the King's shadow.
//! Distances bend with the terrain. Markers, populations, fog and foliage
//! all consult the same field, including on the far side of a border.
use super::*;
use Biome::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Biome {
    Lanternwood,
    Bloodthorn,
    Whitebark,
    Glassfall,
    Leviathan,
    Drowned,
    Basalt,
    Foundry,
    Bloom,
    Choir,
    Rookery,
    Marrow,
    Crown,
}

pub const BIOMES: [Biome; TOWNS + 1] = [
    Lanternwood,
    Bloodthorn,
    Whitebark,
    Glassfall,
    Leviathan,
    Drowned,
    Basalt,
    Foundry,
    Bloom,
    Choir,
    Rookery,
    Marrow,
    Crown,
];

impl Biome {
    pub fn name(self) -> &'static str {
        match self {
            Lanternwood => "Lanternwood",
            Bloodthorn => "Bloodthorn Weald",
            Whitebark => "Ghost Birch Vale",
            Glassfall => "Glassfall Glacier",
            Leviathan => "Whalebone Strand",
            Drowned => "Sea of Widows",
            Basalt => "The Ember Shelf",
            Foundry => "Rustwind Flats",
            Bloom => "Sulphur Gardens",
            Choir => "Choir of Stones",
            Rookery => "Rook Crags",
            Marrow => "The Marrow Downs",
            Crown => "King's Hollow",
        }
    }
    pub fn seat(self) -> usize {
        if self == Crown { CITADEL } else { town_site(self as usize) }
    }
    /// The danger of a district stays put when the player levels up.
    pub fn level(self) -> u32 {
        // The journey test measures XP after each assault. The gaps
        // between provinces include a warden fight and a longer ride.
        const LEVELS: [u32; BIOMES.len()] = [1, 4, 7, 12, 16, 20, 25, 29, 33, 39, 44, 49, 55];
        LEVELS[self as usize]
    }
    pub fn at(p: Vec2) -> Self {
        if p.distance_squared(SITES[CITADEL].pos) < 380_f32.powi(2) {
            return Crown;
        }
        let field = distances(p);
        let mut best = 0;
        for i in 1..TOWNS {
            if field[i] < field[best] {
                best = i;
            }
        }
        BIOMES[best]
    }
    /// A partition of unity for the light rig. Crossfade over the last
    /// 120 metres on either side, including junctions between three cells.
    pub fn weights(p: Vec2) -> [f32; TOWNS + 1] {
        let mut weights = [0.; TOWNS + 1];
        let field = distances(p);
        let nearest = field.into_iter().fold(f32::INFINITY, f32::min);
        let hollow = smooth(500., 260., p.distance(SITES[CITADEL].pos));
        let mut total = 0.;
        for (w, d) in weights.iter_mut().zip(field) {
            *w = smooth(240., 0., d - nearest);
            total += *w;
        }
        for w in &mut weights[..TOWNS] {
            *w *= (1. - hollow) / total;
        }
        weights[TOWNS] = hollow;
        weights
    }
}

fn distances(p: Vec2) -> [f32; TOWNS] {
    let q = p * 0.003;
    let v = p + (vec2(noise(q), noise(q + 71.5)) - 0.5) * 150.;
    let mut field = std::array::from_fn(|n| v.distance(SITES[town_site(n)].pos));
    field[0] = field[0].min(v.distance(SITES[HOME].pos) + 70.);
    for r in 0..4 {
        let n = 3 * r + 2;
        field[n] = field[n].min(v.distance(SITES[keep(r)].pos) + 140.);
    }
    field
}

/// Reuse the footprints chosen by the seeded builder. A large boulder can
/// grow into a chimney or a stone hoodoo, but it can't grow across a trail.
/// Match the new height in every collision tile that shares its footprint.
impl World {
    pub(super) fn dress_wilds(&mut self) {
        let mut taller = Vec::new();
        for tile in &mut self.tiles {
            for prop in &mut tile.props {
                let p = prop.pos.flat();
                // The scatter pass varies tint. Leave hand-placed trees,
                // barrow buttresses and the frozen fleet's ice intact.
                if !matches!(prop.model, Rock | Glacier | Fir | Snag | Pine | Grass | Shrub) || prop.tint == 1.
                {
                    continue;
                }
                let b = Biome::at(p);
                let patch = noise(p * 0.0091);
                let chance = (11. * prop.yaw / std::f32::consts::TAU).fract();
                match prop.model {
                    Fir | Pine | Snag => {
                        let density = match b {
                            Lanternwood => 0.22,
                            Bloodthorn | Whitebark => 0.6 + patch * 0.35,
                            Bloom => 0.28 + patch * 0.52,
                            _ => 0.21 + patch * 0.66,
                        };
                        if chance < density {
                            if prop.model == Snag {
                                taller.push((prop.pos, prop.scale.y * 8.));
                            }
                            prop.model = Grove(b);
                        }
                    }
                    Rock | Glacier => {
                        let density = match b {
                            Lanternwood | Whitebark | Bloodthorn => 0.35,
                            Leviathan | Marrow | Drowned | Foundry | Crown => 0.36,
                            _ => 0.73,
                        } * (0.3 + patch * 1.35);
                        if chance < density && (prop.scale.x > 0.94 || prop.model == Glacier) {
                            prop.model = Outcrop(b);
                            taller.push((prop.pos, prop.scale.y * prop.model.bounds().unwrap().1));
                        }
                    }
                    Shrub | Grass if chance < if prop.model == Shrub { 0.86 } else { 0.23 } => {
                        prop.model = Drift(b);
                    }
                    _ => (),
                }
            }
        }
        for (pos, h) in taller {
            for i in self.near_tiles(pos.flat(), 14.) {
                for s in &mut self.tiles[i].solids {
                    if s.pos == pos {
                        s.height = h;
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn every_story_belongs_to_its_snowfield() {
        assert_eq!(Biome::at(SITES[HOME].pos), Lanternwood);
        assert!(BIOMES.windows(2).all(|b| b[0].level() < b[1].level()));
        for b in BIOMES {
            assert_eq!(Biome::at(SITES[b.seat()].pos), b);
        }
        for id in 0..LOCATIONS {
            let loc = job(id).location;
            for p in [loc.entrance, loc.center()] {
                assert_eq!(Biome::at(p), BIOMES[id / JOBS], "{}", job(id).place);
            }
        }
    }
    #[test]
    fn the_light_blends_even_at_corners() {
        for z in -32..=32 {
            for x in -32..=32 {
                let p = vec2(x as f32, z as f32) * 100.;
                let w = Biome::weights(p);
                assert!((w.iter().sum::<f32>() - 1.).abs() < 0.0001);
                assert!(w[Biome::at(p) as usize] > 0.);
                assert!(w.iter().zip(Biome::weights(p + Vec2::X)).all(|(a, b)| (a - b).abs() < 0.05));
            }
        }
    }
}
