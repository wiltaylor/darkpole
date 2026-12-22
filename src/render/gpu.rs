use super::{
    land::Land,
    mesh::*,
    models::model,
    scene::{Batch, Globals, Instance, Scene, Sprite},
};
use crate::math::*;
use crate::world::World;
use bytemuck::Pod;
use glam::{Mat4, Vec4, vec2};
use std::{collections::HashMap, ops::Range};
use wgpu::{self as g, BufferUsages as Bu, TextureFormat as Format, TextureUsages as Tu, util::DeviceExt};

const DEPTH: Format = Format::Depth32Float;
const HDR: Format = Format::Rgba16Float;
const SHADOW: u32 = 2048;

pub fn buffer<T: Pod>(d: &g::Device, data: &[T], usage: Bu) -> g::Buffer {
    d.create_buffer_init(&g::util::BufferInitDescriptor {
        label: None,
        contents: bytemuck::cast_slice(data),
        usage,
    })
}
pub struct Stream(g::Buffer);
impl Stream {
    pub fn new(d: &g::Device, usage: Bu) -> Self {
        Self(d.create_buffer(&g::BufferDescriptor {
            label: None,
            size: 1024,
            usage: usage | Bu::COPY_DST,
            mapped_at_creation: false,
        }))
    }
    pub fn upload<T: Pod>(&mut self, d: &g::Device, q: &g::Queue, v: &[T]) {
        let bytes = bytemuck::cast_slice(v);
        if bytes.len() as u64 > self.0.size() {
            self.0 = d.create_buffer(&g::BufferDescriptor {
                label: None,
                size: bytes.len().next_power_of_two() as u64,
                usage: self.0.usage(),
                mapped_at_creation: false,
            });
        }
        if !bytes.is_empty() {
            q.write_buffer(&self.0, 0, bytes);
        }
    }
    pub fn slice(&self) -> g::BufferSlice<'_> {
        self.0.slice(..)
    }
}
struct StaticMesh {
    v: g::Buffer,
    i: g::Buffer,
    count: u32,
}
impl StaticMesh {
    fn new(d: &g::Device, mesh: Mesh) -> Self {
        Self {
            v: buffer(d, &mesh.v, Bu::VERTEX),
            i: buffer(d, &mesh.idx, Bu::INDEX),
            count: mesh.idx.len() as u32,
        }
    }
}
struct LiveMesh {
    v: Stream,
    i: Stream,
    count: u32,
}
impl LiveMesh {
    fn new(d: &g::Device) -> Self {
        Self { v: Stream::new(d, Bu::VERTEX), i: Stream::new(d, Bu::INDEX), count: 0 }
    }
    fn upload(&mut self, d: &g::Device, q: &g::Queue, m: &Mesh) {
        self.v.upload(d, q, &m.v);
        self.i.upload(d, q, &m.idx);
        self.count = m.idx.len() as u32;
    }
    fn draw(&self, pass: &mut g::RenderPass) {
        if self.count == 0 {
            return;
        }
        pass.set_vertex_buffer(0, self.v.slice());
        pass.set_index_buffer(self.i.slice(), g::IndexFormat::Uint32);
        pass.draw_indexed(0..self.count, 0, 0..1);
    }
}

pub fn texture(d: &g::Device, w: u32, h: u32, format: Format, usage: Tu) -> g::Texture {
    d.create_texture(&g::TextureDescriptor {
        label: None,
        size: g::Extent3d { width: w, height: h, depth_or_array_layers: 1 },
        mip_level_count: 1,
        sample_count: 1,
        dimension: g::TextureDimension::D2,
        format,
        usage,
        view_formats: &[],
    })
}
pub fn upload_rgba(d: &g::Device, q: &g::Queue, w: u32, h: u32, data: &[u8]) -> g::TextureView {
    let tex = texture(d, w, h, Format::Rgba8Unorm, Tu::TEXTURE_BINDING | Tu::COPY_DST);
    q.write_texture(
        tex.as_image_copy(),
        data,
        g::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(w * 4), rows_per_image: Some(h) },
        tex.size(),
    );
    tex.create_view(&Default::default())
}
fn noise_map(d: &g::Device, q: &g::Queue) -> g::TextureView {
    let n = 512;
    let mut data = Vec::with_capacity(n * n * 4);
    let mut rng = Rng::new(0xd00d);
    for i in 0..n * n {
        let p = vec2((i % n) as f32, (i / n) as f32) / n as f32;
        let mut val = 0.;
        for k in 2..9 {
            let scale = (1 << k) as f32;
            let q = p * scale;
            let a = mix(noise(q), noise(q - vec2(scale, 0.)), p.x);
            let b = mix(noise(q - vec2(0., scale)), noise(q - scale), p.x);
            val += mix(a, b, p.y) * 0.376 * 0.65f32.powi(k - 2);
        }
        data.extend([
            (val * 255.) as u8,
            (rng.unit() * 255.) as u8,
            (rng.unit() * 255.) as u8,
            (rng.unit() * 255.) as u8,
        ]);
    }
    upload_rgba(d, q, n as u32, n as u32, &data)
}

pub fn shader(d: &g::Device, label: &str, source: &str) -> g::ShaderModule {
    d.create_shader_module(g::ShaderModuleDescriptor {
        label: Some(label),
        source: g::ShaderSource::Wgsl(source.into()),
    })
}
pub fn group(d: &g::Device, layout: &g::BindGroupLayout, resources: &[g::BindingResource]) -> g::BindGroup {
    let entries: Vec<_> = resources
        .iter()
        .enumerate()
        .map(|(i, r)| g::BindGroupEntry { binding: i as u32, resource: r.clone() })
        .collect();
    d.create_bind_group(&g::BindGroupDescriptor { label: None, layout, entries: &entries })
}
pub fn attachment(view: &g::TextureView, clear: bool) -> Option<g::RenderPassColorAttachment<'_>> {
    Some(g::RenderPassColorAttachment {
        view,
        depth_slice: None,
        resolve_target: None,
        ops: g::Operations {
            load: if clear { g::LoadOp::Clear(g::Color::BLACK) } else { g::LoadOp::Load },
            store: g::StoreOp::Store,
        },
    })
}
fn depth(view: &g::TextureView) -> Option<g::RenderPassDepthStencilAttachment<'_>> {
    Some(g::RenderPassDepthStencilAttachment {
        view,
        depth_ops: Some(g::Operations { load: g::LoadOp::Clear(1.), store: g::StoreOp::Store }),
        stencil_ops: None,
    })
}

pub struct Program<'a> {
    pub vertex: &'a str,
    pub fragment: &'a str,
    pub buffers: &'a [g::VertexBufferLayout<'a>],
    pub format: Format,
    pub blend: Option<g::BlendState>,
    pub depth: Option<bool>,
}
impl Program<'_> {
    pub fn build(
        &self,
        d: &g::Device,
        sh: &g::ShaderModule,
        layout: Option<&g::PipelineLayout>,
    ) -> g::RenderPipeline {
        let targets = [Some(g::ColorTargetState {
            format: self.format,
            blend: self.blend,
            // Translucent particles blend over the HDR scene without
            // disturbing linear depth, stored in the fourth component.
            write_mask: if self.format == HDR && self.blend.is_some() {
                g::ColorWrites::COLOR
            } else {
                g::ColorWrites::ALL
            },
        })];
        d.create_render_pipeline(&g::RenderPipelineDescriptor {
            label: Some(self.vertex),
            layout,
            vertex: g::VertexState {
                module: sh,
                entry_point: Some(self.vertex),
                compilation_options: Default::default(),
                buffers: self.buffers,
            },
            fragment: (!self.fragment.is_empty()).then_some(g::FragmentState {
                module: sh,
                entry_point: Some(self.fragment),
                compilation_options: Default::default(),
                targets: &targets,
            }),
            primitive: g::PrimitiveState::default(),
            depth_stencil: self.depth.map(|write| g::DepthStencilState {
                format: DEPTH,
                depth_write_enabled: Some(write),
                depth_compare: Some(g::CompareFunction::LessEqual),
                stencil: Default::default(),
                bias: if self.fragment.is_empty() {
                    g::DepthBiasState { constant: 2, slope_scale: 1.85, clamp: 0. }
                } else {
                    Default::default()
                },
            }),
            multisample: Default::default(),
            multiview_mask: None,
            cache: None,
        })
    }
}

fn layout(d: &g::Device, types: &[g::BindingType]) -> g::BindGroupLayout {
    let entries: Vec<_> = types
        .iter()
        .enumerate()
        .map(|(binding, ty)| g::BindGroupLayoutEntry {
            binding: binding as u32,
            ty: *ty,
            count: None,
            visibility: g::ShaderStages::VERTEX_FRAGMENT,
        })
        .collect();
    d.create_bind_group_layout(&g::BindGroupLayoutDescriptor { label: None, entries: &entries })
}
fn pipeline_layout(d: &g::Device, layouts: &[Option<&g::BindGroupLayout>]) -> g::PipelineLayout {
    d.create_pipeline_layout(&g::PipelineLayoutDescriptor {
        label: None,
        bind_group_layouts: layouts,
        immediate_size: 0,
    })
}
fn tex_binding(depth: bool) -> g::BindingType {
    g::BindingType::Texture {
        sample_type: if depth {
            g::TextureSampleType::Depth
        } else {
            g::TextureSampleType::Float { filterable: true }
        },
        view_dimension: g::TextureViewDimension::D2,
        multisampled: false,
    }
}
fn target(d: &g::Device, w: u32, h: u32, f: Format) -> g::TextureView {
    texture(d, w, h, f, Tu::RENDER_ATTACHMENT | Tu::TEXTURE_BINDING).create_view(&Default::default())
}
// Rasterize the world at the selected scale. The post pass samples these
// textures at the full output resolution before the sharp UI is overlaid.
struct Targets {
    width: u32,
    height: u32,
    hdr: g::TextureView,
    depth: g::TextureView,
    bloom: g::TextureView,
    bloom_input: g::BindGroup,
    post_input: g::BindGroup,
}
impl Targets {
    fn new(
        d: &g::Device,
        w: u32,
        h: u32,
        percent: u32,
        bloom: &g::RenderPipeline,
        post: &g::RenderPipeline,
    ) -> Self {
        let scale = |n: u32| ((n * percent.clamp(50, 100) + 50) / 100).max(1);
        let (w, h) = (scale(w), scale(h));
        use g::BindingResource::*;
        let hdr = target(d, w, h, HDR);
        let depth = texture(d, w, h, DEPTH, Tu::RENDER_ATTACHMENT).create_view(&Default::default());
        let glow = target(d, (w / 4).max(1), (h / 4).max(1), HDR);
        let sampler = d.create_sampler(&g::SamplerDescriptor {
            mag_filter: g::FilterMode::Linear,
            min_filter: g::FilterMode::Linear,
            ..Default::default()
        });
        let bloom_input = group(d, &bloom.get_bind_group_layout(1), &[TextureView(&hdr), Sampler(&sampler)]);
        let post_input = group(
            d,
            &post.get_bind_group_layout(1),
            &[TextureView(&hdr), Sampler(&sampler), TextureView(&glow)],
        );
        Self { width: w, height: h, hdr, depth, bloom: glow, bloom_input, post_input }
    }
}

pub struct Renderer {
    pub webgl: bool,
    pub device: g::Device,
    pub queue: g::Queue,
    pub format: Format,
    surface: Option<(g::Surface<'static>, g::SurfaceConfiguration)>,
    pub w: u32,
    pub h: u32,
    globals: g::Buffer,
    global_group: g::BindGroup,
    surface_group: g::BindGroup,
    percent: u32,
    targets: Targets,
    shadowmap: g::TextureView,
    shadow: g::RenderPipeline,
    world: g::RenderPipeline,
    gun: g::RenderPipeline,
    sky: g::RenderPipeline,
    sprites: g::RenderPipeline,
    bloom: g::RenderPipeline,
    post: g::RenderPipeline,
    batches: Vec<(Batch, Range<u32>, u32)>,
    meshes: HashMap<Batch, StaticMesh>,
    instances: Stream,
    particles: Stream,
    land: Land,
    moving: LiveMesh,
    weapon: LiveMesh,
}

#[cfg(target_arch = "wasm32")]
async fn open_device(
    instance: &g::Instance,
    surface: Option<&g::Surface<'_>>,
) -> Result<(g::Adapter, g::Device, g::Queue), String> {
    let adapter = instance
        .request_adapter(&g::RequestAdapterOptions {
            power_preference: g::PowerPreference::HighPerformance,
            compatible_surface: surface,
            ..Default::default()
        })
        .await
        .map_err(|e| format!("No browser graphics adapter available. {e}"))?;
    let mut desc = g::DeviceDescriptor::default();
    if adapter.get_info().backend == g::Backend::Gl {
        desc.required_limits = g::Limits::downlevel_webgl2_defaults()
            .using_resolution(adapter.limits())
            .using_alignment(adapter.limits());
    }
    let (device, queue) = adapter.request_device(&desc).await.map_err(|e| e.to_string())?;
    Ok((adapter, device, queue))
}

// Hybrid laptops can advertise a preferred GPU even while its driver is
// unavailable. Only enumerate alternatives if opening that device fails.
#[cfg(not(target_arch = "wasm32"))]
async fn open_device(
    instance: &g::Instance,
    surface: Option<&g::Surface<'_>>,
) -> Result<(g::Adapter, g::Device, g::Queue), String> {
    let preferred = instance
        .request_adapter(&g::RequestAdapterOptions {
            power_preference: g::PowerPreference::HighPerformance,
            force_fallback_adapter: false,
            compatible_surface: surface,
        })
        .await
        .map_err(|e| format!("No compatible graphics adapter found. Check your graphics driver.\n{e}"))?;
    let desc = g::DeviceDescriptor::default();
    let first = preferred.get_info();
    let problem = |info: &g::AdapterInfo, error| format!("{} ({:?}) — {error}", info.name, info.backend);
    let mut errors = match preferred.request_device(&desc).await {
        Ok((device, queue)) => return Ok((preferred, device, queue)),
        Err(e) => vec![problem(&first, e)],
    };
    let mut alternatives = instance.enumerate_adapters(g::Backends::all()).await;
    alternatives.sort_by_key(|a| a.get_info().device_type == g::DeviceType::Cpu);
    for adapter in alternatives {
        let info = adapter.get_info();
        if info == first || surface.is_some_and(|s| !adapter.is_surface_supported(s)) {
            continue;
        }
        match adapter.request_device(&desc).await {
            Ok((device, queue)) => {
                eprintln!("Using a different graphics adapter after {}", errors.join("\n"));
                return Ok((adapter, device, queue));
            }
            Err(e) => errors.push(problem(&info, e)),
        }
    }
    Err(format!(
        "Could not start the graphics device. Check the driver and remove any WGPU_BACKEND override.\n{}",
        errors.join("\n")
    ))
}

impl Renderer {
    pub async fn new(
        #[cfg(not(target_arch = "wasm32"))] window: Option<std::sync::Arc<winit::window::Window>>,
        #[cfg(target_arch = "wasm32")] browser: (web_sys::HtmlCanvasElement, bool),
        world: &World,
        w: u32,
        h: u32,
        percent: u32,
    ) -> Result<Self, String> {
        #[cfg(not(target_arch = "wasm32"))]
        let instance = g::Instance::new(g::InstanceDescriptor::new_without_display_handle().with_env());
        #[cfg(target_arch = "wasm32")]
        let (instance, window) = {
            #[derive(Debug)]
            struct WebDisplay;
            impl g::rwh::HasDisplayHandle for WebDisplay {
                fn display_handle(&self) -> Result<g::rwh::DisplayHandle<'_>, g::rwh::HandleError> {
                    Ok(g::rwh::DisplayHandle::web())
                }
            }
            let mut desc = g::InstanceDescriptor::new_with_display_handle(Box::new(WebDisplay));
            desc.backends =
                if browser.1 { g::Backends::GL } else { g::Backends::BROWSER_WEBGPU | g::Backends::GL };
            (g::util::new_instance_with_webgpu_detection(desc).await, Some(g::SurfaceTarget::Canvas(browser.0)))
        };
        let surface = window.map(|win| instance.create_surface(win)).transpose().map_err(|e| e.to_string())?;
        let (adapter, d, q) = open_device(&instance, surface.as_ref()).await?;
        let webgl = cfg!(target_arch = "wasm32") && adapter.get_info().backend == g::Backend::Gl;
        eprintln!("Darkpole  |  {}  |  {:?}", adapter.get_info().name, adapter.get_info().backend);
        let mut format = Format::Rgba8UnormSrgb;
        let surface = if let Some(s) = surface {
            let mut config =
                s.get_default_config(&adapter, w, h).ok_or("Could not configure a presentation surface")?;
            format =
                s.get_capabilities(&adapter).formats.into_iter().find(Format::is_srgb).unwrap_or(config.format);
            config.format = format;
            config.present_mode = g::PresentMode::AutoVsync;
            s.configure(&d, &config);
            Some((s, config))
        } else {
            None
        };
        let globals = d.create_buffer(&g::BufferDescriptor {
            label: Some("globals"),
            size: size_of::<Globals>() as u64,
            usage: Bu::UNIFORM | Bu::COPY_DST,
            mapped_at_creation: false,
        });
        let globals_layout = layout(
            &d,
            &[g::BindingType::Buffer {
                ty: g::BufferBindingType::Uniform,
                has_dynamic_offset: false,
                min_binding_size: None,
            }],
        );
        let global_group = group(&d, &globals_layout, &[globals.as_entire_binding()]);
        let world_layout = layout(
            &d,
            &[
                tex_binding(true),
                g::BindingType::Sampler(g::SamplerBindingType::Comparison),
                tex_binding(false),
                g::BindingType::Sampler(g::SamplerBindingType::Filtering),
            ],
        );
        let shadowmap = target(&d, SHADOW, SHADOW, DEPTH);
        let noise = noise_map(&d, &q);
        let shadow_sampler = d.create_sampler(&g::SamplerDescriptor {
            compare: Some(g::CompareFunction::LessEqual),
            mag_filter: g::FilterMode::Linear,
            min_filter: g::FilterMode::Linear,
            ..Default::default()
        });
        let noise_sampler = d.create_sampler(&g::SamplerDescriptor {
            address_mode_u: g::AddressMode::Repeat,
            address_mode_v: g::AddressMode::Repeat,
            mag_filter: g::FilterMode::Linear,
            min_filter: g::FilterMode::Linear,
            ..Default::default()
        });
        use g::BindingResource::*;
        let surface_group = group(
            &d,
            &world_layout,
            &[TextureView(&shadowmap), Sampler(&shadow_sampler), TextureView(&noise), Sampler(&noise_sampler)],
        );
        let base = pipeline_layout(&d, &[Some(&globals_layout)]);
        let objects = pipeline_layout(&d, &[Some(&globals_layout), Some(&world_layout)]);
        let screen_layout =
            layout(&d, &[tex_binding(false), g::BindingType::Sampler(g::SamplerBindingType::Filtering)]);
        let post_layout = layout(
            &d,
            &[
                tex_binding(false),
                g::BindingType::Sampler(g::SamplerBindingType::Filtering),
                tex_binding(false),
            ],
        );
        let blur_layout = pipeline_layout(&d, &[Some(&globals_layout), Some(&screen_layout)]);
        let finish = pipeline_layout(&d, &[Some(&globals_layout), Some(&post_layout)]);
        let sh = shader(&d, "Polar night", concat!(include_str!("common.wgsl"), include_str!("world.wgsl")));
        let fx = shader(&d, "Film", concat!(include_str!("common.wgsl"), include_str!("post.wgsl")));
        let inputs = [Vertex::layout(), Instance::layout()];
        let main = Program {
            vertex: "vs_main",
            fragment: "fs_main",
            format: HDR,
            depth: Some(true),
            blend: None,
            buffers: &inputs,
        };
        let geometry = main.build(&d, &sh, Some(&objects));
        let gun = Program { vertex: "vs_gun", ..main }.build(&d, &sh, Some(&objects));
        let shadow = Program { vertex: "vs_shadow", fragment: "", ..main }.build(&d, &sh, Some(&base));
        let sky = Program { vertex: "vs_full", fragment: "fs_sky", depth: Some(false), buffers: &[], ..main }
            .build(&d, &sh, Some(&objects));
        let sprites = Program {
            vertex: "vs_particle",
            fragment: "fs_particle",
            depth: Some(false),
            blend: Some(g::BlendState::PREMULTIPLIED_ALPHA_BLENDING),
            buffers: &[Sprite::layout()],
            ..main
        }
        .build(&d, &sh, Some(&base));
        let bloom = Program { vertex: "vs_full", fragment: "fs_bloom", depth: None, buffers: &[], ..main }
            .build(&d, &fx, Some(&blur_layout));
        let post = Program {
            vertex: "vs_full",
            fragment: if format.is_srgb() { "fs_post" } else { "fs_unorm" },
            format,
            depth: None,
            buffers: &[],
            ..main
        }
        .build(&d, &fx, Some(&finish));
        let targets = Targets::new(&d, w, h, percent, &bloom, &post);
        let land = Land::bake(&d, &world.terrain);
        Ok(Self {
            webgl,
            surface,
            format,
            w,
            h,
            percent,
            globals,
            global_group,
            surface_group,
            targets,
            shadowmap,
            shadow,
            world: geometry,
            gun,
            sky,
            sprites,
            bloom,
            post,
            batches: vec![],
            meshes: HashMap::new(),
            instances: Stream::new(&d, Bu::VERTEX),
            particles: Stream::new(&d, Bu::VERTEX),
            land,
            moving: LiveMesh::new(&d),
            weapon: LiveMesh::new(&d),
            device: d,
            queue: q,
        })
    }
    pub fn resize(&mut self, w: u32, h: u32) {
        if w == 0 || h == 0 {
            return;
        }
        self.w = w;
        self.h = h;
        if let Some((s, c)) = &mut self.surface {
            c.width = w;
            c.height = h;
            s.configure(&self.device, c);
        }
        self.targets = Targets::new(&self.device, w, h, self.percent, &self.bloom, &self.post);
    }
    pub fn set_scale(&mut self, percent: u32) {
        if self.percent == percent {
            return;
        }
        self.percent = percent;
        self.targets = Targets::new(&self.device, self.w, self.h, percent, &self.bloom, &self.post);
    }
    fn prepare(&mut self, scene: &mut Scene) {
        let (d, q) = (&self.device, &self.queue);
        let globals = scene.globals(self.targets.width, self.targets.height);
        q.write_buffer(&self.globals, 0, bytemuck::bytes_of(&globals));
        let mut all = vec![Instance { model: Mat4::IDENTITY, tint: Vec4::ONE }];
        self.batches.clear();
        for (&key, batch) in &scene.objects {
            self.meshes.entry(key).or_insert_with(|| StaticMesh::new(d, model(key.0, key.1)));
            // Keep nearby shadow casters at the front of the same instance
            // range. A single pine beside the player used to send an entire
            // distant forest through the shadow pass as well.
            let start = all.len() as u32;
            let mut shadow_end = all.len();
            for &object in batch {
                let last = all.len();
                all.push(object);
                if object.model.w_axis.truncate().distance_squared(scene.cam.eye) < 158. * 158. {
                    all.swap(shadow_end, last);
                    shadow_end += 1;
                }
            }
            self.batches.push((key, start..all.len() as u32, shadow_end as u32));
        }
        self.instances.upload(d, q, &all);
        self.moving.upload(d, q, &scene.moving);
        self.weapon.upload(d, q, &scene.gun);
        self.particles.upload(d, q, &scene.sprites);
    }
    fn draw_geometry(&self, pass: &mut g::RenderPass, scene: &Scene, shadow: bool) {
        pass.set_bind_group(0, &self.global_group, &[]);
        pass.set_vertex_buffer(1, self.instances.slice());
        self.land.draw(pass, scene, shadow, self.webgl);
        for (key, range, shadow_end) in &self.batches {
            let end = if shadow { *shadow_end } else { range.end };
            if range.start == end {
                continue;
            }
            let m = &self.meshes[key];
            pass.set_vertex_buffer(0, m.v.slice(..));
            pass.set_index_buffer(m.i.slice(..), g::IndexFormat::Uint32);
            if self.webgl {
                // WebGL 2 lacks base instance. Rebase the vertex binding.
                let offset = range.start as u64 * size_of::<Instance>() as u64;
                pass.set_vertex_buffer(1, self.instances.0.slice(offset..));
                pass.draw_indexed(0..m.count, 0, 0..end - range.start);
            } else {
                pass.draw_indexed(0..m.count, 0, range.start..end);
            }
        }
        if self.webgl {
            pass.set_vertex_buffer(1, self.instances.slice());
        }
        self.moving.draw(pass);
    }
    fn encode(&self, encoder: &mut g::CommandEncoder, view: &g::TextureView, scene: &Scene) {
        {
            let mut pass = encoder.begin_render_pass(&g::RenderPassDescriptor {
                label: Some("Moon shadow"),
                depth_stencil_attachment: depth(&self.shadowmap),
                ..Default::default()
            });
            pass.set_pipeline(&self.shadow);
            self.draw_geometry(&mut pass, scene, true);
        }
        let t = &self.targets;
        {
            let mut pass = encoder.begin_render_pass(&g::RenderPassDescriptor {
                label: Some("Landscape"),
                color_attachments: &[attachment(&t.hdr, true)],
                depth_stencil_attachment: depth(&t.depth),
                ..Default::default()
            });
            pass.set_pipeline(&self.world);
            pass.set_bind_group(1, &self.surface_group, &[]);
            self.draw_geometry(&mut pass, scene, false);
            pass.set_pipeline(&self.sky);
            pass.draw(0..3, 0..1);
            pass.set_pipeline(&self.sprites);
            pass.set_bind_group(0, &self.global_group, &[]);
            pass.set_vertex_buffer(0, self.particles.slice());
            pass.draw(0..6, 0..scene.sprites.len() as u32);
            pass.set_pipeline(&self.gun);
            pass.set_bind_group(0, &self.global_group, &[]);
            pass.set_bind_group(1, &self.surface_group, &[]);
            pass.set_vertex_buffer(1, self.instances.slice());
            self.weapon.draw(&mut pass);
        }
        for (program, input, output) in
            [(&self.bloom, &t.bloom_input, &t.bloom), (&self.post, &t.post_input, view)]
        {
            let mut pass = encoder.begin_render_pass(&g::RenderPassDescriptor {
                label: Some("Film"),
                color_attachments: &[attachment(output, true)],
                ..Default::default()
            });
            pass.set_pipeline(program);
            pass.set_bind_group(0, &self.global_group, &[]);
            pass.set_bind_group(1, input, &[]);
            pass.draw(0..3, 0..1);
        }
    }
    pub fn render(
        &mut self,
        scene: &mut Scene,
        shot: Option<&mut Vec<u8>>,
        overlay: impl FnOnce(&mut g::CommandEncoder, &g::TextureView, &g::Device, &g::Queue),
    ) -> Result<(), String> {
        let frame = if let Some((s, c)) = &self.surface {
            use g::CurrentSurfaceTexture::*;
            match s.get_current_texture() {
                Success(f) | Suboptimal(f) => Some(f),
                Lost | Outdated => {
                    s.configure(&self.device, c);
                    return Ok(());
                }
                _ => return Ok(()),
            }
        } else {
            None
        };
        self.prepare(scene);
        let offscreen = frame
            .is_none()
            .then(|| texture(&self.device, self.w, self.h, self.format, Tu::RENDER_ATTACHMENT | Tu::COPY_SRC));
        let tex = if let Some(frame) = &frame { &frame.texture } else { offscreen.as_ref().unwrap() };
        let view = tex.create_view(&Default::default());
        let mut encoder = self.device.create_command_encoder(&Default::default());
        self.encode(&mut encoder, &view, scene);
        overlay(&mut encoder, &view, &self.device, &self.queue);
        self.queue.submit([encoder.finish()]);
        if let Some(surface) = frame {
            surface.present();
        } else if let Some(pixels) = shot {
            self.readback(tex, pixels)?;
        }
        Ok(())
    }
    pub fn wait(&self) -> Result<(), String> {
        self.device.poll(g::PollType::wait_indefinitely()).map(|_| ()).map_err(|e| e.to_string())
    }
    fn readback(&self, tex: &g::Texture, pixels: &mut Vec<u8>) -> Result<(), String> {
        let row = (self.w * 4).next_multiple_of(256);
        let out = self.device.create_buffer(&g::BufferDescriptor {
            label: None,
            size: (row * self.h) as u64,
            usage: Bu::COPY_DST | Bu::MAP_READ,
            mapped_at_creation: false,
        });
        let mut encoder = self.device.create_command_encoder(&Default::default());
        encoder.copy_texture_to_buffer(
            tex.as_image_copy(),
            g::TexelCopyBufferInfo {
                buffer: &out,
                layout: g::TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(row),
                    rows_per_image: Some(self.h),
                },
            },
            tex.size(),
        );
        self.queue.submit([encoder.finish()]);
        let (tx, rx) = std::sync::mpsc::channel();
        out.map_async(g::MapMode::Read, .., move |result| {
            let _ = tx.send(result);
        });
        self.wait()?;
        rx.recv().map_err(|e| e.to_string())?.map_err(|e| e.to_string())?;
        let data = out.get_mapped_range(..);
        pixels.clear();
        pixels.reserve((self.w * self.h * 4) as usize);
        for line in data.chunks_exact(row as usize) {
            pixels.extend_from_slice(&line[..(self.w * 4) as usize]);
        }
        Ok(())
    }
}
