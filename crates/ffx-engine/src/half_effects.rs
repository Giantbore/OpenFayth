//! Effects drawn in a smaller picture, then added to the scene in one go. The spray of a waterfall piles up several screens of
//! blurred, additive layers: drawn at half the size they look the same and cost a quarter.
use crate::effects::Effects;
use crate::post::InternalTarget;
use crate::{Engine, DEPTH, FORMAT};

const SHADER: &str = r#"
@group(0) @binding(0) var image: texture_2d<f32>;
@group(0) @binding(1) var filter_v: sampler;
struct Passage { @builtin(position) position: vec4<f32>, @location(0) uv: vec2<f32> }
@vertex fn vertex_v(@builtin(vertex_index) i: u32) -> Passage {
    let uv = vec2<f32>(f32((i << 1u) & 2u), f32(i & 2u));
    return Passage(vec4<f32>(uv.x * 2.0 - 1.0, 1.0 - uv.y * 2.0, 0.0, 1.0), uv);
}
@fragment fn reduce(e: Passage) -> @builtin(frag_depth) f32 { return textureSampleLevel(image, filter_v, e.uv, 0.0).x; }
@fragment fn add(e: Passage) -> @location(0) vec4<f32> { return vec4<f32>(textureSampleLevel(image, filter_v, e.uv, 0.0).rgb, 1.0); }
"#;

pub struct HalfEffects {
    /// Copies the depth of the scene.
    reduce: wgpu::RenderPipeline,
    /// Adds the result to the scene.
    add: wgpu::RenderPipeline,
    plan_depth: wgpu::BindGroupLayout,
    nearest: wgpu::Sampler,
    /// Depth of the scene it was made for, its link, the small picture and its link.
    target: Option<(wgpu::TextureView, wgpu::BindGroup, InternalTarget, [wgpu::BindGroup; 4])>,
}

impl HalfEffects {
    pub fn new_item(m: &Engine) -> HalfEffects {
        let code = m.device.create_shader_module(wgpu::ShaderModuleDescriptor { label: None, source: wgpu::ShaderSource::Wgsl(SHADER.into()) });
        // Depth read as an unfiltered float texture, like the halos.
        let plan_depth = m.device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor { label: None, entries: &[
            wgpu::BindGroupLayoutEntry { binding: 0, visibility: wgpu::ShaderStages::FRAGMENT, count: None,
                ty: wgpu::BindingType::Texture { sample_type: wgpu::TextureSampleType::Float { filterable: false }, view_dimension: wgpu::TextureViewDimension::D2, multisampled: false } },
            wgpu::BindGroupLayoutEntry { binding: 1, visibility: wgpu::ShaderStages::FRAGMENT, count: None, ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::NonFiltering) }] });
        let tube = |plan: &wgpu::BindGroupLayout, input: &str, writes_depth: bool| {
            let layout = m.device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor { label: None, bind_group_layouts: &[plan], push_constant_ranges: &[] });
            let one = wgpu::BlendComponent { src_factor: wgpu::BlendFactor::One, dst_factor: wgpu::BlendFactor::One, operation: wgpu::BlendOperation::Add };
            let keep = wgpu::BlendComponent { src_factor: wgpu::BlendFactor::Zero, dst_factor: wgpu::BlendFactor::One, operation: wgpu::BlendOperation::Add };
            m.device.create_render_pipeline(&wgpu::RenderPipelineDescriptor { label: None, layout: Some(&layout),
                vertex: wgpu::VertexState { module: &code, entry_point: Some("vertex_v"), compilation_options: Default::default(), buffers: &[] },
                primitive: Default::default(),
                depth_stencil: Some(wgpu::DepthStencilState { format: DEPTH, depth_write_enabled: writes_depth, depth_compare: wgpu::CompareFunction::Always, stencil: Default::default(), bias: Default::default() }),
                multisample: Default::default(),
                fragment: Some(wgpu::FragmentState { module: &code, entry_point: Some(input), compilation_options: Default::default(),
                    targets: &[Some(wgpu::ColorTargetState { format: FORMAT, blend: Some(wgpu::BlendState { color: one, alpha: keep }),
                        write_mask: if writes_depth { wgpu::ColorWrites::empty() } else { wgpu::ColorWrites::ALL } })] }),
                multiview: None, cache: None })
        };
        HalfEffects { reduce: tube(&plan_depth, "reduce", true), add: tube(&m.plan_image, "add", false), nearest: m.device.create_sampler(&Default::default()), plan_depth, target: None }
    }

    /// Draws the effects aside. The depth of the scene must have been kept.
    pub fn render(&mut self, m: &Engine, scene: &InternalTarget, effects: &Effects) {
        if self.target.as_ref().is_none_or(|t| t.0 != scene.depth_value) {
            let small = InternalTarget::aux_dimensions(m, scene.width_value.div_ceil(2), scene.height_value.div_ceil(2));
            let link = m.device.create_bind_group(&wgpu::BindGroupDescriptor { label: None, layout: &self.plan_depth, entries: &[
                wgpu::BindGroupEntry { binding: 0, resource: wgpu::BindingResource::TextureView(&scene.depth_value) },
                wgpu::BindGroupEntry { binding: 1, resource: wgpu::BindingResource::Sampler(&self.nearest) }] });
            let image = m.links_image(&small.view_value);
            self.target = Some((scene.depth_value.clone(), link, small, image));
        }
        let (_, link, small, _) = self.target.as_ref().unwrap();
        let mut e = m.device.create_command_encoder(&Default::default());
        {
            let mut p = e.begin_render_pass(&wgpu::RenderPassDescriptor { label: None,
                color_attachments: &[Some(wgpu::RenderPassColorAttachment { view: &small.view_value, resolve_target: None, ops: wgpu::Operations { load: wgpu::LoadOp::Clear(wgpu::Color::BLACK), store: wgpu::StoreOp::Store } })],
                depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment { view: &small.depth_value, depth_ops: Some(wgpu::Operations { load: wgpu::LoadOp::Clear(0.0), store: wgpu::StoreOp::Discard }), stencil_ops: None }),
                ..Default::default() });
            p.set_pipeline(&self.reduce);
            p.set_bind_group(0, link, &[]);
            p.draw(0..3, 0..1);
            effects.draw_value(m, &mut p);
        }
        m.file.submit([e.finish()]);
    }

    /// Adds them to the scene.
    pub fn draw_value(&self, p: &mut wgpu::RenderPass) {
        let Some((_, _, _, image)) = &self.target else { return };
        p.set_pipeline(&self.add);
        p.set_bind_group(0, &image[3], &[]);
        p.draw(0..3, 0..1);
    }
}
