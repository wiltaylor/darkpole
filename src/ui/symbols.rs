use super::draw::*;
use crate::{math::heading, world::SiteKind};
use glam::{Vec2, vec2 as v};
use std::f32::consts::{FRAC_PI_2, PI};

#[derive(Clone, Copy)]
pub enum Glyph {
    Flame,
    Star,
    Ranger,
    Frostguard,
    Snowmobile,
    Shop,
    Skull,
    Tower,
    Crown,
    Home,
    Camp,
    Cache,
    Herb,
    Alarm,
    Bolt,
    Horn,
    Shield,
    Knife,
    Eye,
    Cross,
    Grenade,
    Pin,
    Lock,
    Hide,
    Coin,
    Letter,
    Quill,
    Vault,
    Pennant,
}
pub fn site_icon(kind: SiteKind) -> Glyph {
    match kind {
        SiteKind::Fortress => Glyph::Home,
        SiteKind::Town => Glyph::Tower,
        SiteKind::Keep => Glyph::Skull,
        SiteKind::Throne => Glyph::Crown,
    }
}
impl Canvas {
    pub fn icon(&mut self, style: Glyph, p: Vec2, r: f32, c: Color) {
        use Glyph::*;
        let x = Vec2::X * r;
        let y = Vec2::Y * r;
        let q = |a: f32, b: f32| p + x * a + y * b;
        let width = (r * 0.14).max(1.31);
        let line = |m: &mut Self, a: f32, b: f32, x: f32, y: f32| m.line(q(a, b), q(x, y), width, c);
        match style {
            Snowmobile => {
                self.tri(q(-0.93, -0.27), q(0.22, -0.27), q(-0.52, 0.26), c);
                self.tri(q(-0.59, 0.27), q(0.26, -0.53), q(0.96, 0.27), c);
                line(self, 0.24, -0.4, -0.07, -0.79);
                line(self, -0.07, -0.79, -0.3, -0.79);
                line(self, -0.91, 0.52, -0.39, 0.52);
                line(self, -0.39, 0.52, -0.04, 0.21);
                line(self, 0.46, 0.18, 0.57, 0.6);
                line(self, 0.12, 0.6, 0.89, 0.6);
                line(self, 0.89, 0.6, 1.05, 0.42);
            }
            Quill => {
                line(self, -0.87, 0.98, 0.71, -0.81);
                self.tri(q(-0.5, 0.36), q(0.03, -0.73), q(0.94, -1.), c);
                self.tri(q(-0.26, 0.47), q(0.77, -0.21), q(0.94, -1.), c);
                line(self, -0.11, 0.86, 0.73, 0.86);
            }
            Vault => {
                for s in [-1., 1.] {
                    line(self, 0., -0.93, s * 0.67, -0.46);
                    line(self, s * 0.67, -0.46, s * 0.67, 0.87);
                    line(self, s * 0.46, 0.84, s * 0.93, 0.84);
                    line(self, 0., 0.53, s * 0.32, 0.19);
                }
                line(self, 0., -0.35, 0., 0.5);
            }
            Pennant => {
                line(self, -0.59, -0.95, -0.59, 0.95);
                self.tri(q(-0.58, -0.84), q(0.91, -0.4), q(-0.58, 0.13), c);
                line(self, -0.92, 0.87, -0.25, 0.87);
            }
            Shop => {
                line(self, -0.78, 0., -0.78, 0.86);
                line(self, 0.78, 0., 0.78, 0.86);
                line(self, -0.9, 0.86, 0.9, 0.86);
                self.rect(p.x - r * 0.18, p.y + r * 0.31, r * 0.36, r * 0.55, c);
                line(self, -0.76, -0.81, 0.76, -0.81);
                for i in 0..4 {
                    let x = (i as f32 - 1.5) * 0.49;
                    let a = q((x - 0.225) * 0.75, -0.78);
                    let b = q((x + 0.225) * 0.75, -0.78);
                    let d = q(x - 0.225, -0.1);
                    let e = q(x + 0.225, -0.1);
                    self.tri(a, b, e, c);
                    self.tri(d, a, e, c);
                    self.disk(q(x, -0.11), r * 0.225, c);
                }
            }
            Frostguard => {
                for h in [-0.64, -0.11, 0.42] {
                    for side in [-1., 1.] {
                        line(self, side * 0.83, h + 0.45, 0., h);
                    }
                }
            }
            Flame => {
                self.disk(q(0., 0.23), 0.69 * r, c);
                self.tri(q(-0.68, 0.25), q(-0.16, -1.1), q(0.56, 0.12), c);
                self.tri(q(0.14, 0.21), q(0.58, -0.59), q(0.68, 0.25), c);
                self.diamond(q(0., 0.34), r * 0.356, INK);
            }
            Letter => {
                self.rect(p.x - r, p.y - r * 0.71, r * 2., r * 1.42, c);
                for s in [-1., 1.] {
                    self.line(q(s * 0.98, -0.59), q(0., 0.14), width, INK);
                }
                self.disk(q(0., 0.12), r * 0.18, INK);
            }
            Star => {
                for i in 0..8 {
                    let d = heading(i as f32 * PI / 4.);
                    let l = if i % 2 == 0 { 1. } else { 0.66 };
                    self.tri(p + d * l * r, p + d.perp() * 0.16 * r, p - d.perp() * 0.16 * r, c);
                }
                self.diamond(p, r * 0.18, INK);
            }
            Ranger => {
                self.disk(q(0., -0.37), r * 0.36, c);
                for a in [-1., 1.] {
                    self.tri(q(0., 0.04), q(a * 0.81, 0.32), q(0., 0.82), c);
                    self.tri(q(0., 0.46), q(a * 0.94, -0.73), q(a * 0.52, 0.46), c);
                }
            }
            Skull => {
                self.disk(q(0., -0.22), r * 0.76, c);
                self.rect(p.x - 0.44 * r, p.y + 0.12 * r, 0.88 * r, 0.69 * r, c);
                for s in [-1., 1.] {
                    self.disk(q(s * 0.31, -0.16), r * 0.214, INK);
                    self.line(q(s * 0.145, 0.5), q(s * 0.145, 0.84), r * 0.087, INK);
                }
                self.tri(q(-0.13, 0.41), q(0.13, 0.41), q(0., 0.11), INK);
            }
            Tower | Home => {
                self.rect(p.x - r * 0.57, p.y - r * 0.24, 1.14 * r, 1.01 * r, c);
                if matches!(style, Home) {
                    self.tri(q(-0.93, -0.21), q(0., -0.93), q(0.93, -0.21), c);
                } else {
                    line(self, -0.74, -0.27, 0.74, -0.27);
                    for a in [-0.58, 0., 0.58] {
                        self.line(q(a, -0.69), q(a, -0.25), 0.32 * r, c);
                    }
                }
                self.rect(p.x - 0.19 * r, p.y + 0.17 * r, 0.38 * r, 0.6 * r, INK);
                self.disk(q(0., 0.19), r * 0.19, INK);
            }
            Crown => {
                for side in [-1., 1.] {
                    self.tri(q(side * 0.97, -0.54), q(0., 0.43), q(side * 0.74, 0.43), c);
                }
                self.tri(q(-0.64, 0.43), q(0., -1.), q(0.64, 0.43), c);
                line(self, -0.74, 0.71, 0.74, 0.71);
                self.diamond(p, r * 0.18, INK);
            }
            Camp => {
                line(self, -0.91, 0.81, 0.32, -0.94);
                line(self, 0.91, 0.81, -0.32, -0.94);
                self.tri(q(-0.63, 0.72), q(0., -0.41), q(0.65, 0.72), c);
                self.tri(q(-0.29, 0.72), q(0., 0.09), q(0.29, 0.72), INK);
            }
            Cache => {
                self.outline(p.x - r * 0.87, p.y - r * 0.61, r * 1.74, r * 1.22, c);
                line(self, -0.83, -0.16, 0.83, -0.16);
                self.rect(p.x - 0.17 * r, p.y - 0.23 * r, 0.34 * r, 0.46 * r, c);
            }
            Herb => {
                line(self, -0.16, 0.87, 0.091, -0.62);
                for s in [-1., 1.] {
                    self.tri(q(0., 0.41), q(0.66 * s, -0.11), q(0.54 * s, 0.294), c);
                    self.disk(q(s * 0.31, -0.44), 0.26 * r, c);
                }
                self.disk(q(0., -0.77), 0.226 * r, c);
            }
            Alarm => {
                line(self, 0., -0.64, 0., 0.74);
                self.tri(q(-0.89, -0.91), q(0., -0.47), q(-0.89, -0.16), c);
                self.tri(q(0.89, -0.91), q(0., -0.47), q(0.89, -0.16), c);
                self.diamond(q(0., 0.57), r * 0.33, c);
            }
            Bolt => {
                self.tri(q(0.27, -0.96), q(-0.67, 0.14), q(0.12, 0.14), c);
                self.tri(q(-0.27, 0.96), q(0.67, -0.14), q(-0.12, -0.14), c);
            }
            Horn => {
                for s in [-1., 1.] {
                    line(self, 0., 0.36, s * 0.69, -0.17);
                    line(self, s * 0.69, -0.17, s * 0.87, -0.76);
                    line(self, s * 0.44, 0., s * 0.32, -0.64);
                    line(self, s * 0.26, 0.18, s * 0.26, 0.58);
                    line(self, s * 0.26, 0.58, 0., 0.92);
                }
            }
            Shield => {
                for s in [-1., 1.] {
                    line(self, 0., -0.82, s * 0.74, -0.52);
                    line(self, s * 0.74, -0.52, s * 0.55, 0.42);
                    line(self, s * 0.55, 0.42, 0., 0.91);
                }
                line(self, 0., -0.79, 0., 0.81);
            }
            Knife => {
                line(self, -0.7, 0.75, 0.19, -0.18);
                line(self, -0.71, 0.071, 0., 0.71);
                self.tri(q(-0.56, 0.14), q(0.84, -0.84), q(-0.11, 0.48), c);
            }
            Eye => {
                for s in [-1., 1.] {
                    line(self, -0.96, 0., 0., 0.54 * s);
                    line(self, 0.96, 0., 0., 0.54 * s);
                }
                self.disk(p, 0.28 * r, c);
            }
            Cross => {
                self.rect(p.x - 0.27 * r, p.y - 0.81 * r, r * 0.54, r * 1.62, c);
                self.rect(p.x - 0.81 * r, p.y - 0.27 * r, r * 1.62, r * 0.54, c);
            }
            Grenade => {
                self.disk(q(0., 0.21), 0.61 * r, c);
                self.rect(p.x - 0.22 * r, p.y - 0.73 * r, 0.44 * r, 0.53 * r, c);
                line(self, -0.24, -0.71, 0.69, -0.71);
                line(self, 0.69, -0.71, 0.92, 0.04);
                for s in [-1., 1.] {
                    self.line(q(-0.53, 0.22 + 0.18 * s), q(0.53, 0.22 + 0.18 * s), r * 0.092, INK);
                }
            }
            Pin => {
                self.rhombus(p, r, width, c);
                self.diamond(p, r * 0.4, c);
            }
            Lock => {
                self.ring(q(0., -0.24), r * 0.44, width, c);
                self.rect(p.x - 0.62 * r, p.y - r * 0.105, r * 1.24, r * 0.9, c);
                self.disk(q(0., 0.28), r * 0.145, INK);
            }
            Hide => {
                self.diamond(p, 0.79 * r, c);
                for s in [-1., 1.] {
                    self.line(q(-0.65, 0.74 * s), q(0.65, -0.74 * s), r * 0.32, c);
                }
            }
            Coin => {
                self.ring(p, 0.85 * r, width, c);
                self.rhombus(p, 0.41 * r, width, c);
            }
        }
    }
    pub fn crest(&mut self, p: Vec2, r: f32, c: Color) {
        for i in 0..4 {
            let d = heading(i as f32 * FRAC_PI_2);
            let s = d.perp();
            self.tri(p + d * r, p + s * r * 0.087, p - s * r * 0.087, c);
        }
        self.ring(p, r * 0.54, 1.3, c);
        self.rhombus(p, r * 0.81, 1.5, c);
        for s in [-1., 1.] {
            let base = p + v(s * 0.38, 0.2) * r;
            let elbow = p + v(s * 0.95, -0.17) * r;
            let tip = p + v(s * 1.18, -0.69) * r;
            self.line(base, elbow, r * 0.081, c);
            self.line(elbow, tip, r * 0.059, c);
            for j in 0..3 {
                let q = base.lerp(elbow, 0.25 + j as f32 * 0.31);
                self.line(q, q + v(s * 0.071, -0.38) * r, r * 0.042, c);
            }
        }
        self.diamond(p, r * 0.31, DARK);
        self.diamond(p, r * 0.19, c);
    }
    pub fn divider(&mut self, p: Vec2, w: f32, c: Color) {
        self.edge(p.x - w * 0.5, p.y, w * 0.5 - 11., c);
        self.edge(p.x + 11., p.y, w * 0.5 - 11., c);
        self.rhombus(p, 6., 1.2, c);
        self.diamond(p, 2.4, c);
    }
}
