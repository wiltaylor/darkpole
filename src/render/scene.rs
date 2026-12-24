use super::mesh::{Mesh, rotate_y};
use crate::{math::*, world::*};
use bytemuck::{Pod, Zeroable};
use glam::{Mat4, Vec2, Vec3, Vec4, vec2, vec3, vec4};
use std::collections::HashMap;

pub const LIGHTS: usize = 18;
pub const NEAR: f32 = 0.055;
pub const HAND_FOV: f32 = 61f32.to_radians();
#[derive(Clone, Copy)]
pub struct Camera {
    pub eye: Vec3,
    pub yaw: f32,
    pub pitch: f32,
    pub roll: f32,
    pub fov: f32,
    pub aspect: f32,
    pub time: f32,
    pub hurt: f32,
    pub threat: f32,
    pub storm: f32,
    pub exposure: f32,
    pub quality: f32,
    pub win: f32,
}
impl Camera {
    pub fn new(eye: Vec3, aspect: f32) -> Self {
        Self {
            eye,
            yaw: 0.,
            pitch: 0.,
            roll: 0.,
            fov: 66f32.to_radians(),
            aspect,
            time: 0.,
            hurt: 0.,
            threat: 0.,
            storm: 0.,
            exposure: 1.,
            quality: 1.,
            win: 0.,
        }
    }
    pub fn forward(self) -> Vec3 {
        look(self.yaw, self.pitch)
    }
    pub fn view(self) -> Mat4 {
        Mat4::from_rotation_z(self.roll) * Mat4::look_to_rh(self.eye, self.forward(), Vec3::Y)
    }
    pub fn projection(self) -> Mat4 {
        Mat4::perspective_rh(self.fov, self.aspect, NEAR, 3000.)
    }
    pub fn vp(self) -> Mat4 {
        self.projection() * self.view()
    }
    pub fn on_screen(self, p: Vec3) -> Option<Vec2> {
        let v = self.vp() * p.extend(1.);
        if v.w <= 0.001 {
            return None;
        }
        let q = v.truncate() / v.w;
        Some(vec2(q.x, -q.y) * 0.5 + 0.5)
    }
    pub fn sun(self) -> Vec3 {
        vec3(0.44, 0.62, -0.69).lerp(vec3(0.51, 0.296, -0.89), self.win).normalize()
    }
    pub fn shadow(self) -> Mat4 {
        let sun = self.sun();
        let rot = Mat4::look_to_rh(Vec3::ZERO, -sun, Vec3::Y);
        let center = rot.transform_point3(self.eye + self.forward() * 23.);
        let snapped = (center * 16.).round() / 16.;
        Mat4::orthographic_rh(-66., 66., -66., 66., 0.1, 360.)
            * Mat4::from_translation(-snapped - Vec3::Z * 180.)
            * rot
    }
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub struct Instance {
    pub model: Mat4,
    pub tint: Vec4,
}
impl Instance {
    pub fn layout() -> wgpu::VertexBufferLayout<'static> {
        const ATTR: [wgpu::VertexAttribute; 5] =
            wgpu::vertex_attr_array![3=>Float32x4,4=>Float32x4,5=>Float32x4,6=>Float32x4,7=>Float32x4];
        wgpu::VertexBufferLayout {
            array_stride: size_of::<Self>() as _,
            step_mode: wgpu::VertexStepMode::Instance,
            attributes: &ATTR,
        }
    }
}
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub struct Light {
    pos_radius: Vec4,
    color: Vec4,
}
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub struct Sprite {
    pos: Vec4, // w is the horizontal radius
    color: Vec4,
    params: Vec4, // vertical radius, exponent, rotation, additive
}
impl Sprite {
    pub fn layout() -> wgpu::VertexBufferLayout<'static> {
        const ATTR: [wgpu::VertexAttribute; 3] =
            wgpu::vertex_attr_array![0=>Float32x4,1=>Float32x4,2=>Float32x4];
        wgpu::VertexBufferLayout {
            array_stride: size_of::<Self>() as _,
            step_mode: wgpu::VertexStepMode::Instance,
            attributes: &ATTR,
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub struct Globals {
    vp: Mat4,
    inv: Mat4,
    light: Mat4,
    gun: Mat4,
    eye_time: Vec4,
    sun: Vec4,
    status: Vec4,
    params: Vec4,
    horizon: Vec4,
    aurora: Vec4,
    frost: Vec4,
    lights: [Light; LIGHTS],
}
pub type Batch = (Model, bool);
pub struct Scene {
    pub cam: Camera,
    pub objects: HashMap<Batch, Vec<Instance>>,
    pub terrain: Vec<(usize, usize)>,
    pub moving: Mesh,
    pub gun: Mesh,
    pub sprites: Vec<Sprite>,
    lights: Vec<Light>,
    roofs: Vec<(Vec3, Vec2)>,
    tomb: Option<(Vec3, Vec2)>,
    forward: Vec2,
    fov_cos: f32,
}
impl Scene {
    pub fn new(cam: Camera) -> Self {
        let mut scene = Self {
            cam,
            objects: HashMap::new(),
            terrain: vec![],
            moving: Mesh::default(),
            gun: Mesh::default(),
            sprites: Vec::with_capacity(1800),
            lights: vec![],
            roofs: vec![],
            tomb: None,
            forward: heading(cam.yaw),
            fov_cos: ((cam.fov * 0.5).tan().mul_add(cam.aspect, 0.).atan() + 0.15 + cam.pitch.abs() * 0.54)
                .min(std::f32::consts::PI)
                .cos(),
        };
        if cam.pitch.abs() > 0.94 {
            scene.fov_cos = -1.;
        }
        scene
    }
    pub fn globals(&mut self, w: u32, h: u32) -> Globals {
        let c = self.cam;
        self.lights.sort_by(|a, b| {
            a.pos_radius
                .truncate()
                .distance_squared(c.eye)
                .total_cmp(&b.pos_radius.truncate().distance_squared(c.eye))
        });
        let mut lights = [Light::zeroed(); LIGHTS];
        let n = LIGHTS.min(self.lights.len());
        lights[..n].copy_from_slice(&self.lights[..n]);
        // Inverse projection operates on directions at the origin to avoid
        // cancellation in the sky and at the edge of the playable map.
        let rotation = Mat4::from_mat3(glam::Mat3::from_mat4(c.view()));
        let [horizon, aurora, frost] = super::biomes::light(c.eye.flat());
        Globals {
            vp: c.vp(),
            inv: (c.projection() * rotation).inverse(),
            light: c.shadow(),
            gun: Mat4::perspective_rh(HAND_FOV, c.aspect, 0.014, 4.),
            eye_time: c.eye.extend(c.time),
            sun: c.sun().extend(n as f32),
            status: vec4(c.hurt, c.threat, c.storm, c.win),
            params: vec4(w as f32, h as f32, c.exposure, c.quality),
            horizon,
            aurora,
            frost,
            lights,
        }
    }
    fn in_cone(&self, delta: Vec2, r: f32) -> bool {
        delta.dot(self.forward) + r >= delta.length() * self.fov_cos
    }
    pub fn light(&mut self, p: Vec3, r: f32, col: Vec3) {
        if self.cam.eye.distance_squared(p) < (r + 50.).powi(2) {
            self.lights.push(Light { pos_radius: p.extend(r), color: col.extend(0.) });
        }
    }
    pub fn sprite(&mut self, p: Vec3, size: Vec2, color: Vec4, exponent: f32, angle: f32, add: bool) {
        self.sprites.push(Sprite {
            pos: p.extend(size.x),
            color,
            params: vec4(size.y, exponent, angle, if add { 1. } else { 0. }),
        })
    }
    pub fn glow(&mut self, p: Vec3, r: f32, col: Vec3) {
        self.sprite(p, Vec2::splat(r), col.extend(1.), 4., 0., true);
    }
    pub fn flame(&mut self, p: Vec3, size: f32) {
        let t = self.cam.time;
        let phase = p.x * 3.1 + p.z * 5.5;
        let flash = 1. + 0.093 * (t * 12. + phase).sin() + 0.068 * (t * 24. + phase * 0.6).cos();
        self.light(p + Vec3::Y * 0.61 * size, 8.5 * size.sqrt(), vec3(5.8, 1.46, 0.29) * flash);
        let d = p.distance(self.cam.eye);
        let glow = p + Vec3::Y * size * 0.49;
        self.glow(glow, size * 2.4, vec3(0.87, 0.157, 0.023) * flash);
        if d > 56. {
            return;
        }
        let mut rng = Rng::new(31);
        for _ in 0..32 {
            let life = (t * rng.range(0.52, 1.6) + rng.unit()).fract();
            let drift = (rng.offset(0.31) * (1. - life) + vec2(life * (life * 7. + phase).sin() * 0.16, 0.))
                .at(life * rng.range(0.74, 1.67));
            let s = (1. - life) * size;
            let color = vec3(2.38, 1.08, 0.16).lerp(vec3(0.61, 0.04, 0.002), life);
            self.sprite(p + drift * size, vec2(0.22, 0.62) * s, color.extend(0.77), 2., life * 0.33, true);
        }
        for _ in 0..18 {
            let life = (t * rng.range(0.31, 0.7) + rng.unit()).fract();
            let drift = rng.offset(0.67).at(life * 3.6) + Vec3::X * life * life * 1.3;
            self.sprite(
                p + drift * size,
                vec2(0.014, 0.056) * size,
                vec4(5.2, 1.3, 0.13, 1. - life),
                1.,
                -0.26,
                true,
            );
        }
        for _ in 0..7 {
            let life = (t * 0.21 + rng.unit()).fract();
            let pos = p + (rng.offset(0.42).at(life * 5.5 + 0.6) + Vec3::X * life * life * 3.4) * size;
            self.sprite(
                pos,
                Vec2::splat(size * (0.6 + life * 1.8)),
                vec4(0.054, 0.051, 0.06, 0.27 * (1. - life)),
                2.,
                0.,
                false,
            );
        }
    }
    pub fn object(&mut self, prop: Prop) {
        self.instance(prop, false)
    }
    fn instance(&mut self, prop: Prop, occupied: bool) {
        let model = prop.model;
        let d = prop.pos - self.cam.eye;
        let range = d.length();
        let far = range > model.visibility() * 0.16 * self.cam.quality;
        self.objects.entry((model, far)).or_default().push(Instance {
            model: Mat4::from_scale_rotation_translation(prop.scale, rotate_y(prop.yaw), prop.pos),
            tint: Vec3::splat(prop.tint).extend(if occupied { -1. } else { 1. }),
        });
        let h = |y| prop.pos + Vec3::Y * (y * prop.scale.y);
        let warm = if occupied { vec3(0.97, 0.13, 0.052) } else { vec3(1., 0.33, 0.087) };
        let red = vec3(1., 0.034, 0.012);
        let cyan = vec3(0.09, 1., 0.77);
        match model {
            Model::Outcrop(b) | Model::Grove(b) if range < 210. => super::biomes::effects(self, prop, b, range),
            Model::Barrow(region) => {
                if range < 149. {
                    self.tomb = Some((prop.pos, Vec2::from_angle(prop.yaw)));
                    super::barrows::entrance_lights(self, prop, region);
                }
            }
            Model::Gallery(biome) if range < 56. => super::barrows::lamp(self, prop.pos, biome),
            Model::Niche(biome) if range < 37. => super::barrows::sconce(self, prop, biome),
            Model::Mill => {
                let t = self.cam.time;
                let angle = t * 0.33 + (t * 0.41).sin() * 0.34 + prop.pos.x * 0.18;
                self.moving.with(
                    Mat4::from_scale_rotation_translation(prop.scale, rotate_y(prop.yaw), prop.pos),
                    |m| {
                        super::models::rotor(m, angle, far);
                    },
                );
            }
            Model::Sanctum(i) => super::keeps::effects(self, prop, i, occupied, far),
            Model::Hall => {
                self.light(h(3.81), 8., warm * 3.9);
                if range < 53. {
                    self.roofs.push((prop.pos, Vec2::from_angle(prop.yaw)));
                    for local in [
                        vec3(3.52, 2.01, -2.54),
                        vec3(3.52, 2.01, 2.42),
                        vec3(-3.91, 1.53, 0.49),
                        vec3(-3.91, 1.53, 2.97),
                    ] {
                        let point = prop.pos + rotate_y(prop.yaw) * local;
                        self.light(point + Vec3::Y * 0.21, 3.69, vec3(1.91, 0.56, 0.163));
                        self.glow(point, 0.67, vec3(0.64, 0.13, 0.03));
                    }
                }
            }
            Model::Lookout => {
                let p = h(DECK + 3.9) + rotate_y(prop.yaw) * vec3(2., 0., 2.);
                self.glow(p, 3.7, cyan * 0.81);
                self.light(p, 7., cyan * 2.3);
                if range < 132. {
                    self.glow(h(DECK + 0.33), 2.5, cyan * 0.36);
                    for j in 0..42 {
                        let k = j as f32;
                        let t = (self.cam.time * 0.42 + k * 0.38197).fract();
                        let a = k * 2.4 + t * 3.77;
                        let r = 1.33 + 0.81 * t + 0.24 * k.sin();
                        let q = h(DECK + t * 9.) + vec3(a.cos(), 0., a.sin()) * r;
                        let opacity = (1. - t) * (range * 0.2).min(1.);
                        self.sprite(q, vec2(0.012, 0.18), cyan.extend(opacity), 1.52, a.cos() * 0.68, true);
                    }
                }
            }
            Model::Standard => {
                self.glow(h(6.62), prop.scale.y * 2.4, red * 0.72);
                self.light(h(5.9), 9., red * 3.6);
            }
            Model::Lamp => {
                self.light(h(4.), 10., warm * 4.8);
                self.glow(h(4.), 1.81, warm * 0.81);
            }
            Model::Torch => self.flame(h(1.69), prop.scale.y * 0.87),
            Model::Fire => self.flame(h(0.43), 1.32),
            Model::Beacon | Model::Bell => {
                let color = if model == Model::Beacon { cyan } else { red };
                self.glow(h(2.13), 2.48, color * 1.2);
                self.light(h(1.82), 11., color * 5.1);
            }
            Model::Alarm => {
                self.glow(h(4.61), 1.39, red * (1.7 + (self.cam.time * 3.).sin()));
                self.light(h(1.44), 5., red * 3.);
            }
            Model::Idol => {
                self.glow(h(1.67), 1.46, cyan);
                self.light(h(1.76), 5., cyan * 2.);
            }
            Model::Herb => self.glow(h(0.5), 0.84, red * 0.28),
            Model::Chest => self.glow(h(0.91), 1.46, warm * 0.31),
            Model::Kiln => {
                for d in [-1., 1.] {
                    let q = h(2.35) + rotate_y(prop.yaw) * Vec3::Z * d * prop.scale.z * 2.53;
                    self.light(q, 10., vec3(6.11, 1.17, 0.04));
                    self.glow(q, 3.87 * prop.scale.y, vec3(1.43, 0.31, 0.024));
                }
                self.flame(h(9.35), 1.26 * prop.scale.y);
            }
            Model::Longship | Model::Wreck => {
                for d in [-1., 1.] {
                    let q = h(6.16) + rotate_y(prop.yaw) * Vec3::X * d * prop.scale.x * 8.41;
                    self.glow(q, 2.57 * prop.scale.y, cyan * 0.72);
                    self.light(q, 10., cyan * 3.45);
                }
            }
            Model::Chimney => {
                self.glow(h(22.), 6., warm * 0.88);
                for j in 0..7 {
                    let k = (self.cam.time * 0.064 + j as f32 * 0.143).fract();
                    self.sprite(
                        h(23. + k * 41.) + Vec3::X * k * k * 32.,
                        Vec2::splat(5. + k * 13.),
                        vec4(0.042, 0.036, 0.048, 0.83 * (1. - k)),
                        1.6,
                        0.,
                        false,
                    );
                }
            }
            _ => (),
        }
    }
    pub fn landscape(&mut self, world: &World, free: &[bool; SITE_COUNT]) {
        let origin = self.cam.eye.flat();
        for idx in world.near_tiles(origin, 2650.) {
            let center = tile_origin(idx) + TILE * 0.5;
            let delta = center - origin;
            let d = delta.length();
            if d > 2650. || (d > 183. && !self.in_cone(delta, 132.)) {
                continue;
            }
            let lod = if d < 280. {
                0
            } else if d < 535. {
                1
            } else if d < 982. {
                2
            } else {
                3
            };
            self.terrain.push((idx, lod));
            if d > 1500. {
                continue;
            }
            for &prop in &world.tiles[idx].props {
                let off = prop.pos.flat() - origin;
                let range = prop.model.visibility();
                if d > range + 96. || off.length_squared() > range.powi(2) {
                    continue;
                }
                let size = if matches!(prop.model, Model::Barrow(_)) { 95. } else { 29. };
                if off.length_squared() > 110. * 110. && !self.in_cone(off, size) {
                    continue;
                }
                let mut prop = prop;
                use Model::*;
                // Keep wilderness structures independent of town ownership.
                if matches!(
                    prop.model,
                    Gibbet
                        | Blood
                        | Hall
                        | Chapel
                        | Sanctum(_)
                        | Lodge
                        | Mill
                        | Forge
                        | Crypt
                        | Lamp
                        | Watch
                        | Cabin
                        | Spire
                        | Gate
                        | Chimney
                        | Monument
                        | Shrine
                ) && let Some((site, place)) = SITES
                    .iter()
                    .enumerate()
                    .skip(1)
                    .find(|(_, s)| s.pos.distance_squared(prop.pos.flat()) < (s.radius() + 11.).powi(2))
                {
                    let occupied = !free[site];
                    if !occupied && prop.model == Blood {
                        continue;
                    }
                    if prop.model == Gibbet {
                        if !occupied {
                            prop.model = Banner;
                        } else if place.pos.distance(prop.pos.flat()) < 43. {
                            prop.model = Standard;
                        }
                    }
                    self.instance(prop, occupied);
                } else {
                    self.object(prop);
                }
            }
        }
    }
    pub fn snowfall(&mut self) {
        let mut rng = Rng::new(15849);
        let t = self.cam.time;
        let storm = self.cam.storm;
        let wind = vec3(1.61 + storm * 7., -1.85, -0.64);
        let ash = super::biomes::light(self.cam.eye.flat())[1].w * (1. - self.cam.win);
        for i in 0..(2350. + storm * 2400.) as usize {
            let area = if i < 520 { 22. } else { 56. };
            let origin = vec3(rng.unit(), rng.unit(), rng.unit()) * area;
            let drift = wind * t * rng.range(0.64, 1.22);
            let mut d = (origin - self.cam.eye + drift + area * 0.5).rem_euclid(Vec3::splat(area)) - area * 0.5;
            if !self.in_cone(d.flat(), 2.) || d.length_squared() < 0.84 {
                continue;
            }
            d.x += (t * 1.57 + i as f32).sin() * 0.37;
            let p = self.cam.eye + d;
            if let Some((origin, right)) = self.tomb {
                let delta = p - origin;
                let x = right.dot(delta.flat()).abs();
                let z = right.perp_dot(delta.flat());
                if delta.y < LID
                    && ((10. ..32.).contains(&z) && x <= 8. || (32. ..82.).contains(&z) && x <= 25.)
                {
                    continue;
                }
            }
            if self.roofs.iter().any(|&(center, right)| {
                let delta = p - center;
                let x = right.dot(delta.flat()).abs();
                x < 5.2 && right.perp_dot(delta.flat()).abs() < 5.3 && delta.y < 8.84 - x * 0.69
            }) {
                continue;
            }
            let s = if i < 520 { 0.017 } else { 0.034 };
            let opacity = 0.57 * (1. - smooth(0.3, 0.5, d.abs().max_element() / area));
            let flake = vec3(0.91, 0.98, 1.);
            let soot = if i % 7 == 0 { vec3(5.1, 0.82, 0.09) } else { vec3(0.021, 0.016, 0.014) };
            let col = flake.lerp(soot, ash);
            self.sprite(p, vec2(s, s * 1.71), col.extend(opacity), 1.1, 0.42 + storm * 0.68, false);
        }
    }
}
