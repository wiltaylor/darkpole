//! The shutters open when the local soul bell is cut. Shop previews and
//! the counter share the same three-dimensional suits and weapon models.
use super::{Scene, figures::Pose, mesh::*, models::rune, weapon};
use crate::{game::*, math::*, world::World};
use glam::{Mat4, Quat, Vec3, vec3 as v};
use std::f32::consts::{PI, TAU};
const Y: Vec3 = Vec3::Y;
const Z: Vec3 = Vec3::Z;

pub fn shops(s: &mut Scene, w: &World, g: &Game) {
    for stall in &w.shops {
        let d = stall.pos.distance(s.cam.eye);
        if d > 220. {
            continue;
        }
        let active = g.run.free[stall.site];
        let rot = rotate_y(stall.yaw);
        s.moving.at(stall.pos, rot, |m| counter(m, active, d));
        if active && d < 80. {
            let mut smith = Pose::idle(Kind::Musketeer, stall.pos, stall.yaw + PI, s.cam.time);
            smith.ally = true;
            // Turn towards the player on the customer side of the counter.
            let offset = wrap(smith.yaw - bearing((g.run.pos - stall.pos).flat()));
            let interest = (1. - smooth(3.5, 7., d)) * (1. - smooth(1.15, 1.7, offset.abs()));
            smith.merchant_glance = Some(offset.clamp(-0.68, 0.68) * interest);
            smith.seed = stall.site + 40;
            smith.far = d > 34.;
            smith.draw(&mut s.moving);
            let fire = stall.pos + rot * v(-1.11, 1.99, 0.91);
            s.light(fire, 4.73, v(3.91, 1.71, 0.471));
            s.glow(fire, 0.38, v(1.14, 0.52, 0.17));
            s.light(stall.pos + rot * v(1.11, 1.62, 0.94), 3.6, v(0.53, 1.34, 1.6));
        }
    }
}

fn counter(m: &mut Mesh, live: bool, d: f32) {
    let trim = if live { GOLD } else { IRON };
    let banner = if live { 0x06401b24 } else { CLOTH };
    // Carved timber kiosk, peaked canvas and a pair of iron uprights.
    m.rect(v(0., 1.19, -0.65), 2.4, 2.55, 0.14, TIMBER);
    m.rect(v(0., 0.42, 0.48), 2.32, 0.9, 0.47, PLANK);
    m.rect(v(0., 0.932, 0.51), 2.53, 0.126, 0.68, OAK);
    m.rect(v(0., 0.931, 0.861), 2.55, 0.03, 0.024, trim);
    for side in [-1., 1.] {
        for z in [-0.6, 0.62] {
            let foot = v(side * 1.13, 0., z);
            m.rect(foot + Y * 1.28, 0.136, 2.75, 0.136, TIMBER);
            for y in [0.04, 1.06, 2.36] {
                m.rect(foot + Y * y, 0.174, 0.124, 0.174, trim);
            }
        }
        m.at(v(side * 0.722, 2.72, 0.), Quat::from_rotation_z(-side * 0.304), |m| {
            m.rect(Vec3::ZERO, 1.554, 0.14, 2.12, banner);
            m.rect(Y * 0.11, 1.538, 0.09, 2.1, SNOW);
            m.rect(Z * 1.061, 1.547, 0.072, 0.04, trim);
        });
        m.rect(v(side * 1.411, 2.412, 0.), 0.117, 0.23, 2.17, IRON);
        m.beam(v(side * 1.09, 1.91, 0.61), v(side * 0.64, 2.44, 0.61), 0.1, 0.096, TIMBER);
    }
    m.rect(v(0., 2.483, 0.), 2.79, 0.163, 2.03, TIMBER);
    m.rect(v(0., 2.54, 1.02), 2.39, 0.361, 0.097, banner);
    m.rect(v(0., 2.351, 1.04), 2.42, 0.041, 0.094, trim);
    m.rect(v(0., 2.955, 0.), 0.153, 0.176, 2.21, IRON);
    if !live {
        for i in -4..=4 {
            let x = i as f32 * 0.245;
            m.rect(v(x, 1.713, 0.591), 0.237, 1.52, 0.084, if i % 2 == 0 { PLANK } else { OAK });
        }
        for s in [-1., 1.] {
            m.beam(v(-1.08, 1.69 - s * 0.605, 0.7), v(1.08, 1.69 + s * 0.605, 0.7), 0.17, 0.081, BLACK);
        }
        rune(m, v(0., 1.67, 0.767), 0.275, EVIL);
        return;
    }
    if d > 65. {
        return;
    }
    // A burnished shield flanked by two long guns form the trade sign.
    for side in [-1., 1.] {
        let p = v(side * 0.695, 2.53, 1.078);
        m.at(p, Quat::from_rotation_z(0.13 * side), |m| {
            m.rect(Vec3::ZERO, 0.724, 0.05, 0.05, trim);
            m.rect(v(side * 0.28, -0.034, 0.), 0.243, 0.114, 0.055, trim);
            m.rect(v(side * 0.05, -0.079, 0.), 0.081, 0.12, 0.045, trim);
            m.rect(v(-side * 0.364, 0.019, 0.), 0.041, 0.086, 0.053, trim);
        });
    }
    for (z, size, col) in [(1.137, 0.254, trim), (1.15, 0.212, BLACK)] {
        let p = v(0., 2.616, z);
        let point = p - Y * (1.28 * size);
        m.rect(p + Y * size * 0.293, 2. * size, 1.23 * size, 0.019, col);
        m.tri_n(point, p + v(size, -0.3 * size, 0.), p + v(-size, -0.3 * size, 0.), Z, col);
    }
    rune(m, v(0., 2.612, 1.18), 0.184, SOUL);
    for x in -5..=5 {
        let p = v(x as f32 * 0.2, 0.435, 0.732);
        m.rect(p, 0.183, 0.84, 0.061, if x % 2 == 0 { TIMBER } else { PLANK });
        for dy in [-0.317, 0.31] {
            m.orb(p + v(0., dy, 0.029), Vec3::splat(0.025), 5, BRASS);
        }
    }
    m.rect(v(0., 0.534, 0.783), 0.49, 0.618, 0.048, WINE);
    rune(m, v(0., 0.527, 0.817), 0.258, GOLD);
    for (side, paint) in [(-1., WINDOW), (1., SOUL)] {
        let lamp = v(side * 1.097, 1.92, 0.872);
        m.cyl(lamp + Y * 0.098, 0.423, 0.019, 6, BRASS);
        m.cyl(lamp - Y * 0.151, 0.30, 0.091, 6, paint);
        m.frustum(lamp + Y * 0.151, 0.133, 0.163, 0.055, 6, BRASS);
        m.cyl(lamp - Y * 0.195, 0.055, 0.137, 6, BLACK);
        for x in [-1., 1.] {
            m.rect(lamp + v(x * 0.089, 0., 0.048), 0.015, 0.34, 0.026, BLACK);
        }
    }
    if d > 26. {
        return;
    }
    m.rect(v(-0.692, 1.056, 0.365), 0.308, 0.131, 0.228, TIMBER);
    m.rect(v(-0.692, 1.11, 0.365), 0.314, 0.021, 0.234, BRASS);
    m.at(v(-0.732, 1.412, 0.35), Quat::from_rotation_x(1.53) * Quat::from_rotation_y(0.16), |m| {
        weapon::assembly(m, WEAPONS[6], 1, None)
    });
    m.cyl(v(0.726, 0.99, 0.419), 0.062, 0.171, 10, TIMBER);
    m.cyl(v(0.726, 1.032, 0.419), 0.012, 0.176, 10, BRASS);
    m.with(
        Mat4::from_scale_rotation_translation(
            Vec3::splat(0.654),
            Quat::from_rotation_y(-0.45),
            v(0.726, 1.309, 0.419),
        ),
        |m| armour(m, Armour::Bastion),
    );
    // Open ledger with two columns of struck names.
    m.rect(v(0., 1.006, 0.347), 0.447, 0.027, 0.301, WINE);
    for side in [-1., 1.] {
        let sheet = v(0.106 * side, 1.028, 0.347);
        m.rect(sheet, 0.203, 0.021, 0.271, LINEN);
        for row in -3..=3 {
            m.rect(sheet + v(0., 0.011, row as f32 * 0.03), 0.149, 0.003, 0.007, TIMBER);
        }
        m.beam(sheet + v(-0.079, 0.015, -0.09), sheet + v(0.079, 0.015, 0.092), 0.009, 0.007, WINE);
    }
    m.at(v(0.026, 1.059, 0.667), Quat::from_rotation_y(-1.7) * Quat::from_rotation_z(PI * 0.5), |m| {
        weapon::assembly(m, WEAPONS[5], 1, None)
    });
    for j in 0..7 {
        let p = v(-0.62 + j as f32 * 0.042, 0.995, 0.732);
        m.cyl(p, 0.081, 0.018, 6, BRASS);
        m.frustum(p + Y * 0.081, 0.03, 0.012, 0.004, 6, STEEL);
    }
}

pub fn colours(s: Armour) -> (Paint, Paint, Paint) {
    match s {
        Armour::Watch => (0x06353d48, LEATHER, BRASS),
        Armour::Courier => (0x06215854, 0x03616f73, FROST),
        Armour::Veil => (0x06252a3c, 0x032a3036, 0x039999bd),
        Armour::Gunner => (0x065e3623, IRON, GOLD),
        Armour::Warden => (0x06691725, 0x03594447, LINEN),
        Armour::Bastion => (0x06351018, 0x032f343c, GOLD),
    }
}

// Tailored layers on a wooden dress form. Local +Z is the wearer's front.
pub fn armour(m: &mut Mesh, suit: Armour) {
    use Armour::*;
    let (cloth, metal, trim) = colours(suit);
    let heavy = matches!(suit, Bastion | Warden);
    let radius = if heavy { 0.248 } else { 0.231 };
    let y0 = -0.396;
    m.cyl(Y * y0, 0.814, 0.088, 12, TIMBER);
    m.frustum(Y * 0.394, 0.029, 0.092, 0.076, 12, BRASS);
    m.orb(Y * 0.429, v(0.049, 0.029, 0.049), 10, BLACK);
    m.with(Mat4::from_scale(v(1., 1., 0.691)), |m| {
        m.frustum(Y * (-0.137), 0.39, 0.183, radius, 16, cloth);
        m.frustum(Y * 0.25, 0.079, radius, 0.137, 16, cloth);
        m.frustum(Y * y0, 0.274, 0.254, 0.184, 16, cloth);
        m.frustum(Y * (y0 + 0.023), 0.009, 0.252, 0.249, 16, trim);
        if suit != Watch {
            let layers = match suit {
                Bastion => 5,
                Courier => 7,
                Veil => 6,
                _ => 4,
            };
            let dh = 0.397 / (layers as f32);
            for i in 0..layers {
                let f = i as f32 / (layers as f32);
                let y = -0.134 + dh * i as f32;
                let r = 0.203 + (radius - 0.187) * f;
                m.frustum(
                    Y * y,
                    dh + 0.004,
                    r,
                    r + dh * 0.041,
                    12,
                    if i % 2 == 0 { metal } else { shade(metal, 1.14) },
                );
                m.frustum(Y * y, 0.009, r + 0.002, r + 0.002, 12, if heavy { trim } else { BLACK });
            }
        }
        m.frustum(Y * (-0.17), 0.075, 0.209, 0.203, 14, LEATHER);
        m.frustum(Y * (-0.157), 0.009, 0.211, 0.21, 14, BRASS);
        m.frustum(Y * 0.274, 0.091, 0.168, 0.141, 14, cloth);
        m.cyl(Y * 0.36, 0.019, 0.145, 14, trim);
    });
    m.rect(v(0., -0.131, 0.151), 0.079, 0.067, 0.023, trim);
    m.rect(v(0., -0.131, 0.165), 0.054, 0.039, 0.012, BLACK);
    m.rect(v(0., -0.131, 0.172), 0.009, 0.039, 0.007, trim);

    for side in [-1., 1.] {
        let shoulder = v(0.237 * side, 0.219, 0.);
        let sleeve = v(0.317 * side, -0.085, 0.017);
        m.tube(shoulder, sleeve, 0.111, 0.084, 10, cloth);
        m.tube(sleeve, sleeve - Y * 0.039, 0.093, 0.098, 10, LEATHER);
        m.tube(sleeve - Y * 0.014, sleeve - Y * 0.025, 0.097, 0.099, 10, trim);
        m.orb(shoulder, v(0.114, 0.109, 0.115), 10, cloth);
        if suit != Watch {
            m.at(shoulder, Quat::from_rotation_z(side * -0.47), |m| {
                let width = if heavy { 0.151 } else { 0.129 };
                m.orb(Vec3::ZERO, v(width, width * 0.79, width), 10, metal);
                for i in 0..if heavy { 3 } else { 2 } {
                    let p = -Y * (i as f32 * 0.055) - Y * 0.031;
                    let r = width - i as f32 * 0.008;
                    m.frustum(p, 0.064, r, r - 0.012, 10, metal);
                    m.cyl(p, 0.008, r + 0.002, 10, trim);
                }
                for j in -2..=2 {
                    let a = j as f32 * 0.47;
                    m.orb(v(a.sin() * width, 0., a.cos() * width), Vec3::splat(0.012), 6, trim);
                }
                if suit == Bastion {
                    for i in 0..3 {
                        let p = v(side * 0.054, 0.086, 0.075 - 0.074 * i as f32);
                        m.tube(p, p + v(0.057 * side, 0.1 + 0.051 * (i % 2) as f32, 0.), 0.046, 0., 7, STEEL);
                    }
                }
            });
        }
        // Leather shoulder harness and pleated skirt.
        m.beam(v(0.149 * side, 0.295, 0.119), v(0.082 * side, -0.102, 0.143), 0.044, 0.023, LEATHER);
        m.beam(v(0.159 * side, 0.292, -0.11), v(-0.11 * side, -0.1, -0.142), 0.048, 0.026, LEATHER);
        for h in [0.226, 0.151, -0.047] {
            let p = v(side * (0.098 + 0.17 * h), h, 0.146);
            m.rect(p, 0.05, 0.018, 0.018, trim);
        }
        let pouch = v(0.167 * side, -0.165, 0.096);
        m.at(pouch, Quat::from_rotation_y(side * 0.47), |m| {
            m.rect(Vec3::ZERO, 0.107, 0.137, 0.077, LEATHER);
            m.rect(v(0., 0.034, 0.042), 0.119, 0.069, 0.023, TIMBER);
            m.orb(v(0., 0.011, 0.053), Vec3::splat(0.012), 6, BRASS);
        });
        for j in 0..4 {
            let angle = side * (0.19 + j as f32 * 0.423);
            m.at(Vec3::ZERO, Quat::from_rotation_y(angle), |m| {
                let depth = 0.177 + 0.085 * angle.sin().abs().powi(2);
                m.beam(
                    v(0., -0.19, depth * 0.8),
                    v(0., y0, depth),
                    0.009,
                    0.008,
                    if heavy { trim } else { BLACK },
                );
            });
        }
    }
    if matches!(suit, Watch | Courier | Veil) {
        let mut rng = Rng::new(836);
        for j in 0..24 {
            let a = j as f32 * TAU / 24.;
            let p = v(0.167 * a.sin(), 0.308 + 0.04 * a.cos(), -0.144 * a.cos());
            m.orb(
                p,
                v(0.059, rng.range(0.044, 0.081), 0.051),
                6,
                if suit == Veil { CLOTH } else { shade(FROST, rng.range(0.63, 1.02)) },
            );
        }
    }
    match suit {
        Watch => {
            for i in 0..5 {
                m.orb(v(0., 0.181 - i as f32 * 0.057, 0.143), Vec3::splat(0.014), 6, BRASS);
            }
        }
        Courier => {
            for row in 0..6 {
                for col in -4..=4 {
                    let x = col as f32 * 0.035 + (row % 2) as f32 * 0.016;
                    let z = 0.163 - x * x * 1.95 + 0.005 * (row as f32 - 3.);
                    m.hoop(v(x, -0.033 + row as f32 * 0.042, z), Z, 0.02, 0.003, 8, STEEL);
                }
            }
            rune(m, v(0., 0.103, 0.193), 0.095, SOUL);
        }
        Veil => {
            m.frustum(Y * 0.244, 0.117, 0.182, 0.137, 12, BLACK);
            for j in 0..20 {
                let a = j as f32 / 19. * PI * 1.24 - PI * 0.62;
                let f = v(a.sin(), 0., -a.cos());
                let base = f * 0.162 + Y * 0.303;
                let end = f * 0.305 - Y * (0.353 + 0.056 * (j % 3) as f32);
                m.tube(base, end, 0.062, 0.024, 5, shade(cloth, 0.66 + 0.142 * (j % 3) as f32));
            }
            rune(m, v(0., 0.13, 0.201), 0.079, trim);
        }
        Gunner => {
            m.at(v(0., 0.103, 0.171), Quat::from_rotation_z(-0.734), |m| {
                m.rect(Vec3::ZERO, 0.459, 0.093, 0.029, LEATHER);
                for j in -4..=4 {
                    let p = v(0.039 * j as f32, -0.054, 0.029);
                    m.cyl(p, 0.087, 0.017, 8, BRASS);
                    m.cyl(p, 0.007, 0.019, 8, GOLD);
                    m.frustum(p + Y * 0.087, 0.031, 0.013, 0.003, 8, STEEL);
                }
            });
        }
        Warden => {
            m.rect(v(0., 0.1, 0.173), 0.17, 0.202, 0.016, RED);
            m.rect(v(0., 0.1, 0.185), 0.048, 0.157, 0.014, LINEN);
            m.rect(v(0., 0.1, 0.185), 0.132, 0.05, 0.014, LINEN);
            for j in 0..3 {
                let p = v(0.109 + 0.042 * j as f32, -0.249, 0.163);
                m.cyl(p, 0.097, 0.019, 7, EVIL);
                m.cyl(p + Y * 0.097, 0.016, 0.021, 7, STEEL);
            }
        }
        Bastion => {
            for side in [-1., 1.] {
                for j in 0..3 {
                    let p = v(0., -0.078 + j as f32 * 0.094, 0.192);
                    m.beam(p, p + v(side * 0.179, 0.086, -0.062), 0.059, 0.018, IRON);
                    m.beam(p + Z * 0.011, p + v(side * 0.179, 0.086, -0.047), 0.008, 0.018, trim);
                }
            }
            m.orb(v(0., 0.079, 0.219), v(0.067, 0.085, 0.028), 10, BRASS);
            rune(m, v(0., 0.079, 0.259), 0.109, SOUL);
        }
    }
}
