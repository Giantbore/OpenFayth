//! Layer of the spells and battle effects (disc modules loaded at 0x01B00000).
//! All the ppp drawings of the modules (and the shapes / meshes of the "Opus" engine) end up in two functions of the
//! executable: `op_shape_draw` (shape packet) and `op1_md_draw` (OMD mesh). The game records their calls
//! (arguments + copied request and matrix) instead of emitting packets; here we READ the shape or the mesh in RAM
//! and reuse the readers and the GPU of the `effects_value` layer (instanced quads). No GS packet is read.
//! Origin: ref/ffxdecomp include/ffx/types_atel.h (ShapeDrawParams), model_draw_types.h (OpMdDrawReq).
use crate::color_ramps::{self, Ramp};
use std::collections::HashMap;
use crate::effects::{packet_model, packet_faces, packet_reflection, packet_sprites_z, range_faces, rank_depth, Skin, Reflection, Sorting, RANK_IMMEDIATE, Ram, Sprite, Textures, TEX0_PHOTO, TEX0_PREVIOUS};

/// void *op_shape_draw(OpShapePacket *a0, ShapeDrawParams *a1)
/// Battle-effect blur: the previous image redrawn on top, in the list (`opp_blur`) or straight away.
pub const OPP_BLUR: u32 = 0x002a_edc0;
pub const OPUS_BLUR_PATH3: u32 = 0x002a_efb8;
/// `ScriptThread.sub`.
pub const THREAD_OBJECT: u32 = 0x220;

/// Sprite of a blur object (`ScriptSub`): centre, half-dimensions, blend and modulation read in RAM.
pub fn blur(ram: &[u8], object: u32) -> Sprite {
    let r = Ram(ram);
    let o = object & 0x01ff_ffff;
    let (x, y) = (2048.0 + r.f32(o + 0x90), 2048.0 + r.f32(o + 0x94));
    // Whole dimensions, height brought back to 416 lines for 512.
    let (l, h) = (r.f32(o + 0x30).trunc(), r.f32(o + 0x34).trunc() * 13.0 / 16.0);
    let mut color_value: [u8; 4] = std::array::from_fn(|i| r.u8(o + 0xc8 + i as u32));
    // C bits of the ALPHA register: 2 = fixed opacity.
    let (mut blend_value, fixed) = (r.u8(o + 0xc2), r.u8(o + 0xc3));
    if blend_value & 0x30 == 0x20 { color_value[3] = fixed; blend_value &= !0x30; }
    let v = 416.0 / 512.0;
    Sprite { corners: [[x - l, y - h], [x + l, y - h], [x - l, y + h], [x + l, y + h]].map(|[x, y]| [x, y, 0.0, 1.0]), uv: [[0.0, 0.0], [1.0, 0.0], [0.0, v], [1.0, v]],
        colors: [color_value; 4], repeat: false, tex0: TEX0_PREVIOUS, anime: None, blend_value, emitter_value: 0, without_z: true, write_z: false, ident: 0, mist: Default::default() }
}

/// op_md_ref_nolight(OmdH *, OpMdDrawReq *, Oef2Texture *, float): glass reflection of the fragments.
pub const OP_MD_REF_NOLIGHT: u32 = 0x002c_a930;
/// op_flash_ot(packet, colour, ALPHA, FIX): flat colour over the whole screen, after the particles (effect lightning).
pub const OP_FLASH_OT: u32 = 0x002b_2f30;
/// rcefColorDrawBuffered(_, packet, colour, ALPHA, FIX) and rcefColorDrawImmediate(_, colour, ALPHA, FIX): the same flat fill, placed
/// after the actors and before the sorted list (the scene darkens, the effect stays vivid).
pub const VEIL_SCENE: u32 = 0x001a_04d8;
pub const VEIL_SCENE_DIRECT: u32 = 0x001a_0700;
/// The flat fills come after all the sorted drawings.
const RANK_LIGHTNING: i32 = i32::MAX;

/// Ground torn up by an effect: the scenery seen from above becomes a texture, drawn by the GPU.
#[derive(Clone, Debug)]
pub struct FloorEffect { pub tbp: u32, /** Vertices of the map -> pixels of the texture (game convention, centre 2048). */ pub matrix: [[f32; 4]; 4], pub size_value: [u32; 2] }

/// yiRectToOMD(..., matrix, min, max): cuts the ground; yiPolyTexMapXZ(mesh, min, max, height, scale, frame, scissor): lays its texture.
pub const YI_RECT_TO_OMD: u32 = 0x0017_3b90;
pub const YI_POLY_TEX_MAP_XZ: u32 = 0x0018_55c0;

/// `locale`: vertices of the map -> frame of the effect; bounds of `yiPolyTexMapXZ` (z is already reversed).
pub fn floor_effect(locale: &[[f32; 4]; 4], min: [f32; 3], max: [f32; 3], frame: u64, scissor: u64) -> Option<FloorEffect> {
    let bits = |v: u64, d: u32| (v >> d & 0x7ff) as u32;
    let size_value = if scissor == 0 { [256; 2] } else { [(bits(scissor, 16) + 1).checked_sub(bits(scissor, 0))?, (bits(scissor, 48) + 1).checked_sub(bits(scissor, 32))?] };
    let extent: [f32; 3] = std::array::from_fn(|i| max[i] - min[i]);
    if size_value.iter().any(|t| !(1..=1024).contains(t)) || !extent.iter().all(|e| e.is_finite()) || extent[0] <= 0.0 || extent[2] <= 0.0 { return None; }
    let [l, h] = size_value.map(|t| t as f32);
    let (ex, ez) = (l / extent[0], h / extent[2]);
    // y downwards: the highest is the nearest to the viewer; what overflows the mesh is cut.
    let ey = 0.96 * 16_777_216.0 / extent[1].max(1e-3);
    let screen = [[ex, 0.0, 0.0, 0.0], [0.0, 0.0, -ey, 0.0], [0.0, -ez, 0.0, 0.0],
        [2048.0 - l / 2.0 - min[0] * ex, 2048.0 - h / 2.0 - min[2] * ez, 0.02 * 16_777_216.0 + max[1] * ey, 1.0]];
    let matrix = std::array::from_fn(|i| std::array::from_fn(|j| (0..4).map(|k| locale[i][k] * screen[k][j]).sum()));
    let tbp = if frame == 0 { 0x1a00 } else { ((frame & 0x1ff) as u32) << 5 };
    Some(FloorEffect { tbp, matrix, size_value })
}

/// Game side, at the entry of `rcefColorDrawBuffered` or `rcefColorDrawImmediate`.
pub fn note_veil(color_value: u32, blend_value: u32, fixed: u32) -> CallSpell { CallSpell { function: VEIL_SCENE, ..note_lightning(color_value, blend_value, fixed) } }

/// Game side, at the entry of `op_flash_ot`.
pub fn note_lightning(color_value: u32, blend_value: u32, fixed: u32) -> CallSpell {
    CallSpell { function: OP_FLASH_OT, object: 0, data_value: [color_value, blend_value & 0xff, fixed & 0xff].into_iter().flat_map(u32::to_le_bytes).collect(), copy: Vec::new() }
}

/// opus_frame_grab_path3(thread, object, previous): screen photo (0: current image; otherwise: last displayed).
pub const OPUS_FRAME_GRAB: u32 = 0x002a_38a0;
/// `g_OpEncounterOef2Buf`: models and textures of the battle entry, resident (outside the modules' area).
const ENCOUNTER: std::ops::Range<u32> = 0x004f_8620..0x0051_8d40;
/// TBP of the screen photo in the game's models.
const TBP_PHOTO: u64 = 0x1a00;
/// The game clears the depth before the fragments: they pass in front of the whole scene (part of the range reserved for them).
const BEFORE_PLAN: f32 = 1.0 / 32.0;
/// Brings a drawing into that range.
pub(crate) fn to_glass(corners: &mut [[f32; 4]; 4]) { for c in corners { c[2] = c[2] * BEFORE_PLAN + c[3] * 16_777_216.0 * (1.0 - BEFORE_PLAN); } }
/// Is a drawing in that range? (a hair of margin for rounding)
pub(crate) fn on_glass(corners: &[[f32; 4]; 4]) -> bool { corners.iter().all(|c| c[3] > 0.0 && c[2] >= c[3] * 16_777_216.0 * (1.0 - BEFORE_PLAN) * 0.9999) }

/// Game side, at the entry of `op_md_ref_nolight`: request, matrix, local matrix, reflected texture and scale.
pub fn note_reflection(a0: u32, a1: u32, texture: u32, scale_value: f32, lw: impl Fn(u32) -> u32) -> CallSpell {
    let (matrix, locale) = (lw(a1 + MD_MATRIX), lw(a1 + MD_LOCALE));
    let data_value = (0..REQUEST / 4).map(|i| lw(a1 + 4 * i)).chain((0..MATRIX / 4).map(|i| lw(matrix + 4 * i))).chain((0..MATRIX / 4).map(|i| lw(locale + 4 * i)))
        .chain([texture, scale_value.to_bits()]).flat_map(u32::to_le_bytes).collect();
    CallSpell { function: OP_MD_REF_NOLIGHT, object: a0, data_value, copy: Vec::new() }
}

pub const OP_SHAPE_DRAW: u32 = 0x002c_d590;
/// u8 *op1_md_draw(OmdH *a0, OpMdDrawReq *a1)
pub const OP1_MD_DRAW: u32 = 0x002b_7b20;
/// Start of the modules' area: their resources are there. The field, the sphere grid and the minimap have their own layers.
pub const MODULES: u32 = 0x01b0_0000;
/// g_PppCurrentHeapMgr, and its value for the resident particles of the battles (g_OpPartHeapMgr: incantation aura...).
const MANAGER: u32 = 0x006a_3924;
const MANAGER_BATTLE: u32 = 0x006f_2cb0;
/// g_AbmapHeapMgr: particles of the sphere grid, drawn by its own layer.
const MANAGER_SPHERE_GRID: u32 = 0x006a_3690;
pub fn of_sphere_grid(lw: impl Fn(u32) -> u32) -> bool { lw(MANAGER) == MANAGER_SPHERE_GRID }

/// Call made by the particle code (`ppp*`, `Ke*`): map or effect?
pub fn particle_drawing(return_value: u32) -> bool { (0x0026_d000..0x0029_3000).contains(&return_value) }
/// Call made by the battle effects (`opus_*`, `opp_*`) or by a module: never the map, whatever its data
/// (a monster's effects are copied to the heap).
pub fn effect_drawing(return_value: u32) -> bool { (0x0029_3000..0x002b_2000).contains(&return_value) || (MODULES..0x0200_0000).contains(&return_value) }
/// Bytes copied: the request, the matrix it designates, then the second matrix (depth) if it exists.
const REQUEST: u32 = 0x40;
const MATRIX: u32 = 0x40;
/// ShapeDrawParams: colour, matrix, packet list.
const SHAPE_COLOR: usize = 4;
const SHAPE_MATRIX: u32 = 0x10;
const SHAPE_PACKETS: u32 = 0x14;
const SHAPE_MATRIX_Z: u32 = 0x1c;
/// ShapeDrawParams.params: offsets of the TBP and the CBP.
const SHAPE_TBP: u32 = 8;
const SHAPE_CBP: u32 = 10;
/// ShapeDrawParams.flags and imposed sort rank (flag 0x20).
const SHAPE_FLAGS: u32 = 2;
const SHAPE_RANK: u32 = 12;
const SHAPE_WITHOUT_Z: u32 = 0x10;
const SHAPE_RANK_IMPOSE: u32 = 0x20;
/// Immediate drawing (shapes and meshes): before everything that is sorted.
const IMMEDIATE: u32 = 4;
/// OpMdDrawReq: flags, UV offset (16.16, texels), colour, matrix, packet list, vertex table.
const MD_UV: usize = 0x10;
const MD_COLOR: usize = 0x18;
const MD_MATRIX: u32 = 0x20;
const MD_LOCALE: u32 = 0x2c;
const MD_PACKETS: u32 = 0x34;
const MD_POINTS: usize = 0x38;
const MD_NORMALS: usize = 0x3c;
const MD_MATRIX_Z: u32 = 0x44;
/// Offsets of the TBP and the CBP.
const MD_TBP: u32 = 0xc;
const MD_CBP: u32 = 0xe;
/// Request or model: float vertices and a second matrix.
const MD_DOUBLE: u32 = 0x400;
/// OpMdDrawReq.drawId: imposed ALPHA register (byte 0) and FIX (byte 1); 0 = that of the model. The blend is always active.
const MD_ALPHA: u32 = 8;
/// Bit 4: back faces removed.
const MD_WITHOUT_DOS: u32 = 0x10;
/// Flag 0x80: faces sorted one by one; otherwise the whole model has the rank of its origin.
const MD_PER_FACE: u32 = 0x80;
/// Flag 8: the model writes the depth (ZBUF of g_OpMdGsEnvPacket).
const MD_WRITE_Z: u32 = 8;
/// View matrix supplied (op_md_path3_clip): faces cut at the edge of the view, immediate drawing.
const MD_SLICE: u32 = 0x2000;
const MODEL_ALPHA: u8 = 0xff;

/// One recorded call: function, a0 (shape or mesh), request + matrix.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CallSpell {
    pub function: u32,
    pub object: u32,
    pub data_value: Vec<u8>,
    /// Mesh built by the game for this drawing alone (its memory will be reused before the end of the image); empty otherwise.
    pub copy: Vec<u8>,
}

/// Maximum size of a built mesh, in bytes.
const COPY_MAX: u32 = 0x8000;

/// Copy of a built mesh: header, vertices, face groups.
fn copy_mesh(mesh: u32, lw: &impl Fn(u32) -> u32) -> Vec<u8> {
    let total = lw(mesh + 16) as u16 as u32;
    let (mut end_value, mut facts) = (lw(mesh + 4), 0);
    while facts < total && end_value < COPY_MAX {
        let head = lw(mesh + end_value);
        let (kind_value, n) = ((head >> 8) as u8 as usize, head >> 16);
        let Some(&(bytes_value, _, _)) = crate::effects::FACES_OMD.get(kind_value) else { break };
        if n == 0 || n > 0x7fff { break; }
        end_value += 16 + bytes_value * n;
        facts += n;
    }
    if end_value > COPY_MAX { return Vec::new(); }
    (0..end_value.div_ceil(4)).flat_map(|i| lw(mesh + 4 * i).to_le_bytes()).collect()
}

/// `KeMdl_MkTkClut(start, end, palette, value)`, stored among the drawings. The colours follow in the packet list in
/// their send order (`GsLoadImage`, 96 bytes), which says to which CBP they go.
pub fn note_palette(start_data: u32, end_value: u32, palette: u32, value: f32, lw: impl Fn(u32) -> u32) -> CallSpell {
    let cbp = lw(palette.wrapping_sub(SENDING - 16 - 4)) & 0x3fff;
    CallSpell { function: color_ramps::KE_MDL_MK_TK_CLUT, object: palette, data_value: [start_data, end_value, value.to_bits(), cbp, 0].into_iter().flat_map(u32::to_le_bytes).collect(), copy: Vec::new() }
}
const SENDING: u32 = 96;

/// On entry to the drawing `a1` that follows the palette: if the packet list has not advanced, the palette was sent at once
/// and not stored at the head of the sort table.
pub fn rule_palette(call: &mut CallSpell, a1: u32, lw: impl Fn(u32) -> u32) {
    if call.function == color_ramps::KE_MDL_MK_TK_CLUT && (-0x200..0).contains(&(lw(a1 + MD_PACKETS).wrapping_sub(call.object) as i32)) { call.data_value[16] = 1; }
}

/// Game side, at the entry of one of the two functions: copy of the call (`None` outside the modules) and value to return in
/// place of the function (the end of the packet list, unchanged). `lw` reads a word of the game (scratchpad included).
pub fn note(function: u32, a0: u32, a1: u32, lw: impl Fn(u32) -> u32) -> (Option<CallSpell>, u32) { note_de(function, a0, a1, false, lw) }

/// Map particle drawings captured at the call, `return_value` being the return address ($ra): pppDrawShapeRevDraw,
/// pppDrawShapeField{Rev,Global,Spd}Render, pppDrawShapeCameraDisPosRender, pppDrawMdl{Camera,Inf,LoopDisPos,PSim}Draw,
/// KeShpTrail_Draw, pppKeShpTail{,2}XDraw.
pub fn map_drawing(return_value: u32) -> bool {
    const FUNCTIONS: [(u32, u32); 12] = [(0x0028_89f0, 0x664), (0x0028_f730, 0x67c), (0x0028_feb8, 0x698), (0x0027_a600, 0x1f0), (0x0027_ae48, 0xc2c), (0x0027_e080, 0xb54), (0x0027_cab0, 0xc2c), (0x0027_73a0, 0xc60),
        (0x0027_5500, 0x568), (0x0027_35f8, 0xd48), (0x0027_c0a0, 0x3d4), (0x0027_4740, 0x2f0)];
    FUNCTIONS.iter().any(|&(start_data, size_value)| (start_data..start_data + size_value).contains(&return_value))
}

/// Same as `note`; `map_value`: keep even a drawing whose resources are those of the map.
pub fn note_de(function: u32, a0: u32, a1: u32, map_value: bool, lw: impl Fn(u32) -> u32) -> (Option<CallSpell>, u32) {
    let shape = function == OP_SHAPE_DRAW;
    let return_value = lw(a1 + if shape { SHAPE_PACKETS } else { MD_PACKETS });
    if !map_value && a0 & 0x01ff_ffff < MODULES && !ENCOUNTER.contains(&(a0 & 0x01ff_ffff)) && lw(MANAGER) != MANAGER_BATTLE { return (None, return_value); }
    let matrix = lw(a1 + if shape { SHAPE_MATRIX } else { MD_MATRIX });
    // Without the flag, a mesh's request leaves this pointer uninitialised.
    // `op_md_one8` always reads it (null = the first): rank and depth of the whole model.
    let integer = function == OP1_MD_DRAW && lw(a1) & (IMMEDIATE | MD_PER_FACE | MD_SLICE) == 0;
    let matrix_z = if shape { lw(a1 + SHAPE_MATRIX_Z) } else if integer || (lw(a1) | lw(a0)) & MD_DOUBLE != 0 { lw(a1 + MD_MATRIX_Z) } else { 0 };
    let bytes_z = if matrix_z != 0 { MATRIX / 4 } else { 0 };
    let data_value = (0..REQUEST / 4).map(|i| lw(a1 + 4 * i)).chain((0..MATRIX / 4).map(|i| lw(matrix + 4 * i)))
        .chain((0..bytes_z).map(|i| lw(matrix_z + 4 * i)))
        .flat_map(u32::to_le_bytes).collect();
    // Vertices just after the mesh header: built in place by the module.
    let build_value = !shape && lw(a1) & MD_DOUBLE != 0 && lw(a1 + MD_POINTS as u32) == a0 + 0x20;
    let copy = if build_value { copy_mesh(a0, &lw) } else { Vec::new() };
    (Some(CallSpell { function, object: a0, data_value, copy }), return_value)
}

/// Replaces the texture of the sprites whose palette is a gradient by the one that `Ramps` will make.
fn gradient(palettes: &HashMap<u32, [u32; 3]>, sprites: &mut [Sprite], ramps: &mut Vec<Ramp>) {
    if palettes.is_empty() { return; }
    for s in sprites.iter_mut().filter(|s| s.tex0 & 0x3fff != TBP_PHOTO) {
        let Some(&parameters) = palettes.get(&((s.tex0 >> 37) as u32 & 0x3fff)) else { continue };
        let known_value = ramps.iter().find(|r| r.tex0 == s.tex0 && r.parameters == parameters).copied();
        if known_value.is_none() && ramps.len() == color_ramps::MAX { continue; }
        s.tex0 = known_value.unwrap_or_else(|| {
            let r = Ramp { tex0: s.tex0, make: color_ramps::make(s.tex0, ramps.len()), parameters };
            ramps.push(r);
            r
        }).make;
    }
}

/// Sprites and faces of the calls of the image, in the game's order (depth sort table, order of the calls at equal rank). `ram`: memory at the end of the image.
pub fn read_sprites(ram: &[u8], calls: &[CallSpell]) -> Vec<Sprite> { read_sprites_ramps(ram, calls, &mut Vec::new()) }

/// Same as above; `ramps` receives the textures to make (gradient palettes) before drawing.
pub fn read_sprites_ramps(ram: &[u8], calls: &[CallSpell], ramps: &mut Vec<Ramp>) -> Vec<Sprite> {
    let (output, ranks_value) = read_ranks(ram, calls, ramps);
    let mut order: Vec<usize> = (0..output.len()).collect();
    order.sort_by_key(|&i| ranks_value[i]);
    order.into_iter().map(|i| output[i]).collect()
}

/// Sprites of the calls, in the order of the calls, and their rank in the game's sort table.
pub(crate) fn read_ranks(ram: &[u8], calls: &[CallSpell], ramps: &mut Vec<Ramp>) -> (Vec<Sprite>, Vec<i32>) {
    let r = Ram(ram);
    let mut output = Vec::new();
    let mut ranks_value: Vec<i32> = Vec::new();
    // Gradient palettes: those of the list are sent before all the sorted drawings (the last one stays); an
    // immediate palette applies to the immediate drawings that follow it, then to the list.
    let mut palettes = [HashMap::<u32, [u32; 3]>::new(), HashMap::new()];
    for immediate_value in [true, false] {
        for a in calls.iter().filter(|a| a.function == color_ramps::KE_MDL_MK_TK_CLUT && (a.data_value[16] != 0) == immediate_value) {
            let d = Ram(&a.data_value);
            palettes[0].insert(d.u32(12), [d.u32(0), d.u32(4), d.u32(8)]);
        }
    }
    let battle_input = r.u8(crate::characters::BATTLE_STATE_ADDRESS) != 0 || r.u8(crate::characters::ADDRESS_REQUEST_BATTLE) != 0;
    let composed: Vec<u32> = crate::compose::layers(calls).iter().map(|c| c.tbp).collect();
    // Identity of the drawings from one call to the next image: the function and the drawn object (see `Sprite::ident`).
    let identity = |a: &CallSpell| if a.object == 0 { 0 } else { (a.function as u64) << 32 | a.object as u64 };
    // Drawings of each object: how many in the image, how many so far.
    let mut drawings: HashMap<u64, [u32; 2]> = HashMap::new();
    for a in calls { drawings.entry(identity(a)).or_default()[1] += 1; }
    let (mut call_start, mut source, mut call) = (0, 0, [0, 1]);
    for (rank, a) in calls.iter().enumerate() {
        crate::effects::identify_call(&mut output[call_start..], source, call);
        (call_start, source) = (output.len(), identity(a));
        if let Some(d) = drawings.get_mut(&source) { call = *d; d[0] += 1; }
        let d = Ram(&a.data_value);
        if a.function == color_ramps::KE_MDL_MK_TK_CLUT {
            if a.data_value[16] != 0 { palettes[1].insert(d.u32(12), [d.u32(0), d.u32(4), d.u32(8)]); }
            continue;
        }
        if a.function == crate::battle_lines::WEAPON_SHADOW_DRAW {
            crate::battle_lines::faces_trail(&a.data_value, rank as u16, &mut output);
            ranks_value.resize(output.len(), crate::battle_lines::RANK_TRAIL);
            continue;
        }
        if a.function == crate::compose::OP_TEX_DRAW_TO_FRAME { continue; }
        if a.function == crate::module_flashes::GLOWS {
            let start_data = output.len();
            crate::module_flashes::faces(&a.data_value, rank as u16, &mut output);
            ranks_value.extend(output[start_data..].iter().map(|s| rank_depth(&s.corners[..3])));
            continue;
        }
        if a.function == crate::battle_lines::KE_TH_CP_DRAW {
            crate::battle_lines::faces_arcs(&a.data_value, rank as u16, &mut output);
            ranks_value.resize(output.len(), RANK_IMMEDIATE);
            continue;
        }
        if a.function == crate::refraction::DRAWING_REFRACTION {
            crate::refraction::from_call(a, rank as u16, &mut output, &mut ranks_value);
            continue;
        }
        if a.function == crate::ripples::DRAWING_MIST {
            let start_data = output.len();
            let front = crate::ripples::mist_noted(&a.data_value, rank as u16, &mut output);
            // A single packet, at the rank of the centre of the fan.
            if let Some(s) = output.get(start_data) {
                let case = if front { RANK_LIGHTNING - 1 } else { rank_depth(&s.corners[2..3]) };
                ranks_value.resize(output.len(), case);
            }
            continue;
        }
        if a.function == OP_FLASH_OT || a.function == VEIL_SCENE {
            let mut color_value = d.u32(0).to_le_bytes();
            // C bits of the ALPHA register: 2 = fixed opacity.
            let mut blend_value = d.u8(4);
            if blend_value & 0x30 == 0x20 { color_value[3] = d.u8(8); blend_value &= !0x30; }
            output.push(Sprite { corners: [[1792.0, 1840.0], [2304.0, 1840.0], [1792.0, 2256.0], [2304.0, 2256.0]].map(|[x, y]| [x, y, 0.0, 1.0]), uv: [[0.5; 2]; 4],
                colors: [color_value; 4], repeat: false, tex0: crate::module_particles::TEX0_POINT, anime: None, blend_value, emitter_value: rank as u16, without_z: true, write_z: false, ident: 0, mist: Default::default() });
            ranks_value.push(if a.function == VEIL_SCENE { RANK_IMMEDIATE } else { RANK_LIGHTNING });
            continue;
        }
        let matrix = d.matrix(REQUEST);
        let reflection = a.function == OP_MD_REF_NOLIGHT;
        let matrix_z = (!reflection && a.data_value.len() as u32 >= REQUEST + 2 * MATRIX).then(|| d.matrix(REQUEST + MATRIX));
        let shape = a.function == OP_SHAPE_DRAW;
        let color_value = if shape { SHAPE_COLOR } else { MD_COLOR } as u32;
        let tint: [u32; 4] = std::array::from_fn(|i| d.u8(color_value + i as u32) as u32);
        if tint[3] == 0 { continue; }
        if shape {
            let start_data = output.len();
            packet_sprites_z(&r, &matrix, matrix_z.as_ref(), a.object, tint, rank as u16, &mut output);
            let flags_value = d.u16(SHAPE_FLAGS) as u32;
            // A whole packet carries a single rank: that of its last vertex.
            let case = match output[start_data..].last() {
                None => continue,
                Some(_) if flags_value & IMMEDIATE != 0 => RANK_IMMEDIATE,
                Some(_) if flags_value & SHAPE_RANK_IMPOSE != 0 => d.s16(SHAPE_RANK).clamp(0, 0x103b),
                Some(s) => rank_depth(&s.corners[3..]),
            };
            let offset = d.u16(SHAPE_TBP) as u64 | (d.u16(SHAPE_CBP) as u64) << 37;
            for s in &mut output[start_data..] {
                s.without_z = flags_value & SHAPE_WITHOUT_Z != 0;
                s.tex0 = s.tex0.wrapping_add(offset);
            }
            crate::effects::scramble(&r, &mut output[start_data..], flags_value & 0x800 != 0, flags_value & 0x400 != 0, false);
            gradient(&palettes[(flags_value & IMMEDIATE != 0) as usize], &mut output[start_data..], ramps);
            ranks_value.resize(output.len(), case);
        } else {
            let scroll = std::array::from_fn(|i| d.u32((MD_UV + 4 * i) as u32) as i32 as f32 / 65536.0);
            let blend_value = match d.u8(MD_ALPHA) { 0 if d.u16(MD_ALPHA) == 0 => MODEL_ALPHA, impose => impose };
            let skin_value = Skin { blend_value, tint, scroll, anime: None, points: d.u32(MD_POINTS as u32), without_dos: d.u32(0) & MD_WITHOUT_DOS != 0,
                double: ((d.u32(0) | r.u32(a.object)) & MD_DOUBLE != 0).then_some(matrix_z),
                matrix_z: if d.u32(0) & (IMMEDIATE | MD_PER_FACE | MD_SLICE) == 0 { matrix_z } else { None }, slice_value: d.u32(0) & MD_SLICE != 0 };
            let start_data = output.len();
            if reflection {
                let texture = d.u32(REQUEST + 2 * MATRIX);
                let locale = d.matrix(REQUEST + MATRIX);
                let frame_of_reference = std::array::from_fn(|i| { let l = [locale[i][0], locale[i][1], locale[i][2]]; let n = l.iter().map(|v| v * v).sum::<f32>().sqrt().max(1e-9); l.map(|v| v / n) });
                let reflection = Reflection { tex0: r.u64(texture), size_value: [10, 11].map(|o| ((r.u8(texture + o) as i32) << 4).max(1)),
                    scale_value: d.f32(REQUEST + 2 * MATRIX + 4).trunc() / 4096.0, frame_of_reference, normals: d.u32(MD_NORMALS as u32) };
                packet_reflection(&r, &matrix, a.object, &skin_value, &reflection, rank as u16, &mut output);
            } else if a.copy.is_empty() { packet_faces(&r, &r, &matrix, a.object, &skin_value, rank as u16, &mut output);
            } else { packet_model(&Ram(&a.copy), &r, &matrix, 0, &Skin { points: 0x20, ..skin_value }, rank as u16, &mut output); }
            let offset = d.u16(MD_TBP) as u64 | (d.u16(MD_CBP) as u64) << 37;
            for s in output[start_data..].iter_mut().filter(|s| s.tex0 != crate::module_particles::TEX0_POINT) { s.tex0 = s.tex0.wrapping_add(offset); }
            gradient(&palettes[(d.u32(0) & (IMMEDIATE | MD_SLICE) != 0) as usize], &mut output[start_data..], ramps);
            for s in output[start_data..].iter_mut().filter(|s| s.tex0 & 0x3fff == TBP_PHOTO && !composed.iter().any(|t| crate::compose::aim(s.tex0, *t))) {
                s.tex0 = TEX0_PHOTO; s.repeat = false;
                // The models rely on repetition (coordinates from 1 to 2): face brought back into the photo.
                for k in 0..2 { let turn = (s.uv.iter().map(|c| c[k]).sum::<f32>() / 4.0).floor(); for c in &mut s.uv { c[k] -= turn; } }
            }
            if !reflection && d.u32(0) & MD_SLICE == 0 { crate::effects::scramble(&r, &mut output[start_data..], d.u32(0) & 0x200 != 0, d.u32(0) & 0x100 != 0, true); }
            // The same resident models serve the ripples around the swimmers: they keep their depth.
            if battle_input && ENCOUNTER.contains(&(a.object & 0x01ff_ffff)) {
                for s in &mut output[start_data..] { to_glass(&mut s.corners); }
            }
            let immediate = d.u32(0) & (IMMEDIATE | MD_SLICE) != 0;
            // op_md_ref_nolight always sorts face by face.
            range_faces(Sorting::choose(immediate, reflection || d.u32(0) & MD_PER_FACE != 0, matrix_z.as_ref().unwrap_or(&matrix)), !reflection && d.u32(0) & MD_WRITE_Z != 0, &mut output, &mut ranks_value);
        }
    }
    crate::effects::identify_call(&mut output[call_start..], source, call);
    ranks_value.resize(output.len(), 0);
    (output, ranks_value)
}

/// Tables of images and palettes in the directory, at least one image, all in 256 or 16 colours.
fn header_plausible(ram: &[u8], p: usize, length_value: usize) -> bool {
    let word_value = |o: usize| ram.get(o..o + 4).map_or(0, |v| u32::from_le_bytes(v.try_into().unwrap()) as usize);
    let (images, palettes, numbers_value) = (word_value(p + 8), word_value(p + 12), word_value(p + 68));
    let (ni, np) = (numbers_value & 0xffff, numbers_value >> 16);
    word_value(p) == 0 && (1..256).contains(&ni) && (1..256).contains(&np) && images >= 96 && palettes >= 96
        && images + 32 * ni <= length_value && palettes + 16 * np <= length_value
        && (0..ni).all(|i| matches!(word_value(p + images + 32 * i) >> 20 & 0x3f, 0x13 | 0x14))
}

/// OEF2 directories present in the module's area: 12 null bytes, label 0x50 (length in quadwords), then
/// the header (tools/overlay_architecture.py). Returns (address, length).
pub fn folders_oef2(ram: &[u8]) -> Vec<(usize, usize)> {
    let word_value = |o: usize| u32::from_le_bytes(ram[o..o + 4].try_into().unwrap());
    let mut output = Vec::new();
    let mut o = MODULES as usize;
    while o + 0x100 <= ram.len().min(0x0200_0000) {
        let label_value = word_value(o + 12);
        // The first word may keep an address left by the game (Sin's attack): the header is then checked more thoroughly.
        if word_value(o + 4) == 0 && word_value(o + 8) == 0 && label_value >> 24 == 0x50 && (word_value(o) == 0 || header_plausible(ram, o + 16, (label_value & 0x00ff_ffff) as usize * 16)) {
            let (p, length_value) = (o + 16, (label_value & 0x00ff_ffff) as usize * 16);
            if length_value >= 0xc0 && p + length_value <= ram.len() {
                let reloc = word_value(p + 60) as usize;
                if reloc % 16 == 0 && reloc >= 96 && reloc + 96 <= length_value { output.push((p, length_value)); }
            }
        }
        o += 16;
    }
    output
}

/// `g_OpusHandlePool.resources`: effect packets (OEF2) of the battle monsters, with their own textures.
const PACKETS_MONSTERS: usize = 0x0070_3e60;
fn packets_monsters(ram: &[u8]) -> [u32; 8] { std::array::from_fn(|i| ram.get(PACKETS_MONSTERS + 4 * i..PACKETS_MONSTERS + 4 * i + 4).map_or(0, |v| u32::from_le_bytes(v.try_into().unwrap()))) }

/// Directories (address, length up to the end of the tables) of these packets.
fn folders_monsters(ram: &[u8]) -> Vec<(usize, usize)> {
    let word_value = |o: usize| ram.get(o..o + 4).map_or(0, |v| u32::from_le_bytes(v.try_into().unwrap()) as usize);
    let mut v: Vec<(usize, usize)> = Vec::new();
    for p in packets_monsters(ram).map(|p| (p & 0x01ff_ffff) as usize) {
        let (images, palettes, numbers_value) = (word_value(p + 8), word_value(p + 12), word_value(p + 68));
        let length_value = (images + 32 * (numbers_value & 0xffff)).max(palettes + 16 * (numbers_value >> 16));
        if p != 0 && numbers_value & 0xffff != 0 && p + length_value <= ram.len() && !v.iter().any(|q| q.0 == p) && header_plausible(ram, p, length_value) { v.push((p, length_value)); }
    }
    v
}

/// Textures of the loaded module: the common effects file, then the module's OEF2 directories, as in RAM.
/// To redo when the module changes (then call `Effects::forget_textures`).
pub fn textures(common_value: &[u8], ram: &[u8]) -> Result<Textures, String> { textures_from(common_value, &copy_folders(ram)) }

/// `op_oef2_texture_load(descriptor, flush)` and `op_oef2_clut_load(descriptor, flush)`: sends an image or a palette to the GPU.
pub const OP_OEF2_TEXTURE_LOAD: u32 = 0x002c_f528;
pub const OP_OEF2_CLUT_LOAD: u32 = 0x002c_f810;
/// `op_ovl_effect_init()`: the game is about to read a module.
pub const OP_OVL_EFFECT_INIT: u32 = 0x0029_7db0;
/// `btl.lastMagic2`: number of the last effect read; `g_BtlEffectFiles`: pointer to the file table; first file.
const EFFECT_LU: usize = 0x0031_9308;
const FILES_EFFECTS: usize = 0x0031_7370;
const FIRST_MODULE: u32 = 9072;

/// File of the module loaded at `MODULES`.
fn module_file(ram: &[u8]) -> Option<u32> {
    let (effect, table) = (u32::from_le_bytes(ram[EFFECT_LU..EFFECT_LU + 4].try_into().unwrap()) as usize, u32::from_le_bytes(ram[FILES_EFFECTS..FILES_EFFECTS + 4].try_into().unwrap()) as usize & 0x01ff_ffff);
    let rank = |i: usize| ram.get(table + 2 * i..table + 2 * i + 2).map(|v| u16::from_le_bytes([v[0], v[1]]) as u32);
    if effect >= 0x400 || table == 0 { return None; }
    let (start_data, end_value) = (rank(effect)?, rank(effect + 1)?);
    (start_data < end_value).then_some(FIRST_MODULE + start_data)
}

/// Images and palettes of the module as sent to the GPU, by descriptor address.
#[derive(Default)]
pub struct Sendings { /** The module was read in front of us: all its sends are noted. */ tracking: bool, seen_value: std::collections::HashMap<usize, (u64, Vec<u8>)>, rank: u64 }

impl Sendings {
    /// Start of the descriptor: TEX0, or address and size of the palette.
    fn label_value(ram: &[u8], e: usize) -> Option<u64> { Some(u64::from_le_bytes(ram.get(e..e + 8)?.try_into().unwrap())) }

    /// Game side, before a module is read.
    pub fn new_module(&mut self) { self.seen_value.clear(); self.tracking = true; }

    /// Game side, at the entry of the two sending functions.
    pub fn note(&mut self, ram: &[u8], descriptor: u32, palette: bool) {
        let e = (descriptor & 0x01ff_ffff) as usize;
        if e < MODULES as usize || e + 32 > ram.len() { return; }
        let word_value = |o: usize| u32::from_le_bytes(ram[e + o..e + o + 4].try_into().unwrap()) as usize;
        let (address_value, size_value) = if palette { (word_value(4), 1024) } else {
            let n = (word_value(12) & 0xffff) * (word_value(12) >> 16);
            (word_value(20), if word_value(24) & 0xff == 0x14 { n.div_ceil(2) } else { n })
        };
        let a = address_value & 0x01ff_ffff;
        let Some(d) = (a != 0 && size_value <= 1 << 20).then(|| ram.get(a..a + size_value)).flatten() else { return };
        let key_value = Self::label_value(ram, e).unwrap();
        if self.seen_value.get(&e).is_some_and(|(c, v)| *c == key_value && v == d) { return; }
        self.rank += 1;
        self.seen_value.insert(e, (key_value, d.to_vec()));
    }

    pub(crate) fn data_value(&self, ram: &[u8], e: usize) -> Option<&[u8]> {
        self.seen_value.get(&e).filter(|(c, _)| Some(*c) == Self::label_value(ram, e)).map(|(_, d)| &d[..])
    }
}

/// Sends of the current module, noted by the game thread.
pub static SENDINGS: std::sync::LazyLock<std::sync::Mutex<Sendings>> = std::sync::LazyLock::new(Default::default);

/// Textures of the battle module loaded in RAM: says when to (re)send them to the render thread.
/// The game already draws while the module loads: the start of the module is not enough to know that its textures are
/// complete, so their content is sampled as well.
#[derive(Default)]
pub struct TrackingTextures { module: Option<u64>, folders: Vec<(usize, usize)>, content_value: u64, images: u32, monsters: [u32; 8] }

impl TrackingTextures {
    /// Between two complete searches of the directories (scan of the whole module area), in images.
    const SEARCH: u32 = 8;
    /// Content sampling step: far less than one disc sector (2048 bytes).
    const STEP: usize = 128;

    /// To call at each image where the module draws. Returns a copy of the textures when they have changed.
    pub fn refresh(&mut self, ram: &[u8]) -> Option<Textures> {
        use crate::characters::{fingerprint, blend_value};
        // The start of the module only says when to search the directories: some modules have variables there.
        let module = Some(fingerprint(0, &ram[MODULES as usize..MODULES as usize + 0x200]));
        self.images = self.images.wrapping_add(1);
        let before_value = self.folders.clone();
        let monsters = packets_monsters(ram);
        if module != self.module || monsters != self.monsters || self.images % Self::SEARCH == 0 {
            self.monsters = monsters;
            self.module = module;
            self.folders = folders_monsters(ram);
            self.folders.extend(folders_oef2(ram));
            // Battle-entry effects: resident, linked from game start.
            let (p, end_value) = (ENCOUNTER.start as usize, ENCOUNTER.end as usize);
            if (1..64).contains(&u16::from_le_bytes([ram[p + 68], ram[p + 69]])) { self.folders.push((p, end_value - p)); }
        }
        let sendings = SENDINGS.lock().unwrap();
        let file_value = module_file(ram);
        let mut h = sendings.rank;
        for &(p, length_value) in &self.folders {
            h = blend_value(blend_value(h, p as u64), length_value as u64);
            // Tables of the palettes and images: whole, the game corrects the addresses in them after the disc read.
            let word_value = |o: usize| u32::from_le_bytes(ram[o..o + 4].try_into().unwrap()) as usize;
            let numbers_value = word_value(p + 68);
            for (table, size_value) in [(word_value(p + 12), 16 * (numbers_value >> 16)), (word_value(p + 8), 32 * (numbers_value & 0xffff))] {
                if let Some(t) = p.checked_add(table).and_then(|d| ram.get(d..d + size_value)) { h = fingerprint(h, t); }
            }
            // All its images have been seen loaded: RAM no longer counts, the game may reuse it.
            let table = p + word_value(p + 8);
            if (0..numbers_value & 0xffff).all(|i| sendings.data_value(ram, table + 32 * i).is_some()) { continue; }
            for o in (p..p + length_value - 8).step_by(Self::STEP) { h = blend_value(h, u64::from_le_bytes(ram[o..o + 8].try_into().unwrap())); }
        }
        let content_value = h;
        if content_value == self.content_value { return None; }
        let mut t = Textures::default();
        t.same_module = before_value == self.folders;
        self.content_value = content_value;
        for &(p, _) in &self.folders { t.add_module(ram, p, &sendings); }
        if !sendings.tracking {
            let word_value = |o: usize| u32::from_le_bytes(ram[o..o + 4].try_into().unwrap()) as usize;
            let markers = self.folders.iter().filter(|r| r.0 >= MODULES as usize).map(|&(p, _)| p + word_value(p + 8))
                .filter_map(|e| Some((e, ram.get(e..e + 16)?.try_into().unwrap()))).collect();
            t.a_restore = file_value.map(|f| (f, markers));
        }
        Some(t)
    }
}

/// Copy of the module's textures (tools: frozen memory).
pub fn copy_folders(ram: &[u8]) -> Textures { TrackingTextures::default().refresh(ram).unwrap_or_default() }

pub fn textures_from(common_value: &[u8], module: &Textures) -> Result<Textures, String> {
    let mut t = Textures::default();
    t.add_value(common_value)?;
    t.merge(module);
    t.same_module = module.same_module;
    Ok(t)
}

#[cfg(test)]
mod trials_floor {
    use super::*;

    #[test]
    fn floor_over_seen() {
        let id = std::array::from_fn(|i| std::array::from_fn(|j| (i == j) as u8 as f32));
        // z from -4 to 0: the opposite goes from 0 to 4; x from -2 to 2, y from -1 (top) to 1 (bottom).
        let s = floor_effect(&id, [-2.0, -1.0, 0.0], [2.0, 1.0, 4.0], 0x1e0, 255 << 16 | 255 << 48).unwrap();
        assert_eq!((s.tbp, s.size_value), (0x3c00, [256, 256]));
        let p = |v: [f32; 4]| -> [f32; 3] { std::array::from_fn(|j| (0..4).map(|k| v[k] * s.matrix[k][j]).sum()) };
        let (top_value, bottom) = (p([-2.0, -1.0, 0.0, 1.0]), p([2.0, 1.0, -4.0, 1.0]));
        assert_eq!((top_value[0], top_value[1], bottom[0], bottom[1]), (1920.0, 1920.0, 2176.0, 2176.0));
        assert!(top_value[2] > bottom[2] && top_value[2] < 16_777_216.0 && bottom[2] > 0.0);
    }
}

#[cfg(test)]
mod trials_veil {
    use super::*;

    /// The scene veil goes under the effects, the flash on top, whatever the order of the calls.
    #[test]
    fn veil_before_lightning() {
        let ram = vec![0u8; 0x0200_0000];
        let s = read_sprites_ramps(&ram, &[note_lightning(0x4000_00ff, 0x44, 0), note_veil(0x3700_0000, 0x44, 0)], &mut Vec::new());
        assert_eq!(s.iter().map(|s| s.colors[0]).collect::<Vec<_>>(), [[0, 0, 0, 0x37], [255, 0, 0, 0x40]]);
        assert!(s.iter().all(|s| s.without_z && !s.write_z));
    }
}

#[cfg(test)]
mod trials_monsters {
    use super::*;
    #[test]
    fn packet_monster() {
        let mut ram = vec![0u8; 0x0200_0000];
        let mut pose = |a: usize, v: u32| ram[a..a + 4].copy_from_slice(&v.to_le_bytes());
        let p = 0xef6300;
        for i in [0, 2] { pose(PACKETS_MONSTERS + 4 * i, p as u32); }
        for (o, v) in [(8, 0x70), (12, 0x90), (68, 0x1_0001), (0x70, 0xa131_3f40), (0x74, 0x4007_f005)] { pose(p + o, v); }
        assert_eq!(folders_monsters(&ram), [(p, 0xa0)]);
        assert!(TrackingTextures::default().refresh(&ram).is_some());
    }
}
