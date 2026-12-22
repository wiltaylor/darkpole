//! The Last Hearth badge in window and taskbar sizes. Use analytic strokes
//! so the fine antlers survive downsampling on high-density displays.
use glam::{Vec2, vec2};
fn segment(p: Vec2, a: Vec2, b: Vec2) -> f32 {
    let t = (p - a).dot(b - a) / (b - a).length_squared();
    p.distance(a.lerp(b, t.clamp(0., 1.)))
}
fn shade(mut p: Vec2, small: bool) -> [u8; 4] {
    let radius = p.length();
    if radius > 0.997 {
        return [0; 4];
    }
    let gleam = (1. - 0.36 * (p.x + 0.92 * p.y).abs()).clamp(0.53, 1.);
    let brass = if gleam > 0.91 {
        [255, 224, 152, 255]
    } else {
        [(254. * gleam) as u8, (185. * gleam) as u8, (86. * gleam) as u8, 255]
    };
    p.x = p.x.abs();
    if (radius - 0.957).abs() < if small { 0.038 } else { 0.016 } {
        return brass;
    }
    p.y -= 0.047;
    let d = p.x + p.y.abs();
    if d < 0.109 {
        return [255, 224, 151, 255];
    }
    if d < 0.188 {
        return [111, 11, 13, 255];
    }
    let stem = ((p.x + 0.25 * p.y.abs()) < 0.189) || ((p.y.abs() + p.x * 0.31) < 0.162);
    let diamond = (d - 0.583).abs() < if small { 0.051 } else { 0.025 };
    let ring = (p.length() - 0.383).abs() < 0.019 && !small;
    let base = vec2(0.234, 0.093);
    let elbow = vec2(0.635, -0.19);
    let horn = segment(p, base, elbow) < 0.046 || segment(p, elbow, vec2(0.729, -0.533)) < 0.032;
    let tine = (0..3).any(|i| {
        let q = base.lerp(elbow, 0.24 + 0.29 * i as f32);
        segment(p, q, q + vec2(0.017, -0.244)) < if small { 0.046 } else { 0.022 }
    });
    if diamond || stem || ring || horn || tine {
        return brass;
    }
    let red = (1. - radius).powi(2);
    [(15. + 64. * red) as u8, (10. + 6. * red) as u8, (19. + 8. * red) as u8, 255]
}
pub fn pixels(width: u32) -> Vec<u8> {
    let mut data = Vec::with_capacity((4 * width * width) as usize);
    let sub = 4;
    for y in 0..width {
        for x in 0..width {
            let mut rgb = [0u32; 3];
            let mut covered = 0;
            for sy in 0..sub {
                for sx in 0..sub {
                    let p = (vec2((x * sub + sx) as f32, (y * sub + sy) as f32) + 0.5) * 2.
                        / (width * sub) as f32
                        - 1.;
                    let sample = shade(p, width <= 32);
                    if sample[3] == 0 {
                        continue;
                    }
                    covered += 1;
                    for (sum, ch) in rgb.iter_mut().zip(sample) {
                        *sum += ch as u32;
                    }
                }
            }
            data.extend(rgb.map(|sum| (sum / covered.max(1)) as u8));
            data.push((255 * covered / (sub * sub)) as u8);
        }
    }
    data
}
