//! Camera-space weapon models and their action cycles. All sights share the
//! same point of aim, independent of gun bob, aspect ratio or world FOV.
use super::{mesh::*, models::rune};
use crate::game::*;
use Style::*;
use glam::{Mat4, Quat, Vec3, vec3 as v};
use std::f32::consts::{FRAC_PI_2, PI, TAU};
const O: Vec3 = Vec3::ZERO;
const X: Vec3 = Vec3::X;
const Y: Vec3 = Vec3::Y;
const Z: Vec3 = Vec3::Z;
const GLOVE: Paint = 0x0c302626;
const BLUE: Paint = 0x0333414b;
const SLATE: Paint = 0x03202630;
const WALNUT: Paint = 0x02683b25;

pub(super) struct Held<'a> {
    aim: f32,
    kick: f32,
    load: f32,
    run: &'a Run,
}

fn along(m: &mut Mesh, p: Vec3, length: f32, width: f32, color: Paint) {
    m.tube(p + Z * length * 0.5, p - Z * length * 0.5, width, width, 12, color);
}
fn grip(m: &mut Mesh, run: &Run, p: Vec3, right: bool, bent: f32) {
    let s = if right { 1. } else { -1. };
    let wrist = p + v(0.043 * s, -0.044, 0.071);
    let elbow = if right { wrist + v(0.167, -0.231, 0.156) } else { v(-0.37, -0.298, 0.182) };
    let suit = run.armour.worn;
    let (cloth, metal, trim) = super::outfitter::colours(suit);
    m.tube(elbow, wrist, 0.117, 0.061, 9, cloth);
    for j in 0..5 {
        let t = j as f32 * 0.116 + 0.286;
        let r = 0.117 - 0.042 * t;
        let shell = match suit {
            Armour::Watch if j == 4 => 0x06473030,
            Armour::Watch => GLOVE,
            Armour::Veil if j % 2 == 0 => cloth,
            Armour::Gunner => LEATHER,
            Armour::Warden if j != 4 => cloth,
            _ => metal,
        };
        let start = elbow.lerp(wrist, t);
        m.tube(start, elbow.lerp(wrist, t + 0.081), r * 1.021, r, 9, shell);
        if matches!(suit, Armour::Bastion | Armour::Courier) {
            m.tube(elbow.lerp(wrist, t - 0.004), elbow.lerp(wrist, t + 0.016), r * 1.034, r * 1.03, 9, trim);
        }
    }
    // Detailing on the bracer stays aligned to the moving forearm, even
    // when the support hand lets go to change magazines.
    let axis = (wrist - elbow).normalize();
    let side = axis.cross(Y).normalize_or_zero();
    let top = side.cross(axis);
    let bracer = elbow.lerp(wrist, 0.609) + top * 0.092;
    match suit {
        Armour::Bastion => {
            for j in 0..3 {
                let q = bracer - axis * (j as f32 * 0.058) + top * (0.009 * j as f32);
                m.tube(q, q + top * 0.058 - axis * 0.027, 0.022, 0.002, 6, STEEL);
                m.orb(q, Vec3::splat(0.024), 7, trim);
            }
        }
        Armour::Gunner => {
            for j in -2..=2 {
                let q = bracer + side * (0.025 * j as f32) - top * (0.003 * (j * j) as f32);
                m.tube(q - axis * 0.044, q + axis * 0.034, 0.012, 0.011, 7, BRASS);
                m.tube(q + axis * 0.034, q + axis * 0.058, 0.009, 0.002, 7, STEEL);
            }
        }
        Armour::Warden => {
            m.beam(bracer - axis * 0.051, bracer + axis * 0.042, 0.022, 0.024, trim);
            m.beam(bracer - side * 0.042, bracer + side * 0.042, 0.023, 0.024, trim);
        }
        _ => (),
    }
    m.tube(elbow.lerp(wrist, 0.81), elbow.lerp(wrist, 0.91), 0.082, 0.081, 10, trim);
    m.tube(elbow.lerp(wrist, 0.85), elbow.lerp(wrist, 0.88), 0.084, 0.084, 10, IRON);
    if !right {
        // Face the badge towards the wearer. Keep it clear of any
        // extra plates and cartridge loops on the body armour.
        let n = (top + 0.46 * side).normalize_or_zero();
        let orientation = glam::Mat3::from_cols(axis.cross(n), axis, n);
        let at = elbow.lerp(wrist, 0.861) + n * 0.079;
        m.at(at, Quat::from_mat3(&orientation), |m| badge(m, run));
    }
    m.orb(wrist, v(0.061, 0.056, 0.072), 9, GLOVE);
    m.at(p, Quat::from_rotation_x(bent), |m| {
        m.orb(X * s * 0.022, v(0.065, 0.081, 0.063), 9, GLOVE);
        for j in 0..4 {
            let joint = v(s * 0.039, 0.043 - j as f32 * 0.029, -0.039);
            let tip = joint + v(-s * 0.068, -0.001, -0.025);
            m.tube(joint, tip, 0.019, 0.016, 7, 0x0c44352e);
            m.orb(joint, Vec3::splat(0.019), 7, 0x0c44352e);
            m.tube(joint + Z * 0.039, joint, 0.024, 0.018, 7, GLOVE);
        }
        let thumb = v(-s * 0.046, 0.054, 0.029);
        m.tube(v(-s * 0.018, -0.023, 0.049), thumb, 0.031, 0.024, 8, 0x0c433029);
        m.orb(thumb, Vec3::splat(0.026), 8, GLOVE);
    });
}
fn badge(m: &mut Mesh, r: &Run) {
    let ink = if r.power.active > 0. { SOUL } else { GOLD };
    m.tube(-Z * 0.008, Z * 0.009, 0.055, 0.048, 12, SLATE);
    m.tube(Z * 0.008, Z * 0.011, 0.045, 0.044, 12, BLACK);
    m.hoop(Z * 0.011, Z, 0.043, 0.004, 12, BRASS);
    let center = Z * 0.014 + Y * 0.004;
    for s in [-1., 1.] {
        match r.class() {
            Class::Soldier => {
                let a = center + v(0.021 * s, 0.014, 0.);
                let b = center + v(0.017 * s, -0.009, 0.);
                m.beam(center + Y * 0.022, a, 0.004, 0.005, ink);
                m.beam(a, b, 0.004, 0.005, ink);
                m.beam(b, center - Y * 0.023, 0.004, 0.005, ink);
            }
            Class::Marksman => {
                let edge = center + X * (s * 0.028);
                for d in [-1., 1.] {
                    m.beam(edge, center + Y * d * 0.016, 0.004, 0.005, ink);
                }
            }
            Class::Engineer => {
                let a = center + v(s * 0.014, s * 0.026, 0.);
                let b = center + v(-s * 0.012, -s * 0.002, 0.);
                m.beam(a, b, 0.006, 0.005, ink);
                m.beam(b, center, 0.006, 0.005, ink);
            }
        }
    }
    match r.class() {
        Class::Soldier => m.beam(center + Y * 0.015, center - Y * 0.012, 0.006, 0.003, ink),
        Class::Marksman => m.orb(center, Vec3::splat(0.008), 6, ink),
        Class::Engineer => (),
    }
    for (i, level) in MILESTONES.into_iter().enumerate() {
        let a = (i as f32 - 1.5) * 0.43;
        let q = Z * 0.014 + v(a.sin(), -a.cos(), 0.) * 0.035;
        m.orb(q, Vec3::splat(0.0052), 6, if r.level() >= level { WINDOW } else { IRON });
    }
}
fn pistol(m: &mut Mesh, gun: Weapon, kick: f32, load: f32, held: Option<&Run>) {
    let wheel = gun.style == Revolver;
    let rivet = gun.sidearm == Some(Class::Engineer);
    let vesper = gun.sidearm == Some(Class::Marksman);
    let plate = if wheel || vesper {
        STEEL
    } else if rivet {
        BRASS
    } else {
        IRON
    };
    m.at(Z * 0.069, Quat::from_rotation_x(-0.3), |m| {
        m.rect(-Y * 0.093, 0.058, 0.176, 0.081, WALNUT);
        m.rect(-Y * 0.171, 0.061, 0.039, 0.091, SLATE);
        m.rect(-Y * 0.195 - Y * load * 0.132, 0.066, 0.027, 0.077, BRASS);
    });
    m.rect(-Y * 0.023, 0.068, 0.066, 0.189, BLUE);
    m.hoop(O - Y * 0.071, X, 0.042, 0.009, 10, BRASS);
    if wheel {
        along(m, v(0., 0.019, -0.053), 0.124, 0.061, IRON);
        for j in 0..6 {
            let a = j as f32 * TAU / 6. + kick;
            let p = v(a.cos(), a.sin(), 0.) * 0.049 + v(0., 0.019, -0.047);
            along(m, p, 0.109, 0.016, BRASS);
        }
        along(m, v(0., 0.058, -0.204), 0.244, 0.037, plate);
        m.rect(v(0., 0., -0.192), 0.043, 0.064, 0.225, BLUE);
    } else {
        along(m, v(0., 0.034, -0.247), 0.226, 0.036, BLACK);
        for j in 0..4 {
            along(m, v(0., 0.034, -0.183 - j as f32 * 0.053), 0.012, 0.039, if rivet { BRASS } else { IRON });
        }
    }
    if vesper && gun.kit != Kit::Lens {
        m.rect(v(0., 0.092, -0.02), 0.046, 0.036, 0.138, BLUE);
        m.at(v(0., 0.045, -0.009), Quat::IDENTITY, |m| {
            m.with(Mat4::from_scale(Vec3::splat(0.61)), |m| optic(m, true, STEEL, 0.));
        });
    }
    if rivet {
        // Clamped brass heat shield, with a spring and a pair of sight lamps.
        m.rect(v(0., -0.034, -0.113), 0.071, 0.071, 0.145, SLATE);
        for side in [-1., 1.] {
            let rail = v(0.046 * side, -0.009, -0.087);
            along(m, rail, 0.221, 0.018, BLACK);
            for n in 0..7 {
                along(m, rail + Z * (n as f32 * 0.02 - 0.052), 0.009, 0.022, BRASS);
            }
            along(m, rail + Z * 0.109, 0.006, 0.013, SOUL);
        }
    }
    m.at(v(0., 0.036, kick * 0.052), Quat::IDENTITY, |m| {
        m.rect(O, 0.075, 0.073, 0.263, plate);
        m.rect(Y * 0.043, 0.051, 0.015, 0.25, SLATE);
        for j in 0..6 {
            m.rect(v(0., 0., 0.019 + j as f32 * 0.017), 0.079, 0.062, 0.006, BLACK);
        }
        for s in [-1., 1.] {
            m.rect(v(0.022 * s, 0.068, 0.091), 0.018, 0.042, 0.029, SLATE);
            m.rect(v(0.022 * s, 0.076, 0.107), 0.009, 0.008, 0.006, SOUL);
        }
        rune(m, Z * 0.134, 0.028, GOLD);
    });
    m.rect(v(0., 0.107, if wheel { -0.29 } else { -0.113 }), 0.013, 0.037, 0.016, BLACK);
    m.orb(v(0., 0.12, if wheel { -0.28 } else { -0.101 }), Vec3::splat(0.005), 6, EVIL);
    let Some(run) = held else { return };
    grip(m, run, v(0., -0.114, 0.092), true, 0.);
    grip(m, run, v(-0.068, -0.107, 0.054 + load * 0.094), false, 0.91);
}
fn optic(m: &mut Mesh, scope: bool, accent: Paint, z: f32) {
    if scope {
        along(m, v(0., 0.13, z), 0.313, 0.043, SLATE);
        for side in [-1., 1.] {
            let p = v(0., 0.13, z + side * 0.178);
            along(m, p, 0.096, 0.059, IRON);
            along(m, p + Z * side * 0.039, 0.014, 0.061, accent);
            m.rect(v(0., 0.079, z + side * 0.084), 0.046, 0.071, 0.039, BLACK);
            m.cyl(v(0., 0.169, z), 0.03, 0.024, 10, BRASS);
        }
        along(m, v(0., 0.13, z + 0.227), 0.004, 0.05, 0x030c1a1e);
        return;
    }
    let p = v(0., 0.126, z);
    m.rect(p - Y * 0.049, 0.094, 0.049, 0.089, BLACK);
    for side in [-1., 1.] {
        m.hoop(p + Z * 0.023 * side, Z, 0.053, 0.011, 16, SLATE);
        m.rect(p + X * 0.051 * side, 0.012, 0.036, 0.049, IRON);
        m.rect(p + Y * 0.051 * side, 0.026, 0.009, 0.047, IRON);
        m.orb(p + v(side * 0.037, -0.038, 0.039), Vec3::splat(0.005), 6, accent);
    }
    m.rect(p - Y * 0.051 + X * 0.057, 0.017, 0.018, 0.087, accent);
    m.orb(p - Z * 0.026, Vec3::splat(0.0021), 7, EVIL);
}
fn magazine(m: &mut Mesh, style: Style, load: f32) {
    m.at(v(0., -0.076 - load * 0.31, -0.066 + 0.113 * load), Quat::from_rotation_x(0.153 + load * 0.31), |m| {
        if matches!(style, Auto | Fire) {
            m.tube(-X * 0.096 - Y * 0.068, X * 0.096 - Y * 0.068, 0.116, 0.116, 16, BLACK);
            m.hoop(-X * 0.098 - Y * 0.068, X, 0.072, 0.009, 12, BRASS);
        } else if style == Heavy {
            m.rect(v(-0.074, -0.061, 0.), 0.234, 0.198, 0.156, GREEN);
            for k in 0..7 {
                along(m, v(-0.08 - k as f32 * 0.023, 0.117 - 0.0021 * (k * k) as f32, 0.), 0.097, 0.012, GOLD);
            }
        } else {
            m.rect(-Y * 0.103, 0.074, 0.216, 0.123, BLUE);
            for i in 0..4 {
                m.rect(v(0., -0.102, i as f32 * 0.029 - 0.042), 0.079, 0.186, 0.013, BLACK);
            }
            m.rect(-Y * 0.218, 0.087, 0.019, 0.127, BRASS);
        }
    });
}
fn rifle(m: &mut Mesh, gun: Weapon, kick: f32, load: f32, rank: u8, held: Option<&Run>) {
    let style = gun.style;
    let scatter = matches!(style, Scatter | Fire | Auto);
    let coil = matches!(style, Arc | Frost | Fire);
    let compact = style == Smg;
    let long = style == Long;
    let launcher = style == Launcher;
    let bow = style == Crossbow;
    let length = if long {
        0.741
    } else if compact {
        0.396
    } else {
        0.556
    };
    let accent = match style {
        Arc => ARCANE,
        Frost => SOUL,
        Fire => EVIL,
        Crossbow => BONE,
        _ => GOLD,
    };
    let metal = if long || style == Frost {
        STEEL
    } else if matches!(style, Heavy | Launcher) {
        0x0337423d
    } else {
        BLUE
    };
    let wood = if coil {
        BLACK
    } else if scatter {
        WALNUT
    } else {
        0x02462b20
    };
    let details = if rank > 1 { GOLD } else { BRASS };
    if launcher {
        along(m, O, 0.95, 0.109, metal);
        for z in [0.32, 0.27, -0.15, -0.37] {
            along(m, Z * z, 0.035, 0.119, IRON);
        }
        along(m, v(0., 0., -0.557), 0.19, 0.127, BLACK);
        along(m, v(0., 0., -0.621), 0.026, 0.129, BRASS);
        m.rect(v(0., 0.144, -0.19), 0.022, 0.078, 0.019, BRASS);
    } else {
        // Lock, dust cover, raised edges and engraved recoil plate.
        m.rect(O, 0.133, 0.119, 0.391, metal);
        m.rect(Y * 0.051, 0.111, 0.032, 0.384, IRON);
        m.rect(v(0., -0.057, 0.036), 0.122, 0.044, 0.392, BLACK);
        m.rect(v(0., -0.024, 0.238), 0.126, 0.119, 0.112, wood);
        m.rect(v(0., -0.081, 0.281), 0.143, 0.158, 0.055, LEATHER);
        for z in [0.186, -0.166] {
            m.rect(Z * z, 0.144, 0.14, 0.018, details);
            m.rect(Z * (z - 0.013), 0.145, 0.14, 0.009, SLATE);
        }
        for i in 0..14 {
            m.rect(v(0., 0.072, 0.16 - i as f32 * 0.024), 0.078, 0.015, 0.012, SLATE);
        }
        for s in [-1., 1.] {
            m.rect(v(0.067 * s, 0.017, -0.033), 0.009, 0.048, 0.187, SLATE);
            m.rect(v(0.073 * s, 0.017, -0.028 + kick * 0.068), 0.011, 0.031, 0.121, STEEL);
            m.rect(v(0.069 * s, -0.021, 0.115), 0.01, 0.072, 0.114, BLACK);
            m.at(v(s * 0.076, -0.021, 0.115), Quat::from_rotation_y(s * FRAC_PI_2), |m| {
                rune(m, O, 0.034, details)
            });
            for i in 0..6 {
                m.tube(
                    v(s * 0.06, -0.047, 0.146 - i as f32 * 0.051),
                    v(s * 0.072, -0.047, 0.146 - i as f32 * 0.051),
                    0.007,
                    0.007,
                    7,
                    details,
                );
            }
        }
        m.tube(
            v(-0.067, 0.016, 0.017 + kick * 0.059),
            v(-0.123, 0.019, 0.017 + kick * 0.059),
            0.012,
            0.017,
            8,
            BRASS,
        );
        along(m, v(0., 0.013, -length * 0.55), length, if scatter { 0.043 } else { 0.031 }, SLATE);
        along(m, v(0., 0.013, -length - 0.024), 0.12, 0.049, IRON);
        for i in 0..4 {
            along(
                m,
                v(0., 0.013, -length + 0.019 - i as f32 * 0.026),
                0.015,
                0.053,
                if i == 3 { details } else { BLACK },
            );
        }
        let stock = if compact { 0.111 } else { 0.262 };
        let pump = if style == Scatter { kick * 0.073 } else { 0. };
        m.rect(v(0., -0.022, -0.179 - stock * 0.5 + pump), 0.123, 0.119, stock, wood);
        for i in 0..8 {
            let z = -0.183 - stock * i as f32 / 8. + pump;
            m.rect(v(0., -0.027, z), 0.13, 0.116, 0.013, if i % 3 == 0 { details } else { IRON });
            if coil {
                m.rect(v(0., 0.021, z), 0.135, 0.036, 0.008, accent);
            }
        }
        if scatter {
            along(m, v(0., -0.057, -0.365), 0.392, 0.034, IRON);
            for k in 0..4 {
                let p = v(-0.083, 0.025, 0.16 - k as f32 * 0.039);
                m.cyl(p - Y * 0.099, 0.107, 0.018, 7, WINE);
                m.cyl(p, 0.021, 0.019, 7, GOLD);
            }
        }
        if bow {
            for s in [-1., 1.] {
                let edge = v(s * 0.398, -0.018, -0.338);
                m.beam(v(0., -0.018, -0.454), edge, 0.039, 0.056, LEATHER);
                m.beam(edge, v(0., 0.035, 0.079), 0.005, 0.005, BONE);
                m.tube(edge, edge - Y * 0.052, 0.049, 0.049, 9, GOLD);
            }
            along(m, v(0., 0.066, -0.211), 0.638, 0.008, BRASS);
        }
        if matches!(style, Rifle | Smg | Long | Frost | Arc | Heavy | Crossbow) || gun.kit == Kit::Lens {
            optic(m, long || bow || gun.kit == Kit::Lens, accent, 0.026);
        } else {
            m.rect(v(0., 0.081, -length + 0.073), 0.014, 0.071, 0.022, SLATE);
            m.orb(v(0., 0.118, -length + 0.073), Vec3::splat(0.006), 7, accent);
        }
        if style != Scatter {
            magazine(m, style, load);
        }
        // Brass banding on the stock, with a higher rank marked by extra studs.
        for j in 0..rank {
            m.rect(v(0., -0.025, 0.218 + j as f32 * 0.019), 0.131, 0.121, 0.008, details);
        }
        if rank == 3 {
            m.rect(v(0., 0.044, 0.), 0.139, 0.006, 0.377, GOLD);
        }
    }
    m.at(v(0., -0.118, 0.124), Quat::from_rotation_x(-0.34), |m| {
        m.rect(O, 0.071, 0.155, 0.082, GLOVE);
        m.rect(-Y * 0.085, 0.081, 0.026, 0.089, details);
    });
    let Some(run) = held else { return };
    grip(m, run, v(0., -0.139, 0.131), true, 0.12);
    let p = v(-0.052, -0.089, if compact { -0.213 } else { -0.315 });
    grip(m, run, p.lerp(v(-0.067, -0.36, -0.053), load), false, 1.19);
}
fn bow(m: &mut Mesh, aim: f32, load: f32, held: Option<&Run>) {
    m.rect(O, 0.043, 0.34, 0.054, LEATHER);
    for s in [-1., 1.] {
        let mid = v(0., s * 0.54, 0.123);
        let end = v(0., s * 0.834, 0.39 + aim * 0.13);
        m.tube(Y * s * 0.14, mid, 0.035, 0.028, 7, OAK);
        m.tube(mid, end, 0.026, 0.012, 7, TIMBER);
        m.tube(end, end + Y * s * 0.09 - Z * 0.03, 0.015, 0.011, 5, BRASS);
        let nock = Z * (0.67 + aim * 0.125) - Y * 0.02 + X * 0.036;
        m.tube(end, nock, 0.0028, 0.0028, 4, BONE);
        m.cyl(Y * s * 0.159, 0.031, 0.044, 8, BRASS);
    }
    if load < 0.56 {
        m.tube(v(0.036, -0.02, 0.82), v(0.036, -0.02, -0.37), 0.0087, 0.0071, 7, OAK);
        m.tube(v(0.036, -0.02, -0.33), v(0.036, -0.02, -0.445), 0.023, 0., 5, STEEL);
    }
    if let Some(run) = held {
        grip(m, run, v(-0.027, -0.114, 0.), false, 0.);
    }
}
fn knife(m: &mut Mesh, run: &Run, t: f32) {
    let u = t.sin();
    let p = v(0.41 - u * 0.38, -0.31 + u * 0.19, -0.46 - u * 0.143);
    m.at(p, Quat::from_rotation_z(-0.58 + u) * Quat::from_rotation_x(-0.74 - u * 0.73), |m| {
        m.cyl(-Y * 0.132, 0.25, 0.034, 8, LEATHER);
        m.rect(Y * 0.112, 0.091, 0.024, 0.15, BRASS);
        m.rect(Y * 0.246, 0.024, 0.26, 0.074, IRON);
        m.tri_n(Y * 0.117 - Z * 0.039, Y * 0.53 + Z * 0.027, Y * 0.132 + Z * 0.041, X, STEEL);
        grip(m, run, O, true, 0.);
    });
}
fn bike(m: &mut Mesh, g: &Game) {
    let Some(id) = g.run.driving() else { return };
    let paint = super::support::enamel(id);
    let bike = g.run.fleet[id];
    let lean = (g.hands.sway.x * 3.).clamp(-0.17, 0.17);
    m.at(v(0., -0.54, -0.909), Quat::from_rotation_z(lean), |m| {
        m.rect(v(0., -0.062, -0.33), 0.95, 0.279, 0.92, paint);
        m.rect(v(0., 0.064, -0.23), 0.63, 0.096, 0.52, IRON);
        for s in [-1., 1.] {
            m.rect(v(s * 0.352, 0.074, -0.343), 0.171, 0.106, 0.626, paint);
            for i in 0..5 {
                let z = i as f32 * 0.099 - 0.552;
                m.rect(v(s * 0.352, 0.129, z), 0.128, 0.014, 0.061, BLACK);
            }
            let lamp = if g.motion.sprint { WINDOW } else { SOUL };
            m.rect(v(s * 0.207, 0.148, 0.098), 0.082, 0.038, 0.056, lamp);
            if bike.tier != Tier::Rook {
                m.rect(v(s * 0.353, 0.156, -0.386), 0.196, 0.036, 0.711, STEEL);
                m.rect(v(s * 0.353, 0.18, -0.226), 0.079, 0.023, 0.381, BRASS);
            }
            if bike.tier.gun().is_some() && (s > 0. || bike.tier == Tier::Reaver) {
                let flash = g.hands.flash > 0. && bike.muzzle() == s;
                let base = v(0.534 * s, 0.309, -0.369 + if flash { 0.051 } else { 0. });
                m.beam(v(0.381 * s, 0.029, -0.28), base, 0.093, 0.149, IRON);
                m.at(base, Quat::from_rotation_y(0.066 * s), |m| {
                    super::support::mounted_gun(m, s, bike.heat, flash)
                });
            }
            let p = v(s * 0.476, 0.214, 0.176);
            m.tube(v(0., 0.032, 0.12), p, 0.036, 0.026, 8, STEEL);
            m.tube(p - X * s * 0.093, p + X * s * 0.122, 0.042, 0.042, 8, GLOVE);
            m.rect(v(s * 0.22, 0.091, -0.295), 0.018, 0.062, 0.61, GOLD);
            grip(m, &g.run, p + Y * 0.012, s > 0., 1.16);
        }
        m.at(v(0., 0.172, 0.21), Quat::from_rotation_x(-0.58), |m| {
            along(m, O, 0.081, 0.131, SLATE);
            m.hoop(Z * 0.047, Z, 0.122, 0.012, 22, BRASS);
            for i in 0..16 {
                let d = Quat::from_rotation_z(i as f32 * 0.282 - 2.1) * Y;
                m.beam(d * 0.087 + Z * 0.058, d * 0.109 + Z * 0.058, 0.006, 0.005, WINDOW);
            }
            m.beam(
                Z * 0.071,
                Z * 0.071 + Quat::from_rotation_z(2.13 - g.speed() * 0.072) * Y * 0.098,
                0.007,
                0.006,
                EVIL,
            );
        });
    });
}
/// Leather-wrapped trapeze and taut stays lead to the sail above the camera.
fn glider(m: &mut Mesh, g: &Game) {
    let t = g.run.seconds;
    let lean = (g.hands.sway.x * 3.4).clamp(-0.19, 0.19);
    let rig = Quat::from_rotation_z(lean) * Quat::from_rotation_x(0.036 * (2.5 * t).sin());
    m.at(v(0., -0.31 + 0.012 * (t * 3.).sin(), -0.692), rig, |m| {
        m.tube(-X * 0.56, X * 0.56, 0.026, 0.026, 12, IRON);
        m.tube(-X * 0.189, X * 0.189, 0.036, 0.036, 9, LEATHER);
        for side in [-1., 1.] {
            let hand = X * side * 0.377;
            let hinge = X * side * 0.549;
            let top = v(side * 0.866, 1.29, -0.31);
            m.tube(hinge, top, 0.022, 0.017, 9, STEEL);
            m.tube(hinge, top + v(side * 0.72, 0.29, -0.49), 0.006, 0.006, 6, LEATHER);
            m.tube(hinge, top + v(side * 0.33, 0., 0.22), 0.005, 0.005, 6, LEATHER);
            m.orb(hinge, Vec3::splat(0.047), 8, BRASS);
            along(m, hinge + Z * 0.051, 0.039, 0.024, SLATE);
            for j in 0..6 {
                let p = hand + X * (j as f32 - 3.) * 0.041;
                m.tube(p, p + X * 0.038, 0.034, 0.034, 10, if j == 0 || j == 5 { BRASS } else { GLOVE });
            }
            m.tube(hinge.lerp(top, 0.071), hinge.lerp(top, 0.161), 0.026, 0.026, 8, WINE);
            m.tube(hinge.lerp(top, 0.156), hinge.lerp(top, 0.166), 0.027, 0.027, 8, GOLD);
            grip(m, &g.run, hand + v(0., 0.018, 0.028), side > 0., 1.55);
        }
        m.hoop(Z * 0.027, Z, 0.058, 0.008, 14, BRASS);
        along(m, Z * 0.037, 0.025, 0.051, SLATE);
        rune(m, Z * 0.053, 0.03, GOLD);
    });
}

fn beacon_pose(g: &Game) -> Mat4 {
    let sway = v(g.hands.sway.x, g.hands.sway.y + (g.run.seconds * 2.).sin() * 0.004, 0.);
    let rot = Quat::from_rotation_y(0.215) * Quat::from_rotation_x(0.065) * Quat::from_rotation_z(-0.108);
    Mat4::from_rotation_translation(rot, v(0.273, -0.215, -0.644) + sway)
}
const EMITTER: Vec3 = v(0., 0.081, -0.241);
pub(super) fn emitter(g: &Game) -> Vec3 {
    beacon_pose(g).transform_point3(EMITTER)
}
fn designator(m: &mut Mesh, run: &Run, ready: bool) {
    let light = if ready { SOUL } else { EVIL };
    m.rect(v(0., -0.087, 0.02), 0.064, 0.211, 0.113, WALNUT);
    grip(m, run, v(0., -0.127, 0.034), true, -0.032);
    m.rect(O, 0.154, 0.125, 0.319, SLATE);
    for sign in [-1., 1.] {
        m.rect(v(0.079 * sign, 0., -0.014), 0.012, 0.101, 0.248, BLUE);
        for i in 0..6 {
            m.rect(v(0.085 * sign, 0., -0.111 + 0.034 * i as f32), 0.009, 0.059, 0.013, BLACK);
        }
        m.rect(v(0., sign * 0.047, -0.029), 0.177, 0.008, 0.281, BRASS);
    }
    for z in [-0.124, 0.088, 0.142] {
        m.rect(Z * z, 0.17, 0.144, 0.017, IRON);
    }
    let tube = Y * EMITTER.y;
    along(m, tube - Z * 0.081, 0.273, 0.052, BLUE);
    for i in 0..5 {
        along(m, tube - Z * (0.068 + 0.032 * i as f32), 0.011, 0.057, BRASS);
    }
    along(m, tube - Z * 0.216, 0.041, 0.044, BLACK);
    along(m, EMITTER, 0.01, 0.036, light);
    along(m, tube + Z * 0.042, 0.039, 0.053, BRASS);
    along(m, tube + Z * 0.065, 0.014, 0.043, IRON);
    along(m, tube + Z * 0.074, 0.008, 0.019, light);
    let face = Z * 0.166;
    m.rect(face, 0.149, 0.115, 0.019, BRASS);
    m.rect(face + Z * 0.011, 0.135, 0.101, 0.01, BLACK);
    rune(m, face + v(-0.021, 0., 0.019), 0.039, light);
    for i in 0..3 {
        m.rect(face + v(0.039, (i as f32 - 1.) * 0.023, 0.018), 0.026, 0.009, 0.004, light);
    }
    for i in [-1., 1.] {
        for j in [-1., 1.] {
            along(m, face + v(i * 0.066, j * 0.048, 0.015), 0.009, 0.0054, STEEL);
        }
    }
    m.cyl(v(0.066, 0.054, 0.09), 0.037, 0.023, 9, BRASS);
    m.cyl(v(0.066, 0.091, 0.09), 0.016, 0.016, 9, RED);
}

pub fn draw(m: &mut Mesh, g: &Game) {
    if g.motion.mounted {
        bike(m, g);
        return;
    }
    let h = &g.hands;
    let run = &g.run;
    if g.motion.gliding {
        glider(m, g);
        return;
    }
    if let Some(laser) = h.laser {
        m.with(beacon_pose(g), |m| designator(m, run, laser.landing.is_ok()));
        return;
    }
    if h.focus > 0.74 || g.run.gun().scoped() && h.ads > 0.83 {
        return;
    }
    if h.throw > 0. {
        toss(m, run, h.throw, h.object);
        return;
    }
    if h.heal > 0. {
        flask(m, run, h.heal);
        return;
    }
    if h.melee > 0. {
        knife(m, run, PI * h.melee / 0.48);
        return;
    }
    let gun = g.run.gun();
    let style = gun.style;
    let handgun = matches!(style, Pistol | Revolver);
    let aim = h.ads;
    let hip = 1. - aim;
    let step = g.motion.walk;
    let sway = g.motion.sway;
    let wave = g.run.seconds * 1.78;
    let kick = h.kick;
    let load = (h.reload / g.run.load_time() * PI).sin().max(0.);
    let low = h.switching / 0.27 + if g.motion.sprint { 0.49 } else { 0. } + h.focus;
    let stride_osc = v(step.sin() * 0.022, (step * 2.).cos() * 0.015, step.cos() * 0.01) * sway;
    let offset = v(h.sway.x, wave.sin() * 0.0037 + h.sway.y, 0.) + stride_osc;
    let resting = if handgun {
        v(0.201, -0.209, -0.556)
    } else if style == Bow {
        v(-0.26, -0.126, -0.746)
    } else {
        v(0.222, -0.199, -0.553)
    };
    let sight = if style == Bow {
        v(-0.056, 0.02, -0.87)
    } else if handgun {
        v(0., -0.121, -0.48)
    } else {
        v(0., if style == Launcher { -0.176 } else { -0.126 }, -0.466)
    };
    let pos = resting.lerp(sight, aim)
        + offset * hip
        + v(-load * 0.061, -low * 0.27 - load * 0.036 + kick * 0.027, kick * 0.081);
    let rot = Quat::from_rotation_y(if style == Bow { 0. } else { 0.151 * hip + load * 0.49 + low * 0.38 })
        * Quat::from_rotation_x(0.052 * hip + kick * 0.104 + load * 0.45 - low * 0.17)
        * Quat::from_rotation_z(-0.081 * hip - load * 0.71 - low * 0.43 + hip * offset.x * 0.54);
    m.with(Mat4::from_rotation_translation(rot, pos), |m| {
        assembly(m, gun, g.run.ranks[g.run.weapon()], Some(Held { aim, kick, load, run }));
        if h.flash > 0. && style != Pistol {
            let z = match style {
                Revolver => -0.36,
                Long => -0.88,
                Smg => -0.51,
                _ => -0.684,
            };
            let p = v(0., 0.018, z);
            let radius = if style == Revolver { 0.087 } else { 0.152 } * h.flash / 0.071;
            let c = match style {
                Frost => SOUL,
                Arc => ARCANE,
                _ => FIRE,
            };
            for i in 0..7 {
                let angle = i as f32 * TAU / 7. + wave * 19.;
                let dir = v(angle.cos(), angle.sin(), -1.3);
                m.tube(p, p + dir * radius, 0.049, 0., 4, c);
            }
        }
    });
}

pub fn grenade(m: &mut Mesh) {
    m.orb(O, v(0.079, 0.09, 0.079), 12, GREEN);
    for ring in -2..=2 {
        let r = 0.075 - 0.007 * (ring as f32).powi(2);
        m.cyl(Y * (0.032 * ring as f32 - 0.014), 0.027, r + 0.006, 10, if ring == 0 { RED } else { IRON });
    }
    for j in 0..8 {
        let a = TAU * j as f32 / 8.;
        let r = v(a.sin(), 0., a.cos());
        m.beam(Y * 0.079 + r * 0.042, r * 0.082, 0.007, 0.007, BLACK);
        m.beam(-Y * 0.079 + r * 0.042, r * 0.082, 0.007, 0.007, BLACK);
    }
    m.cyl(Y * 0.071, 0.044, 0.036, 9, BRASS);
    m.cyl(Y * 0.083, 0.011, 0.037, 9, EVIL);
    m.rect(Y * 0.126, 0.078, 0.034, 0.043, BLACK);
    m.beam(v(0.021, 0.142, 0.), v(-0.063, 0.12, 0.), 0.016, 0.029, STEEL);
    m.beam(v(-0.063, 0.12, 0.), v(-0.097, 0.011, 0.), 0.016, 0.029, STEEL);
    m.hoop(v(-0.04, 0.099, 0.021), Z, 0.033, 0.006, 12, GOLD);
}
pub fn bait(m: &mut Mesh) {
    let venison = 0x067c221f;
    let fat = 0x07ce9875;
    m.tube(-Y * 0.1, Y * 0.1, 0.109, 0.064, 9, venison);
    m.orb(-Y * 0.064, v(0.108, 0.067, 0.104), 9, venison);
    m.frustum(Y * 0.066, 0.046, 0.082, 0.024, 7, fat);
    m.cyl(Y * 0.061, 0.117, 0.022, 7, BONE);
    for sign in [-1., 1.] {
        m.orb(v(0.016 * sign, 0.176, 0.), Vec3::splat(0.024), 7, BONE);
    }
    for j in [-1., 0., 1.] {
        m.hoop(Y * (j * 0.034 - 0.028), Y, 0.101 - j * 0.007, 0.008, 9, LINEN);
    }
    m.beam(v(-0.077, -0.058, 0.079), v(-0.049, 0.014, 0.083), 0.015, 0.012, OAK);
}
pub fn stone(m: &mut Mesh) {
    m.orb(O, v(0.079, 0.069, 0.058), 6, GRANITE);
    m.orb(v(0.006, 0.027, 0.009), v(0.073, 0.047, 0.05), 6, 0x01888883);
    m.orb(v(0.014, 0.043, 0.021), v(0.047, 0.038, 0.031), 5, FROST);
}
fn toss(m: &mut Mesh, run: &Run, time: f32, object: Throwable) {
    use crate::math::smooth;
    let up = smooth(THROW_TIME, PIN, time);
    let swing = smooth(PIN, RELEASE - 0.037, time);
    let lower = smooth(RELEASE - 0.01, 0., time);
    let p = v(
        0.262 - 0.163 * swing + 0.2 * lower,
        -0.507 + 0.367 * up + 0.121 * swing - 0.664 * lower,
        -0.493 - 0.287 * swing + 0.321 * lower,
    );
    let turn = Quat::from_rotation_z(-0.27 + up * 0.54 - swing * 0.84) * Quat::from_rotation_x(-swing * 0.64);
    m.at(p, turn, |m| {
        grip(m, run, v(0.05, -0.042, 0.067), true, -0.04);
        if time > RELEASE {
            match object {
                Throwable::Stone => stone(m),
                Throwable::Bait => bait(m),
                Throwable::Grenade => grenade(m),
            }
        }
    });
}
fn flask(m: &mut Mesh, run: &Run, time: f32) {
    use crate::math::smooth;
    let a = smooth(0.71, 0.46, time) * smooth(0., 0.23, time);
    let lift = smooth(0.54, 0.31, time) * smooth(0.07, 0.26, time);
    let p = v(0.253 - 0.128 * lift, -0.62 + 0.497 * a + 0.07 * lift, -0.603 + 0.249 * lift);
    let turn = Quat::from_rotation_z(0.27 + lift * 0.451) * Quat::from_rotation_x(lift * 1.41);
    m.at(p, turn, |m| {
        grip(m, run, v(0.055, -0.072, 0.04), true, 0.);
        m.cyl(-Y * 0.089, 0.187, 0.086, 12, GREEN);
        m.frustum(Y * 0.097, 0.04, 0.084, 0.053, 12, BRASS);
        m.cyl(Y * 0.13, 0.052, 0.042, 10, BLACK);
        m.cyl(Y * 0.177, 0.017, 0.051, 10, BRASS);
        m.cyl(Y * 0.19, 0.006, 0.033, 10, SOUL);
        for k in [-1., 1.] {
            m.cyl(Y * (k * 0.084), 0.016, 0.091, 12, BRASS);
        }
        m.cyl(-Y * 0.067, 0.139, 0.089, 12, WINE);
        m.rect(v(0., 0., 0.093), 0.103, 0.033, 0.015, LINEN);
        m.rect(v(0., 0., 0.093), 0.033, 0.103, 0.015, BONE);
    });
}

/// The gunsmith and first-person view share all moving parts. The bench
/// omits the hands and leaves the action at rest.
pub(super) fn assembly(m: &mut Mesh, gun: Weapon, rank: u8, pose: Option<Held<'_>>) {
    let (held, aim, kick, load) = pose.map_or((None, 0., 0., 0.), |h| (Some(h.run), h.aim, h.kick, h.load));
    let style = gun.style;
    let handgun = matches!(style, Pistol | Revolver);
    let bow = style == Bow;
    let launcher = style == Launcher;
    if handgun {
        pistol(m, gun, kick, load, held);
    } else if bow {
        self::bow(m, aim, load, held);
    } else {
        rifle(m, gun, kick, load, rank, held);
    }
    // Side details usually hidden by the hands and receiver.
    if !bow {
        let p = if handgun { v(0., -0.071, 0.) } else { v(0., -0.101, 0.037) };
        if !handgun && !launcher {
            m.hoop(p, X, 0.041, 0.006, 13, BRASS);
        }
        m.beam(p + v(0., 0.042, -0.006), p + v(0., -0.013, 0.012), 0.013, 0.014, STEEL);
        if !launcher {
            for side in [-1., 1.] {
                let x = if handgun { 0.03 } else { 0.036 };
                let grip = if handgun { v(x * side, -0.115, 0.106) } else { v(x * side, -0.139, 0.131) };
                m.at(grip, Quat::from_rotation_x(-0.32), |m| {
                    m.rect(O, 0.009, 0.095, 0.053, if handgun { WINE } else { WALNUT });
                    for d in [-1., 1.] {
                        m.tube(Y * d * 0.036, X * side * 0.008 + Y * d * 0.036, 0.006, 0.006, 6, GOLD);
                    }
                });
            }
        }
    }
    match gun.kit {
        Kit::Standard => (),
        Kit::Hush => {
            let z = match style {
                Long => -0.806,
                Smg => -0.461,
                Revolver => -0.302,
                _ => -0.621,
            };
            let p = v(0., if style == Revolver { 0.058 } else { 0.013 }, z - 0.102);
            let radius = if handgun { 0.045 } else { 0.057 };
            along(m, p, 0.244, radius, BLACK);
            for i in 0..7 {
                let edge = i == 0 || i == 6;
                along(
                    m,
                    p + Z * (0.111 - i as f32 * 0.037),
                    if edge { 0.018 } else { 0.009 },
                    radius + 0.004,
                    if edge { BRASS } else { IRON },
                );
            }
            along(m, p - Z * 0.123, 0.006, 0.027, SLATE);
            along(m, p - Z * 0.126, 0.002, 0.015, 0x03050305);
        }
        Kit::Lens => {
            if bow || handgun || launcher {
                let p = if bow {
                    v(0.085, 0.013, 0.)
                } else if handgun {
                    v(0., 0.022, -0.026)
                } else {
                    v(0., 0.054, 0.)
                };
                m.at(p, Quat::IDENTITY, |m| {
                    if bow {
                        m.rect(v(-0.043, 0.073, 0.), 0.107, 0.02, 0.044, IRON);
                    }
                    let size = if handgun { 0.67 } else { 1. };
                    m.with(Mat4::from_scale(Vec3::splat(size)), |m| optic(m, true, GOLD, 0.));
                });
            } else {
                for z in [-0.16, 0.226] {
                    along(m, v(0., 0.13, z), 0.019, 0.065, GOLD);
                }
                m.tube(v(0., 0.13, 0.), v(-0.082, 0.13, 0.), 0.028, 0.024, 10, BRASS);
                along(m, v(0., 0.13, 0.254), 0.003, 0.046, 0x03356369);
            }
        }
        Kit::Shrapnel => {
            for i in 0..12 {
                let a = i as f32 * TAU / 12.;
                m.at(v(a.cos(), a.sin(), 0.) * 0.129 - Z * 0.541, Quat::from_rotation_z(a), |m| {
                    m.rect(O, 0.023, 0.048, 0.146, IRON);
                    m.rect(X * 0.011, 0.006, 0.021, 0.126, EVIL);
                });
            }
        }
        Kit::Kindling => {
            let p = match style {
                Bow => v(0.036, -0.02, -0.342),
                Crossbow => v(0., 0.066, -0.53),
                _ => v(0., 0.034, -0.273),
            };
            let r = if style == Pistol { 0.041 } else { 0.024 };
            for k in 0..7 {
                along(m, p + Z * (k as f32 * 0.017), 0.012, r, if k % 2 == 0 { GOLD } else { FIRE });
            }
            if bow || style == Crossbow {
                m.tube(p, p - Z * 0.092, 0.022, 0., 6, FIRE);
            }
        }
        Kit::Brace => {
            if bow {
                let p = v(0., -0.194, -0.292);
                along(m, p, 0.57, 0.018, IRON);
                along(m, p - Z * 0.288, 0.111, 0.054, BRASS);
                along(m, p - Z * 0.288, 0.075, 0.058, WINE);
            } else {
                let p = if handgun {
                    v(0., -0.038, -0.095)
                } else if launcher {
                    v(0., -0.119, -0.248)
                } else {
                    v(0., -0.081, -0.25)
                };
                m.at(p, Quat::from_rotation_x(0.27), |m| {
                    let size = if handgun { 0.44 } else { 1. };
                    m.with(Mat4::from_scale(Vec3::splat(size)), |m| {
                        m.rect(O, 0.09, 0.059, 0.131, IRON);
                        m.cyl(-Y * 0.103, 0.175, 0.043, 8, LEATHER);
                        for i in 0..6 {
                            m.cyl(
                                -Y * (0.05 + 0.027 * i as f32),
                                0.012,
                                0.046,
                                8,
                                if i == 5 { GOLD } else { BLACK },
                            );
                        }
                    });
                });
            }
        }
        Kit::Ratchet => {
            for s in [-1., 1.] {
                let p = if bow {
                    v(0.028 * s, 0.193, 0.)
                } else if handgun {
                    v(0.041 * s, 0.023, -0.043)
                } else {
                    v(if launcher { 0.11 } else { 0.075 } * s, 0., -0.103)
                };
                m.at(p, Quat::from_rotation_y(s * FRAC_PI_2), |m| {
                    let size = if bow || handgun { 0.61 } else { 1. };
                    m.with(
                        Mat4::from_scale(Vec3::splat(size)) * Mat4::from_rotation_z(kick * 1.3 + load * 2.2),
                        |m| {
                            along(m, O, 0.026, 0.057, SLATE);
                            m.hoop(Z * 0.015, Z, 0.046, 0.008, 12, GOLD);
                            for i in 0..6 {
                                let a = i as f32 * PI / 6.;
                                m.at(Z * 0.014, Quat::from_rotation_z(a), |m| {
                                    m.rect(O, 0.127, 0.016, 0.013, BRASS)
                                });
                            }
                            along(m, Z * 0.021, 0.015, 0.029, IRON);
                            along(m, Z * 0.031, 0.011, 0.012, SOUL);
                        },
                    );
                });
            }
        }
    }
}
