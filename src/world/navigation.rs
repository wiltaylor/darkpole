//! Join the actual road polylines, with a bypass around each garrison and a
//! spur through its front gate. An off-road pin still works in the wilderness.
use super::*;
use std::{cmp::Reverse, collections::BinaryHeap, f32::consts::TAU};

struct Junction {
    p: Vec2,
    edges: Vec<(usize, u32)>,
}
#[derive(Default)]
pub(super) struct Roads(Vec<Junction>);

/// The solid part of the guide is a checked sled route. Loose ends are
/// dotted bearings towards the road or the remaining backcountry stretch.
#[derive(Default)]
pub struct Trail {
    pub start: Vec2,
    pub end: Vec2,
    pub road: Vec<Vec2>,
    pub length: f32,
}
const RADIUS: f32 = 0.842;
const RING: usize = 24;
fn clear(w: &World, a: Vec2, b: Vec2) -> bool {
    let n = (a.distance(b) * 1.79).ceil() as u32;
    (1..n).all(|i| w.clear(a.lerp(b, i as f32 / n as f32), RADIUS))
}

impl Roads {
    fn add(&mut self, w: &World, p: Vec2) -> usize {
        let p = w.safe_pos(p, RADIUS + 0.11);
        let id = self.0.len();
        self.0.push(Junction { p, edges: Vec::new() });
        id
    }
    fn link(&mut self, i: usize, j: usize) {
        let price = (self.0[i].p.distance(self.0[j].p) * 100.).ceil().max(1.) as u32;
        self.0[i].edges.push((j, price));
        self.0[j].edges.push((i, price));
    }
    fn join(&mut self, w: &World, i: usize, j: usize) {
        let (a, b) = (self.0[i].p, self.0[j].p);
        if clear(w, a, b) {
            self.link(i, j);
            return;
        }
        let side = (a - b).normalize_or_zero().perp();
        // Find a short detour around graves, rocks or trees at the verge.
        for step in 1..=11 {
            for t in [0.5, 0.26, 0.74, 0., 1.] {
                for sign in [-1., 1.] {
                    let p = a.lerp(b, t) + side * sign * 1.37 * step as f32;
                    if w.clear(p, RADIUS + 0.11) && clear(w, a, p) && clear(w, p, b) {
                        let k = self.add(w, p);
                        self.link(i, k);
                        self.link(k, j);
                        return;
                    }
                }
            }
        }
        // An approach through a group of trees can need two bends.
        let exits = |center: Vec2| {
            let mut exits = vec![];
            for r in [2.7, 6., 9.5, 14.5] {
                for n in 0..16 {
                    let p = center + r * heading(TAU * n as f32 / 16.);
                    if w.clear(p, RADIUS + 0.11) && clear(w, center, p) {
                        exits.push(p);
                    }
                }
            }
            exits
        };
        let approach = exits(b);
        let mut best = f32::INFINITY;
        let mut bends = None;
        for p in exits(a) {
            for &q in &approach {
                let length = a.distance(p) + p.distance(q) + q.distance(b);
                if length < best && clear(w, p, q) {
                    best = length;
                    bends = Some((p, q));
                }
            }
        }
        if let Some((p, q)) = bends {
            let x = self.add(w, p);
            let y = self.add(w, q);
            self.link(i, x);
            self.link(x, y);
            self.link(y, j);
        }
    }

    pub(super) fn new(w: &World) -> Self {
        let mut net = Self::default();
        let mut rings = [[0; RING]; SITE_COUNT];
        for (i, s) in SITES.iter().enumerate() {
            let center = net.add(w, s.pos);
            let ring = &mut rings[i];
            let radius = s.radius() + 7.;
            for (j, id) in ring.iter_mut().enumerate() {
                *id = net.add(w, s.pos + heading(TAU * j as f32 / RING as f32) * radius);
            }
            let yaw =
                w.near_points(s.pos, 1.).find(|(_, p)| p.kind == PointKind::Seal(i)).map_or(0., |(_, p)| p.yaw);
            let front = Vec2::from_angle(yaw).perp();
            for (k, &id) in ring.iter().enumerate() {
                net.join(w, id, ring[(k + 1) % RING]);
                let d = heading(TAU * k as f32 / RING as f32);
                if (i == HOME && k % 6 == 0) || (i != HOME && d.dot(front) > 0.999) {
                    let mut last = center;
                    for j in 1..4 {
                        let node = net.add(w, s.pos + d * radius * (j as f32 * 0.25));
                        net.join(w, last, node);
                        last = node;
                    }
                    net.join(w, last, id);
                }
            }
        }
        for (&(i, j), points) in LINKS.iter().zip(&w.terrain.roads) {
            let mut middle = points.iter().copied().filter(|p| {
                p.distance(SITES[i].pos) > SITES[i].radius() + 11.
                    && p.distance(SITES[j].pos) > SITES[j].radius() + 11.
            });
            let Some(first) = middle.next() else { continue };
            let nearest = |net: &Self, site: usize, p: Vec2| {
                *rings[site]
                    .iter()
                    .min_by(|&&x, &&y| {
                        net.0[x].p.distance_squared(p).total_cmp(&net.0[y].p.distance_squared(p))
                    })
                    .unwrap()
            };
            let mut prev = nearest(&net, i, first);
            for p in std::iter::once(first).chain(middle) {
                let id = net.add(w, p);
                net.join(w, prev, id);
                prev = id;
            }
            let last = nearest(&net, j, net.0[prev].p);
            net.join(w, prev, last);
        }
        net
    }
    fn entry(&self, w: &World, p: Vec2) -> usize {
        let d = |i: usize| self.0[i].p.distance_squared(p);
        let mut nearest = 0;
        let mut candidates = vec![];
        for i in 0..self.0.len() {
            if self.0[i].edges.is_empty() {
                continue;
            }
            if d(i) < d(nearest) {
                nearest = i;
            }
            if d(i) < 50. * 50. {
                candidates.push(i);
            }
        }
        candidates.sort_unstable_by(|&a, &b| d(a).total_cmp(&d(b)));
        candidates.into_iter().find(|&i| clear(w, p, self.0[i].p)).unwrap_or(nearest)
    }
}
impl World {
    pub fn trail(&self, start: Vec2, end: Vec2) -> Trail {
        let direct = start.distance(end);
        let mut result = Trail { start, end, length: direct, road: vec![] };
        if direct < 64. {
            return result;
        }
        let a = self.roads.entry(self, start);
        let b = self.roads.entry(self, end);
        let nodes = &self.roads.0;
        let off = start.distance(nodes[a].p) + end.distance(nodes[b].p);
        if a == b || off > direct * 0.84 {
            return result;
        }
        let mut parent = vec![usize::MAX; nodes.len()];
        let mut cost = vec![u32::MAX; nodes.len()];
        let mut queue = BinaryHeap::new();
        queue.push(Reverse((0, a)));
        cost[a] = 0;
        while let Some(Reverse((price, i))) = queue.pop() {
            if i == b {
                break;
            }
            if price != cost[i] {
                continue;
            }
            for &(j, ds) in &nodes[i].edges {
                let d = price + ds;
                if d < cost[j] {
                    cost[j] = d;
                    parent[j] = i;
                    queue.push(Reverse((d, j)));
                }
            }
        }
        let length = off + cost[b] as f32 * 0.01;
        if length > direct * 2.65 {
            return result;
        }
        result.length = length;
        let mut k = b;
        loop {
            result.road.push(nodes[k].p);
            if k == a {
                break;
            }
            k = parent[k];
        }
        result.road.reverse();
        // Skip a node behind the player while travelling along a clear road.
        if result.road.len() > 2
            && start.distance(result.road[1]) < result.road[0].distance(result.road[1])
            && clear(self, start, result.road[1])
        {
            result.road[0] = start;
        }
        result
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn sled_routes_connect_all_settlements() {
        let w = test_world();
        for (i, s) in SITES.iter().enumerate() {
            for t in SITES.iter().skip(i + 1) {
                let trail = w.trail(s.pos, t.pos);
                assert!(!trail.road.is_empty(), "missing road {} to {}", s.name, t.name);
                assert_eq!(trail.road.first(), Some(&s.pos));
                assert_eq!(trail.road.last(), Some(&t.pos));
            }
        }
        for (i, n) in w.roads.0.iter().enumerate() {
            assert!(w.clear(n.p, 0.74));
            for &(j, _) in &n.edges {
                if j > i {
                    assert!(clear(w, n.p, w.roads.0[j].p));
                }
            }
        }
        let road = w.trail(SITES[HOME].pos + Vec2::Y * 17., SITES[1].pos).road;
        assert!(road.iter().any(|p| p.x.abs() < 1. && p.y < 2120. && p.y > 2100.));
    }
}
