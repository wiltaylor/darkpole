//! Architecture and wilderness meshes. The lower-detail silhouette of each
//! structure uses the same dimensions as the high-detail version and collision.
use super::mesh::*;
use crate::math::*;
use crate::world::Model::{self, *};
use glam::{Quat, Vec3, vec3 as v};
use std::f32::consts::{FRAC_PI_2, PI, TAU};

const O: Vec3 = Vec3::ZERO;
const X: Vec3 = Vec3::X;
const Y: Vec3 = Vec3::Y;
const Z: Vec3 = Vec3::Z;

pub fn model(kind: Model, far: bool) -> Mesh {
    let mut m = Mesh::default();
    match kind {
        Grove(b) => super::biomes::grove(&mut m, b, far),
        Outcrop(b) => super::biomes::outcrop(&mut m, b, far),
        Drift(b) => super::biomes::drift(&mut m, b, far),
        Barrow(_) | Gallery(_) | TombWall | Sarcophagus | Niche(_) => super::barrows::build(&mut m, kind, far),
        Longship | Wreck | Woodpile | Tannery | Kiln | Chimes | Ossuary => {
            super::landmarks::build(&mut m, kind, far)
        }
        Pine | Fir | Snag => tree(&mut m, kind, far),
        Stump | Rock | Glacier | Shrub | Grass | Cairn => wild(&mut m, kind, far),
        Wall | Gate | Watch | Spire | Arch | Monument | Rib => fort(&mut m, kind, far),
        Cabin | Lodge | Forge | Mill | Crypt | Chapel | Chimney => building(&mut m, kind, far),
        Sanctum(i) => {
            building(&mut m, kind, far);
            super::keeps::build(&mut m, i, far);
        }
        Hall if !far => {
            hall(&mut m);
            super::hearth::furnish(&mut m);
        }
        _ => furniture(&mut m, kind, far),
    }
    m
}
fn tree(m: &mut Mesh, kind: Model, far: bool) {
    let mut rng = Rng::new(match kind {
        Pine => 234,
        Fir => 589,
        _ => 116,
    });
    let h = if kind == Pine { 12.2 } else { 9.8 };
    let bare = kind == Snag;
    m.frustum(-Y * 1.5, h + 1., 0.4, 0.056, if far { 5 } else { 9 }, BARK);
    if !far {
        for i in 0..6 {
            let a = heading(i as f32 * 1.047).at(0.);
            m.tube(Y * 1., a * 0.82 - Y * 0.6, 0.17, 0.13, 5, BARK);
        }
    }
    if bare {
        for i in 0..if far { 7 } else { 16 } {
            let p = Y * rng.range(1., h - 1.);
            let d = rng.dir().at(rng.range(0.04, 1.25));
            let q = p + d * rng.range(0.7, 1.75);
            let tip = q + d * 0.45 + Y * rng.range(0.4, 1.5);
            if far {
                m.tri(p + Y * 0.3, tip, p, BARK);
            } else {
                m.tube(p, q, 0.13, 0.067, 5, BARK);
                m.tube(q, tip, 0.074, 0., 5, BARK);
                m.tube((p + q) * 0.5, q - Y * 0.8, 0.064, 0., 4, BARK);
                m.tube(q, tip + X * 0.56, 0.054, 0., 4, BARK);
                if i % 3 == 0 {
                    m.tube(p + Y * 0.13, q + Y * 0.07, 0.084, 0.046, 4, FROST);
                }
            }
        }
        return;
    }
    let layers = if far { 5 } else { 9 };
    for j in 0..layers {
        let t = j as f32 / layers as f32;
        let y = h * (0.16 + t * 0.82);
        let r = (1. - t * 0.84) * if kind == Pine { 2.7 } else { 2.25 };
        let top = Y * (y + 2.5 - t * 0.98);
        let n = if far { 7 } else { 15 };
        let mut ring = vec![];
        for i in 0..n {
            let a = TAU * i as f32 / n as f32 + t * 5.;
            let d = heading(a).at(0.);
            let branch = if far || i % 2 == 0 { rng.range(0.85, 1.09) } else { 0.69 };
            ring.push(Y * (y + rng.range(-0.42, 0.32)) + d * r * branch);
        }
        for i in 0..n {
            let a = ring[i];
            let b = ring[(i + 1) % n];
            let droop = (a + b) * 0.5 - Y * (if far { 0. } else { 0.32 });
            let c = shade(if j % 2 == 0 { NEEDLE } else { PINE }, rng.range(0.66, 1.2));
            let n = ((a + b) * 0.5).flat().at(r * 0.76).normalize();
            if far {
                m.tri_n(a, top, b, n, c);
            } else {
                m.tri_n(a, top, droop, n, c);
                m.tri_n(droop, top, b, n, shade(c, 0.84));
                m.tri_n(a, droop, b, n, c);
                if i % 2 == 0 {
                    m.tri_n(a - Y * 0.45, a + Y * 0.04, a * 0.68 + Y * y * 0.32, n, NEEDLE);
                }
            }
            if (j > 0 || kind == Fir) && rng.unit() > if kind == Fir { 0.10 } else { 0.29 } {
                let scale = rng.range(0.58, 0.99);
                let tip = top + Y * 0.14;
                let e = top.lerp(a, scale) + Y * 0.07;
                let f = top.lerp(b, scale) + Y * 0.07;
                m.tri_n(e, tip, f, n, shade(SNOW, rng.range(0.71, 0.98)));
                if !far {
                    m.tri_n(e, (e + f) * 0.5 - Y * 0.14, f, n, FROST);
                }
            }
        }
    }
}
fn wild(m: &mut Mesh, kind: Model, far: bool) {
    let mut rng = Rng::new(3621);
    match kind {
        Rock => {
            let n = if far { 6 } else { 10 };
            m.at(Y * 0.35, Quat::from_rotation_x(0.24) * Quat::from_rotation_z(-0.27), |m| {
                m.orb(O, v(2.25, 1.98, 1.84), n, STONE);
                m.orb(Y * 0.68, v(1.92, 1.48, 1.66), n, SNOW);
                if !far {
                    m.orb(v(1.52, 0., 1.), v(1., 1.16, 1.), 7, DARKSTONE);
                    m.orb(v(1.51, 0.7, 1.), v(0.87, 0.53, 0.88), 7, FROST);
                    m.orb(v(-1.4, -0.35, -1.), v(1.2, 1., 1.), 7, BRICK);
                }
            });
        }
        Glacier => {
            for j in 0..if far { 2 } else { 6 } {
                let p = if j == 0 { O } else { rng.dir().at(0.) * 1.25 };
                m.at(p - Y * 1.8, Quat::from_rotation_arc(Y, (Y * 3. + p).normalize()), |m| {
                    let (h, r) = if j == 0 { (8.6, 1.57) } else { (rng.range(3.2, 7.2), 0.73) };
                    m.frustum(O, h * 0.68, r, r * 0.82, 6, ICE);
                    m.frustum(Y * h * 0.68, h * 0.32, r * 0.82, 0., 6, shade(ICE, 1.27));
                    if !far {
                        m.frustum(Y * h * 0.85, h * 0.16, r * 0.41, 0., 6, FROST);
                    }
                })
            }
        }
        Stump => {
            m.frustum(-Y, 1.86, 0.82, 0.56, 9, BARK);
            m.frustum(Y * 0.86, 0.11, 0.55, 0.5, 9, SNOW);
            for _ in 0..5 {
                let d = rng.dir().at(0.);
                m.tube(Y * 0.45, d * 1.17 - Y * 0.45, 0.29, 0.1, 4, BARK);
            }
        }
        Cairn => {
            for j in 0..5 {
                let r = 0.72 - j as f32 * 0.094;
                m.orb(Y * (0.16 + 0.39 * j as f32), v(r, 0.28, r * 0.89), 7, if j == 4 { SNOW } else { BRICK });
            }
        }
        Shrub | Grass => {
            for j in 0..if kind == Grass { 11 } else { 19 } {
                let a = rng.offset(0.69).at(-0.14);
                let b = a * 1.4 + rng.offset(0.26).at(rng.range(0.28, 0.75));
                let dir = rng.dir().at(0.);
                let c = if kind == Grass { 0x0b85755a } else { BARK };
                m.tri(a - dir * 0.055, a + dir * 0.055, b, c);
                if kind == Shrub {
                    m.tri(a.lerp(b, 0.4), a.lerp(b, 0.65) + dir * 0.14, b + dir * 0.28, NEEDLE);
                    if j % 2 == 0 {
                        m.tri(b - Y * 0.19, b + dir * 0.15, b + Y * 0.09, FROST);
                    }
                }
            }
        }
        _ => unreachable!(),
    }
}

/// The local front of a building is +Z.
fn window(m: &mut Mesh, p: Vec3, w: f32, h: f32, lit: Paint, far: bool) {
    let a = p + Y * (h * 0.66);
    m.rect(p + Y * h * 0.34, w, h * 0.68, 0.08, lit);
    m.tri_n(a - X * w * 0.51, a + X * w * 0.51, p + Y * h, Z, lit);
    if far {
        return;
    }
    for s in [-1., 1.] {
        let edge = X * s * w * 0.55 + Z * 0.035;
        m.rect(p + edge + Y * h * 0.34, 0.115, h * 0.74, 0.16, DARKSTONE);
        m.beam(a + edge, p + Y * (h + 0.08) + Z * 0.02, 0.12, 0.14, GRANITE);
    }
    m.rect(p + Z * 0.06 + Y * h * 0.41, 0.063, h * 0.9, 0.09, BLACK);
    m.rect(p + Z * 0.06 + Y * h * 0.55, w, 0.07, 0.1, BLACK);
    m.rect(p, w + 0.4, 0.15, 0.34, STONE);
    m.rect(p + Y * 0.104, w + 0.31, 0.09, 0.4, SNOW);
}
fn finial(m: &mut Mesh, p: Vec3, r: f32, far: bool) {
    m.frustum(p, 3.6 * r, 0.18 * r, 0., 5, IRON);
    if far {
        return;
    }
    m.orb(p + Y * r * 1.3, Vec3::splat(0.23 * r), 6, GOLD);
    m.beam(p + Y * 1.86 * r - X * r * 0.65, p + Y * 1.86 * r + X * r * 0.65, 0.13 * r, 0.13 * r, GOLD);
    m.hoop(p + Y * r * 1.8, Z, 0.44 * r, 0.07 * r, 10, BRASS);
}
fn spire(m: &mut Mesh, p: Vec3, r: f32, h: f32, far: bool) {
    m.frustum(p, h, r, 0.02, 8, ROOF);
    m.cyl(p - Y * 0.3, 0.38, r, 8, BLACK);
    m.cyl(p + Y * 0.05, 0.19, r * 1.01, 8, FROST);
    for i in 0..8 {
        let a = i as f32 * TAU / 8.;
        let d = heading(a).at(0.);
        let b = heading(a + 0.21).at(0.);
        m.tri_n(p + d * r + Y * 0.14, p + b * r + Y * 0.14, p + Y * (h + 0.19), d + Y * 0.6, FROST);
        if !far {
            m.beam(p + d * r, p + Y * h, 0.11, 0.11, BRASS);
        }
    }
    finial(m, p + Y * (h - 0.08), 1., far);
}
fn battlements(m: &mut Mesh, y: f32, w: f32, d: f32, far: bool) {
    m.rect(Y * y, w + 0.45, 0.57, d + 0.49, DARKSTONE);
    m.rect(Y * (y + 0.33), w + 0.46, 0.19, d + 0.5, SNOW);
    let n = (w / 1.9).round() as i32;
    for i in 0..=n {
        let p = v((i as f32 / n as f32 - 0.5) * (w - 0.68), y + 0.92, 0.);
        m.rect(p, 0.98, 1.21, d, STONE);
        m.rect(p + Y * 0.69, 1.11, 0.22, d + 0.13, SNOW);
        if !far && i % 2 == 0 {
            m.frustum(p + Y * 0.73, 1.53, 0.14, 0., 5, IRON);
        }
    }
}
fn fort(m: &mut Mesh, kind: Model, far: bool) {
    match kind {
        Wall => {
            m.rect(Y * 4., 10.1, 14., 3., STONE);
            battlements(m, 10.8, 10., 3., far);
            for side in [-1., 1.] {
                m.rect(v(0., 4.5, side * 1.55), 1.38, 12., 1., DARKSTONE);
                m.rect(v(0., 5., side * 1.55), 1., 12., 1.14, BRICK);
                if !far {
                    m.rect(v(0., 2.5, side * 1.54), 10., 0.35, 0.33, GRANITE);
                    m.rect(v(0., 9.9, side * 1.54), 10., 0.48, 0.43, BLACK);
                    for i in [-1., 1.] {
                        m.rect(v(i * 2.9, 8., side * 1.506), 0.36, 1.7, 0.1, BLACK);
                    }
                }
            }
        }
        Gate | Arch => {
            let gate = kind == Gate;
            let span = if gate { 5.6 } else { 3.3 };
            let y = if gate { 7.6 } else { 5. };
            for side in [-1., 1.] {
                let x = X * side * span;
                m.rect(x + Y * (y * 0.5 - 0.2), 2.9, y + 1.6, 3.5, STONE);
                m.rect(x + Y * 0.5, 3.41, 2.1, 3.95, DARKSTONE);
                m.rect(x + Y * (y - 1.), 3.42, 0.62, 3.98, GRANITE);
                m.rect(x + Y * (y - 0.58), 3.44, 0.23, 4., SNOW);
                m.beam(x + Y * (y - 0.3), Y * (y + 2.45), 2.8, 3.51, STONE);
                m.beam(x + Y * (y + 0.95), Y * (y + 3.71), 0.26, 3.73, SNOW);
                for s in [-1., 1.] {
                    m.beam(
                        x + Y * (y - 0.98) + Z * s * 1.79,
                        Y * (y + 1.67) + Z * s * 1.79,
                        0.46,
                        0.35,
                        DARKSTONE,
                    );
                    m.beam(x + Y * (y - 0.65) + Z * s * 1.89, Y * (y + 2.) + Z * s * 1.89, 0.13, 0.14, BRASS);
                    if !far {
                        m.rect(x + Y * (y * 0.5) + Z * s * 1.8, 0.72, y + 0.32, 0.31, DARKSTONE);
                        m.rect(x + Y * (y * 0.5) + Z * s * 1.95, 0.44, y + 0.36, 0.24, BRICK);
                        m.orb(x + Y * 3.6 + Z * s * 2.14, v(0.16, 0.44, 0.16), 7, WINDOW);
                    }
                }
                if !gate {
                    finial(m, x + Y * (y + 0.92), 0.96, far);
                }
            }
            if gate {
                m.rect(Y * 11.95, 14.3, 4.55, 3.48, STONE);
                battlements(m, 14., 14.3, 3.52, far);
                for s in [0., PI] {
                    m.at(O, rotate_y(s), |m| {
                        for j in [-1., 1.] {
                            window(m, v(j * 4., 10.9, 1.77), 0.71, 2.45, WINDOW, far);
                        }
                        let p = v(0., 12.1, 1.9);
                        m.cyl(Y * 14.2, 0.65, 1.28, 8, DARKSTONE);
                        m.hoop(p, Z, 1.51, 0.28, 16, IRON);
                        m.hoop(p + Z * 0.04, Z, 1.24, 0.083, 16, GOLD);
                        rune(m, p + Z * 0.07, 1.24, GOLD);
                    });
                }
                for i in -7..=7 {
                    let x = i as f32 * 0.55;
                    m.frustum(v(x, 10.3 - x.abs() * 0.46, 0.), -1.28, 0.13, 0., 5, IRON);
                }
                finial(m, Y * 14.8, 1.53, far);
            } else {
                finial(m, Y * (y + 3.6), 1.2, far);
            }
        }
        Watch | Spire => {
            let tall = kind == Spire;
            let h = if tall { 22. } else { 15. };
            let r = if tall { 4.13 } else { 3.57 };
            m.frustum(-Y * 2.5, h + 2.5, r, r * 0.94, 8, STONE);
            for y in [0., h * 0.5, h - 5.3, h] {
                m.cyl(Y * y, 0.69, r * 1.1, 8, DARKSTONE);
                m.cyl(Y * (y + 0.69), 0.17, r * 1.09, 8, FROST);
            }
            for j in 0..8 {
                m.at(O, rotate_y(j as f32 * TAU / 8. + PI / 8.), |m| {
                    for y in [h - 4., h * 0.5 - 3.8] {
                        window(
                            m,
                            v(0., y, r * 0.91),
                            0.63,
                            2.88,
                            if j % 3 == 1 && y < h - 5. { BLACK } else { WINDOW },
                            far,
                        );
                    }
                    if !far {
                        m.rect(v(1.37, h * 0.5, r * 0.86), 0.66, h + 1.3, 0.67, DARKSTONE);
                        m.rect(v(1.37, h * 0.5, r * 0.95), 0.39, h + 1.4, 0.38, BRICK);
                        for k in 0..4 {
                            let b = v(1.4, h - 4. + k as f32 * 0.9, r * 0.99);
                            m.rect(b, 0.62, 0.2, 0.62, GRANITE);
                        }
                        if j % 2 == 0 {
                            m.frustum(v(1.4, h, r * 0.92), 4.8, 0.68, 0.02, 6, ROOF);
                            finial(m, v(1.4, h + 4.7, r * 0.92), 0.55, false);
                        }
                    }
                });
            }
            spire(m, Y * (h + 1.), r * 1.24, if tall { 16. } else { 9.1 }, far);
        }
        Monument => {
            m.rect(Y * 0.3, 4.16, 1.28, 4.16, DARKSTONE);
            m.rect(Y * 0.92, 3.96, 0.28, 3.96, FROST);
            m.rect(Y * 1.58, 3.18, 1.34, 3.18, STONE);
            m.frustum(Y * 2., 8.9, 1.8, 0.92, 4, DARKSTONE);
            m.frustum(Y * 10.9, 3.2, 0.96, 0., 4, IRON);
            for s in 0..4 {
                let a = heading(s as f32 * FRAC_PI_2).at(0.);
                m.tube(a * 1.93 + Y * 2.1, a * 0.98 + Y * 10.6, 0.099, 0.045, 5, EVIL);
            }
        }
        Rib => {
            let mut prev = Y * -1.;
            for i in 1..=7 {
                let a = i as f32 * 0.218;
                let q = v(0., a.sin() * 10., (1. - a.cos()) * 5.5);
                m.tube(prev, q, 0.94 - (i - 1) as f32 * 0.12, 0.9 - i as f32 * 0.12, 7, BONE);
                prev = q;
            }
        }
        _ => unreachable!(),
    }
}

pub fn rune(m: &mut Mesh, p: Vec3, size: f32, c: Paint) {
    m.beam(p - Y * size, p + Y * size, 0.105 * size, 0.07 * size, c);
    for i in [-1., 1.] {
        for j in [-1., 1.] {
            m.beam(p + Y * j * size * 0.67, p + X * i * size * 0.43, 0.083 * size, 0.065 * size, c);
            m.beam(
                p + Y * j * size * 0.25,
                p + Y * j * size * 0.69 + X * i * size * 0.73,
                0.082 * size,
                0.068 * size,
                c,
            );
        }
    }
}

fn building(m: &mut Mesh, kind: Model, far: bool) {
    if kind == Chimney {
        m.frustum(-Y * 2., 24., 2.72, 1.23, 10, BRICK);
        for i in 0..6 {
            let t = i as f32 / 5.;
            m.cyl(Y * (1. + t * 20.), 0.72, 2.78 - 1.29 * t, 10, IRON);
        }
        m.cyl(Y * 22., 0.14, 1.22, 10, FIRE);
        return;
    }
    let (w, d, h, r, wall, roof) = match kind {
        Cabin => (4.5, 3.5, 3.35, 3.48, PLANK, ROOF),
        Lodge => (5.5, 4., 5.94, 4.5, BRICK, SHINGLE),
        Forge => (5., 4., 4.68, 3.9, DARKSTONE, ROOF),
        Mill => (5., 6., 6.16, 5., PLANK, SHINGLE),
        Chapel | Sanctum(_) => (6., 9., 9.88, 8.8, STONE, ROOF),
        _ => (3., 3.9, 4.6, 3.8, DARKSTONE, ROOF),
    };
    let church = matches!(kind, Chapel | Crypt | Sanctum(_));
    let glass = match kind {
        Sanctum(i) => super::keeps::glass(i),
        _ => WINDOW,
    };
    let wood = if church { DARKSTONE } else { TIMBER };
    m.rect(Y * ((h - 1.) * 0.5), 2. * w, h + 1., 2. * d, wall);
    m.rect(Y * -0.05, 2. * w + 0.48, 1.31, 2. * d + 0.4, DARKSTONE);
    m.rect(Y * (h - 0.12), 2. * w + 0.52, 0.38, 2. * d + 0.51, wood);
    for s in [-1., 1.] {
        let a = X * w * s + Y * h;
        let b = Y * (h + r);
        for side in [-1., 1.] {
            let dz = Z * side * d;
            m.tri_n(dz + a, dz - a + Y * h * 2., dz + b, Z * side, wall);
            let base = X * w * s + Z * d * side;
            m.rect(base + Y * h * 0.5, 0.44, h + 0.1, 0.45, wood);
            if !far {
                m.beam(base + Y * (h - 1.8), base + Y * h - X * s * 1.8, 0.26, 0.24, wood);
                m.beam(base + Y * (h - 1.8), base + Y * h - Z * side * 1.8, 0.25, 0.28, wood);
                m.rect(base + Y * h * 0.52, 0.57, 0.24, 0.57, BRASS);
            }
        }
        let e = a + (a - b) * (0.74 / w);
        let q = Z * (d + 0.78);
        let n = v(s * r, w, 0.).normalize();
        let z = n * 0.31;
        m.quad_n([e + q, e - q, b - q, b + q], n, roof);
        m.quad_n([e + q + z, e - q + z, b - q + z, b + q + z], n, if church { FROST } else { SNOW });
        m.beam(e + q, e - q, 0.49, 0.42, wood);
        for side in [-1., 1.] {
            m.beam(e + q * side, b + q * side, 0.49, 0.45, wood);
            m.beam(e + q * side + z, b + q * side + z, 0.15, 0.46, SNOW);
        }
        if church {
            for j in [-1., 0., 1.] {
                let p = X * s * (w + 0.32) + Z * j * d * 0.76;
                m.rect(p + Y * h * 0.46, 1.21, h * 1.27, 0.87, DARKSTONE);
                m.rect(p + Y * (h + 0.32), 1.46, 0.32, 1.08, GRANITE);
                m.frustum(p + Y * (h + 0.51), 4., 0.74, 0., 4, ROOF);
                if !far {
                    finial(m, p + Y * (h + 4.4), 0.49, far);
                }
            }
        }
        m.at(X * s * w, Quat::from_rotation_y(s * FRAC_PI_2), |m| {
            for j in [-1., 1.] {
                window(
                    m,
                    v(j * d * 0.4, 1.28, 0.05),
                    if church { 1.68 } else { 1.04 },
                    if church { h * 0.7 } else { 1.52 },
                    glass,
                    far,
                );
            }
        });
        if !far {
            let mut rng = Rng::new(398);
            for _ in 0..28 {
                let p = e + Z * rng.range(-d, d);
                m.frustum(p, -rng.range(0.26, 1.14), rng.range(0.03, 0.13), 0., 4, FROST);
            }
        }
    }
    m.beam(v(0., h + r + 0.13, d + 0.91), v(0., h + r + 0.13, -d - 0.91), 0.51, 0.61, SNOW);
    for angle in [0., PI] {
        m.at(O, rotate_y(angle), |m| {
            if let Sanctum(i) = kind {
                m.at(Z * d, Quat::IDENTITY, |m| super::keeps::portal(m, i, far));
                return;
            }
            let width = if church { 2.4 } else { 1.64 };
            let height = if church { 3.7 } else { 2.61 };
            m.rect(v(0., height * 0.5, d + 0.06), width, height, 0.22, TIMBER);
            if !far {
                m.rect(v(0., height, d + 0.13), width + 0.52, 0.24, 0.33, wood);
                m.rect(v(0., height * 0.5, d + 0.18), 0.07, height, 0.05, BLACK);
                for i in [-1., 1.] {
                    m.rect(v(i * (width * 0.5 + 0.06), height * 0.5, d + 0.1), 0.22, height, 0.46, wood);
                    m.rect(v(0., height * (0.5 + i * 0.31), d + 0.19), width, 0.15, 0.08, IRON);
                    m.orb(v(i * 0.19, 1.18, d + 0.23), Vec3::splat(0.094), 6, BRASS);
                    m.beam(v(0., h + 0.73, d), v(i * w * 0.65, h + r * 0.34, d), 0.2, 0.22, wood);
                }
            }
            for side in [-1., 1.] {
                window(
                    m,
                    v(side * w * 0.63, 1.1, d + 0.053),
                    1.,
                    if church { h * 0.53 } else { 1.63 },
                    WINDOW,
                    far,
                );
                if h > 5. && !church {
                    window(m, v(side * w * 0.63, 3.61, d + 0.04), 1., 1.91, BLACK, far);
                }
            }
            if church {
                let p = v(0., h * 0.96, d + 0.18);
                m.tube(p - Z * 0.17, p, 1.64, 1.64, 16, WINDOW);
                m.hoop(p + Z * 0.03, Z, 1.72, 0.31, 16, DARKSTONE);
                rune(m, p + Z * 0.065, 1.55, IRON);
                finial(m, v(0., h + r, d + 0.7), 1.67, far);
            } else {
                window(
                    m,
                    v(0., h + 0.2, d + 0.065),
                    1.28,
                    1.92,
                    if kind == Mill { BLACK } else { WINDOW },
                    far,
                );
            }
        });
    }
    if kind == Mill {
        let p = AXLE;
        m.tube(p - Z * 2., p + Z * 0.37, 0.59, 0.47, 8, IRON);
    } else if church {
        if kind == Chapel {
            m.rect(v(0., h + 1., -d + 3.1), 5.5, 17.2, 5.5, STONE);
            spire(m, v(0., h + 9.6, -d + 3.1), 4.22, 14., far);
        }
    } else {
        let p = v(w * 0.54, h, -d * 0.45);
        m.rect(p + Y * r * 0.5, 1.35, r * 1.55, 1.4, BRICK);
        m.rect(p + Y * r * 1.27, 1.67, 0.55, 1.7, DARKSTONE);
        m.rect(p + Y * (r * 1.27 + 0.31), 1.69, 0.21, 1.7, SNOW);
    }
}
fn crate_box(m: &mut Mesh, p: Vec3, size: Vec3, far: bool) {
    m.block(p, size, PLANK);
    if !far {
        for s in [-1., 1.] {
            for t in [-1., 1.] {
                m.rect(p + v(0., size.y * s, size.z * t) * 0.47, size.x + 0.02, 0.12, 0.13, OAK);
                m.rect(p + v(size.x * s, 0., size.z * t) * 0.47, 0.14, size.y + 0.02, 0.13, IRON);
                m.rect(p + v(size.x * s, size.y * t, 0.) * 0.47, 0.14, 0.14, size.z + 0.02, IRON);
            }
            m.beam(
                p + v(-size.x, -size.y, size.z * s) * 0.5,
                p + v(size.x, size.y, size.z * s) * 0.5,
                0.109,
                0.09,
                OAK,
            );
        }
    }
}
fn furniture(m: &mut Mesh, kind: Model, far: bool) {
    let mut rng = Rng::new(81);
    match kind {
        Lamp | Torch => {
            let tall = kind == Lamp;
            let y = if tall { 3.72 } else { 1.45 };
            m.frustum(Y * -0.46, y + 0.46, 0.19, 0.086, 7, IRON);
            m.cyl(Y * -0.24, 0.68, 0.35, 6, DARKSTONE);
            m.cyl(Y * (y - 0.54), 0.15, 0.23, 6, BRASS);
            if tall {
                m.cyl(Y * (y - 0.12), 0.18, 0.39, 6, IRON);
                m.cyl(Y * y, 0.72, 0.264, 6, WINDOW);
                for j in 0..4 {
                    let p = Y * y + heading(j as f32 * FRAC_PI_2).at(0.) * 0.272;
                    m.cyl(p, 0.86, 0.052, 4, BLACK);
                }
                m.frustum(Y * (y + 0.72), 0.65, 0.54, 0., 6, BLACK);
                m.frustum(Y * (y + 0.91), 0.62, 0.48, 0., 6, SNOW);
                m.frustum(Y * (y + 1.4), 0.54, 0.085, 0., 5, BRASS);
            } else {
                m.frustum(Y * (y - 0.26), 0.48, 0.13, 0.47, 8, BLACK);
                m.cyl(Y * (y + 0.23), 0.058, 0.41, 8, FIRE);
                for j in 0..8 {
                    let p = Y * (y + 0.07) + heading(j as f32 * PI / 4.).at(0.) * 0.41;
                    m.tube(p, p + Y * 0.53, 0.065, 0.019, 4, IRON);
                }
            }
        }
        Grave => {
            m.rect(Y * 0.42, 0.31, 1.98, 0.23, STONE);
            m.rect(Y * 0.96, 1.02, 0.26, 0.23, STONE);
            m.rect(Y * 1.48, 0.39, 0.17, 0.37, SNOW);
            m.rect(Y * 1.13, 1.13, 0.12, 0.31, FROST);
            if !far {
                m.hoop(Y * 0.96, Z, 0.35, 0.13, 8, DARKSTONE);
            }
        }
        Gibbet => {
            m.rect(Y * 2., 0.31, 5., 0.32, TIMBER);
            m.rect(Y * 4.1 + X * 0.61, 2.57, 0.27, 0.35, PLANK);
            m.beam(Y * 3.1, Y * 4.1 + X * 1.03, 0.19, 0.21, PLANK);
            m.cyl(v(1.44, 3.11, 0.), 1., 0.043, 5, LEATHER);
            m.hoop(v(1.44, 2.87, 0.), Z, 0.29, 0.055, 9, LEATHER);
            for i in 0..5 {
                m.rect(v(1.44, 2.44, 0.), 0.75, 0.064, 0.064, IRON);
                let d = heading(i as f32 * 1.257).at(0.) * 0.38;
                m.beam(v(1.44, 2.44, 0.) + d, v(1.44, 1.8, 0.) + d, 0.066, 0.066, IRON);
            }
            m.cyl(v(1.44, 1.76, 0.), 0.08, 0.41, 6, BLACK);
            m.orb(v(1.44, 2., 0.), v(0.25, 0.26, 0.24), 7, BONE);
            for side in [-1., 1.] {
                m.orb(v(1.44 + side * 0.086, 2.04, 0.188), Vec3::splat(0.069), 6, BLACK);
            }
        }
        Stocks => {
            for side in [-1., 1.] {
                let base = X * side * 1.29;
                m.rect(base + Y * 1.31, 0.31, 3.8, 0.31, TIMBER);
                m.frustum(base + Y * 3.18, 0.79, 0.23, 0., 6, BLACK);
                for y in [0.36, 1.29, 2.77, 3.12] {
                    m.rect(base + Y * y, 0.39, 0.16, 0.39, IRON);
                }
                m.beam(base + Y * 2.17, Y * 2.91 + X * side * 0.46, 0.14, 0.17, OAK);
                m.hoop(base + v(0., 1.38, 0.19), Z, 0.129, 0.044, 7, STEEL);
            }
            m.rect(Y * 2.89, 3.69, 0.32, 0.26, PLANK);
            m.rect(Y * 3.08, 3.8, 0.1, 0.35, FROST);
            m.hoop(Y * 2.88, Z, 0.42, 0.087, 9, BRASS);
            m.rect(Y * 2.91, 0.38, 0.39, 0.41, BLACK);
            m.orb(Y * 2.91, v(0.139, 0.216, 0.263), 7, SOUL);
            for i in 0..9 {
                let f = i as f32 / 8.;
                let q = v(-0.91 + f * 1.82, 2.75 - 0.36 * (PI * f).sin(), 0.);
                m.hoop(q, if i % 2 == 0 { Z } else { Y }, 0.129, 0.033, 7, IRON);
            }
        }
        Standard => {
            // The King's icon is visible from either approach to the gate.
            m.cyl(Y * 3., 7.5, 0.18, 8, BLACK);
            m.cyl(Y * 0.23, 0.71, 0.34, 7, IRON);
            m.rect(Y * 5.81, 3.37, 0.18, 0.21, BRASS);
            for i in 0..16 {
                let x = i as f32 * 0.17 - 1.275;
                let edge = i == 0 || i == 15;
                let t = 1.15 + x.abs() * 1.37 + rng.range(-0.5, 0.49);
                let z = 0.08 * (x * 5.).sin();
                let pigment = if edge {
                    BRASS
                } else if i == 2 || i == 13 {
                    WINE
                } else {
                    RED
                };
                m.rect(v(x, (t + 5.82) * 0.5, z), 0.18, 5.82 - t, 0.091, pigment);
                m.tri(v(x - 0.087, t, z), v(x + 0.06, t - 0.67, z), v(x + 0.087, t, z), pigment);
            }
            m.hoop(Y * 6.58, Z, 0.88, 0.138, 15, BLACK);
            m.hoop(Y * 6.58, Z, 0.94, 0.053, 16, BRASS);
            m.orb(Y * 6.58, v(0.59, 0.56, 0.49), if far { 6 } else { 12 }, BONE);
            m.rect(Y * 6.14, 0.71, 0.57, 0.67, BONE);
            super::figures::horns(m, Y * 6.67, 2.17, IRON, far);
            for d in [-1., 1.] {
                let f = Z * d;
                m.tube(Y * 2.44 + f * 0.21, Y * 5.3 + f * 0.21, 0.032, 0.095, 4, LINEN);
                m.hoop(Y * 4.32 + f * 0.21, Z, 0.62, 0.095, 4, LINEN);
                for sx in [-1., 1.] {
                    let eye = v(sx * 0.255, 6.59, d * 0.442);
                    m.orb(eye, v(0.24, 0.18, 0.077), 7, BLACK);
                    m.orb(eye + f * 0.073, v(0.12, 0.071, 0.041), 6, EVIL);
                    m.beam(
                        eye - X * sx * 0.21 + Y * 0.054 + f * 0.031,
                        eye + X * sx * 0.21 + Y * 0.22 + f * 0.031,
                        0.15,
                        0.113,
                        BONE,
                    );
                    m.tube(v(sx * 0.98, 5.09, d * 0.21), v(sx * 0.059, 3.33, d * 0.21), 0.061, 0.052, 4, LINEN);
                }
                m.tri(v(0., 6.54, d * 0.501), v(-0.094, 6.24, d * 0.426), v(0.094, 6.24, d * 0.426), BLACK);
                for i in -2..=2 {
                    m.frustum(v(i as f32 * 0.133, 5.98, d * 0.28), -0.29, 0.083, 0., 5, BONE);
                }
            }
        }
        Banner => {
            m.frustum(-Y * 0.65, 7.5, 0.154, 0.06, 7, IRON);
            m.cyl(Y * 0.1, 0.46, 0.28, 6, BRASS);
            m.frustum(Y * 6.82, 0.59, 0.153, 0., 6, GOLD);
            m.rect(Y * 6.3, 2.26, 0.12, 0.14, BRASS);
            for i in 0..12 {
                let x = i as f32 * 0.15 - 0.83;
                let bottom = 2.4 + x.abs() * 0.79 + rng.range(-0.21, 0.27);
                m.rect(
                    v(x, (bottom + 6.24) * 0.5, 0.096 + (x * 7.).sin() * 0.027),
                    0.156,
                    6.24 - bottom,
                    0.073,
                    if i == 0 || i == 11 { GOLD } else { GREEN },
                );
            }
            for s in [-1., 1.] {
                rune(m, v(0., 4.83, s * 0.23), 0.91, GOLD);
            }
        }
        Palisade | Stakes => {
            let stake = kind == Stakes;
            let n = if stake { 9 } else { 17 };
            for j in 0..n {
                let p = X * (j as f32 - n as f32 * 0.5 + 0.5) * 0.48 - Y * 0.33;
                let q = p
                    + Y * if stake { 1.66 } else { rng.range(2.41, 3.47) }
                    + Z * if stake { 0.92 } else { 0. };
                m.tube(p, q, 0.244, 0.23, 6, BARK);
                m.tube(q, q + (q - p).normalize() * 0.63, 0.23, 0., 6, OAK);
            }
            m.rect(v(0., 0.8, -0.19), n as f32 * 0.48, 0.23, 0.24, TIMBER);
        }
        Fence | Barricade => {
            for side in [-1., 1.] {
                m.rect(v(side * 2.27, 0.45, 0.), 0.34, 1.73, 0.37, TIMBER);
                m.rect(v(side * 2.27, 1.34, 0.), 0.41, 0.12, 0.43, SNOW);
            }
            for j in 0..if kind == Fence { 2 } else { 5 } {
                let y = if kind == Fence { 0.36 + j as f32 * 0.67 } else { 0.12 + j as f32 * 0.25 };
                m.rect(
                    v(0., y, 0.16),
                    5.38,
                    0.237,
                    if kind == Fence { 0.18 } else { 0.55 },
                    if j % 2 == 0 { PLANK } else { TIMBER },
                );
            }
            m.rect(v(0., 1.29, 0.16), 5.4, 0.16, 0.43, SNOW);
        }
        Boxes => {
            crate_box(m, v(-0.64, 0.48, 0.), v(1.25, 0.96, 1.47), far);
            crate_box(m, v(0.66, 0.64, 0.), v(1.29, 1.29, 1.6), far);
            crate_box(m, v(-0.65, 1.39, 0.26), v(0.98, 0.85, 0.86), far);
            m.rect(v(0.66, 1.33, 0.), 1.23, 0.11, 1.57, SNOW);
        }
        Wagon => {
            m.rect(Y * 0.85, 2.38, 0.39, 4.38, PLANK);
            for s in [-1., 1.] {
                m.rect(v(s * 1.08, 1.29, 0.), 0.18, 0.93, 4.38, TIMBER);
                m.rect(v(0., 1.29, s * 2.09), 2.34, 0.93, 0.18, PLANK);
                for t in [-1., 1.] {
                    let p = v(s * 1.34, 0.71, t * 1.39);
                    m.hoop(p, X, 0.77, 0.17, 12, IRON);
                    for i in 0..5 {
                        let q = Quat::from_rotation_x(i as f32 * 0.628) * Y * 0.73;
                        m.beam(p + q, p - q, 0.091, 0.091, OAK);
                    }
                }
            }
            crate_box(m, v(0., 1.55, -0.57), v(1.83, 1.34, 1.9), far);
        }
        Market | Tent => {
            let tent = kind == Tent;
            let w = if tent { 2.37 } else { 2.71 };
            let d = if tent { 2.64 } else { 1.61 };
            let y = if tent { 0. } else { 2.57 };
            let peak = if tent { 2.69 } else { 3.63 };
            for s in [-1., 1.] {
                let a = v(s * w, y, 0.);
                let b = Y * peak;
                m.quad_n(
                    [a - Z * d, a + Z * d, b + Z * d, b - Z * d],
                    v(s, 1., 0.),
                    if tent { CLOTH } else { GREEN },
                );
                let z = Z * s * d;
                m.tri_n(a + z, -a + Y * y * 2. + z, b + z, Z * s, if tent { 0x064c504b } else { GREEN });
                m.beam(a + z, b + z, 0.124, 0.124, TIMBER);
                m.beam(a - z, b - z, 0.124, 0.124, TIMBER);
                m.beam(a - z, a + z, 0.16, 0.16, FROST);
                if !tent {
                    for t in [-1., 1.] {
                        m.rect(v(t * (w - 0.4), 1.35, s * (d - 0.23)), 0.17, 2.9, 0.18, PLANK);
                    }
                    m.rect(v(0., 0.53, s * 1.18), 4.44, 1.12, 0.61, PLANK);
                }
            }
            if tent {
                m.tri_n(v(-0.81, 0., d + 0.01), v(0.81, 0., d + 0.01), v(0., 2.15, d + 0.01), Z, BLACK);
            } else {
                for i in 0..7 {
                    let p = v((i as f32 - 3.) * 0.49, 1.15, 1.12);
                    m.frustum(p, 0.44, 0.17, 0.21, 7, BRASS);
                    m.cyl(p + Y * 0.44, 0.16, 0.092, 7, IRON);
                }
            }
        }
        Altar | Shrine | Anvil => {
            let size = if kind == Altar { 1.5 } else { 0.75 };
            m.rect(Y * 0.48, size * 2., 1.13, 1.12, DARKSTONE);
            m.rect(Y * 1.11, size * 2.14, 0.24, 1.38, if kind == Anvil { STEEL } else { GRANITE });
            if kind == Shrine {
                m.frustum(Y, 2.85, 0.68, 0.39, 6, STONE);
                m.frustum(Y * 3.78, 1., 0.61, 0., 6, IRON);
                rune(m, v(0., 2.57, 0.64), 0.77, GOLD);
            }
        }
        ArrowSign => {
            m.rect(Y * 1.19, 0.23, 3.26, 0.24, TIMBER);
            for s in [-1., 1.] {
                let p = v(s * 0.36, 2.24 + s * 0.29, 0.16);
                m.rect(p, 1.72, 0.46, 0.12, PLANK);
                m.tri_n(p + X * 0.85 * s + Y * 0.24, p + X * 0.85 * s - Y * 0.24, p + X * 1.25 * s, Z, PLANK);
                m.rect(p + Y * 0.26, 1.8, 0.087, 0.16, SNOW);
                rune(m, p + Z * 0.08, 0.23, GOLD);
            }
        }
        _ => interactive(m, kind),
    }
}

fn interactive(m: &mut Mesh, kind: Model) {
    let mut rng = Rng::new(45);
    match kind {
        Fire => {
            for i in 0..12 {
                let p = heading(i as f32 * TAU / 12.).at(0.);
                m.orb(p * 1.04, v(0.34, 0.32, 0.34), 6, STONE);
                m.tube(p * 0.83 + Y * 0.16, -p * 0.23 + Y * rng.range(0.42, 0.66), 0.14, 0.11, 6, TIMBER);
            }
            m.cyl(Y * 0.17, 0.24, 0.73, 10, FIRE);
            for i in [-1., 1.] {
                let p = X * i * 0.95;
                m.beam(p, p + Y * 2.22, 0.13, 0.13, BLACK);
            }
            m.rect(Y * 2.08, 2.44, 0.14, 0.14, IRON);
            m.cyl(Y * 1.4, 0.68, 0.035, 5, IRON);
            m.hoop(Y * 1.17, Z, 0.39, 0.036, 12, IRON);
            m.frustum(Y * 0.71, 0.49, 0.31, 0.45, 9, BLACK);
            m.cyl(Y * 1.16, 0.09, 0.49, 9, STEEL);
            m.cyl(Y * 1.25, 0.012, 0.39, 9, 0x109a4018);
        }
        Chest => {
            m.rect(Y * 0.39, 1.31, 0.78, 0.83, GREEN);
            m.rect(Y * 0.71, 1.38, 0.22, 0.89, IRON);
            for s in [-1., 1.] {
                m.rect(X * s * 0.5 + Y * 0.43, 0.097, 0.79, 0.93, BRASS);
                rune(m, Y * 0.405 + Z * s * 0.46, 0.33, WINDOW);
                m.rect(X * s * 0.5 + Y * 0.87, 0.12, 0.088, 0.94, GOLD);
            }
        }
        Herb => {
            for _ in 0..12 {
                let p = rng.offset(0.52).at(rng.range(0.39, 0.84));
                m.tube(p * 0.31 - Y * 0.35, p, 0.031, 0.02, 4, PINE);
                m.orb(p, Vec3::splat(0.094), 6, 0x10e04829);
                m.tri(p * 0.62, p + X * 0.28 - Y * 0.14, p, PINE);
            }
        }
        Keg => {
            m.cyl(O, 1.22, 0.48, 12, RED);
            for y in [0.05, 0.42, 0.95, 1.17] {
                m.cyl(Y * y, 0.078, 0.5, 12, IRON);
            }
            for i in 0..4 {
                m.at(O, rotate_y(i as f32 * FRAC_PI_2), |m| {
                    for s in [-1., 1.] {
                        m.beam(
                            v(-0.15, 0.7 + s * 0.17, 0.5),
                            v(0.15, 0.7 - s * 0.17, 0.5),
                            0.052,
                            0.04,
                            WINDOW,
                        );
                    }
                });
            }
        }
        Idol => {
            m.frustum(O, 0.94, 0.49, 0.35, 6, STONE);
            m.frustum(Y * 0.93, 0.19, 0.34, 0.56, 6, GOLD);
            m.frustum(Y * 1.21, 0.47, 0., 0.23, 6, SOUL);
            m.frustum(Y * 1.68, 0.46, 0.23, 0., 6, SOUL);
            m.hoop(Y * 1.69, Z, 0.63, 0.046, 17, GOLD);
        }
        Alarm => {
            m.rect(Y * 1.92, 0.25, 4.33, 0.25, IRON);
            m.rect(Y * 1.35, 0.69, 1.09, 0.61, WINE);
            m.rect(Y * 1.49, 0.72, 0.15, 0.69, EVIL);
            for s in [-1., 1.] {
                m.tube(Y * 3.65, Y * 4.03 + X * s * 1.31, 0.15, 0.54, 9, BRASS);
                m.tube(Y * 3.98 + X * s * 1.28, Y * 4.06 + X * s * 1.37, 0.57, 0.55, 9, BLACK);
            }
            m.cyl(Y * 4.34, 0.55, 0.24, 7, EVIL);
        }
        Bell | Beacon => {
            let color = if kind == Bell { EVIL } else { SOUL };
            for s in [-1., 1.] {
                let a = X * s * 1.43;
                m.rect(a + Y * 2.5, 0.43, 5.6, 0.48, BLACK);
                m.rect(a + Y * 0.38, 0.74, 0.93, 0.78, DARKSTONE);
                m.beam(a + Y * 3.96, Y * 6.06, 0.31, 0.39, IRON);
                m.frustum(a + Y * 5.23, 1.29, 0.31, 0., 5, BRASS);
                m.cyl(a + Y * 1.86, 0.19, 0.34, 7, color);
                m.beam(a + Y * 5.12, Y * 6.57, 0.34, 0.45, DARKSTONE);
            }
            m.rect(Y * 4.78, 3.65, 0.41, 0.47, BRASS);
            m.cyl(Y * 4.01, 0.67, 0.16, 8, IRON);
            for (h, r, t) in [(2.38, 1., 0.71), (2.89, 0.71, 0.6), (3.4, 0.6, 0.53), (3.91, 0.53, 0.18)] {
                m.frustum(Y * h, 0.51, r, t, 12, if kind == Bell { BRASS } else { GOLD });
            }
            m.cyl(Y * 2.49, 0.095, 1., 12, color);
            m.orb(Y * 2.23, Vec3::splat(0.28), 8, color);
            m.cyl(Y * 0.38, 1.91, 0.048, 6, TIMBER);
            rune(m, v(0., 5.75, 0.23), 0.88, color);
        }
        Sled => sled(m),
        Blood => {
            for _ in 0..18 {
                let p = rng.offset(1.7).at(0.014);
                let r = rng.range(0.07, 0.53);
                m.orb(p, v(r, 0.024, r * 0.75), 6, 0x00530914);
            }
        }
        Lookout => lookout(m),
        Hall => hall(m),
        _ => unreachable!(),
    }
}
pub fn sled(m: &mut Mesh) {
    m.rect(v(0., 0.42, 0.19), 0.82, 0.51, 2.36, BLACK);
    m.rect(v(0., 0.83, 0.46), 0.56, 0.27, 1.44, LEATHER);
    m.rect(v(0., 0.69, -0.65), 0.97, 0.53, 1.16, WINE);
    m.rect(v(0., 0.76, -1.25), 0.68, 0.18, 0.08, WINDOW);
    m.tube(v(0., 0.7, -0.69), v(0., 1.16, -0.41), 0.19, 0.16, 8, IRON);
    m.rect(v(0., 1.14, -0.41), 1.24, 0.07, 0.083, STEEL);
    for s in [-1., 1.] {
        let p = v(s * 0.67, 0.13, -0.97);
        m.rect(p, 0.21, 0.12, 1.46, BLACK);
        m.beam(p - Z * 0.72, p - Z * 1.05 + Y * 0.24, 0.2, 0.13, BRASS);
        m.tube(p, v(0., 0.62, -0.97), 0.08, 0.08, 7, STEEL);
        m.rect(v(s * 0.49, 1.14, -0.41), 0.31, 0.1, 0.113, BLACK);
        m.rect(v(s * 0.48, 0.81, -0.61), 0.064, 0.072, 1.24, GOLD);
    }
    for i in 0..10 {
        m.rect(v(0., 0.12, i as f32 * 0.16 - 0.17), 0.79, 0.22, 0.099, IRON);
    }
}

fn lookout(m: &mut Mesh) {
    use crate::world::DECK;
    let top = Y * DECK;
    m.rect(top - Y * 0.29, 5.04, 0.58, 5.04, TIMBER);
    m.rect(top - Y * 0.041, 5.18, 0.094, 5.18, SNOW);
    let plate = top + Y * 0.061;
    m.cyl(top + Y * 0.011, 0.046, 1.94, 12, BLACK);
    for (r, width, paint) in [(1.91, 0.08, GOLD), (1.69, 0.051, SOUL), (0.77, 0.073, BRASS)] {
        m.hoop(plate, Y, r, width, 24, paint);
    }
    for i in 0..12 {
        m.at(plate, rotate_y(TAU * i as f32 / 12.), |m| {
            let tip = Z * if i % 3 == 0 { 1.74 } else { 1.43 };
            for side in [-1., 1.] {
                m.beam(v(0.19 * side, 0., 0.84), tip, 0.073, 0.046, if i % 3 == 0 { SOUL } else { GOLD });
            }
        });
    }
    m.at(plate + Y * 0.02, Quat::from_rotation_x(-FRAC_PI_2), |m| rune(m, O, 0.66, SOUL));
    for s in [-1., 1.] {
        for t in [-1., 1.] {
            let foot = v(s * 2., -2., t * 2.);
            m.rect(foot + Y * ((DECK + 2.63) * 0.5), 0.39, DECK + 2.63, 0.39, TIMBER);
            m.frustum(foot + Y * 1.4, 2.31, 0.61, 0.49, 6, DARKSTONE);
            m.cyl(foot + Y * (DECK + 2.48), 0.25, 0.38, 6, BRASS);
            for j in 0..4 {
                let y = DECK * (j as f32 * 0.25);
                let a = v(s * 2., y, t * 2.);
                let b = v(-s * 2., y + DECK * 0.25, t * 2.);
                m.beam(a, b, 0.18, 0.16, PLANK);
                m.beam(a, v(s * 2., b.y, -t * 2.), 0.17, 0.184, PLANK);
                m.cyl(a, 0.32, 0.32, 7, IRON);
            }
        }
        for j in 0..28 {
            let p = v(s * 1.25, j as f32 * 0.67, 0.);
            m.rect(p, 1.78, 0.624, 4.25, if j % 3 == 0 { TIMBER } else { BARK });
            m.rect(v(0., p.y, s * 1.29), 2.46, 0.6, 1.61, BARK);
        }
        m.rect(top + v(s * 2., 0.52, 0.), 0.167, 0.16, 4., OAK);
        m.rect(v(s * 0.51, DECK * 0.5, 2.226), 0.143, DECK + 1.4, 0.18, BRASS);
    }
    for j in 0..50 {
        m.rect(v(0., j as f32 * 0.4 - 0.41, 2.269), 1.09, 0.083, 0.14, if j % 3 == 0 { GOLD } else { OAK });
    }
    let pole = top + v(2., 0., 2.);
    m.cyl(pole, 6.72, 0.136, 7, IRON);
    m.frustum(pole + Y * 6.62, 0.81, 0.199, 0., 6, BRASS);
    m.rect(pole + v(-1.27, 5.44, 0.), 2.59, 1.89, 0.096, GREEN);
    rune(m, pole + v(-1.25, 5.44, 0.09), 0.88, GOLD);
    m.cyl(pole + Y * 3.4, 0.95, 0.32, 8, SOUL);
    m.frustum(pole + Y * 4.36, 0.53, 0.56, 0., 7, BLACK);
    for j in 0..4 {
        let a = rotate_y(j as f32 * FRAC_PI_2);
        m.at(Y * (DECK - 3.66), a, |m| {
            m.rect(Z * 2.18, 2.64, 4.98, 0.07, GREEN);
            rune(m, Z * 2.24, 1.7, GOLD);
        });
    }
}
fn hall(m: &mut Mesh) {
    // Both gable doors lead into one room with open lines of fire across it.
    let w = 4.65;
    let d = 4.5;
    let eave = Y * 5.1;
    let ridge = Y * 8.6;
    m.rect(Y * 0.024, 9.28, 0.091, 9., TIMBER);
    for s in [-1., 1.] {
        let side = X * w * s;
        m.rect(side + Y * 2.1, 0.38, 6., 9., BRICK);
        for z in [-3.76, 0., 3.76] {
            m.rect(side + v(0., 2.64, z), 0.69, 5.48, 0.39, TIMBER);
        }
        let end = Z * d * s;
        m.rect(end + Y * 4.47, 2.48, 1.31, 0.38, PLANK);
        m.rect(end + Y * 3.69, 3.16, 0.29, 0.73, IRON);
        for t in [-1., 1.] {
            let base = end + X * t * 2.92;
            m.rect(base + Y * 2.1, 3.52, 6., 0.38, PLANK);
            m.rect(end + X * t * 1.28 + Y * 1.89, 0.25, 3.81, 0.66, TIMBER);
            for direction in [-1., 1.] {
                let p = base + Y * 1.07 + Z * direction * 0.21;
                m.at(p, rotate_y(if direction > 0. { 0. } else { PI }), |m| {
                    window(m, O, 1.54, 2.25, WINDOW, false)
                });
            }
        }
        m.tri_n(end + side + eave, end - side + eave, end + ridge, Z * s, PLANK);
        let a = side * 1.16 + eave - Y * 0.34;
        let b = Z * 5.3;
        let n = v(s * 0.7, 1., 0.).normalize();
        m.quad_n([a - b, a + b, ridge + b, ridge - b], n, ROOF);
        let up = n * 0.24;
        m.quad_n([a - b + up, a + b + up, ridge + b + up, ridge - b + up], n, SNOW);
        for j in [-1., 1.] {
            m.beam(a + b * j, ridge + b * j, 0.38, 0.39, TIMBER);
            m.beam(a + b * j + up, ridge + b * j + up, 0.13, 0.42, FROST);
        }
        m.beam(a - b, a + b, 0.42, 0.48, TIMBER);
        rune(m, end + Y * 5.89 + Z * 0.26 * s, 1.24, BRASS);
        for z in [-2.81, 0., 2.81] {
            m.beam(side + eave + Z * z, ridge + Z * z, 0.38, 0.34, TIMBER);
            m.rect(eave + Z * z, 9.31, 0.29, 0.41, TIMBER);
            let p = v(0., 3.7, z);
            m.cyl(p + Y * 0.48, 1., 0.033, 5, IRON);
            m.cyl(p, 0.56, 0.19, 7, WINDOW);
            m.cyl(p - Y * 0.07, 0.112, 0.27, 7, BRASS);
        }
    }
}

const AXLE: Vec3 = Vec3::new(0., 7.54, 7.82);
pub fn rotor(m: &mut Mesh, angle: f32, far: bool) {
    let p = AXLE;
    m.tube(p + Z * 0.28, p + Z * 0.43, 0.38, 0.21, 8, BRASS);
    for i in 0..4 {
        m.at(p, Quat::from_rotation_z(i as f32 * FRAC_PI_2 + angle), |m| {
            m.rect(Y * 3.3, 0.26, 6.6, 0.3, TIMBER);
            m.rect(Y * 4.47 + X * 0.68, 1.28, 4.1, 0.18, 0x06635c50);
            if !far {
                for k in 0..6 {
                    m.rect(v(0.71, 2.45 + k as f32 * 0.76, 0.12), 1.46, 0.11, 0.11, TIMBER);
                }
            }
        });
    }
}
