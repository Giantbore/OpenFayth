//! "Frontend" hook of the runtime (crate `ffx-play` and, later, the Windows build /
//! handheld).
//!
//! The runtime has only one natural periodic entry point: the VBlank. At each
//! VBlank, `on_vblank` (called at the end of `Ctx::fire_vblank`) does four things:
//!
//! 1. it captures the displayed image — same path as the `FFX_EXP_DISPFB`
//!    captures: the private registers PMODE/DISPFB are copied into `Gs::exp_disp`,
//!    then `Gs::refresh_fb` (gs.rs:1728) rereads the GS local-memory display bank
//!    (the `write_ppm` of gs.rs:2046 writes exactly this buffer `gs.fb`);
//! 2. it writes the pad mask chosen by the application into the game's padArea
//!    (`Ctx::pad_write_mask`, same convention as padscript.rs);
//! 3. it keeps the statistics (vbl/s, % of speed, frame primitives, host time)
//!    and writes them to standard output if `FFX_PLAY_STATS_STDOUT=1`;
//! 4. it calls the callback installed by the application (`set_sink`), which
//!    presents the image and returns the actions (pad, keys, save).
//!
//! All state lives in statics: nothing enters the structures saved by snapshot.
//! The module makes no SDL call: dynamic loading of SDL2 is the job of the
//! `ffx-play` crate.

use std::collections::BTreeMap;
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
use std::sync::mpsc::{sync_channel, SyncSender};
use std::sync::{Condvar, Mutex, MutexGuard, OnceLock};
use std::time::{Duration, Instant};

use crate::Ctx;

// ----------------------------------------------------------------- live rendering
//
// FFX_PLAY_RENDER=gles|vk (ffx-play): each GIF packet the GS receives
// (`Gs::feed`, hook in gs.rs) is copied into a queue; at VBlank the queue is
// handed to the callback (`Frame::gif`), which replays it in a live
// `ps2_gs_front::Player`. The display registers are handed over at each VBlank
// (`Frame::privs`). None of these copies takes place until `set_live` is called.

/// A GIF packet received by the GS, in arrival order (path 1, 2 or 3).
#[derive(Clone)]
pub struct LivePacket {
    pub path: u8,
    pub qwords: Vec<u128>,
}

static LIVE_ON: AtomicBool = AtomicBool::new(false);
/// Software render capture requested at each VBlank (soft mode, or comparison).
static SOFT_IMAGE: AtomicBool = AtomicBool::new(true);
/// `FFX_PLAY_IMG=0`: no image is consumed (no window, no PNG);
/// reading back the displayed surface (640x512, ~1.5 ms CPU per image) is then
/// useless — used to measure pure emulation. Inactive by default.
static IMG_SKIP: AtomicBool = AtomicBool::new(false);
static LIVE_Q: Mutex<Vec<LivePacket>> = Mutex::new(Vec::new());

/// See `IMG_SKIP`. To be called before the first VBlank.
pub fn set_img_skip(on: bool) {
    IMG_SKIP.store(on, Relaxed);
}

/// Enables (`on`) the copy of GIF packets and, if `soft`, the software capture
/// of the image at each VBlank. To be called before the first packet of the game.
pub fn set_live(on: bool, soft: bool) {
    SOFT_IMAGE.store(soft, Relaxed);
    LIVE_ON.store(on, Relaxed);
}

/// Hook on `Gs::feed`: copies the packet into the queue if live rendering is active.
///
/// `FFX_EE_STATS` perf14 partition: timed wrapper around `live_feed_body`
/// (counter `SITES_LIVEFEED_NS` of `ee_stats`) — copy + queue lock, without `Ctx`
/// hence no possible category tag here.
/// Called mostly by the GS worker thread (MTGS): the time read is that of the
/// calling thread, not necessarily the EE thread (see `ee_stats`).
/// Without the variable: a boolean test, no timing.
pub fn live_feed(path: u8, qwords: &[u128]) {
    if crate::ee_stats::active_value() {
        let depart = std::time::Instant::now();
        live_feed_body(path, qwords);
        crate::ee_stats::SITES_LIVEFEED_NS
            .fetch_add(depart.elapsed().as_nanos() as u64, Relaxed);
    } else {
        live_feed_body(path, qwords);
    }
}

/// Body of `live_feed` (see the timed wrapper above).
#[inline]
fn live_feed_body(path: u8, qwords: &[u128]) {
    if !LIVE_ON.load(Relaxed) {
        return;
    }
    if let Ok(mut q) = LIVE_Q.lock() {
        q.push(LivePacket { path, qwords: qwords.to_vec() });
    }
}


// ---------------------------------------------------------------------------
// State save (F5) in GS-LIGHT mode: the up-to-date VRAM is kept by the rendering
// front (ffx-rendu thread), not by the software GS. The main thread requests a
// synchronized export (EXPORT_REQUEST), the rendering thread publishes it after
// having processed ALL packets up to that point (readback of the GPU dirty targets).

/// GS state rebuilt by the rendering front (complete VRAM + registers).
#[derive(Clone, Default)]
pub struct StateGsFront {
    pub vm: Vec<u8>,
    pub regs: Vec<u64>,
    pub prim_type: u8,
    pub color: [u8; 4],
    pub st: (f32, f32),
    pub q: f32,
    pub uv: (f32, f32),
    /// Pending vertices: (x, y, z, [r, g, b, a, s, t, q, u, v]).
    pub green: Vec<(f64, f64, f64, [f32; 9])>,
    pub clut: Vec<u32>,
    pub cbp01: [u32; 2],
    /// Host->local transfer in progress: dbp, dbw, dpsm, dsax, dsay, rrw, rrh, done, armed, pending bytes.
    pub trx: (u32, u32, u8, usize, usize, usize, usize, usize, bool, Vec<u8>),
    /// Presented image (width, height, RGBA) for the F5 PNG.
    pub image: Option<(usize, usize, Vec<u8>)>,
    /// Info line (backend, GPU, driver) for the .info file.
    pub info: String,
}

/// The main thread requests an export at the next rendered image.
pub static EXPORT_REQUEST: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
static EXPORT_RES: std::sync::Mutex<Option<StateGsFront>> = std::sync::Mutex::new(None);
static EXPORT_CV: std::sync::Condvar = std::sync::Condvar::new();

/// Rendering thread: publishes the exported state.
pub fn publish_state_front(e: StateGsFront) {
    if let Ok(mut g) = EXPORT_RES.lock() {
        *g = Some(e);
        EXPORT_CV.notify_all();
    }
}

/// Main thread: waits for the exported state (bounded by `delay_value`).
pub fn wait_state_front(delay_value: Duration) -> Option<StateGsFront> {
    let end_value = Instant::now() + delay_value;
    let mut g = EXPORT_RES.lock().ok()?;
    loop {
        if let Some(e) = g.take() {
            return Some(e);
        }
        let rest = end_value.checked_duration_since(Instant::now())?;
        let (ng, _) = EXPORT_CV.wait_timeout(g, rest).ok()?;
        g = ng;
    }
}

/// Writes the PNG and the .info file next to the snapshot `path` (snap_play_<vbl>.bin).
fn write_annexes_f5(path: &str, vbl: u64, e: &StateGsFront) {
    let base = path.strip_suffix(".bin").unwrap_or(path);
    if let Some((w, h, rgba)) = &e.image {
        if *w > 0 && *h > 0 && rgba.len() >= w * h * 4 {
            let mut rgb = Vec::with_capacity(w * h * 3);
            for px in rgba[..w * h * 4].chunks_exact(4) {
                rgb.extend_from_slice(&px[..3]);
            }
            if let Err(err) = crate::gs::write_png(&format!("{base}.png"), *w, *h, &rgb) {
                eprintln!("PLAY-SAVE png : {err}");
            }
        }
    }
    let env = |k: &str| std::env::var(k).unwrap_or_else(|_| "-".into());
    let info = format!(
        "ffx-play {} (built {})\nvbl={}\nffx_native_full={}\nFFX_PLAY_RENDER={}\nffx_gs_light_weight={}\n{}\nimage={}\n",
        env!("CARGO_PKG_VERSION"),
        option_env!("FFX_BUILD_ID").unwrap_or("?"),
        vbl,
        env("FFX_NATIVE_FULL"),
        env("FFX_PLAY_RENDER"),
        env("FFX_GS_LIGHT"),
        e.info,
        e.image.as_ref().map(|(w, h, _)| format!("{w}x{h}")).unwrap_or_else(|| "-".into()),
    );
    let _ = std::fs::write(format!("{base}.info"), info);
}

/// Display registers read at VBlank: PMODE, DISPFB1, DISPLAY1, DISPFB2, DISPLAY2.
pub fn display_privs(c: &Ctx) -> BTreeMap<u32, u64> {
    [0x1200_0000u32, 0x1200_0070, 0x1200_0080, 0x1200_0090, 0x1200_00a0]
        .iter()
        .map(|&k| (k, c.gs_priv.get(&k).copied().unwrap_or(0)))
        .collect()
}

/// Geometry of the displayed image (width, height): same rule as `displayed_rgba`,
/// without the VRAM readback.
pub fn display_size(c: &Ctx) -> (usize, usize) {
    display_size_privs(&display_privs(c))
}

/// Variant of `display_size` for a `Gs` replayed out of context (`FFX_RERENDER`).
pub fn display_size_privs(privs: &BTreeMap<u32, u64>) -> (usize, usize) {
    let r = |k: u32| privs.get(&k).copied().unwrap_or(0);
    let (pmode, d1, d2) = (r(0x1200_0000), r(0x1200_0070), r(0x1200_0090));
    // Circuit 1 has priority if EN1 (same choice as Gs::refresh_fb).
    let (dispfb, at) = if pmode & 1 == 0 && pmode & 2 != 0 { (d2, 0x1200_00a0u32) } else { (d1, 0x1200_0080u32) };
    let fbw = bits(dispfb, 9, 6) as usize;
    let w = (fbw * 64).clamp(64, crate::gs::FB_W);
    // DISPLAY: height = (DH + 1) / vertical multiplier.
    let display = r(at);
    let magv = bits(display, 27, 2) as usize + 1;
    let dh = bits(display, 44, 11) as usize + 1;
    let mut h = (dh / magv).clamp(1, crate::gs::FB_H);
    if display == 0 || h < 16 {
        // DISPLAY register not yet programmed (start of boot): the whole surface.
        h = 448.min(crate::gs::FB_H);
    }
    (w, h)
}

/// Current GS state in GSFR format (header, VRAM, GS state, no packet). Serves as
/// the starting point of live rendering: `ps2_gs_front::Gsfr::parse` then
/// `LiveState::from_gsfr`. Valid after a save load (FFX_SNAPSHOT_LOAD) as well as
/// at a cold start (reset state).
pub fn gsfr_state(c: &Ctx) -> Vec<u8> {
    let mut w = crate::snapshot::W::new();
    c.gs.snap_write(&mut w);
    let vram = &c.gs.local.vm;
    let mut out = Vec::with_capacity(vram.len() + w.b.len() + 64);
    out.extend_from_slice(b"GSFR");
    out.extend_from_slice(&1u32.to_le_bytes()); // version
    out.extend_from_slice(&0u64.to_le_bytes()); // N (not applicable)
    out.extend_from_slice(&0u64.to_le_bytes()); // N-1 (not applicable)
    out.extend_from_slice(&0u32.to_le_bytes()); // flags
    out.extend_from_slice(&0u32.to_le_bytes()); // reserve
    out.extend_from_slice(&(vram.len() as u32).to_le_bytes());
    out.extend_from_slice(vram);
    out.extend_from_slice(&0u32.to_le_bytes()); // private registers: none
    out.extend_from_slice(&(w.b.len() as u64).to_le_bytes());
    out.extend_from_slice(&w.b);
    out
}

// libpad bits (same values as `button_bit` of padscript.rs), 1 = pressed.
pub const BTN_SELECT: u16 = 1 << 0;
pub const BTN_L3: u16 = 1 << 1;
pub const BTN_R3: u16 = 1 << 2;
pub const BTN_START: u16 = 1 << 3;
pub const BTN_TOP: u16 = 1 << 4;
pub const BTN_RIGHT: u16 = 1 << 5;
pub const BTN_BOTTOM: u16 = 1 << 6;
pub const BTN_LEFT: u16 = 1 << 7;
pub const BTN_L2: u16 = 1 << 8;
pub const BTN_R2: u16 = 1 << 9;
pub const BTN_L1: u16 = 1 << 10;
pub const BTN_R1: u16 = 1 << 11;
pub const BTN_TRIANGLE: u16 = 1 << 12;
pub const BTN_ROUND: u16 = 1 << 13;
pub const BTN_CROSS: u16 = 1 << 14;
pub const BTN_SQUARE: u16 = 1 << 15;

/// Game frame counter (RDRAM word read by the game's VBlank handler).
pub const FRAME_COUNTER: u32 = 0x0078_b110;

/// Rate measurement window (vbl/s, FPS): 1 second.
const WINDOW_S: f64 = 1.0;

/// Statistics shown by the overlay panel.
#[derive(Clone, Default)]
pub struct Stats {
    /// Current VBlank number.
    pub vbl: u64,
    /// RAM word 0x78B110 (game frame counter).
    pub frame_78b110: u32,
    /// GS primitives of the elapsed frame and total since the start of the run.
    pub prims_frame: u64,
    pub prims_total: u64,
    /// Host FPS (VBlank / measured second) and the game's vbl/s.
    pub fps_host: f64,
    pub vbl_per_s: f64,
    /// Percentage of the real speed (FFX_VBL_HZ vbl/s = 100 %, 50 by default).
    pub speed_pct: f64,
    /// Images presented since the start and rate (FFX_FPS: presentation rate,
    /// independent of the number of VBlanks).
    pub images_total: u64,
    pub images_per_s: f64,
    /// Intermediate images presented since the start (excluding real images).
    pub interpolated: u64,
    /// Split of host time per frame (ms): game = everything that is neither the
    /// VBlank handler nor the frontend; vbl = VBlank handler; front = capture +
    /// presentation + panel.
    pub game_ms: f64,
    pub vbl_ms: f64,
    pub front_ms: f64,
    /// Last event of the game's text log (FFX_GAMELOG).
    pub gamelog: String,
    /// Texels non decodes (diagnostic GS).
    pub texels_missing: u64,
    /// Native direct GPU rendering coverage: published batches and triangles sent.
    pub native_batches: u64,
    pub native_triangles: u64,
}

/// A displayed image + the statistics of the frame.
pub struct Frame<'a> {
    pub w: usize,
    pub h: usize,
    /// RGBA8888 of the software rendering, `w * h * 4` bytes (line 0 = top). Empty if the
    /// software capture is not requested (live rendering without CHECK).
    pub rgba: &'a [u8],
    pub stats: Stats,
    /// GIF packets received since the previous VBlank, in order (live rendering).
    /// Owned: the frontend may MOVE them to a rendering thread without copy
    /// (`FFX_RENDER_THREAD`), or read them in place otherwise.
    pub gif: Vec<LivePacket>,
    /// True when this image is a **re-presentation of the target already displayed**:
    /// it carries neither CPU image nor GIF packet. This is the case of the
    /// intermediate image of `FFX_FPS60=1` in live GPU rendering (no CPU image
    /// available). The application must then only re-present its target (swap),
    /// without redoing a render pass: the content is identical to the previous image,
    /// and redoing the pass would only cost CPU time. Always `false` without `FFX_FPS60`.
    pub repeat: bool,
    /// Display registers at VBlank (key = private address, see `display_privs`).
    pub privs: BTreeMap<u32, u64>,
}

/// Actions returned by the application at each VBlank.
#[derive(Clone, Copy)]
pub struct Actions {
    /// Button mask to write into the padArea (`BTN_*` bits).
    pub pad: u16,
    /// Analog sticks (right x, right y, left x, left y; 0x80 = centre).
    /// `Some`: analog pad (DualShock 2 mode, 0x73); `None`: digital.
    pub sticks: Option<[u8; 4]>,
    /// Visible statistics panel (F1 key).
    pub show_stats: bool,
    /// State save request (F5 key): `snap_play_<vbl>.bin`.
    pub save_state: bool,
    /// Quit: the instruction budget is set to zero, `dispatch::call` returns
    /// control cleanly.
    pub quit: bool,
}

impl Default for Actions {
    fn default() -> Self {
        Actions { pad: 0, sticks: None, show_stats: true, save_state: false, quit: false }
    }
}

/// Presentation callback. `Send` is mandatory: it is called from the game's host
/// thread that holds the baton at the moment of the VBlank, whichever it is
/// (`FFX_SCHED_FIX=3`), and never on a single privileged thread.
pub type Sink = Box<dyn FnMut(Frame<'_>, &mut Actions) + Send>;

struct State {
    rgba: Vec<u8>,
    w: usize,
    h: usize,
    stats: Stats,
    /// Pad mask to write at the next VBlank.
    pad: u16,
    sticks: Option<[u8; 4]>,
    show_stats: bool,
    quit: bool,
    /// Requested save: path to write at the next VBlank.
    save: Option<String>,
    prims_last: u64,
    gamelog: String,
    /// RGBA image presented at the previous VBlank (FFX_FPS60: source of the
    /// intermediate image) and its size.
    prec: Vec<u8>,
    prec_w: usize,
    prec_h: usize,
    /// Buffer of the intermediate image (reused, never reallocated).
    inter: Vec<u8>,
    /// Images presented since the start, and value at the start of the window.
    images: u64,
    win_images: u64,
    /// Intermediate images presented, and value at the start of the window.
    interpolated: u64,
    interpolated_win: u64,
    /// Image scheduler for `FFX_FPS=<n>` (fractional accumulator).
    plan_presentation: Option<crate::presentation::Scheduler>,
    /// Start of the current VBlank handler (set by `vbl_begin`).
    vbl_t0: Option<Instant>,
    /// Instant of the previous call of `on_vblank` (period bounds).
    prec_t: Option<Instant>,
    /// Start of the rate measurement window.
    win_t: Instant,
    win_vbl: u64,
    /// Cumulated totals for the SPEED line (first window ignored: the snapshot
    /// makes vblank_frames jump from 0 to about 1250). Cumulative average = same
    /// value as the average of the PLAY lines, without last-window noise.
    cumul_vbl: u64,
    cumul_images: u64,
    cumul_dt: f64,
    first_window: bool,
    /// Last write to stdout (FFX_PLAY_STATS_STDOUT).
    stdout_t: Instant,
}

fn state_value() -> MutexGuard<'static, State> {
    static E: OnceLock<Mutex<State>> = OnceLock::new();
    E.get_or_init(|| {
        let now = Instant::now();
        Mutex::new(State {
            rgba: Vec::new(),
            w: 0,
            h: 0,
            stats: Stats::default(),
            pad: 0,
            sticks: None,
            show_stats: true,
            quit: false,
            save: None,
            prims_last: 0,
            gamelog: String::new(),
            prec: Vec::new(),
            prec_w: 0,
            prec_h: 0,
            inter: Vec::new(),
            images: 0,
            win_images: 0,
            interpolated: 0,
            interpolated_win: 0,
            plan_presentation: match crate::presentation::mode() {
                crate::presentation::Mode::Fixed(images_per_s_value) => {
                    Some(crate::presentation::Scheduler::new_value(images_per_s_value, crate::vbl_hz()))
                }
                _ => None,
            },
            vbl_t0: None,
            prec_t: None,
            win_t: now,
            win_vbl: 0,
            cumul_vbl: 0,
            cumul_images: 0,
            cumul_dt: 0.0,
            first_window: true,
            stdout_t: now,
        })
    })
    .lock()
    .unwrap_or_else(|e| e.into_inner())
}

/// Callback slot: global, NOT a `thread_local`.
///
/// With `FFX_SCHED_FIX=3` each game thread runs on its own host thread
/// (`kthread.rs`) and the VBlank can be declared on any one of them
/// (`Ctx::kt_idle_frame`). A `thread_local` installed by `main` would only be
/// visible from the calling thread: on all the others the slot would be empty and
/// the image (like the pad) would be lost. The callback therefore lives in a
/// `static Mutex`, and must be `Send`: `set_sink` imposes it up to the type. The
/// host threads of mode 3 pass a baton (only one runs at a time) and this mutex
/// serializes the call anyway, so the `unsafe impl Send` wrapper of `ffx-play` is safe.
fn sink_slot() -> &'static Mutex<Option<Sink>> {
    static S: OnceLock<Mutex<Option<Sink>>> = OnceLock::new();
    S.get_or_init(|| Mutex::new(None))
}

/// Installs the VBlank callback (SDL2 window, etc.). Only one callback: a second
/// call replaces the first. `F: Send` is mandatory: the callback may be called
/// from any host thread of the game.
pub fn set_sink<F>(f: F)
where
    F: FnMut(Frame<'_>, &mut Actions) + Send + 'static,
{
    *sink_slot().lock().unwrap_or_else(|e| e.into_inner()) = Some(Box::new(f));
}

/// Removes the callback (end of run: frees the window before `SDL_Quit`).
pub fn clear_sink() {
    *sink_slot().lock().unwrap_or_else(|e| e.into_inner()) = None;
}

/// True if a callback is installed.
fn has_sink() -> bool {
    sink_slot().lock().map(|g| g.is_some()).unwrap_or(false)
}

/// True if `FFX_PLAY_STATS_STDOUT=1`: the stats are written to stdout
/// (one line per second).
pub fn stats_stdout() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| std::env::var("FFX_PLAY_STATS_STDOUT").map(|v| v == "1").unwrap_or(false))
}

/// Records the last event of the game's log (FFX_GAMELOG).
pub fn note_gamelog(s: &str) {
    state_value().gamelog = s.to_string();
}

/// Marks the start of the VBlank handler (called by `Ctx::fire_vblank`).
pub fn vbl_begin() {
    state_value().vbl_t0 = Some(Instant::now());
}

fn bits(v: u64, pos: u32, n: u32) -> u64 {
    (v >> pos) & ((1u64 << n) - 1)
}

/// RGBA of the displayed image: (width, height, pixels).
///
/// Same path as the `FFX_EXP_DISPFB` captures: PMODE/DISPFB copied into
/// `Gs::exp_disp`, `Gs::refresh_fb` rereads the display bank into `gs.fb`
/// (RGB 640x512, exactly what `write_ppm` writes), then cropped to the height of
/// the displayed area (DISPLAY) and converted to RGBA.
pub fn displayed_rgba(c: &mut Ctx) -> (usize, usize, Vec<u8>) {
    let privs = display_privs(c);
    rgba_from_gs(&mut c.gs, &privs)
}

/// RGBA of an already replayed `Gs` (`FFX_RERENDER`): same framebuffer read as
/// `displayed_rgba`, without touching the game's context.
pub fn rgba_from_gs(gs: &mut crate::gs::Gs, privs: &BTreeMap<u32, u64>) -> (usize, usize, Vec<u8>) {
    let r = |k: u32| privs.get(&k).copied().unwrap_or(0);
    gs.exp_disp = Some((r(0x1200_0000), r(0x1200_0070), r(0x1200_0090)));
    gs.refresh_fb();
    let (w, h) = display_size_privs(privs);
    let mut rgba = Vec::with_capacity(w * h * 4);
    for y in 0..h {
        let row = &gs.fb[(y * crate::gs::FB_W) * 3..(y * crate::gs::FB_W + w) * 3];
        for px in row.chunks_exact(3) {
            rgba.extend_from_slice(&[px[0], px[1], px[2], 255]);
        }
    }
    (w, h, rgba)
}

impl Ctx {
    /// Feeds the `padman` module (DualShock 2 terminal) with the current button state
    /// (1 = pressed, already merged with `FFX_PAD_SCRIPT`) and sticks, then writes the
    /// 32-byte `padButtonStatus` into both blocks of the padArea. It is the game-side
    /// `libpad` that copies to its internal buffer; no stick -> cross conversion is
    /// performed here.
    pub fn pad_write_frame(&mut self, pressed: u16, sticks: Option<[u8; 4]>) {
        // FFX_PAD_TEST_ANALOG=1: simulates a connected analog pad.
        let sticks = sticks.or_else(|| std::env::var_os("FFX_PAD_TEST_ANALOG").map(|_| [0x80u8; 4]));
        // FFX_PAD_TEST_STICK=lx,ly (0..255): left stick forced off centre.
        let sticks = sticks.or_else(|| {
            let v = std::env::var("FFX_PAD_TEST_STICK").ok()?;
            let (x, y) = v.split_once(',')?;
            Some([0x80, 0x80, x.trim().parse().ok()?, y.trim().parse().ok()?])
        });
        // `padman` stores the buttons in libpad format (ACTIVE AT 0), whereas
        // `pressed` is a mask 1 = pressed (SDL + padscript).
        crate::padman::frame(self, !pressed, sticks);
    }
}

fn stats_line(s: &Stats) -> String {
    format!(
        "PLAY vbl={} fps={:.2} vbl/s={:.2} images/s={:.2} images={} speed={:.1}% frame78b110={} prims/f={} prims={} game={:.2}ms vbl={:.2}ms front={:.2}ms missing_texels={} native_batches={} native_tris={} thread={:?} gamelog={:?}",
        s.vbl,
        s.fps_host,
        s.vbl_per_s,
        s.images_per_s,
        s.images_total,
        s.speed_pct,
        s.frame_78b110,
        s.prims_frame,
        s.prims_total,
        s.game_ms,
        s.vbl_ms,
        s.front_ms,
        s.texels_missing,
        s.native_batches,
        s.native_triangles,
        std::thread::current().id(),
        s.gamelog
    )
}

/// Source of the pixels of a presented image: real captured image, intermediate
/// buffer (fade or re-render), or nothing (GPU re-presentation).
enum SourceImage<'a> {
    Current,
    Buffer(&'a [u8]),
    EmptyValue,
}

/// Presents ONE image to the application callback (real or intermediate image).
///
/// Role: factor out the call to the `Sink` so that the same VBlank can present
/// several images (`FFX_FPS`) without touching the game logic.
/// Inputs: dimensions, pixel source, GIF packets (empty for an intermediate image),
/// `repeat` (re-presentation of the target in direct GPU rendering), display
/// registers; the state provides the counter and the statistics.
/// Outputs: one presented image and the actions possibly modified.
/// Origin: `frontend::on_vblank` (callback installed by `ffx-play`).
fn present_image(
    state_value: &mut State,
    actions: &mut Actions,
    w: usize,
    h: usize,
    source: SourceImage<'_>,
    gif: Vec<LivePacket>,
    repeat: bool,
    privs: &BTreeMap<u32, u64>,
) {
    state_value.images += 1;
    let mut stats_image = state_value.stats.clone();
    stats_image.images_total = state_value.images;
    let pixels: &[u8] = match source {
        SourceImage::Current => &state_value.rgba,
        SourceImage::Buffer(buffer_value) => buffer_value,
        SourceImage::EmptyValue => &[],
    };
    let frame = Frame {
        w,
        h,
        rgba: pixels,
        stats: stats_image,
        gif,
        repeat,
        privs: privs.clone(),
    };
    if let Ok(mut slot) = sink_slot().lock() {
        if let Some(f) = slot.as_mut() {
            f(frame, actions);
        }
    }
}


/// F5 (state save), called by `Ctx::fire_vblank` at the START of the VBlank
/// (after the counter increment, before the handler), at the same point as
/// `FFX_SNAPSHOT_SAVE`. In GS-LIGHT with live rendering, the GIF packets produced
/// since the previous VBlank are first handed to the rendering (partial image not
/// captured), which then exports the complete GS state.
pub fn f5_start_vbl(c: &mut Ctx) {
    static WAIT: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
    let path = state_value().save.take();
    let Some(path) = path else { return };
    let vbl = c.vblank_frames;
    // Native function in progress: we wait for the next VBlank (at most 2 s), otherwise the state would not resume.
    if c.native_calls != 0 {
        if WAIT.fetch_add(1, Relaxed) < 100 { state_value().save = Some(path); return; }
        eprintln!("PLAY-SAVE warning: state taken inside a native function (pc=0x{:08x}), resume may fail", c.pc);
    }
    WAIT.store(0, Relaxed);
    // perf3: light+capture has the same partial CPU VRAM -> same front export.
    // The native engine reads the RAM and the ISO: the state is written directly, with no VRAM to export.
    if !crate::active_engine() && (crate::gs::active_light_weight() || crate::gs::light_weight_capture_active()) && LIVE_ON.load(Relaxed) && has_sink() {
        c.gs_sync();
        if let Ok(mut g) = EXPORT_RES.lock() {
            *g = None;
        }
        EXPORT_REQUEST.store(true, Relaxed);
        let gif: Vec<LivePacket> = LIVE_Q.lock().map(|mut q| std::mem::take(&mut *q)).unwrap_or_default();
        let privs = display_privs(c);
        let (w, h) = display_size(c);
        {
            let e = state_value();
            let mut stats = e.stats.clone();
            drop(e);
            // Odd image number outside the captures: this partial image must
            // not overwrite any periodic PPM/PNG.
            stats.vbl = u64::MAX - 2;
            let frame = Frame { w, h, rgba: &[], stats, gif, repeat: false, privs };
            let mut actions = Actions::default();
            if let Ok(mut slot) = sink_slot().lock() {
                if let Some(f) = slot.as_mut() {
                    f(frame, &mut actions);
                }
            }
        }
        c.lle_join_up();
        finish_saves(); // an earlier save may still be writing this file
        match wait_state_front(Duration::from_secs(60)) {
            Some(gs_state) => match c.snapshot_save_front(&path, &gs_state) {
                Ok(()) => {
                    write_annexes_f5(&path, vbl, &gs_state);
                    eprintln!("PLAY-SAVE vbl={vbl} -> {path} (+ .png/.info; VRAM exported by the renderer)");
                }
                Err(err) => eprintln!("PLAY-SAVE error vbl={vbl} ({path}): {err}"),
            },
            None => {
                EXPORT_REQUEST.store(false, Relaxed);
                eprintln!("PLAY-SAVE error vbl={vbl} ({path}): the renderer did not export the VRAM");
            }
        }
    } else {
        c.lle_join_up();
        // Only the picture is taken here: the file is written by another thread.
        match c.snapshot_bytes() {
            Ok(bytes) => {
                let line = c.snapshot_line(&path, bytes.len());
                send_save(SaveJob { path, vbl, bytes, line });
            }
            Err(err) => {
                eprintln!("PLAY-SAVE error vbl={vbl} ({path}): {err}");
                *ISSUE_STATE.lock().unwrap_or_else(|e| e.into_inner()) = Some((path, false));
            }
        }
    }
}

const SAVE_THREAD: &str = "save-state";
/// Saves sent to the writer and not yet on disk.
static SAVES_PENDING: (Mutex<usize>, Condvar) = (Mutex::new(0), Condvar::new());

struct SaveJob {
    path: String,
    vbl: u64,
    bytes: Vec<u8>,
    line: String,
}

fn write_save(job: SaveJob) {
    let SaveJob { path, vbl, bytes, line } = job;
    let issue = crate::snapshot::write_snapshot(&path, &bytes);
    match &issue {
        Ok(()) => eprintln!("{line}\nPLAY-SAVE vbl={vbl} -> {path}"),
        Err(err) => eprintln!("PLAY-SAVE error vbl={vbl} ({path}): {err}"),
    }
    *ISSUE_STATE.lock().unwrap_or_else(|e| e.into_inner()) = Some((path, issue.is_ok()));
}

fn save_done() {
    *SAVES_PENDING.0.lock().unwrap_or_else(|e| e.into_inner()) -= 1;
    SAVES_PENDING.1.notify_all();
}

/// Hands a state to the writer thread (waits if one is already queued); writes it here if there is no thread.
fn send_save(job: SaveJob) {
    static WRITER: OnceLock<Option<SyncSender<SaveJob>>> = OnceLock::new();
    let writer = WRITER.get_or_init(|| {
        let (tx, rx) = sync_channel::<SaveJob>(1);
        let started = std::thread::Builder::new().name(SAVE_THREAD.into()).spawn(move || {
            for job in rx {
                write_save(job);
                save_done();
            }
        });
        match started {
            Ok(_) => Some(tx),
            Err(e) => {
                eprintln!("PLAY-SAVE: no writer thread: {e}");
                None
            }
        }
    });
    let Some(writer) = writer else { return write_save(job) };
    *SAVES_PENDING.0.lock().unwrap_or_else(|e| e.into_inner()) += 1;
    if let Err(refused) = writer.send(job) {
        write_save(refused.0);
        save_done();
    }
}

/// Waits until every save sent is on disk (30 s at most). To call before reading, replacing or removing a state
/// file, and before the program ends.
pub fn finish_saves() {
    if std::thread::current().name() == Some(SAVE_THREAD) {
        return;
    }
    let pending = SAVES_PENDING.0.lock().unwrap_or_else(|e| e.into_inner());
    let (pending, _) = SAVES_PENDING
        .1
        .wait_timeout_while(pending, Duration::from_secs(30), |n| *n > 0)
        .unwrap_or_else(|e| e.into_inner());
    if *pending > 0 {
        eprintln!("PLAY-SAVE warning: a save is still being written after 30 s");
    }
}

/// Called at the end of each VBlank by the runtime.
pub fn on_vblank(c: &mut Ctx) {
    let each = *EACH_VBLANK.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(f) = each { f(c); }
    let now = Instant::now();
    let mut e = state_value();
    e.stats.vbl = c.vblank_frames;
    e.stats.frame_78b110 = c.rw(FRAME_COUNTER);
    e.stats.prims_total = c.gs.stat_prims;
    e.stats.prims_frame = c.gs.stat_prims.saturating_sub(e.prims_last);
    e.prims_last = c.gs.stat_prims;
    e.stats.texels_missing = c.gs.stat_texels_missing;
    e.stats.gamelog = e.gamelog.clone();

    // Rates: vbl/s and FPS measured over a 1 s window.
    let dt_win = now.duration_since(e.win_t).as_secs_f64();
    if dt_win >= WINDOW_S {
        let dvbl = c.vblank_frames.saturating_sub(e.win_vbl);
        let dvimages = e.images.saturating_sub(e.win_images);
        e.stats.vbl_per_s = dvbl as f64 / dt_win;
        e.stats.fps_host = e.stats.vbl_per_s;
        e.stats.speed_pct = 100.0 * e.stats.vbl_per_s / crate::vbl_hz();
        e.stats.images_per_s = dvimages as f64 / dt_win;
        e.stats.images_total = e.images;
        e.stats.interpolated = e.interpolated;
        let interpolated_window = e.interpolated.saturating_sub(e.interpolated_win);
        // The 1st window contains the snapshot jump (vbl=0 -> ~1250): we do not
        // accumulate it, exactly as the integration script ignores it.
        if e.first_window {
            e.first_window = false;
        } else {
            e.cumul_vbl += dvbl;
            e.cumul_images += dvimages;
            e.cumul_dt += dt_win;
        }
        e.win_t = now;
        e.win_vbl = c.vblank_frames;
        e.win_images = e.images;
        e.interpolated_win = e.interpolated;
        // Counter requested by the mission: with `FFX_PACE_STATS=1`, one line
        // per second gives the cumulated AVERAGE rate (consistent with the average of the
        // PLAY lines, unlike the last point window) and the number of images interpolated in the window.
        if crate::frame_pacing::stats_active() && e.cumul_dt > 0.0 {
            eprintln!(
                "SPEED vbl_per_s={:.2} images_per_s={:.2} interpolated={}",
                e.cumul_vbl as f64 / e.cumul_dt,
                e.cumul_images as f64 / e.cumul_dt,
                interpolated_window,
            );
        }
    }

    // Split of times (see `slice_period`). The period runs from the previous call
    // to this one: it contains the frontend of the previous call
    // (`stats.front_ms` is not replaced yet here) and the VBlank handler of
    // this call (`vbl_begin` is called before). The rest is the game.
    let vbl_ms = e.vbl_t0.map(|t| now.duration_since(t).as_secs_f64() * 1e3).unwrap_or(0.0);
    e.stats.vbl_ms = vbl_ms;
    if let Some((_, game)) = slice_period(e.prec_t, now, vbl_ms, e.stats.front_ms) {
        e.stats.game_ms = game;
    }
    e.prec_t = Some(now);

    // Pad: the mask rendered at the previous VBlank is written now, so read by the
    // game at the next frame (same latency as a real pad).
    let pad = e.pad | c.pad_script_mask();
    // Sticks: merge the real pad (`e.sticks`, `[rx, ry, lx, ly]`,
    // 0x80=center) with the SCRIPTED sticks (`FFX_PAD_SCRIPT`, `LSTICK=x,y` /
    // `RSTICK=x,y`, see padscript::ScriptedSticks::appliquer). Without this
    // merge, the write of the padArea by `padman::frame` would erase the
    // script. `padman::frame` redoes the same merge (idempotent).
    let sticks = c.pad_script_sticks().apply(e.sticks);
    c.pad_write_frame(pad, sticks);

    // State save (F5): done at the START of the next VBlank (`f5_start_vbl`,
    // same point as FFX_SNAPSHOT_SAVE, the only valid resume point: a state
    // written here, after the VBlank handler, did not resume).
    let mut actions = Actions { pad: e.pad, sticks: e.sticks, show_stats: e.show_stats, save_state: false, quit: e.quit };

    // Live rendering: GIF packets received since the previous VBlank and display
    // registers. The software capture is only made if it is requested.
    let live = LIVE_ON.load(Relaxed);
    let soft = (!live || SOFT_IMAGE.load(Relaxed)) && !IMG_SKIP.load(Relaxed);
    let gif: Vec<LivePacket> = if live { LIVE_Q.lock().map(|mut q| std::mem::take(&mut *q)).unwrap_or_default() } else { Vec::new() };
    let privs = display_privs(c);

    // Capture + callback call, without holding the state lock while
    // the application presents the image.
    {
        if has_sink() {
            let (w, h, rgba) = if soft {
                displayed_rgba(c)
            } else {
                let (w, h) = display_size(c);
                (w, h, Vec::new())
            };
            e.w = w;
            e.h = h;
            e.rgba = rgba;
            // Presentation: FFX_FPS sets the NUMBER OF IMAGES per second, never
            // the rhythm of the logic (which stays at 50 VBlanks/s in a window).
            //   - Inherited: a single real image (default path);
            //   - Fps60: inherited, one intermediate image at t = 0.5;
            //   - Fixe(n): fractional accumulator, t = i / total;
            //   - Illimite: images decided ONE BY ONE, just before their
            //     presentation: the real cost of each image is thus seen by
            //     the clock (pass L fix: 2.3 vbl/s at 557 images/s).
            let mode = crate::presentation::mode();
            let decision = match mode {
                crate::presentation::Mode::Inherit => crate::presentation::PlanVBlank {
                    intermediate: Vec::new(),
                    image_real: true,
                },
                crate::presentation::Mode::Fps60 => crate::presentation::PlanVBlank {
                    intermediate: vec![0.5],
                    image_real: true,
                },
                crate::presentation::Mode::Fixed(_) => match e.plan_presentation.as_mut() {
                    Some(plan) => plan.schedule_value(),
                    None => crate::presentation::PlanVBlank {
                        intermediate: Vec::new(),
                        image_real: true,
                    },
                },
                crate::presentation::Mode::Unlimited => crate::presentation::PlanVBlank {
                    intermediate: Vec::new(),
                    image_real: true,
                },
            };
            let image_real = decision.image_real;
            let factors: Box<dyn Iterator<Item = f32> + '_> = if mode == crate::presentation::Mode::Unlimited {
                let period = Duration::from_secs_f64(1.0 / crate::vbl_hz());
                // Real deadline of the single clock; without pacing (test mode)
                // we start from now. The iterator stops as soon as time
                // runs out: the game keeps its 50 VBlanks/s.
                let end_value = crate::frame_pacing::next_deadline()
                    .unwrap_or_else(|| Instant::now() + period);
                Box::new(crate::presentation::ImagesUnlimited::new_value(period, end_value))
            } else {
                Box::new(decision.intermediate.into_iter())
            };
            let cpu = !e.rgba.is_empty() && e.prec.len() == e.rgba.len() && e.prec_w == w && e.prec_h == h;
            let already_show = e.images > 0;
            let vbl = c.vblank_frames;
            let mut inter_buffer = std::mem::take(&mut e.inter);
            let mut interpolated_ce_vbl = 0usize;
            for t in factors {
                // FFX_RERENDER=1: real intermediate rendering with the interpolated view
                // matrix (VU1 qwords 0x1e..0x21) at factor t. Without a replayed
                // image (startup), we fall back to the fade/`hold`.
                let replay = if soft && crate::rerender::active_value() {
                    crate::rerender::rendering_intermediate(c, vbl, t);
                    crate::rerender::take_image(w, h)
                } else {
                    None
                };
                if let Some(img) = replay {
                    present_image(&mut e, &mut actions, w, h, SourceImage::Buffer(&img), Vec::new(), false, &privs);
                } else if cpu && !*crate::envflag::FPS60_MODE {
                    // Generalized fade: (1 - t) * previous image + t * current image.
                    crate::blend_rgba_weight(&mut inter_buffer, &e.prec, &e.rgba, t);
                    present_image(&mut e, &mut actions, w, h, SourceImage::Buffer(&inter_buffer), Vec::new(), false, &privs);
                } else if cpu {
                    present_image(&mut e, &mut actions, w, h, SourceImage::Current, Vec::new(), false, &privs);
                } else {
                    // Live GPU rendering: re-present the target (swap), without
                    // replaying the GIF packets nor redoing a render pass.
                    present_image(&mut e, &mut actions, w, h, SourceImage::EmptyValue, Vec::new(), already_show, &privs);
                }
                e.interpolated += 1;
                interpolated_ce_vbl += 1;
            }
            e.inter = inter_buffer;
            if image_real {
                present_image(&mut e, &mut actions, w, h, SourceImage::Current, gif, false, &privs);
            }
            // New starting image: the real image presented becomes the
            // t = 0 of the next interpolation.
            if interpolated_ce_vbl > 0 && !e.rgba.is_empty() {
                let cur = std::mem::take(&mut e.rgba);
                e.prec.clear();
                e.prec.extend_from_slice(&cur);
                e.prec_w = w;
                e.prec_h = h;
                e.rgba = cur;
            }
        }
    }
    let front_ms = now.elapsed().as_secs_f64() * 1e3;
    e.stats.front_ms = front_ms;

    // Actions carried over to the next VBlank.
    e.pad = actions.pad;
    e.sticks = actions.sticks;
    e.show_stats = actions.show_stats;
    if actions.save_state && e.save.is_none() {
        e.save = Some(if AUTOSAVE_REQUEST.swap(false, std::sync::atomic::Ordering::Relaxed) {
            // automatic save: two files alternating (no growth of the disk)
            let n = AUTOSAVE_NUMBER.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            format!("snap_auto_{}.bin", n % 2)
        } else {
            let chosen = PATH_STATE.lock().unwrap_or_else(|e| e.into_inner()).take();
            chosen.unwrap_or_else(|| format!("snap_play_{}.bin", c.vblank_frames))
        });
    }
    if actions.quit {
        e.quit = true;
        c.steps_left = 0;
    }

    if stats_stdout() && now.duration_since(e.stdout_t).as_secs_f64() >= 1.0 {
        e.stdout_t = now;
        println!("{}", stats_line(&e.stats));
    }
}

/// Current statistics (copy): useful to the application before the first VBlank.
pub fn stats() -> Stats {
    state_value().stats.clone()
}

/// Split of a period (pure function). Returns `(periode_ms, game_ms)`, or
/// `None` at the first call. The period runs from `prec` (previous call of
/// `on_vblank`) to `now`: it contains the frontend of the previous call
/// (`front_prec_ms`) and the VBlank handler of the current call (`vbl_ms`). The game
/// is the rest, bounded at 0, hence never greater than the period.
fn slice_period(
    prec: Option<Instant>,
    now: Instant,
    vbl_ms: f64,
    front_prec_ms: f64,
) -> Option<(f64, f64)> {
    let t = prec?;
    let period = now.duration_since(t).as_secs_f64() * 1e3;
    Some((period, (period - vbl_ms - front_prec_ms).max(0.0)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    #[test]
    fn saves_written_in_order() {
        let folder = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(format!("test_save_state_{}", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        let file = |n: &str| folder.join(n).to_string_lossy().into_owned();
        for (name, fill) in [("a.bin", 1u8), ("b.bin", 2u8)] {
            send_save(SaveJob { path: file(name), vbl: 0, bytes: vec![fill; 1 << 20], line: String::new() });
        }
        finish_saves();
        assert_eq!(std::fs::read(file("a.bin")).unwrap(), vec![1u8; 1 << 20]);
        assert_eq!(std::fs::read(file("b.bin")).unwrap(), vec![2u8; 1 << 20]);
        std::fs::remove_dir_all(&folder).unwrap();
    }

    /// `FFX_FPS60`: the intermediate image is the byte-by-byte average of the
    /// two images, and the buffer is reused (no accumulation).
    #[test]
    fn image_intermediate_is_average() {
        let mut d = Vec::new();
        crate::blend_rgba(&mut d, &[0, 10, 200, 255], &[10, 20, 100, 255]);
        assert_eq!(d, vec![5, 15, 150, 255]);
        // Second call: the buffer is replaced, not completed.
        crate::blend_rgba(&mut d, &[4, 4], &[6, 6]);
        assert_eq!(d, vec![5, 5]);
    }

    /// `FFX_FPS60_MODE`: only `hold` changes mode; absent/`blend`/empty = blend
    /// (default), so the default path is unchanged when the variable is absent.
    #[test]
    fn mode_intermediate_per_default_is_blend() {
        assert!(crate::fps60_mode_hold(Some("hold")));
        assert!(crate::fps60_mode_hold(Some(" HOLD ")));
        assert!(!crate::fps60_mode_hold(Some("blend")));
        assert!(!crate::fps60_mode_hold(Some("")));
        assert!(!crate::fps60_mode_hold(None));
    }

    #[test]
    fn game_next_calls_100ms() {
        // Calls spaced 100 ms apart; each frontend lasts 10 ms, each VBlank handler
        // 5 ms: the game part of each period is 100 - 5 - 10 = 85 ms.
        let t0 = Instant::now();
        let mut prec = None;
        let mut n = 0;
        for k in 0..10u64 {
            let now = t0 + Duration::from_millis(100 * k);
            match slice_period(prec, now, 5.0, 10.0) {
                None => assert_eq!(k, 0, "only the first call has no period"),
                Some((period, game)) => {
                    assert!((period - 100.0).abs() < 1e-6, "period = {period}");
                    assert!((game - 85.0).abs() < 1e-6, "game = {game}");
                    assert!(game <= period);
                    n += 1;
                }
            }
            prec = Some(now);
        }
        assert_eq!(n, 9);
    }

    #[test]
    fn game_clamp_a_zero_and_without_overrun() {
        let t0 = Instant::now();
        let now = t0 + Duration::from_millis(10);
        // Handler + frontend longer than the period: game = 0, not negative.
        let (period, game) = slice_period(Some(t0), now, 8.0, 7.0).unwrap();
        assert!((period - 10.0).abs() < 1e-6);
        assert_eq!(game, 0.0);
    }

}

/// Set to true as soon as an impossible VU1 launch (outside the 16 KiB of micro-memory) is seen:
/// the game's display stream is corrupted; the automatic saves then stop,
/// to keep the last two from before the corruption.
pub static VU1_CORRUPT: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
/// The next requested save is automatic (name `snap_auto_N.bin`).
pub static AUTOSAVE_REQUEST: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
/// File of the next quick save requested by the menu; empty: `snap_play_<vbl>.bin`.
/// Called at every vertical blank, with the whole machine.
pub static EACH_VBLANK: Mutex<Option<fn(&mut Ctx)>> = Mutex::new(None);
pub static PATH_STATE: Mutex<Option<String>> = Mutex::new(None);
/// Outcome of the last state save (file, success), to show to the player.
pub static ISSUE_STATE: Mutex<Option<(String, bool)>> = Mutex::new(None);
static AUTOSAVE_NUMBER: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
