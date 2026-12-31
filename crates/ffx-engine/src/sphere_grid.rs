//! Native sphere grid (the "abmap" screen): the state comes from the game's work area (`lpamng`) when the screen is open,
//! otherwise from the ISO and save files. No GS geometry: shapes and models are read from the executable's
//! resident data, textures from the sphere grid's OEF2.
//! Origin: ref/ffxdecomp/src/game/abm (abm_25AEB0.c: drawing; ei_258140.c: loading, lines; ei_260A70.c: camera).
//! The particle effects (activation, warp, change of node) are drawn by the caller, from `State::effects`.
//! Not drawn here: names, windows and faces (2D of the menus).
use crate::map::Image;
use crate::effects::{packet_sprites, Ram, Sprite, M4};
use crate::{clip_matrix, bytes_value, Engine, FORMAT, DEPTH};
use ffx_assets::texture::palette_from_bytes;

/// Screen open: `g_AbmapRunning` and menu 0x13 active in `g_TkMenuMainActiveMask`.
const IN_RUN: u32 = 0x0032_7910;
const MENUS_ACTIVE: u32 = 0x0069_a86c;
const MENU_SPHERE_GRID: u32 = 1 << 0x13;
/// `lpamng` (work area, fixed address set by InitLpamng) and offsets of `AbmWork` (types_abm.h).
const WORK: u32 = 0x01e6_d0a0;
const T_MARKERS: u32 = 8;
const T_NODES: u32 = 0x808;
const T_LINKS: u32 = 0xa808;
const T_TOKENS: u32 = 0x11090;
const TOKEN_STEP: u32 = 0x50;
const T_SCALE: u32 = 0x11340;
const T_GRID_SCREEN: u32 = 0x113d0;
const T_LIGHT: u32 = 0x114d0;
const T_SINUS: u32 = 0x11554;
const T_PLAYER: u32 = 0x1156c;
const T_PULSATION: u32 = 0x11575;
const T_PRESENTS: u32 = 0x11579;
const T_FADE: u32 = 0x11598;
const T_IMAGE: u32 = 0x1164c;
/// Nodes within reach shown (1), counters of their glow, link being travelled and how far.
const T_REACH: u32 = 0x11573;
const T_GLOW: u32 = 0x11650;
const T_GLOW_START: u32 = 0x11654;
const T_LINK_MOVING: u32 = 0x115a8;
const T_MOVE: u32 = 0x115d0;
/// Resident tables of the executable (config/symbol_addrs.txt).
const SHAPES_MARKERS: u32 = 0x0032_76c0;
const SHAPES_ACTIVES: u32 = 0x0032_76e0;
const INACTIVE_SHAPES: u32 = 0x0032_7730;
const SHAPES_BACKGROUND: u32 = 0x0032_7780;
const SHAPE_GRID: u32 = 0x0033_a8a0;
/// Outline of the nodes within reach: icon narrower than 24 pixels, than 32, or larger.
const SHAPES_REACH: [u32; 3] = [0x0033_b910, 0x0033_b8a0, 0x0033_b830];
const RANKS_SIZES: u32 = 0x0032_7920;
const COLORS_CURSOR: u32 = 0x0032_7800;
const PALETTES_LINKS: u32 = 0x0032_7820;
const COLORS_DOTS: u32 = 0x0032_78b0;
const COLORS_DOTS_OFF: u32 = 0x0032_78d0;
const COLORS_RINGS: u32 = 0x0032_78f0;
const LIGHTS_PLAYERS: u32 = 0x0032_7790;
const MODEL_CURSOR: u32 = 0x0033_8260;
const MODEL_RING: u32 = 0x0033_89d0;
const MODEL_HALO: u32 = 0x0033_95e0;
const MODEL_DOT: u32 = 0x0033_a3f0;
const MODEL_PLATEAU: u32 = 0x0033_ca20;
const MODEL_PLATEAU_OTHER: u32 = 0x0035_5630;
/// Table of the square parameters loaded at start-up (`g_AbmapExcelTable`, pointer).
const TABLE_CASES: u32 = 0x006a_38f0;
/// Save: `SaveSphereGrid` and options (sphere grid type = bits 14..15).
const SAVE: u32 = 0x0031_b6bc;
const OPTIONS: u32 = 0x0031_d1dc;
/// Files of the ISO (disc directory 0x25, base 462): images, three planes (according to the sphere grid type).
pub const IMAGES_FILE: u32 = 470;
pub const PLAN_FILE: [u32; 3] = [471, 472, 473];

const SCREEN: [f32; 2] = [512.0, 416.0];
/// `sceVu0ViewScreenMatrix(512, 1, 1.0833334, 2048, 2048, 1, 2^24-1, 1, 65536)` (InitLpamng) and camera pull-back.
const FOCAL: f32 = 512.0;
const ASPECT_Y: f32 = 1.083_333_4;
const SETBACK: f32 = 512.0;
/// Background: 20 x 17 squares of 256 units (AbmapProjectGrid).
const BACKGROUND_COLUMNS: u32 = 20;
const BACKGROUND_LINES: u32 = 17;
const BACKGROUND_STEP: f32 = 256.0;
const BACKGROUND_ORIGIN: [f32; 2] = [-2560.0, -2336.0];
const NONE: u16 = 0xffff;

#[derive(Clone, Copy)]
pub struct Node { pub x: f32, pub y: f32, pub parameter: u16, pub active_value: u8, /** Within reach of the move or of the sphere being used. */ pub in_reach: bool }
#[derive(Clone, Copy)]
pub struct Link { pub a: u16, pub b: u16, pub center: u16, pub traversed: u8 }
#[derive(Clone, Copy, Default, Debug, PartialEq)]
pub struct Token { pub x: f32, pub y: f32, pub radius_value: f32, pub node_value: u16 }

/// Everything the image depends on from the game.
#[derive(Clone)]
pub struct State {
    /// x, y, size (0..7).
    pub markers: Vec<(f32, f32, u16)>,
    pub nodes: Vec<Node>,
    pub links: Vec<Link>,
    /// Seven characters then the cursor; zero radius = absent.
    pub tokens: [Token; 8],
    pub player: usize,
    pub presents: u8,
    /// Grid -> game screen, row-vector convention.
    pub matrix: M4,
    pub scale_value: f32,
    pub light: [f32; 2],
    pub pulsation: u8,
    pub sinus: f32,
    pub image: u32,
    /// Part of the way to the next game picture (in-between pictures), in pictures.
    pub part: f32,
    pub fade: f32,
    pub type_sphere_grid: u8,
    /// Glow of the nodes within reach: angle (65536 per turn) and strength (0..1).
    pub glow: [f32; 2],
    /// Link being travelled for the first time and the part already covered: its colour comes little by little.
    pub moving: Option<(u32, f32)>,
    /// Particle effects of the game's picture (activation of a node...).
    pub effects: Vec<Sprite>,
}

pub fn open_value(ram: &[u8]) -> bool {
    let r = Ram(ram);
    r.u32(IN_RUN) == 1 && r.u32(MENUS_ACTIVE) & MENU_SPHERE_GRID != 0
}

/// Sphere grid type chosen in the save (0, 1 or 2).
pub fn type_sphere_grid(ram: &[u8]) -> u8 { ((Ram(ram).u32(OPTIONS) >> 14 & 3) as u8).min(2) }

impl State {
    /// Screen open: everything is already computed by the game in `lpamng`.
    pub fn from_ram(ram: &[u8]) -> Option<State> {
        if !open_value(ram) { return None; }
        let r = Ram(ram);
        let t = WORK;
        let reach = r.u8(t + T_REACH) == 1;
        let count_data = |o: u32, max: i32| r.s16(t + o).clamp(0, max) as u32;
        Some(State {
            markers: (0..count_data(0, 128)).map(|i| { let a = t + T_MARKERS + 16 * i; (r.s16(a) as f32, r.s16(a + 2) as f32, r.u16(a + 6)) }).collect(),
            nodes: (0..count_data(2, 1024)).map(|i| { let a = t + T_NODES + 40 * i;
                Node { x: r.s16(a) as f32, y: r.s16(a + 2) as f32, parameter: r.u16(a + 6), active_value: r.u8(a + 33), in_reach: reach && r.u8(a + 34) & 2 != 0 } }).collect(),
            links: (0..count_data(4, 1024)).map(|i| { let a = t + T_LINKS + 20 * i;
                Link { a: r.u16(a), b: r.u16(a + 2), center: r.u16(a + 4), traversed: r.u8(a + 12) } }).collect(),
            tokens: std::array::from_fn(|i| { let a = t + T_TOKENS + TOKEN_STEP * i as u32;
                Token { x: r.f32(a), y: r.f32(a + 4), radius_value: r.f32(a + 0x3c), node_value: r.u16(a + 0x44) } }),
            player: (r.u8(t + T_PLAYER) as usize).min(6),
            presents: r.u8(t + T_PRESENTS),
            matrix: r.matrix(t + T_GRID_SCREEN),
            scale_value: r.f32(t + T_SCALE),
            light: [r.f32(t + T_LIGHT), r.f32(t + T_LIGHT + 4)],
            pulsation: r.u8(t + T_PULSATION),
            sinus: r.f32(t + T_SINUS),
            image: r.u32(t + T_IMAGE),
            part: 0.0,
            fade: r.f32(t + T_FADE),
            type_sphere_grid: type_sphere_grid(ram),
            glow: [(r.u32(t + T_GLOW) & 31) as f32 * 2048.0, r.u32(t + T_GLOW_START).min(16) as f32 / 16.0],
            moving: r.u32(t + T_LINK_MOVING).checked_sub(t + T_LINKS).map(|o| (o / 20, r.f32(t + T_MOVE).clamp(0.0, 1.0))).filter(|l| l.0 < 1024),
            effects: Vec::new(),
        })
    }

    /// Screen closed: plane read from the disc (`PLAN_FILE[type]`), content and positions read from the save
    /// (LoadAbmap then LoadSaveAbmap), camera on the character `player` with the saved zoom and tilt.
    pub fn from_files(ram: &[u8], plan: &[u8], images: &Images, player: usize, presents: u8, image: u32) -> Result<State, String> {
        let r = Ram(ram);
        let p = Ram(plan);
        if p.u8(0) != 0x31 { return Err("sphere grid layout invalid".into()); }
        let (nm, nn, nl) = (p.u16(2) as u32, p.u16(4) as u32, p.u16(6) as u32);
        let base_nodes = 16 + 16 * nm;
        let base_links = base_nodes + 12 * nn;
        if (base_links + 8 * nl) as usize > plan.len() { return Err("sphere grid layout truncated".into()); }
        let markers: Vec<_> = (0..nm).map(|i| { let a = 16 + 16 * i; (p.s16(a) as f32, p.s16(a + 2) as f32, p.u16(a + 6)) }).collect();
        let nodes: Vec<Node> = (0..nn).map(|i| {
            let a = base_nodes + 12 * i;
            let content_value = r.u8(SAVE + 2 * i);
            let parameter = if p.u16(a + 6) == NONE || content_value == 0xff { NONE } else { content_value as u16 };
            Node { x: p.s16(a) as f32, y: p.s16(a + 2) as f32, parameter, active_value: r.u8(SAVE + 2 * i + 1), in_reach: false }
        }).collect();
        // Valid links only (the rank serves as index in `linkTraversed`).
        let links: Vec<Link> = (0..nl).filter_map(|i| {
            let a = base_links + 8 * i;
            let (x, y) = (p.u16(a), p.u16(a + 2));
            (x != y && (x as u32) < nn && (y as u32) < nn).then(|| Link { a: x, b: y, center: p.u16(a + 4), traversed: 0 })
        }).enumerate().map(|(rank, l)| Link { traversed: r.u8(SAVE + 0xa00 + rank as u32), ..l }).collect();
        let player = player.min(6);
        let mut tokens = [Token::default(); 8];
        for (i, j) in tokens.iter_mut().enumerate() {
            let qui = if i == 7 { player } else { i };
            let rank = r.u16(SAVE + 0xf00 + 2 * qui as u32);
            let Some(n) = nodes.get(rank as usize) else { continue };
            if i < 7 && presents & 1 << i == 0 { continue; }
            *j = Token { x: n.x, y: n.y, radius_value: images.radius_value(n.parameter), node_value: rank };
        }
        let scale_value = [1.0, 0.5, 0.25, 0.125][(r.u8(SAVE + 0xf19) as usize).min(3)];
        let toggle = [0.0, -3640.0, -7281.0, 0.0][(r.u8(SAVE + 0xf18) as usize).min(3)] * std::f32::consts::TAU / 65536.0;
        // Bounds of the plane (AbmapCalcBounds), then the camera's pull-back (eiAbmCalc).
        let (mut min, mut max) = ([0f32; 2], [0f32; 2]);
        for &(x, y, size_value) in &markers {
            let [l, h] = images.sizes[size_value as usize & 7];
            for (k, (c, d)) in [(x, l), (y, h)].into_iter().enumerate() {
                min[k] = min[k].min(c - (d / 2) as f32);
                max[k] = max[k].max(c + (d / 2) as f32);
            }
        }
        let cursor = [tokens[7].x, tokens[7].y];
        let margin = [256.0 / scale_value - 96.0 / scale_value, 208.0 / scale_value - 96.0 / scale_value];
        let target_value: [f32; 2] = std::array::from_fn(|k| {
            let (a, b) = (min[k] + margin[k], max[k] - margin[k]);
            if b < a { 0.0 } else { cursor[k].clamp(a, b) }
        });
        Ok(State {
            matrix: camera(target_value, scale_value, toggle), markers, nodes, links, tokens, player, presents, scale_value,
            light: cursor, pulsation: 0x78, sinus: 0.0, image, part: 0.0, fade: 1.0, type_sphere_grid: type_sphere_grid(ram),
            glow: [0.0; 2], moving: None, effects: Vec::new(),
        })
    }
}

/// Two pictures of the same grid, seen by the same character.
pub fn joinable(a: &State, b: &State) -> bool {
    a.player == b.player && a.nodes.len() == b.nodes.len() && a.links.len() == b.links.len() && a.type_sphere_grid == b.type_sphere_grid
}

/// The grid at time `t` between two pictures of the game: only what moves is placed in between, the squares keep the state of `a`.
pub fn blend(a: &State, b: &State, t: f32) -> State {
    let mix = |x: f32, y: f32| x + (y - x) * t;
    let mut e = a.clone();
    for (line, (la, lb)) in e.matrix.iter_mut().zip(a.matrix.iter().zip(&b.matrix)) {
        for (v, (&x, &y)) in line.iter_mut().zip(la.iter().zip(lb)) { *v = mix(x, y); }
    }
    for (j, (x, y)) in e.tokens.iter_mut().zip(a.tokens.iter().zip(&b.tokens)) {
        // A ring that appears or goes away does not slide.
        if x.radius_value > 0.0 && y.radius_value > 0.0 {
            *j = Token { x: mix(x.x, y.x), y: mix(x.y, y.y), radius_value: mix(x.radius_value, y.radius_value), node_value: x.node_value };
        }
    }
    e.scale_value = mix(a.scale_value, b.scale_value);
    e.light = [mix(a.light[0], b.light[0]), mix(a.light[1], b.light[1])];
    e.pulsation = mix(a.pulsation as f32, b.pulsation as f32).round() as u8;
    e.sinus = mix(a.sinus, b.sinus);
    e.fade = mix(a.fade, b.fade);
    e.glow = [a.glow[0] + (b.glow[0] - a.glow[0]).rem_euclid(65536.0) * t, mix(a.glow[1], b.glow[1])];
    if let (Some((i, x)), Some((j, y))) = (a.moving, b.moving) { if i == j { e.moving = Some((i, mix(x, y))); } }
    // Counter of the slow glows and of the moving background; a new count does not run backwards.
    e.part = match b.image.wrapping_sub(a.image) { n @ 0..=16 => n as f32 * t, _ => 0.0 };
    e
}

/// Angle of the slow glows, in turns of 65536: 32 pictures per turn.
fn glow_angle(e: &State) -> f32 { ((e.image & 31) as f32 + e.part) * 2048.0 }

/// Grid -> screen: tilt around X, scale, pull-back, then the game's projection.
fn camera([x, y]: [f32; 2], s: f32, a: f32) -> M4 {
    let (sin, cos) = a.sin_cos();
    let lines_value = [[s, 0.0, 0.0], [0.0, cos * s, sin * s], [0.0, -sin * s, cos * s]];
    let t: [f32; 3] = std::array::from_fn(|c| -(x * lines_value[0][c] + y * lines_value[1][c]) + if c == 2 { SETBACK } else { 0.0 });
    let project = |v: [f32; 3], w: f32| [FOCAL * v[0] + 2048.0 * v[2], FOCAL * ASPECT_Y * v[1] + 2048.0 * v[2], w, v[2]];
    [project(lines_value[0], 0.0), project(lines_value[1], 0.0), project(lines_value[2], 0.0), project(t, 0.0)]
}

/// One image of the OEF2: its place in the texture window (x, y in steps of 16 pixels) and its texels.
struct Texture { image: Image, x: f32, y: f32 }

/// Images of the sphere grid's OEF2, designated by the palette (several share the same texture address).
pub struct Images {
    textures: std::collections::HashMap<u32, Texture>,
    sizes: [[i32; 2]; 8],
    widths: Vec<i32>,
}

impl Images {
    /// `oef2`: the `IMAGES_FILE` file, decompressed; `ram`: for the resident tables (icons, size ranks).
    pub fn read_data(oef2: &[u8], ram: &[u8]) -> Result<Images, String> {
        let lack = || "sphere grid OEF2 invalid".to_string();
        let word_value = |o: usize| oef2.get(o..o + 4).map(|v| u32::from_le_bytes(v.try_into().unwrap()) as usize).ok_or_else(lack);
        let short = |o: usize| oef2.get(o..o + 2).map(|v| u16::from_le_bytes(v.try_into().unwrap()) as usize).ok_or_else(lack);
        let (relocation, images, palettes) = (word_value(60)?, word_value(8)?, word_value(12)?);
        let mut textures = std::collections::HashMap::new();
        let mut dimensions = Vec::new();
        for i in 0..short(68)? {
            let e = images + 32 * i;
            let (l, h) = (short(e + 12)?, short(e + 14)?);
            dimensions.push([l as i32, h as i32]);
            let (texels, colors) = (word_value(relocation + word_value(relocation + 8)? + 4 * i)?, word_value(relocation + word_value(relocation + 12)? + 4 * i)?);
            if texels == 0 || colors == 0 { continue; }
            let cbp = short(palettes + 16 * i)? as u32;
            let palette = palette_from_bytes(oef2.get(relocation + colors..relocation + colors + 1024).ok_or_else(lack)?, true);
            let rgba = oef2.get(relocation + texels..relocation + texels + l * h).ok_or_else(lack)?.iter().flat_map(|&c| palette[c as usize]).collect();
            textures.insert(cbp, Texture { image: Image { key_value: Default::default(), name_value: None, width_value: l as u32, height_value: h as u32, rgba },
                x: 16.0 * *oef2.get(e + 8).ok_or_else(lack)? as f32, y: 16.0 * *oef2.get(e + 9).ok_or_else(lack)? as f32 });
        }
        let r = Ram(ram);
        let sizes = std::array::from_fn(|i| *dimensions.get(r.u8(RANKS_SIZES + i as u32) as usize).unwrap_or(&[0, 0]));
        // Width of the icon of each square parameter (AbmapSetupKindShapes).
        let widths = (0..0x82).map(|i| {
            let shape = first_image(&r, r.u32(SHAPES_ACTIVES + 4 * icon(&r, i)));
            if shape == 0 { 16 } else { (r.s16(shape + 0x20 + 12) - r.s16(shape + 0x20)) >> 4 }
        }).collect();
        Ok(Images { textures, sizes, widths })
    }

    fn radius_value(&self, parameter: u16) -> f32 {
        self.widths.get(parameter as usize).map_or(0.0, |&l| (l >> 1) as f32 + 3.0)
    }
}

/// Address of the record of a square parameter (`MsGetExcelData`).
fn case(r: &Ram, i: u32) -> u32 {
    let table = r.u32(TABLE_CASES);
    let (first_value, last_data, step, data_value) = (r.u16(table + 8) as u32, r.u16(table + 10) as u32, r.u16(table + 12) as u32, r.u32(table + 16));
    let rank = if (first_value..=last_data).contains(&i) { i - first_value } else { 0 };
    table + data_value + rank * step
}
fn case_flags(r: &Ram, i: u32) -> u16 { r.u16(case(r, i) + 16) }
fn icon(r: &Ram, i: u32) -> u32 { (r.u8(case(r, i) + 22) as u32).min(18) }

fn first_image(r: &Ram, animation: u32) -> u32 {
    if animation == 0 { 0 } else { animation.wrapping_add(r.s16(animation + 0x10) as u32) }
}

#[repr(C)]
#[derive(Clone, Copy)]
struct VertexValue { position: [f32; 3], uv: [f32; 2], color_value: [u8; 4] }
#[repr(C)]
#[derive(Clone, Copy)]
struct Instance { position: [f32; 2], scale_value: f32, tint: [u8; 4] }
#[repr(C)]
#[derive(Clone, Copy)]
struct LinkVertex { center: [f32; 2], normal: [f32; 2], offset: f32, link_value: u32, rank: u32 }
/// Uniform (std140): matrix, screen + scroll, palette of the traversed links, traversed links (1 bit per link).
#[repr(C)]
#[derive(Clone, Copy)]
struct View { clip: M4, screen: [f32; 4], palette: [[f32; 4]; 5], traversed_value: [[u32; 4]; 8] }

#[derive(Clone, Default)]
struct Piece { vertices: std::ops::Range<u32>, image: Option<usize> }
#[derive(Clone, Copy, PartialEq)]
enum Tube { Image, Grid, FlatArea, FlatAreaAdd, ImageAdd }
struct Drawing { tube: Tube, piece: Piece, instances: std::ops::Range<u32> }

/// Static data sent once per opening of the screen (or change of plane) and small buffers per image.
pub struct SphereGrid {
    vertices: wgpu::Buffer,
    links: wgpu::Buffer,
    vertices_links: u32,
    instances: wgpu::Buffer,
    capacity: u64,
    view_value: wgpu::Buffer,
    link_view: wgpu::BindGroup,
    images: Vec<[wgpu::BindGroup; 4]>,
    tubes: [wgpu::RenderPipeline; 5],
    tube_links: wgpu::RenderPipeline,
    background: Piece,
    grid: Piece,
    markers: [Piece; 8],
    actives: Vec<Piece>,
    inactive: Vec<Piece>,
    reach: [Piece; 3],
    cursor: Piece,
    ring_value: Piece,
    halo: Piece,
    dot: Piece,
    plateau: Piece,
    drawings: Vec<Drawing>,
    /// Square parameter -> (icon, flags).
    cases: Vec<(u32, u16)>,
    colors: Colors,
    /// Width in pixels of the icon of each square parameter.
    widths: Vec<i32>,
    /// Fingerprint of the plane sent (positions of the squares and links).
    pub fingerprint: u64,
}

struct Colors {
    cursors: [[u8; 4]; 7],
    palettes: [[[u8; 4]; 4]; 7],
    dots: [[u8; 4]; 7],
    off_value: [[u8; 4]; 7],
    rings: [[u8; 4]; 8],
    lights: [[f32; 3]; 7],
}

/// What forces the static geometry to be rebuilt.
pub fn fingerprint(e: &State) -> u64 {
    let mix = |h: u64, v: u64| (h ^ v).wrapping_mul(0x100_0000_01b3);
    let h = e.nodes.iter().fold(0xcbf2_9ce4_8422_2325, |h, n| mix(mix(mix(h, n.x.to_bits() as u64), n.y.to_bits() as u64), (n.parameter == NONE) as u64));
    e.links.iter().fold(mix(h, e.type_sphere_grid as u64), |h, l| mix(h, l.a as u64 | (l.b as u64) << 16 | (l.center as u64) << 32))
}

impl SphereGrid {
    pub fn new_value(m: &Engine, ram: &[u8], images: &Images, e: &State) -> SphereGrid {
        let r = Ram(ram);
        let d = &m.device;
        let mut vertices: Vec<VertexValue> = Vec::new();
        let mut sent: Vec<[wgpu::BindGroup; 4]> = Vec::new();
        let mut ranks_value = std::collections::HashMap::new();
        // `OpShapePacket` shape -> local triangles; uv brought back to the image designated by the palette.
        let mut shape = |vertices: &mut Vec<VertexValue>, packet: u32| -> Piece {
            let start_data = vertices.len() as u32;
            if packet == 0 { return Piece { vertices: start_data..start_data, image: None }; }
            let identity: M4 = [[1.0, 0.0, 0.0, 0.0], [0.0, 1.0, 0.0, 0.0], [0.0; 4], [0.0, 0.0, 0.0, 1.0]];
            let mut faces: Vec<Sprite> = Vec::new();
            packet_sprites(&r, &identity, packet, [128; 4], 0, &mut faces);
            let mut image = None;
            for f in &faces {
                let cbp = (f.tex0 >> 37) as u32 & 0x3fff;
                let Some(t) = images.textures.get(&cbp) else { continue };
                image = Some(*ranks_value.entry(cbp).or_insert_with(|| { sent.push(m.send_image(&t.image)); sent.len() - 1 }));
                let window = [26, 30].map(|b| (1u32 << ((f.tex0 >> b) & 15)) as f32);
                let uv = |k: usize| [(f.uv[k][0] * window[0] - t.x) / t.image.width_value as f32, (f.uv[k][1] * window[1] - t.y) / t.image.height_value as f32];
                for k in [0, 1, 2, 2, 1, 3] {
                    vertices.push(VertexValue { position: [f.corners[k][0], f.corners[k][1], 0.0], uv: uv(k), color_value: f.colors[k] });
                }
            }
            Piece { vertices: start_data..vertices.len() as u32, image }
        };
        let markers = std::array::from_fn(|i| shape(&mut vertices, first_image(&r, r.u32(SHAPES_MARKERS + 4 * i as u32))));
        let actives = (0..19).map(|i| shape(&mut vertices, first_image(&r, r.u32(SHAPES_ACTIVES + 4 * i)))).collect();
        let inactive = (0..19).map(|i| shape(&mut vertices, first_image(&r, r.u32(INACTIVE_SHAPES + 4 * i)))).collect();
        let reach = SHAPES_REACH.map(|a| shape(&mut vertices, first_image(&r, a)));
        // Background and grid lines: only the shape's texture is used, on a one-square quad.
        let mut square = |vertices: &mut Vec<VertexValue>, animation: u32| -> Piece {
            let piece = shape(vertices, first_image(&r, animation));
            vertices.truncate(piece.vertices.start as usize);
            for (x, y) in [(0.0, 0.0), (1.0, 0.0), (0.0, 1.0), (0.0, 1.0), (1.0, 0.0), (1.0, 1.0f32)] {
                vertices.push(VertexValue { position: [x * BACKGROUND_STEP, y * BACKGROUND_STEP, 0.0], uv: [x, y], color_value: [128; 4] });
            }
            Piece { vertices: piece.vertices.start..vertices.len() as u32, image: piece.image }
        };
        let background = square(&mut vertices, r.u32(SHAPES_BACKGROUND));
        // The animated grid is drawn at z 0x2000 with a "greater" test: it only appears on the core of the links.
        let grid = square(&mut vertices, SHAPE_GRID);
        let mut model = |a: u32| { let start_data = vertices.len() as u32; model_uni(&r, a, &mut vertices); Piece { vertices: start_data..vertices.len() as u32, image: None } };
        let (cursor, ring_value, halo, dot) = (model(MODEL_CURSOR), model(MODEL_RING), model(MODEL_HALO), model(MODEL_DOT));
        let plateau = model(if e.type_sphere_grid == 2 { MODEL_PLATEAU_OTHER } else { MODEL_PLATEAU });

        let color_value = |a: u32| r.u32(a).to_le_bytes();
        let colors = Colors {
            cursors: std::array::from_fn(|i| color_value(COLORS_CURSOR + 4 * i as u32)),
            palettes: std::array::from_fn(|j| std::array::from_fn(|i| color_value(PALETTES_LINKS + 20 * j as u32 + 4 * i as u32))),
            dots: std::array::from_fn(|i| color_value(COLORS_DOTS + 4 * i as u32)),
            off_value: std::array::from_fn(|i| color_value(COLORS_DOTS_OFF + 4 * i as u32)),
            rings: std::array::from_fn(|i| color_value(COLORS_RINGS + 4 * i as u32)),
            lights: std::array::from_fn(|j| std::array::from_fn(|i| r.f32(LIGHTS_PLAYERS + 16 * j as u32 + 4 * i as u32))),
        };
        let traits = geometry_links(e, images);

        let code = d.create_shader_module(wgpu::include_wgsl!("sphere_grid.wgsl"));
        let plan_view = d.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor { label: None, entries: &[wgpu::BindGroupLayoutEntry {
            binding: 0, visibility: wgpu::ShaderStages::VERTEX_FRAGMENT, count: None,
            ty: wgpu::BindingType::Buffer { ty: wgpu::BufferBindingType::Uniform, has_dynamic_offset: false, min_binding_size: None } }] });
        let with_image = d.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor { label: None, bind_group_layouts: &[&plan_view, &m.plan_image], push_constant_ranges: &[] });
        let without_image = d.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor { label: None, bind_group_layouts: &[&plan_view], push_constant_ranges: &[] });
        let per_vertex = wgpu::VertexBufferLayout { array_stride: std::mem::size_of::<VertexValue>() as u64, step_mode: wgpu::VertexStepMode::Vertex,
            attributes: &wgpu::vertex_attr_array![0 => Float32x3, 1 => Float32x2, 2 => Unorm8x4] };
        let per_instance = wgpu::VertexBufferLayout { array_stride: std::mem::size_of::<Instance>() as u64, step_mode: wgpu::VertexStepMode::Instance,
            attributes: &wgpu::vertex_attr_array![3 => Float32x2, 4 => Float32, 5 => Unorm8x4] };
        let per_trait = wgpu::VertexBufferLayout { array_stride: std::mem::size_of::<LinkVertex>() as u64, step_mode: wgpu::VertexStepMode::Vertex,
            attributes: &wgpu::vertex_attr_array![0 => Float32x2, 1 => Float32x2, 2 => Float32, 3 => Uint32, 4 => Uint32] };
        let tube = |plan: &wgpu::PipelineLayout, vertex_value: &str, fragment: &str, add_value: bool, buffers_value: &[wgpu::VertexBufferLayout]| {
            use wgpu::{BlendComponent as B, BlendFactor as F, BlendOperation as O};
            let destination = if add_value { F::One } else { F::OneMinusSrcAlpha };
            d.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                label: None, layout: Some(plan),
                vertex: wgpu::VertexState { module: &code, entry_point: Some(vertex_value), compilation_options: Default::default(), buffers: buffers_value },
                primitive: Default::default(),
                // The game draws in order: neither depth test nor depth write.
                depth_stencil: Some(wgpu::DepthStencilState { format: DEPTH, depth_write_enabled: false,
                    depth_compare: wgpu::CompareFunction::Always, stencil: Default::default(), bias: Default::default() }),
                multisample: Default::default(),
                fragment: Some(wgpu::FragmentState { module: &code, entry_point: Some(fragment), compilation_options: Default::default(),
                    targets: &[Some(wgpu::ColorTargetState { format: FORMAT, write_mask: wgpu::ColorWrites::ALL, blend: Some(wgpu::BlendState {
                        color: B { src_factor: F::SrcAlpha, dst_factor: destination, operation: O::Add },
                        alpha: B { src_factor: F::Zero, dst_factor: F::One, operation: O::Add } }) })] }),
                multiview: None, cache: None,
            })
        };
        let shapes = [per_vertex.clone(), per_instance.clone()];
        let tubes = [
            tube(&with_image, "vertex_v", "fragment_image", false, &shapes),
            tube(&with_image, "vertex_glow_link", "fragment_grid", true, &[per_trait.clone()]),
            tube(&without_image, "vertex_v", "fragment_flat_area", false, &shapes),
            tube(&without_image, "vertex_v", "fragment_flat_area", true, &shapes),
            tube(&with_image, "vertex_v", "fragment_image", true, &shapes),
        ];
        let tube_links = tube(&without_image, "link_vertex", "fragment_flat_area", false, &[per_trait.clone()]);
        let view_value = d.create_buffer(&wgpu::BufferDescriptor { label: None, size: std::mem::size_of::<View>() as u64, usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST, mapped_at_creation: false });
        let link_view = d.create_bind_group(&wgpu::BindGroupDescriptor { label: None, layout: &plan_view, entries: &[wgpu::BindGroupEntry { binding: 0, resource: view_value.as_entire_binding() }] });
        let capacity = 8192u64;
        let instances = d.create_buffer(&wgpu::BufferDescriptor { label: None, size: capacity * std::mem::size_of::<Instance>() as u64, usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST, mapped_at_creation: false });
        SphereGrid {
            vertices: m.buffer_value(&vertices, wgpu::BufferUsages::VERTEX), links: m.buffer_value(&traits, wgpu::BufferUsages::VERTEX), vertices_links: traits.len() as u32,
            instances, capacity, view_value, link_view, images: sent, tubes, tube_links, background, grid, markers, actives, inactive, reach,
            cursor, ring_value, halo, dot, plateau, drawings: Vec::new(),
            cases: (0..0x82).map(|i| (icon(&r, i), case_flags(&r, i))).collect(),
            colors, widths: images.widths.clone(), fingerprint: fingerprint(e),
        }
    }

    /// Matrix, colours and instances of the image: to call before the pass.
    pub fn rule(&mut self, m: &Engine, e: &State) {
        let c = &self.colors;
        let player = e.player;
        let mut traversed_value = [[0u32; 4]; 8];
        for (i, l) in e.links.iter().enumerate().take(1024) {
            if l.traversed & 1 << player != 0 { traversed_value[i / 128][i / 32 % 4] |= 1 << (i % 32); }
        }
        let plain = |v: [u8; 4]| [v[0] as f32 / 255.0, v[1] as f32 / 255.0, v[2] as f32 / 255.0, 1.0];
        let p = c.palettes[player];
        let view_value = View {
            clip: clip_matrix(&e.matrix, SCREEN),
            screen: [SCREEN[0] / crate::tighten(), SCREEN[1], ((e.image & 0x1ff) as f32 + e.part) / 256.0 - 1.0, 0.0],
            palette: [plain(p[0]), plain(p[1]), plain(p[2]), plain(p[3]), e.moving.map_or([-1.0, 0.0, 0.0, 0.0], |(i, part)| [i as f32, part, 0.0, 0.0])],
            traversed_value,
        };
        m.file.write_buffer(&self.view_value, 0, bytes_value(&[view_value]));

        let mut instances: Vec<Instance> = Vec::with_capacity(4096);
        let mut drawings: Vec<Drawing> = Vec::new();
        let mut add_value = |tube: Tube, piece: &Piece, list_value: &mut dyn Iterator<Item = Instance>| {
            let start_data = instances.len() as u32;
            instances.extend(list_value);
            let end_value = instances.len() as u32;
            if end_value > start_data && !piece.vertices.is_empty() { drawings.push(Drawing { tube, piece: piece.clone(), instances: start_data..end_value }); }
        };
        let en = |x: f32, y: f32, scale_value: f32, tint: [u8; 4]| Instance { position: [x, y], scale_value, tint };
        let cases_background = || (0..BACKGROUND_LINES).flat_map(|l| (0..BACKGROUND_COLUMNS).map(move |k| [BACKGROUND_ORIGIN[0] + BACKGROUND_STEP * k as f32, BACKGROUND_ORIGIN[1] + BACKGROUND_STEP * l as f32]));
        // Order of eiAbmDrawImmediate, then the deferred models.
        add_value(Tube::Image, &self.background, &mut cases_background().map(|[x, y]| en(x, y, 1.0, [64; 4])));
        for (size_value, piece) in self.markers.iter().enumerate() {
            add_value(Tube::Image, piece, &mut e.markers.iter().filter(|m| m.2 as usize == size_value).map(|&(x, y, _)| en(x, y, 1.0, [64; 4])));
        }
        add_value(Tube::FlatArea, &self.plateau, &mut std::iter::once(en(0.0, 0.0, 1.0, [128, 128, 128, 64])));
        // Glows of the squares near the cursor (AbmapDrawNodeHalos): intensity according to the distance to the light.
        let light = c.lights[player];
        add_value(Tube::FlatAreaAdd, &self.halo, &mut e.nodes.iter().filter(|n| n.parameter != NONE).filter_map(|n| {
            let l = (n.x - e.light[0]).hypot(n.y - e.light[1]) / 256.0;
            // In the central quarter of the radius, the game lights nothing.
            if !(0.25..1.0).contains(&l) { return None; }
            let force = 0x60 as f32 * (1.0 - l);
            let k = |v: f32| (128.0 * v).min(255.0) as u8;
            Some(en(n.x, n.y, self.case_scale(n.parameter), [k(light[0]), k(light[1]), k(light[2]), force as u8]))
        }));
        for (i, (actives, inactive)) in self.actives.iter().zip(&self.inactive).enumerate() {
            for (piece, read_value, v) in [(actives, true, 0x60u8), (inactive, false, 0x25)] {
                add_value(Tube::Image, piece, &mut e.nodes.iter().filter(|n| self.cases.get(n.parameter as usize).is_some_and(|c| c.0 as usize == i) && (n.active_value & 1 << player != 0) == read_value)
                    .map(|n| en(n.x, n.y, 1.0, [v, if read_value { v } else { 0x24 }, if read_value { v } else { 0x24 }, 128])));
            }
        }
        // Outline of the nodes within reach, in the character's colour, slowly glowing (AbmapDrawNodesEamap).
        let force = ((((e.glow[0] - 16384.0) * std::f32::consts::TAU / 65536.0).sin() + 1.0) * 24.0 + 128.0) * e.glow[1] / 128.0;
        let tint = p[1].map(|v| (v as f32 * force).min(255.0) as u8);
        for (i, piece) in self.reach.iter().enumerate() {
            add_value(Tube::ImageAdd, piece, &mut e.nodes.iter().filter(|n| n.in_reach && n.parameter != NONE && i == match self.case_width(n.parameter) { ..24 => 0, 24..32 => 1, _ => 2 })
                .map(|n| en(n.x, n.y, 1.0, tint)));
        }
        // Seven dots around the abilities: one character per dot, lit if they have activated the square.
        let fade_zoom = ((e.scale_value - 0.375) * 8.0).clamp(0.0, 1.0);
        if fade_zoom > 0.0 {
            let angle = glow_angle(e);
            let mut dots = Vec::new();
            for (i, n) in e.nodes.iter().enumerate() {
                let Some(&(_, flags_value)) = self.cases.get(n.parameter as usize) else { continue };
                if flags_value == 0 || flags_value & 0x8000 != 0 { continue; }
                let radius_value = (self.case_width(n.parameter) / 2) as f32 + 3.0;
                // Phase specific to the square: rank with reversed bits (LoadAbmap).
                let phase = (((i as u16 & 0x3ff).reverse_bits() >> 6) as u32) << 6;
                let vif = 0x60 as f32 + 128.0 * 0.15 * ((angle + phase as f32) * std::f32::consts::TAU / 65536.0).sin();
                let read_data_value = n.active_value & e.presents;
                for j in 0..7 {
                    let a = j as f32 * std::f32::consts::TAU / 7.0;
                    let (x, y) = (n.x + (a.sin() * radius_value).trunc(), n.y - (a.cos() * radius_value).trunc());
                    let tint = if read_data_value & 1 << j != 0 {
                        let k = |v: u8| (v as f32 * vif / 128.0).min(255.0) as u8;
                        let v = c.dots[j];
                        [k(v[0]), k(v[1]), k(v[2]), 128]
                    } else { c.off_value[j] };
                    dots.push(en(x, y, 0.0008, [tint[0], tint[1], tint[2], (tint[3] as f32 * fade_zoom) as u8]));
                }
            }
            add_value(Tube::FlatArea, &self.dot, &mut dots.into_iter());
        }
        let cursor = c.cursors[player];
        add_value(Tube::FlatAreaAdd, &self.cursor, &mut std::iter::once(en(e.light[0], e.light[1], (e.sinus * 3.0 + 125.0) * 0.000_781_25,
            [cursor[0], cursor[1], cursor[2], e.pulsation >> 1])));
        // Rings of the characters and of the cursor; on the current character's square, the others are hidden.
        let case_current = e.tokens[player].node_value;
        for (i, j) in e.tokens.iter().enumerate() {
            if j.radius_value <= 0.0 || (j.node_value == case_current && i != player && i != 7) { continue; }
            let phase = (glow_angle(e) + 8192.0 * i as f32) * std::f32::consts::TAU / 65536.0;
            let alpha = ((phase.sin() + 1.0) * 16.0 + 96.0) * e.fade.clamp(0.0, 1.0);
            let v = c.rings[i];
            add_value(Tube::FlatAreaAdd, &self.ring_value, &mut std::iter::once(en(j.x, j.y, j.radius_value * 0.00125, [v[0], v[1], v[2], alpha as u8])));
        }
        instances.truncate(self.capacity as usize);
        for d in &mut drawings { d.instances.end = d.instances.end.min(instances.len() as u32); }
        m.file.write_buffer(&self.instances, 0, bytes_value(&instances));
        self.drawings = drawings;
    }

    fn case_width(&self, parameter: u16) -> i32 { self.widths.get(parameter as usize).copied().unwrap_or(16) }

    fn case_scale(&self, parameter: u16) -> f32 { self.case_width(parameter) as f32 * 0.000_078_125 }

    /// Adds the screen to the pass. Returns the number of draw calls.
    pub fn draw_value(&self, p: &mut wgpu::RenderPass) -> usize {
        p.set_bind_group(0, &self.link_view, &[]);
        let mut links_facts = false;
        let mut n = 0;
        for d in &self.drawings {
            // The lines come after the background and the marks, before everything else.
            if !links_facts && d.piece.vertices.start == self.plateau.vertices.start {
                p.set_pipeline(&self.tube_links);
                p.set_vertex_buffer(0, self.links.slice(..));
                p.draw(0..self.vertices_links, 0..1);
                links_facts = true;
                n += 1;
                if let Some(i) = self.grid.image {
                    // Two layers (instances 0 and 1), repeated texture.
                    p.set_pipeline(&self.tubes[Tube::Grid as usize]);
                    p.set_bind_group(1, &self.images[i][0], &[]);
                    p.draw(0..self.vertices_links, 0..2);
                    n += 1;
                }
            }
            let tube = &self.tubes[d.tube as usize];
            match (d.tube, d.piece.image) {
                (Tube::Image | Tube::ImageAdd, Some(i)) => {
                    p.set_pipeline(tube);
                    p.set_bind_group(1, &self.images[i][3], &[]);
                }
                (Tube::FlatArea | Tube::FlatAreaAdd, _) => p.set_pipeline(tube),
                _ => continue,
            }
            p.set_vertex_buffer(0, self.vertices.slice(..));
            p.set_vertex_buffer(1, self.instances.slice(..));
            p.draw(d.piece.vertices.clone(), d.instances.clone());
            n += 1;
        }
        n
    }
}

/// Untextured OMD model: groups of triangles (types 0, 1) and quadrilaterals (4, 5), lit or not;
/// each record starts with the colours then the vertex indices (types_task.h).
fn model_uni(r: &Ram, model: u32, output: &mut Vec<VertexValue>) {
    let total = r.s16(model + 16).clamp(0, 8192);
    let points = model.wrapping_add(r.u32(model + 8));
    let mut group = model.wrapping_add(r.u32(model + 4));
    let mut facts = 0;
    while facts < total {
        let (kind_value, n) = (r.u8(group + 1), r.s16(group + 2));
        let (corners, size_value) = match kind_value { 0 => (3, 20), 1 => (3, 28), 4 => (4, 24), 5 => (4, 32), _ => break };
        if n <= 0 { break; }
        for q in 0..n as u32 {
            let face = group + 16 + size_value * q;
            let order: &[u32] = if corners == 3 { &[0, 1, 2] } else { &[0, 1, 2, 2, 1, 3] };
            for &k in order {
                let v = points + 6 * r.u16(face + 4 * corners + 2 * k) as u32;
                output.push(VertexValue { position: [r.s16(v) as f32, r.s16(v + 2) as f32, r.s16(v + 4) as f32], uv: [0.0; 2], color_value: r.u32(face + 4 * k).to_le_bytes() });
            }
        }
        facts += n;
        group += 16 + size_value * n as u32;
    }
}

/// Points of a link: (position, tangent), from the edge of one square to that of the other (AbmapCalcLinkPoints*).
fn points_link(a: [f32; 2], b: [f32; 2], center: Option<[f32; 2]>, ra: f32, rb: f32) -> Vec<([f32; 2], [f32; 2])> {
    let unit = |v: [f32; 2]| { let l = v[0].hypot(v[1]); if l > 0.0 { [v[0] / l, v[1] / l] } else { [0.0, 0.0] } };
    let gap = |p: [f32; 2], q: [f32; 2]| [q[0] - p[0], q[1] - p[1]];
    let Some(c) = center else {
        let d = unit(gap(a, b));
        return vec![([a[0] + d[0] * ra, a[1] + d[1] * ra], d), ([b[0] - d[0] * rb, b[1] - d[1] * rb], d)];
    };
    let (u, v) = (gap(c, a), gap(c, b));
    let (l0, l1) = (u[0].hypot(u[1]), v[0].hypot(v[1]));
    if l0 <= 0.0 || l1 <= 0.0 { return Vec::new(); }
    let a0 = u[1].atan2(u[0]);
    let mut turn = v[1].atan2(v[0]) - a0;
    if turn > std::f32::consts::PI { turn -= std::f32::consts::TAU; }
    if turn < -std::f32::consts::PI { turn += std::f32::consts::TAU; }
    let sign = if turn > 0.0 { 1.0 } else { -1.0 };
    let start_data = a0 + sign * ra / l0;
    let arc = turn - sign * (ra / l0 + rb / l1);
    let n = ((arc * (l0 + l1)).abs() / 20.0) as usize;
    let n = n.clamp(2, 6);
    let step = 1.0 / (n + 1) as f32;
    let mut pts = vec![a];
    for k in 0..n + 2 {
        let angle = start_data + arc * step * k as f32;
        let radius_value = l0 + (l1 - l0) * step * k as f32;
        pts.push([c[0] + angle.cos() * radius_value, c[1] + angle.sin() * radius_value]);
    }
    pts.push(b);
    pts.windows(3).map(|w| {
        let (input, output) = (unit(gap(w[0], w[1])), unit(gap(w[1], w[2])));
        (w[1], unit([input[0] + output[0], input[1] + output[1]]))
    }).collect()
}

/// Lines of all the links: seven one-pixel lines at 0, +-1, +-2, +-4 pixels from the centre (AbmapDrawLink*).
fn geometry_links(e: &State, images: &Images) -> Vec<LinkVertex> {
    const OFFSETS: [f32; 7] = [1.0, -1.0, 2.0, -2.0, 4.0, -4.0, 0.0];
    let mut s = Vec::new();
    let node_value = |i: u16| e.nodes.get(i as usize);
    for (rank, l) in e.links.iter().enumerate().take(1024) {
        let (Some(a), Some(b)) = (node_value(l.a), node_value(l.b)) else { continue };
        let radius_value = |p: u16| images.widths.get(p as usize).map_or(0.0, |&v| (v / 2) as f32);
        let center = if l.center == NONE { None } else { node_value(l.center).map(|c| [c.x, c.y]) };
        let pts = points_link([a.x, a.y], [b.x, b.y], center, radius_value(a.parameter), radius_value(b.parameter));
        for pair in pts.windows(2) {
            for (k, &offset) in OFFSETS.iter().enumerate() {
                let vertex_value = |(p, t): ([f32; 2], [f32; 2]), edge: f32| LinkVertex { center: p, normal: [t[1], -t[0]], offset: offset + edge, link_value: rank as u32, rank: k as u32 };
                let (p, q) = (pair[0], pair[1]);
                for (end_value, edge) in [(p, -0.5), (p, 0.5), (q, -0.5), (q, -0.5), (p, 0.5), (q, 0.5)] { s.push(vertex_value(end_value, edge)); }
            }
        }
    }
    s
}
