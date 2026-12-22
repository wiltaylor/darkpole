//! A separate supply line in each quarter. Use the actual roads, including
//! all their curves, and turn the team back before it reaches a settlement.
use super::*;
use std::f32::consts::PI;

const ROUTES: [(usize, usize); 4] = [(1, 2), (5, 7), (9, 10), (13, 14)];
const TRACK: f32 = 2.48;
#[derive(Default)]
pub struct TitheRoad {
    points: Vec<(f32, Vec2)>,
    pub length: f32,
}
impl TitheRoad {
    pub(super) fn new(w: &World, region: usize) -> Self {
        let i = LINKS.iter().position(|&pair| pair == ROUTES[region]).unwrap();
        let road = &w.terrain.roads[i];
        let mut stretch = vec![];
        let mut longest = vec![];
        // Select a broad, unbroken section. No hidden physics exceptions for
        // turns through a forest or a campsite.
        for pair in road.windows(2) {
            let count = (pair[0].distance(pair[1]) / 2.).ceil() as u32;
            for j in 0..count {
                let p = pair[0].lerp(pair[1], j as f32 / count as f32);
                if SITES.iter().all(|s| s.pos.distance_squared(p) > 115. * 115.) && w.clear(p, 5.48) {
                    stretch.push(p);
                } else {
                    if stretch.len() > longest.len() {
                        std::mem::swap(&mut longest, &mut stretch);
                    }
                    stretch.clear();
                }
            }
        }
        if stretch.len() > longest.len() {
            longest = stretch;
        }
        assert!(longest.len() >= 4, "No clear tithe road in {}", REGIONS[region]);
        let mut route = Self::default();
        for _ in 0..2 {
            let n = longest.len();
            for (j, &p) in longest.iter().enumerate() {
                let ahead = longest[(j + 3).min(n - 1)];
                let behind = longest[j.saturating_sub(3)];
                route.push(p - (ahead - behind).normalize().perp() * TRACK);
            }
            let p = longest[n - 1];
            let f = (p - longest[n - 4]).normalize();
            for j in 1..16 {
                let angle = PI * j as f32 / 16.;
                route.push(p + (f * angle.sin() - f.perp() * angle.cos()) * TRACK);
            }
            longest.reverse();
        }
        route.push(route.points[0].1);
        route
    }
    fn push(&mut self, p: Vec2) {
        if let Some((_, prev)) = self.points.last() {
            let d = prev.distance(p);
            if d < 0.001 {
                return;
            }
            self.length += d;
        }
        self.points.push((self.length, p));
    }
    /// Sample metres along a circuit. The carriage, stags, and map marker all
    /// use the same arc length, so the reins follow a bend without warping.
    pub fn at(&self, meters: f32) -> Vec2 {
        let d = meters.rem_euclid(self.length);
        let i = self.points.partition_point(|(s, _)| *s < d).max(1);
        let (a, from) = self.points[i - 1];
        let (b, to) = self.points[i];
        from.lerp(to, (d - a) / (b - a))
    }
    pub fn forward(&self, d: f32) -> Vec2 {
        (self.at(d + 1.4) - self.at(d - 1.4)).normalize_or_zero()
    }
}
#[test]
fn circuits_leave_the_sled_and_team_room_to_turn() {
    let w = test_world();
    for (i, path) in w.tithe_roads.iter().enumerate() {
        println!("{} {:.0} m", REGIONS[i], path.length);
        assert!(path.length > 470.);
        assert!(path.at(0.).distance(path.at(path.length)) < 0.001);
        for j in 0..(path.length * 2.) as usize {
            let d = j as f32 * 0.5;
            let p = path.at(d);
            assert!(w.clear(p, 1.53));
            assert!((0.98..1.01).contains(&path.forward(d).length()));
            assert!((0.48..0.51).contains(&p.distance(path.at(d + 0.5))));
        }
    }
}
