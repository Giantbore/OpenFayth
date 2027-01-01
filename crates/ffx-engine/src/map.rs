//! Map ready for the GPU: ISO files -> static buffers, RGBA8 textures and draw groups.
//! Everything is done ONCE at loading; an image then only costs one matrix and a few draws.
use ffx_assets::{unfold::t4_from_stream_ct32, scan::{descriptors, Descriptor}, texture::palette_from_bytes, vram::{bits_stream, is_indexed, PSM_T4, PSM_T4HH, PSM_T4HL}};
use ffx_scenery::map::{analyse, Map, ErrorMap, Batch, Second, Tex0, MODE_SCROLLING};
use std::collections::HashMap;

/// ISO index of the first file of folder 0x13 (maps): file = base + identifier read in RAM.
pub const BASE_MAPS: u32 = 10261;
/// Folder 0x1A: maps specific to battles (game folder table, RAM 0xa231c0).
pub const BASE_MAPS_BATTLE: u32 = 10145;
const MAP_FILE: usize = 0x0065_8d24; // g_YiLoadedObjFile, -1 after a battle load
const LOADED_MAP: usize = 0x005f_fe48; // g_YiRenderWork.w67F48: rank of the map loaded by a battle
const RENDERING_STATE: usize = 0x005f_fe20; // g_YiRenderWork.w67F20
const BATTLE_MAP: u32 = 0x1000;

/// Geometry file of the displayed map (the textures are in the previous file), `None` if none.
pub fn file_from_ram(ram: &[u8]) -> Option<u32> {
    let word_value = |a: usize| u32::from_le_bytes(ram[a..a + 4].try_into().unwrap());
    match (word_value(MAP_FILE), word_value(LOADED_MAP)) {
        (0, _) | (u32::MAX, u32::MAX) => None,
        // Battles load their map (that of the place or a dedicated one) by another path.
        (u32::MAX, rank) => Some(if word_value(RENDERING_STATE) & BATTLE_MAP != 0 { BASE_MAPS_BATTLE } else { BASE_MAPS } + 2 * rank + 1),
        (file_value, _) => Some(BASE_MAPS + file_value),
    }
}

/// Vertex: position, uv, colour (24 bytes).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct VertexValue { pub position: [f32; 3], pub uv: [f32; 2], pub color_value: [u8; 4] }

/// Second key of an animated vertex (12 bytes), read according to `Group::anime`: position f32 x,y,z (mode 1),
/// uv f32 (mode 3) or RGBA8 colour in the first word (mode 4).
pub type SecondVertex = [u32; 3];

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Blend { Opaque, Alpha, Additive }

/// Original key of a decoded image (TEX0 of the batch): used to find the images
/// that an animated texture swap group sends (`ambiance::apply_exchanges`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ImageKey { pub tbp: u16, pub cbp: u16, pub csa: u8, pub psm: u8 }

pub struct Image {
    pub width_value: u32, pub height_value: u32, pub rgba: Vec<u8>, pub key_value: ImageKey,
    /// Name in the player's texture pack, if that pack contains it.
    pub name_value: Option<ffx_packs::Name>,
}

/// Place of a node in the game's order (yiRender_draw): one pass before the characters, one after; in each,
/// first the background objects, then from farthest to nearest, and finally the nodes marked `last_data`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Rank { pub after_characters: bool, pub background: bool, pub last_data: bool, pub center: [f32; 3] }

/// Index run drawn in one call.
#[derive(Clone, Debug)]
pub struct Group {
    pub indices: std::ops::Range<u32>,
    /// Index in `MapReady::images`.
    pub image: usize,
    pub blend_value: Blend,
    pub fog: bool,
    /// Texture edges: bit 0 = S clamped, bit 1 = T clamped (otherwise repeat).
    pub edges: u8,
    /// `YiDObj` object owning the batches of the group (type 0 chunk of the MAP1 file,
    /// via the type 1 node that contains the batch); `u16::MAX` if unknown.
    pub object: u16,
    /// The game clips the faces of the group at the edge of its volume; otherwise it removes them whole.
    pub slice_value: bool,
    /// The game also shows the faces seen from behind (see `deux_faces_par_lot`).
    pub two_faces: bool,
    /// The group writes the depth (node ZBUF): a semi-transparent leaf masks what is behind it.
    pub write_z: bool,
    /// File node and its place in the game's drawing order.
    pub node_value: usize,
    pub rank: Rank,
    /// Opaque, without any transparent texel or vertex.
    pub full_value: bool,
    /// Animation of the group's vertices (`Batch::mode`): 0 none, 1 positions, 3 uv, 4 colours, 5 uv scrolling.
    pub anime: u8,
    /// Bounds of the vertices, both keys included.
    pub min: [f32; 3],
    pub max: [f32; 3],
}

#[derive(Default)]
pub struct MapReady {
    /// Reduced versions of each image, made in advance; empty: to be made at sending.
    pub reduced: Vec<Vec<(Vec<u8>, [u32; 2])>>,
    pub vertices: Vec<VertexValue>,
    /// Second key of the first `seconds.len()` vertices (the animated ones are stored first).
    pub seconds: Vec<SecondVertex>,
    pub indices: Vec<u32>,
    pub images: Vec<Image>,
    pub groups: Vec<Group>,
    /// Batches whose texture or palette was not found: they are NOT drawn.
    pub batches_ignores: usize,
}

/// Palette block (type 3) of the texture file: blocks {type, size, ..} starting at 0xc0.
pub fn palettes_block(d: &[u8]) -> Option<&[u8]> {
    let m = |o: usize| d.get(o..o + 4).map(|b| u32::from_le_bytes([b[0], b[1], b[2], b[3]]));
    let mut o = 0xc0;
    loop {
        let (kind_value, size_value) = (m(o)?, m(o + 4)? as usize);
        if kind_value == 3 { return d.get(o + 0x40..o + 0x40 + size_value); }
        if kind_value != 2 || size_value == 0 { return None; }
        o += 0x40 + size_value;
    }
}

/// Position of a palette in the block, by CBP allocated when the file is built.
/// Regions (the game's allocation `yiClutAlloc_get256`, mode of the type 3 chunk = word 9):
/// mode 4: slots 0..15 at 8324 step 8 (interleaved offset of the 16-colour palettes),
/// slots 16+ at 11776 step 4; mode 0 (5 maps, block of 98304 bytes): CBP 7168 step 2,
/// i.e. units of 512 bytes (128 colours, csa 0..7 in the batches).
/// Checked on the 295 MAP1 maps: apart from cbp=0, no batch is ignored any more (census).
pub fn palette_start(cbp: u32) -> Option<usize> {
    match cbp {
        8324..=8451 if (cbp - 8324) % 8 == 0 => Some((cbp - 8324) as usize / 8 * 1024),
        11776..=11999 if (cbp - 11776) % 4 == 0 => Some((16 + (cbp - 11776) as usize / 4) * 1024),
        7168..=7184 if (cbp - 7168) % 2 == 0 => Some((cbp - 7168) as usize / 2 * 512),
        _ => None,
    }
}

/// Texture of a batch, decoded to RGBA8 (GS alpha kept: 128 = opaque).
fn decode(t: &Tex0, textures: &[u8], blocks: &[Descriptor], palettes: &[u8]) -> Option<Image> {
    let (w, h) = (t.width_value() as usize, t.height_value() as usize);
    // Video screens of the map: texture written during the game (video_scene).
    if t.tbp0 == crate::video_scene::TBP_FILM && t.psm == crate::video_scene::PSM_FILM { return Some(crate::video_scene::image_off(w as u32, h as u32)); }
    let block_value = blocks.iter().find(|b| b.dbp == t.tbp0 as u32 && b.psm == t.psm && b.width_value as usize == w && b.height_value as usize == h)?;
    if !is_indexed(t.psm) { return None; }
    let bytes_value = textures.get(block_value.data_value()..block_value.data_value() + w * h * bits_stream(t.psm)? as usize / 8)?;
    let four = matches!(t.psm, PSM_T4 | PSM_T4HL | PSM_T4HH);
    let unfold_value;
    let bytes_value = if t.psm == PSM_T4 { unfold_value = t4_from_stream_ct32(bytes_value, w, h, block_value.dbw)?; &unfold_value[..] } else { bytes_value };
    let start_data = palette_start(t.cbp as u32)?;
    let all_data = palette_from_bytes(palettes.get(start_data..start_data + 1024)?, true);
    let base = if four { (t.csa as usize * 16).min(240) } else { 0 };
    let mut rgba = vec![0u8; w * h * 4];
    for (n, px) in rgba.chunks_exact_mut(4).enumerate() {
        let i = if four { (bytes_value[n / 2] >> ((n & 1) * 4)) as usize & 15 } else { bytes_value[n] as usize };
        px.copy_from_slice(&all_data[base + i]);
    }
    Some(Image { width_value: w as u32, height_value: h as u32, rgba, key_value: ImageKey { tbp: t.tbp0, cbp: t.cbp, csa: t.csa, psm: t.psm }, name_value: None })
}

/// Name of an area of the sheet in the player's texture pack.
fn pack_name(t: &Tex0, textures: &[u8], blocks: &[Descriptor], palettes: &[u8], [x, y]: [(u32, u32, bool); 2]) -> Option<ffx_packs::Name> {
    let (l, h) = (t.width_value() as usize, t.height_value() as usize);
    let block_value = blocks.iter().find(|b| b.dbp == t.tbp0 as u32 && b.psm == t.psm && b.width_value as usize == l && b.height_value as usize == h)?;
    if !is_indexed(t.psm) { return None; }
    let bytes_value = textures.get(block_value.data_value()..block_value.data_value() + l * h * bits_stream(t.psm)? as usize / 8)?;
    let four = matches!(t.psm, PSM_T4 | PSM_T4HL | PSM_T4HH);
    let bytes_value = if t.psm == PSM_T4 { t4_from_stream_ct32(bytes_value, l, h, block_value.dbw)? } else { bytes_value.to_vec() };
    let indices = if four { bytes_value.iter().flat_map(|b| [b & 15, b >> 4]).collect() } else { bytes_value };
    let start_data = palette_start(t.cbp as u32)?;
    let all_data = palette_from_bytes(palettes.get(start_data..start_data + 1024)?, true);
    let base = if four { (t.csa as usize * 16).min(240) } else { 0 };
    let texture = ffx_packs::Texture { psm: t.psm, width_value: l, height_value: h, indices: &indices, palette: &all_data[base..base + if four { 16 } else { 256 }] };
    Some(ffx_packs::name_value(&texture, [x.0 as usize, y.0 as usize, x.1 as usize, y.1 as usize]))
}

fn blend_value(l: &Batch) -> Blend {
    if !l.blend_alpha() { return Blend::Opaque; }
    match l.alpha.map(|a| a & 0xff) { Some(0x48) => Blend::Additive, Some(0) => Blend::Opaque, _ => Blend::Alpha }
}

/// Region of the sheet used on one axis: (start, size, bound) in pixels.
/// Register modes: 0 repeat, 1 clamp, 2 clamp to [a, b], 3 repeat of the tile (mask a, base b).
fn axis_value(mode: u64, a: u64, b: u64, size_value: u32) -> (u32, u32, bool) {
    let (a, b) = (a as u32, b as u32);
    match mode {
        1 => (0, size_value, true),
        2 if a <= b && b < size_value => (a, b - a + 1, true),
        3 if (a + 1).is_power_of_two() && b & a == 0 && b + a < size_value => (b, a + 1, false),
        _ => (0, size_value, false),
    }
}

pub fn regions(l: &Batch) -> [(u32, u32, bool); 2] {
    let c = l.clamp.unwrap_or(0);
    [axis_value(c & 3, c >> 4 & 0x3ff, c >> 14 & 0x3ff, l.tex0.width_value()), axis_value(c >> 2 & 3, c >> 24 & 0x3ff, c >> 34 & 0x3ff, l.tex0.height_value())]
}

/// Gives the texels that are not seen the colour of the nearest one that is. Cut-out pictures (distant huts, foliage) were
/// painted on a plain colour, a red one in Kilika; the filters mix it into the edges, as an outline that the PS2 was too coarse to show.
/// Done once, at loading.
fn hide_background(i: &mut Image) {
    let (w, h) = (i.width_value as usize, i.height_value as usize);
    let seen = |c: &[u8]| c[3] != 0;
    if i.rgba.len() != 4 * w * h || i.rgba.chunks_exact(4).all(seen) { return; }
    let mut done: Vec<bool> = i.rgba.chunks_exact(4).map(seen).collect();
    let mut queue: std::collections::VecDeque<usize> = (0..w * h).filter(|&k| done[k]).collect();
    while let Some(k) = queue.pop_front() {
        let (x, y) = (k % w, k / w);
        let around = [(x > 0).then(|| k - 1), (x + 1 < w).then(|| k + 1), (y > 0).then(|| k - w), (y + 1 < h).then(|| k + w)];
        for n in around.into_iter().flatten() {
            if std::mem::replace(&mut done[n], true) { continue; }
            i.rgba.copy_within(4 * k..4 * k + 3, 4 * n);
            queue.push_back(n);
        }
    }
}

/// Extracts a region: it becomes a texture in its own right, repeated or clamped by the GPU.
fn slice_value(i: &Image, [x, y]: [(u32, u32, bool); 2]) -> Image {
    if (x.1, y.1) == (i.width_value, i.height_value) { return Image { width_value: i.width_value, height_value: i.height_value, rgba: i.rgba.clone(), key_value: i.key_value, name_value: None }; }
    let rgba = (y.0..y.0 + y.1).flat_map(|l| { let o = ((l * i.width_value + x.0) * 4) as usize; i.rgba[o..o + x.1 as usize * 4].iter().copied() }).collect();
    Image { width_value: x.1, height_value: y.1, rgba, key_value: i.key_value, name_value: None }
}

/// Do the two opposite edges of the image (axis 0: left/right, 1: top/bottom) join up? Average difference, alpha included.
fn join_value(i: &Image, axis_value: usize) -> bool {
    const GAP: u32 = 12;
    let (l, h) = (i.width_value as usize, i.height_value as usize);
    let (n, end_value, step) = if axis_value == 0 { (h, l - 1, l) } else { (l, (h - 1) * l, 1) };
    let total: u32 = (0..n).flat_map(|k| (0..4).map(move |c| (k, c)))
        .map(|(k, c)| i.rgba[k * step * 4 + c].abs_diff(i.rgba[(k * step + end_value) * 4 + c]) as u32).sum();
    total <= GAP * 4 * n as u32
}

/// Clamped edges of the batch (bit 0: S, bit 1: T). A "repeated" texture whose batch shows only one copy, without
/// scrolling, is clamped if its edges do not join: the smoothing would mix in the opposite edge (light line at the
/// joint of two mirrored halves, door of the Besaid Trial).
fn edges(l: &Batch, i: &Image) -> u8 {
    const MARGIN: f32 = 1.0 / 512.0;
    let r = regions(l);
    let fixed = l.mode != MODE_SCROLLING && l.normals.is_empty() && !matches!(l.second_value, Some(Second::Texcoords(_)));
    (0..2).filter(|&a| r[a].2 || fixed && l.texcoords.iter().all(|&t| (-MARGIN..=1.0 + MARGIN).contains(&uv_region(l, t)[a])) && !join_value(i, a))
        .fold(0, |b, a| b | 1 << a)
}

/// Hash of the vertices to deduplicate (fixed keys taken from the ISO: resistance to chosen collisions of
/// `SipHash` is useless here and cost half the time of this step).
#[derive(Default)]
struct Mixer(u64);
impl std::hash::Hasher for Mixer {
    fn write(&mut self, bytes_value: &[u8]) {
        for m in bytes_value.chunks(8) {
            let mut v = [0u8; 8];
            v[..m.len()].copy_from_slice(m);
            self.0 = (self.0.rotate_left(5) ^ u64::from_le_bytes(v)).wrapping_mul(0x517c_c1b7_2722_0a95);
        }
    }
    // The table takes the low bits for the slot: the high bits, better mixed, are brought down to them.
    fn finish(&self) -> u64 { self.0.rotate_left(26) }
}

/// Settings (two faces, depth written) of each batch. Each node of the map sets word 4 of the drawing kernel
/// (command 0x70010004): 0xA000 removes the faces seen from behind, 0 keeps them (foliage, veils, ropes). The
/// 16 bytes before it are its ZBUF_2 register: bit 32 set to 1 = depth not written. Valid until the next one.
pub fn settings_per_batch(d: &[u8], batches: &[(usize, usize)]) -> Vec<(bool, bool)> {
    const SETTING: u32 = 0x7001_0004;
    const ZBUF_2: u32 = 0x4f;
    let word_value = |o: usize| d.get(o..o + 4).map(|b| u32::from_le_bytes([b[0], b[1], b[2], b[3]]));
    let (mut o, mut current) = (0, (false, false));
    batches.iter().map(|&(start_data, end_value)| {
        while o < start_data {
            if word_value(o) == Some(SETTING) {
                current = (word_value(o + 4) == Some(0), o >= 16 && word_value(o - 8) == Some(ZBUF_2) && word_value(o - 12).is_some_and(|m| m & 1 == 0));
            }
            o += 4;
        }
        o = end_value;
        current
    }).collect()
}

/// File uv (whole sheet) -> uv of the batch's texture region.
fn uv_region(l: &Batch, t: [i16; 2]) -> [f32; 2] {
    let (r, size_value) = (regions(l), [l.tex0.width_value(), l.tex0.height_value()]);
    std::array::from_fn(|a| (t[a] as f32 / 4096.0 * size_value[a] as f32 - r[a].0 as f32) / r[a].1 as f32)
}

/// Direction stored in two numbers (unfolded octahedron): the normal of a reflection layer takes the place of the uv.
fn fold_value(n: [f32; 3]) -> [f32; 2] {
    let s = n[0].abs() + n[1].abs() + n[2].abs();
    if s == 0.0 { return [0.0; 2]; }
    let [x, y] = [n[0] / s, n[1] / s];
    if n[2] >= 0.0 { [x, y] } else { [(1.0 - y.abs()).copysign(x), (1.0 - x.abs()).copysign(y)] }
}

/// Vertex `k` of the batch (first key) and its deduplication key.
fn vertex_value(l: &Batch, k: usize) -> (VertexValue, [u32; 6]) {
    let (q, t, c) = (l.positions[k], l.normals.get(k).map_or_else(|| uv_region(l, l.texcoords[k]), |&n| fold_value(n)), l.colors[k]);
    (VertexValue { position: q, uv: t, color_value: c }, [q[0].to_bits(), q[1].to_bits(), q[2].to_bits(), t[0].to_bits(), t[1].to_bits(), u32::from_le_bytes(c)])
}

/// Second key of vertex `k`, `None` if the batch has none.
fn second_value(l: &Batch, k: usize) -> Option<SecondVertex> {
    debug_assert!(l.mode != MODE_SCROLLING || l.second_value.is_none());
    Some(match l.second_value.as_ref()? {
        Second::Positions(q) => q[k].map(f32::to_bits),
        Second::Texcoords(t) => { let [u, v] = uv_region(l, t[k]); [u.to_bits(), v.to_bits(), 0] }
        Second::Colors(c) => [u32::from_le_bytes(c[k]), 0, 0],
    })
}

/// Builds the map. The opaque batches are grouped by texture; the translucent ones keep the order of the
/// file (the game's drawing order), merging only the neighbours with the same state.
pub fn prepare(geometry: &[u8], textures: &[u8]) -> Result<MapReady, String> {
    // A map without any 3D batch (e.g. 1381) gives an empty scenery, not an error.
    let map_value = match analyse(geometry) {
        Err(ErrorMap::NoneBatch) => Map { batches: Vec::new(), objects: Vec::new() },
        r => r.map_err(|e| format!("{e:?}"))?,
    };
    let palettes = palettes_block(textures).unwrap_or(&[]);
    let mut p = MapReady::default();
    // Image 0: neutral white (128 = x1) for the batches without texture.
    p.images.push(Image { width_value: 1, height_value: 1, rgba: vec![128; 4], key_value: ImageKey::default(), name_value: None });
    // Object owning each batch (type 0/1 chunks of the file, see ambiance).
    let chunks = crate::ambience::analyse_chunks(geometry);
    let offsets: Vec<usize> = map_value.batches.iter().map(|l| l.offset).collect();
    let objects_batches = crate::ambience::object_per_batch(&chunks, &offsets);
    let slices = crate::ambience::slice_per_batch(&chunks, &offsets);
    // End of a batch: header (168 bytes with the first two commands), then 20 bytes per vertex and two masks.
    let extents: Vec<(usize, usize)> = map_value.batches.iter().map(|l| (l.offset, l.offset + 168 + 24 + 20 * l.positions.len())).collect();
    let settings = settings_per_batch(geometry, &extents);
    let nodes = crate::ambience::node_per_batch(&chunks, &offsets);
    // The texture descriptors: located once for the whole map.
    let blocks = descriptors(textures);
    let pack = ffx_packs::active_value();
    let mut sheets: HashMap<(u16, u8, u8, u8, u16, u8), Option<Image>> = HashMap::new();
    let mut known_value = HashMap::new();
    let mut batches: Vec<(Blend, bool, u8, usize, usize, u16)> = Vec::new();
    for (n, l) in map_value.batches.iter().enumerate() {
        let image = if l.texture_active() {
            let t = &l.tex0;
            let key_value = (t.tbp0, t.psm, t.tw, t.th, t.cbp, t.csa);
            let r = regions(l).map(|a| (a.0, a.1, false));
            *known_value.entry((key_value, r)).or_insert_with(|| {
                sheets.entry(key_value).or_insert_with(|| decode(t, textures, &blocks, palettes)).as_ref()
                    .map(|i| {
                        let name_value = pack.as_ref().and_then(|k| pack_name(t, textures, &blocks, palettes, r).filter(|n| k.contains_value(n)));
                        let mut image = Image { name_value, ..slice_value(i, r) };
                        hide_background(&mut image);
                        p.images.push(image);
                        p.images.len() - 1
                    })
            })
        } else { Some(0) };
        match image { Some(i) => batches.push((blend_value(l), l.prim & (1 << 5) != 0, edges(l, &p.images[i]), i, n, objects_batches[n])), None => p.batches_ignores += 1 }
    }
    // Stable sort: opaques first, by state; the translucent ones follow in their order.
    batches.sort_by_key(|&(m, f, b, i, n, _)| if m == Blend::Opaque { (0, f, i, b, slices[n], settings[n].0, nodes[n].1.after_characters, map_value.batches[n].mode) } else { (1, false, 0, 0, false, false, false, 0) });
    let total: usize = batches.iter().map(|l| map_value.batches[l.4].positions.len()).sum();
    let mut index: HashMap<[u32; 6], u32, std::hash::BuildHasherDefault<Mixer>> = HashMap::with_capacity_and_hasher(total / 2, Default::default());
    p.indices.reserve(total);
    p.vertices.reserve(total / 2);
    // Animated vertices first: their second key fits in a short buffer, indexed like the main one. The deduplication
    // key carries the mode and both keys.
    let mut animes: HashMap<([u32; 6], u8, SecondVertex), u32, std::hash::BuildHasherDefault<Mixer>> = HashMap::default();
    for &(_, _, _, _, n, _) in &batches {
        let l = &map_value.batches[n];
        for k in 0..l.positions.len() {
            let (s, key_value) = vertex_value(l, k);
            let Some(b) = second_value(l, k) else { break };
            animes.entry((key_value, l.mode, b)).or_insert_with(|| {
                p.vertices.push(s);
                p.seconds.push(b);
                p.vertices.len() as u32 - 1
            });
        }
    }
    for (m, f, b, i, n, object) in batches {
        let l = &map_value.batches[n];
        let start_data = p.indices.len() as u32;
        let (mut min, mut max) = ([f32::MAX; 3], [f32::MIN; 3]);
        for k in 0..l.positions.len() {
            let (s, key_value) = vertex_value(l, k);
            for a in 0..3 { min[a] = min[a].min(s.position[a]); max[a] = max[a].max(s.position[a]); }
            if let Some(Second::Positions(q)) = &l.second_value {
                for a in 0..3 { min[a] = min[a].min(q[k][a]); max[a] = max[a].max(q[k][a]); }
            }
            let v = match second_value(l, k) {
                Some(b) => animes[&(key_value, l.mode, b)],
                None => *index.entry(key_value).or_insert_with(|| {
                    p.vertices.push(s);
                    p.vertices.len() as u32 - 1
                }),
            };
            p.indices.push(v);
        }
        let end_value = p.indices.len() as u32;
        match p.groups.last_mut() {
            // Merge only the batches of the same object: its matrix/scrolling applies to the whole group.
            Some(g) if g.blend_value == m && g.fog == f && g.edges == b && g.image == i && g.object == object && g.anime == l.mode && g.slice_value == slices[n] && (g.two_faces, g.write_z) == settings[n]
                && (if m == Blend::Opaque { g.rank.after_characters == nodes[n].1.after_characters && !g.rank.after_characters } else { false } || g.node_value == nodes[n].0) => {
                g.indices.end = end_value;
                for a in 0..3 { g.min[a] = g.min[a].min(min[a]); g.max[a] = g.max[a].max(max[a]); }
            }
            _ => p.groups.push(Group { indices: start_data..end_value, image: i, blend_value: m, fog: f, edges: b, object, slice_value: slices[n], two_faces: settings[n].0, write_z: settings[n].1, node_value: nodes[n].0, rank: nodes[n].1, full_value: false, anime: l.mode, min, max }),
        }
    }
    let full_data: Vec<bool> = p.images.iter().map(|i| i.rgba.chunks_exact(4).all(|t| t[3] != 0)).collect();
    for g in &mut p.groups {
        g.full_value = g.anime == 0 && g.blend_value == Blend::Opaque && full_data[g.image]
            && p.indices[g.indices.start as usize..g.indices.end as usize].iter().all(|&i| p.vertices[i as usize].color_value[3] != 0);
    }
    Ok(p)
}

#[cfg(test)]
mod trials {
    #[test]
    fn last_settings_node() {
        let words_value = [0x108u32, 0, 0x4f, 0, 0x7001_0004, 0, 1, 1, 0x108, 1, 0x4f, 0, 0x7001_0004, 0xA000, 1];
        let d: Vec<u8> = words_value.iter().flat_map(|m| m.to_le_bytes()).collect();
        assert_eq!(super::settings_per_batch(&d, &[(24, 28), (28, 32), (56, 60)]), [(true, true), (true, true), (false, false)]);
    }

    #[test]
    fn edges_opposite() {
        // 4x2: last light column, identical rows.
        let line_value = [10u8, 10, 10, 128, 10, 10, 10, 128, 10, 10, 10, 128, 200, 200, 200, 128];
        // An unseen red texel takes the colour of its neighbour and stays unseen; a picture with nothing to see is left alone.
        let picture = |rgba: Vec<u8>| super::Image { width_value: 3, height_value: 1, rgba, key_value: Default::default(), name_value: None };
        let mut cut = picture([[255, 0, 0, 0], [255, 0, 0, 0], [9, 8, 7, 128]].concat());
        super::hide_background(&mut cut);
        assert_eq!(cut.rgba, [[9, 8, 7, 0], [9, 8, 7, 0], [9, 8, 7, 128]].concat());
        let mut empty = picture([255, 0, 0, 0].repeat(3));
        super::hide_background(&mut empty);
        assert_eq!(empty.rgba, [255, 0, 0, 0].repeat(3));
        let i = super::Image { width_value: 4, height_value: 2, rgba: [line_value, line_value].concat(), key_value: Default::default(), name_value: None };
        assert_eq!((super::join_value(&i, 0), super::join_value(&i, 1)), (false, true));
    }
}
