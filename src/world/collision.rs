use super::*;
use glam::vec3;
impl Solid {
    fn local(&self, p: Vec2) -> Vec2 {
        vec2(self.axis.dot(p), self.axis.perp_dot(p))
    }
    fn push(&self, p: Vec2, r: f32) -> Vec2 {
        let v = self.local(p - self.pos.flat());
        let margin = self.half - v.abs();
        if margin.min_element() < -r {
            return Vec2::ZERO;
        }
        let off = v - v.clamp(-self.half, self.half);
        let d = off.length();
        let n = if d > 0.0001 {
            off * ((r - d).max(0.) / d)
        } else if margin.x < margin.y {
            vec2((margin.x + r) * v.x.signum(), 0.)
        } else {
            vec2(0., (margin.y + r) * v.y.signum())
        };
        self.axis * n.x + self.axis.perp() * n.y
    }
    fn ray(&self, o: Vec3, dir: Vec3, max_t: f32) -> f32 {
        let relative = o - self.pos;
        let center = self.height * 0.5 - 0.35;
        let half = self.half.at(self.height * 0.5 + 0.35);
        let p = self.local(relative.flat()).at(relative.y - center);
        let d = self.local(dir.flat()).at(dir.y);
        let inv = d.signum() / d.abs().max(Vec3::splat(0.000001));
        let t0 = (-half - p) * inv;
        let t1 = (half - p) * inv;
        let start = t0.min(t1).max_element().max(0.);
        let end = t0.max(t1).min_element();
        if end >= start { start.min(max_t) } else { max_t }
    }
}
impl World {
    /// Slide a vertical capsule around oriented footprints. The solid is also
    /// inserted in adjacent tiles, so very narrow rays cannot miss a shared edge.
    pub fn slide(&self, mut p: Vec2, feet: f32, r: f32) -> Vec2 {
        for _ in 0..3 {
            let original = p;
            for s in &self.tiles[tile_idx(p)].solids {
                if feet < s.pos.y + s.height - 0.03 && feet + 1.82 > s.pos.y - 0.71 {
                    p += s.push(p, r);
                }
            }
            if p == original {
                break;
            }
        }
        p.clamp(Vec2::splat(-LIMIT), Vec2::splat(LIMIT))
    }
    pub fn floor(&self, p: Vec2, feet: f32, r: f32) -> f32 {
        let mut floor = self.height(p);
        for s in &self.tiles[tile_idx(p)].solids {
            let top = s.pos.y + s.height;
            if top <= feet + 0.16 && top > floor && s.push(p, r).length_squared() > 0.000001 {
                floor = top;
            }
        }
        floor
    }
    pub fn clear(&self, p: Vec2, r: f32) -> bool {
        let ceiling = self.height(p) + 2.46;
        self.near_tiles(p, r).all(|i| {
            self.tiles[i].solids.iter().all(|s| s.pos.y > ceiling || s.push(p, r).length_squared() < 0.000001)
        })
    }
    pub fn safe_pos(&self, base: Vec2, r: f32) -> Vec2 {
        if self.clear(base, r) {
            return base;
        }
        for k in 1..128 {
            let p = base + heading(2.39996 * k as f32) * (k as f32).sqrt() * 1.7;
            if self.clear(p, r) {
                return p;
            }
        }
        self.slide(base, self.height(base), r)
    }
    /// Nearest wall or terrain along a normalised ray. Blocks rounds, line
    /// of sight, and enemy projectiles with the same cover rules.
    pub fn ray(&self, o: Vec3, dir: Vec3, range: f32) -> f32 {
        let end = (o + dir * range).flat();
        let a = tile_idx(o.flat().min(end));
        let b = tile_idx(o.flat().max(end));
        let mut t = range;
        for z in a / TILES..=b / TILES {
            for x in a % TILES..=b % TILES {
                for s in &self.tiles[z * TILES + x].solids {
                    // Tall towers can be hit near the roof far above their origin.
                    let delta = s.pos.flat() - o.flat();
                    if delta.length_squared() > (t + s.half.x + s.half.y).powi(2) {
                        continue;
                    }
                    t = s.ray(o, dir, t);
                }
            }
        }
        let mut d = 0.;
        while d < t {
            d = (d + 1.35_f32).min(t);
            let p = o + dir * d;
            if p.y <= self.height(p.flat()) {
                let mut lo = (d - 1.35).max(0.);
                for _ in 0..6 {
                    let mid = (lo + d) * 0.5;
                    let m = o + dir * mid;
                    if m.y <= self.height(m.flat()) { d = mid } else { lo = mid }
                }
                return d;
            }
        }
        t
    }
    pub fn visible(&self, a: Vec3, b: Vec3) -> bool {
        let d = b - a;
        let range = d.length();
        range < 0.1 || self.ray(a, d / range, range) >= range - 0.06
    }
    pub fn sight(&self, a: Vec2, b: Vec2) -> bool {
        self.visible(self.ground(a) + vec3(0., 1.2, 0.), self.ground(b) + vec3(0., 1.2, 0.))
    }
}
