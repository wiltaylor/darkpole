//! Articulated actors. In character space north (-Z) is forward, the feet are
//! at the origin, and the nominal standing height is 1.8 metres.
use super::{mesh::*, models::rune, warbands};
use crate::{game::Kind, math::*, world::Biome::*};
use Kind::*;
use glam::{Mat4, Quat, Vec3, vec3 as v};
use std::f32::consts::{FRAC_PI_2, PI, TAU};
const X: Vec3 = Vec3::X;
const Y: Vec3 = Vec3::Y;
const Z: Vec3 = Vec3::Z;
const O: Vec3 = Vec3::ZERO;
const VOID: Paint = 0x000a080d;
const SINEW: Paint = 0x075d3730;
const RUST: Paint = 0x044e372f;
const PALE: Paint = 0x07d0c9ac;
const FUR: Paint = 0x06aa9f87;

pub struct Pose {
    pub kind: Kind,
    pub pos: Vec3,
    pub yaw: f32,
    pub time: f32,
    pub step: f32,
    pub pace: f32,
    pub cast: f32,
    pub hurt: f32,
    pub fallen: f32,
    pub ally: bool,
    pub resident: Option<super::townsfolk::Resident>,
    /// Horizontal head turn for the merchant at a stall.
    pub merchant_glance: Option<f32>,
    pub guard: bool,
    pub medic: bool,
    pub riding: f32,
    pub duck: f32,
    pub elevation: f32,
    pub hal: bool,
    pub bound: bool,
    pub unarmed: bool,
    pub spectral: bool,
    pub quarry: Option<usize>,
    pub far: bool,
    pub seed: usize,
}
impl Pose {
    pub fn idle(kind: Kind, pos: Vec3, yaw: f32, time: f32) -> Self {
        Self {
            kind,
            pos,
            yaw,
            time,
            step: 0.,
            pace: 0.,
            cast: 0.,
            hurt: 0.,
            fallen: 0.,
            ally: false,
            resident: None,
            merchant_glance: None,
            guard: false,
            medic: false,
            riding: 0.,
            duck: 0.,
            elevation: 0.,
            hal: false,
            bound: false,
            unarmed: false,
            spectral: false,
            quarry: None,
            far: false,
            seed: 0,
        }
    }
    pub fn draw(&self, m: &mut Mesh) {
        let quadruped = self.kind.wild() || self.kind == Hound;
        let scale = if let Some(r) = self.quarry {
            crate::game::LEGENDS[r].scale
        } else if quadruped {
            1.
        } else {
            self.kind.height() / 1.8
        };
        let collapse = smooth(0., 0.49, self.fallen);
        // Fallen quadrupeds lie on a flank with their shoulder just above the snow.
        let shoulder = match self.kind {
            Stag => 0.28,
            Hare => 0.117,
            Bear => 0.53,
            _ => 0.196,
        };
        let at = self.pos + Y * collapse * scale * if quadruped { shoulder } else { 0.22 };
        let rotation = rotate_y(self.yaw)
            * if quadruped {
                Quat::from_rotation_z(collapse * FRAC_PI_2)
            } else {
                Quat::from_rotation_x(collapse * FRAC_PI_2)
            };
        m.with(Mat4::from_scale_rotation_translation(Vec3::splat(scale), rotation, at), |m| {
            if quadruped {
                animal(m, self);
            } else {
                humanoid(m, self);
            }
        });
    }
}
pub(super) fn horns(m: &mut Mesh, p: Vec3, size: f32, material: Paint, far: bool) {
    m.with(Mat4::from_scale_rotation_translation(Vec3::splat(size), Quat::IDENTITY, p), |m| {
        for side in [-1., 1.] {
            let mut start = v(side * 0.081, 0., 0.);
            let mut radius = 0.051;
            for (i, (x, y, z)) in [
                (0.19, 0.19, 0.07),
                (0.41, 0.34, 0.12),
                (0.46, 0.55, 0.081),
                (0.61, 0.69, 0.05),
                (0.63, 0.88, -0.08),
            ]
            .into_iter()
            .enumerate()
            {
                let q = v(x * side, y, z);
                let r = radius - 0.009;
                m.tube(start, q, radius, r, if far { 4 } else { 7 }, material);
                if i < 4 {
                    let fork = q + v(side * (0.13 - i as f32 * 0.086), 0.12, -0.11);
                    let tip = fork + v(side * 0.013, 0.21 - i as f32 * 0.018, -0.046);
                    m.tube(q, fork, r * 0.71, r * 0.51, 5, material);
                    m.tube(fork, tip, r * 0.52, 0., 5, material);
                }
                radius = r;
                start = q;
            }
        }
    });
}
fn skull(m: &mut Mesh, ally: bool, santa: bool, boss: bool, far: bool) {
    let skin = if ally {
        SKIN
    } else if santa {
        0x07978d7d
    } else {
        DEAD
    };
    let eyes = if ally { 0x1074ddda } else { EVIL };
    m.orb(v(0., 0.024, 0.008), v(0.154, 0.176, 0.149), if far { 6 } else { 12 }, skin);
    m.orb(v(0., -0.097, -0.041), v(0.109, 0.095, 0.107), 8, skin);
    let jaw = if ally { 0.014 } else { 0.049 };
    m.rect(v(0., -0.112, -0.145), 0.145, jaw, 0.038, VOID);
    for s in [-1., 1.] {
        if !santa {
            let base = v(s * 0.13, -0.003, 0.002);
            let tip = v(s * 0.315, 0.143, 0.046);
            m.tube(base, tip, 0.061, 0., 5, skin);
            if !far {
                m.tri_n(
                    base - Z * 0.064,
                    tip - Z * 0.01,
                    base + X * s * 0.056 - Y * 0.019,
                    -Z,
                    if ally { 0x07884c43 } else { SINEW },
                );
                m.hoop(base + X * s * 0.049 - Y * 0.04, -Z, 0.026, 0.008, 9, GOLD);
            }
        }
        let eye = v(s * 0.067, -0.009, -0.128);
        m.orb(eye, v(0.063, 0.055, 0.042), if far { 5 } else { 9 }, VOID);
        m.orb(eye - Z * 0.041, v(if boss { 0.023 } else { 0.018 }, 0.014, 0.011), 6, eyes);
        if !far {
            // Sloping supraorbital ridge, cheekbone and gaunt temple.
            m.tube(
                v(s * 0.009, 0.013, -0.159),
                v(s * 0.134, 0.06, -0.113),
                0.026,
                0.032,
                6,
                if ally { TIMBER } else { skin },
            );
            m.tube(v(s * 0.132, -0.042, -0.092), v(s * 0.064, -0.068, -0.141), 0.042, 0.021, 6, skin);
            m.tube(v(s * 0.134, -0.049, -0.071), v(s * 0.088, -0.155, -0.097), 0.025, 0.023, 5, skin);
            if !ally {
                for j in 0..4 {
                    let x = (0.01 + 0.019 * j as f32) * s;
                    let z = -0.173 + (j * j) as f32 * 0.001;
                    m.tube(v(x, -0.084, z), v(x, -0.111 - (j % 3) as f32 * 0.005, z), 0.011, 0.0077, 5, PALE);
                    m.tube(v(x, -0.14, z), v(x, -0.119, z), 0.009, 0.006, 5, BONE);
                }
            }
        }
    }
    m.tube(v(0., -0.055, -0.154), v(0., 0.017, -0.139), 0.034, 0.009, 6, if ally { SKIN } else { VOID });
    if santa {
        // Long irregular locks, separated to preserve the death mask.
        let mut rng = Rng::new(777);
        for j in 0..if far { 9 } else { 39 } {
            let x = rng.range(-0.143, 0.143);
            let side = x.signum();
            let y = -0.138 + (x.abs() * 0.48) - rng.unit() * 0.066;
            let start = v(x, y, -0.153 + x.abs() * 0.33);
            let mid = v(x * 1.26, -0.266 - rng.range(0., 0.081), -0.333 + rng.unit() * 0.039);
            let tip = v(
                x * 0.86 + side * 0.016,
                -0.61 + x.abs() * 1.45 + rng.range(-0.09, 0.08),
                -0.411 + rng.unit() * 0.063,
            );
            let c = shade(PALE, rng.range(0.58, 1.09));
            m.tube(start, mid, 0.046, 0.039, 5, c);
            m.tube(mid, tip, 0.044, 0., 5, c);
            if j % 4 == 0 {
                m.tube(mid - Z * 0.033, tip - Y * 0.047, 0.014, 0., 5, FROST);
            }
        }
        for s in [-1., 1.] {
            for j in 0..5 {
                let a = v(s * 0.139, 0.14 - j as f32 * 0.039, -0.057);
                let b = a + v(s * 0.09, -0.157, -0.036);
                m.tube(a, b, 0.064, 0.044, 6, FUR);
                m.tube(b, b + v(s * 0.069, -0.19, 0.064), 0.047, 0., 5, PALE);
            }
        }
    }
}
fn crown(m: &mut Mesh, far: bool) {
    m.frustum(v(0., 0.108, 0.023), 0.164, 0.224, 0.239, 12, BLACK);
    for y in [0.108, 0.237] {
        m.cyl(v(0., y, 0.023), 0.018, 0.243, 12, GOLD);
    }
    for i in 0..12 {
        let a = i as f32 * TAU / 12.;
        let offset = heading(a).at(0.);
        let p = offset * 0.217 + v(0., 0.134, 0.023);
        let h = if i == 0 {
            0.606
        } else if i % 2 == 0 {
            0.498
        } else {
            0.32
        };
        let tip = p + offset * 0.126 + Y * h;
        m.tube(p, tip, 0.082, 0., 5, IRON);
        if !far {
            m.tube(p + offset * 0.072, tip, 0.023, 0., 5, BRASS);
            m.orb(p + offset * 0.078 + Y * 0.066, Vec3::splat(0.024), 6, if i % 2 == 0 { EVIL } else { GOLD });
            let fork = p.lerp(tip, 0.6);
            m.tube(fork, fork + offset * 0.093 + Y * 0.11, 0.024, 0., 5, BLACK);
        }
    }
    m.orb(v(0., 0.136, -0.275), v(0.042, 0.068, 0.027), 7, EVIL);
}
fn hood(m: &mut Mesh, p: &Pose, cloth: Paint) {
    let santa = p.kind == Santa;
    let priest = matches!(p.kind, Hexer | Matron | Bishop | Cantor);
    let helmet = matches!(p.kind, Brute | Founder | Musketeer | Sawyer | Rimeguard);
    if let Revenant(b) = p.kind {
        warbands::mask(m, b, p);
    } else if let Some(person) = p.resident {
        person.hat(m, p.far);
    } else if p.medic {
        super::convoy::medic_hood(m, cloth, p.far);
    } else if p.guard {
        // Black half-mask and lit brass brow mark the three riders even
        // in silhouette. Keep the ears clear of the helmet's flanges.
        m.frustum(Y * 0.057, 0.174, 0.206, 0.139, 8, BLACK);
        m.cyl(Y * 0.061, 0.052, 0.213, 8, trim_guard(p.seed));
        m.frustum(Y * 0.224, 0.109, 0.135, 0.047, 8, cloth);
        m.orb(v(0., -0.11, -0.105), v(0.144, 0.092, 0.111), 7, CLOTH);
        m.cyl(-Y * 0.165, 0.077, 0.192, 7, cloth);
        for s in [-1., 1.] {
            m.beam(v(0., 0.023, -0.213), v(s * 0.16, 0.159, -0.111), 0.024, 0.018, GOLD);
            m.tube(v(s * 0.134, 0.083, 0.), v(s * 0.181, 0.347, 0.148), 0.051, 0., 5, STEEL);
        }
        m.orb(v(0., 0.075, -0.211), Vec3::splat(0.031), 6, SOUL);
    } else if santa || priest || p.kind == Huntsman {
        m.orb(v(0., 0.071, 0.105), v(0.235, 0.282, 0.193), 9, cloth);
        for s in [-1., 1.] {
            m.tube(v(s * 0.147, 0.169, 0.016), v(s * 0.227, -0.23, 0.092), 0.068, 0.106, 7, cloth);
        }
        if santa {
            crown(m, p.far);
        }
        if p.kind == Bishop {
            m.frustum(Y * 0.139, 0.568, 0.213, 0.056, 6, BLACK);
        }
        if matches!(p.kind, Huntsman | Santa) {
            horns(
                m,
                Y * 0.156 + Z * 0.08,
                if santa { 0.88 } else { 0.95 },
                if p.kind == Matron {
                    ICE
                } else if santa {
                    BLACK
                } else {
                    BONE
                },
                p.far,
            );
        }
    } else if helmet {
        m.frustum(Y * 0.071, 0.174, 0.204, 0.128, 7, IRON);
        m.cyl(Y * 0.052, 0.055, 0.215, 8, BRASS);
        m.frustum(Y * 0.241, 0.18, 0.101, 0., 6, BLACK);
        if p.kind == Founder {
            m.rect(v(0., -0.079, -0.157), 0.224, 0.107, 0.059, IRON);
        }
    } else {
        let tip = v(0.095, 0.33, 0.227);
        m.tube(Y * 0.064, tip, 0.187, 0.032, 7, cloth);
        m.cyl(Y * 0.071, 0.047, 0.184, 8, if p.ally { FUR } else { LEATHER });
        m.tube(tip, tip + Z * 0.084 - Y * 0.17, 0.031, 0., 5, cloth);
    }
}
fn trim_guard(i: usize) -> Paint {
    [GOLD, STEEL, BRASS][i % 3]
}
fn humanoid(m: &mut Mesh, p: &Pose) {
    let merchant = p.merchant_glance.is_some();
    let kind = p.kind;
    let boss = kind.boss();
    let santa = kind == Santa;
    let heavy = matches!(
        kind,
        Brute
            | Founder
            | Santa
            | Huntsman
            | Rimeguard
            | Revenant(Leviathan | Basalt | Foundry | Rookery | Crown)
    );
    let robe = matches!(
        kind,
        Hexer | Bishop | Matron | Santa | Cantor | Revenant(Whitebark | Drowned | Choir | Marrow | Crown)
    );
    let rifle = p.ally || matches!(kind, Musketeer | Revenant(Glassfall | Foundry));
    let ranged = kind.ranged() || p.ally;
    let cloth = if let Some(person) = p.resident {
        person.cloth()
    } else if p.medic {
        0x06924726
    } else if merchant {
        [0x0655161d, 0x0618544e, 0x06343e54, 0x06432842][p.seed % 4]
    } else if p.guard {
        [0x06175c61, 0x06264256, 0x06174141][p.seed % 3]
    } else if p.ally {
        [GREEN, 0x06285449, 0x06263e4d, 0x06364535][p.seed % 4]
    } else {
        match kind {
            Revenant(b) => warbands::cloth(b),
            Santa => 0x067e0913,
            Matron => 0x0634556a,
            Founder => 0x0684321b,
            Rimeguard => 0x062d5477,
            Sawyer => 0x06393329,
            Cantor => 0x06251c38,
            Powderman => 0x06942d16,
            Hexer | Bishop => 0x06432951,
            Musketeer => 0x06332f39,
            Huntsman => LEATHER,
            _ => RED,
        }
    };
    let trim = if boss || p.ally { GOLD } else { RUST };
    let width = if heavy { 0.297 } else { 0.221 };
    let step = p.step;
    let stride = p.pace;
    let sway = step.sin() * stride;
    let breathe = (p.time * 2.46 + p.seed as f32 * 0.7).sin();
    let cast = p.cast;
    let bob = 0.022 * stride * (step * 2.).cos() + breathe * 0.0037;
    let hip_y = 0.816 + bob - p.duck * 0.359;
    let hip = Y * hip_y;
    for s in [-1., 1.] {
        let walk = if s == 1. { step } else { step + PI };
        let lift = walk.sin().max(0.) * stride;
        let shift = walk.cos() * stride;
        let top = hip + X * s * 0.109;
        let foot = v(s * 0.145, 0.102 + lift * 0.16, shift * 0.33 + s * 0.079 + p.duck * s * 0.22)
            .lerp(v(s * 0.368, 0.405, -0.18), p.riding);
        let knee = v(0.129 * s, 0.47 + lift * 0.13, foot.z * 0.56 - 0.105 - lift * 0.09)
            .lerp(v(s * 0.322, 0.723, -0.302), p.riding)
            .lerp(v(s * 0.212, if s < 0. { 0.413 } else { 0.11 }, -0.35), p.duck);
        m.tube(top, knee, 0.116, 0.088, 6, CLOTH);
        m.tube(knee, foot, 0.091, 0.068, 6, LEATHER);
        m.orb(foot - Z * 0.046, v(0.096, 0.111, 0.162), 6, BLACK);
        if !p.far {
            m.tube(
                foot.lerp(knee, 0.21),
                foot.lerp(knee, 0.71),
                0.081,
                0.109,
                7,
                if heavy { IRON } else { LEATHER },
            );
            m.tube(foot.lerp(knee, 0.68), foot.lerp(knee, 0.78), 0.114, 0.112, 7, trim);
            m.orb(knee - Z * 0.04, v(0.104, 0.115, 0.073), 7, IRON);
        }
    }
    if robe {
        m.frustum(Y * 0.105, 0.85, 0.354, 0.197, 9, shade(cloth, 0.71));
        for j in 0..13 {
            let dir = heading(j as f32 * TAU / 13.).at(0.);
            let side = dir.cross(Y);
            let top = hip + dir * 0.21;
            let bottom = dir * 0.381 + Y * (0.038 + (j % 3) as f32 * 0.056);
            m.quad_n(
                [top - side * 0.04, top + side * 0.04, bottom + side * 0.071, bottom - side * 0.071],
                dir,
                shade(cloth, 0.95),
            );
            if j % 3 == 0 {
                m.beam(top, bottom, 0.019, 0.021, trim);
            }
        }
    }
    let tilt = if p.ally {
        -0.022 - p.riding * 0.14 - p.duck * 0.31
    } else if santa {
        -0.071
    } else {
        -0.151
    };
    m.at(hip, Quat::from_rotation_x(tilt + p.hurt * 0.19) * Quat::from_rotation_y(sway * 0.095), |m| {
        m.frustum(-Y * 0.149, 0.31, width * 1.18, width * 0.89, 8, cloth);
        m.frustum(Y * 0.056, 0.486, width * 0.79, width * 1.17, 8, if heavy && !santa { IRON } else { cloth });
        m.orb(Y * 0.481, v(width * 1.07, 0.134, 0.198), 7, cloth);
        m.cyl(Y * 0.031, 0.123, width * 0.99, 9, LEATHER);
        m.rect(v(0., 0.089, -width), 0.116, 0.101, 0.036, trim);
        m.cyl(Y * 0.53, 0.19, 0.098, 6, if p.ally { SKIN } else { SINEW });
        if (merchant || p.resident.is_some()) && !p.far {
            m.rect(v(0., 0.327, -0.218), 0.294, 0.377, 0.052, LEATHER);
            for s in [-1., 1.] {
                m.beam(v(s * 0.12, 0.453, -0.232), v(s * 0.156, 0.59, -0.102), 0.048, 0.038, TIMBER);
                m.orb(v(s * 0.113, 0.453, -0.247), Vec3::splat(0.019), 6, BRASS);
            }
            rune(m, v(0., 0.349, -0.254), 0.079, GOLD);
        } else if !p.far {
            for s in [-1., 1.] {
                let strap = v(s * 0.179, 0.56, -0.135);
                m.beam(strap, v(-s * 0.157, 0.113, -width * 0.73), 0.064, 0.087, LEATHER);
                for j in 0..3 {
                    let p = v(s * (0.08 + j as f32 * 0.041), 0.093, -width * 1.02 + j as f32 * 0.03);
                    m.cyl(p, 0.083, 0.017, 6, BRASS);
                }
            }
            rune(m, v(0., 0.382, -width * 1.084), 0.11, trim);
        }
        if p.medic {
            super::convoy::satchel(m);
        }
        if boss {
            super::regalia::mantle(m, p);
        }
        super::specialists::equipment(m, p);
        if let Revenant(b) = kind {
            warbands::mantle(m, b, p);
        }
        if boss || p.ally || robe {
            let mut rng = Rng::new(3686);
            for j in 0..11 {
                let x = (j as f32 - 5.) * 0.044;
                let bottom = v(x * 1.71, -rng.range(0.41, 0.811), 0.36 + breathe * 0.064 + stride * 0.21)
                    .lerp(v(x * 1.28, -0.06, 0.29), p.riding.max(p.duck));
                let top = v(x, 0.51, 0.14);
                m.quad_n(
                    [top - X * 0.025, top + X * 0.025, bottom + X * 0.044, bottom - X * 0.041],
                    Z,
                    shade(cloth, rng.range(0.61, 0.95)),
                );
            }
        }
        for s in [-1., 1.] {
            let arm = X * width * s + Y * 0.511;
            let elbow = if p.bound {
                v(s * 0.46, 0.46, 0.)
            } else {
                arm + v(s * (0.092 + cast * 0.159), -0.308 + cast * 0.22, s * sway * 0.16 - 0.021 - cast * 0.15)
            };
            let hand = if p.bound {
                let hand = v(s * 0.696, 0.59, 0.);
                m.tube(hand, hand + X * s * 0.71, 0.036, 0.033, 5, IRON);
                m.hoop(hand, X, 0.112, 0.029, 7, BLACK);
                hand
            } else if p.resident.is_some() {
                v(s * 0.335, if s > 0. { 0.187 } else { -0.025 }, if s > 0. { -0.381 } else { -0.194 })
            } else if p.unarmed {
                elbow + v(s * 0.033, -0.228 + p.pace * 0.27, -0.162 + s * sway * 0.27)
            } else if merchant {
                // Hands on either side of the open ledger.
                v(s * 0.294, 0.278, -0.342)
            } else if rifle {
                if matches!(kind, Revenant(_)) {
                    v(
                        0.123,
                        0.32 + cast * 0.221 + if s < 0. { -0.155 * (1. - cast) } else { 0. },
                        -0.384 + 0.148 * s,
                    )
                } else {
                    v(s * 0.101, 0.282 + cast * 0.245, -0.34 - 0.13 * s)
                }
            } else if robe {
                elbow + v(s * (0.026 + cast * 0.18), -0.147 + cast * 0.37, -0.241)
            } else {
                elbow + v(s * 0.011, -0.208 + cast * 0.389, -0.171 - 0.117 * cast)
            };
            let elbow = elbow.lerp(v(s * 0.338, 0.27, -0.17), p.riding);
            let hand = hand.lerp(v(s * 0.291, 0.317, if p.seed == 0 { -0.473 } else { -0.274 }), p.riding);
            let hand = if p.hal && s < 0. && p.fallen <= 0. {
                let twitch = 0.027 * (p.time * 38.).sin();
                let q = hand + twitch * X + twitch * Y * 0.4;
                m.tube(elbow.lerp(q, 0.07), elbow.lerp(q, 0.49), 0.107, 0.082, 8, GREEN);
                m.tube(elbow.lerp(q, 0.47), elbow.lerp(q, 0.54), 0.089, 0.083, 8, GOLD);
                q
            } else {
                hand
            };
            m.tube(arm, elbow, 0.109, 0.086, 6, cloth);
            m.tube(elbow, hand, 0.084, 0.062, 6, if heavy { IRON } else { LEATHER });
            m.orb(hand, v(0.084, 0.091, 0.083), 6, if p.ally { LEATHER } else { BONE });
            let shoulder = arm + X * s * 0.036;
            let radius = if heavy { 0.175 } else { 0.132 };
            m.orb(shoulder, v(radius, radius * 0.8, radius), 7, if heavy || p.ally { IRON } else { cloth });
            if p.guard {
                m.cyl(shoulder + Y * 0.024, 0.026, radius * 1.02, 8, SOUL);
                m.cyl(shoulder + Y * 0.061, 0.042, radius * 0.97, 8, trim_guard(p.seed));
            }
            if !p.far {
                m.tube(elbow.lerp(hand, 0.73), elbow.lerp(hand, 0.86), 0.088, 0.088, 7, trim);
                m.cyl(shoulder - Y * 0.029, 0.03, radius * 1.04, 8, trim);
            }
            if heavy && !matches!(kind, Revenant(_)) {
                for j in 0..3 {
                    let a = shoulder + v(s * (0.024 + j as f32 * 0.043), 0.056, (j as f32 - 1.) * 0.063);
                    m.tube(
                        a,
                        a + v(s * (0.059 + j as f32 * 0.034), 0.189, 0.046),
                        0.056,
                        0.,
                        6,
                        if santa { BLACK } else { BONE },
                    );
                }
            }
            if let Some(person) = p.resident {
                if s > 0. {
                    person.carry(m, hand);
                }
            } else if s > 0. && !p.bound && !p.unarmed && !merchant && p.riding < 0.5 {
                if let Revenant(b) = kind {
                    warbands::weapon(m, b, hand, p);
                } else if kind == Musketeer || p.ally {
                    m.at(hand, Quat::from_rotation_x(-0.44 + cast * (0.44 + p.elevation)), |m| {
                        m.rect(O, 0.091, 0.129, 0.66, PLANK);
                        m.tube(Y * 0.046, Y * 0.046 - Z * 0.79, 0.052, 0.036, 7, IRON);
                        m.tube(Y * 0.046 - Z * 0.71, Y * 0.046 - Z * 0.77, 0.046, 0.046, 7, BRASS);
                        if p.guard {
                            m.rect(v(0., -0.114, -0.127), 0.077, 0.176, 0.114, BLACK);
                            m.rect(v(0., 0.11, -0.148), 0.071, 0.067, 0.194, BLACK);
                            m.rect(v(0., 0.11, -0.25), 0.044, 0.033, 0.02, SOUL);
                        }
                    });
                } else if kind == Sawyer {
                    m.at(hand + v(0.115, 0., -0.13), Quat::from_rotation_y(0.36), |m| {
                        super::specialists::saw(m, p.time * 0.48, p.far);
                    });
                } else if kind == Founder {
                    super::regalia::hammer(m, hand, cast);
                } else if robe {
                    let top = hand + Y * 1.1;
                    m.tube(hand - Y * 0.78, top, 0.044, 0.03, 6, IRON);
                    m.hoop(top, -Z, 0.184, 0.034, 9, GOLD);
                    m.orb(
                        top,
                        Vec3::splat(0.077),
                        7,
                        if kind == Matron {
                            SOUL
                        } else if kind == Cantor {
                            ARCANE
                        } else {
                            EVIL
                        },
                    );
                    for sign in [-1., 1.] {
                        m.tube(top + X * 0.17 * sign, top + X * 0.22 * sign + Y * 0.344, 0.043, 0., 5, BRASS);
                    }
                } else if !ranged {
                    let length = if heavy { 0.828 } else { 0.516 };
                    let top = hand + v(0.09, 0.19 + cast * 0.62, -length);
                    m.tube(hand + Z * 0.164, top, 0.036, 0.031, 6, PLANK);
                    m.at(top, Quat::from_rotation_x(-0.13), |m| {
                        m.rect(O, 0.089, if heavy { 0.35 } else { 0.25 }, 0.17, IRON);
                        let size = if heavy { 0.23 } else { 0.14 };
                        m.quad_n(
                            [
                                Y * size - Z * 0.08,
                                Y * size + Z * 0.08,
                                Y * size * 1.42 + Z * 0.21,
                                Y * size * 1.42 - Z * 0.17,
                            ],
                            X,
                            STEEL,
                        );
                    });
                }
            }
        }
        if santa || p.ally || kind == Huntsman {
            let mut rng = Rng::new(1845);
            for _ in 0..if p.far { 12 } else { 41 } {
                let offset = rng.dir().at(rng.range(0.52, 0.658));
                let q = v(offset.x * width * 1.04, offset.y, offset.z * 0.191);
                if santa && q.z < -0.105 {
                    continue;
                }
                m.orb(
                    q,
                    v(0.094, 0.066, 0.081),
                    6,
                    shade(if santa { FUR } else { 0x067b705e }, rng.range(0.75, 1.21)),
                );
            }
        }
        let glance = p.merchant_glance.unwrap_or_default();
        m.at(
            Y * 0.77 - Z * 0.046,
            Quat::from_rotation_y(glance) * Quat::from_rotation_x(-tilt + 0.032 * breathe),
            |m| {
                skull(m, p.ally, santa, boss, p.far);
                hood(m, p, cloth);
                if merchant && !p.far {
                    m.hoop(v(0.069, 0.009, -0.164), Z, 0.057, 0.009, 11, GOLD);
                    m.beam(v(0.119, 0.01, -0.169), v(0.169, 0., -0.036), 0.01, 0.011, GOLD);
                }
                if boss {
                    super::regalia::head(m, p);
                }
            },
        );
    });
}
fn animal(m: &mut Mesh, p: &Pose) {
    let kind = p.kind;
    let canine = matches!(kind, Wolf | Hound);
    let (hip, w, len, leg, neck, head, coat, lower) = match kind {
        Stag => (0.94, 0.28, 0.62, 0.074, v(0., 1.52, -0.61), 0.223, 0x0c715344, 0x0c302721),
        Bear => (0.97, 0.592, 0.968, 0.181, v(0., 1.17, -0.95), 0.327, 0x06d1cebb, 0x06988f83),
        Hare => (0.194, 0.126, 0.201, 0.039, v(0., 0.332, -0.155), 0.11, SNOW, FROST),
        Hound => (0.56, 0.212, 0.481, 0.066, v(0., 0.76, -0.52), 0.196, 0x0c3c2728, SINEW),
        _ => (0.56, 0.214, 0.487, 0.064, v(0., 0.76, -0.52), 0.193, 0x06595551, 0x062e2e2e),
    };
    let (coat, lower) = if p.spectral { (0x071b202b, 0x0749424e) } else { (coat, lower) };
    let (coat, lower) = match p.quarry {
        Some(0) => (0x06261a20, 0x0c823429),
        Some(1) => (0x06171828, 0x06b9e6ee),
        Some(2) => (0x061b161a, 0x06973416),
        Some(3) => (0x06d4d4cb, 0x06656166),
        _ => (coat, lower),
    };
    let bob = p.pace * 0.049 * (p.step * 2.).cos();
    let base = Y * (hip + bob);
    let neck = neck + Y * (bob + (p.time * 3.1).sin() * 0.028);
    let neck = if p.quarry.is_some() { neck - Y * kind.dip(p.cast) } else { neck };
    m.orb(base, v(w, w * 1.16, len * 1.18), 9, coat);
    m.orb(base - Z * len * 0.47, v(w * 1.08, w * 1.21, w * 1.31), 7, coat);
    m.tube(base - Z * len * 0.51, neck, w * 0.89, head * 0.69, 8, coat);
    m.orb(neck, v(head * 0.82, head, head * 1.31), 8, coat);
    let muzzle = neck - v(0., head * 0.28, head * 1.13);
    m.orb(muzzle, v(0.615, 0.5, 0.9) * head, 7, if canine { BONE } else { coat });
    m.orb(muzzle - Z * head * 0.79, v(0.35, 0.21, 0.163) * head, 6, BLACK);
    let tail = base + Z * len * 0.97;
    if canine {
        m.tube(tail, tail + v(p.step.sin() * 0.148, -0.27, 0.524), 0.123, 0., 6, lower);
    } else {
        m.orb(tail, v(0.081, 0.112, 0.097), 6, FROST);
    }
    for side in [-1., 1.] {
        let ear = neck + v(0.47 * side, 0.71, 0.18) * head;
        if kind == Bear {
            m.orb(ear, Vec3::splat(0.11), 6, coat);
        } else {
            let q = ear + v(0.51 * side, if kind == Hare { 1.85 } else { 0.89 }, 0.47) * head;
            m.tube(ear, q, head * 0.34, head * 0.068, 5, coat);
        }
        let eye = neck + v(0.538 * side, 0.26, -0.826) * head;
        m.orb(eye, Vec3::splat(head * 0.144), 6, if kind == Hound { EVIL } else { VOID });
        for z in [-1., 1.] {
            let j = p.step + if side * z > 0. { PI } else { 0. };
            let stride = hip * p.pace;
            let foot = v(
                side * w * 0.75,
                leg + j.sin().max(0.) * stride * 0.24,
                z * len * 0.59 + j.cos() * stride * 0.41,
            );
            let top = base + v(side * w * 0.57, 0., z * len * 0.59);
            let knee = (foot + top) * 0.5 + Z * z * hip * 0.13;
            m.tube(top, knee, leg * 1.72, leg, 6, coat);
            m.tube(knee, foot, leg, leg * 0.73, 6, lower);
            m.orb(foot - Z * leg * 0.44, v(1., 1., 1.42) * leg, 6, lower);
        }
    }
    if let Some(r) = p.quarry {
        super::quarry::regalia(m, r, base, neck, head, p.time, p.far);
    }
    if kind == Stag && p.quarry.is_none() {
        horns(m, neck + Y * head * 0.76, 0.88, if p.spectral { IRON } else { BONE }, p.far);
        if p.spectral {
            let center = neck + v(0., 0.047, -0.16);
            m.orb(center, v(0.192, 0.181, 0.186), 8, BONE);
            m.tube(center, muzzle - Z * 0.156, 0.143, 0.094, 6, BONE);
            m.hoop(base - Z * 0.31, Z, 0.402, 0.058, 10, BRASS);
            for s in [-1., 1.] {
                let socket = center + v(0.107 * s, 0., -0.129);
                m.orb(socket, v(0.082, 0.069, 0.047), 8, BLACK);
                m.orb(socket - Z * 0.042, v(0.043, 0.024, 0.031), 6, EVIL);
                for i in 0..4 {
                    let z = i as f32 * 0.142 - 0.32;
                    m.tube(base + v(0.08 * s, 0.32, z), base + v(0.33 * s, 0.07, z), 0.047, 0.03, 5, BONE);
                    m.tube(base + v(0.33 * s, 0.07, z), base + v(0.21 * s, -0.332, z), 0.036, 0.017, 5, BONE);
                }
                m.beam(
                    base + v(0.311 * s, 0.039, -0.376),
                    base + v(0.287 * s, 0.03, 0.49),
                    0.088,
                    0.098,
                    LEATHER,
                );
            }
        }
    }
    if kind == Hound {
        for j in 0..6 {
            let q = base + v(0., 0.17, (j as f32 - 3.) * 0.132);
            m.tube(q, q + v(0., 0.206, 0.081), 0.066, 0., 5, BONE);
        }
    }
}
