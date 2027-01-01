//! Post-processing: the scene is rendered into an internal texture (x1..x4), then ONE full-screen pass
//! copies it to the final target with a fade, a cross-fade (frozen image copied
//! on the GPU, never reread by the processor), a title-screen deformation, black bars and
//! centred scaling, blur (previous image) and focus (`setting_at_point` passes,
//! before the post pass, with the depth of the scene). Without effect nor change of scale, the caller draws
//! directly into the target: see `ParametersPost::requires_passage`.
//!
//! Formulas (game, no invention):
//! - fade: GS blend `((A-B)*C>>7)+D`, Cs = colour of the quad, C = FIX or alpha of the quad.
//!   Kinds 2/3: ABCD 1222 (`Cd*FIX>>7`); kinds 4/5/6: ABCD 0121
//!   (`(Cs-Cd)*FIX>>7+Cd`) — working notes, `ps2-gs-front/natif_full.rs:6083`.
//! - cross-fade: `(photo*FIX + new_value*(128-FIX))>>7`
//!   (`ffx-play/src/dl.rs:2251` applique_enchaine).
//! - blur (kind 1, `Sg_DrawFilterDispQuad`): `(previous - image)*a>>7 + image`, same pixel
//!   (nearest filter), a single image, the one displayed on the previous turn (hence recursive).
//! - focus (`Sg_DrawFilterQuad`): for each plane z != 0, `(shifted image - image)*64>>7
//!   + image` where the plane's z >= the scene's z; bilinear, uv (2,2)..(512+15/16, 416+15/16)
//!   on the screen (0,0)..(510,414).
//! - deformation: `(shifted image - image)*alpha + image`, uv in pixels, alpha capped at 128
//!   (`dl.rs:2203` applique_deforme, `dl.rs:2162` retire_enchaine).
//! Game codes: 128 = 1.0 for alpha and FIX; the colour bytes are on 255.
use crate::{bytes_value, Engine, FORMAT};

/// Logical size of the game screen, in pixels (dl.rs:2341, applique_deforme l.2204).
pub const SCREEN_WIDTH: u32 = 512;
pub const SCREEN_HEIGHT: u32 = 416;

/// `g_SgFocusEnable` (focus) and, further down, `g_SgAccClearMode/R/G/B` (symbol_addrs.txt): raw bytes, for the tests.
pub const MASK_FLAG_ADDRESS: u32 = 0x0058_0444;
/// `g_SgFocusTable` (2 x s32, z GS), `g_SgFocusMask`, `g_SgFocusEnable` (symbol_addrs.txt).
const ADDRESS_PLANS_SETTING_AT_POINT: usize = 0x0058_0430;
const ADDRESS_MASK_SETTING_AT_POINT: usize = 0x0058_0440;
const ADDRESS_SETTING_AT_POINT_ACTIVE: usize = 0x0058_0444;
/// `g_SgScreenWidth`: blur and cross-fade are only drawn at 512 wide (`Sg_DrawFilter`, kinds 1 and 0).
const SCREEN_WIDTH_ADDRESS: usize = 0x0030_7f40;
/// `g_SgFilterActiveMask`: one bit per slot, cleared when `Sg_DrawFilter` finds the counter at zero.
const ADDRESS_CASES_ACTIVES: usize = 0x0058_0428;
pub const STRIPS_BYTES_ADDRESS: u32 = 0x0058_0449;

/// Maximum number of fades applied in one pass (the measured cases show one at a time).
pub const FADE_MAX: usize = 4;

/// A full-screen fade, GS blend `((A-B)*C>>7)+D` per channel.
/// `color_value`: game byte / 255. `alpha` and `fix`: game code / 128 (128 = 1.0).
/// `a`, `b`, `d`: 0 = Cs, 1 = Cd, 2 = 0. `c`: 0 = alpha, 2 = fix.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FadePost {
    pub color_value: [f32; 3],
    pub alpha: f32,
    pub fix: f32,
    pub a: u8,
    pub b: u8,
    pub c: u8,
    pub d: u8,
}

impl FadePost {
    /// Game kind 2/3: `Cd*FIX>>7` (rise from black if FIX increases).
    pub fn from_black(fix_code: f32) -> FadePost {
        FadePost { color_value: [0.0; 3], alpha: fix_code / 128.0, fix: fix_code / 128.0, a: 1, b: 2, c: 2, d: 2 }
    }
    /// Game kinds 4/5/6: `(Cs-Cd)*FIX>>7+Cd` (towards the colour Cs).
    pub fn to_color(bytes_color: [u8; 3], fix_code: f32) -> FadePost {
        FadePost {
            color_value: bytes_color.map(|o| o as f32 / 255.0),
            alpha: fix_code / 128.0,
            fix: fix_code / 128.0,
            a: 0,
            b: 1,
            c: 2,
            d: 1,
        }
    }
    /// Game kind 8: `(Cd-Cs)*FIX>>7`.
    pub fn remove_color(bytes_color: [u8; 3], fix_code: f32) -> FadePost {
        FadePost { a: 1, b: 0, c: 2, d: 2, ..FadePost::to_color(bytes_color, fix_code) }
    }
    /// Channel `k` after the fade, `cd` = channel before: same computation as `applique_fondu` (post.wgsl).
    fn channel(&self, k: usize, cd: f32) -> f32 {
        let choose = |code: u8| match code { 0 => self.color_value[k], 1 => cd, _ => 0.0 };
        let c = if self.c == 0 { self.alpha } else { self.fix };
        ((choose(self.a) - choose(self.b)) * c + choose(self.d)).clamp(0.0, 1.0)
    }
}

/// Vertex of a deformation triangle: screen position and texel in pixels of the scene
/// (internal), alpha 0..1 (game code capped at 128, see retire_enchaine).
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct VertexDistortPost {
    pub xy: [f32; 2],
    pub uv: [f32; 2],
    pub alpha: f32,
}

/// Post-processing parameters of an image, supplied by the game logic.
#[derive(Clone, Debug, Default)]
pub struct ParametersPost {
    /// Fades applied in order, capped at `FADE_MAX`.
    pub fades: Vec<FadePost>,
    /// Weight of the cross-fade, 0..1 (FIX/128). The photo must have been captured
    /// (`Post::capture`); without a photo, this field is ignored.
    pub chain_on: Option<f32>,
    /// Game blur: weight of the previous image (a/128). Without a memorised image
    /// (`Post::remember`), this field is ignored.
    pub blur: Option<f32>,
    /// Intermediate image: share, in the blur, of the image before the previous one (0 = the previous one alone).
    pub blur_older: f32,
    /// Focus planes (GS z 24 bits, 0 = absent): everything farther away is
    /// softened. To apply by `Post::setting_at_point` before `apply`.
    pub setting_at_point: [u32; 2],
    /// Deformation triangles (title screen), three vertices per triangle.
    pub distort: Vec<VertexDistortPost>,
    /// Black bars: fraction of the height of the scene, at the top then at the bottom.
    pub strips: [f32; 2],
    /// Target width/height ratio aimed at in the window (e.g. 4.0/3.0); 0 = the scene's ratio.
    pub aspect: f32,
    /// Target whose first line is at the bottom: the screen itself in OpenGL (see `Engine::with_context_gl`).
    pub return_it: bool,
    /// RAM bytes 0x580449..0x58044c, NOT applied: `Sg_AccSetClear` (clearing of the cross-fade photo,
    /// mode then colour), not band heights.
    pub raw_strips: [u8; 4],
    /// RAM byte 0x580444: `g_SgFocusEnable`, already taken into account by `setting_at_point`.
    pub mask_flag: u8,
}

impl ParametersPost {
    /// Centred rectangle of ratio `aspect` (0 = the scene's ratio) in a window
    /// `window`, in uv 0..1 of the target (y downwards). After normalisation, the scene
    /// is stretched into this rectangle: with aspect 4:3 on a 16:9 window, the 4:3 rectangle
    /// is centred and the sides stay black.
    pub fn rect_center(window: [u32; 2], scene: [u32; 2], aspect: f32) -> [f32; 4] {
        let aim = if aspect > 0.0 { aspect } else { scene[0] as f32 / scene[1].max(1) as f32 };
        let ratio_window = window[0] as f32 / window[1].max(1) as f32;
        let (rx, ry) = if ratio_window > aim {
            (aim / ratio_window, 1.0)
        } else {
            (1.0, ratio_window / aim)
        };
        [(1.0 - rx) / 2.0, (1.0 - ry) / 2.0, rx, ry]
    }

    /// True if a post-processing pass is needed to go from the scene
    /// (`scene`, internal resolution) to the target (`target_value`). Otherwise, draw directly
    /// into the target: no extra pass.
    pub fn requires_passage(&self, scene: [u32; 2], target_value: [u32; 2]) -> bool {
        if !self.fades.is_empty() || self.chain_on.is_some() || self.blur.is_some() || !self.distort.is_empty() {
            return true;
        }
        if self.strips[0] > 0.0 || self.strips[1] > 0.0 {
            return true;
        }
        if scene != target_value {
            return true;
        }
        if self.aspect > 0.0 {
            let rect = ParametersPost::rect_center(target_value, scene, self.aspect);
            return rect[2] < 0.999 || rect[3] < 0.999;
        }
        false
    }

    /// Colour of the whole screen when the fades completely hide the scene (held black or white); `None` if a pixel
    /// may depend on it. Each fade is monotonic in `Cd` (affine then clamped): if a black scene and a white scene
    /// give the same colour, all of them give it. Cross-fade, blur and focus come before the fades: hidden too.
    pub fn fixed_color(&self) -> Option<[u8; 3]> {
        if self.fades.is_empty() || !self.distort.is_empty() || self.strips != [0.0; 2] { return None; }
        let mut color_value = [0u8; 3];
        for (k, byte) in color_value.iter_mut().enumerate() {
            let output = |scene: f32| self.fades.iter().take(FADE_MAX).fold(scene, |cd, f| f.channel(k, cd));
            let (black, white) = (output(0.0), output(1.0));
            if (black - white).abs() > 1e-4 { return None; }
            *byte = (black * 255.0).round() as u8;
        }
        Some(color_value)
    }

    /// Game screen filters, read after the image is computed: `Sg_DrawFilter`
    /// (ref/ffxdecomp/src/game/main/sg_117D78.c), five slots of 16 bytes in the order of application
    /// (cross-fade, blur, flash, tint, fade), preceded by the focus.
    pub fn from_ram(ram: &[u8]) -> ParametersPost {
        const CASES: usize = 0x5803d8; // g_SgFxSlots
        let word_value = |a: usize| ram.get(a..a + 2).map_or(0, |o| i16::from_le_bytes([o[0], o[1]]) as i32);
        let mut p = ParametersPost::default();
        let word32 = |a: usize| ram.get(a..a + 4).map_or(0, |o| u32::from_le_bytes([o[0], o[1], o[2], o[3]]));
        if word32(ADDRESS_SETTING_AT_POINT_ACTIVE) & 1 != 0 && word32(ADDRESS_MASK_SETTING_AT_POINT) != 0 {
            p.setting_at_point = [0, 4].map(|d| word32(ADDRESS_PLANS_SETTING_AT_POINT + d) & 0xff_ffff);
        }
        let (actives, width_value) = (word32(ADDRESS_CASES_ACTIVES), word32(SCREEN_WIDTH_ADDRESS));
        for n in 0..5 {
            let c = CASES + 16 * n;
            let (rest, total) = (word_value(c + 4), word_value(c + 6));
            let Some(&kind_value) = ram.get(c) else { continue };
            // Kinds 4 and 6: counter decremented AFTER the drawing. At zero, the last step has just been drawn as long as
            // the slot is marked (a one-image flash, `Sg_FadeInW(1)` of Game Over, has only that one).
            let last_value = rest == 0 && matches!(kind_value, 4 | 6) && actives >> n & 1 != 0;
            if total <= 0 || (rest <= 0 && !last_value) { continue; }
            let color_value = [ram[c + 1], ram[c + 2], ram[c + 3]];
            let part = |n: i32, full_value: i32| (n.min(total) * full_value / total) as f32;
            match kind_value {
                0 if width_value == SCREEN_WIDTH => p.chain_on = Some((total as f32 / 128.0).min(1.0)),
                // `Sg_Blur`: counter at 1 as long as the blur lasts, h6 = weight.
                1 if width_value == SCREEN_WIDTH => p.blur = Some(total as f32 / 128.0),
                2 => p.fades.push(FadePost::from_black(127.0 - part(rest, 127))),
                // The counter stops at 1: black, or full colour, until the next order.
                3 => p.fades.push(FadePost::from_black(if rest == 1 { 0.0 } else { part(rest, 127) })),
                5 => p.fades.push(FadePost::to_color(color_value, if rest == 1 { 255.0 } else { 255.0 - part(rest, 255) })),
                // Counter decremented after the drawing.
                4 => p.fades.push(FadePost::to_color(color_value, part(rest + 1, 255))),
                6 => p.fades.push(FadePost::to_color(color_value, part(rest + 1, 127))),
                7 => p.fades.push(FadePost::to_color(color_value, total as f32)),
                8 => p.fades.push(FadePost::remove_color(color_value, total as f32)),
                _ => {}
            }
        }
        p.raw_strips = [0, 1, 2, 3].map(|i| ram.get((STRIPS_BYTES_ADDRESS + i) as usize).copied().unwrap_or(0));
        p.mask_flag = ram.get(MASK_FLAG_ADDRESS as usize).copied().unwrap_or(0);
        p
    }
}

/// Layout of the shader uniform (post.wgsl, `Parametres`).
#[repr(C)]
#[derive(Clone, Copy)]
struct UniformPost {
    rect: [f32; 4],
    scene_size: [f32; 2],
    target_size: [f32; 2],
    strips: [f32; 2],
    /// Blur weight, then 1 if active, plus the share of the image before the previous one.
    blur: [f32; 2],
    fades_color: [[f32; 4]; FADE_MAX],
    fades_a: [[f32; 4]; FADE_MAX],
    fades_b: [[f32; 4]; FADE_MAX],
    chain_on: [f32; 4],
    /// z of the two focus planes, in depth 0..1.
    plans: [f32; 4],
}

impl UniformPost {
    fn empty_value() -> UniformPost {
        // Only floats: zero everywhere is valid.
        unsafe { std::mem::zeroed() }
    }
}

/// Internal target: the scene is rendered there (internal resolution), then read back by the post pass.
pub struct InternalTarget {
    pub texture: wgpu::Texture,
    pub view_value: wgpu::TextureView,
    pub depth_value: wgpu::TextureView,
    pub width_value: u32,
    pub height_value: u32,
}

impl InternalTarget {
    /// Internal resolution texture `scale_value` x (512x416), ready for `Engine::image`.
    pub fn new_data(m: &Engine, scale_value: u32) -> InternalTarget {
        InternalTarget::aux_dimensions(m, SCREEN_WIDTH * scale_value.max(1), SCREEN_HEIGHT * scale_value.max(1))
    }
    pub fn aux_dimensions(m: &Engine, width_value: u32, height_value: u32) -> InternalTarget {
        let texture = m.device.create_texture(&wgpu::TextureDescriptor {
            label: None,
            size: wgpu::Extent3d { width: width_value, height: height_value, depth_or_array_layers: 1 },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: FORMAT,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT
                | wgpu::TextureUsages::TEXTURE_BINDING
                | wgpu::TextureUsages::COPY_SRC,
            view_formats: &[],
        });
        let view_value = texture.create_view(&Default::default());
        let depth_value = m.depth_value(width_value.max(1), height_value.max(1));
        InternalTarget { texture, view_value, depth_value, width_value, height_value }
    }
}

/// Post-processing pass: pipelines (full screen + deformation), frozen photo, uniform.
pub struct Post {
    module_universal: wgpu::Buffer,
    link_universal: wgpu::BindGroup,
    plan_image: wgpu::BindGroupLayout,
    filter_value: wgpu::Sampler,
    tube_full: wgpu::RenderPipeline,
    /// Scene without any effect: simple scaling.
    tube_copy: wgpu::RenderPipeline,
    /// `tube_copy` with smooth edges.
    tube_smooth: wgpu::RenderPipeline,
    /// FSR 1, created at first use: upscaling, sharpening, and upscaling with the screen effects (2D pass).
    tubes_fsr: Option<[wgpu::RenderPipeline; 3]>,
    /// Player's choice: a scene smaller than its target is enlarged by FSR, then sharpened at presentation.
    pub fsr: bool,
    plan_frame: (wgpu::ShaderModule, wgpu::PipelineLayout),
    /// Player's choice: smooth edges when the scene has no other effect to receive in this pass.
    pub smooth: bool,
    /// Fills the sides of a 4:3 image up to 16:9 (see `sides`).
    pub widen: bool,
    /// The image to widen: 1 = title screen, 2 = logo on a plain background, 0 = anything else.
    pub title: u8,
    /// The image that the sides continue, if it is not the displayed one: a settings menu is not reflected.
    pub sides_from: Option<wgpu::TextureView>,
    sides: Option<crate::borders::Sides>,
    /// `tube_full` in a depth pass (see `apply_then`).
    tube_full_2d: wgpu::RenderPipeline,
    tube_distort: wgpu::RenderPipeline,
    /// Deformation vertices, kept from one image to the next; recreated only if they grow.
    vertices_distort: Option<wgpu::Buffer>,
    format: wgpu::TextureFormat,
    photo: wgpu::Texture,
    photo_view: wgpu::TextureView,
    photo_size: [u32; 2],
    /// The photo contains a valid capture of the scene (see `capture`).
    pub photo_present: bool,
    tube_setting_at_point: wgpu::RenderPipeline,
    /// Image displayed on the previous turn (blur); absent before the first `remember`.
    previous: Option<CopyValue>,
    /// The one before it, for the intermediate images.
    older: Option<CopyValue>,
    photo_effects: Option<CopyValue>,
    /// Working copy for the focus (the scene cannot be read while being written).
    work_value: Option<CopyValue>,
    /// Last link and its views [scene, photo, previous, older]: redone only if one of them changes.
    link_guard: Option<([wgpu::TextureView; 4], wgpu::BindGroup)>,
    /// Current content of the uniform: sent back to the GPU only if it changes.
    uniform: Vec<u8>,
}

/// Texture copied on the GPU, read by the shaders.
struct CopyValue {
    texture: wgpu::Texture,
    view_value: wgpu::TextureView,
}

impl CopyValue {
    /// Copies `source` into `old_value` (recreated if the size changes).
    fn de(m: &Engine, old_value: Option<CopyValue>, source: &wgpu::Texture) -> CopyValue {
        let size_value = source.size();
        let c = old_value.filter(|c| c.texture.size() == size_value).unwrap_or_else(|| {
            let texture = m.device.create_texture(&wgpu::TextureDescriptor {
                label: None,
                size: size_value,
                mip_level_count: 1,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format: source.format(),
                usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
                view_formats: &[],
            });
            let view_value = texture.create_view(&Default::default());
            CopyValue { texture, view_value }
        });
        let mut e = m.device.create_command_encoder(&Default::default());
        e.copy_texture_to_texture(source.as_image_copy(), c.texture.as_image_copy(), size_value);
        m.file.submit([e.finish()]);
        c
    }
}

impl Engine {
    /// Like `image`, but keeps the depth: necessary before `Post::setting_at_point`.
    pub fn image_with_depth(&self, target_value: &wgpu::TextureView, depth_value: &wgpu::TextureView, drawings: impl FnOnce(&mut wgpu::RenderPass)) {
        let c = self.background.load(std::sync::atomic::Ordering::Relaxed).to_le_bytes().map(|v| v as f64 / 255.0);
        let background = wgpu::Color { r: c[0], g: c[1], b: c[2], a: 1.0 };
        let mut e = self.device.create_command_encoder(&Default::default());
        drawings(&mut e.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: None,
            color_attachments: &[Some(wgpu::RenderPassColorAttachment { view: target_value, resolve_target: None, ops: wgpu::Operations { load: wgpu::LoadOp::Clear(background), store: wgpu::StoreOp::Store } })],
            depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment { view: depth_value, depth_ops: Some(wgpu::Operations { load: wgpu::LoadOp::Clear(0.0), store: wgpu::StoreOp::Store }), stencil_ops: None }),
            ..Default::default()
        }));
        self.file.submit([e.finish()]);
    }
}

impl Post {
    /// Side bands of a wide image: created at start-up rather than at the first 4:3 scene.
    pub fn prepare_sides(&mut self, m: &Engine) {
        if self.sides.is_none() { self.sides = Some(crate::borders::Sides::new_value(m, self.format)); }
    }

    /// `format`: format of the final target (FORMAT for a texture, format of the
    /// surface for a window — see presenter.rs).
    pub fn new_value(m: &Engine, format: wgpu::TextureFormat) -> Post {
        let plan_universal = m.device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: None,
            entries: &[wgpu::BindGroupLayoutEntry {
                binding: 0,
                visibility: wgpu::ShaderStages::FRAGMENT | wgpu::ShaderStages::VERTEX,
                count: None,
                ty: wgpu::BindingType::Buffer { ty: wgpu::BufferBindingType::Uniform, has_dynamic_offset: false, min_binding_size: None },
            }],
        });
        let plan_image = m.device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: None,
            entries: &[
                wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    count: None,
                    ty: wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Float { filterable: true },
                        view_dimension: wgpu::TextureViewDimension::D2,
                        multisampled: false,
                    },
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 1,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    count: None,
                    ty: wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Float { filterable: true },
                        view_dimension: wgpu::TextureViewDimension::D2,
                        multisampled: false,
                    },
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 3,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    count: None,
                    ty: wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Float { filterable: true },
                        view_dimension: wgpu::TextureViewDimension::D2,
                        multisampled: false,
                    },
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 4,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    count: None,
                    ty: wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Float { filterable: true },
                        view_dimension: wgpu::TextureViewDimension::D2,
                        multisampled: false,
                    },
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 2,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    count: None,
                    ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                },
            ],
        });
        let module_universal = m.device.create_buffer(&wgpu::BufferDescriptor {
            label: None,
            size: std::mem::size_of::<UniformPost>() as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let link_universal = m.device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: None,
            layout: &plan_universal,
            entries: &[wgpu::BindGroupEntry { binding: 0, resource: module_universal.as_entire_binding() }],
        });
        let filter_value = m.device.create_sampler(&wgpu::SamplerDescriptor {
            address_mode_u: wgpu::AddressMode::ClampToEdge,
            address_mode_v: wgpu::AddressMode::ClampToEdge,
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            ..Default::default()
        });
        let code = m.device.create_shader_module(wgpu::include_wgsl!("post.wgsl"));
        let plan = m.device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: None,
            bind_group_layouts: &[&plan_universal, &plan_image],
            push_constant_ranges: &[],
        });
        let target_value = [Some(wgpu::ColorTargetState { format, blend: None, write_mask: wgpu::ColorWrites::ALL })];
        let tube_frame = |fragment: &str, depth_value: bool| Self::tube_frame(m, &code, &plan, &target_value, fragment, depth_value);
        let tube_smooth = tube_frame("fragment_smooth", false);
        let (tube_full, tube_copy, tube_full_2d) = (tube_frame("fragment_full", false), tube_frame("fragment_copy", false), tube_frame("fragment_full", true));
        let target_distort = [Some(wgpu::ColorTargetState {
            format,
            blend: Some(wgpu::BlendState {
                color: wgpu::BlendComponent {
                    src_factor: wgpu::BlendFactor::SrcAlpha,
                    dst_factor: wgpu::BlendFactor::OneMinusSrcAlpha,
                    operation: wgpu::BlendOperation::Add,
                },
                alpha: wgpu::BlendComponent {
                    src_factor: wgpu::BlendFactor::Zero,
                    dst_factor: wgpu::BlendFactor::One,
                    operation: wgpu::BlendOperation::Add,
                },
            }),
            write_mask: wgpu::ColorWrites::ALL,
        })];
        let tube_distort = m.device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: None,
            layout: Some(&plan),
            vertex: wgpu::VertexState {
                module: &code,
                entry_point: Some("distort_vertex"),
                compilation_options: Default::default(),
                buffers: &[wgpu::VertexBufferLayout {
                    array_stride: std::mem::size_of::<VertexDistortPost>() as u64,
                    step_mode: wgpu::VertexStepMode::Vertex,
                    attributes: &wgpu::vertex_attr_array![0 => Float32x2, 1 => Float32x2, 2 => Float32],
                }],
            },
            primitive: Default::default(),
            depth_stencil: None,
            multisample: Default::default(),
            fragment: Some(wgpu::FragmentState { module: &code, entry_point: Some("fragment_distort"), compilation_options: Default::default(), targets: &target_distort }),
            multiview: None,
            cache: None,
        });
        // Focus: 64/128 blend under the test z >= (GS ZTST 2), depth never written.
        let tube_setting_at_point = m.device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: None,
            layout: Some(&plan),
            vertex: wgpu::VertexState { module: &code, entry_point: Some("plan_vertex"), compilation_options: Default::default(), buffers: &[] },
            primitive: Default::default(),
            depth_stencil: Some(wgpu::DepthStencilState {
                format: crate::DEPTH,
                depth_write_enabled: false,
                depth_compare: wgpu::CompareFunction::GreaterEqual,
                stencil: Default::default(),
                bias: Default::default(),
            }),
            multisample: Default::default(),
            fragment: Some(wgpu::FragmentState {
                module: &code,
                entry_point: Some("fragment_plan"),
                compilation_options: Default::default(),
                targets: &[Some(wgpu::ColorTargetState {
                    format: FORMAT,
                    blend: target_distort[0].as_ref().and_then(|c| c.blend),
                    write_mask: wgpu::ColorWrites::ALL,
                })],
            }),
            multiview: None,
            cache: None,
        });
        // Dummy 1x1 photo: the group 1 link is always complete, even before any capture.
        let photo = m.device.create_texture(&wgpu::TextureDescriptor {
            label: None,
            size: wgpu::Extent3d { width: 1, height: 1, depth_or_array_layers: 1 },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
        });
        let photo_view = photo.create_view(&Default::default());
        Post {
            module_universal,
            link_universal,
            plan_image,
            filter_value,
            tube_full,
            tube_copy,
            tube_smooth,
            tubes_fsr: None,
            fsr: false,
            plan_frame: (code, plan),
            smooth: false,
            widen: false,
            title: 0,
            sides_from: None,
            sides: None,
            tube_full_2d,
            tube_distort,
            format,
            photo,
            photo_view,
            photo_size: [1, 1],
            photo_present: false,
            tube_setting_at_point,
            previous: None,
            older: None,
            photo_effects: None,
            vertices_distort: None,
            work_value: None,
            link_guard: None,
            uniform: Vec::new(),
        }
    }

    /// Freezes the scene: GPU texture->texture copy of the internal scene to the photo
    /// (never a processor reread). To call after rendering the scene, before the
    /// image where the cross-fade will be applied; recreates the photo if the size changes.
    pub fn capture(&mut self, m: &Engine, scene: &InternalTarget) {
        let size_value = [scene.width_value, scene.height_value];
        if self.photo_size != size_value || self.format != FORMAT {
            self.photo = m.device.create_texture(&wgpu::TextureDescriptor {
                label: None,
                size: wgpu::Extent3d { width: size_value[0], height: size_value[1], depth_or_array_layers: 1 },
                mip_level_count: 1,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format: self.format,
                usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
                view_formats: &[],
            });
            self.photo_view = self.photo.create_view(&Default::default());
            self.photo_size = size_value;
        }
        let mut e = m.device.create_command_encoder(&Default::default());
        e.copy_texture_to_texture(
            scene.texture.as_image_copy(),
            self.photo.as_image_copy(),
            wgpu::Extent3d { width: size_value[0], height: size_value[1], depth_or_array_layers: 1 },
        );
        m.file.submit([e.finish()]);
        self.photo_present = true;
    }

    /// Keeps the final image of the turn (after the 2D) for the blur of the next turn: GPU copy,
    /// to call once per game image, after `apply`.
    pub fn remember(&mut self, m: &Engine, image: &InternalTarget) {
        let free = std::mem::replace(&mut self.older, self.previous.take());
        self.previous = Some(CopyValue::de(m, free, &image.texture));
    }

    /// Screen photo requested by a game effect: GPU copy kept until the next one.
    pub fn photograph(&mut self, m: &Engine, image: &wgpu::Texture) { self.photo_effects = Some(CopyValue::de(m, self.photo_effects.take(), image)); }
    pub fn photo_effects(&self) -> Option<&wgpu::TextureView> { self.photo_effects.as_ref().map(|c| &c.view_value) }

    /// Image memorised on the previous turn.
    pub fn previous(&self) -> Option<&wgpu::TextureView> { self.previous.as_ref().map(|c| &c.view_value) }

    /// The blur has stopped: its next image must not reuse an old copy.
    pub fn previous_forget(&mut self) { (self.previous, self.older) = (None, None); }

    /// Game focus, applied to the scene itself: one pass per plane, in
    /// order. The scene must have been drawn by `Engine::image_with_depth`.
    pub fn setting_at_point(&mut self, m: &Engine, scene: &InternalTarget, plans: [u32; 2]) {
        let last_data = plans.iter().rposition(|&p| p != 0);
        for (k, _) in plans.iter().enumerate().filter(|p| *p.1 != 0) {
            // After the last plane nobody reads the depth any more: a tile-based GPU does not have to copy it to memory.
            // (`depth_ops` absent: read-only, content kept for the next plane.)
            let discard = (last_data == Some(k)).then_some(wgpu::Operations { load: wgpu::LoadOp::Load, store: wgpu::StoreOp::Discard });
            let work_value = CopyValue::de(m, self.work_value.take(), &scene.texture);
            let mut u = UniformPost::empty_value();
            u.scene_size = [scene.width_value as f32, scene.height_value as f32];
            u.plans = [plans[0] as f32 / 16_777_216.0, plans[1] as f32 / 16_777_216.0, 0.0, 0.0];
            self.rule(m, &u);
            let link_image = self.link_value(m, &work_value.view_value);
            let mut e = m.device.create_command_encoder(&Default::default());
            {
                let mut p = e.begin_render_pass(&wgpu::RenderPassDescriptor {
                    label: None,
                    color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                        view: &scene.view_value,
                        resolve_target: None,
                        ops: wgpu::Operations { load: wgpu::LoadOp::Load, store: wgpu::StoreOp::Store },
                    })],
                    depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment { view: &scene.depth_value, depth_ops: discard, stencil_ops: None }),
                    ..Default::default()
                });
                p.set_bind_group(0, &self.link_universal, &[]);
                p.set_bind_group(1, &link_image, &[]);
                p.set_pipeline(&self.tube_setting_at_point);
                p.draw(3 * k as u32..3 * k as u32 + 3, 0..1);
            }
            m.file.submit([e.finish()]);
            self.work_value = Some(work_value);
        }
    }

    /// Uniform of the next pass (each send allocates a pass buffer: nothing if the content is already there).
    fn rule(&mut self, m: &Engine, u: &UniformPost) {
        let content_value = bytes_value(std::slice::from_ref(u));
        if self.uniform == content_value { return; }
        m.file.write_buffer(&self.module_universal, 0, content_value);
        self.uniform = content_value.to_vec();
    }

    /// Link to the scene (view), the photo and the previous image. Kept from one pass to the next according to the IDENTITY of the views:
    /// the size alone would reuse the view of another scene of the same size (measured bug).
    fn link_value(&mut self, m: &Engine, scene: &wgpu::TextureView) -> wgpu::BindGroup {
        let previous = self.previous.as_ref().map_or(&self.photo_view, |c| &c.view_value);
        let older = self.older.as_ref().map_or(previous, |c| &c.view_value);
        if let Some((views, link_value)) = &self.link_guard {
            if views[0] == *scene && views[1] == self.photo_view && views[2] == *previous && views[3] == *older { return link_value.clone(); }
        }
        let views = [scene.clone(), self.photo_view.clone(), previous.clone(), older.clone()];
        let link_value = m.device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: None,
            layout: &self.plan_image,
            entries: &[
                wgpu::BindGroupEntry { binding: 0, resource: wgpu::BindingResource::TextureView(scene) },
                wgpu::BindGroupEntry { binding: 3, resource: wgpu::BindingResource::TextureView(previous) },
                wgpu::BindGroupEntry { binding: 4, resource: wgpu::BindingResource::TextureView(older) },
                wgpu::BindGroupEntry { binding: 1, resource: wgpu::BindingResource::TextureView(&self.photo_view) },
                wgpu::BindGroupEntry { binding: 2, resource: wgpu::BindingResource::Sampler(&self.filter_value) },
            ],
        });
        self.link_guard = Some((views, link_value.clone()));
        link_value
    }

    /// Uniform and link of `parameters`; also returns true if the scene is only scaled.
    fn prepare(&mut self, m: &Engine, scene: &InternalTarget, parameters: &ParametersPost, target_size: [u32; 2]) -> (wgpu::BindGroup, bool) {
        let mut u = UniformPost::empty_value();
        u.rect = ParametersPost::rect_center(target_size, [scene.width_value, scene.height_value], parameters.aspect);
        u.scene_size = [scene.width_value as f32, scene.height_value as f32];
        u.target_size = [target_size[0] as f32, target_size[1] as f32];
        u.strips = parameters.strips;
        if let (Some(weight), true) = (parameters.blur, self.previous.is_some()) {
            u.blur = [weight, 1.0 + if self.older.is_some() { parameters.blur_older } else { 0.0 }];
        }
        for (i, f) in parameters.fades.iter().take(FADE_MAX).enumerate() {
            u.fades_color[i] = [f.color_value[0], f.color_value[1], f.color_value[2], f.alpha];
            u.fades_a[i] = [f.fix, f.a as f32, f.b as f32, f.c as f32];
            u.fades_b[i] = [f.d as f32, 1.0, 0.0, 0.0];
        }
        // Window (framed at 4:3) or OpenGL screen (flipped): opaque output. The internal filters have neither.
        u.fades_b[0][2] = if parameters.return_it || parameters.aspect > 0.0 { 1.0 } else { 0.0 };
        let active_chain_on = parameters.chain_on.is_some() && self.photo_present;
        u.chain_on = [
            parameters.chain_on.unwrap_or(0.0).clamp(0.0, 1.0),
            if active_chain_on { 1.0 } else { 0.0 },
            if active_chain_on { 1.0 } else { 0.0 },
            if parameters.return_it { 1.0 } else { 0.0 },
        ];
        let copy = parameters.fades.is_empty() && !active_chain_on && u.blur[1] == 0.0 && u.strips.iter().all(|&b| b <= 0.0);
        self.rule(m, &u);
        (self.link_value(m, &scene.view_value), copy)
    }

    fn tube_frame(m: &Engine, code: &wgpu::ShaderModule, plan: &wgpu::PipelineLayout, target_value: &[Option<wgpu::ColorTargetState>], fragment: &str, depth_value: bool) -> wgpu::RenderPipeline {
        m.device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: None,
            layout: Some(plan),
            vertex: wgpu::VertexState { module: code, entry_point: Some("frame_vertex"), compilation_options: Default::default(), buffers: &[] },
            primitive: wgpu::PrimitiveState { topology: wgpu::PrimitiveTopology::TriangleStrip, ..Default::default() },
            // Pass shared with the 2D: depth present, neither tested nor written.
            depth_stencil: depth_value.then(|| wgpu::DepthStencilState {
                format: crate::DEPTH,
                depth_write_enabled: false,
                depth_compare: wgpu::CompareFunction::Always,
                stencil: Default::default(),
                bias: Default::default(),
            }),
            multisample: Default::default(),
            fragment: Some(wgpu::FragmentState { module: code, entry_point: Some(fragment), compilation_options: Default::default(), targets: target_value }),
            multiview: None,
            cache: None,
        })
    }

    fn prepare_fsr(&mut self, m: &Engine) {
        if !self.fsr { self.tubes_fsr = None; return; }
        if self.tubes_fsr.is_some() { return; }
        let target_value = [Some(wgpu::ColorTargetState { format: self.format, blend: None, write_mask: wgpu::ColorWrites::ALL })];
        let (code, plan) = &self.plan_frame;
        self.tubes_fsr = Some([("fragment_enlarged", false), ("fragment_sharpness", false), ("fragment_full_enlarged", true)].map(|(f, z)| Self::tube_frame(m, code, plan, &target_value, f, z)));
    }

    /// Applies `parameters`: one pass on `target_value` (view, size `target_size`).
    /// The deformation is drawn in the same pass, after the full screen.
    /// Source of the deformation: the current scene (copy of the image in progress in
    /// applique_deforme), or the frozen photo if `chain_on` is active with a photo —
    /// in that case the moved pixels do not go through the cross-fade (limit noted).
    pub fn apply(&mut self, m: &Engine, scene: &InternalTarget, parameters: &ParametersPost, target_value: &wgpu::TextureView, target_size: [u32; 2]) {
        self.prepare_fsr(m);
        let (link_image, copy) = self.prepare(m, scene, parameters, target_size);
        let vertices_distort = if parameters.distort.is_empty() {
            None
        } else {
            let bytes_value = bytes_value(&parameters.distort);
            if self.vertices_distort.as_ref().is_none_or(|b| b.size() < bytes_value.len() as u64) {
                self.vertices_distort = Some(m.device.create_buffer(&wgpu::BufferDescriptor { label: None, size: (bytes_value.len() as u64).next_power_of_two(),
                    usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST, mapped_at_creation: false }));
            }
            let b = self.vertices_distort.as_ref().unwrap();
            m.file.write_buffer(b, 0, bytes_value);
            Some(b)
        };
        let mut e = m.device.create_command_encoder(&Default::default());
        let sides = crate::borders::frame_value(target_size, [scene.width_value, scene.height_value], parameters.aspect).filter(|_| self.widen).map(|c| {
            let sides = self.sides.get_or_insert_with(|| crate::borders::Sides::new_value(m, self.format));
            sides.prepare(m, &mut e, self.sides_from.as_ref().unwrap_or(&scene.view_value), c, parameters.return_it, self.title);
            &*sides
        });
        {
            let mut p = e.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: None,
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: target_value,
                    resolve_target: None,
                    ops: wgpu::Operations { load: wgpu::LoadOp::Clear(wgpu::Color::BLACK), store: wgpu::StoreOp::Store },
                })],
                depth_stencil_attachment: None,
                ..Default::default()
            });
            if let Some(c) = sides.filter(|_| self.title == 0) { c.draw_value(&mut p); }
            p.set_bind_group(0, &self.link_universal, &[]);
            p.set_bind_group(1, &link_image, &[]);
            let enlarge = scene.height_value < target_size[1];
            p.set_pipeline(if let (true, Some(t)) = (copy, &self.tubes_fsr) { &t[!enlarge as usize] } else if copy && self.smooth { &self.tube_smooth } else if copy { &self.tube_copy } else { &self.tube_full });
            p.draw(0..4, 0..1);
            if let Some(b) = &vertices_distort {
                p.set_pipeline(&self.tube_distort);
                p.set_vertex_buffer(0, b.slice(..));
                p.draw(0..parameters.distort.len() as u32, 0..1);
            }
            // The extended title screen covers the last columns of the image.
            if let Some(c) = sides.filter(|_| self.title != 0) { c.draw_value(&mut p); }
        }
        m.file.submit([e.finish()]);
    }

    /// `apply` then `over` (the 2D that the filters do not touch) in the SAME pass: on a tile-based GPU, the image
    /// is not written to memory then reread between the two. `Post` must be created for `FORMAT`.
    pub fn apply_then(&mut self, m: &Engine, scene: &InternalTarget, parameters: &ParametersPost, target_value: &InternalTarget, over: impl FnOnce(&mut wgpu::RenderPass)) {
        let size_value = [target_value.width_value, target_value.height_value];
        if !parameters.distort.is_empty() {
            self.apply(m, scene, parameters, &target_value.view_value, size_value);
            return m.per_over(&target_value.view_value, &target_value.depth_value, over);
        }
        self.prepare_fsr(m);
        let (link_image, _) = self.prepare(m, scene, parameters, size_value);
        let mut e = m.device.create_command_encoder(&Default::default());
        {
            let mut p = e.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: None,
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &target_value.view_value,
                    resolve_target: None,
                    ops: wgpu::Operations { load: wgpu::LoadOp::Clear(wgpu::Color::BLACK), store: wgpu::StoreOp::Store },
                })],
                depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                    view: &target_value.depth_value,
                    depth_ops: Some(wgpu::Operations { load: wgpu::LoadOp::Clear(0.0), store: wgpu::StoreOp::Discard }),
                    stencil_ops: None,
                }),
                ..Default::default()
            });
            p.set_bind_group(0, &self.link_universal, &[]);
            p.set_bind_group(1, &link_image, &[]);
            p.set_pipeline(match &self.tubes_fsr { Some(t) if scene.height_value < size_value[1] => &t[2], _ => &self.tube_full_2d });
            p.draw(0..4, 0..1);
            over(&mut p);
        }
        m.file.submit([e.finish()]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rect_4_3_in_window() {
        // 16:9 window, aimed at 4:3: side bars, full height.
        let r = ParametersPost::rect_center([1600, 900], [512, 416], 4.0 / 3.0);
        assert!((r[3] - 1.0).abs() < 1e-6 && r[2] > 0.7 && r[2] < 0.8 && (r[0] - (1.0 - r[2]) / 2.0).abs() < 1e-6);
        // Square window, aimed at 4:3: top/bottom bars.
        let r = ParametersPost::rect_center([512, 512], [512, 416], 4.0 / 3.0);
        assert!((r[2] - 1.0).abs() < 1e-6 && r[3] < 0.8);
        // Aspect 0: the scene's ratio is kept (`adapter` zero = no stretching).
        let r = ParametersPost::rect_center([512, 416], [512, 416], 0.0);
        assert_eq!(r, [0.0, 0.0, 1.0, 1.0]);
    }

    #[test]
    fn fade_ram_active_and_repos() {
        let mut ram = vec![0u8; 0x580460];
        ram[0x307f40..0x307f44].copy_from_slice(&512u32.to_le_bytes());
        assert!(ParametersPost::from_ram(&ram).fades.is_empty());
        let mut pose = |case: usize, kind_value: u8, rest: i16, total: i16| {
            let c = 0x5803d8 + 16 * case;
            ram[c] = kind_value;
            ram[c + 1..c + 4].fill(255);
            ram[c + 4..c + 6].copy_from_slice(&rest.to_le_bytes());
            ram[c + 6..c + 8].copy_from_slice(&total.to_le_bytes());
            ParametersPost::from_ram(&ram)
        };
        // From black: 127 - 176*127/180 = 3.
        let f = pose(4, 2, 176, 180).fades[0];
        assert_eq!(([f.a, f.b, f.c, f.d], f.fix), ([1, 2, 2, 2], 3.0 / 128.0));
        // Towards black, finished: full black.
        assert_eq!(pose(4, 3, 1, 30).fades[0].fix, 0.0);
        // Cross-fade halfway, applied before the fade.
        assert_eq!(pose(0, 0, 1, 64).chain_on, Some(0.5));
        assert_eq!(pose(4, 3, 0, 30).fades.len(), 0);
    }

    #[test]
    fn last_flash_step() {
        // Sg_Flash(1, ...) then Sg_DrawFilter: counter already at 0, drawn at 127/128, slot still marked.
        let mut ram = vec![0u8; 0x580460];
        ram[0x5803f8..0x580400].copy_from_slice(&[6, 255, 0, 0, 0, 0, 1, 0]);
        assert!(ParametersPost::from_ram(&ram).fades.is_empty());
        ram[0x580428] = 4;
        assert_eq!(ParametersPost::from_ram(&ram).fades, [FadePost::to_color([255, 0, 0], 127.0)]);
    }

    #[test]
    fn scene_hidden_per_fade() {
        let with_value = |fades: Vec<FadePost>| ParametersPost { fades, ..Default::default() }.fixed_color();
        assert_eq!(with_value(vec![]), None);
        assert_eq!(with_value(vec![FadePost::from_black(0.0)]), Some([0; 3]));
        assert_eq!(with_value(vec![FadePost::from_black(1.0)]), None);
        assert_eq!(with_value(vec![FadePost::to_color([255; 3], 255.0)]), Some([255; 3]));
        assert_eq!(with_value(vec![FadePost::to_color([255; 3], 127.0)]), None);
        assert_eq!(with_value(vec![FadePost::to_color([51, 102, 255], 128.0)]), Some([51, 102, 255]));
        // Beyond 128, an average colour overshoots: the scene shows through as a negative.
        assert_eq!(with_value(vec![FadePost::to_color([128; 3], 255.0)]), None);
        // A partial veil laid on a full black stays flat; a black laid on a veil too.
        assert_eq!(with_value(vec![FadePost::from_black(0.0), FadePost::to_color([255; 3], 64.0)]), Some([128; 3]));
        assert_eq!(with_value(vec![FadePost::to_color([255; 3], 64.0), FadePost::from_black(0.0)]), Some([0; 3]));
    }

    #[test]
    fn blur_and_setting_at_point_ram() {
        let mut ram = vec![0u8; 0x580460];
        ram[0x307f40..0x307f44].copy_from_slice(&512u32.to_le_bytes());
        // Sg_Blur(96).
        ram[0x5803e8] = 1;
        ram[0x5803ec] = 1;
        ram[0x5803ee] = 96;
        for (a, v) in [(0x580430, 0x10000u32), (0x580434, 0x20000), (0x580440, 1)] {
            ram[a..a + 4].copy_from_slice(&v.to_le_bytes());
        }
        let p = ParametersPost::from_ram(&ram);
        assert_eq!((p.blur, p.setting_at_point), (Some(0.75), [0, 0]));
        ram[0x580444] = 1;
        assert_eq!(ParametersPost::from_ram(&ram).setting_at_point, [0x10000, 0x20000]);
    }

    #[test]
    fn requires_passage_without_effect() {
        let p = ParametersPost::default();
        assert!(!p.requires_passage([512, 416], [512, 416]));
        assert!(p.requires_passage([1024, 832], [512, 416]));
        let mut b = ParametersPost::default();
        b.strips = [0.1, 0.0];
        assert!(b.requires_passage([512, 416], [512, 416]));
    }
}
