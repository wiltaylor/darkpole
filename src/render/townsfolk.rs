//! Town speakers wear their own work clothes and carry the tools of the
//! trade. The same person appears in the square and in close conversation.
use super::mesh::*;
use crate::world::{TOWNS, World, town_number};
use glam::{Quat, Vec3, vec3 as v};

const X: Vec3 = Vec3::X;
const Y: Vec3 = Vec3::Y;
const Z: Vec3 = Vec3::Z;

#[derive(Clone, Copy)]
enum Tool {
    Hatchet,
    Hammer,
    Knife,
    Lamp,
    Hook,
    Letter,
    Psalter,
    Spade,
}
use Tool::*;

const TOOLS: [[Tool; 2]; TOWNS] = [
    [Hatchet, Hammer],
    [Knife, Hook],
    [Hatchet, Lamp],
    [Hammer, Hook],
    [Knife, Spade],
    [Lamp, Lamp],
    [Hammer, Knife],
    [Spade, Hook],
    [Letter, Letter],
    [Psalter, Psalter],
    [Lamp, Letter],
    [Hammer, Spade],
];
const WOOL: [Paint; 8] =
    [0x06612731, 0x06205a52, 0x06473529, 0x0631496b, 0x066d4828, 0x06513e62, 0x06344e39, 0x0663271d];

#[derive(Clone, Copy)]
pub(super) struct Resident(usize);

impl Resident {
    pub fn get(w: &World, index: usize) -> Option<Self> {
        let n = town_number(w.allies[index].site)?;
        Some(Self(n * 2 + usize::from(index == w.speaker(n, 1))))
    }
    fn tool(self) -> Tool {
        TOOLS[self.0 / 2][self.0 % 2]
    }
    pub fn cloth(self) -> Paint {
        WOOL[(self.0 + self.0 / 6) % WOOL.len()]
    }
    pub fn hat(self, m: &mut Mesh, far: bool) {
        let color = self.cloth();
        let hair = [0x0c692f1c, 0x0caa784c, 0x0c382724, 0x0c806953, 0x0cbdb7aa][self.0 % 5];
        let band = v(0., 0.087, 0.027);
        match self.0 % 4 {
            0 => {
                let tip = v(-0.176, 0.351, 0.071);
                m.tube(band, tip, 0.214, 0.051, 9, color);
                m.tube(tip, tip - v(0.086, 0.176, 0.), 0.063, 0.016, 7, color);
                m.orb(tip - v(0.086, 0.176, 0.), Vec3::splat(0.04), 6, GOLD);
            }
            1 => {
                m.frustum(band, 0.21, 0.197, 0.149, 10, LEATHER);
                m.orb(band + Y * 0.214, v(0.195, 0.082, 0.192), 9, color);
                for side in [-1., 1.] {
                    let eye = band + v(0.079 * side, 0.059, -0.197);
                    m.tube(eye, eye - Z * 0.07, 0.069, 0.067, 10, BRASS);
                    m.tube(eye - Z * 0.071, eye - Z * 0.075, 0.053, 0.054, 10, BLACK);
                    m.orb(eye - Z * 0.078 + Y * 0.024 - X * 0.022, v(0.018, 0.009, 0.006), 6, ICE);
                }
            }
            2 => {
                m.orb(band + Y * 0.061, v(0.204, 0.152, 0.19), 10, color);
                m.frustum(band, 0.044, 0.268, 0.19, 10, shade(color, 0.65));
                let feather = band + v(0.163, 0.003, -0.109);
                m.tube(feather, feather + v(0.128, 0.331, 0.05), 0.044, 0.002, 7, LINEN);
                m.tube(feather, feather + v(0.039, 0.299, 0.082), 0.026, 0., 6, shade(color, 1.46));
            }
            _ => {
                m.orb(band + Z * 0.064, v(0.224, 0.229, 0.213), 9, shade(color, 0.79));
                m.frustum(band, 0.17, 0.201, 0.131, 8, color);
                m.rect(band - Z * 0.21, 0.054, 0.112, 0.023, GOLD);
            }
        }
        m.cyl(band - Y * 0.014, 0.047, 0.211, 10, if self.0.is_multiple_of(2) { LINEN } else { BRASS });
        if far {
            return;
        }
        for side in [-1., 1.] {
            let lock = v(0.144 * side, 0.059, -0.054);
            if matches!(self.0, 2 | 6 | 10 | 13 | 14 | 17 | 20) {
                let start = v(side * 0.094, -0.099, -0.12);
                m.tube(lock, start, 0.046, 0.055, 7, hair);
                m.tube(start, v(side * 0.025, -0.27, -0.184), 0.078, 0.023, 7, hair);
            } else {
                let tip = lock + v(0.043 * side, -0.345, -0.054);
                m.tube(lock, tip, 0.049, 0.036, 6, hair);
                for j in 1..6 {
                    let center = lock.lerp(tip, j as f32 / 6.);
                    m.orb(center + X * ((j % 2) as f32 - 0.5) * 0.016, v(0.047, 0.059, 0.04), 6, hair);
                }
                m.cyl(tip + Y * 0.025, 0.044, 0.048, 7, GOLD);
            }
        }
    }
    pub fn carry(self, m: &mut Mesh, hand: Vec3) {
        m.at(hand, Quat::from_rotation_z(-0.113), |m| {
            let top = Y * 0.413;
            match self.tool() {
                Hammer | Hatchet => {
                    m.tube(-Y * 0.207, top + Y * 0.051, 0.031, 0.032, 6, OAK);
                    m.cyl(-Y * 0.199, 0.045, 0.043, 6, BRASS);
                    m.rect(top, 0.109, 0.136, 0.198, IRON);
                    if matches!(self.tool(), Hatchet) {
                        m.beam(top, top - Z * 0.19, 0.071, 0.15, STEEL);
                        m.rect(top - Z * 0.184, 0.019, 0.233, 0.057, STEEL);
                        m.rect(top - Z * 0.214, 0.013, 0.228, 0.01, LINEN);
                    } else {
                        m.rect(top, 0.108, 0.122, 0.302, STEEL);
                        m.rect(top, 0.112, 0.127, 0.099, BRASS);
                    }
                }
                Lamp => {
                    let base = -Y * 0.374;
                    m.hoop(-Y * 0.105, Z, 0.108, 0.011, 10, BRASS);
                    m.cyl(base, 0.236, 0.096, 8, WINDOW);
                    for j in 0..4 {
                        let p = base + rotate_y(j as f32 * std::f32::consts::FRAC_PI_2) * X * 0.095;
                        m.tube(p - Y * 0.134, p + Y * 0.134, 0.013, 0.013, 5, IRON);
                    }
                    m.cyl(base - Y * 0.128, 0.042, 0.13, 8, IRON);
                    m.frustum(base + Y * 0.113, 0.082, 0.142, 0.047, 8, BRASS);
                }
                Letter | Psalter => {
                    let center = v(-0.062, 0.162, -0.069);
                    if matches!(self.tool(), Letter) {
                        m.rect(center, 0.302, 0.211, 0.029, LINEN);
                        for side in [-1., 1.] {
                            m.beam(
                                center - Z * 0.017,
                                center + v(side * 0.149, 0.099, -0.017),
                                0.012,
                                0.008,
                                LEATHER,
                            );
                        }
                        m.orb(center - Z * 0.024, v(0.042, 0.042, 0.017), 7, RED);
                    } else {
                        m.rect(center, 0.254, 0.298, 0.081, LINEN);
                        m.rect(center - X * 0.128, 0.019, 0.314, 0.112, LEATHER);
                        for s in [-1., 1.] {
                            m.rect(center + Z * s * 0.05, 0.273, 0.314, 0.021, WINE);
                        }
                        super::models::rune(m, center - Z * 0.063, 0.089, GOLD);
                    }
                }
                Spade | Hook => {
                    m.tube(-Y * 0.47, top + Y * 0.211, 0.029, 0.028, 6, PLANK);
                    m.cyl(-Y * 0.41, 0.084, 0.043, 7, STEEL);
                    if matches!(self.tool(), Spade) {
                        m.rect(-Y * 0.58, 0.177, 0.233, 0.034, IRON);
                        m.rect(-Y * 0.693, 0.177, 0.032, 0.032, STEEL);
                    } else {
                        m.hoop(top + v(0., 0.156, -0.072), X, 0.093, 0.018, 10, STEEL);
                        m.tube(top + Y * 0.21, top + Y * 0.381, 0.037, 0., 6, STEEL);
                    }
                }
                Knife => {
                    m.cyl(Vec3::ZERO, 0.24, 0.029, 7, LEATHER);
                    m.rect(Y * 0.109, 0.043, 0.031, 0.148, BRASS);
                    m.tube(Y * 0.116, Y * 0.387 - Z * 0.034, 0.055, 0., 4, STEEL);
                }
            }
        });
    }
}
