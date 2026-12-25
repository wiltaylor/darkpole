//! A workbench scene. The lens uses a long focal length to keep the gun's
//! proportions readable as it turns. Sizes below are in the same virtual
//! pixels used by the interface so the layout holds on ultrawide and 4:3.
use super::{Camera, Scene, mesh::*, weapon};
use crate::{
    game::{Kit, Run, Stock, Style::*, Weapon},
    math::Rng,
};
use glam::{Mat4, Quat, Vec2, Vec3, vec2, vec3 as v};
use std::f32::consts::{FRAC_PI_2, TAU};

pub fn workbench(aspect: f32, time: f32, gun: Weapon, rank: u8, angle: Vec2) -> Scene {
    studio(aspect, time, vec2(-259., -5.), |m, center| display_gun(m, center, gun, rank, angle, 1.))
}

pub fn stock_preview(aspect: f32, time: f32, r: &Run, stock: Stock, turn: f32) -> Scene {
    studio(aspect, time, vec2(0., -6.), |m, center| match stock {
        Stock::Gun(i) => display_gun(m, center, r.offer(i).gun, r.ranks[i].max(1), vec2(turn, -0.06), 0.588),
        Stock::Suit(s) => m.at(center, Quat::from_rotation_x(0.115) * Quat::from_rotation_y(turn), |m| {
            super::outfitter::armour(m, s)
        }),
    })
}

pub(super) fn studio(aspect: f32, time: f32, offset: Vec2, draw: impl FnOnce(&mut Mesh, Vec3)) -> Scene {
    let mut camera = Camera::new(Vec3::ZERO, aspect);
    let screen = 900f32.max(1600. / aspect);
    let units = 0.00232;
    let distance = 5.6;
    camera.fov = 2. * (0.5 * screen * units / distance).atan();
    camera.time = time;
    camera.exposure = 1.14;
    let mut s = Scene::new(camera);
    let center = (offset * units).extend(-distance);
    // A blackened iron face, etched with a chart of the polar night.
    let behind = center * 1.36;
    let mut rng = Rng::new(44912);
    let m = &mut s.moving;
    m.rect(behind, 48., 32., 0.13, 0x0310151a);
    let hub = behind + Vec3::Z * 0.078;
    for r in [0.73, 0.739, 0.81, 1.073, 1.09] {
        m.hoop(hub, Vec3::Z, r, 0.0038, 96, 0x033a352b);
    }
    for j in 0..84 {
        let angle = TAU * j as f32 / 84.;
        let u = v(angle.cos(), angle.sin(), 0.);
        let n = if j % 7 == 0 { 0.158 } else { 0.028 };
        m.beam(hub + u * 0.809, hub + u * (0.809 + n), 0.0046, 0.003, 0x033c3a31);
        if j % 7 == 0 {
            m.beam(hub + u * 0.214, hub + u * 0.714, 0.003, 0.004, 0x03282c2f);
            m.orb(hub + u * 0.811, v(0.014, 0.014, 0.009), 6, BRASS);
        }
    }
    draw(m, center);
    // Three point lighting. The coals to the right give a warm rim light.
    s.light(center + v(-1.18, 1.37, 1.84), 3.93, v(4.34, 5.68, 7.24));
    s.light(center + v(1.1, 0.89, -0.36), 2.5, v(7.74, 3.13, 0.94));
    s.light(center + v(0.53, -1.68, 1.16), 3.55, v(2.04, 1.01, 0.62));
    s.light(center + v(-0.4, 0.78, -0.97), 2.34, v(0.92, 1.41, 1.85));
    for _ in 0..64 {
        let y = (rng.unit() + time * rng.range(0.027, 0.075)).fract() * 4. - 2.;
        let size = rng.range(0.005, 0.023);
        let p = behind + v(rng.range(-2.6, 1.98) + 0.11 * (time + y).sin(), y, rng.range(0.19, 0.69));
        let c = v(1.31, 0.31, 0.052) * rng.range(0.06, 0.79);
        s.sprite(p, vec2(size, size * 1.4), c.extend(0.85), 1.41, 0.29, true);
    }
    s
}

pub(super) fn display_gun(m: &mut Mesh, center: Vec3, gun: Weapon, rank: u8, angle: Vec2, scale: f32) {
    let handgun = matches!(gun.style, Pistol | Revolver);
    let long = gun.style == Long;
    let bow = gun.style == Bow;
    let brace = gun.kit == Kit::Brace;
    let shroud = gun.kit == Kit::Hush;
    let mut size = scale
        * match gun.style {
            Bow => 0.69,
            Pistol | Revolver => 3.13,
            Long => 1.57,
            Smg => 2.13,
            Launcher => 1.55,
            Heavy => 1.77,
            _ => 1.89,
        };
    if shroud {
        size *= if handgun { 0.762 } else { 0.847 };
    }
    let pivot = if bow {
        v(0., 0., 0.182)
    } else if handgun {
        v(0., -0.034, -0.082)
    } else if gun.style == Launcher {
        v(0., -0.007, -0.093)
    } else {
        v(
            0.,
            if brace || gun.style == Scatter { -0.073 } else { -0.049 },
            if long {
                -0.249
            } else if gun.style == Smg {
                -0.089
            } else {
                -0.162
            },
        )
    } - Vec3::Z * if shroud { 0.091 } else { 0. };
    let roll = if bow { -1.01 } else { 0.087 };
    let rotation = Quat::from_rotation_z(roll)
        * Quat::from_rotation_x(0.14 + angle.y)
        * Quat::from_rotation_y(FRAC_PI_2 - 0.235 + angle.x);
    let matrix = Mat4::from_scale_rotation_translation(Vec3::splat(size), rotation, center)
        * Mat4::from_translation(-pivot);
    m.with(matrix, |m| weapon::assembly(m, gun, rank, None));
}
