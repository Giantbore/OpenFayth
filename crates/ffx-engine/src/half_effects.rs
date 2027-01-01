//! Effects drawn in a smaller picture, then composed with the scene in one go. The spray of a waterfall or the fog of a battle
//! piles up several screens of blurred layers: drawn at half the size they look the same and cost a quarter. The picture holds
//! their colour C and, in alpha, the share T of the scene still seen through them: scene x T + C.
use crate::effects::{Effects, SmallTubes};
use crate::post::InternalTarget;
use crate::{Engine, DEPTH, FORMAT};

const SHADER: &str = r#"
@group(0) @binding(0) var image: texture_2d<f32>;
@group(0) @binding(1) var filter_v: sampler;
// Depths read as unfiltered floats, with the nearest sampler.
@group(0) @binding(2) var full: texture_2d<f32>;
@group(0) @binding(3) var small: texture_2d<f32>;
@group(0) @binding(4) var nearest: sampler;
// x: `a` of the written depth a + b / w.
@group(0) @binding(5) var<uniform> offset: vec4<f32>;
struct Passage { @builtin(position) position: vec4<f32>, @location(0) uv: vec2<f32> }
@vertex fn vertex_v(@builtin(vertex_index) i: u32) -> Passage {
    let uv = vec2<f32>(f32((i << 1u) & 2u), f32(i & 2u));
    return Passage(vec4<f32>(uv.x * 2.0 - 1.0, 1.0 - uv.y * 2.0, 0.0, 1.0), uv);
}
@fragment fn reduce(e: Passage) -> @builtin(frag_depth) f32 { return textureSampleLevel(full, nearest, e.uv, 0.0).x; }

// Gap between the distances of two depths, relative to the first: w = b / (depth - a).
fn gap(seen: f32, there: f32) -> f32 { return abs(seen - there) / max(there - offset.x, 1e-9); }

// A plain enlargement would let the layers bleed over the outlines: across one, only the texels of the pixel's surface count.
@fragment fn compose(e: Passage) -> @location(0) vec4<f32> {
    let size = vec2<f32>(textureDimensions(small));
    let at = e.uv * size - 0.5;
    let f = at - floor(at);
    let seen = textureSampleLevel(full, nearest, e.uv, 0.0).x;
    var uv: array<vec2<f32>, 4>;
    var gaps: vec4<f32>;
    for (var i = 0; i < 4; i++) {
        uv[i] = (floor(at) + vec2<f32>(f32(i & 1), f32(i >> 1)) + 0.5) / size;
        gaps[i] = gap(seen, textureSampleLevel(small, nearest, uv[i], 0.0).x);
    }
    if (all(gaps < vec4<f32>(0.03))) { return textureSampleLevel(image, filter_v, e.uv, 0.0); }
    let weights = vec4<f32>((1.0 - f.x) * (1.0 - f.y), f.x * (1.0 - f.y), (1.0 - f.x) * f.y, f.x * f.y) * max(1.0 - gaps / 0.03, vec4<f32>(0.0));
    var sum = vec4<f32>(0.0);
    var total = 0.0;
    var best = 0;
    for (var i = 0; i < 4; i++) {
        sum += textureSampleLevel(image, filter_v, uv[i], 0.0) * weights[i];
        total += weights[i];
        if (gaps[i] < gaps[best]) { best = i; }
    }
    if (total <= 1e-5) { return textureSampleLevel(image, filter_v, uv[best], 0.0); }
    return sum / total;
}
"#;

/// `a` of the depth a + b / w that this view writes (clip rows: x, y, z, w).
fn depth_offset(clip: &[[f32; 4]; 4]) -> f32 {
    let dot = |k: usize| (0..3).map(|i| clip[i][k] * clip[i][3]).sum::<f32>();
    let square = dot(3);
    if square > 0.0 { dot(2) / square } else { 0.0 }
}

pub struct HalfEffects {
    /// Copies the depth of the scene.
    reduce: wgpu::RenderPipeline,
    /// Composes the result with the scene, without depth attachment: the depth of the scene is read.
    compose: wgpu::RenderPipeline,
    tubes: SmallTubes,
    reduce_plan: wgpu::BindGroupLayout,
    compose_plan: wgpu::BindGroupLayout,
    nearest: wgpu::Sampler,
    offset: wgpu::Buffer,
    /// Depth of the scene it was made for, the small picture, the links of the two passes.
    target: Option<(wgpu::TextureView, InternalTarget, wgpu::BindGroup, wgpu::BindGroup)>,
}

impl HalfEffects {
    pub fn new_item(m: &Engine) -> HalfEffects {
        let code = m.device.create_shader_module(wgpu::ShaderModuleDescriptor { label: None, source: wgpu::ShaderSource::Wgsl(SHADER.into()) });
        let entry = |binding, ty| wgpu::BindGroupLayoutEntry { binding, visibility: wgpu::ShaderStages::FRAGMENT, count: None, ty };
        let texture = |binding, filterable| entry(binding, wgpu::BindingType::Texture { sample_type: wgpu::TextureSampleType::Float { filterable }, view_dimension: wgpu::TextureViewDimension::D2, multisampled: false });
        let sampler = |binding, kind| entry(binding, wgpu::BindingType::Sampler(kind));
        let reduce_plan = m.device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor { label: None, entries: &[
            texture(2, false), sampler(4, wgpu::SamplerBindingType::NonFiltering)] });
        let compose_plan = m.device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor { label: None, entries: &[
            texture(0, true), sampler(1, wgpu::SamplerBindingType::Filtering), texture(2, false), texture(3, false), sampler(4, wgpu::SamplerBindingType::NonFiltering),
            entry(5, wgpu::BindingType::Buffer { ty: wgpu::BufferBindingType::Uniform, has_dynamic_offset: false, min_binding_size: None })] });
        let pipeline = |plan: &wgpu::BindGroupLayout, input: &str, depth_stencil: Option<wgpu::DepthStencilState>, target: wgpu::ColorTargetState| {
            let layout = m.device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor { label: None, bind_group_layouts: &[plan], push_constant_ranges: &[] });
            m.device.create_render_pipeline(&wgpu::RenderPipelineDescriptor { label: None, layout: Some(&layout),
                vertex: wgpu::VertexState { module: &code, entry_point: Some("vertex_v"), compilation_options: Default::default(), buffers: &[] },
                primitive: Default::default(), depth_stencil, multisample: Default::default(),
                fragment: Some(wgpu::FragmentState { module: &code, entry_point: Some(input), compilation_options: Default::default(), targets: &[Some(target)] }),
                multiview: None, cache: None })
        };
        let written = wgpu::DepthStencilState { format: DEPTH, depth_write_enabled: true, depth_compare: wgpu::CompareFunction::Always, stencil: Default::default(), bias: Default::default() };
        let reduce = pipeline(&reduce_plan, "reduce", Some(written), wgpu::ColorTargetState { format: FORMAT, blend: None, write_mask: wgpu::ColorWrites::empty() });
        // scene x T + C; the alpha of the scene is kept.
        let component = |src_factor, dst_factor| wgpu::BlendComponent { src_factor, dst_factor, operation: wgpu::BlendOperation::Add };
        let compose = pipeline(&compose_plan, "compose", None, wgpu::ColorTargetState { format: FORMAT, write_mask: wgpu::ColorWrites::ALL,
            blend: Some(wgpu::BlendState { color: component(wgpu::BlendFactor::One, wgpu::BlendFactor::SrcAlpha), alpha: component(wgpu::BlendFactor::Zero, wgpu::BlendFactor::One) }) });
        let offset = m.device.create_buffer(&wgpu::BufferDescriptor { label: None, size: 16, usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST, mapped_at_creation: false });
        HalfEffects { reduce, compose, tubes: SmallTubes::new_item(m), reduce_plan, compose_plan, nearest: m.device.create_sampler(&Default::default()), offset, target: None }
    }

    /// Draws the large layers aside (`Effects::heavy`), then composes them with the scene. The depth of the scene must have
    /// been kept.
    pub fn render(&mut self, m: &Engine, scene: &InternalTarget, effects: &Effects) {
        self.passes(m, scene, |p, tubes| effects.draw_small(m, p, tubes));
    }

    /// A first draw of every tube at start-up (see `Effects::prime`): the composition of an empty picture changes nothing.
    pub fn prime(&mut self, m: &Engine, scene: &InternalTarget, effects: &Effects) {
        self.passes(m, scene, |p, tubes| effects.prime_small(m, p, tubes));
    }

    fn passes(&mut self, m: &Engine, scene: &InternalTarget, layers: impl FnOnce(&mut wgpu::RenderPass, &SmallTubes)) {
        if self.target.as_ref().is_none_or(|t| t.0 != scene.depth_value) {
            let small = InternalTarget::aux_dimensions(m, scene.width_value.div_ceil(2), scene.height_value.div_ceil(2));
            let view = |binding, v| wgpu::BindGroupEntry { binding, resource: wgpu::BindingResource::TextureView(v) };
            let sampler = |binding, s| wgpu::BindGroupEntry { binding, resource: wgpu::BindingResource::Sampler(s) };
            let reduce = m.device.create_bind_group(&wgpu::BindGroupDescriptor { label: None, layout: &self.reduce_plan, entries: &[
                view(2, &scene.depth_value), sampler(4, &self.nearest)] });
            // Filter 3: clamped in U and V.
            let compose = m.device.create_bind_group(&wgpu::BindGroupDescriptor { label: None, layout: &self.compose_plan, entries: &[
                view(0, &small.view_value), sampler(1, &m.filters[3]), view(2, &scene.depth_value), view(3, &small.depth_value), sampler(4, &self.nearest),
                wgpu::BindGroupEntry { binding: 5, resource: self.offset.as_entire_binding() }] });
            self.target = Some((scene.depth_value.clone(), small, reduce, compose));
        }
        let (_, small, reduce, compose) = self.target.as_ref().unwrap();
        let a = depth_offset(&m.current_view.lock().unwrap().0);
        m.file.write_buffer(&self.offset, 0, crate::bytes_value(&[a, 0.0, 0.0, 0.0]));
        let mut e = m.device.create_command_encoder(&Default::default());
        {
            // C = 0, T = 1.
            let mut p = e.begin_render_pass(&wgpu::RenderPassDescriptor { label: None,
                color_attachments: &[Some(wgpu::RenderPassColorAttachment { view: &small.view_value, resolve_target: None, ops: wgpu::Operations { load: wgpu::LoadOp::Clear(wgpu::Color::BLACK), store: wgpu::StoreOp::Store } })],
                depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment { view: &small.depth_value, depth_ops: Some(wgpu::Operations { load: wgpu::LoadOp::Clear(0.0), store: wgpu::StoreOp::Store }), stencil_ops: None }),
                ..Default::default() });
            p.set_pipeline(&self.reduce);
            p.set_bind_group(0, reduce, &[]);
            p.draw(0..3, 0..1);
            layers(&mut p, &self.tubes);
        }
        {
            let mut p = e.begin_render_pass(&wgpu::RenderPassDescriptor { label: None,
                color_attachments: &[Some(wgpu::RenderPassColorAttachment { view: &scene.view_value, resolve_target: None, ops: wgpu::Operations { load: wgpu::LoadOp::Load, store: wgpu::StoreOp::Store } })],
                ..Default::default() });
            p.set_pipeline(&self.compose);
            p.set_bind_group(0, compose, &[]);
            p.draw(0..3, 0..1);
        }
        m.file.submit([e.finish()]);
    }
}

#[cfg(test)]
mod trials {
    use super::*;

    #[test]
    fn offset_of_the_written_depth() {
        // w = z of the point, depth = 0.25 + 3 / w.
        let clip = [[1.0, 0.0, 0.0, 0.0], [0.0, 1.0, 0.0, 0.0], [0.0, 0.0, 0.25, 1.0], [0.0, 0.0, 3.0, 0.0]];
        assert_eq!(depth_offset(&clip), 0.25);
    }

    #[test]
    fn shader_valid() {
        let module = wgpu::naga::front::wgsl::parse_str(SHADER).unwrap();
        wgpu::naga::valid::Validator::new(wgpu::naga::valid::ValidationFlags::all(), wgpu::naga::valid::Capabilities::empty()).validate(&module).unwrap();
    }
}
