//! The hunters' trails deliberately go beyond the network of settlements.
//! Pick clearings after scattering scenery so every sign can be approached.
use super::*;

pub(super) fn trails(w: &World) -> [[Vec2; 4]; 4] {
    let rough = [
        [(-2132., 515.), (-2208., 558.), (-2274., 497.)],
        [(1247., 2695.), (1287., 2765.), (1370., 2783.)],
        [(2683., -1303.), (2767., -1346.), (2786., -1427.)],
        [(-2812., -1626.), (-2868., -1570.), (-2941., -1607.)],
    ];
    std::array::from_fn(|r| {
        let seek = |base: Vec2, den: Option<Vec2>| {
            let mut best = base;
            let mut highest = f32::NEG_INFINITY;
            for i in 0..420 {
                let radius = if den.is_some() { 24. + (i % 21) as f32 } else { (i as f32).sqrt() * 1.41 };
                let q = base + heading(i as f32 * 2.39996) * radius;
                if !w.clear(q, 2.2) {
                    continue;
                }
                let grade = w.terrain.slope(q).length();
                let mut score = -grade * 46. - radius * 0.29;
                if w.clear(q, 4.) {
                    score += 3.;
                }
                if w.near_points(q, 14.).next().is_some() {
                    score -= 26.;
                }
                if let Some(p) = den {
                    if w.visible(w.ground(p) + Vec3::Y * 1.6, w.ground(q) + Vec3::Y * 0.58) {
                        score += 100.;
                    }
                    if w.sight(p, q) {
                        score += 30.;
                    }
                }
                if score > highest {
                    highest = score;
                    best = q;
                }
            }
            best
        };
        let [a, b, c] = rough[r].map(|(x, z)| seek(vec2(x, z), None));
        [a, b, c, seek(c, Some(c))]
    })
}

/// Vary the bend until there is room for both paws and a walking player.
/// A single smooth curve normally fits the empty ground. A second, slower
/// bend routes the trail around broader obstructions like ice spurs.
pub(super) fn tracks(w: &World, a: Vec2, b: Vec2) -> Vec<Vec2> {
    use std::f32::consts::PI;
    let n = (a.distance(b) / 1.23).round().max(2.) as usize;
    let side = (b - a).normalize_or_zero().perp();
    let curve = |i: usize, inner: f32, outer: f32| {
        let t = i as f32 / n as f32;
        a.lerp(b, t) + side * ((t * PI * 2.).sin() * inner + (t * PI).sin() * outer)
    };
    for j in 0..=32 {
        let outer = if j % 2 == 0 { 1. } else { -1. } * f32::ceil(j as f32 / 2.) * 0.96;
        for inner in [1.76, -1.76, 0., 3.4, -3.4, 5.4, -5.4, 7.4, -7.4, 9.1, -9.1] {
            let mut prev = a;
            if (1..=n).all(|i| {
                let q = curve(i, inner, outer);
                let open = (1..=3).all(|k| w.clear(prev.lerp(q, k as f32 / 3.), 0.84));
                prev = q;
                open
            }) {
                return (0..=n).map(|i| curve(i, inner, outer)).collect();
            }
        }
    }
    (0..=n).map(|i| w.safe_pos(curve(i, 0., 0.), 0.87)).collect()
}
