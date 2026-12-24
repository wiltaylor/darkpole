//! Batched triangle drawing in a resolution-independent reference frame.
//! Text and the relief map share one pass with vector symbols and gradients.
use crate::{math::*, render::gpu, world::*};
use bytemuck::{Pod, Zeroable};
use glam::{Vec2, Vec4, vec2, vec3};
use std::{collections::HashMap, f32::consts::TAU};
use wgpu as g;

const ATLAS: usize = 2048;
type GlyphMap = HashMap<(Face, char), Glyph>;
pub type Color = u32;
pub const IVORY: Color = 0xf1e9d9ff;
pub const SILVER: Color = 0xbbc6ccff;
pub const GREY: Color = 0x849097ff;
pub const GOLD: Color = 0xd7ad70ff;
pub const FAINT: Color = 0xa69b897d;
pub const DARK: Color = 0x0b0f14ff;
pub const INK: Color = 0x05070bff;
pub const RED: Color = 0xe65443ff;
pub const WINE: Color = 0x9d1e22ff;
pub const TEAL: Color = 0x6fd0c0ff;
pub const ICE: Color = 0xaad9eeff;
pub const PURE: Color = 0xffffffff;
pub fn alpha(c: Color, a: f32) -> Color {
    c & 0xffffff00 | (((c & 255) as f32 * a.clamp(0., 1.)) as u32)
}
fn rgba(c: Color) -> Vec4 {
    Vec4::from_array(c.to_be_bytes().map(|b| b as f32 / 255.))
}
#[derive(Clone, Copy, Hash, PartialEq, Eq)]
pub enum Face {
    Body,
    Bold,
    Serif,
    Display,
}
use Face::*;
#[derive(Clone, Copy)]
struct Glyph {
    uv: Vec2,
    duv: Vec2,
    off: Vec2,
    size: Vec2,
    advance: f32,
}
fn atlas() -> (GlyphMap, Vec<u8>) {
    let mut glyphs = HashMap::new();
    let mut pixels = vec![0u8; ATLAS * ATLAS];
    let (mut x, mut y, mut bottom) = (2, 2, 0);
    for (face, data, size) in [
        (Body, include_bytes!("../../assets/fonts/FiraSansCondensed-Book.ttf").as_slice(), 33.),
        (Bold, include_bytes!("../../assets/fonts/FiraSansCondensed-Medium.ttf").as_slice(), 35.),
        (Serif, include_bytes!("../../assets/fonts/Cinzel.ttf").as_slice(), 66.),
        (Display, include_bytes!("../../assets/fonts/Cinzel.ttf").as_slice(), 156.),
    ] {
        let font =
            fontdue::Font::from_bytes(data, fontdue::FontSettings::default()).expect("Bundled UI typeface");
        for c in (' '..='~').chain("•·–—×÷…°∞←→↑↓’“”−".chars()) {
            if face == Display && !c.is_ascii_uppercase() && c != ' ' {
                continue;
            }
            let (m, bitmap) = font.rasterize(c, size);
            if x + m.width + 2 >= ATLAS {
                x = 2;
                y = bottom + 3;
            }
            assert!(y + m.height < ATLAS, "Font atlas too small");
            for j in 0..m.height {
                let start = (y + j) * ATLAS + x;
                pixels[start..start + m.width].copy_from_slice(&bitmap[j * m.width..(j + 1) * m.width]);
            }
            let extent = vec2(m.width as f32, m.height as f32);
            let baseline = match face {
                Serif | Display => 0.36,
                _ => 0.337,
            };
            glyphs.insert(
                (face, c),
                Glyph {
                    uv: vec2(x as f32, y as f32) / ATLAS as f32,
                    duv: extent / ATLAS as f32,
                    off: vec2(m.xmin as f32 / size, baseline - (m.height as f32 + m.ymin as f32) / size),
                    size: extent / size,
                    advance: m.advance_width / size,
                },
            );
            x += m.width + 4;
            bottom = bottom.max(y + m.height);
        }
    }
    (glyphs, pixels)
}
fn chart(w: &World, n: usize) -> Vec<u8> {
    let mut data = Vec::with_capacity(n * n * 4);
    let mut rng = Rng::new(215);
    for j in 0..n * n {
        let uv = vec2((j % n) as f32, (j / n) as f32) / n as f32;
        let p = (uv - 0.5) * 2. * LIMIT;
        let h = w.height(p);
        let slope = w.terrain.slope(p);
        let n = (-slope).at(1.).normalize();
        let light = n.dot(vec3(-0.58, 0.66, -0.51));
        let mask = w.terrain.features(p);
        let tone = (h * 0.00198 + light * 0.49).clamp(0., 1.);
        let district = rgba(super::biomes::swatch(Biome::at(p))).truncate();
        let paper = vec3(88., 105., 111.).lerp(district * 145., 0.64);
        let mut color = (vec3(9., 15., 21.) + district * 16.).lerp(paper, tone);
        let contour = (h / 18.).fract();
        if contour < 0.082 {
            color *= 0.66;
        }
        let brush = noise(p * 0.006);
        if brush > 0.67 && region(p) == 0 {
            color *= vec3(0.61, 0.79, 0.73);
        }
        color = color.lerp(vec3(38., 72., 91.), mask.y);
        color = color.lerp(vec3(181., 160., 121.), mask.x * 0.8);
        let grain = rng.range(-4., 4.);
        let rgb = (color + grain).as_uvec3();
        data.extend([rgb.x as u8, rgb.y as u8, rgb.z as u8, 255]);
    }
    data
}

#[derive(Clone, Copy, Pod, Zeroable)]
#[repr(C)]
struct Vertex {
    pos: Vec2,
    uv: Vec2,
    color: Vec4,
    mode: u32,
    _pad: [u32; 3],
}
pub struct Canvas {
    pipeline: g::RenderPipeline,
    group: g::BindGroup,
    stream: gpu::Stream,
    glyphs: GlyphMap,
    triangles: Vec<Vertex>,
    pub screen: Vec2,
    pub scale: f32,
    pub origin: Vec2,
}
impl Canvas {
    pub fn new(gpu: &crate::render::Renderer, w: &World) -> Self {
        let (d, q) = (&gpu.device, &gpu.queue);
        let (glyphs, bitmap) = atlas();
        let n = ATLAS as u32;
        let tex = gpu::texture(
            d,
            n,
            n,
            g::TextureFormat::R8Unorm,
            g::TextureUsages::TEXTURE_BINDING | g::TextureUsages::COPY_DST,
        );
        q.write_texture(
            tex.as_image_copy(),
            &bitmap,
            g::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(n), rows_per_image: Some(n) },
            tex.size(),
        );
        let font = tex.create_view(&Default::default());
        let map = gpu::upload_rgba(d, q, 1536, 1536, &chart(w, 1536));
        let sampler = d.create_sampler(&g::SamplerDescriptor {
            min_filter: g::FilterMode::Linear,
            mag_filter: g::FilterMode::Linear,
            ..Default::default()
        });
        let sh = gpu::shader(d, "Letterpress", include_str!("draw.wgsl"));
        let buffer = g::VertexBufferLayout {
            array_stride: size_of::<Vertex>() as _,
            step_mode: g::VertexStepMode::Vertex,
            attributes: &g::vertex_attr_array![0=>Float32x2,1=>Float32x2,2=>Float32x4,3=>Uint32],
        };
        let pipeline = gpu::Program {
            vertex: "vertex",
            fragment: if gpu.format.is_srgb() { "fragment" } else { "display_linear" },
            buffers: &[buffer],
            format: gpu.format,
            blend: Some(g::BlendState::ALPHA_BLENDING),
            depth: None,
        }
        .build(d, &sh, None);
        use g::BindingResource::*;
        let group = gpu::group(
            d,
            &pipeline.get_bind_group_layout(0),
            &[TextureView(&font), TextureView(&map), Sampler(&sampler)],
        );
        Self {
            pipeline,
            group,
            stream: gpu::Stream::new(d, g::BufferUsages::VERTEX),
            glyphs,
            triangles: vec![],
            screen: Vec2::ZERO,
            scale: 1.,
            origin: Vec2::ZERO,
        }
    }
    pub fn begin(&mut self, w: u32, h: u32) {
        self.scale = (w as f32 / 1600.).min(h as f32 / 900.);
        self.screen = vec2(w as f32, h as f32) / self.scale;
        self.origin = (self.screen - vec2(1600., 900.)) * 0.5;
        self.triangles.clear();
    }
    pub fn to_ui(&self, p: Vec2) -> Vec2 {
        p / self.scale - self.origin
    }
    /// Offset one group of drawings without changing subsequent projections.
    pub fn translated(&mut self, offset: Vec2, draw: impl FnOnce(&mut Self)) {
        let origin = self.origin;
        self.origin += offset;
        draw(self);
        self.origin = origin;
    }
    pub fn flush(
        &mut self,
        encoder: &mut g::CommandEncoder,
        view: &g::TextureView,
        d: &g::Device,
        q: &g::Queue,
    ) {
        self.stream.upload(d, q, &self.triangles);
        let mut pass = encoder.begin_render_pass(&g::RenderPassDescriptor {
            label: Some("Field journal"),
            color_attachments: &[gpu::attachment(view, false)],
            ..Default::default()
        });
        pass.set_pipeline(&self.pipeline);
        pass.set_bind_group(0, &self.group, &[]);
        pass.set_vertex_buffer(0, self.stream.slice());
        pass.draw(0..self.triangles.len() as u32, 0..1);
    }
    fn vertex(&mut self, p: Vec2, uv: Vec2, c: Color, mode: u32) {
        self.triangles.push(Vertex {
            pos: (p + self.origin) / self.screen,
            uv,
            color: rgba(c),
            mode,
            _pad: [0; 3],
        });
    }
    fn quad_uv(&mut self, p: Vec2, size: Vec2, uv: Vec2, span: Vec2, colors: [Color; 4], mode: u32) {
        let q = [Vec2::ZERO, Vec2::X, Vec2::ONE, Vec2::Y];
        for i in [0, 1, 2, 0, 2, 3] {
            self.vertex(p + q[i] * size, uv + q[i] * span, colors[i], mode);
        }
    }
    pub fn rect(&mut self, x: f32, y: f32, w: f32, h: f32, c: Color) {
        self.quad_uv(vec2(x, y), vec2(w, h), Vec2::ZERO, Vec2::ZERO, [c; 4], 0);
    }
    pub fn paper(&mut self, x: f32, y: f32, w: f32, h: f32, c: Color) {
        self.quad_uv(vec2(x, y), vec2(w, h), Vec2::ZERO, Vec2::ZERO, [c; 4], 4);
    }
    pub fn fade(&mut self, p: Vec2, size: Vec2, a: Color, b: Color, horizontal: bool) {
        self.quad_uv(p, size, Vec2::ZERO, Vec2::ZERO, if horizontal { [a, b, b, a] } else { [a, a, b, b] }, 0);
    }
    pub fn fill(&mut self, c: Color) {
        self.rect(-self.origin.x, -self.origin.y, self.screen.x, self.screen.y, c)
    }
    pub fn outline(&mut self, x: f32, y: f32, w: f32, h: f32, c: Color) {
        self.rect(x, y, w, 1.1, c);
        self.rect(x, y + h - 1.1, w, 1.1, c);
        self.rect(x, y, 1.1, h, c);
        self.rect(x + w - 1.1, y, 1.1, h, c);
    }
    pub fn map(&mut self, p: Vec2, size: Vec2, uv: Vec2, span: Vec2) {
        self.quad_uv(p, size, uv, span, [PURE; 4], 2);
    }
    pub fn radar(&mut self, p: Vec2, r: f32, uv: Vec2, span: f32) {
        for i in 0..64 {
            for q in [Vec2::ZERO, heading(i as f32 * TAU / 64.), heading((i + 1) as f32 * TAU / 64.)] {
                self.vertex(p + q * r, uv + q * span, PURE, 2);
            }
        }
    }
    pub fn tri(&mut self, a: Vec2, b: Vec2, c: Vec2, color: Color) {
        for p in [a, b, c] {
            self.vertex(p, Vec2::ZERO, color, 0);
        }
    }
    pub fn line(&mut self, a: Vec2, b: Vec2, width: f32, c: Color) {
        let dir = (b - a).normalize_or_zero().perp() * width * 0.5;
        self.tri(a - dir, b - dir, b + dir, c);
        self.tri(a - dir, b + dir, a + dir, c);
    }
    pub fn edge(&mut self, x: f32, y: f32, len: f32, c: Color) {
        self.rect(x, y, len, 1.16, c);
    }
    pub fn disk(&mut self, p: Vec2, r: f32, c: Color) {
        let n = (r * 1.7).clamp(9., 56.) as usize;
        for i in 0..n {
            let a = i as f32 * TAU / n as f32;
            self.tri(p, p + heading(a) * r, p + heading(a + TAU / n as f32) * r, c);
        }
    }
    pub fn ring(&mut self, p: Vec2, r: f32, width: f32, c: Color) {
        let n = (r * 1.45).clamp(12., 128.) as usize;
        for i in 0..n {
            let a = i as f32 * TAU / n as f32;
            self.line(p + heading(a) * r, p + heading(a + TAU / n as f32) * r, width, c);
        }
    }
    pub fn diamond(&mut self, p: Vec2, r: f32, c: Color) {
        let x = Vec2::X * r;
        let y = Vec2::Y * r;
        self.tri(p - x, p - y, p + x, c);
        self.tri(p - x, p + y, p + x, c);
    }
    pub fn rhombus(&mut self, p: Vec2, r: f32, w: f32, c: Color) {
        let q = [p - Vec2::Y * r, p + Vec2::X * r, p + Vec2::Y * r, p - Vec2::X * r];
        for i in 0..4 {
            self.line(q[i], q[(i + 1) % 4], w, c);
        }
    }
    fn glyph(&self, face: Face, c: char) -> Glyph {
        self.glyphs.get(&(face, c)).copied().unwrap_or(self.glyphs[&(face, ' ')])
    }
    pub fn width(&self, s: &str, face: Face, size: f32, spacing: f32) -> f32 {
        (s.chars().map(|c| self.glyph(face, c).advance * size + spacing).sum::<f32>() - spacing).max(0.)
    }
    pub fn print(&mut self, mut p: Vec2, s: &str, face: Face, size: f32, spacing: f32, c: Color) {
        for ch in s.chars() {
            let g = self.glyph(face, ch);
            if g.size.x > 0. {
                let point = ((p + self.origin + g.off * size) * self.scale).round() / self.scale - self.origin;
                self.quad_uv(point, g.size * size, g.uv, g.duv, [c; 4], if face == Display { 3 } else { 1 });
            }
            p.x += g.advance * size + spacing;
        }
    }
    pub fn text(&mut self, x: f32, y: f32, s: &str, size: f32, c: Color) {
        self.print(vec2(x, y), s, Body, size, 0., c)
    }
    pub fn bold(&mut self, x: f32, y: f32, s: &str, size: f32, c: Color) {
        self.print(vec2(x, y), s, Bold, size, 0., c)
    }
    pub fn label(&mut self, x: f32, y: f32, s: &str, size: f32, c: Color) {
        self.print(vec2(x, y), s, Bold, size, 2.14, c)
    }
    pub fn heading(&mut self, x: f32, y: f32, s: &str, size: f32, c: Color) {
        self.print(vec2(x, y), s, Serif, size, 0.48, c)
    }
    pub fn center(&mut self, x: f32, y: f32, s: &str, size: f32, c: Color) {
        self.bold(x - self.width(s, Bold, size, 0.) * 0.5, y, s, size, c);
    }
    pub fn center_label(&mut self, x: f32, y: f32, s: &str, size: f32, c: Color) {
        self.label(x - self.width(s, Bold, size, 2.14) * 0.5, y, s, size, c);
    }
    pub fn title(&mut self, x: f32, y: f32, s: &str, size: f32, c: Color) {
        self.heading(x - self.width(s, Serif, size, 0.48) * 0.5, y, s, size, c);
    }
    pub fn right(&mut self, x: f32, y: f32, s: &str, size: f32, c: Color) {
        self.bold(x - self.width(s, Bold, size, 0.), y, s, size, c);
    }
    pub fn wrapped(&mut self, x: f32, mut y: f32, s: &str, size: f32, w: f32, c: Color) -> f32 {
        let mut line = String::new();
        for word in s.split_whitespace() {
            if !line.is_empty() && self.width(&format!("{line} {word}"), Body, size, 0.) > w {
                self.text(x, y, &line, size, c);
                y += size * 1.26;
                line.clear();
            }
            if !line.is_empty() {
                line.push(' ');
            }
            line.push_str(word);
        }
        self.text(x, y, &line, size, c);
        y + size * 1.26
    }
    pub fn key(&mut self, x: f32, y: f32, s: &str, c: Color) -> f32 {
        let width = (self.width(s, Bold, 17., 0.) + 17.).max(26.);
        self.rect(x, y - 12.5, width, 25., alpha(INK, 0.84));
        self.outline(x, y - 12.5, width, 25., alpha(c, 0.71));
        self.center(x + width * 0.5, y, s, 17., c);
        width
    }
}
