//! The 3D view: draws the parts into a texture that the window shows.
use crate::worker::{Mesh, Preview};
use eframe::egui_wgpu::{wgpu, RenderState};
use eframe::egui;
use wgpu::util::DeviceExt;

type V = [f32; 3];
type Mat = [f32; 16]; // columns, as WGSL wants them
fn sub(a: V, b: V) -> V { [a[0] - b[0], a[1] - b[1], a[2] - b[2]] }
fn mix(list: &[(V, f32)]) -> V { [0, 1, 2].map(|k| list.iter().map(|(v, s)| v[k] * s).sum()) }
fn dot(a: V, b: V) -> f32 { a[0] * b[0] + a[1] * b[1] + a[2] * b[2] }
fn cross(a: V, b: V) -> V { [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]] }
fn norm(a: V) -> V { let l = dot(a, a).sqrt().max(1e-9); a.map(|x| x / l) }
fn mul(a: &Mat, b: &Mat) -> Mat {
    std::array::from_fn(|i| (0..4).map(|k| a[k * 4 + i % 4] * b[i / 4 * 4 + k]).sum())
}
const IDENT: Mat = [1., 0., 0., 0., 0., 1., 0., 0., 0., 0., 1., 0., 0., 0., 0., 1.];
fn shift(x: f32, y: f32, z: f32) -> Mat { let mut m = IDENT; (m[12], m[13], m[14]) = (x, y, z); m }
/// Turns about a line along X through (y, z).
fn about_x(deg: f32, [y, z]: [f32; 2]) -> Mat {
    let (s, c) = deg.to_radians().sin_cos();
    mul(&shift(0., y, z), &mul(&[1., 0., 0., 0., 0., c, s, 0., 0., -s, c, 0., 0., 0., 0., 1.], &shift(0., -y, -z)))
}
fn perspective(fov: f32, aspect: f32, near: f32, far: f32) -> Mat {
    let f = 1.0 / (fov / 2.0).tan();
    let d = 1.0 / (near - far);
    [f / aspect, 0., 0., 0., 0., f, 0., 0., 0., 0., far * d, -1., 0., 0., near * far * d, 0.]
}
fn look_at(eye: V, at: V) -> Mat {
    let z = norm(sub(eye, at));
    let x = norm(cross([0., 0., 1.], z));
    let y = cross(z, x);
    [x[0], y[0], z[0], 0., x[1], y[1], z[1], 0., x[2], y[2], z[2], 0., -dot(x, eye), -dot(y, eye), -dot(z, eye), 1.]
}

pub fn colour(part: &str) -> V {
    match part {
        "base" => [0.29, 0.31, 0.34],
        "lid" => [0.40, 0.53, 0.38],
        "latch" => [0.83, 0.65, 0.17],
        "insert" | "tray" => [0.82, 0.54, 0.24],
        "text" | "baseinlay" => [0.93, 0.90, 0.83],
        "pins" | "latchpins" => [0.75, 0.33, 0.18],
        _ => [0.6; 3],
    }
}
const SHADER: &str = r"
struct U { proj: mat4x4f, model: mat4x4f, colour: vec4f, key: vec4f, fill: vec4f, eye: vec4f }
@group(0) @binding(0) var<uniform> u: U;
struct V { @builtin(position) at: vec4f, @location(0) world: vec3f, @location(1) normal: vec3f }
@vertex fn solid_v(@location(0) p: vec3f, @location(1) n: vec3f) -> V {
    let w = u.model * vec4f(p, 1.0);
    return V(u.proj * w, w.xyz, (u.model * vec4f(n, 0.0)).xyz);
}
@fragment fn solid_f(v: V, @builtin(front_facing) front: bool) -> @location(0) vec4f {
    var n = normalize(v.normal);
    if (!front) { n = -n; }
    let look = normalize(u.eye.xyz - v.world);
    let key = max(dot(n, u.key.xyz), 0.0);
    let fill = max(dot(n, u.fill.xyz), 0.0);
    let sky = 0.5 + 0.5 * n.z;
    let spec = pow(max(dot(n, normalize(u.key.xyz + look)), 0.0), 48.0);
    let rim = pow(1.0 - max(dot(n, look), 0.0), 3.0);
    return vec4f(u.colour.rgb * (0.24 + 0.20 * sky + 0.66 * key + 0.22 * fill) + vec3f(0.14 * spec + 0.05 * rim), 1.0);
}
@vertex fn line_v(@location(0) p: vec3f) -> @builtin(position) vec4f { return u.proj * vec4f(p, 1.0); }
@fragment fn line_f() -> @location(0) vec4f { return u.colour; }
";
const SLOT: u64 = 256; // uniform blocks start on this boundary
const FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8Unorm;
const DEPTH: wgpu::TextureFormat = wgpu::TextureFormat::Depth32Float;
const SAMPLES: u32 = 4;

/// Something to draw: corners with face normals, the box round them, a colour.
/// `name` matters only for the parts of a case, which move with its lid.
pub struct Shown<'a> { pub name: &'static str, pub data: &'a [[f32; 6]], pub min: V, pub max: V, pub colour: V }

struct Target { size: [u32; 2], colour: wgpu::TextureView, depth: wgpu::TextureView, shown: wgpu::TextureView, id: egui::TextureId }
struct Gpu {
    rs: RenderState,
    solid: wgpu::RenderPipeline,
    line: wgpu::RenderPipeline,
    layout: wgpu::BindGroupLayout,
    uniforms: wgpu::Buffer,
    group: wgpu::BindGroup,
    /// How many things the uniforms have room for.
    room: usize,
    target: Option<Target>,
    parts: Vec<(wgpu::Buffer, u32)>,
    grid: Option<(wgpu::Buffer, u32, u32)>,
}
impl Gpu {
    fn new(rs: RenderState) -> Self {
        let d = &rs.device;
        let module = d.create_shader_module(wgpu::ShaderModuleDescriptor { label: None, source: wgpu::ShaderSource::Wgsl(SHADER.into()) });
        let layout = d.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor { label: None, entries: &[wgpu::BindGroupLayoutEntry {
            binding: 0,
            visibility: wgpu::ShaderStages::VERTEX_FRAGMENT,
            ty: wgpu::BindingType::Buffer { ty: wgpu::BufferBindingType::Uniform, has_dynamic_offset: true, min_binding_size: None },
            count: None,
        }] });
        let (uniforms, group) = Self::blocks(d, &layout, 16);
        let pl = d.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor { label: None, bind_group_layouts: &[Some(&layout)], immediate_size: 0 });
        let make = |v: &str, f: &str, stride, attrs: &[wgpu::VertexAttribute], topology, blend| d.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: None,
            layout: Some(&pl),
            vertex: wgpu::VertexState { module: &module, entry_point: Some(v), compilation_options: Default::default(),
                buffers: &[Some(wgpu::VertexBufferLayout { array_stride: stride, step_mode: wgpu::VertexStepMode::Vertex, attributes: attrs })] },
            primitive: wgpu::PrimitiveState { topology, ..Default::default() },
            depth_stencil: Some(wgpu::DepthStencilState { format: DEPTH, depth_write_enabled: Some(true), depth_compare: Some(wgpu::CompareFunction::Less),
                stencil: Default::default(), bias: Default::default() }),
            multisample: wgpu::MultisampleState { count: SAMPLES, ..Default::default() },
            fragment: Some(wgpu::FragmentState { module: &module, entry_point: Some(f), compilation_options: Default::default(),
                targets: &[Some(wgpu::ColorTargetState { format: FORMAT, blend, write_mask: wgpu::ColorWrites::ALL })] }),
            multiview_mask: None,
            cache: None,
        });
        let solid = make("solid_v", "solid_f", 24, &wgpu::vertex_attr_array![0 => Float32x3, 1 => Float32x3], wgpu::PrimitiveTopology::TriangleList, None);
        let line = make("line_v", "line_f", 12, &wgpu::vertex_attr_array![0 => Float32x3], wgpu::PrimitiveTopology::LineList,
            Some(wgpu::BlendState::PREMULTIPLIED_ALPHA_BLENDING));
        Gpu { rs, solid, line, layout, uniforms, group, room: 16, target: None, parts: Vec::new(), grid: None }
    }
    fn blocks(d: &wgpu::Device, layout: &wgpu::BindGroupLayout, n: usize) -> (wgpu::Buffer, wgpu::BindGroup) {
        let uniforms = d.create_buffer(&wgpu::BufferDescriptor { label: None, size: SLOT * n as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST, mapped_at_creation: false });
        let group = d.create_bind_group(&wgpu::BindGroupDescriptor { label: None, layout, entries: &[wgpu::BindGroupEntry {
            binding: 0,
            resource: wgpu::BindingResource::Buffer(wgpu::BufferBinding { buffer: &uniforms, offset: 0, size: std::num::NonZeroU64::new(192) }),
        }] });
        (uniforms, group)
    }
    fn make_room(&mut self, n: usize) {
        if n <= self.room { return; }
        self.room = n.next_power_of_two();
        (self.uniforms, self.group) = Self::blocks(&self.rs.device, &self.layout, self.room);
    }
    fn vertices(&self, bytes: &[u8]) -> wgpu::Buffer {
        self.rs.device.create_buffer_init(&wgpu::util::BufferInitDescriptor { label: None, contents: bytes, usage: wgpu::BufferUsages::VERTEX })
    }
    /// The texture to draw into, made again when the view changes size.
    fn resize(&mut self, size: [u32; 2]) {
        if self.target.as_ref().is_some_and(|t| t.size == size) { return; }
        let make = |format, samples, usage| self.rs.device.create_texture(&wgpu::TextureDescriptor {
            label: None, size: wgpu::Extent3d { width: size[0], height: size[1], depth_or_array_layers: 1 }, mip_level_count: 1, sample_count: samples,
            dimension: wgpu::TextureDimension::D2, format, usage, view_formats: &[],
        }).create_view(&Default::default());
        let draw = wgpu::TextureUsages::RENDER_ATTACHMENT;
        let (colour, depth, shown) = (make(FORMAT, SAMPLES, draw), make(DEPTH, SAMPLES, draw), make(FORMAT, 1, draw | wgpu::TextureUsages::TEXTURE_BINDING));
        let mut r = self.rs.renderer.write();
        let id = match &self.target {
            Some(t) => { r.update_egui_texture_from_wgpu_texture(&self.rs.device, &shown, wgpu::FilterMode::Linear, t.id); t.id }
            None => r.register_native_texture(&self.rs.device, &shown, wgpu::FilterMode::Linear),
        };
        drop(r);
        self.target = Some(Target { size, colour, depth, shown, id });
    }
}

pub struct Viewer {
    gpu: Option<Gpu>,
    /// Each part with its box, in the order it was uploaded.
    parts: Vec<(&'static str, V, V, V)>,
    axes: [[f32; 2]; 2],
    pub theta: f32,
    pub phi: f32,
    pub dist: f32,
    target: V,
    fitted: f32,
    aspect: f32,
    pub open: f32,
    pub press: bool,
    pub lift: f32,
    pub spin: bool,
    /// What was drawn last, to tell when nothing has changed.
    drawn: Option<([f32; 9], [u32; 2])>,
}
const FOV: f32 = 32.0 * std::f32::consts::PI / 180.0;
fn grow(a: &mut (V, V), p: V) {
    for k in 0..3 { a.0[k] = a.0[k].min(p[k]); a.1[k] = a.1[k].max(p[k]); }
}
const NOTHING: (V, V) = ([f32::MAX; 3], [f32::MIN; 3]);
fn diagonal(b: &(V, V)) -> f32 { let d = sub(b.1, b.0); dot(d, d).sqrt() }

impl Viewer {
    pub fn new(rs: Option<RenderState>) -> Self {
        Viewer { gpu: rs.map(Gpu::new), parts: Vec::new(), axes: [[0.0; 2]; 2], theta: 235f32.to_radians(), phi: 24f32.to_radians(), dist: 320.0,
            target: [0., 0., 25.], fitted: 0.0, aspect: 1.5, open: 0.0, press: false, lift: 35.0, spin: false, drawn: None }
    }
    pub fn works(&self) -> bool { self.gpu.is_some() }

    pub fn show(&mut self, p: &Preview) {
        self.axes = [p.hinge, p.latch];
        let all: Vec<Shown> = p.meshes.iter().map(|m: &Mesh| Shown { name: m.part, data: &m.data, min: m.min, max: m.max, colour: colour(m.part) }).collect();
        self.set(&all);
    }
    /// Draws these from now on.
    pub fn set(&mut self, all: &[Shown]) {
        self.parts = all.iter().map(|m| (m.name, m.min, m.max, m.colour)).collect();
        self.drawn = None;
        let mut b = NOTHING;
        for (_, lo, hi, _) in &self.parts { grow(&mut b, *lo); grow(&mut b, *hi); }
        if self.parts.is_empty() { return; }
        if let Some(g) = &mut self.gpu {
            g.make_room(all.len() + 2);
            g.parts = all.iter().map(|m| (g.vertices(bytemuck::cast_slice(m.data)), m.data.len() as u32)).collect();
            let (lines, minor) = grid(&b);
            g.grid = Some((g.vertices(bytemuck::cast_slice(&lines)), minor, lines.len() as u32));
        }
        // Refit after a big change in size, but leave the camera alone for small ones.
        let ratio = diagonal(&b) / self.fitted.max(0.001);
        if !(0.77..=1.3).contains(&ratio) { self.fit(); }
    }
    /// Changes one thing's colour.
    pub fn paint(&mut self, i: usize, colour: V) {
        if let Some(p) = self.parts.get_mut(i).filter(|p| p.3 != colour) { p.3 = colour; self.drawn = None; }
    }
    fn pose(&self, part: &str) -> Mat {
        let on_lid = matches!(part, "lid" | "text" | "latchpins");
        if on_lid && self.press { return shift(0., 0., self.open / 180.0 * self.lift); }
        if self.press || (!on_lid && part != "latch") { return IDENT; }
        let lid = about_x(-self.open, self.axes[0]);
        if on_lid { lid } else { mul(&lid, &about_x(-(self.open * 3.0).min(32.0), self.axes[1])) }
    }
    /// Puts everything in view, the lid where it is now.
    pub fn fit(&mut self) {
        let (mut b, mut still) = (NOTHING, NOTHING);
        for (part, lo, hi, _) in &self.parts {
            let m = self.pose(part);
            for c in 0..8 {
                let p = [0, 1, 2].map(|k| if c >> k & 1 == 1 { hi[k] } else { lo[k] });
                grow(&mut still, p);
                grow(&mut b, [0, 1, 2].map(|k| m[k] * p[0] + m[4 + k] * p[1] + m[8 + k] * p[2] + m[12 + k]));
            }
        }
        if self.parts.is_empty() { return; }
        self.fitted = diagonal(&still);
        self.target = [0, 1, 2].map(|k| (b.0[k] + b.1[k]) / 2.0);
        let fov = FOV.min(2.0 * ((FOV / 2.0).tan() * self.aspect).atan());
        self.dist = diagonal(&b) / 2.0 / (fov / 2.0).sin() * 1.08;
    }
    fn eye(&self) -> V {
        let c = self.phi.cos();
        [self.target[0] + self.dist * c * self.theta.cos(), self.target[1] + self.dist * c * self.theta.sin(), self.target[2] + self.dist * self.phi.sin()]
    }
    /// Forward, right and up, as the camera sees them.
    fn frame(&self) -> [V; 3] {
        let f = norm(sub(self.target, self.eye()));
        let r = norm(cross(f, [0., 0., 1.]));
        [f, r, cross(r, f)]
    }
    pub fn turn(&mut self, d: egui::Vec2) {
        self.theta -= d.x * 0.008;
        self.phi = (self.phi + d.y * 0.008).clamp(-0.25, 1.5);
    }
    pub fn pan(&mut self, d: egui::Vec2, height: f32) {
        let [_, r, u] = self.frame();
        let k = self.dist * (FOV / 2.0).tan() * 2.0 / height.max(1.0);
        self.target = mix(&[(self.target, 1.0), (r, -d.x * k), (u, d.y * k)]);
    }
    pub fn zoom(&mut self, by: f32) {
        self.dist = (self.dist * by).clamp(15.0, 6000.0);
    }

    /// Draws the view if anything has changed, and returns the picture.
    pub fn draw(&mut self, size: [u32; 2]) -> Option<egui::TextureId> {
        self.aspect = size[0] as f32 / size[1].max(1) as f32;
        let eye = self.eye();
        let now = ([self.theta, self.phi, self.dist, self.target[0], self.target[1], self.target[2], self.open, self.press as u8 as f32, self.lift], size);
        if self.gpu.is_none() || size[0] == 0 || size[1] == 0 || self.parts.is_empty() { return None; }
        let poses: Vec<Mat> = self.parts.iter().map(|p| self.pose(p.0)).collect();
        let [f, r, u] = self.frame();
        let proj = mul(&perspective(FOV, self.aspect, (self.dist / 200.0).max(0.5), self.dist * 20.0), &look_at(eye, self.target));
        let key = norm(mix(&[(r, -0.45), (u, 0.8), (f, -0.55)]));
        let fill = norm(mix(&[(r, 0.75), (u, -0.05), (f, -0.5)]));
        let g = self.gpu.as_mut()?;
        g.resize(size);
        let t = g.target.as_ref()?;
        if self.drawn == Some(now) { return Some(t.id); }
        self.drawn = Some(now);

        // One block of numbers for each draw: the grid's fine and heavy lines, then the parts.
        let mut block = vec![0u8; SLOT as usize * (2 + poses.len())];
        let mut put = |i: usize, model: &Mat, c: [f32; 4]| {
            let mut n: Vec<f32> = [proj.as_slice(), model, &c].concat();
            for v in [key, fill, eye] { n.extend(v); n.push(0.0); }
            block[i * SLOT as usize..][..192].copy_from_slice(bytemuck::cast_slice(&n));
        };
        put(0, &IDENT, [0., 0., 0., 0.055]);
        put(1, &IDENT, [0., 0., 0., 0.11]);
        for (i, (part, m)) in self.parts.iter().zip(&poses).enumerate() {
            let c = part.3;
            put(i + 2, m, [c[0], c[1], c[2], 1.0]);
        }
        g.rs.queue.write_buffer(&g.uniforms, 0, &block);
        let mut enc = g.rs.device.create_command_encoder(&Default::default());
        {
            let mut pass = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
                color_attachments: &[Some(wgpu::RenderPassColorAttachment { view: &t.colour, depth_slice: None, resolve_target: Some(&t.shown),
                    ops: wgpu::Operations { load: wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT), store: wgpu::StoreOp::Discard } })],
                depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment { view: &t.depth,
                    depth_ops: Some(wgpu::Operations { load: wgpu::LoadOp::Clear(1.0), store: wgpu::StoreOp::Discard }), stencil_ops: None }),
                ..Default::default()
            });
            let at = |i: usize| [(i as u64 * SLOT) as u32];
            if let Some((buf, minor, all)) = &g.grid {
                pass.set_pipeline(&g.line);
                pass.set_vertex_buffer(0, buf.slice(..));
                pass.set_bind_group(0, &g.group, &at(0));
                pass.draw(0..*minor, 0..1);
                pass.set_bind_group(0, &g.group, &at(1));
                pass.draw(*minor..*all, 0..1);
            }
            pass.set_pipeline(&g.solid);
            for (i, (buf, n)) in g.parts.iter().enumerate() {
                pass.set_bind_group(0, &g.group, &at(i + 2));
                pass.set_vertex_buffer(0, buf.slice(..));
                pass.draw(0..*n, 0..1);
            }
        }
        g.rs.queue.submit([enc.finish()]);
        Some(t.id)
    }
}
/// A 10 mm grid under the model: fine lines, then every fifth one.
fn grid(b: &(V, V)) -> (Vec<V>, u32) {
    let step = 10.0;
    let half = (((b.1[0] - b.0[0]).max(b.1[1] - b.0[1]) * 0.85 + 40.0) / step).ceil();
    let c = [0, 1].map(|k| ((b.0[k] + b.1[k]) / 2.0 / step).round() * step);
    let (mut minor, mut major) = (Vec::new(), Vec::new());
    for i in -(half as i32)..=half as i32 {
        let (d, h) = (i as f32 * step, half * step);
        let list = if i % 5 == 0 { &mut major } else { &mut minor };
        list.extend([[c[0] + d, c[1] - h, -0.05], [c[0] + d, c[1] + h, -0.05], [c[0] - h, c[1] + d, -0.05], [c[0] + h, c[1] + d, -0.05]]);
    }
    let n = minor.len() as u32;
    minor.extend(major);
    (minor, n)
}
