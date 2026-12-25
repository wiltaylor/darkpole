use super::sites::*;
use crate::math::*;
use glam::{Vec2, Vec3, vec2};

pub const LIMIT: f32 = 3200.;
pub const TILE: f32 = 128.;
pub const CELLS: usize = 32;
pub const TILES: usize = 56;
pub const HALF: f32 = TILE * TILES as f32 * 0.5;
pub const STEP: f32 = TILE / CELLS as f32;
const N: usize = TILES * CELLS + 1;

#[derive(Default, Clone, Copy)]
pub struct Sample {
    pub height: f32,
    pub road: f32,
    pub ice: f32,
}

pub struct Terrain {
    samples: Vec<Sample>,
    pub roads: Vec<Vec<Vec2>>,
}

pub fn tile_origin(idx: usize) -> Vec2 {
    vec2((idx % TILES) as f32, (idx / TILES) as f32) * TILE - HALF
}
pub fn tile_idx(p: Vec2) -> usize {
    let t = ((p + HALF) / TILE).as_uvec2().min(glam::UVec2::splat(TILES as u32 - 1));
    (t.y as usize) * TILES + t.x as usize
}

fn surface(p: Vec2) -> Sample {
    let a = noise(p * 0.00125 + 13.3);
    let b = noise(p * 0.003 + 31.8);
    let c = noise(p * 0.009 + 83.7);
    let d = noise(p * 0.026 + 21.4);
    let n = noise(p * 0.084);
    let ridge = (1. - (b * 2. - 1.).abs()).powi(3);
    let north = smooth(-400., 600., -p.y);
    let east = smooth(-380., 380., p.x);
    let scale = mix(mix(1., 0.62, east), mix(2.8, 1.9, east), north);
    let mountain = scale * (a * a * 120. + ridge * 28. * (0.26 + a) + c * 13. + d * 3.);
    let base = 5. + n * 0.9 + d * 1.2 + mountain;
    let rim = smooth(LIMIT - 170., HALF, p.abs().max_element()) * (340. + b * 370. + c * 110.);
    let mut ice: f32 = 0.;
    let mut h = base;
    // Glacial lakes leave flat, genuinely traversable ice shelves.
    for (center, extent) in [
        (vec2(1400., 1500.), vec2(620., 410.)),
        (vec2(2500., 1980.), vec2(370., 540.)),
        (vec2(850., 430.), vec2(550., 260.)),
        (vec2(-1100., 980.), vec2(245., 360.)),
        (vec2(-1850., -1720.), vec2(390., 230.)),
        (vec2(-750., -2680.), vec2(610., 270.)),
    ] {
        let dist = ((p - center) / extent).length_squared();
        if dist < 2.5 {
            let shore = dist + (c - 0.5) * 0.38 + (d - 0.5) * 0.09;
            let water = 1. - smooth(0.76, 1.49, shore);
            h = mix(h, 14., water);
            ice = ice.max(1. - smooth(0.68, 0.83, shore));
        }
    }
    Sample { height: h + rim, ice, road: 0. }
}

fn roads() -> Vec<Vec<Vec2>> {
    let mut rng = Rng::new(117);
    LINKS
        .iter()
        .map(|&(i, j)| {
            let mut lead = vec![];
            if i == HOME {
                // Keep the roads clear of all four gatehouses. Only after the
                // outer rampart do they start bending towards their destinations.
                let way = match j {
                    1 => -Vec2::Y,
                    2 => -Vec2::X,
                    5 => Vec2::X,
                    _ => Vec2::Y,
                };
                for k in 0..=4 {
                    lead.push(SITES[i].pos + way * k as f32 * 20.);
                }
            }
            let a = lead.last().copied().unwrap_or(SITES[i].pos);
            let b = SITES[j].pos;
            let d = b - a;
            let side = d.normalize().perp();
            let n = (d.length() / 35.).ceil() as usize;
            let bend = rng.range(-0.065, 0.065) * d.length();
            let wiggle = rng.range(-0.026, 0.026) * d.length();
            let begin = usize::from(!lead.is_empty());
            lead.extend((begin..=n).map(|k| {
                let t = k as f32 / n as f32;
                let u = t * std::f32::consts::PI;
                let offset = bend * u.sin() + wiggle * (4. * u).sin() + 9. * (7. * u).sin();
                a + d * t + side * offset
            }));
            lead
        })
        .collect()
}

fn samples_within(center: Vec2, radius: f32, mut f: impl FnMut(usize, Vec2)) {
    let start = ((center + HALF - radius) / STEP).as_uvec2();
    let end = ((center + HALF + radius) / STEP).ceil().as_uvec2();
    for z in start.y..=end.y.min((N - 1) as u32) {
        for x in start.x..=end.x.min((N - 1) as u32) {
            f(z as usize * N + x as usize, vec2(x as f32, z as f32) * STEP - HALF);
        }
    }
}
impl Terrain {
    pub fn new() -> Self {
        let mut samples = vec![Sample::default(); N * N];
        let fill = |offset: usize, chunk: &mut [Sample]| {
            for (i, sample) in chunk.iter_mut().enumerate() {
                let idx = offset + i;
                let p = vec2((idx % N) as f32, (idx / N) as f32) * STEP - HALF;
                *sample = surface(p);
            }
        };
        // Pages can run on a plain HTTPS host without shared WASM memory.
        #[cfg(target_arch = "wasm32")]
        fill(0, &mut samples);
        #[cfg(not(target_arch = "wasm32"))]
        std::thread::scope(|scope| {
            let workers = std::thread::available_parallelism().map_or(2, usize::from).min(8);
            let job = samples.len().div_ceil(workers);
            for (batch, chunk) in samples.chunks_mut(job).enumerate() {
                scope.spawn(move || fill(batch * job, chunk));
            }
        });
        let roads = roads();
        for road in &roads {
            // Smooth the road longitudinally, then feather the shoulders into the hillside.
            let heights: Vec<f32> = road.iter().map(|p| surface(*p).height).collect();
            let hs: Vec<f32> = (0..heights.len())
                .map(|i| {
                    let slice = &heights[i.saturating_sub(2)..(i + 3).min(heights.len())];
                    slice.iter().sum::<f32>() / slice.len() as f32
                })
                .collect();
            for (i, ab) in road.windows(2).enumerate() {
                let a = ab[0];
                let d = ab[1] - a;
                let l2 = d.length_squared();
                samples_within(a + d * 0.5, 34. + d.length() * 0.5, |idx, p| {
                    let t = ((p - a).dot(d) / l2).clamp(0., 1.);
                    let dist = p.distance(a + d * t);
                    if dist > 33. {
                        return;
                    }
                    let s = &mut samples[idx];
                    let weight = 1. - smooth(4., 33., dist);
                    let target = mix(hs[i], hs[i + 1], t);
                    s.height = mix(s.height, target, weight * (1. - s.ice));
                    s.road = s.road.max(1. - smooth(2.5, 8., dist));
                });
            }
        }
        for (i, site) in SITES.iter().enumerate() {
            let h = match i {
                HOME => 70.,
                CITADEL => 156.,
                _ => surface(site.pos).height,
            };
            let radius = site.radius() + 10.;
            let falloff = (h - 20.).abs().max(89.);
            samples_within(site.pos, radius + falloff, |idx, p| {
                let s = &mut samples[idx];
                let dist = p.distance(site.pos);
                let weight = 1. - smooth(radius, radius + falloff, dist);
                s.height = mix(s.height, h, weight);
                s.ice *= 1. - weight;
                // The fortress has a paved street through all four gates.
                if i == HOME && dist < radius {
                    let road = 1. - smooth(2.5, 6., (p - site.pos).abs().min_element());
                    s.road = mix(s.road, road, smooth(radius, radius - 20., dist));
                }
            });
        }
        Self { samples, roads }
    }
    pub(super) fn supply_road(&mut self) {
        let home = SITES[HOME].pos;
        samples_within(home + vec2(0., 213.), 162., |idx, p| {
            let q = p - home;
            let dist = q.distance(vec2(0., q.y.clamp(62., 345.)));
            let s = &mut self.samples[idx];
            s.road = s.road.max(1. - smooth(2.5, 7.5, dist));
        });
    }
    /// Cut level foundations before props, colliders or spawns are added.
    pub fn foundation(&mut self, center: Vec2, radius: f32) {
        let altitude = self.height(center);
        let fringe = radius + 9.;
        samples_within(center, fringe, |idx, p| {
            let s = &mut self.samples[idx];
            let weight = 1. - smooth(radius, fringe, center.distance(p));
            s.height = mix(s.height, altitude, weight);
        });
    }
    /// Keep the grid continuous through the mouth of a tomb. The steep
    /// sides of the excavation fall entirely inside its retaining walls.
    pub(super) fn excavate(&mut self, loc: super::Location) {
        let h = self.height(loc.center());
        samples_within(loc.center(), 76., |idx, p| {
            let q = loc.local(p);
            let apron = (q.x.abs() - 10.).max(-q.y - 10.).max(q.y - 30.);
            let lid = (q.x.abs() - 34.).max(22. - q.y).max(q.y - 90.);
            let blend = 1. - smooth(0., 12., lid.min(apron));
            if blend <= 0. {
                return;
            }
            let depth = if q.x.abs() <= STEP && (0. ..super::STAIR).contains(&q.y) {
                super::DEPTH * q.y / super::STAIR
            } else if (28. ..=84.).contains(&q.y) && q.x.abs() <= 28. {
                super::DEPTH
            } else {
                0.
            };
            let sample = &mut self.samples[idx];
            sample.height = mix(sample.height, h - depth, blend);
            sample.ice *= 1. - blend;
        });
    }
    pub fn sample(&self, x: usize, z: usize) -> Sample {
        self.samples[z.min(N - 1) * N + x.min(N - 1)]
    }
    fn grid(&self, p: Vec2) -> (usize, Vec2) {
        let v = ((p + HALF) / STEP).clamp(Vec2::ZERO, Vec2::splat((N - 1) as f32 - 0.001));
        let i = v.as_uvec2();
        (i.y as usize * N + i.x as usize, v - v.floor())
    }
    pub fn height(&self, p: Vec2) -> f32 {
        let (idx, f) = self.grid(p);
        let s = &self.samples[idx..];
        if f.x + f.y <= 1. {
            s[0].height * (1. - f.x - f.y) + s[1].height * f.x + s[N].height * f.y
        } else {
            s[N + 1].height * (f.x + f.y - 1.) + s[1].height * (1. - f.y) + s[N].height * (1. - f.x)
        }
    }
    pub fn features(&self, p: Vec2) -> Vec2 {
        let (idx, f) = self.grid(p);
        let s = &self.samples[idx..];
        let a = |i: usize| vec2(s[i].road, s[i].ice);
        a(0).lerp(a(1), f.x).lerp(a(N).lerp(a(N + 1), f.x), f.y)
    }
    pub fn ground(&self, p: Vec2) -> Vec3 {
        p.at(self.height(p))
    }
    pub fn slope(&self, p: Vec2) -> Vec2 {
        vec2(
            self.height(p + Vec2::X * 2.) - self.height(p - Vec2::X * 2.),
            self.height(p + Vec2::Y * 2.) - self.height(p - Vec2::Y * 2.),
        ) / 4.
    }
}
