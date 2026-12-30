//! Minimal runtime for the recompiled PS2 code (Emotion Engine).
//!
//! The runtime provides the architectural state (`Ctx`) and the operations that
//! do not deserve to be inlined in the generated code: memory access, FPU,
//! MMI, VU0 macro, COP0 and syscalls. The generated code stays readable: each
//! MIPS instruction becomes a method call or a direct arithmetic operation
//! on the registers.

pub mod abi_ops;
mod forward;
pub use game_abi::{hilo32, ps2_fadd, ps2_fdiv, ps2_fmul, ps2_frsqrt, ps2_fsqrt, ps2_fsub, ps2_from_double, ps2_to_double, OptAddr, PS2_FLOAT_MAX};
#[cfg(test)]
use game_abi::fspecial;
pub mod gs;
pub mod guard;
pub mod anglefix;
pub mod angletrace;
pub mod f21trace;
pub mod dmac;
pub mod mtgs;
pub mod mtvu;
pub mod gs_mem;
pub mod gs_trx_block;
pub mod gs_tables;
pub mod gs_record;
pub mod snapshot;
pub mod kthread;
pub mod vif;
pub mod mmi;
pub mod vu;
pub mod vu1;
pub mod vu1p;
pub mod dmaj;
mod fxhash;
mod iomap;
/// `FFX_OEE=0`: disables the switchable o_ee CPU optimizations (frozen DMAC flags,
/// VIF1 delivery without Vec, dispatch filter). Default: enabled.
pub fn oee_on() -> bool {
    static A: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *A.get_or_init(|| std::env::var("FFX_OEE").map(|v| v != "0").unwrap_or(true))
}
mod padscript;
mod padman;
pub mod prof;
/// EE counters `FFX_EE_STATS` (blocks + MIPS instructions, perf13): inert
/// without the variable, loaded at the same points as the `steps_left` budget.
pub mod ee_stats;
pub mod memcard;
pub mod sound;

/// Global Vulkan creation lock (instance + device). Three Vulkan stacks
/// (ffx-natif legacy on the main thread, ffx-natif-vk and ps2-gpu-vk on the
/// rendering thread) were initializing in parallel; the concurrent initialization
/// of the software driver (llvmpipe/lavapipe: LLVM/JIT init) crashed (SIGSEGV, ~2 %).
/// Each creation takes this lock; the use stays concurrent.
pub static VK_INIT: std::sync::Mutex<()> = std::sync::Mutex::new(());

/// Takes the Vulkan creation lock (tolerates poisoning).
pub fn vk_init_guard() -> std::sync::MutexGuard<'static, ()> {
    VK_INIT.lock().unwrap_or_else(|e| e.into_inner())
}
pub mod iop;
pub mod frontend;
pub mod cam;
pub mod rerender;
pub mod presentation;
pub mod frame_pacing;
pub mod audio;
pub mod audio_clock;
pub mod audio_buffer;
pub mod iso9660;
pub use ffx_assets::disc_image::DiscValue;
pub mod rendermap;
pub mod rendercopies;

/// FFX_MATTRACE=1: diagnostic probes (who writes the qwords 0x04..0x37 of the
/// VU1 data memory, with which values, from which EE address).
/// Statics only: nothing goes into the structures saved by snapshot, and without the
/// variable no computation changes.
pub mod mattrace {
    use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, AtomicUsize, Ordering::Relaxed};
    use std::sync::{LazyLock, Mutex};

    /// FFX_MATTRACE defini.
    pub static ON: LazyLock<bool> = LazyLock::new(|| std::env::var_os("FFX_MATTRACE").is_some());
    /// FFX_UNPACK_TRACE set: log of ALL the VIF1 UNPACKs from the start of the
    /// run (no vbl window), with the EE source address of each word. Also enables
    /// the recording of the DMA segments in `SEGS`.
    pub static UNPACK_TRACE: LazyLock<bool> =
        LazyLock::new(|| std::env::var_os("FFX_UNPACK_TRACE").is_some());
    /// Limit on the number of segments kept (avoids unbounded growth
    /// on a long run; the oldest segments leave the window).
    const MAX_SEGS: usize = 400_000;
    /// Current vbl (updated in fire_vblank).
    pub static VBL: AtomicU64 = AtomicU64::new(0);
    /// Journal lines written (cap 400).
    pub static LINES: AtomicUsize = AtomicUsize::new(0);
    /// 32-bit words pushed into the VIF1 since the start (total flow).
    pub static PUSHED: AtomicU64 = AtomicU64::new(0);
    /// DMA segments: (start in the stream in words, number of words, source EE address).
    pub static SEGS: Mutex<Vec<(u64, u64, u32)>> = Mutex::new(Vec::new());
    /// Base (index of the first word of the stream) of each pushed block, in order.
    /// Needed with MTVU: the global counter can be ahead of the
    /// decoding (several blocks already pushed when the GS thread processes the first).
    pub static BASES: Mutex<std::collections::VecDeque<u64>> =
        Mutex::new(std::collections::VecDeque::new());
    /// Base of the block being decoded (set by `Executor::push_words`).
    pub static BASE_DECODING: AtomicU64 = AtomicU64::new(0);
    /// TADR / MADR of the VIF1 channel at the last DMA start.
    pub static DMA_TADR: AtomicU32 = AtomicU32::new(0);
    pub static DMA_MADR: AtomicU32 = AtomicU32::new(0);
    /// Current VU1 entry point: address (bytes) and type (0 = MSCAL, 1 = MSCNT).
    pub static ENTRY_PC: AtomicU32 = AtomicU32::new(0);
    pub static ENTRY_KIND: AtomicU32 = AtomicU32::new(0);
    /// First execution of the init (pc 0) after vbl 880: already dumped.
    pub static INIT_DONE: AtomicBool = AtomicBool::new(false);

    /// Window: FFX_MATTRACE=1 and vbl >= 880.
    pub fn active() -> bool {
        *ON && VBL.load(Relaxed) >= 880
    }

    /// Qword in the watched zone 0x04..=0x37.
    pub fn watched(qw: usize) -> bool {
        (0x04..=0x37).contains(&qw)
    }

    /// Line cap: 400 by default, FFX_MATTRACE_MAX=<n> for a complete frame.
    static MAX: LazyLock<usize> = LazyLock::new(|| {
        std::env::var("FFX_MATTRACE_MAX").ok().and_then(|v| v.parse().ok()).unwrap_or(400)
    });

    /// Reserves a journal line: false once the cap is reached.
    pub fn line() -> bool {
        let n = LINES.fetch_add(1, Relaxed);
        if n == *MAX {
            eprintln!("MATTRACE line limit of {} reached", *MAX);
        }
        n < *MAX
    }

    /// EE source address of the word `w` of the VIF1 stream; None if unknown (e.g. direct CPU FIFO write).
    pub fn ee_of(w: u64) -> Option<u32> {
        let segs = SEGS.lock().ok()?;
        segs.iter()
            .find(|(s, n, _)| w >= *s && w < *s + *n)
            .map(|(s, _, a)| a.wrapping_add(((w - *s) * 4) as u32))
    }

    /// True when the UNPACK recording is requested (used by `vif.rs` and by
    /// the DMA entry points to enable the recording of the addresses).
    pub fn unpack_trace() -> bool {
        *UNPACK_TRACE
    }

    /// Records the end of the block just pushed, so as to find later
    /// the EE address of its words even if the decoding has fallen behind.
    pub fn note_base_end_block() {
        if let Ok(mut b) = BASES.lock() {
            b.push_back(PUSHED.load(Relaxed));
        }
    }

    /// Gets the base of the block about to be decoded (MTVU: the GS thread
    /// consumes in message order). Falls back on the global counter.
    pub fn base_next_block() -> u64 {
        if let Ok(mut b) = BASES.lock() {
            if let Some(base) = b.pop_front() {
                BASE_DECODING.store(base, Relaxed);
                return base;
            }
        }
        let base = PUSHED.load(Relaxed);
        BASE_DECODING.store(base, Relaxed);
        base
    }

    /// Records a DMA segment (called by dma_gather_vif, before the push).
    /// `role`: to be able to find the source EE address of a word of the VIF1 stream.
    /// `inputs`: offset of the segment in the DMA block, number of words, EE address.
    /// `outputs`: one entry in `SEGS`. Origin: channel 1 MADR/TADR, `lib.rs::dma_gather_vif`.
    pub fn seg_note(offset: usize, words: usize, src: u32) {
        if !active() && !*UNPACK_TRACE {
            return;
        }
        if let Ok(mut s) = SEGS.lock() {
            if s.len() >= MAX_SEGS {
                s.drain(..MAX_SEGS / 8);
            }
            s.push((PUSHED.load(Relaxed) + offset as u64, words as u64, src));
        }
    }

    /// Current entry point, for the logs (e.g. "MSCAL@0x0000").
    pub fn entry() -> String {
        let kind = if ENTRY_KIND.load(Relaxed) == 0 { "MSCAL" } else { "MSCNT" };
        format!("{kind}@0x{:04x}", ENTRY_PC.load(Relaxed))
    }

    /// 32-bit word: "0xHHHHHHHH(float)".
    pub fn word(w: u32) -> String {
        format!("0x{w:08x}({})", f32::from_bits(w))
    }

    /// Dump of the qwords 0x00..0x37 of the VU1 memory (floats).
    pub fn dump_mem(tag: &str, mem: &[u8]) {
        eprintln!("MATTRACE-INIT {tag}: VU1 memory qwords 0x00..0x37 (floats)");
        for q in 0..0x38usize {
            let v: Vec<String> = (0..4)
                .map(|k| {
                    let o = q * 16 + k * 4;
                    format!("{}", f32::from_le_bytes([mem[o], mem[o + 1], mem[o + 2], mem[o + 3]]))
                })
                .collect();
            eprintln!("MATTRACE-INIT {tag} qw 0x{q:02x} = [{}]", v.join(", "));
        }
    }

    /// Dump of the registers vf5..vf8 (floats).
    pub fn dump_vf(tag: &str, vf: &[[f32; 4]; 32]) {
        for i in 5..=8usize {
            eprintln!("MATTRACE-INIT {tag} vf{i} = {:?}", vf[i]);
        }
    }
}

/// Environment flags read ONCE. The diagnostic probes used to test
/// `std::env::var` at each pass through a hot path (tick block, XGKICK,
/// DMA, VIF, RPC): the result does not change during a run, so the reading
/// is cached here. Same conditions as before.
pub(crate) mod envflag {
    use std::sync::LazyLock;
    pub static GAMELOG: LazyLock<bool> = LazyLock::new(|| std::env::var_os("FFX_GAMELOG").is_some());
    // Diagnostic probes (read once: they were read AT EACH VU0/MMI/block instruction).
    pub static VOPROBE: LazyLock<bool> = LazyLock::new(|| std::env::var_os("FFX_VOPROBE").is_some());
    pub static MMIPROBE: LazyLock<bool> = LazyLock::new(|| std::env::var_os("FFX_MMIPROBE").is_some());
    pub static MACPROBE: LazyLock<bool> = LazyLock::new(|| std::env::var_os("FFX_MACPROBE").is_some());
    pub static VECPROBE: LazyLock<bool> = LazyLock::new(|| std::env::var_os("FFX_VECPROBE").is_some());
    pub static CLIPPROBE: LazyLock<bool> = LazyLock::new(|| std::env::var_os("FFX_CLIPPROBE").is_some());
    pub static VBL_ONCE: LazyLock<bool> = LazyLock::new(|| std::env::var("FFX_VBL_ONCE").map(|v| v == "1").unwrap_or(false));
    pub static VM_PROBE: LazyLock<bool> = LazyLock::new(|| std::env::var_os("FFX_VM_PROBE").is_some());
    pub static PKT_DEBUG: LazyLock<Option<String>> = LazyLock::new(|| std::env::var("FFX_PKT_DEBUG").ok());
    pub static CD_DUMP_AT: LazyLock<Option<u32>> =
        LazyLock::new(|| std::env::var("FFX_CD_DUMP_AT").ok().and_then(|v| v.parse::<u32>().ok()));
    pub static IPU_DEBUG: LazyLock<bool> = LazyLock::new(|| std::env::var("FFX_IPU_DEBUG").is_ok());
    /// Per-PC probes of `tick_body`: true if one of them is requested by the environment.
    pub static PC_PROBES: LazyLock<bool> = LazyLock::new(|| {
        ["FFX_REGDUMP_PC", "FFX_MACPROBE", "FFX_VECPROBE", "FFX_VM_PROBE", "FFX_GAMELOG", "FFX_PKT_DEBUG", "FFX_PC_WATCH", "FFX_HIST_SNAP_PC", "FFX_TRACE_FROM_PC"]
            .iter()
            .any(|v| std::env::var_os(v).is_some())
    });
    /// Cumulated VIF/TRX summary in the periodic `VBL` line (FFX_VIF_STATS or FFX_TRX_STATS).
    pub static STATS_SUMMARY: LazyLock<bool> =
        LazyLock::new(|| std::env::var_os("FFX_VIF_STATS").is_some() || std::env::var_os("FFX_TRX_STATS").is_some());
    pub static VIF1_REG: LazyLock<bool> = LazyLock::new(|| std::env::var_os("FFX_VIF1_REG").is_some());
    /// FFX_VIF_TAGS probe: one line per DMA tag of the VIF1 channel (chain structure).
    pub static VIF_TAGS: LazyLock<bool> = LazyLock::new(|| std::env::var_os("FFX_VIF_TAGS").is_some());
    pub static VIF_DEBUG: LazyLock<bool> = LazyLock::new(|| std::env::var("FFX_VIF_DEBUG").is_ok());
    pub static SPR_LOG: LazyLock<bool> = LazyLock::new(|| std::env::var_os("FFX_SPR_LOG").is_some());
    pub static PKTDUMP: LazyLock<bool> = LazyLock::new(|| std::env::var_os("FFX_GS_PKTDUMP").is_some());
    pub static VU1_ITRACE: LazyLock<bool> = LazyLock::new(|| std::env::var_os("FFX_VU1_ITRACE").is_some());
    pub static RTS_STUB: LazyLock<bool> =
        LazyLock::new(|| std::env::var("FFX_RTS_STUB").map(|v| v == "1").unwrap_or(false));
    pub static PAD_DEBUG: LazyLock<bool> = LazyLock::new(|| std::env::var("FFX_PAD_DEBUG").is_ok());
    pub static PAD_STRUCT: LazyLock<bool> = LazyLock::new(|| std::env::var("FFX_PAD_STRUCT").is_ok());
    pub static PAD_NEUTRAL: LazyLock<bool> = LazyLock::new(|| std::env::var("FFX_PAD_NEUTRAL").is_ok());
    pub static SND_OLD: LazyLock<bool> =
        LazyLock::new(|| std::env::var("FFX_SND_OLD").map(|v| v != "1").unwrap_or(true));
    /// `FFX_VBL_HZ=<hz>`: frequency of the simulated VBlanks (default 50 = PAL). Serves as
    /// reference for two things: the number of audio frames mixed per VBlank
    /// (`sound::frames_per_vbl`) and the speed percentage of the statistics.
    /// With `FFX_PACE=1` it is also the rate imposed on the host clock.
    pub static VBL_HZ: LazyLock<f64> = LazyLock::new(|| {
        std::env::var("FFX_VBL_HZ")
            .ok()
            .and_then(|v| v.trim().parse::<f64>().ok())
            .filter(|h| (20.0..=240.0).contains(h))
            .unwrap_or(50.0)
    });
    /// `FFX_CHK_STATS=1`: keeps the statistics block written every
    /// 100 VBlanks (`VBL n xgkick=...`, `FRAME`, `KICK-HIST`, reports) and the
    /// `gs_sync()` that precedes it. Off by default: diagnostic only
    /// (fps_checklist point 1) — no consequence on the game's pixels.
    pub static CHK_STATS: LazyLock<bool> =
        LazyLock::new(|| std::env::var("FFX_CHK_STATS").map(|v| v == "1").unwrap_or(false));
    /// `FFX_FPS60=1`: at each VBlank, present an intermediate image in addition to
    /// the real image (see `frontend::on_vblank`). The game logic is not
    /// touched: the number of VBlanks, hence the game time, stays identical.
    pub static FPS60: LazyLock<bool> =
        LazyLock::new(|| std::env::var("FFX_FPS60").map(|v| v == "1").unwrap_or(false));
    /// `FFX_PACE=1`: paces the VBlanks on the host clock at `FFX_VBL_HZ`
    /// (default: as fast as the machine allows, without clock).
    pub static PACE: LazyLock<bool> =
        LazyLock::new(|| std::env::var("FFX_PACE").map(|v| v == "1").unwrap_or(false));
    /// `FFX_FPS60_MODE=hold|blend`: content of the intermediate image presented in
    /// addition to the real image when `FFX_FPS60=1`. `blend` (default) = average with
    /// the image of the previous VBlank (software rendering only); `hold` = the current
    /// image is shown without modification (only possible mode in live GPU
    /// rendering, where the CPU image is not available).
    pub static FPS60_MODE: LazyLock<bool> = LazyLock::new(|| {
        crate::fps60_mode_hold(std::env::var("FFX_FPS60_MODE").ok().as_deref())
    });
    /// `FFX_FPS60_CAM=1`: probe of the VU1 camera (`cam`). A line
    /// `FPS60-CAM` every `FFX_FPS60_CAM_EVERY` VBlanks (default 30): position
    /// read in the VU1 memory, gap with the previous image, position interpolated
    /// at mid-image. Diagnostic: no influence on the rendering.
    pub static FPS60_CAM: LazyLock<bool> =
        LazyLock::new(|| std::env::var("FFX_FPS60_CAM").map(|v| v == "1").unwrap_or(false));
    /// Period of the `FFX_FPS60_CAM` probe in VBlanks (default 30, never 0).
    pub static FPS60_CAM_EVERY: LazyLock<u64> = LazyLock::new(|| {
        std::env::var("FFX_FPS60_CAM_EVERY")
            .ok()
            .and_then(|v| v.trim().parse::<u64>().ok())
            .filter(|n| *n > 0)
            .unwrap_or(30)
    });
}

/// `FFX_FPS60_MODE`: `hold` (any case, surrounded by spaces) => true.
/// Any other value (absent, empty, `blend`) => false. Pure, testable.
pub fn fps60_mode_hold(value: Option<&str>) -> bool {
    value.map(|v| v.trim().eq_ignore_ascii_case("hold")).unwrap_or(false)
}

/// Frequency of the simulated VBlanks, hence of the game's LOGIC (audio included).
/// Since speed1 it is always `FFX_VBL_HZ` (50 Hz PAL by default):
/// `FFX_FPS` no longer sets the rhythm of the game but that of the PRESENTATION
/// (`presentation::Scheduler`). `FFX_VBL_HZ` remains an advanced setting to
/// change the PAL reference (e.g. 60 Hz NTSC for the tests).
pub fn vbl_hz() -> f64 {
    *envflag::VBL_HZ
}

/// Intermediate RGBA image between two consecutive images: byte-by-byte average.
/// `dst` is replaced. Pure, stateless: used by the legacy path
/// `FFX_FPS60` (equivalent to `blend_rgba_weight` with `t = 0.5`).
pub fn blend_rgba(dst: &mut Vec<u8>, a: &[u8], b: &[u8]) {
    blend_rgba_weight(dst, a, b, 0.5);
}

/// Weighted RGBA blend: `result = a * (1 - t) + b * t`, byte by byte.
/// `a` = image of the previous VBlank (t = 0), `b` = current image (t = 1);
/// `dst` is replaced (buffer reused, never reallocated). The weight is in
/// 1/256 to stay exact at `t = 0.5` and avoid a floating division per
/// pixel. Pure, stateless: used by `frontend::on_vblank` (FFX_FPS).
pub fn blend_rgba_weight(dst: &mut Vec<u8>, a: &[u8], b: &[u8], t: f32) {
    let weight = (t.clamp(0.0, 1.0) * 256.0).round() as u32;
    dst.clear();
    dst.reserve(a.len());
    dst.extend(a.iter().zip(b.iter()).map(|(x, y)| {
        let x = *x as u32;
        let y = *y as u32;
        ((x * (256 - weight) + y * weight) >> 8) as u8
    }));
}

/// 16:9 display option "Hor+" (`FFX_169=1`, disabled by default).
///
/// The horizontal field of view widens: the camera aspect factor goes from
/// 0.8 to 0.6 (x 0.75 = (4/3)/(16/9)), exactly what the PCSX2 patch
/// "Widescreen 16:9" of SCES-50491 (A39517AE) does at addresses 0x001A5974 /
/// 0x001A5978 (lui 0x3F4C -> 0x3F19, ori 0xCCCD -> 0x999A).
///
/// The value is read once (`FFX_169_FX` allows adjusting it without recompiling,
/// for the measurements). No effect when `FFX_169` is absent: the default path
/// stays the original constant 0x3F4CCCCD.
pub static FFX_169: std::sync::LazyLock<bool> =
    std::sync::LazyLock::new(|| fx169_active(std::env::var("FFX_169").ok().as_deref()));

/// Default value of the 16:9 aspect factor: 0.6 = 0x3F19999A, exactly
/// the constant of the PCSX2 patch (0x001A5978/74).
pub const FX169_FACTOR_DEFAULT: f32 = 0.6;
/// Original aspect constant: 0.8 = 0x3F4CCCCD (lui 0x3F4C / ori 0xCCCD).
pub const FX169_FACTOR_4_3: f32 = 0.8;

/// Reading of `FFX_169` (pure function: testable without global environment).
/// Only the value `1` enables the option; anything else leaves it disabled.
pub fn fx169_active(v: Option<&str>) -> bool {
    v == Some("1")
}

/// Reading of `FFX_169_FX` (aspect factor): default value if absent,
/// unreadable or aberrant (outside ]0;4[).
pub fn fx169_factor(v: Option<&str>) -> f32 {
    v.and_then(|v| v.parse::<f32>().ok())
        .filter(|v| v.is_finite() && *v > 0.0 && *v < 4.0)
        .unwrap_or(FX169_FACTOR_DEFAULT)
}

/// Horizontal aspect factor applied to the camera when [`FFX_169`] is active:
/// 0.6 = 0.8 x 0.75 by default (`FFX_169_FX` for another value).
pub static FFX_169_FX: std::sync::LazyLock<f32> =
    std::sync::LazyLock::new(|| fx169_factor(std::env::var("FFX_169_FX").ok().as_deref()));

/// Rendering fixes of the same PCSX2 patch ("Render-Fix"), active with
/// a starting setting (variable) or the player's choice during play: read as a `bool`.
pub struct Alive(std::sync::atomic::AtomicBool, std::sync::LazyLock<bool>);
impl Alive { pub fn rule(&self, v: bool) { self.0.store(v, std::sync::atomic::Ordering::Relaxed); } }
impl std::ops::Deref for Alive {
    type Target = bool;
    fn deref(&self) -> &bool { if self.0.load(std::sync::atomic::Ordering::Relaxed) { &true } else { &self.1 } }
}

/// [`FFX_169`] unless `FFX_169_FIX=0` (allows isolating their effect in game).
///
/// * 0x0011973C: `lui at,0x43FA` (500.0) -> `0x4440` (768.0)
/// * 0x00176144: `lui at,0x4400` (512.0) -> `0x442B` (684.0 = 512 x (16/9)/(4/3))
pub static FFX_169_FIX: Alive = Alive(std::sync::atomic::AtomicBool::new(false), std::sync::LazyLock::new(|| {
    *FFX_169 && std::env::var("FFX_169_FIX").map(|v| v != "0").unwrap_or(true)
}));

/// Proof of execution of the 16:9 path: number of stores of the aspect factor in
/// the camera parameters (`FUN_001a5710`, PC 0x001a5968). Used for the diagnostic
/// (log `169: factor ...`) and for the integration test, which requires that the
/// path is really taken when `FFX_169=1`.
pub static FX169_APPLICATIONS: std::sync::atomic::AtomicU64 =
    std::sync::atomic::AtomicU64::new(0);

/// To be called from the translated code of `FUN_001a5710` when the 16:9 factor
/// is stored: counts the application and logs the first one (a single line, no
/// noise per frame). No effect on the default path, which does not call it.
pub fn fx169_note_camera(f: f32) {
    let n = FX169_APPLICATIONS.fetch_add(1, std::sync::atomic::Ordering::Relaxed) + 1;
    if n == 1 {
        eprintln!(
            "169: camera aspect factor {f} (0x{:08X}) applied (FUN_001a5710, 0x001a5968)",
            f.to_bits()
        );
    }
}

/// Diagnostic: total number of XGKICK packets emitted by the VU1.
pub static XGKICKS: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
/// Proof of execution: reads of Q while a division is still pending.
/// FFX_DMA_WATCH=1: follows the VIF1 tags that carry constants and matrices.
static WATCH_DMA: std::sync::LazyLock<bool> =
    std::sync::LazyLock::new(|| std::env::var_os("FFX_DMA_WATCH").is_some());

/// VIF1 DMA transfer (channel 1) in chain mode consumed **in slices** instead
/// of being read at once when the channel starts (`FFX_VIF1_STREAM=0`: old
/// behavior). The game assembles the rest of the chain in the RDRAM during the
/// transfer (packets copied from the scratchpad by channel 8 "fromSPR"): reading
/// the 1 067 320 words at the vbl of the CHCR freezes an outdated version of the
/// tag locations (seen at vbl 10332 on 0x00800550, see the working notes).
/// DISABLED BY DEFAULT: measurement of 17/11 — with the spread transfer, the game
/// blocks at vbl 10 332 (it waits for the channel; the stop is not yet lifted).
/// `FFX_VIF1_STREAM=1` enables the mechanism to experiment with it.
static VIF1_STREAM: std::sync::LazyLock<bool> =
    std::sync::LazyLock::new(|| std::env::var("FFX_VIF1_STREAM").map(|v| v == "1").unwrap_or(false));

/// VIF1 words copied per frame when the transfer is spread (`FFX_VIF1_DMA_WPF`,
/// default 131072 words = 512 KiB/frame). Shorter chains are finished
/// in the frame of the CHCR, as before.
fn vif1_dma_wpf() -> usize {
    static W: std::sync::OnceLock<usize> = std::sync::OnceLock::new();
    *W.get_or_init(|| {
        std::env::var("FFX_VIF1_DMA_WPF")
            .ok()
            .and_then(|v| v.trim().parse().ok())
            .filter(|n: &usize| *n > 0)
            .unwrap_or(131_072)
    })
}

/// VIF1 words copied per EE code block when the transfer is spread
/// (`FFX_VIF1_DMA_WPB`, default 8). The real rate is thus that of the CPU, which
/// spreads a chain of 1 M words over several frames like the hardware.
fn vif1_dma_wpb() -> usize {
    static W: std::sync::OnceLock<usize> = std::sync::OnceLock::new();
    *W.get_or_init(|| {
        std::env::var("FFX_VIF1_DMA_WPB")
            .ok()
            .and_then(|v| v.trim().parse().ok())
            .unwrap_or(8)
    })
}

/// State of a VIF1 transfer in chain mode left in progress between two frames.
#[derive(Clone)]
pub struct VifChain {
    /// Next tag to read (current TADR, kept up to date like the hardware).
    t: u32,
    /// CHCR.TTE: words 2 and 3 of each tag are two VIF commands.
    tte: bool,
    stack: Vec<u32>,
    /// Payload words still to copy for the current VIF command.
    need: usize,
    /// The current command carries the I bit (bit 31): after its payload the VIF
    /// stops until FBRST.STC.
    i_pending: bool,
    /// VIF stopped (I bit): no more copies until the CPU writes STC.
    stall: bool,
    /// Current STCYCL (lengths of the UNPACKs, as in vif.rs).
    cl: u32,
    wl: u32,
    done: bool,
}
/// UNPACK targeting the low zone of the VU1 memory (0x00-0x3f) and minimal slot.
pub static UNPACK_LOW: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
pub static UNPACK_MIN: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0xffff);
/// VU1 trace armed (from vbl 900).
pub static ITRACE_ARMED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
pub static Q_OLD: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
/// Proof of execution: number of ITOF4/12/15 executed.
pub static ITOF_N: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
/// Kicks whose tag chain is complete and healthy / aberrant.
pub static KICK_OK: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
pub static KICK_BAD: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
/// An aberrant kick requests a trace of the next VU1 execution.
pub static ITRACE_WANT: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
/// The trace is printed only once.
pub static ITRACE_PRINTED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
static MC_SNAP_RECOVERED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
/// XGKICK histogram: (start address, NLOOP, PRIM, EOP) -> occurrences.
pub static KICK_HIST: std::sync::LazyLock<std::sync::Mutex<std::collections::HashMap<(u32, u32, u32, u32), u64>>> =
    std::sync::LazyLock::new(|| std::sync::Mutex::new(std::collections::HashMap::new()));
/// First late packet (NLOOP >= 10): (address, nloop, prim, 16 quadwords, length).
pub static LATE_PKT: std::sync::LazyLock<std::sync::Mutex<Option<(u32, u32, u32, Vec<u128>, usize)>>> =
    std::sync::LazyLock::new(|| std::sync::Mutex::new(None));

/// Records an XGKICK in the histogram (and captures a late packet).
pub fn kick_note(start: u32, out: &[u128]) {
    // Walk of the WHOLE tag chain up to the end bit (EOP): the first
    // tag is a settings tag, the geometry comes after.
    let mut i = 0usize;
    let mut tags = 0u32;
    let mut complete = false;
    let mut absurd = false;
    let mut first = (0u32, 0u32, 0u32);
    while i < out.len() {
        let lo = out[i] as u64;
        let nloop = (lo & 0x7fff) as u32;
        let flg = ((lo >> 58) & 3) as u32;
        let nreg = {
            let n = ((lo >> 60) & 0xf) as u32;
            if n == 0 { 16 } else { n }
        };
        let eop = ((lo >> 15) & 1) as u32;
        if tags == 0 {
            first = (nloop, ((lo >> 47) & 0x7ff) as u32, eop);
        }
        tags += 1;
        if nloop > 1000 {
            absurd = true;
        }
        // The VU1 stores 16-byte quadwords: two GIF words per u128.
        let words = match flg {
            0 => nloop as usize * nreg as usize,
            1 => (nloop as usize * nreg as usize).div_ceil(2),
            _ => nloop as usize,
        };
        let step = 1 + words.div_ceil(2);
        if eop == 1 {
            complete = true;
            break;
        }
        if i + step <= i || step == 0 {
            absurd = true;
            break;
        }
        i += step;
        if tags > 64 {
            absurd = true;
            break;
        }
    }
    if complete && !absurd {
        KICK_OK.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    } else {
        KICK_BAD.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        if *envflag::VU1_ITRACE {
            ITRACE_WANT.store(true, std::sync::atomic::Ordering::Relaxed);
        }
    }
    if let Ok(mut h) = KICK_HIST.lock() {
        *h.entry((start, first.0, first.1, if complete { 1 } else { 0 })).or_insert(0) += 1;
    }
    if *envflag::PKTDUMP {
        if let Ok(mut g) = LATE_PKT.lock() {
            if g.is_none() && complete {
                *g = Some((start, first.0, first.1, out.iter().take(16).copied().collect(), out.len()));
            }
        }
    }
}

/// The 10 most frequent combinations of the XGKICK histogram.
pub fn kick_top() -> Vec<((u32, u32, u32, u32), u64)> {
    let h = match KICK_HIST.lock() { Ok(h) => h, Err(_) => return Vec::new() };
    let mut v: Vec<_> = h.iter().map(|(k, c)| (*k, *c)).collect();
    v.sort_by(|a, b| b.1.cmp(&a.1));
    v.into_iter().take(10).collect()
}
/// Diagnostic: number of VIF1 UNPACKs whose payload is not entirely zero.
pub static UNPACK_NZ: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

/// Size of the simulated RDRAM (32 MiB, like the EE).
// --- Semaphore trace (diagnostic): FFX_SEMA_TRACE=<ids,...>, FFX_SEMA_DUMP_AT=<vbl,...> ---
// Statics only: no saved field is added.
pub static SEMA_CUR_THREAD: std::sync::atomic::AtomicI32 = std::sync::atomic::AtomicI32::new(0);
static SEMA_TRACE_LEFT: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(6000);
static SEMA_LAST_WAIT: std::sync::Mutex<std::collections::BTreeMap<i32, String>> =
    std::sync::Mutex::new(std::collections::BTreeMap::new());

// --- Alarms (SetAlarm/CancelAlarm) ---
// Statics only: the table is NOT in the snapshot (snapshot.rs). An alarm armed
// before a save is lost on loading.
const ALARM_TICK_US: u64 = 64; // reference EeScheduler kAlarmTickMicroseconds
const VBL_PERIOD_US: u64 = 20_000; // PAL 50 Hz
#[derive(Clone, Copy, Debug)]
struct Alarm {
    id: i32,
    due_vbl: u64,
    ticks: u32,
    handler: u32,
    arg: u32,
    gp: u32,
}
static ALARMS: std::sync::Mutex<Vec<Alarm>> = std::sync::Mutex::new(Vec::new());
static NEXT_ALARM_ID: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(1);

fn sema_trace_ids() -> &'static [i32] {
    static IDS: std::sync::OnceLock<Vec<i32>> = std::sync::OnceLock::new();
    IDS.get_or_init(|| {
        std::env::var("FFX_SEMA_TRACE")
            .ok()
            .map(|s| s.split(',').filter_map(|x| x.trim().parse().ok()).collect())
            .unwrap_or_default()
    })
    .as_slice()
}

fn sema_dump_vbls() -> &'static [u64] {
    static V: std::sync::OnceLock<Vec<u64>> = std::sync::OnceLock::new();
    V.get_or_init(|| {
        std::env::var("FFX_SEMA_DUMP_AT")
            .ok()
            .map(|s| s.split(',').filter_map(|x| x.trim().parse().ok()).collect())
            .unwrap_or_default()
    })
    .as_slice()
}

fn sema_trace_on(id: i32) -> bool {
    sema_trace_ids().contains(&id)
}

fn regdump_cfg() -> Option<(u32, &'static std::sync::atomic::AtomicU32)> {
    static CFG: std::sync::OnceLock<Option<u32>> = std::sync::OnceLock::new();
    static LEFT: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
    let pc = (*CFG.get_or_init(|| {
        let v = std::env::var("FFX_REGDUMP_PC").ok()?;
        let mut it = v.split(',');
        let pc = u32::from_str_radix(it.next()?.trim().trim_start_matches("0x"), 16).ok()?;
        let max = it.next().and_then(|m| m.trim().parse().ok()).unwrap_or(2000u32);
        LEFT.store(max, std::sync::atomic::Ordering::Relaxed);
        Some(pc)
    }))?;
    Some((pc, &LEFT))
}

// --- Diagnostic FFX_RAMWATCH=<start_hex>,<length_hex> (statics, nothing saved) ---
static RW_CFG: std::sync::OnceLock<Option<(u32, u32)>> = std::sync::OnceLock::new();
/// True if FFX_RAMWATCH is defined (read once): without it, `ramwatch` does nothing.
static RW_ON: std::sync::LazyLock<bool> = std::sync::LazyLock::new(|| std::env::var_os("FFX_RAMWATCH").is_some());
static RW_CTX: std::sync::Mutex<Vec<String>> = std::sync::Mutex::new(Vec::new());

fn rw_cfg() -> Option<(u32, u32)> {
    *RW_CFG.get_or_init(|| {
        let v = std::env::var("FFX_RAMWATCH").ok()?;
        let (a, l) = v.split_once(',')?;
        let a = u32::from_str_radix(a.trim().trim_start_matches("0x"), 16).ok()?;
        let l = u32::from_str_radix(l.trim().trim_start_matches("0x"), 16).ok()?;
        Some((a, l))
    })
}

// --- Probe FFX_DUMP_AT=<hex_address>:<value>[,<value>...] + FFX_DUMP_AT_DIR=<dir> ---
// At each frame, if the u32 at <address> equals a value of the list not yet
// served, writes <dir>/ram_<value>.bin (32 MB of EE RDRAM) and a DUMP-AT line.
// Without the environment variable: no cost (cfg None, one branch per frame).
struct DumpAtCfg {
    addr: u32,
    targets: Vec<u32>,
    dir: String,
}

static DUMP_AT_CFG: std::sync::OnceLock<Option<DumpAtCfg>> = std::sync::OnceLock::new();
/// Bit k = target k already served (64 values at most).
static DUMP_AT_SERVED: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

fn dump_at_cfg() -> Option<&'static DumpAtCfg> {
    DUMP_AT_CFG
        .get_or_init(|| {
            let v = std::env::var("FFX_DUMP_AT").ok()?;
            let (a, vals) = v.split_once(':')?;
            let addr = u32::from_str_radix(a.trim().trim_start_matches("0x"), 16).ok()?;
            let targets: Vec<u32> = vals
                .split(',')
                .filter_map(|x| x.trim().parse::<u32>().ok())
                .collect();
            if targets.is_empty() || targets.len() > 64 {
                return None;
            }
            let dir = std::env::var("FFX_DUMP_AT_DIR").ok()?;
            Some(DumpAtCfg { addr, targets, dir })
        })
        .as_ref()
}

/// Pushes a label of the write source (DMA, HLE syscall, CD/SIF copy);
/// popped on leaving the guard. Without FFX_RAMWATCH: no effect.
struct RwCtxGuard(bool);

fn rw_ctx_enter(label: impl FnOnce() -> Option<String>) -> RwCtxGuard {
    if !*RW_ON || rw_cfg().is_none() {
        return RwCtxGuard(false);
    }
    match label() {
        Some(l) => {
            if let Ok(mut c) = RW_CTX.lock() {
                c.push(l);
            }
            RwCtxGuard(true)
        }
        None => RwCtxGuard(false),
    }
}

impl Drop for RwCtxGuard {
    fn drop(&mut self) {
        if self.0 {
            if let Ok(mut c) = RW_CTX.lock() {
                c.pop();
            }
        }
    }
}

pub const RAM_SIZE: usize = 32 * 1024 * 1024;

/// Bound of the fast path of memory accesses: an address `< MEM_FAST_LIM`
/// is in the RDRAM (0x00000000..0x01FFFFFF) and is accessed directly in
/// `Ctx::ram`, without zone test. 0x01FF_FFF1 lets through, without overflow,
/// a 16-byte aligned access starting at 0x01FF_FFE0 or 0x01FF_FFF0.
pub const MEM_FAST_LIM: u32 = 0x01ff_fff1;

/// `FFX_EE_FAST` (default 1; 0 = original paths): read once.
pub fn ee_fast_active() -> bool {
    static A: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *A.get_or_init(|| std::env::var("FFX_EE_FAST").map(|v| v != "0").unwrap_or(true))
}

/// `FFX_EE4` (default 1; 0 = original paths): parameters of the MFIFO ring read
/// once per transfer and fromSPR copies into the ring by slices; read once.
pub fn ee4_active() -> bool {
    static A: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *A.get_or_init(|| std::env::var("FFX_EE4").map(|v| v != "0").unwrap_or(true))
}

/// `FFX_EE5` (default 1; 0 = original paths): dense EE register table
/// (`iomap`), fast tick during a pending CD read, extended block DMA copies.
/// Read once.
pub fn ee5_active() -> bool {
    static A: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *A.get_or_init(|| std::env::var("FFX_EE5").map(|v| v != "0").unwrap_or(true))
}

/// PS2 addresses of the blocks with special handling in `tick_body`.
const PC_MCBOOT_STATE9: u32 = 0x0013_2a60; // FUN_00132588, state 9 (mcboot fix)
const PC_MC_SYNC: u32 = 0x002d_f8f0; // sceMcSync (HLE)
const PC_PAD_PORT_OPEN: u32 = 0x002d_ded8; // scePadPortOpen (HLE)
const PC_WAIT_END_CD: u32 = 0x0016_3710; // FUN_00163710 (delivery of the end of a CD read)

/// `FFX_EE6` (default 1; 0 = original path): `tick_slow` calls the reduced
/// variant `tick_body_fast` when `tick_fast` is true (no probe armed).
/// Read once.
pub fn ee6_active() -> bool {
    static A: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *A.get_or_init(|| std::env::var("FFX_EE6").map(|v| v != "0").unwrap_or(true))
}

/// `FFX_EE7` (default 1; 0 = original path): diagnostic tests of
/// `tick_slow` grouped into a single boolean (`diag_slow_arme`). Read once.
pub fn ee7_active() -> bool {
    static A: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *A.get_or_init(|| std::env::var("FFX_EE7").map(|v| v != "0").unwrap_or(true))
}

/// True if one of the `tick_slow` diagnostics (render copies, FFX_TICK_REASONS)
/// is armed by the environment. Read once.
#[inline(always)]
fn diag_slow_arme() -> bool {
    static A: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *A.get_or_init(|| *crate::rendercopies::COPIES_ON || tick_active_reasons())
}

/// `FFX_TICK_REASONS=1`: counts, by reason, the calls of `tick_slow`
/// (see `SlowReason`). Summary on stderr every 2^24 calls and on request
/// (`tick_reasons_resume`). Read once.
pub fn tick_active_reasons() -> bool {
    static A: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *A.get_or_init(|| std::env::var("FFX_TICK_REASONS").map(|v| v == "1").unwrap_or(false))
}

/// Reason why a block goes through `tick_slow` instead of the fast path.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(usize)]
pub enum SlowReason {
    /// pc == 0x2df8f0 : HLE sceMcSync.
    PcMcSync,
    /// pc == 0x2ded8 : HLE scePadPortOpen.
    PcPadPortOpen,
    /// CD read pending and pc == 0x163710 or 0x132a60.
    PcReadCd,
    /// quantum exhausted (steps_left == 0).
    BudgetNull,
    /// the VBlank safety net reaches its threshold.
    ThinLineVblank,
    /// fast path true, ordinary pc, budget > 0: `tick_front` crosses the end of quantum (steps_left < n).
    BoundaryQuantum,
    /// tick_fast mismatch: opt_tick disabled.
    OptTickOff,
    /// tick_fast mismatch: FFX_PROFILE active.
    Depth,
    /// tick_fast false: coverage histogram.
    Histogram,
    /// tick_fast mismatch: trace.
    Trace,
    /// tick_fast false: CD read pending with FFX_EE5=0.
    ReadCdWithoutEe5,
    /// tick_fast false: VBlank simulated by blocks.
    VblankSimulate,
    /// tick_fast false: VBlank safety net without FFX_OEE.
    ThinLineWithoutOee,
    /// tick_fast mismatch: VIF1 stalled.
    Vif1Spread,
    /// tick_fast false: per-PC probes.
    ProbesPc,
}

const REASONS_COUNT: usize = 15;
const NAMES_REASONS: [&str; REASONS_COUNT] = [
    "pc_mcsync", "pc_padportopen", "pc_read_cd", "no_budget", "safety_vblank",
    "boundary_quantum", "opt_tick_off", "profile", "histogram", "trace",
    "cd_without_ee5", "vblank_simulated", "safety_without_oee", "vif1_spread", "probes_pc",
];
/// Real entries into `tick_body` / `tick_body_fast` (FFX_TICK_REASONS):
/// must equal the sum of the reasons, otherwise a path bypasses `tick_slow`.
static INPUTS_BODY: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

/// Number of entries into the tick bodies (tests and summary).
pub fn tick_inputs_body() -> u64 {
    INPUTS_BODY.load(std::sync::atomic::Ordering::Relaxed)
}

static REASONS_COUNT_VALUE: [std::sync::atomic::AtomicU64; REASONS_COUNT] =
    [const { std::sync::atomic::AtomicU64::new(0) }; REASONS_COUNT];

/// Current values of the reason counters (for the tests and the summary).
pub fn tick_reasons_values() -> [u64; REASONS_COUNT] {
    std::array::from_fn(|i| REASONS_COUNT_VALUE[i].load(std::sync::atomic::Ordering::Relaxed))
}

/// Resets the counters to zero (tests).
pub fn tick_reasons_reset() {
    for c in REASONS_COUNT_VALUE.iter() {
        c.store(0, std::sync::atomic::Ordering::Relaxed);
    }
}

/// Prints a line "TICK-RAISONS total=... raison=n ..." on stderr.
pub fn tick_reasons_resume() {
    let v = tick_reasons_values();
    let total: u64 = v.iter().sum();
    let mut l = format!("TICK-REASONS total={total} body_entries={}", tick_inputs_body());
    for (name_value, n) in NAMES_REASONS.iter().zip(v.iter()) {
        if *n != 0 {
            l.push_str(&format!(" {name_value}={n}"));
        }
    }
    eprintln!("{l}");
}

/// `FFX_EE3` (default 1; 0 = original paths): DMA copies by blocks of
/// quadwords (fromSPR, VIF1 delivery) instead of one quadword at a time. Read once.
pub fn ee3_active() -> bool {
    static A: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *A.get_or_init(|| std::env::var("FFX_EE3").map(|v| v != "0").unwrap_or(true))
}

/// Index of the k-th byte of a multi-byte access starting at `i` (result of
/// `Ctx::idx`). In main RAM we loop over 32 MB; in the separate zone of the
/// scratchpad (FFX_SPR_SEP=1) we stay in that zone (otherwise bytes 1..15
/// fell back on the low RAM, a defect of the first version of SPR_SEP).
#[inline]
fn ix(i: usize, k: usize) -> usize {
    if i >= RAM_SIZE {
        RAM_SIZE + ((i - RAM_SIZE + k) & 0x3FFF)
    } else {
        (i + k) & (RAM_SIZE - 1)
    }
}

/// True if the `n` bytes from index `i` (result of `Ctx::idx`) stay in one
/// same contiguous zone: then `ix(i, k) == i + k` for k < n.
#[inline(always)]
fn contig(i: usize, n: usize) -> bool {
    if i >= RAM_SIZE {
        (i - RAM_SIZE) + n <= 0x4000
    } else {
        i + n <= RAM_SIZE
    }
}

/// True if the address range [a, a+len) does not touch the scratchpad (0x70000000-0x70003FFF)
/// and does not overflow the 32-bit space: an RDRAM read there is then a single slice.
#[inline(always)]
fn outside_scratchpad(a: u32, len: usize) -> bool {
    let lo = a as u64;
    let hi = lo + len as u64;
    hi <= 1 << 32 && (hi <= 0x7000_0000 || lo >= 0x7000_4000)
}

/// Guest address of the EE syscall table (identical to the ps2x runtime).
pub const SYSCALL_TABLE: u32 = 0x8001_1f80;

/// Default end of the heap when the game gives no usable limit.
pub const DEFAULT_HEAP_END: u32 = 0x01f0_0000;

/// True for the EE SIF syscalls (0x76..0x7C and their negative variants)
/// and CreateSema (0x40), logged to diagnose the boot.
fn is_sif_syscall(n: u32) -> bool {
    matches!(
        n,
        0x40 | 0x76 | 0x77 | 0x78 | 0x79 | 0x7A | 0x7B | 0x7C | 0xFFFF_FF88..=0xFFFF_FF8D
    )
}



/// Instruction bound per VU1 microcode execution (safeguard against loops).
pub(crate) const VU1_MAX_STEPS: u64 = 1_000_000;

/// Real execution of the VU1 microcode: enabled by `FFX_VU1=1` (disabled by default).
pub(crate) fn vu1_exec_enabled() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| std::env::var("FFX_VU1").map(|v| v == "1").unwrap_or(false))
}

/// Number of entries of `Ctx::dispatch_cache` (power of two).
pub const CACHE_CALLS: usize = 1 << 13;

/// Function that answers to an address of the game, known once and for all.
#[derive(Clone, Copy)]
pub struct CallResolved {
    pub address_value: u32,
    /// Native version (`ffx-rewritten`) rather than translated.
    pub native: bool,
    pub f: Body,
}

/// What runs at an address: a function of the engine (native rewrite, interpreter) or of the game code library.
#[derive(Clone, Copy)]
pub enum Body {
    Native(fn(&mut Ctx)),
    Game(game_abi::GameFn),
}

impl Body {
    #[inline(always)]
    pub fn run(self, c: &mut Ctx) {
        match self {
            Body::Native(f) => f(c),
            // The pointer keeps the provenance of the whole context: the callbacks rely on it.
            Body::Game(f) => f(unsafe { &mut *(c as *mut Ctx as *mut game_abi::Ctx) }),
        }
    }
}

#[derive(Clone)]
#[repr(C)]
pub struct Ctx {
    /// State shared with the game code (registers, memory, VU0, block budget). MUST stay the first field of a
    /// `repr(C)` structure: the callbacks of [`abi_ops::OPS`] get this context back from a pointer to it.
    pub abi: game_abi::Ctx,
    /// FFX_OPT_VU=0: back to the macro VU0 decoder by character strings
    /// (`vu::exec_text`) instead of the full decoding (`vu::exec`). Serves as a
    /// witness for a side-by-side comparison in game; by default the fast path is active.
    pub opt_vu: bool,
    /// FFX_SPR_SEP=1: the scratchpad (0x70000000-0x70003FFF) has its own zone
    /// (`ram[RAM_SIZE..]`) instead of overlapping the low RAM.
    pub spr_sep: bool,
    /// FFX_SPR_DMA=1: the toSPR DMAs (channel 9, 0x1000D400) and fromSPR (channel 8,
    /// 0x1000D000, outside MFIFO) really copy the data. Without this
    /// variable, toSPR is not executed at all and fromSPR only under
    /// FFX_MFIFO (original behavior).
    pub spr_dma: bool,
    /// FFX_VIF1_FIFO=1: direct CPU writes into VIF1_FIFO
    /// (0x10005000) are decoded as VIF1 packet words (MPG/MSCAL,
    /// UNPACK). Without this they fall into the `io` table and are lost.
    pub vif1_fifo_on: bool,
    /// Number of words written into VIF1_FIFO (diagnostic).
    pub vif1_fifo_words: u64,
    /// EE hardware registers (see `Ctx::io_write`).
    pub io: crate::iomap::IoMap,
    pub calls: u64,
    pub syscalls: u64,
    /// Distribution of the syscall numbers (register `v1` at the moment of the call).
    pub syscall_counts: crate::fxhash::FxHashMap<u32, u64>,
    pub unimplemented: u64,
    pub last_unimplemented: u32,
    pub last_syscall: u32,
    /// Base and end of the heap announced by `SetupHeap` (syscall 0x3D).
    pub heap_base: u32,
    pub heap_end: u32,
    /// Semaphore counter and minimal state (id -> (init, max, count)).
    pub next_sema: i32,
    pub semas: crate::fxhash::FxHashMap<i32, (u32, u32, u32)>,
    /// FFX_SEMA_LOWEST=1: the semaphores take the smallest free number
    /// from 0 (as the console kernel does), and deleted numbers
    /// are reused. Threads and flags keep `next_sema`.
    pub sema_lowest: bool,
    pub sema_ids_in_use: std::collections::BTreeSet<i32>,
    /// FFX_HIST=1 (or an active PC probe): feeds `pc_hist`. Otherwise we
    /// save a hash per block, the first cost item of a run.
    pub hist_on: bool,
    /// Histogram of the executed blocks (pc -> ticks): coverage diagnostic,
    /// to tell real progress from a wait loop.
    pub pc_hist: std::collections::HashMap<u32, u64>,
    /// `FFX_EE_STATS` (see `ee_stats`): previous front and its decoded length,
    /// to attribute the intermediate blocks between two fronts.
    /// Not saved (measurement state, reset to zero by `Ctx::new`).
    pub ee_stats_pc_prec: u32,
    pub ee_stats_len_prec: u32,
    /// `FFX_EE_STATS` perf14 partition (see `ee_stats`): current category
    /// of the time settled between ticks (recompiled/front/dispatch,
    /// `CAT_*`) and timestamp of the last settlement (ns, monotonic clock of the crate).
    /// Set by `ee_stats_pose_category` (dispatch, inline front sites);
    /// default recompiled. Not saved (measurement state).
    pub ee_stats_category: u32,
    pub ee_stats_last_ns: u64,
    pub trace: bool,
    /// Call of a recompiled function, registered by the generated crate
    /// (`dispatch::call`). Lets the runtime invoke the DMA/INTC
    /// handlers and the entry point of a started thread.
    pub call_fn: Option<fn(&mut Ctx, u32)>,
    /// Native functions waiting for the return of a game function: their continuation is not in RAM, so a state
    /// saved at that instant cannot be resumed (see `frontend::f5_start_vbl`).
    pub native_calls: u32,
    /// Functions already resolved by the dispatcher, stored by address.
    pub dispatch_cache: Box<[CallResolved; CACHE_CALLS]>,
    /// Created threads (`CreateThread`): id -> entry point.
    pub threads: crate::fxhash::FxHashMap<i32, u32>,
    /// Started threads waiting to run (`StartThread`): round-robin queue
    /// (id, entry point, argument). They are run in budget slices (quanta) from
    /// `syscall()`, because the FFX daemons (mailbox, CD, dispatchers) loop
    /// endlessly without ever returning.
    pub pending_threads: std::collections::VecDeque<(i32, u32, u32)>,
    /// Current deferred thread slice: entry sp of the thread (scratch stack of
    /// `invoke_recompiled`). `None` outside a slice.
    pub slice_entry_sp: Option<u32>,
    /// Quantum exhausted: the thread continues (grace) until its next wait point
    /// in the main loop (`WaitSema`/`SleepThread` at the stack level of the entry), or it is
    /// cut. Avoids cutting a callback in the middle (e.g. decompression FUN_00163788 replayed).
    pub slice_expired: bool,
    /// Extra steps granted during the grace (budget accounting).
    pub slice_extra: u64,
    /// Ceiling of the grace: remaining budget of the program (or 500M if
    /// unlimited). The decompression of a large file (FUN_00255cf8, ~1 MB)
    /// far exceeds 4M blocks; cutting it makes it replay on
    /// data already decompressed.
    pub slice_grace_cap: u64,
    /// Registered DMA handlers (`AddDmacHandler`): channel ->
    /// (handler address, argument).
    pub dmac_handlers: [Option<(u32, u32)>; 12],
    /// Mask of the active DMA channels (`EnableDmac`/`DisableDmac`).
    pub dmac_enabled_mask: u32,
    /// Count of the completed SIF DMAs to deliver to the channel 5 handler.
    pub sif_dma_pending_events: u32,
    /// SIF_CMD_RPC_END packet of a deferred call by the emulated IOP (pktbuf, words).
    pub sif_end_deferred: Option<(u32, [u32; 16])>,
    /// End packets ready to be delivered after the SIF events in progress.
    pub sif_end_ready: Vec<(u32, [u32; 16])>,
    /// Entry depth into a handler/thread (anti-recursion guard).
    pub irq_depth: u32,
    /// DECI2 sockets (`Deci2Call` / syscall 0x7C): id ->
    /// (protocol, opt, handler). The Sony kernel delivers the WRITE/WRITE_DONE
    /// events there via a synchronous `Deci2Poll`, by invoking the game's handler
    /// (`call_fn`).
    pub deci2_next: i32,
    pub deci2_socks: crate::fxhash::FxHashMap<i32, (u32, u32, u32)>,
    /// Sockets having a pending send request (ReqSend/ExReqSend):
    /// the next `Poll` will deliver WRITE then WRITE_DONE.
    pub deci2_pending: std::collections::HashSet<i32, std::hash::BuildHasherDefault<crate::fxhash::FxHasher>>,
    /// SIF DMA generation (`SetDma`/`SetDChain`): the returned trid is
    /// `(gen<<16)|count`. Instantaneous IOP model: any trid already issued is
    /// immediately finished (`DmaStat` -> -1).
    pub sif_dma_gen: u32,
    /// EE source of the SIF DMA entry preceding the current RPC packet: for
    /// a CALL, it is the send buffer (`sendbuf`) of `sceSifCallRpc`.
    pub sif_last_send: u32,
    /// SIF registers (HLE model). Key = complete argument of
    /// `sceSifSetReg`/`sceSifGetReg` (the exact encoding matters less than the
    /// read/write consistency to move the boot forward).
    pub sif_regs: crate::fxhash::FxHashMap<u32, u32>,
    /// SIF calls still logged when `trace` is active.
    pub sif_log_left: u64,
    /// Zero reads still logged by the watch (trace). `Cell` because
    /// `rw` only takes `&self`.
    pub watch_left: std::cell::Cell<u64>,
    /// Syscalls still logged (all, first N).
    pub full_log_left: u64,
    /// Writes still logged (stack zone, with pc).
    pub write_watch_left: u64,
    /// Generic observation point (`FFX_WATCH=0xADDR`, 8 bytes):
    /// every write that touches [addr, addr+8) is logged (pc, ra).
    pub watch_addr: Option<u32>,
    /// Size of the observed window (`FFX_WATCH_LEN`, bytes, default 8). Not saved.
    pub watch_len: u32,
    /// `sceCdPause` accepted, callback (code 7) to deliver at the next VBlank. On the console the pause ends after
    /// the call; delivered at once, it erases the "read finished" state that `Native_b004_MovieClose_Poll` reads back
    /// just after, and closing a cutscene waits for its 601-pass safety (25 s white screen).
    pub cd_pause_finished: bool,
    /// FFX_CD_VBL=1: delivery of the end of the CD read from the VBlank.
    pub cd_vbl_deliver: bool,
    /// Disc image (ISO, 2048-byte sectors) serving the `sceCdRead` reads: the
    /// descriptor `{LSN, count, dst}` is copied as is into the EE RAM,
    /// as the IOP->EE DMA would do.
    pub iso: Option<std::rc::Rc<std::cell::RefCell<ffx_assets::disc_image::DiscValue>>>,
    /// Emulated IOP (FFX_IOP_LLE=1), created at the first IOPSOUND RPC.
    pub iop_lle: Option<Box<crate::iop::lle::IopLle>>,
    /// Turn of the IOP running on another core; `iop_lle` is then empty.
    pub iop_task: crate::iop::lle::TaskIop,
    /// Software GS rendering (GIF packets -> framebuffer).
    pub gs: crate::gs::Gs,
    /// FFX_MTGS=1: GS on a separate thread (see mtgs.rs). Do not touch `gs` without `gs_sync()`.
    pub mtgs: crate::mtgs::Slot,
    /// VIF1 decoder (channel 1) + VU1 state (registers, scheduler,
    /// counters). Boxed so that its address stays stable: with `FFX_MTVU`
    /// (see mtvu.rs) the GS thread uses it by pointer. Do not touch it
    /// without `gs_sync()`.
    pub vu: Box<crate::mtvu::SeenState>,
    /// Faithful DMAC (FFX_DMAC2, default): MFIFO ring, tag-by-tag chains,
    /// VIF1 stops (see dmac.rs). Hardware registers in `io`.
    pub dma: crate::dmac::State,
    /// MFIFO (FFX_MFIFO=1): VIF1 waiting in the RBOR/RBSR ring, current TADR.
    pub mfifo_on: bool,
    pub mfifo_vif1_active: bool,
    pub mfifo_tadr: u32,
    /// VIF1 transfer (chain mode) in progress, consumed in slices per frame.
    pub vif1_chain: Option<Box<VifChain>>,
    /// Registered INTC handlers (cause 0..15): (address, argument).
    pub intc_handlers: [Option<(u32, u32)>; 16],
    /// Simulated VBlank: one frame every `vblank_period` blocks (0 = disabled).
    pub vblank_period: u64,
    /// `FFX_VIF1_STREAM=1` (cache of the variable, see `VIF1_STREAM`).
    pub vif_stream: bool,
    /// `FFX_OPT_TICK=0`: disables the fast path of `tick` (old behavior).
    pub opt_tick: bool,
    /// `FFX_OPT_MMI=0`: disables the full MMI decoding (old text path).
    pub opt_mmi: bool,
    /// Per-instruction VU0/MMI probes (`FFX_VOPROBE`, `FFX_MMIPROBE`), read
    /// once: a `LazyLock` dereferenced at each macro instruction cost an
    /// atomic load + a branch per call.
    pub vo_probe: bool,
    pub mmi_probe: bool,
    /// `FFX_EE_FAST` (default 1, 0 = original path) and no MMI probe:
    /// `Ctx::mmi` runs the frequent MMI instructions via `mmi::exec_direct`.
    pub mmi_direct: bool,
    /// `FFX_EE_FAST`: scratchpad access (0x70000000..0x70003FFF) without going through
    /// the zone tests of the `*_lent` functions (see `spr_fast_idx`).
    pub ee_fast: bool,
    pub vblank_blocks: u64,
    pub vblank_frames: u64,
    /// Addresses whose first arrival is signalled (FFX_PC_WATCH=0x..,0x..).
    pub pc_watch: Vec<u32>,
    /// FFX_HIST_SNAP_PC=0x..: at the first arrival of this PC, writes a snapshot
    /// of `pc_hist` into FFX_HIST_SNAP_OUT (default
    /// /tmp/opencode/pchist_snap.txt); the difference with the final dump
    /// gives the activity after this point.
    pub hist_snap_pc: Option<u32>,
    /// FFX_TRACE_FROM_PC=0x..: the trace (`trace`) is only enabled at the
    /// first arrival of this PC (log targeted at the phase that follows).
    pub trace_from_pc: Option<u32>,
    /// Number of waits (WaitSema) per semaphore id (diagnostic).
    pub sema_wait_counts: crate::fxhash::FxHashMap<i32, u64>,
    /// Number of SignalSema per id (diagnostic).
    pub sema_signal_counts: crate::fxhash::FxHashMap<i32, u64>,
    /// Compact log of the SIF RPC calls (`FFX_RPC_LOG=1`): (client, fno) -> count.
    pub rpc_log: bool,
    pub rpc_counts: std::collections::HashMap<(u32, u32), u64>,
    /// Scheduling mode (`FFX_SCHED_FIX`): 0 = historical hacks,
    /// 1 = ready threads + VBlank at each wait on the global semaphore,
    /// 2 = blocking semaphores (the main thread waits for the global semaphore while
    /// advancing VBlank + threads; a deferred thread waiting on an empty semaphore
    /// yields and restarts from its entry at the next signal).
    pub sched_mode: u8,
    /// EE scheduler of mode 3 (`FFX_SCHED_FIX=3`): host threads, queues, sync.
    pub kt: kthread::KState,
    /// Number of threads waiting per semaphore (visible in
    /// `ReferSemaStatus`, used by the VBlank worker to wake the main
    /// thread only if it is waiting).
    pub sema_waiters: crate::fxhash::FxHashMap<i32, u32>,
    /// Semaphore to log (`FFX_SEMA_WATCH=<id>`): pc/ra of the Wait/Signal.
    pub sema_watch: Option<i32>,
    pub sema_watch_left: u32,
    /// Deferred thread slice voluntarily yielded (WaitSema on an empty
    /// semaphore in mode 2): remaining budget at the moment of the yield.
    pub slice_yielded: bool,
    pub slice_left_at_yield: u64,
    /// Blocking waits of the main thread abandoned for lack of a signal.
    pub sema_block_timeouts: u64,
    /// Privileged GS registers (0x12000000-0x12001FFF) written by the game
    /// (PMODE, DISPFB, DISPLAY, BGCOLOR...), key = address aligned on 8.
    pub gs_priv: std::collections::HashMap<u32, u64>,
}

impl std::ops::Deref for Ctx {
    type Target = game_abi::Ctx;
    #[inline(always)]
    fn deref(&self) -> &game_abi::Ctx {
        &self.abi
    }
}

impl std::ops::DerefMut for Ctx {
    #[inline(always)]
    fn deref_mut(&mut self) -> &mut game_abi::Ctx {
        &mut self.abi
    }
}

impl Default for Ctx {
    fn default() -> Self {
        Self::new()
    }
}

/// `Vu1Host` adapter of the runtime: routes the XGKICK packets of the ported VU1 to
/// the GS.
///
/// `submit_gif_path1` receives BYTES (contract of `model::Vu1Host`): the
/// conversion bytes -> `u128` quadwords, little endian, and the sending
/// `Gs::feed(qwords, 1)` (PATH1) are done here, as the runtime did with
/// the old interpreter.
pub(crate) enum GsSink<'a> {
    Direct(&'a mut crate::gs::Gs),
    File(&'a crate::mtgs::Mtgs),
}

impl<'a> GsSink<'a> {
    /// Short reborrow: allows building a `Vu1GsHost` without consuming the
    /// destination (the VU1 sends several packets during the same MSCAL).
    pub(crate) fn reborrow(&mut self) -> GsSink<'_> {
        match self {
            GsSink::Direct(g) => GsSink::Direct(&mut **g),
            GsSink::File(m) => GsSink::File(m),
        }
    }

    /// Sends a batch of quadwords to the GS (PATH 1 or 2), queued or direct.
    #[inline]
    pub(crate) fn feed(&mut self, qw: Vec<u128>, path: u8) {
        match self {
            GsSink::File(m) => m.feed(qw, path),
            GsSink::Direct(g) => {
                g.feed(&qw, path);
                g.maybe_dump();
            }
        }
    }

}

pub(crate) struct Vu1GsHost<'a> {
    gs: GsSink<'a>,
    /// Generation of the vertex microcode at the start of the execution: the VU1
    /// decoding cache compares it with the one it stored.
    generation: u64,
    /// Pending quadwords: the historical runtime sent ALL the packets
    /// of an MSCAL in a single `Gs::feed`. This behavior is kept so that
    /// the GIF parser is not cut at each XGKICK.
    pending: Vec<u128>,
    /// FFX_GS_FUNNEL=1 only: (start in `pending`, PATH1 packet number)
    /// to send each packet to the parser separately (diagnostic).
    bounds: Vec<(usize, u64)>,
}

impl<'a> crate::vu1p::model::Vu1Host for Vu1GsHost<'a> {
    fn submit_gif_path1(&mut self, packet: &[u8]) {
        // A submitted packet = one XGKICK (finish_xgkick), even if its payload
        // is empty: we count the instruction, as the old interpreter did.
        crate::XGKICKS.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        crate::vu1p::exec::frameprobe::packet(packet);
        let seq = crate::gs::funnel_recv(1);
        let mut qwords: Vec<u128> = Vec::with_capacity(packet.len() / 16);
        for c in packet.chunks_exact(16) {
            qwords.push(u128::from_le_bytes(c.try_into().expect("16 bytes")));
        }
        if (1..=3).contains(&seq) {
            // FFX_GS_FUNNEL=1: raw quadwords of the first 3 PATH1 packets (diagnostic).
            for (i, q) in qwords.iter().take(24).enumerate() {
                eprintln!("FUNNEL-RAW packet={seq} q{i:02}=0x{q:032x}");
            }
        }
        if !qwords.is_empty() {
            // Health diagnostic of the tag chains (same counter as
            // the old interpreter): the start address is not known to the
            // `Vu1Host` contract, so the histogram key is 0.
            crate::kick_note(0, &qwords);
            if crate::gs::funnel_env() {
                self.bounds.push((self.pending.len(), seq));
            }
            self.pending.extend_from_slice(&qwords);
        }
    }

    fn code_generation(&self) -> u64 {
        self.generation
    }
}

impl<'a> Vu1GsHost<'a> {
    pub(crate) fn new(gs: GsSink<'a>, generation: u64) -> Self {
        Vu1GsHost { gs, generation, pending: Vec::new(), bounds: Vec::new() }
    }

    /// Sends to the GS (PATH1) all the quadwords accumulated by `submit_gif_path1`.
    fn flush(&mut self) {
        if self.pending.is_empty() {
            return;
        }
        let _p = crate::prof::span(crate::prof::GS);
        let gs = match &mut self.gs {
            GsSink::File(m) => {
                m.feed(std::mem::take(&mut self.pending), 1);
                self.bounds.clear();
                return;
            }
            GsSink::Direct(g) => &mut **g,
        };
        if crate::gs::funnel_env() && !self.bounds.is_empty() {
            // FFX_GS_FUNNEL=1: one feed per packet (the parser keeps its state
            // between the calls; same result as the single feed).
            let bounds = std::mem::take(&mut self.bounds);
            for (i, &(start, seq)) in bounds.iter().enumerate() {
                let end = bounds.get(i + 1).map_or(self.pending.len(), |b| b.0);
                crate::gs::funnel_set_seq(seq);
                gs.feed(&self.pending[start..end], 1);
            }
            crate::gs::funnel_set_seq(0);
        } else {
            gs.feed(&self.pending, 1);
        }
        gs.maybe_dump();
        self.pending.clear();
    }
}

impl Ctx {
    /// Sound resume fixes (end of RPCs deferred without DMAC5 handler,
    /// acknowledgement of the sound command queue): ALWAYS active. They are
    /// necessary for any resume without IOP state (PCSX2 state or snapshot);
    /// a cold start does not trigger them (DMAC5 handler present).
    fn p2s_resume(&self) -> bool {
        true
    }

    pub fn new() -> Self {
        crate::prof::init();
        // EE counters (FFX_EE_STATS): inert without the variable.
        crate::ee_stats::init();
        // Freeze probe: starts the watch thread and arms the atomic hooks
        // only if FFX_GUARD=<seconds> is set.
        crate::guard::init();
        // Angle normalization guard (FFX_ANGLE_FIX=1 only).
        crate::anglefix::init();
        // Original probe of the aberrant angles (FFX_ANGLE_TRACE=1 only).
        crate::angletrace::init();
        // Trace of the last write of f21 (FFX_F21_TRACE=1 only).
        crate::f21trace::init();
        let mut abi = game_abi::Ctx::new(&abi_ops::OPS, vec![0u8; RAM_SIZE + 0x4000]);
        // VF0 is wired to (0,0,0,1): it is never written (vu.rs, lqc2, qmtc2).
        abi.mem_fast_lim = if std::env::var_os("FFX_RAMWATCH").is_some()
            || std::env::var_os("FFX_WATCH").is_some()
            || std::env::var_os("FFX_TRACE").is_some()
            || std::env::var_os("FFX_TRACE_FROM_PC").is_some()
            || std::env::var("FFX_OPT_MEM").map(|v| v == "0").unwrap_or(false)
        {
            0
        } else {
            MEM_FAST_LIM
        };
        abi.vf = {
            let mut vf = [[0.0; 4]; 32];
            vf[0] = [0.0, 0.0, 0.0, 1.0];
            vf
        };
        abi.vu_r = 0x3f80_0000;
        let mut c = Ctx {
            abi,
            opt_vu: std::env::var("FFX_OPT_VU").map(|v| v != "0").unwrap_or(true),
            spr_sep: std::env::var("FFX_SPR_SEP").map(|v| v == "1").unwrap_or(false),
            spr_dma: std::env::var("FFX_SPR_DMA").map(|v| v == "1").unwrap_or(false),
            vif1_fifo_on: std::env::var("FFX_VIF1_FIFO").map(|v| v == "1").unwrap_or(false),
            vif1_fifo_words: 0,
            io: Default::default(),
            calls: 0,
            syscalls: 0,
            syscall_counts: Default::default(),
            unimplemented: 0,
            last_unimplemented: 0,
            last_syscall: 0,
            heap_base: 0,
            heap_end: DEFAULT_HEAP_END,
            next_sema: 1,
            semas: crate::fxhash::FxHashMap::default(),
            sema_lowest: std::env::var("FFX_SEMA_LOWEST").map(|v| v == "1").unwrap_or(false),
            sema_ids_in_use: std::collections::BTreeSet::new(),
            ee_stats_pc_prec: 0,
            ee_stats_len_prec: 0,
            ee_stats_category: crate::ee_stats::CAT_RECOMP,
            ee_stats_last_ns: 0,
            hist_on: std::env::var_os("FFX_HIST").is_some()
                || std::env::var_os("FFX_PC_WATCH").is_some()
                || std::env::var_os("FFX_HIST_SNAP_PC").is_some()
                || std::env::var_os("FFX_TRACE_FROM_PC").is_some(),
            pc_hist: std::collections::HashMap::new(),
            trace: false,
            call_fn: None,
            native_calls: 0,
            dispatch_cache: Box::new([CallResolved { address_value: u32::MAX, native: false, f: Body::Native(|_| {}) }; CACHE_CALLS]),
            threads: crate::fxhash::FxHashMap::default(),
            pending_threads: std::collections::VecDeque::new(),
            slice_entry_sp: None,
            slice_expired: false,
            slice_extra: 0,
            slice_grace_cap: 0,
            dmac_handlers: [None; 12],
            dmac_enabled_mask: 0,
            sif_dma_pending_events: 0,
            sif_end_deferred: None,
            sif_end_ready: Vec::new(),
            irq_depth: 0,
            deci2_next: 1,
            deci2_socks: crate::fxhash::FxHashMap::default(),
            deci2_pending: Default::default(),
            sif_dma_gen: 0,
            sif_last_send: 0,
            sif_regs: Default::default(),
            sif_log_left: 4000,
            watch_left: std::cell::Cell::new(2000),
            full_log_left: 500,
            write_watch_left: 2000,
            watch_addr: std::env::var("FFX_WATCH")
                .ok()
                .and_then(|v| u32::from_str_radix(v.trim_start_matches("0x"), 16).ok()),
            watch_len: std::env::var("FFX_WATCH_LEN")
                .ok()
                .and_then(|v| u32::from_str_radix(v.trim_start_matches("0x"), 16).ok())
                .unwrap_or(8),
            cd_pause_finished: false,
            cd_vbl_deliver: std::env::var("FFX_CD_VBL").map(|v| v == "1").unwrap_or(false),
            iso: None,
            iop_lle: None,
            iop_task: Default::default(),
            gs: crate::gs::Gs::new(),
            mtgs: Default::default(),
            vu: Box::new(crate::mtvu::SeenState::default()),
            dma: crate::dmac::State::default(),
            mfifo_on: std::env::var_os("FFX_MFIFO").is_some(),
            mfifo_vif1_active: false,
            mfifo_tadr: 0,
            vif1_chain: None,
            intc_handlers: [None; 16],
            vblank_period: std::env::var("FFX_VBLANK_BLOCKS").ok().and_then(|v| v.parse().ok()).unwrap_or(0),
            vblank_blocks: 0,
            vblank_frames: 0,
            sema_wait_counts: Default::default(),
            sema_signal_counts: Default::default(),
            rpc_log: std::env::var_os("FFX_RPC_LOG").is_some(),
            rpc_counts: std::collections::HashMap::new(),
            sched_mode: std::env::var("FFX_SCHED_FIX").ok().and_then(|v| v.parse().ok()).unwrap_or(0),
            kt: Default::default(),
            sema_waiters: Default::default(),
            sema_watch: std::env::var("FFX_SEMA_WATCH").ok().and_then(|v| v.parse().ok()),
            sema_watch_left: 60,
            slice_yielded: false,
            slice_left_at_yield: 0,
            sema_block_timeouts: 0,
            gs_priv: std::collections::HashMap::new(),
            pc_watch: std::env::var("FFX_PC_WATCH").ok().map(|v| v.split(',').filter_map(|x| u32::from_str_radix(x.trim().trim_start_matches("0x"), 16).ok()).collect()).unwrap_or_default(),
            hist_snap_pc: std::env::var("FFX_HIST_SNAP_PC").ok().and_then(|v| u32::from_str_radix(v.trim().trim_start_matches("0x"), 16).ok()),
            trace_from_pc: std::env::var("FFX_TRACE_FROM_PC").ok().and_then(|v| u32::from_str_radix(v.trim().trim_start_matches("0x"), 16).ok()),
            vif_stream: std::env::var("FFX_VIF1_STREAM").map(|v| v == "1").unwrap_or(false),
            opt_tick: std::env::var("FFX_OPT_TICK").map(|v| v != "0").unwrap_or(true),
            opt_mmi: std::env::var("FFX_OPT_MMI").map(|v| v != "0").unwrap_or(true),
            vo_probe: *envflag::VOPROBE,
            mmi_probe: *envflag::MMIPROBE,
            mmi_direct: ee_fast_active() && !*envflag::MMIPROBE,
            ee_fast: ee_fast_active() && !(std::env::var_os("FFX_RAMWATCH").is_some()
                || std::env::var_os("FFX_WATCH").is_some()
                || std::env::var_os("FFX_TRACE").is_some()
                || std::env::var_os("FFX_TRACE_FROM_PC").is_some()
                || std::env::var("FFX_OPT_MEM").map(|v| v == "0").unwrap_or(false)),
        };
        c.maj_tick_fast();
        c
    }

    /// Recomputes `tick_fast`: true when no per-block hook is armed
    /// (no probe, no trace, no simulated VBlank, no staggered VIF1 transfer,
    /// no timer). The callers are the rare places that change one of these
    /// states (`Ctx::new`, `trace = true` by FFX_TRACE_FROM_PC, `cd_read_done`,
    /// loading of a snapshot, start of a VIF1 chain).
    #[inline]
    pub fn maj_tick_fast(&mut self) {
        self.tick_fast = self.opt_tick
            && !crate::ee_stats::active_value()
            && !crate::prof::on()
            && !self.hist_on
            && !self.trace
            // FFX_EE5: a pending CD read no longer forces the slow path;
            // its only useful PCs are handled by `pc_special_cd`.
            && (!self.cd_read_done || ee5_active())
            && self.vblank_period == 0
            // o_ee: the VBlank safety net (snapshot) is counted in the fast path.
            && (self.vbl_guard == 0 || crate::oee_on())
            && !self.vif_stream
            && !*envflag::PC_PROBES;
    }

    // ---------------------------------------------------------------- memory

    #[inline]
    fn idx(&self, a: u32) -> usize {
        if self.spr_sep && (a & 0xFFFF_C000) == 0x7000_0000 {
            return RAM_SIZE + (a as usize & 0x3FFF);
        }
        (a as usize) & (RAM_SIZE - 1)
    }

    /// Index of the k-th byte of a multi-byte access starting at `i` (result
    /// of `idx`). In main RAM we loop over 32 MB; in the separate zone of the
    /// scratchpad (FFX_SPR_SEP=1) we stay in that zone (otherwise bytes 1..15
    /// fell back on the low RAM, a defect of the first version of SPR_SEP).
    /// EE hardware registers (0x10000000..0x1000ffff). They are separate from the
    /// RDRAM: without this, a `writel` on a DMA register overwrote the low RAM
    /// and the "busy" bit stayed armed, blocking the wait loops.
    #[inline]
    fn is_io(a: u32) -> bool {
        (0x1000_0000..0x1001_0000).contains(&a)
    }

    /// Access to a VIF1/VU1 register visible to the game (STAT, FBRST, ITOP/TOP,
    /// VIF1 FIFO 0x10005000). This state belongs to the GS thread as soon as
    /// `FFX_MTVU` is active: any read must be preceded by a `gs_sync()`.
    #[inline]
    fn is_vif1(a: u32) -> bool {
        (0x1000_3c00..0x1000_4000).contains(&a) || (0x1000_5000..0x1000_6000).contains(&a)
    }

    /// Privileged GS registers (PMODE, SMODE2, DISPFB, DISPLAY, BGCOLOR,
    /// CSR, IMR, BUSDIR, SIGLBLID), mapped at 0x12000000-0x12001FFF.
    #[inline]
    fn is_gs_priv(a: u32) -> bool {
        (0x1200_0000..0x1200_2000).contains(&a)
    }

    /// Read of a privileged GS register. CSR (0x12001000): empty FIFO
    /// (bits 14-15 = 01), VSINT/HSINT/FINISH raised, FIELD (bit 13) alternates at
    /// each VBlank (even/odd frame), NFIELD = !FIELD, REV/ID = 0x1b/0x55.
    fn gs_priv_read(&self, a: u32) -> u64 {
        let key = a & !7;
        if key == 0x1200_1000 {
            let field = (self.vblank_frames & 1) as u64;
            let nfield = field ^ 1;
            let imr_like = 0x551b_0000u64; // REV=0x1b, ID=0x55 (as PCSX2)
            return imr_like | 0x4000 | (field << 13) | (nfield << 12) | 0x000e;
        }
        self.gs_priv.get(&key).copied().unwrap_or(0)
    }

    /// Sends quadwords to the GS: GS thread queue (FFX_MTGS=1) or direct call.
    pub fn gs_feed(&mut self, qw: Vec<u128>, path: u8) {
        if active_engine() {
            return;
        }
        if let Some(m) = self.mtgs_for_seen() {
            m.feed(qw, path);
        } else {
            // `FFX_EE_STATS` partition: in direct mode (without queue), the feed
            // parses the GIF on the EE thread = front work, tagged as such;
            // the time of the call (without the variable: a single read).
            let category_prec = self.ee_stats_category;
            self.ee_stats_pose_category(crate::ee_stats::CAT_FRONT);
            self.gs.feed(&qw, path);
            self.gs.maybe_dump();
            self.ee_stats_pose_category(category_prec);
        }
    }

    /// Waits until the GS thread has processed all the packets (no effect without FFX_MTGS).
    /// **Catch-up**: also empties the current frame (see `mtgs::Mtgs::sync`).
    #[track_caller]
    #[inline]
    pub fn gs_sync(&self) {
        if let Some(m) = self.mtgs.0.as_ref() {
            m.sync();
        }
    }

    /// Start of VBlank: waits for the end of the GS work of the PREVIOUS frame
    /// (barrier deferred by one frame, see `mtgs.rs`), without waiting for the
    /// current frame. After this call the queue is empty: `Ctx::gs` and `Ctx::vu` can
    /// be read by the main thread during the rest of the VBlank.
    /// `FFX_MTGS_LAG=0`: full flush, as before.
    #[track_caller]
    #[inline]
    pub fn gs_vbl_start(&self) {
        if let Some(m) = self.mtgs.0.as_ref() {
            if crate::mtgs::lag() {
                m.barrier_wait_for();
            } else {
                m.sync();
            }
        }
    }

    /// End of VBlank: posts the barrier that will be waited for at the next VBlank (instead
    /// of waiting for all the GS work of the current frame).
    #[inline]
    pub fn gs_vbl_end(&self) {
        if let Some(m) = self.mtgs.0.as_ref() {
            if crate::mtgs::lag() {
                m.barrier_put();
            } else {
                m.sync();
            }
        }
    }

    fn gs_priv_write(&mut self, a: u32, v: u64) {
        // The game writes PMODE/SMODE2/DISPFB/DISPLAY/BGCOLOR ~5 times per image.
        // These registers do NOT belong to the GS thread: they live in
        // `Ctx::gs_priv` (main thread), are read only at VBlank (or by
        // a state save, which already synchronizes) and the worker never
        // touches them. The original `gs_sync()` was therefore only a queue flush
        // in the middle of game code (~5 per image): it remains only for the
        // `FFX_EXP_DISPFB` mode, the only case where the write touches `Ctx::gs`.
        static EXP: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
        let exp = *EXP.get_or_init(|| {
            std::env::var("FFX_EXP_DISPFB").map(|v| v == "1").unwrap_or(false)
        });
        if exp {
            self.gs_sync();
        }
        let key = a & !7;
        if key == 0x1200_1000 {
            // CSR: "write 1 to clear" interrupt bits, no stored state.
            return;
        }
        self.gs_priv.insert(key, v);
        crate::gs_record::on_priv(key, v);
        // Journal of the display registers (first 4 writes per register).
        if matches!(key, 0x1200_0000 | 0x1200_0010 | 0x1200_0020 | 0x1200_0070 | 0x1200_0080 | 0x1200_0090 | 0x1200_00a0 | 0x1200_00e0) {
            static CNT: std::sync::Mutex<[u8; 16]> = std::sync::Mutex::new([0; 16]);
            let slot = ((key - 0x1200_0000) >> 4) as usize & 15;
            let mut c = CNT.lock().unwrap();
            if c[slot] < 4 {
                c[slot] += 1;
                eprintln!("GS-PRIV 0x{key:08x} <- 0x{v:x} vbl={}", self.vblank_frames);
            }
        }
        static EXP_DISPFB: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
        if *EXP_DISPFB.get_or_init(|| std::env::var("FFX_EXP_DISPFB").map(|v| v == "1").unwrap_or(false)) {
            let r = |k: u32| self.gs_priv.get(&k).copied().unwrap_or(0);
            self.gs.exp_disp = Some((r(0x1200_0000), r(0x1200_0070), r(0x1200_0090)));
        }
    }

    /// Immediately acknowledges a DMA start: the transfer is considered
    /// finished, so the STR/BUSY bit (0x100) of the CHCR drops back to zero.
    fn io_write(&mut self, a: u32, v: u32) {
        let key = a & !3;
        if Self::is_vif1(a) && crate::mtvu::sync_io() {
            // VIF1/VU1 register (FBRST, STAT, VIF1 FIFO): first bring the
            // VIF1/VU1 state up to date (GS thread, FFX_MTVU). The FIFO 0x10005000
            // then stacks its words into the same queue, in order.
            self.gs_sync();
        }
        // New DMAC (FFX_DMAC2, active by default): global registers
        // (D_CTRL/D_STAT/D_RBOR/D_RBSR...) and channel registers handled by
        // the faithful state machine (dmac.rs). The old path below
        // remains available with FFX_DMAC2=0.
        if crate::dmac::active_value() && (0x1000_8000..0x1000_e070).contains(&key) && self.dma2_write(key, v) {
            return;
        }
        // INTC_STAT (0x1000F000): the game acknowledges by writing the bits to
        // clear; the bits raised by the DMA/VIF leave with them.
        if key == 0x1000_f000 {
            self.dma.intc &= !v;
        }
        // FBRST (0x10003C10) bit 3 = STC: lifts the VIF1 stop and restarts the
        // DMA channel 1 where it had stopped (vif.cpp `write`, dmac::resume).
        if crate::dmac::active_value() && key == 0x1000_3c10 && v & 8 != 0 {
            self.dma2_stc();
        }
        let mut val = v;
        const DMA_BASES: [u32; 10] = [
            0x1000_8000,
            0x1000_9000,
            0x1000_a000,
            0x1000_b000,
            0x1000_b400,
            0x1000_c000,
            0x1000_c400,
            0x1000_c800,
            0x1000_d000,
            0x1000_d400,
        ];
        let start = DMA_BASES.contains(&key) && (val & 0x100) != 0;
        if DMA_BASES.contains(&key) {
            val &= !0x100;
        }
        self.io.insert(key, val);
        let _rwg = rw_ctx_enter(|| {
            start.then(|| {
                format!(
                    "DMA base=0x{key:08x} chcr=0x{val:08x} mode={} madr=0x{:08x} sadr=0x{:08x} qwc={} tadr=0x{:08x}",
                    (val >> 2) & 3,
                    self.io.get(&(key + 0x10)).copied().unwrap_or(0),
                    self.io.get(&(key + 0x80)).copied().unwrap_or(0),
                    self.io.get(&(key + 0x20)).copied().unwrap_or(0),
                    self.io.get(&(key + 0x30)).copied().unwrap_or(0)
                )
            })
        });
        // FBRST (0x10005010) bit 0 = STC: restarts a VIF1 stopped by an I bit.
        // Any write into the VIF1 registers also lifts the stop: the delivery
        // of the VIF1 interrupt to the game is not yet emulated, a stop without
        // resume would block the game (measurement: blocking at vbl 10332).
        if (0x1000_5000..=0x1000_5010).contains(&key) {
            if let Some(ch) = self.vif1_chain.as_mut() {
                ch.stall = false;
                ch.i_pending = false;
                if *envflag::VIF_TAGS {
                    eprintln!("VIF-CHAIN STC vbl={} t=0x{:08x}", self.vblank_frames, ch.t);
                }
            }
        }
        // VIF1_FIFO (0x10005000): VIF1 packets written directly by the CPU
        // (short MPG/MSCAL/UNPACK). Not routed, they fell into `io` and
        // were lost: the VU1 micro-memory stayed at zero.
        if key == 0x1000_5000 {
            self.vif1_fifo_words += 1;
            if self.vif1_fifo_words <= 40 && *envflag::VIF1_REG {
                eprintln!("VIF1-FIFO <- 0x{val:08x} pc=0x{:08x}", self.pc);
            }
            if self.vif1_fifo_on {
                self.vif1_push_words(&[val]);
            }
            return;
        }
        // Channel 2 (GIF): start = real transfer to the GS.
        if start && key == 0x1000_a000 {
            self.gif_dma();
        }
        if start && key == 0x1000_9000 {
            if self.mfifo_on && self.mfifo_mode() && (val >> 2) & 3 == 1 {
                // MFIFO: VIF1 reads the ring as the fromSPR writes come in.
                self.mfifo_vif1_active = true;
                self.mfifo_tadr = self.io.get(&0x1000_9030).copied().unwrap_or(0);
                self.mfifo_drain();
            } else {
                self.vif1_dma();
            }
        }
        if start && key == 0x1000_d000 && (self.mfifo_on || self.spr_dma) {
            self.from_spr_dma();
        }
        if start && key == 0x1000_d400 && self.spr_dma {
            self.to_spr_dma(val);
        }
        if start {
            use std::sync::atomic::{AtomicU32, Ordering};
            static STARTS: [AtomicU32; 10] = [const { AtomicU32::new(0) }; 10];
            let idx = DMA_BASES.iter().position(|&b| b == key).unwrap_or(0);
            let n = STARTS[idx].fetch_add(1, Ordering::Relaxed);
            if n < 3 || n % 5000 == 0 {
                let madr = self.io.get(&(key + 0x10)).copied().unwrap_or(0);
                let qwc = self.io.get(&(key + 0x20)).copied().unwrap_or(0);
                let tadr = self.io.get(&(key + 0x30)).copied().unwrap_or(0);
                eprintln!("DMA-START base=0x{key:08x} chcr=0x{val:08x} madr=0x{madr:08x} qwc={qwc} tadr=0x{tadr:08x} (#{n})");
            }
        }
    }

    /// D_CTRL.MFD == 2 : MFIFO vers VIF1.
    fn mfifo_mode(&self) -> bool {
        (self.io.get(&0x1000_e000).copied().unwrap_or(0) >> 2) & 3 == 2
    }

    /// Address brought back into the MFIFO ring (RBOR | (a & RBSR)).
    fn mfifo_wrap(&self, a: u32) -> u32 {
        let rbor = self.io.get(&0x1000_e050).copied().unwrap_or(0);
        let rbsr = self.io.get(&0x1000_e040).copied().unwrap_or(0);
        rbor | (a & rbsr)
    }

    /// fromSPR DMA (channel 8, normal mode): scratchpad (RAM 0..0x4000 alias)
    /// -> MADR; in MFIFO, MADR loops in the ring. Then VIF1 drain.
    fn from_spr_dma(&mut self) {
        let _p = crate::prof::span(crate::prof::DMA);
        let qwc = self.io.get(&0x1000_d020).copied().unwrap_or(0) & 0xffff;
        let mut madr = self.io.get(&0x1000_d010).copied().unwrap_or(0);
        let mut sadr = self.io.get(&0x1000_d080).copied().unwrap_or(0) & 0x3ff0;
        let mf = self.mfifo_mode();
        for _ in 0..qwc {
            let v = self.rq(if self.spr_sep { 0x7000_0000 | sadr } else { sadr });
            let dst = if mf { self.mfifo_wrap(madr) } else { madr };
            self.wq(dst, v);
            madr = if mf { self.mfifo_wrap(madr.wrapping_add(16)) } else { madr.wrapping_add(16) };
            sadr = (sadr + 16) & 0x3ff0;
        }
        self.io.insert(0x1000_d010, madr);
        self.io.insert(0x1000_d020, 0);
        self.io.insert(0x1000_d080, sadr);
        if mf {
            self.mfifo_drain();
        }
    }

    /// toSPR DMA (channel 9, 0x1000D400): RAM (MADR, or source chain from
    /// TADR) -> scratchpad at SADR (0x1000D480). FFX_SPR_DMA=1 only.
    /// It is through this channel that FUN_001238c8 receives its input list at
    /// 0x70001C00 (section 28.41): without the copy, the loop 0x123968 never exits.
    fn to_spr_dma(&mut self, chcr: u32) {
        let _p = crate::prof::span(crate::prof::DMA);
        let qw = self.dma_gather(0x1000_d400);
        let mut sadr = self.io.get(&0x1000_d480).copied().unwrap_or(0) & 0x3ff0;
        let sadr0 = sadr;
        for v in &qw {
            self.wq(0x7000_0000 | sadr, *v);
            sadr = (sadr + 16) & 0x3ff0;
        }
        let madr = self.io.get(&0x1000_d410).copied().unwrap_or(0);
        let qwc = self.io.get(&0x1000_d420).copied().unwrap_or(0) & 0xffff;
        if (chcr >> 2) & 3 == 0 {
            self.io.insert(0x1000_d410, madr.wrapping_add(16 * qwc));
        }
        self.io.insert(0x1000_d420, 0);
        self.io.insert(0x1000_d480, sadr);
        if self.trace || *envflag::SPR_LOG {
            use std::sync::atomic::{AtomicU32, Ordering};
            static N: AtomicU32 = AtomicU32::new(0);
            let n = N.fetch_add(1, Ordering::Relaxed);
            if n < 16 || n % 1000 == 0 {
                let head: Vec<String> = qw.iter().take(4).map(|q| format!("{q:032x}")).collect();
                eprintln!(
                    "TOSPR #{n} mode={} madr=0x{madr:08x} qwc={qwc} sadr=0x{sadr0:04x} copies={} pc=0x{:08x} head={}",
                    (chcr >> 2) & 3,
                    qw.len(),
                    self.pc,
                    head.join(" ")
                );
            }
        }
    }

    /// Consumes the complete packets of the MFIFO ring (TADR -> D8_MADR) towards VIF1.
    fn mfifo_drain(&mut self) {
        let _p = crate::prof::span(crate::prof::DMA);
        if !self.mfifo_vif1_active {
            return;
        }
        let rbsr = self.io.get(&0x1000_e040).copied().unwrap_or(0);
        let ring = rbsr.wrapping_add(16);
        let mut words: Vec<u32> = Vec::new();
        for _ in 0..1_000_000u32 {
            let tail = self.io.get(&0x1000_d010).copied().unwrap_or(0);
            let t = self.mfifo_tadr;
            let avail = tail.wrapping_sub(t) & rbsr.wrapping_add(15) & !15;
            let avail = if ring == 0 { 0 } else { avail % ring };
            if avail < 16 {
                break;
            }
            let tag = self.rq(t);
            let lo = tag as u64;
            let n = (lo & 0xffff) as u32;
            let id = ((lo >> 28) & 7) as u8;
            let addr = ((lo >> 32) as u32) & 0x7fff_fff0;
            let ext = matches!(id, 0 | 3 | 4); // REFE/REF/REFS: data outside the ring
            if !ext && avail < 16 + 16 * n {
                break;
            }
            // The TTE is 0 at FFX (CHCR 0x1c5: TTE=0); only the data passes.
            let (src, next, end) = match id {
                0 => (addr, t.wrapping_add(16), true),
                1 => (t.wrapping_add(16), t.wrapping_add(16 + 16 * n), false),
                2 => (t.wrapping_add(16), addr, false),
                3 | 4 => (addr, t.wrapping_add(16), false),
                7 => (t.wrapping_add(16), t.wrapping_add(16 + 16 * n), true),
                _ => (t.wrapping_add(16), t.wrapping_add(16 + 16 * n), false),
            };
            for k in 0..n {
                let a = src.wrapping_add(16 * k);
                let a = if ext { a } else { self.mfifo_wrap(a) };
                let q = self.rq(a);
                for j in 0..4 {
                    words.push((q >> (32 * j)) as u32);
                }
            }
            self.mfifo_tadr = self.mfifo_wrap(next);
            self.io.insert(0x1000_9030, self.mfifo_tadr);
            if end {
                self.mfifo_vif1_active = false;
                break;
            }
        }
        if !words.is_empty() {
            self.vif1_push(words);
        }
    }

    /// Reads the quadwords of a DMA channel (normal mode or chain with CALL/RET).
    /// DMA address (MADR/TADR/tag ADDR) -> memory address. Bit 31 (SPR)
    /// designates the scratchpad: it is brought back to 0x70000000 (identical to the old
    /// fallback `& (RAM_SIZE-1)` in aliased mode, needed with FFX_SPR_SEP=1).
    #[inline]
    fn dma_addr(a: u32) -> u32 {
        if a & 0x8000_0000 != 0 {
            0x7000_0000 | (a & 0x3fff)
        } else {
            a
        }
    }

    /// DMA collection of the VIF channel (0x1000_9000) in 32-bit words, respecting
    /// the TTE bit (CHCR bit 6): the high half of each DMA tag (words 2 and 3)
    /// is then sent to the VIF as two commands BEFORE the data of the tag.
    fn dma_gather_vif(&self, base: u32) -> Vec<u32> {
        let _p = crate::prof::span(crate::prof::DMA);
        let chcr = self.io.get(&base).copied().unwrap_or(0);
        let mode = (chcr >> 2) & 3;
        let tte = (chcr >> 6) & 1 != 0;
        {
            use std::sync::atomic::{AtomicU32, Ordering};
            static NV: AtomicU32 = AtomicU32::new(0);
            let k = NV.fetch_add(1, Ordering::Relaxed);
            if k < 3 {
                eprintln!("VIF-DMA chunk chcr=0x{chcr:08x} mode={mode} tte={} base=0x{base:08x}", tte as u8);
            }
        }
        let qwc = self.io.get(&(base + 0x20)).copied().unwrap_or(0);
        let tadr = Self::dma_addr(self.io.get(&(base + 0x30)).copied().unwrap_or(0));
        let madr = Self::dma_addr(self.io.get(&(base + 0x10)).copied().unwrap_or(0));
        let mut out: Vec<u32> = Vec::new();
        let push_quad = |out: &mut Vec<u32>, q: u128| {
            for k in 0..4 {
                out.push((q >> (32 * k)) as u32);
            }
        };
        if mode != 1 && mode != 0 {
            // non-chain modes: no tag to interpret
            let qw = self.dma_gather(base);
            for q in qw {
                push_quad(&mut out, q);
            }
            return out;
        }
        if mode == 0 {
            if crate::dmaj::on(self.vblank_frames) {
                let mut b: Vec<u8> = Vec::with_capacity(16 * qwc as usize);
                self.rq_each(madr, qwc as usize, |q| b.extend_from_slice(&q.to_le_bytes()));
                crate::dmaj::seg(self.vblank_frames, 0, 8, qwc as u32, madr, 0, 0, &b);
            }
            crate::mattrace::seg_note(0, qwc as usize * 4, madr);
            self.rq_each(madr, qwc as usize, |q| push_quad(&mut out, q));
            return out;
        }
        let mut t = tadr;
        let mut stack: Vec<u32> = Vec::new();
        for _ in 0..1_000_000u32 {
            let tag = self.rq(t);
            let lo = tag as u64;
            let hi = (tag >> 64) as u64;
            let n = (lo & 0xffff) as u32;
            let id = ((lo >> 28) & 7) as u8;
            let addr = Self::dma_addr((lo >> 32) as u32);
            let data = t.wrapping_add(16);
            if tte {
                // words 2 and 3 of the tag = two VIF commands (ID 0x1ff = also for all)
                out.push(hi as u32);
                out.push((hi >> 32) as u32);
            }
            let (src, next, end) = match id {
                0 => (addr, Some(t.wrapping_add(16)), true),
                1 => (data, Some(data.wrapping_add(16 * n)), false),
                2 => (data, Some(addr), false),
                3 | 4 => (addr, Some(t.wrapping_add(16)), false),
                5 => {
                    stack.push(data.wrapping_add(16 * n));
                    (data, Some(addr), false)
                }
                6 => (data, stack.pop(), false),
                7 => (data, None, true),
                _ => (data, Some(data.wrapping_add(16 * n)), false),
            };
            if *envflag::VIF_TAGS {
                eprintln!(
                    "VIF-TAG out={} tadr=0x{t:08x} id={id} qwc={n} adr=0x{addr:08x} src=0x{src:08x} tte={} hi={hi:016x}",
                    out.len(),
                    tte as u8
                );
            }
            if *WATCH_DMA {
                for &(lo_a, hi_a, name_value) in &[
                    (0x5ff5d0u32, 0x5ff6d0u32, "CONSTANTS"),
                    (0x5ffc90u32, 0x5ffd00u32, "MATRIX"),
                ] {
                    let end_value = src.wrapping_add(16u32.wrapping_mul(n));
                    if src <= hi_a && end_value >= lo_a {
                        eprintln!(
                            "DMA-WATCH {name_value} TADR=0x{t:08x} ID={id} QWC={n} ADDR=0x{src:08x} tte={}",
                            tte as u8
                        );
                    }
                }
            }
            if crate::dmaj::on(self.vblank_frames) {
                let mut b: Vec<u8> = Vec::with_capacity(16 * n as usize);
                self.rq_each(src, n as usize, |q| b.extend_from_slice(&q.to_le_bytes()));
                crate::dmaj::seg(self.vblank_frames, t, id as u32, n, src, addr, hi, &b);
            }
            crate::mattrace::seg_note(out.len(), n as usize * 4, src);
            self.rq_each(src, n as usize, |q| push_quad(&mut out, q));
            if end {
                break;
            }
            match next {
                Some(nx) if nx != t => t = nx,
                _ => break,
            }
        }
        out
    }

    /// Copies up to `budget` words of the current VIF1 chain, by **re-reading the
    /// RDRAM now**: the game may have written the rest of the chain since
    /// the start of the channel (which it does at vbl 10 332 for 0x00800550).
    /// Gives back control when the budget is exhausted, the chain is finished, or VIF stop (I bit).
    fn vif1_chain_pump(&mut self, budget: usize) {
        let Some(mut ch) = self.vif1_chain.take() else { return };
        let _p = crate::prof::span(crate::prof::DMA);
        // Stop on I bit: the VIF only lifts it up to FBRST.STC on the
        // hardware. Failing to deliver the VIF1 interrupt to the game, we resume at the
        // next slice (otherwise the game blocks: measured at vbl 10332).
        if ch.stall {
            ch.stall = false;
            ch.i_pending = false;
            if *envflag::VIF_TAGS {
                eprintln!("VIF-CHAIN stop bit I raised vbl={} t=0x{:08x}", self.vblank_frames, ch.t);
            }
        }
        let mut out: Vec<u32> = Vec::new();
        let mut spent = 0usize;
        while spent < budget && !ch.done && !ch.stall {
            let tag = self.rq(ch.t);
            let lo = tag as u64;
            let hi = (tag >> 64) as u64;
            let n = (lo & 0xffff) as u32;
            let id = ((lo >> 28) & 7) as u8;
            let irq = (lo >> 31) & 1 != 0;
            let addr = Self::dma_addr((lo >> 32) as u32);
            let data = ch.t.wrapping_add(16);
            if ch.tte {
                // words 2 and 3 of the tag = two VIF commands, BEFORE the data
                let (w2, w3) = (hi as u32, (hi >> 32) as u32);
                Self::vif_word(&mut ch, w2, &mut out);
                Self::vif_word(&mut ch, w3, &mut out);
                spent += 2;
            }
            let (src, next, end) = match id {
                0 => (addr, Some(ch.t.wrapping_add(16)), true),          // REFE
                1 => (data, Some(data.wrapping_add(16 * n)), false),     // CNT
                2 => (data, Some(addr), false),                          // NEXT
                3 | 4 => (addr, Some(ch.t.wrapping_add(16)), false),     // REF / REFS
                5 => {                                                   // CALL
                    ch.stack.push(data.wrapping_add(16 * n));
                    (data, Some(addr), false)
                }
                6 => (data, ch.stack.pop(), false),                      // RET
                7 => (data, Some(data.wrapping_add(16 * n)), true),      // END
                _ => (data, Some(data.wrapping_add(16 * n)), false),
            };
            if crate::dmaj::on(self.vblank_frames) {
                let mut b: Vec<u8> = Vec::with_capacity(16 * n as usize);
                self.rq_each(src, n as usize, |q| b.extend_from_slice(&q.to_le_bytes()));
                crate::dmaj::seg(self.vblank_frames, ch.t, id as u32, n, src, addr, hi, &b);
            }
            crate::mattrace::seg_note(out.len(), n as usize * 4, src);
            if *envflag::VIF_TAGS {
                eprintln!(
                    "VIF-TAG vbl={} out={} tadr=0x{:08x} id={id} qwc={n} adr=0x{addr:08x} irq={}",
                    self.vblank_frames,
                    out.len(),
                    ch.t,
                    irq as u8
                );
            }
            for k in 0..n {
                let q = self.rq(src.wrapping_add(16 * k));
                for j in 0..4 {
                    Self::vif_word(&mut ch, (q >> (32 * j)) as u32, &mut out);
                }
            }
            spent += 4 * n as usize;
            if end || next.is_none() {
                ch.done = true;
            }
            if let Some(nx) = next {
                ch.t = nx;
            } else {
                ch.done = true;
            }
            self.io.insert(0x1000_9030, ch.t); // TADR follows the cursor, as the hardware does
            if ch.done {
                // End of chain: the channel returns to rest (STR bit cleared). The
                // TIE/tag IRQ triggers nothing here: the game installs no
                // DMAC handler (no `DMAC-REG` line in the logs).
                let chcr = self.io.get(&0x1000_9000).copied().unwrap_or(0);
                self.io.insert(0x1000_9000, chcr & !0x100);
                if *envflag::VIF_TAGS {
                    eprintln!("VIF-CHAIN end vbl={} words_pushed={}", self.vblank_frames, out.len());
                }
            }
        }
        if ch.stall && *envflag::VIF_TAGS {
            eprintln!("VIF-CHAIN stop (bit I) vbl={} t=0x{:08x}", self.vblank_frames, ch.t);
        }
        if !out.is_empty() {
            self.vif1_push(out);
        }
        if !ch.done {
            self.vif1_chain = Some(ch);
        }
    }

    /// Follows the VIF decoder during the copy: length of the payload in progress
    /// (`need`) and I bit (bit 31) = VIF stop until FBRST.STC.
    /// Same lengths as `vif.rs` (`payload_words`/`unpack_words`).
    fn vif_word(ch: &mut VifChain, w: u32, out: &mut Vec<u32>) {
        out.push(w);
        if ch.need > 0 {
            ch.need -= 1;
            if ch.need == 0 && ch.i_pending {
                ch.stall = true;
            }
            return;
        }
        let cmd = (w >> 24) & 0x7f;
        let num = (w >> 16) & 0xff;
        let imm = w & 0xffff;
        if cmd == 0x01 {
            ch.cl = imm & 0xff;
            ch.wl = (imm >> 8) & 0xff;
        }
        // I bit only on a *known* VIF code: in a raw data zone (tags without DIRECT
        // in front, cf. vu1fou), an arbitrary word has bit 31 one time in two and would
        // cause a phantom stop (measured: game blocked at vbl 10332 on tag 1).
        let known = matches!(
            cmd,
            0x00..=0x07 | 0x10 | 0x11 | 0x13 | 0x14 | 0x15 | 0x17 | 0x20 | 0x30 | 0x31 | 0x4a | 0x50 | 0x51 | 0x60..=0x7f
        );
        ch.i_pending = (w & 0x8000_0000 != 0) && known;
        ch.need = match cmd {
            0x20 => 1,
            0x30 | 0x31 => 4,
            0x4a => {
                if num == 0 {
                    512
                } else {
                    num as usize * 2
                }
            }
            0x50 | 0x51 => {
                if imm == 0 {
                    65536 * 4
                } else {
                    imm as usize * 4
                }
            }
            0x60..=0x7f => crate::vif::unpack_words(cmd, num, ch.cl, ch.wl),
            _ => 0,
        };
        if ch.need == 0 && ch.i_pending {
            ch.stall = true;
        }
    }

    fn dma_gather(&self, base: u32) -> Vec<u128> {
        let _p = crate::prof::span(crate::prof::DMA);
        let chcr = self.io.get(&base).copied().unwrap_or(0);
        let mode = (chcr >> 2) & 3;
        let madr = Self::dma_addr(self.io.get(&(base + 0x10)).copied().unwrap_or(0));
        let qwc = self.io.get(&(base + 0x20)).copied().unwrap_or(0);
        let tadr = Self::dma_addr(self.io.get(&(base + 0x30)).copied().unwrap_or(0));
        let mut out: Vec<u128> = Vec::new();
        if mode == 0 {
            self.rq_each(madr, qwc as usize, |q| out.push(q));
            return out;
        }
        let mut t = tadr;
        let mut stack: Vec<u32> = Vec::new();
        for _ in 0..1_000_000u32 {
            let tag = self.rq(t);
            let lo = tag as u64;
            let n = (lo & 0xffff) as u32;
            let id = ((lo >> 28) & 7) as u8;
            let addr = Self::dma_addr((lo >> 32) as u32);
            let data = t.wrapping_add(16);
            // (data address, number of quadwords, next TADR, end)
            let (src, next, end) = match id {
                0 => (addr, Some(t.wrapping_add(16)), true),                  // REFE
                1 => (data, Some(data.wrapping_add(16 * n)), false),          // CNT
                2 => (data, Some(addr), false),                               // NEXT
                3 | 4 => (addr, Some(t.wrapping_add(16)), false),             // REF / REFS
                5 => {                                                        // CALL
                    stack.push(data.wrapping_add(16 * n));
                    (data, Some(addr), false)
                }
                6 => (data, stack.pop(), false),                              // RET (end if the stack is empty)
                7 => (data, None, true),                                      // END
                _ => (data, Some(data.wrapping_add(16 * n)), false),
            };
            self.rq_each(src, n as usize, |q| out.push(q));
            if end {
                break;
            }
            match next {
                Some(nt) => t = nt,
                None => break,
            }
        }
        out
    }

    /// GIF DMA (channel 2): the quadwords are sent to the GS rendering.
    fn gif_dma(&mut self) {
        let qw = self.dma_gather(0x1000_a000);
        if active_engine() {
            return;
        }
        let _p = crate::prof::span(crate::prof::GS);
        crate::gs::funnel_recv(3);
        self.gs_feed(qw, 3);
    }

    /// VIF1 DMA (channel 1): 32-bit words pushed into the VIF decoder.
    ///
    /// In chain mode (and unless `FFX_VIF1_STREAM=0`), the transfer is **not**
    /// read at once: the state goes into `vif1_chain` and `vif1_chain_pump` as a copy of
    /// `FFX_VIF1_DMA_WPF` words per frame, re-reading the RDRAM each time.
    /// This is the hardware behavior: the game writes the rest of the chain
    /// during the transfer (packets copied from the scratchpad by channel 8), so
    /// an instantaneous read would see outdated tag locations.
    pub(crate) fn vif1_dma(&mut self) {
        if active_engine() {
            if let Some(reading) = READING_ENGINE.get() {
                reading(&self.ram);
            }
        }
        let chcr = self.io.get(&0x1000_9000).copied().unwrap_or(0);
        if crate::mattrace::active() || crate::mattrace::unpack_trace() {
            use std::sync::atomic::Ordering::Relaxed;
            let tadr = self.io.get(&0x1000_9030).copied().unwrap_or(0);
            let madr = self.io.get(&0x1000_9010).copied().unwrap_or(0);
            crate::mattrace::DMA_TADR.store(tadr, Relaxed);
            crate::mattrace::DMA_MADR.store(madr, Relaxed);
            // VIF1 channel 1 DMA diagnostic line: RAM source address of the block, useful
            // to match each UNPACK with its data in the snapshot.
            if crate::mattrace::unpack_trace() {
                let qwc = self.io.get(&0x1000_9020).copied().unwrap_or(0);
                eprintln!(
                    "UNPACK-DMA vbl={} chcr=0x{:08x} MADR=0x{:08x} TADR=0x{:08x} QWC={qwc} (raw 0x{madr:08x}/0x{tadr:08x})",
                    self.vblank_frames, chcr, Self::dma_addr(madr), Self::dma_addr(tadr)
                );
            }
        }
        // FFX_RENDER_MAP: render map (no effect without the variable).
        if crate::rendermap::active() {
            let tadr = Self::dma_addr(self.io.get(&0x1000_9030).copied().unwrap_or(0));
            let madr = Self::dma_addr(self.io.get(&0x1000_9010).copied().unwrap_or(0));
            let qwc = self.io.get(&0x1000_9020).copied().unwrap_or(0);
            crate::rendermap::vif1_start(self, chcr, tadr, madr, qwc);
        }
        if *VIF1_STREAM && (chcr >> 2) & 3 == 1 {
            // A previous transfer still in progress (channel restart):
            // we finish it first, otherwise its words would arrive after the following ones.
            if self.vif1_chain.is_some() {
                self.vif1_chain_pump(usize::MAX);
            }
            let tadr = Self::dma_addr(self.io.get(&0x1000_9030).copied().unwrap_or(0));
            let tte = (chcr >> 6) & 1 != 0;
            if *envflag::VIF_DEBUG || *envflag::VIF_TAGS {
                eprintln!(
                    "VIF-CHAIN start vbl={} tadr=0x{tadr:08x} tte={} wpf={}",
                    self.vblank_frames,
                    tte as u8,
                    vif1_dma_wpf()
                );
            }
            self.vif1_chain = Some(Box::new(VifChain {
                t: tadr,
                tte,
                stack: Vec::new(),
                need: 0,
                i_pending: false,
                stall: false,
                cl: 4,
                wl: 4,
                done: false,
            }));
            self.vif1_chain_pump(vif1_dma_wpf());
            return;
        }
        let words: Vec<u32> = self.dma_gather_vif(0x1000_9000);
        if *envflag::VIF_DEBUG {
            // State of the VIF1 decoder: it belongs to the GS thread (FFX_MTVU).
            self.gs_sync();
            use std::sync::atomic::{AtomicU32, Ordering};
            static NV: AtomicU32 = AtomicU32::new(0);
            let n = NV.fetch_add(1, Ordering::Relaxed);
            if n < 4 {
                let hdr: Vec<String> = words.iter().take(24).map(|w| format!("{w:08x}")).collect();
                eprintln!("VIF-DMA #{n} words={} head={}", words.len(), hdr.join(" "));
            }
            if n % 500 == 0 {
                let nz: Vec<String> = (0..128).filter(|&c| self.vu.vif1.cmd_count[c] > 0)
                    .map(|c| format!("{c:02x}:{}", self.vu.vif1.cmd_count[c])).collect();
                eprintln!("VIF-CMDS #{n} {}", nz.join(" "));
            }
        }
        self.vif1_push(words);
    }

    /// Pushes words into the VIF1 decoder.
    ///
    /// `FFX_MTVU` (default, active when `FFX_MTGS` is): the words go into
    /// the GS thread queue (`Msg::Vif1`), which runs VIF1, the VU1 then the sending
    /// PATH1/PATH2 and the GS in message order. Otherwise (historical behavior) they are
    /// handled here: the VIF yields at each MSCAL/MSCNT, the VU1 is run and the PATH1/PATH2
    /// packets join the GS queue (or the GS directly when `FFX_MTGS=0`).
    fn vif1_push_words(&mut self, words: &[u32]) {
        if active_engine() {
            return;
        }
        crate::rerender::record_words(words);
        if crate::mtvu::active_value() {
            let frames = self.vblank_frames;
            if let Some(m) = self.mtgs_for_seen() {
                if crate::mattrace::active() || crate::mattrace::unpack_trace() {
                    crate::mattrace::PUSHED.fetch_add(words.len() as u64, std::sync::atomic::Ordering::Relaxed);
                    crate::mattrace::note_base_end_block();
                }
                m.feed_vif1(words.to_vec(), frames);
                return;
            }
        }
        // `FFX_EE_STATS` partition: synchronous VIF1/VU1 execution on the EE
        // thread (fallback when MTVU is cut, see the header of the
        // function) = front work tagged CAT_FRONT for the duration of the call.
        // (Set BEFORE the borrow of the GS below: otherwise a borrow conflict.)
        let category_prec = self.ee_stats_category;
        self.ee_stats_pose_category(crate::ee_stats::CAT_FRONT);
        let gs = match self.mtgs.0.as_ref() {
            Some(m) => GsSink::File(m),
            None => GsSink::Direct(&mut self.gs),
        };
        crate::mtvu::Executor { vu: &mut self.vu, gs, frames: self.vblank_frames }.push_words(words);
        self.ee_stats_pose_category(category_prec);
    }

    /// Variant without copy: the DMA (channel 1, MFIFO) already provides a `Vec`.
    fn vif1_push(&mut self, words: Vec<u32>) {
        if active_engine() {
            return;
        }
        if crate::mtvu::active_value() {
            crate::rerender::record_words(&words);
            let frames = self.vblank_frames;
            if let Some(m) = self.mtgs_for_seen() {
                if crate::mattrace::active() || crate::mattrace::unpack_trace() {
                    crate::mattrace::PUSHED.fetch_add(words.len() as u64, std::sync::atomic::Ordering::Relaxed);
                    crate::mattrace::note_base_end_block();
                }
                m.feed_vif1(words, frames);
                return;
            }
        }
        self.vif1_push_words(&words);
    }

    /// `FBRST.STC`: resumes the VIF1 after a stop by an i bit. The flag is
    /// raised on the thread that owns the VIF1; the words left in its queue
    /// are then decoded. Sent into the same queue as the DMA words, the
    /// resume therefore falls after them and before those that follow.
    fn vif1_stc(&mut self) {
        if active_engine() {
            return;
        }
        if crate::mtvu::active_value() {
            let frames = self.vblank_frames;
            if let Some(m) = self.mtgs_for_seen() {
                m.vif1_stc(frames);
                return;
            }
        }
        let gs = match self.mtgs.0.as_ref() {
            Some(m) => GsSink::File(m),
            None => GsSink::Direct(&mut self.gs),
        };
        crate::mtvu::Executor { vu: &mut self.vu, gs, frames: self.vblank_frames }.stc();
    }

    /// GS thread queue, created at the first VIF1 or GS packet send. The GS thread
    /// receives the pointers to the GS and to the VIF1/VU1 state (`Ctx::vu`, boxed:
    /// stable address, `Ctx` is never moved after this point).
    fn mtgs_for_seen(&mut self) -> Option<&crate::mtgs::Mtgs> {
        if active_engine() || !crate::mtgs::active_value() {
            return None;
        }
        if self.mtgs.0.is_none() {
            self.mtgs.0 = Some(crate::mtgs::Mtgs::start_value(
                &mut self.gs as *mut crate::gs::Gs,
                &mut *self.vu as *mut crate::mtvu::SeenState,
            ));
        }
        self.mtgs.0.as_ref()
    }

    /// FFX_GS_PKTDUMP=1: decodes the first XGKICK packet received after vbl 900
    /// (GIF tag + first quadwords), to see what the VU1 really sends.
    fn pktdump(&self, out: &[u128]) {
        use std::sync::atomic::{AtomicBool, Ordering};
        static DONE: AtomicBool = AtomicBool::new(false);
        if out.is_empty() || self.vblank_frames < 870 || !*envflag::PKTDUMP {
            return;
        }
        if DONE.swap(true, Ordering::Relaxed) {
            return;
        }
        let tag = out[0] as u64;
        let nloop = tag & 0x7fff;
        let eop = (tag >> 15) & 1;
        let prim = (tag >> 47) & 0x7ff;
        let flg = (tag >> 58) & 3;
        let nreg = (tag >> 60) & 0xf;
        eprintln!(
            "GS-PKT qwords={} tag=0x{tag:016x} NLOOP={nloop} EOP={eop} PRIM=0x{prim:03x} FLG={flg} NREG={nreg}",
            out.len()
        );
        for (i, q) in out.iter().take(12).enumerate() {
            eprintln!("GS-PKT [{i:02}] 0x{:032x}", q);
        }
    }

    /// Reads `N` consecutive bytes starting at index `i` (= `ix(i, k)` for k < N):
    /// a single slice when the access stays in its contiguous zone.
    #[inline(always)]
    fn ram_rd<const N: usize>(&self, i: usize) -> [u8; N] {
        if contig(i, N) {
            <[u8; N]>::try_from(&self.ram[i..i + N]).unwrap()
        } else {
            let mut b = [0u8; N];
            for (k, x) in b.iter_mut().enumerate() {
                *x = self.ram[ix(i, k)];
            }
            b
        }
    }

    /// Writes the bytes of `b` starting at index `i` (= `ix(i, k)` for each k).
    #[inline(always)]
    fn ram_wr(&mut self, i: usize, b: &[u8]) {
        if contig(i, b.len()) {
            self.ram[i..i + b.len()].copy_from_slice(b);
        } else {
            for (k, x) in b.iter().enumerate() {
                self.ram[ix(i, k)] = *x;
            }
        }
    }

    /// FFX_EE_FAST: RAM index of an access of `n` bytes in the scratchpad
    /// (0x70000000..0x70003FFF) when the access stays in its contiguous zone, otherwise
    /// `None` (the original full path applies: I/O, GS, probes).
    /// Same index as `idx`; `ee_fast` is false as soon as a memory probe is active.
    #[inline(always)]
    fn spr_idx(&self, a: u32, n: usize) -> Option<usize> {
        if self.ee_fast && (a & 0xFFFF_C000) == 0x7000_0000 {
            let i = self.idx(a);
            if contig(i, n) {
                return Some(i);
            }
        }
        None
    }


    #[inline(never)]
    pub fn rb_slow(&self, a: u32) -> u8 {
        if let Some(i) = self.spr_idx(a, 1) {
            return self.ram[i];
        }
        // Diagnostic watch (trace): byte reads of the active copy loop
        // (pc 0x002d96.., SIF data phase).
        if self.trace && (0x002d_9600..0x002d_9700).contains(&self.pc) && self.watch_left.get() > 0 {
            let v = self.ram[self.idx(a)];
            let left = self.watch_left.get() - 1;
            self.watch_left.set(left);
            let pc = self.pc;
            eprintln!("RB [0x{a:08x}] = 0x{v:02x} pc=0x{pc:08x} (left {left})");
        }
        if Self::is_io(a) {
            let key = a & !3;
            if Self::is_vif1(a) && crate::mtvu::sync_io() {
                // VIF1/VU1 state: belongs to the GS thread (FFX_MTVU).
                self.gs_sync();
            }
            let mut w = self.io.get(&key).copied().unwrap_or(0);
            if key == 0x1000_3c00 {
                // VIF1 STAT (dmac.rs): stop bits while an i bit arms
                // the stop, cleared by FBRST.STC; FIFO 0x10005000 empty.
                w = if crate::dmac::active_value() { self.vif1_stat() } else { 0 };
            } else if key == 0x1000_5000 {
                w = 0;
            } else if key == 0x1000_f000 && crate::dmac::active_value() && crate::dmac::intc_visible() {
                w |= self.dma.intc;
            }
            return (w >> ((a & 3) * 8)) as u8;
        }
        self.ram[self.idx(a)]
    }

    /// Logs a write [a, a+len) that overlaps `watch_addr`.
    #[inline]
    pub fn watch_check(&self, a: u32, len: u32, v: u128) {
        if let Some(w) = self.watch_addr {
            let a = a & (RAM_SIZE as u32 - 1);
            let wl = self.watch_len;
            if a < w.wrapping_add(wl) && w < a.wrapping_add(len) {
                eprintln!(
                    "WATCH [0x{a:08x}/{len}] <- 0x{v:x} pc=0x{:08x} ra=0x{:08x} sp=0x{:08x}",
                    self.pc,
                    self.u32(31),
                    self.u32(29)
                );
            }
        }
    }

    /// FFX_RAMWATCH: logs every RAM write (CPU, DMA, HLE, CD copy)
    /// that covers the range. `bytes` = bytes written, LE (first 16 shown).
    /// Hot path (each write): a single static boolean test.
    #[inline]
    pub fn ramwatch(&self, a: u32, len: u32, bytes: &[u8]) {
        if *RW_ON {
            self.ramwatch_probe(a, len, bytes);
        }
    }

    #[cold]
    #[inline(never)]
    fn ramwatch_probe(&self, a: u32, len: u32, bytes: &[u8]) {
        let Some((w, wl)) = rw_cfg() else { return };
        if a & 0x7000_0000 == 0x7000_0000 {
            return; // scratchpad : hors RDRAM
        }
        let ea = a & (RAM_SIZE as u32 - 1);
        if ea < w.wrapping_add(wl) && w < ea.wrapping_add(len) {
            let ctx = RW_CTX
                .lock()
                .ok()
                .and_then(|c| c.last().cloned())
                .unwrap_or_else(|| "CPU/pc".to_string());
            let hex: Vec<String> = bytes.iter().take(16).map(|b| format!("{b:02x}")).collect();
            eprintln!(
                "RAMWATCH vbl={} [{ctx}] pc=0x{:08x} ra=0x{:08x} addr=0x{ea:08x} raw=0x{a:08x} len={len} bytes=[{}]",
                self.vblank_frames,
                self.pc,
                self.u32(31),
                hex.join(" ")
            );
        }
    }

    /// FFX_DUMP_AT probe: dump of the RDRAM (32 MB) at each frame where the u32 at
    /// the watched address takes one of the requested values (only once per value).
    fn dump_at_check(&self) {
        let Some(cfg) = dump_at_cfg() else { return };
        let v = self.rw(cfg.addr);
        let Some(k) = cfg.targets.iter().position(|t| *t == v) else { return };
        let bit = 1u64 << k;
        if DUMP_AT_SERVED.fetch_or(bit, std::sync::atomic::Ordering::Relaxed) & bit != 0 {
            return;
        }
        let _ = std::fs::create_dir_all(&cfg.dir);
        let path = format!("{}/ram_{}.bin", cfg.dir, v);
        let _pi = crate::prof::span(crate::prof::IO);
        let res = std::fs::write(&path, &self.ram[..RAM_SIZE]);
        let c838 = self.pc_hist.get(&0x0014_c838).copied().unwrap_or(0);
        let c550 = self.pc_hist.get(&0x0014_c550).copied().unwrap_or(0);
        match res {
            Ok(_) => eprintln!(
                "DUMP-AT value={v} vbl={} bytes={} -> {path} calls14c838={c838} calls14c550={c550} hist={}",
                self.vblank_frames,
                self.ram.len().min(RAM_SIZE),
                self.hist_on as u8
            ),
            Err(e) => eprintln!("DUMP-AT value={v} vbl={} ERROR {path}: {e}", self.vblank_frames),
        }
    }

    /// FFX_HIST_DUMP_VBL=<vbl>[,<top>] probe: writes the histogram of the blocks
    /// (`pc_hist`, fed by FFX_HIST=1) into FFX_HIST_OUT (default
    /// /tmp/opencode/pchist.txt) at the requested VBlank, and prints the top <top>
    /// on stderr. Unlike FFX_HIST_SNAP_PC, it does not depend on a field
    /// restored by the state save: works after FFX_SNAPSHOT_LOAD.
    pub fn hist_dump(&self, top: usize) {
        let path = std::env::var("FFX_HIST_OUT").unwrap_or_else(|_| "/tmp/opencode/pchist.txt".into());
        if let Some(d) = std::path::Path::new(&path).parent() {
            let _ = std::fs::create_dir_all(d);
        }
        let mut all: Vec<(u32, u64)> = self.pc_hist.iter().map(|(k, v)| (*k, *v)).collect();
        all.sort_unstable_by(|a, b| b.1.cmp(&a.1));
        let tot: u64 = all.iter().map(|x| x.1).sum();
        if let Ok(mut f) = std::fs::File::create(&path) {
            use std::io::Write as _;
            let _ = writeln!(f, "# vbl={} blocks_total={} blocks_distinct={}", self.vblank_frames, tot, all.len());
            for (p, n) in all.iter() {
                let _ = writeln!(f, "0x{p:08x} {n}");
            }
        }
        eprintln!(
            "HIST-DUMP vbl={} blocks={} distinct={} -> {path}",
            self.vblank_frames,
            tot,
            all.len()
        );
        for (p, n) in all.iter().take(top) {
            eprintln!("HIST-TOP 0x{p:08x} {n} ({:.2}%)", 100.0 * *n as f64 / tot.max(1) as f64);
        }
    }


    #[inline(never)]
    pub fn wb_slow(&mut self, a: u32, v: u8) {
        if let Some(i) = self.spr_idx(a, 1) {
            self.ram[i] = v;
            return;
        }
        if Self::is_io(a) {
            let key = a & !3;
            let old = self.io.get(&key).copied().unwrap_or(0);
            let shift = (a & 3) * 8;
            let new = (old & !(0xff << shift)) | ((v as u32) << shift);
            self.io_write(a, new);
            return;
        }
        self.watch_check(a, 1, v as u128);
        self.ramwatch(a, 1, &[v]);
        let i = self.idx(a);
        self.ram[i] = v;
    }


    #[inline(never)]
    pub fn rh_slow(&self, a: u32) -> u16 {
        if let Some(i) = self.spr_idx(a, 2) {
            return u16::from_le_bytes(<[u8; 2]>::try_from(&self.ram[i..i + 2]).unwrap());
        }
        if Self::is_io(a) {
            let key = a & !3;
            if Self::is_vif1(a) && crate::mtvu::sync_io() {
                // VIF1/VU1 state: belongs to the GS thread (FFX_MTVU).
                self.gs_sync();
            }
            let mut w = self.io.get(&key).copied().unwrap_or(0);
            if key == 0x1000_3c00 {
                // VIF1 STAT (dmac.rs): stop bits while an i bit arms
                // the stop, cleared by FBRST.STC; FIFO 0x10005000 empty.
                w = if crate::dmac::active_value() { self.vif1_stat() } else { 0 };
            } else if key == 0x1000_5000 {
                w = 0;
            } else if key == 0x1000_f000 && crate::dmac::active_value() && crate::dmac::intc_visible() {
                w |= self.dma.intc;
            }
            if self.trace && (0x002da_0000..0x002dab00).contains(&a) {
                let pc = self.pc;
                eprintln!("TMP io rh addr=0x{a:08x} val=0x{w:08x} pc=0x{pc:08x}");
            }
            return (w >> ((a & 2) * 8)) as u16;
        }
        let i = self.idx(a);
        u16::from_le_bytes(self.ram_rd::<2>(i))
    }


    #[inline(never)]
    pub fn wh_slow(&mut self, a: u32, v: u16) {
        if let Some(i) = self.spr_idx(a, 2) {
            self.ram[i..i + 2].copy_from_slice(&v.to_le_bytes());
            return;
        }
        if Self::is_io(a) {
            let key = a & !3;
            let old = self.io.get(&key).copied().unwrap_or(0);
            let shift = (a & 2) * 8;
            let new = (old & !(0xffffu32 << shift)) | ((v as u32) << shift);
            if self.trace && (0x002da_0000..0x002dab00).contains(&a) {
                let pc = self.pc;
                eprintln!("TMP io wh addr=0x{a:08x} val=0x{new:08x} pc=0x{pc:08x}");
            }
            self.io_write(a, new);
            return;
        }
        self.watch_check(a, 2, v as u128);
        self.ramwatch(a, 2, &v.to_le_bytes());
        let i = self.idx(a);
        self.ram_wr(i, &v.to_le_bytes());
    }


    #[inline(never)]
    pub fn rw_slow(&self, a: u32) -> u32 {
        if let Some(i) = self.spr_idx(a, 4) {
            return u32::from_le_bytes(<[u8; 4]>::try_from(&self.ram[i..i + 4]).unwrap());
        }
        if Self::is_gs_priv(a) {
            let v = self.gs_priv_read(a);
            return if a & 4 != 0 { (v >> 32) as u32 } else { v as u32 };
        }
        if Self::is_io(a) {
            let key = a & !3;
            if Self::is_vif1(a) && crate::mtvu::sync_io() {
                // VIF1/VU1 state: belongs to the GS thread (FFX_MTVU).
                self.gs_sync();
            }
            let stored = self.io.get(&key).copied().unwrap_or(0);
            if crate::dmac::active_value() && crate::dmac::probe() {
                crate::dmac::note_read(key, self.pc);
            }
            if self.trace && (0x002da_0000..0x002dab00).contains(&a) {
                let pc = self.pc;
                eprintln!("TMP io rd addr=0x{a:08x} val=0x{stored:08x} pc=0x{pc:08x}");
            }
            // VIF1 STAT: stop bits (0xC00) while an i bit arms the stop,
            // cleared by FBRST.STC (vif.cpp / dmac.rs).
            if key == 0x1000_3c00 && crate::dmac::active_value() {
                return self.vif1_stat();
            }
            // INTC_STAT: bits raised by the DMAC/VIF in addition to what the game
            // wrote (cause 5 = VIF1, 9 = DMAC).
            if key == 0x1000_f000 && crate::dmac::active_value() && crate::dmac::intc_visible() {
                return stored | self.dma.intc;
            }
            // GIF/GS FIFO (0x10003C00, 0x10005000): FIFO empty by default.
            // The "always ready" model (bit 24 forced) made the GS/VIF1 sync
            // (0x002da6xx, "empty" polarity) wait forever; the pump at the poll
            // (0x002db2c0, "packet available" polarity) has in any case a watchdog
            // at 16M iterations that logs then continues.
            if key == 0x1000_3c00 || key == 0x1000_5000 {
                return 0;
            }
            return stored;
        }
        if self.trace {
            return self.rw_trace(a);
        }
        u32::from_le_bytes(self.ram_rd::<4>(self.idx(a)))
    }

    /// 32-bit read with trace probes (POLL, TMP rd/rdval). Called only if `trace`.
    #[cold]
    #[inline(never)]
    fn rw_trace(&self, a: u32) -> u32 {
        // Diagnostic watch (trace): reads made by the poll block
        // (regex = SIF/poll, 0x002d96.., compilation of the game and timer).
        if (0x002d_9600..0x002d_9700).contains(&self.pc) && self.watch_left.get() > 0 {
            let v = u32::from_le_bytes(self.ram_rd::<4>(self.idx(a)));
            let left = self.watch_left.get() - 1;
            self.watch_left.set(left);
            let pc = self.pc;
            eprintln!("POLL [0x{a:08x}] = 0x{v:08x} pc=0x{pc:08x} (left {left})");
            return v;
        }
        if (0x002da_0000..0x002dab00).contains(&self.pc) {
            let pc = self.pc;
            eprintln!("TMP rd pc=0x{pc:08x} addr=0x{a:08x}");
        }
        let v = u32::from_le_bytes(self.ram_rd::<4>(self.idx(a)));
        if (0x002da_0000..0x002dab00).contains(&self.pc) {
            let pc = self.pc;
            eprintln!("TMP rdval pc=0x{pc:08x} addr=0x{a:08x} val=0x{v:08x}");
        }
        v
    }

    /// 32-bit write traces (outside trace: never called).
    #[cold]
    #[inline(never)]
    fn ww_trace(&mut self, a: u32, v: u32) {
        if self.trace && self.write_watch_left > 0 && (0x0079_0000..0x0080_0000).contains(&a) {
            self.write_watch_left -= 1;
            let pc = self.pc;
            eprintln!("W  [0x{a:08x}] <- 0x{v:08x} pc=0x{pc:08x} (left {})", self.write_watch_left);
        }
        // Probe of the CD read descriptor (LSN/size/dst/mode).
        if self.trace && (0x0059_5f50..0x0059_5f70).contains(&a) {
            let pc = self.pc;
            eprintln!("DESC [0x{a:08x}] <- 0x{v:08x} pc=0x{pc:08x}");
        }
        // "Busy" flags of the async loader (FUN_002d66d8, expected at 0
        // by FUN_00163470 before any new CD read).
        if self.trace && (0x0078_ba08..0x0078_ba20).contains(&a) {
            let pc = self.pc;
            eprintln!("BUSYFLAG [0x{a:08x}] <- 0x{v:08x} pc=0x{pc:08x} ra=0x{:08x}", self.u32(31));
        }
        // Watchpoint [node+768] and overlay 0x584670 (coroutine diagnostic).
        if self.trace && ((0x00a0_0340..0x00a0_0350).contains(&a) || (0x0058_4670..0x0058_4680).contains(&a)) {
            let pc = self.pc;
            eprintln!("NODE768 [0x{a:08x}] <- 0x{v:08x} pc=0x{pc:08x}");
        }
        if self.trace && (0x002da_0000..0x002dab00).contains(&a) {
            let pc = self.pc;
            eprintln!("TMP wr pc=0x{pc:08x} addr=0x{a:08x} val=0x{v:08x}");
        }
    }


    #[inline(never)]
    pub fn ww_slow(&mut self, a: u32, v: u32) {
        if let Some(i) = self.spr_idx(a, 4) {
            self.ram[i..i + 4].copy_from_slice(&v.to_le_bytes());
            return;
        }
        if (0x1000_2000..0x1000_3000).contains(&a) && *envflag::IPU_DEBUG {
            eprintln!("IPU-WR addr=0x{a:08x} val=0x{v:08x} pc=0x{:08x}", self.pc);
        }
        if Self::is_io(a) {
            if self.trace && (0x002da_0000..0x002dab00).contains(&a) {
                let pc = self.pc;
                eprintln!("TMP io wr addr=0x{a:08x} val=0x{v:08x} pc=0x{pc:08x}");
            }
            self.io_write(a, v);
            return;
        }
        if Self::is_gs_priv(a) {
            let old = self.gs_priv_read(a);
            let nv = if a & 4 != 0 {
                (old & 0xffff_ffff) | ((v as u64) << 32)
            } else {
                (old & !0xffff_ffff) | v as u64
            };
            self.gs_priv_write(a, nv);
            return;
        }
        if self.trace {
            self.ww_trace(a, v);
        }
        self.watch_check(a, 4, v as u128);
        self.ramwatch(a, 4, &v.to_le_bytes());
        let i = self.idx(a);
        self.ram_wr(i, &v.to_le_bytes());
    }


    #[inline(never)]
    pub fn rd_slow(&self, a: u32) -> u64 {
        if let Some(i) = self.spr_idx(a, 8) {
            return u64::from_le_bytes(<[u8; 8]>::try_from(&self.ram[i..i + 8]).unwrap());
        }
        if Self::is_io(a) {
            if Self::is_vif1(a) && crate::mtvu::sync_io() {
                // VIF1/VU1 state: belongs to the GS thread (FFX_MTVU).
                self.gs_sync();
            }
            return self.io.get(&(a & !3)).copied().unwrap_or(0) as u64;
        }
        if Self::is_gs_priv(a) {
            return self.gs_priv_read(a);
        }
        u64::from_le_bytes(self.ram_rd::<8>(self.idx(a)))
    }


    #[inline(never)]
    pub fn wd_slow(&mut self, a: u32, v: u64) {
        if let Some(i) = self.spr_idx(a, 8) {
            self.ram[i..i + 8].copy_from_slice(&v.to_le_bytes());
            return;
        }
        if Self::is_io(a) {
            // 64-bit write to hardware registers: only the known IO zones exist;
            // it goes through `io_write` (which acknowledges the STR bit of the DMAs)
            // for the low word.
            self.io_write(a, v as u32);
            return;
        }
        if Self::is_gs_priv(a) {
            self.gs_priv_write(a, v);
            return;
        }
        self.watch_check(a, 8, v as u128);
        self.ramwatch(a, 8, &v.to_le_bytes());
        let i = self.idx(a);
        self.ram_wr(i, &v.to_le_bytes());
    }


    /// Outside RDRAM (mostly the scratchpad). Apart: inline, its loops made `rq` too big to be inlined.
    /// `a` is already aligned on 16.
    #[inline(never)]
    fn rq_slow(&self, a: u32) -> u128 {
        if let Some(i) = self.spr_idx(a, 16) {
            return u128::from_le_bytes(<[u8; 16]>::try_from(&self.ram[i..i + 16]).unwrap());
        }
        u128::from_le_bytes(self.ram_rd::<16>(self.idx(a)))
    }

    /// Reads `n` consecutive quadwords starting at `a` (addresses `a + 16k`, as `n` calls
    /// to `rq`) and passes them to `f` in order. When the range stays in its zone (RDRAM without
    /// fallback, separate scratchpad), a single RAM slice is split into quadwords.
    pub fn rq_each(&self, a: u32, n: usize, mut f: impl FnMut(u128)) {
        if n == 0 {
            return;
        }
        let a = a & !0xF;
        let i = self.idx(a);
        let span = 16 * n;
        let linear = contig(i, span) && (i >= RAM_SIZE || !self.spr_sep || outside_scratchpad(a, span));
        if linear {
            for c in self.ram[i..i + span].chunks_exact(16) {
                f(u128::from_le_bytes(<[u8; 16]>::try_from(c).unwrap()));
            }
        } else {
            for k in 0..n {
                f(self.rq(a.wrapping_add((16 * k) as u32)));
            }
        }
    }

    /// FFX_EE3: byte slice of `n` consecutive quadwords starting at `a`
    /// (aligned on 16), only if the whole range is RDRAM accessible by the
    /// fast path (`mem_fast_lim`, hence no active probe). Otherwise `None`.
    #[inline]
    pub fn slice_qw(&self, a: u32, n: usize) -> Option<&[u8]> {
        let a = a & !0xF;
        let end_value = (a as u64) + 16 * (n as u64);
        if n == 0 || end_value > self.mem_fast_lim as u64 + 15 || a >= self.mem_fast_lim {
            return None;
        }
        // Last quadword starting before the limit (same test as `rq`/`wq`).
        if a as u64 + 16 * (n as u64 - 1) >= self.mem_fast_lim as u64 {
            return None;
        }
        Some(&self.ram[a as usize..end_value as usize])
    }


    /// Outside RDRAM (mostly the scratchpad) or memory probe active; `a` is already aligned on 16.
    #[inline(never)]
    fn wq_slow(&mut self, a: u32, v: u128) {
        if let Some(i) = self.spr_idx(a, 16) {
            self.ram[i..i + 16].copy_from_slice(&v.to_le_bytes());
            return;
        }
        if self.trace {
            self.wq_trace(a, v);
        }
        self.watch_check(a, 16, v);
        self.ramwatch(a, 16, &v.to_le_bytes());
        let i = self.idx(a);
        self.ram_wr(i, &v.to_le_bytes());
    }

    #[cold]
    #[inline(never)]
    fn wq_trace(&self, a: u32, v: u128) {
        if (0x00a0_0340..0x00a0_0350).contains(&a) || (0x0058_4670..0x0058_4680).contains(&a) {
            let pc = self.pc;
            eprintln!("NODE768 [0x{a:08x}] <- 0x{v:032x} pc=0x{pc:08x}");
        }
    }


    pub fn vu_macro(&mut self, word: u32) {
        // Temporary FFX_VOPROBE probe: intermediate states BEFORE/AFTER
        // each traced instruction (vf20, vf31, ACC, Q). Read only.
        let name = if self.vo_probe { vu::trace_name(word) } else { None };
        let (b20, b31, bacc, bq) = if name.is_some() {
            (self.vf[20], self.vf[31], self.acc, self.q)
        } else {
            ([0.0f32; 4], [0.0f32; 4], [0.0f32; 4], 0.0f32)
        };
        vu::exec(self, word);
        if let Some(n) = name {
            let dm = ((word >> 21) & 0xf) as u8;
            let sel: String = (0..4u32)
                .filter(|i| dm & (8 >> *i as u8) != 0)
                .map(|i| ['x', 'y', 'z', 'w'][i as usize])
                .collect();
            let h = |v: [f32; 4]| {
                format!(
                    "[{:08x},{:08x},{:08x},{:08x}]",
                    v[0].to_bits(),
                    v[1].to_bits(),
                    v[2].to_bits(),
                    v[3].to_bits()
                )
            };
            let f = |v: [f32; 4]| {
                format!("[{:.5},{:.5},{:.5},{:.5}]", v[0], v[1], v[2], v[3])
            };
            eprintln!(
                "VOPROBE pc=0x{:08x} {n} word=0x{word:08x} dest=0x{dm:x}({sel}) fs={} ft={} fd={} | v20 {} {} -> {} {} | v31 {} | acc {} -> {} | q {:.9} -> {:.9}",
                self.pc,
                (word >> 11) & 31,
                (word >> 16) & 31,
                (word >> 6) & 31,
                h(b20), f(b20), h(self.vf[20]), f(self.vf[20]),
                h(b31),
                h(bacc), h(self.acc),
                bq, self.q
            );
        }
    }

    /// MMI entry point of the recompiled code. `#[inline(always)]`: `word` is a
    /// constant at the call site, the direct path then reduces to the operation.
    #[inline(always)]
    pub fn mmi(&mut self, word: u32) {
        if self.mmi_direct && mmi::exec_direct(self, word) {
            return;
        }
        self.mmi_slow(word)
    }

    #[inline(never)]
    pub fn mmi_slow(&mut self, word: u32) {
        // Temporary FFX_MMIPROBE probe: 128-bit GPR before/after for PEXT*.
        let m = if self.mmi_probe { mmi::trace_name(word) } else { None };
        let (rs, rt, rd) = (
            ((word >> 21) & 31) as usize,
            ((word >> 16) & 31) as usize,
            ((word >> 11) & 31) as usize,
        );
        let (ba, bb) = if m.is_some() {
            (self.gpr[rs], self.gpr[rt])
        } else {
            (0u128, 0u128)
        };
        let bd = if m.is_some() { self.gpr[rd] } else { 0u128 };
        mmi::exec(self, word);
        if let Some(n) = m {
            eprintln!(
                "MMIPROBE pc=0x{:08x} {n} word=0x{word:08x} rs={rs} rt={rt} rd={rd} | A=0x{ba:032x} B=0x{bb:032x} | rd_before=0x{bd:032x} rd_after=0x{:032x}",
                self.pc,
                self.gpr[rd]
            );
        }
    }

    // -------------------------------------------------------------- system

    /// Numeric dispatch of the EE syscalls (register `v1`), with the result
    /// written to `v0` as the PS2 ABI requires. Unimplemented numbers
    /// return 0 and are counted in `unimplemented`.
    pub fn syscall(&mut self) {
        let _p = crate::prof::span(crate::prof::SYS);
        self.syscalls += 1;
        let n = self.u32(3);
        self.last_syscall = n;
        *self.syscall_counts.entry(n).or_default() += 1;
        // Full log (first 500): identifies the handler registrations and the
        // real sequence of kernel calls.
        if self.trace && self.full_log_left > 0 {
            self.full_log_left -= 1;
            eprintln!(
                "SYS n=0x{n:08x} a0=0x{:08x} a1=0x{:08x} a2=0x{:08x} a3=0x{:08x}",
                self.u32(4),
                self.u32(5),
                self.u32(6),
                self.u32(7)
            );
        }
        if self.trace && self.sif_log_left > 0 && is_sif_syscall(n) {
            self.sif_log_left -= 1;
            if self.sif_log_left == 0 {
                eprintln!("-- end of SIF log (limit reached) --");
            } else {
                let a0 = self.u32(4);
                let a1 = self.u32(5);
                let a2 = self.u32(6);
                let ra = self.u32(31);
                let ret = self.hle_syscall(n);
                self.set32(2, ret);
                eprintln!("SIF syscall=0x{n:08x} a0=0x{a0:08x} a1=0x{a1:08x} a2=0x{a2:08x} ra=0x{ra:08x} ret=0x{ret:08x}");
                self.dispatch_sif_dma_events();
                return;
            }
        }
        // TEMP: targeted semaphore trace (owner of PollSema)
        if self.trace && (n == 0x00000044 || n == 0x00000045 || n == 0x00000042 || n == 0xFFFFFFBD) {
            let a0 = self.u32(4);
            let ra = self.u32(31);
            if a0 == 8 {
                eprintln!("SEMA n=0x{n:08x} id={a0} ra=0x{ra:08x}");
            }
        }
        let ret = {
            let _h = crate::prof::span(crate::prof::SYS_HLE);
            if crate::prof::on() {
                let t = std::time::Instant::now();
                let r = self.hle_syscall(n);
                let i = (n & 0xff) as usize;
                crate::prof::SYS_NS[i].fetch_add(t.elapsed().as_nanos() as u64, std::sync::atomic::Ordering::Relaxed);
                crate::prof::SYS_N[i].fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                r
            } else {
                self.hle_syscall(n)
            }
        };
        self.set32(2, ret);
        {
            let _s = crate::prof::span(crate::prof::SYS_SIF);
            self.dispatch_sif_dma_events();
        }
        // Round-robin of the deferred threads: one slice per 512 syscalls.
        // `run_pending_threads` ignores the call if a handler is active
        // (`irq_depth != 0`), so there is no risk of nesting.
        let counter = self.syscalls;
        if counter != 0 && counter % 512 == 0 {
            if self.trace && matches!(counter, 512 | 8192 | 65536 | 262144) {
                // Dump of the daemon dispatch tables (sema/handler entries)
                // to see what the slices execute.
                // (`lui 0x79; lw off`: 0x790000 - 21408 = 0x78AC60, etc.)
                for (name, base) in [("AC58", 0x0078_ac58u32), ("AC60", 0x0078_ac60u32), ("ACB0", 0x0078_acb0u32)] {
                    let w: Vec<String> = (0..8).map(|j| format!("{:08x}", self.rw(base + j * 4))).collect();
                    eprintln!("TBL @{counter} {name}=0x{base:08x} {w:?}");
                }
                // Evolution of the game scheduler slots (state +49).
                let active: Vec<u32> = (0..64u32)
                    .filter(|&i| self.rb(0x0078_e530 + i * 56 + 49) != 0)
                    .collect();
                eprintln!("SLOTS @{counter} active={active:?}");
            }
            let _t = crate::prof::span(crate::prof::SYS_HANG);
            self.run_pending_threads();
        }
    }

    fn hle_syscall(&mut self, n: u32) -> u32 {
        let _rwg = rw_ctx_enter(|| Some(format!("HLE syscall 0x{n:x}")));
        // Mode 3: the EE scheduler (kthread.rs) manages threads, semaphores and event flags.
        if self.sched_mode == 3 {
            if let Some(r) = self.kt_syscall(n) {
                return r;
            }
        }
        match n {
            // --- system / initialization ---------------------------------
            0x01 => 0, // ResetEE
            0x02 => 0, // GsSetCrt
            0x03 => 0, // SetGsCrt (ps2sdk)
            0x04 => 0, // ExitThread
            0x10 => self.add_intc_handler(), // AddIntcHandler
            0x11 => 0, // RemoveIntcHandler
            0x12 => self.add_dmac_handler(), // AddDmacHandler
            0x13 => self.remove_dmac_handler(),
            0x14 | 0xFFFF_FFE6 => 0, // EnableIntc / iEnableIntc
            0x15 | 0xFFFF_FFE7 => 0, // DisableIntc / iDisableIntc
            0x16 | 0xFFFF_FFE8 => self.set_dmac_enabled(true), // EnableDmac / iEnableDmac
            0x17 | 0xFFFF_FFE9 => self.set_dmac_enabled(false), // DisableDmac / iDisableDmac
            // Numbers from the PS2Recomp reference (Dispatcher.cpp): 0xFC SetAlarm,
            // 0xFE CancelAlarm, -0x1E/-0xFD iSetAlarm, -0x1F/-0xFF iCancelAlarm.
            0x18 | 0xFC | 0xFFFF_FFE2 | 0xFFFF_FF03 => self.set_alarm(), // SetAlarm / iSetAlarm
            0x19 | 0xFE | 0xFFFF_FFE1 | 0xFFFF_FF01 => self.cancel_alarm(), // CancelAlarm / iCancelAlarm

            // --- threads ---------------------------------------------------
            0x20 => self.create_thread(),
            0x21 => 0, // DeleteThread
            0x22 => self.start_thread(), // StartThread : dispatch synchrone
            0x23 | 0x24 => 0, // Exit/ExitDeleteThread
            0x25 | 0xFFFF_FFDA => 0, // TerminateThread
            0x29 | 0xFFFF_FFD6 => 0, // ChangeThreadPriority
            0x2B | 0xFFFF_FFD4 => 0, // RotateThreadReadyQueue
            0x2D | 0xFFFF_FFD2 => 0, // ReleaseWaitThread
            0x2F | 0xFFFF_FFD1 => 1, // GetThreadId
            // ReferThreadStatus: full version; FFX_RTS_STUB=1 = old stub (A/B measurement).
            0x30 | 0xFFFF_FFCF => if *envflag::RTS_STUB { self.refer_thread_status_stub() } else { self.refer_thread_status() },
            0x32 => {
                // SleepThread: wait point (end of slice if expired).
                self.slice_yield_point();
                0
            }
            0x33 | 0xFFFF_FFCC => 0, // WakeupThread
            0x35 | 0xFFFF_FFCA => 0, // CancelWakeupThread
            0x37 | 0xFFFF_FFC8 => 0, // SuspendThread
            0x39 | 0xFFFF_FFC6 => 0, // ResumeThread
            0x3C => self.setup_thread(),
            0x3D => self.setup_heap(),
            0x3E => self.heap_end,

            // --- semaphores ------------------------------------------------
            0x40 => self.create_sema(),
            0x41 | 0xFFFF_FFB7 => self.delete_sema(),
            0x42 | 0xFFFF_FFBD => self.signal_sema(),
            0x44 => self.wait_sema(),
            0x45 | 0xFFFF_FFBA => self.poll_sema(),
            0x47 | 0xFFFF_FFB8 => self.refer_sema_status(),

            // --- event flags (minimal) -------------------------------------
            0x50 => self.create_event_flag(),
            0x51 => 0,
            0x52 | 0xFFFF_FFAD => 0,
            0x54 | 0xFFFF_FFAB => 0,
            0x56 => 0,
            0x57 | 0xFFFF_FFA8 => 0,
            0x59 | 0xFFFF_FFA6 => 0,

            // --- config / divers -------------------------------------------
            0x4A => 0, // SetOsdConfigParam
            0x4B => 0, // GetOsdConfigParam
            0x6E => 0, // SetOsdConfigParam2
            0x6F => 0, // GetOsdConfigParam2
            0x70 | 0xFFFF_FF90 => 0, // GsGetIMR
            0x71 | 0xFFFF_FF8F => 0, // GsPutIMR
            0x73 => 0, // SetVSyncFlag

            // --- SIF -------------------------------------------------------
            // "Instant IOP" model: the DMAs finish immediately
            // and the registers return a "ready" state (SEND + acknowledge
            // bit). Without this, the boot loops forever on the
            // `sceSifGetReg & 0x20000` poll (attention/ack bit).
            0x76 | 0xFFFF_FF8A => self.sif_dma_stat(), // sceSifDmaStat(trid)
            0x77 | 0xFFFF_FF89 => self.sif_set_dma(),
            0x78 | 0xFFFF_FF88 => self.sif_set_dchain(), // sceSifSetDChain
            0x79 => self.sif_set_reg(), // sceSifSetReg
            0x7A => self.sif_get_reg(), // sceSifGetReg
            0x7B => 0, // _ExecOSD
            0x7C => self.deci2_call(), // Deci2Call(cmd, args)
            0x7D => 0, // PSMode
            0x7E => 0, // MachineType
            0x7F => 0x200_0000, // GetMemorySize (32 Mo)

            // --- memory / cache -------------------------------------------
            0x5A => self.copy_mem(),
            0x5B => self.get_entry_address(),
            // SifStopDma (0x6B): called once by FUN_002fffd0 (IOP reset of the
            // sceSifResetIop kind: path copy, SIF command 0x80000003).
            // The simulated IOP has no DMA in flight: nothing to stop, return 0.
            0x6B => 0,
            0x61 => 0, // EnableCache
            0x62 => 0, // DisableCache
            0x64 | 0xFFFF_FF98 => 0, // FlushCache / iFlushCache
            0x74 => self.set_syscall(),

            _ => {
                self.unimplemented += 1;
                self.last_unimplemented = n;
                if self.trace {
                    eprintln!(
                        "SYSCALL UNK n=0x{n:08x} a0=0x{:08x} a1=0x{:08x} a2=0x{:08x} a3=0x{:08x} ra=0x{:08x}",
                        self.u32(4),
                        self.u32(5),
                        self.u32(6),
                        self.u32(7),
                        self.u32(31)
                    );
                }
                0
            }
        }
    }

    /// SetAlarm(ticks, handler, arg): `ticks` (16 bits) in units of 64 us
    /// (reference kAlarmTickMicroseconds). Returns the id (> 0) or -1.
    /// gp = gp of the caller (reg 28), as in the reference.
    fn set_alarm(&mut self) -> u32 {
        let ticks = self.u32(4) & 0xffff;
        let handler = self.u32(5);
        let arg = self.u32(6);
        let gp = self.u32(28);
        if handler == 0 {
            return 0xFFFF_FFFF;
        }
        let id = NEXT_ALARM_ID.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let delay_us = ticks.max(1) as u64 * ALARM_TICK_US;
        let vbls = ((delay_us + VBL_PERIOD_US - 1) / VBL_PERIOD_US).max(1);
        let due = self.vblank_frames + vbls;
        ALARMS.lock().unwrap().push(Alarm { id: id as i32, due_vbl: due, ticks, handler, arg, gp });
        if self.trace {
            eprintln!(
                "ALARM SET vbl={} id={id} ticks={ticks} delay_us={delay_us} due_vbl={due} handler=0x{handler:08x} arg=0x{arg:08x} gp=0x{gp:08x}",
                self.vblank_frames
            );
        }
        id
    }

    /// CancelAlarm(id): KE_OK (0) if the alarm existed, otherwise -1 (KE_ERROR).
    fn cancel_alarm(&mut self) -> u32 {
        let id = self.u32(4);
        let removed = {
            let mut list = ALARMS.lock().unwrap();
            match list.iter().position(|a| a.id as u32 == id) {
                Some(p) => {
                    list.remove(p);
                    true
                }
                None => false,
            }
        };
        if self.trace {
            eprintln!("ALARM CANCEL vbl={} id={id} ok={removed}", self.vblank_frames);
        }
        if removed { 0 } else { 0xFFFF_FFFF }
    }

    /// Fires (in interrupt context, gp of the alarm) the alarms
    /// whose deadline is reached. Called at each VBlank. The list is not
    /// locked during the handler call (it may arm/cancel).
    fn fire_alarms(&mut self) {
        let now = self.vblank_frames;
        let mut due: Vec<Alarm> = {
            let mut list = ALARMS.lock().unwrap();
            if list.is_empty() {
                return;
            }
            let mut out = Vec::new();
            let mut i = 0;
            while i < list.len() {
                if list[i].due_vbl <= now {
                    out.push(list.remove(i));
                } else {
                    i += 1;
                }
            }
            out
        };
        due.sort_by_key(|a| a.id);
        for a in due {
            if self.trace {
                eprintln!(
                    "ALARM FIRE vbl={now} id={} handler=0x{:08x} ticks={} arg=0x{:08x} gp=0x{:08x}",
                    a.id, a.handler, a.ticks, a.arg, a.gp
                );
            }
            let saved_gp = self.u32(28);
            self.set32(28, a.gp);
            let ok = self.invoke_recompiled(a.handler, a.id as u32, a.ticks, a.arg);
            self.set32(28, saved_gp);
            if !ok && self.trace {
                eprintln!("ALARM NOT-RUN vbl={now} id={} (invoke refuse)", a.id);
            }
        }
    }

    fn add_intc_handler(&mut self) -> u32 {
        // AddIntcHandler(cause, handler, arg): stored, invoked at the simulated VBlank.
        let cause = (self.u32(4) & 15) as usize;
        let handler = self.u32(5);
        let arg = self.u32(7);
        self.intc_handlers[cause] = Some((handler, arg));
        eprintln!("INTC-REG cause={cause} handler=0x{handler:08x} arg=0x{arg:08x}");
        self.next_sema as u32
    }

    fn add_dmac_handler(&mut self) -> u32 {
        let channel = self.u32(4) as usize;
        let handler = self.u32(5);
        let arg = self.u32(7);
        eprintln!("DMAC-REG channel={channel} handler=0x{handler:08x} arg=0x{arg:08x}");
        if channel < 12 && handler != 0 {
            self.dmac_handlers[channel] = Some((handler, arg));
        }
        if self.trace {
            eprintln!("DMAC HANDLER channel={channel} handler=0x{handler:08x} arg=0x{arg:08x}");
        }
        // Small stable identifier; the game ignores the value.
        self.next_sema as u32
    }

    fn remove_dmac_handler(&mut self) -> u32 {
        let channel = self.u32(4) as usize;
        if channel < 12 {
            self.dmac_handlers[channel] = None;
        }
        0
    }

    /// `ReferThreadStatus` stub: only returns 0 (does not write the
    /// structure), as before. Saved for A/B comparison.
    fn refer_thread_status_stub(&mut self) -> u32 {
        0
    }

    /// `ReferThreadStatus(id, status)`: fills the `ee_thread_status_t` structure
    /// (status, func, stack, ...). The daemons use `status` to know
    /// whether a thread is running; a stub that fills nothing makes them loop.
    fn refer_thread_status(&mut self) -> u32 {
        let want = self.i32(4);
        let id = if want == 0 { 1 } else { want };
        let out = self.u32(5);
        let Some(entry) = self.threads.get(&id).copied() else {
            // Main thread (id 1) or unknown id: report "running".
            if id == 1 {
                if out != 0 && out < 0x0200_0000 {
                    self.ww(out, 1); // THS_RUN
                    self.ww(out.wrapping_add(4), 0x0010_0008);
                }
                return 0;
            }
            return 0xFFFF_FFFF;
        };
        if out == 0 || out >= 0x0200_0000 {
            return 0xFFFF_FFFF;
        }
        // status=RUN(1), func=entry, stack=0, stack_size=0, gp=0,
        // prios, attr, option, waitType, waitId (cf. ps2xRuntime Thread.cpp).
        self.ww(out, 1);
        self.ww(out.wrapping_add(4), entry);
        self.ww(out.wrapping_add(8), 0);
        self.ww(out.wrapping_add(12), 0);
        self.ww(out.wrapping_add(16), 0);
        self.ww(out.wrapping_add(20), 0);
        self.ww(out.wrapping_add(24), 0);
        self.ww(out.wrapping_add(28), 0);
        self.ww(out.wrapping_add(32), 0);
        self.ww(out.wrapping_add(36), 0);
        0
    }

    fn set_dmac_enabled(&mut self, enabled: bool) -> u32 {
        let channel = self.u32(4);
        if channel < 32 {
            if enabled {
                self.dmac_enabled_mask |= 1u32 << channel;
            } else {
                self.dmac_enabled_mask &= !(1u32 << channel);
            }
        }
        0
    }

    /// Deliver the finished SIF DMAs to the channel 5 handler. The call is
    /// made from the syscall wrapper, after writing the return v0,
    /// to imitate the deferred interrupt of the EE kernel.
    fn dispatch_sif_dma_events(&mut self) {
        while self.sif_dma_pending_events > 0 && self.irq_depth < 16 {
            self.sif_dma_pending_events -= 1;
            if self.dmac_enabled_mask & (1u32 << 5) == 0 {
                if self.trace {
                    eprintln!("SIF DMAC EVENT cause=5 removed (channel disabled)");
                }
                continue;
            }
            let Some((handler, arg)) = self.dmac_handlers[5] else {
                continue;
            };
            if self.trace {
                eprintln!("SIF DMAC EVENT cause=5 handler=0x{handler:08x} arg=0x{arg:08x}");
            }
            self.invoke_recompiled(handler, 5, arg, 0);
        }
        // Ends of deferred calls (IOP emulated): delivered one by one, after
        // the previous packet has been handled by the channel 5 handler.
        let p2s = self.p2s_resume();
        if p2s && !self.sif_end_ready.is_empty() {
            let has_h = self.dmac_handlers[5].is_some();
            if self.trace { eprintln!("SIF RPC END deferred pending={} irq={} dmac5={} handler={}", self.sif_end_ready.len(), self.irq_depth, (self.dmac_enabled_mask>>5)&1, has_h); }
        }
        while !self.sif_end_ready.is_empty() && self.irq_depth < 16
            && (p2s || (self.dmac_enabled_mask & (1u32 << 5) != 0 && self.dmac_handlers[5].is_some()))
        {
            let (pktbuf, words) = self.sif_end_ready.remove(0);
            for (i, word) in words.iter().enumerate() {
                self.ww(pktbuf.wrapping_add((i * 4) as u32), *word);
            }
            // p2s resume: no DMAC5 handler -> CheckStatRpc stays busy.
            // Clears the server busy (srv+0x10 bit0) AND the client (cd+4 pkt_addr = 0).
            let cd = words[7];
            if p2s && cd != 0 {
                let pkt_addr_cli = self.rw(cd.wrapping_add(4));
                if pkt_addr_cli != 0 {
                    self.ww(cd.wrapping_add(4), 0);
                    if self.trace { eprintln!("SIF RPC END deferred: clear client busy cd=0x{cd:08x} pkt_addr 0x{pkt_addr_cli:08x}->0"); }
                }
                let srv = self.rw(cd);
                if srv != 0 {
                    let mode = self.rw(srv.wrapping_add(0x10));
                    if mode & 1 != 0 {
                        self.ww(srv.wrapping_add(0x10), mode & !1);
                        if self.trace { eprintln!("SIF RPC END deferred: clear busy server=0x{srv:08x} mode 0x{mode:x}->0x{:x}", mode & !1); }
                    }
                }
            }
            let can_invoke = self.dmac_enabled_mask & (1u32 << 5) != 0 && self.dmac_handlers[5].is_some();
            if p2s && self.trace {
                eprintln!("SIF RPC END deferred DELIVERED pktbuf=0x{pktbuf:08x} cd=0x{:08x} orig=0x{:08x} invoke={}", words[7], words[8], can_invoke);
            }
            if can_invoke {
                let (handler, arg) = self.dmac_handlers[5].unwrap();
                self.invoke_recompiled(handler, 5, arg, 0);
            }
        }
    }

    fn sif_set_dchain(&mut self) -> u32 {
        // `sceSifSetDChain()` enables the SIF0 channel (0x184 = CHAIN|TIE|STR).
        self.io_write(0x1000_c000, 0x184);
        0
    }

    fn create_thread(&mut self) -> u32 {
        let id = self.next_sema;
        self.next_sema += 1;
        // `ee_thread_t` (ps2sdk): +4 = func, +8 = gp, +12 = stack_size,
        // +16 = stack, +20 = priority. The old code read `a1` (a register
        // of the wrapper, which by chance holds the stack for the 1st thread and
        // the entry for the 2nd).
        let param = self.u32(4);
        let entry = if param != 0 && param < 0x0200_0000 {
            self.rw(param.wrapping_add(4))
        } else {
            self.u32(5)
        };
        self.threads.insert(id, entry);
        let ra_t = self.u32(31);
        self.sema_create_log("CreateThread", id, ra_t, &format!("entry=0x{entry:08x}"));
        if self.trace && self.sif_log_left > 0 {
            self.sif_log_left -= 1;
            eprintln!("CREATE THREAD id={id} entry=0x{entry:08x} param=0x{:08x}", self.u32(4));
        }
        id as u32
    }

    /// `StartThread`: the FFX threads are daemons (mailbox 0x2f9168,
    /// CD 0x2d1db0, dispatchers 0x2d2060/0x2d21a8) that loop on
    /// WaitSema/PollSema. Running them inline blocks the main thread
    /// (budget exhausted, 70M syscalls, no progress). They are therefore
    /// queued and run in quanta from `syscall()` (round-robin
    /// turnstile): each quantum is bounded in steps and shares the
    /// budget with the main thread.
    fn start_thread(&mut self) -> u32 {
        let id = self.i32(4);
        let arg = self.u32(5);
        if let Some(entry) = self.threads.get(&id).copied() {
            if entry != 0 {
                self.pending_threads.push_back((id, entry, arg));
            }
            if self.trace {
                eprintln!("START THREAD queued id={id} entry=0x{entry:08x} arg=0x{arg:08x}");
            }
        }
        0
    }

    /// Runs one slice of a deferred thread (quantum bounded in steps).
    /// The thread is requeued at the back if its quantum is
    /// exhausted (daemon in an infinite loop); if it returns before, it
    /// has finished and is not requeued. The budget consumed is deducted from
    /// the budget of the main thread.
    fn run_pending_threads(&mut self) {
        // Mode 3: hack disabled (real threads in kthread.rs).
        if self.sched_mode == 3 {
            return;
        }
        // Never nest a quantum inside a handler/DECI2 already active.
        if self.irq_depth != 0 || self.pending_threads.is_empty() {
            return;
        }
        let Some((id, entry, arg)) = self.pending_threads.pop_front() else {
            return;
        };
        if entry == 0 {
            return;
        }
        let saved = self.steps_left;
        /// Bounded budget for a daemon (in `tick` blocks).
        const SLICE: u64 = 6000;
        self.steps_left = if saved == u64::MAX { SLICE } else { SLICE.min(saved) };
        let active = self.steps_left;
        // Entry stack of the thread = scratch stack of `invoke_recompiled`
        // (irq_depth set to 1).
        self.slice_entry_sp = Some(0x01f8_0000u32.wrapping_sub((self.irq_depth + 1) * 0x4000));
        self.slice_expired = false;
        self.slice_extra = 0;
        self.slice_grace_cap = if saved == u64::MAX {
            500_000_000
        } else {
            saved.saturating_sub(active).max(1)
        };
        let prev_th = SEMA_CUR_THREAD.swap(id, std::sync::atomic::Ordering::Relaxed);
        let ran = self.invoke_recompiled(entry, arg, 0, 0);
        SEMA_CUR_THREAD.store(prev_th, std::sync::atomic::Ordering::Relaxed);
        // Mode 2: slice voluntarily yielded (WaitSema on an empty sema):
        // only the budget actually consumed counts, and the thread is requeued.
        let yielded = self.slice_yielded;
        let expired = self.slice_expired && !yielded;
        let mut remaining = if yielded { self.slice_left_at_yield.min(active) } else { self.steps_left };
        let mut extra = if yielded { 0 } else { self.slice_extra };
        let finished_in_grace = expired && remaining > 0;
        if finished_in_grace {
            // Natural return during the grace: only the consumed part counts.
            extra = extra.saturating_sub(remaining);
            remaining = 0;
        }
        self.slice_entry_sp = None;
        self.slice_expired = false;
        self.slice_extra = 0;
        self.slice_yielded = false;
        self.slice_left_at_yield = 0;
        if saved == u64::MAX {
            self.steps_left = u64::MAX;
        } else {
            let used = active.saturating_sub(remaining.min(active)).saturating_add(extra);
            self.steps_left = saved.saturating_sub(used);
        }
        if self.trace {
            eprintln!(
                "THREAD SLICE id={id} entry=0x{entry:08x} ran={ran} remaining={remaining} extra={extra}"
            );
        }
        // Daemon that exhausts its quantum (remaining == 0): we requeue it.
        // A thread that returned naturally during the grace has finished.
        if ran && ((remaining == 0 && !finished_in_grace) || yielded) {
            self.pending_threads.push_back((id, entry, arg));
        }
    }

    /// One full round of the deferred threads: each one gets a slice.
    fn run_pending_round(&mut self) {
        let n = self.pending_threads.len();
        for _ in 0..n {
            if self.pending_threads.is_empty() {
                break;
            }
            self.run_pending_threads();
        }
    }

    /// Mode 2: a deferred thread waits on an empty semaphore; its slice
    /// ends here (without consuming the sema) and it restarts from its entry at the
    /// next round, or it calls WaitSema again.
    fn slice_force_yield(&mut self) {
        if self.slice_expired {
            // Already in grace: same exit as `slice_yield_point`.
            self.slice_extra = self.slice_extra.saturating_sub(self.steps_left);
            self.steps_left = 0;
            return;
        }
        self.slice_yielded = true;
        self.slice_left_at_yield = self.steps_left;
        self.slice_expired = true;
        self.steps_left = 0;
    }

    /// Triggers a VBlank: the game's INTC cause 2 handler (frame counter
    /// 0x78b100/0x78b110 via FUN_002d3e08, wake-up of workers 0..2).
    pub fn fire_vblank(&mut self) {
        // Start of VBlank: deferred barrier (end of the previous frame). The GS
        // thread keeps processing the current frame while the game
        // carries on. After this call the queue is empty: everything that follows in the
        // VBlank can read `Ctx::gs` / `Ctx::vu` without synchronization.
        self.gs_vbl_start();
        let _p = crate::prof::span(crate::prof::VBL);
        crate::frontend::vbl_begin();
        self.vblank_frames += 1;
        // FFX_EE_STATS: summary of the EE counters every 600 vblanks
        // since the first (a single boolean test without the variable).
        crate::ee_stats::note_vblank(self.vblank_frames, self.calls);
        // FFX_TICK_REASONS: summary of the reasons for the slow path every 50 frames.
        if tick_active_reasons() && self.vblank_frames % 50 == 0 {
            eprintln!("TICK-STATE tick_fast={} opt_tick={} vbl_guard={} ee6={} ee7={}",
                self.tick_fast, self.opt_tick, self.vbl_guard, ee6_active(), ee7_active());
            tick_reasons_resume();
        }
        self.vbl_guard_blocks = 0;
        // Watchdog: publishes the counter and the hardware state without slowing
        // the normal path (no effect if FFX_GUARD is absent).
        crate::guard::note_vblank(self.vblank_frames);
        crate::guard::publish_vblank(self);
        // Spread VIF1 transfer: one more slice per EE code block. The game
        // waits on the channel without yielding (recompiled wait loop), so
        // pumping only once per frame would block; here the cursor advances
        // while the CPU runs, and the RDRAM is re-read at each slice.
        if *VIF1_STREAM && self.vif1_chain.is_some() {
            self.vif1_chain_pump(vif1_dma_wpf());
        }
        // Faithful DMAC: safety net for the VIF1 stops (bit i) that the game
        // does not lift itself (no VIF1 interrupt delivered, see dmac.rs).
        if crate::dmac::active_value() {
            self.dma2_vbl();
        }
        // FFX_DUMP_AT=<addr>:<v1>,...: RDRAM dump when the counter reaches
        // a requested value (without the variable: a single branch).
        self.dump_at_check();
        // FFX_HIST_DUMP_VBL=<vbl>[,<top>]: histogram of the blocks at this VBlank.
        {
            static CFG: std::sync::OnceLock<Option<(u64, usize)>> = std::sync::OnceLock::new();
            if let Some((at, top)) = *CFG.get_or_init(|| {
                std::env::var("FFX_HIST_DUMP_VBL").ok().and_then(|v| {
                    let mut it = v.split(',');
                    let at: u64 = it.next()?.trim().parse().ok()?;
                    let top: usize = it.next().and_then(|t| t.trim().parse().ok()).unwrap_or(20);
                    Some((at, top))
                })
            }) {
                if self.vblank_frames == at {
                    let _pi = crate::prof::span(crate::prof::IO);
                    self.hist_dump(top);
                }
            }
        }
        crate::vu1p::exec::frameprobe::on_vbl(self.vblank_frames);
        if sema_dump_vbls().contains(&self.vblank_frames) {
            self.sema_dump("AT");
        }
        crate::mattrace::VBL.store(self.vblank_frames, std::sync::atomic::Ordering::Relaxed);
        // FFX_VU1_DUMP_AT=<vbl> + FFX_VU1_DUMP=<dir>: dump of the VU1 data memory
        // at a given VBlank (probe for a bit-by-bit comparison
        // with the RAM decoder). Without both variables, no effect.
        // Origin: historical probe FFX_VU1_DUMP_AT (lib.rs.bak-t15:3037).
        if let (Ok(vbl), Ok(folder_value)) = (
            std::env::var("FFX_VU1_DUMP_AT"),
            std::env::var("FFX_VU1_DUMP"),
        ) {
            if vbl.parse::<u64>().ok() == Some(self.vblank_frames) {
                let _ = std::fs::create_dir_all(&folder_value);
                let path_value = format!("{folder_value}/vu1_mem_at_{}.bin", self.vblank_frames);
                let _ = std::fs::write(&path_value, &self.vu.vif1.mem);
                eprintln!("VU1-DUMP-AT vbl={} -> {path_value}", self.vblank_frames);
            }
        }
        // F5 (save requested by the application at the previous VBlank).
        crate::frontend::f5_start_vbl(self);
        // FFX_SNAPSHOT_SAVE=<vbl>,<file>: writes the complete state at this VBlank.
        if let Some((at, path)) = crate::snapshot::save_cfg() {
            if self.vblank_frames == at {
                let _pi = crate::prof::span(crate::prof::IO);
                self.lle_join_up();
                if let Err(e) = self.snapshot_save(&path) {
                    eprintln!("SNAPSHOT-SAVE error at vbl {} ({path}): {e}", self.vblank_frames);
                }
            }
        }
        // FFX_SNAPSHOT_EVERY=<n>,<prefix>: periodic save <prefix><vbl>.bin
        // every <n> VBlanks (to advance through the history in steps).
        if let Some((every, prefix)) = crate::snapshot::every_cfg() {
            if every > 0 && self.vblank_frames % every == 0 {
                let path = format!("{prefix}{}.bin", self.vblank_frames);
                let _pi = crate::prof::span(crate::prof::IO);
                self.lle_join_up();
                if let Err(e) = self.snapshot_save(&path) {
                    eprintln!("SNAPSHOT-SAVE error at vbl {} ({path}): {e}", self.vblank_frames);
                }
            }
        }
        if self.vblank_frames >= 900 {
            ITRACE_ARMED.store(true, std::sync::atomic::Ordering::Relaxed);
        }
        // FFX_AUDIO=1: mixes 960 frames (50 vbl/s) to SDL2 or FFX_AUDIO_WAV; otherwise nothing.
        crate::sound::vblank_audio();
        // "Listen to my story" freeze: without a real IOP, clears the "sound busy" flags
        // 0x69BF94 / 0x69BF98 that only the IOP clears (sound.rs, FFX_SND_MBX_VBL, 0 = disabled).
        if !crate::iop::lle::enabled() {
            let now_mbx = self.vblank_frames;
            crate::sound::vblank_mailbox(self, now_mbx);
        }
        self.lle_vblank();
        // Delivers the deferred RPC ends produced by lle_vblank (e.g. 0x1001 fno 0).
        if self.p2s_resume() {
            self.dispatch_sif_dma_events();
        }
        // FFX_GS_FUNNEL=1: GS funnel (static counters, report every 10 vbl).
        crate::gs::funnel_vbl(self.vblank_frames);
        // FFX_GS_DRAW: opens/closes the rasterization of the upcoming frames (GS gate).
        // No more `gs_sync()` here: `gs_vbl_start()` has emptied the queue and the worker
        // receives no new one before control returns to the game code; `draw_vbl`
        // does not touch any GS state anyway (it sets a flag).
        self.gs.draw_vbl(self.vblank_frames);
        // 3D chain counters (per window): XGKICK emitted by the VU1 and
        // VIF1 UNPACKs whose payload is not zero. The counters and the VU1
        // memory belong to the GS thread (FFX_MTVU): the queue is emptied first.
        if *envflag::CHK_STATS && self.vblank_frames % 100 == 0 {
            self.gs_sync();
            let xk = XGKICKS.load(std::sync::atomic::Ordering::Relaxed);
            let un = UNPACK_NZ.load(std::sync::atomic::Ordering::Relaxed);
            let vm = self.vu.vif1.mem.iter().filter(|b| **b != 0).count();
            let fr = self.gs.reg(0x4c);
            let zb = self.gs.reg(0x4e);
            let te = self.gs.reg(0x47);
            let al = self.gs.reg(0x42);
            let fbp = fr & 0x1ff;
            let fbw = (fr >> 16) & 0x3f;
            let fpsm = (fr >> 24) & 0x3f;
            let zbp = zb & 0x1ff;
            let zpsm = (zb >> 24) & 0x3f;
            let rtot = self.gs.stat_rgba_total.max(1);
            let meio = [
                self.gs.stat_rgba_sum[0] / rtot,
                self.gs.stat_rgba_sum[1] / rtot,
                self.gs.stat_rgba_sum[2] / rtot,
                self.gs.stat_rgba_sum[3] / rtot,
            ];
            eprintln!(
                "VBL {} xgkick={} unpack_nz={} vu1mem_non_zeros={} prims={} pixels={} q_old={} itof={} kick_ok={} kick_bad={} unpack_low={} slot_min=0x{:x}",
                self.vblank_frames, xk, un, vm, self.gs.stat_prims, self.gs.stat_pixels,
                Q_OLD.load(std::sync::atomic::Ordering::Relaxed),
                ITOF_N.load(std::sync::atomic::Ordering::Relaxed),
                KICK_OK.load(std::sync::atomic::Ordering::Relaxed),
                KICK_BAD.load(std::sync::atomic::Ordering::Relaxed),
                UNPACK_LOW.load(std::sync::atomic::Ordering::Relaxed),
                UNPACK_MIN.load(std::sync::atomic::Ordering::Relaxed),
            );
            let fr = self.gs.reg(0x4c);
            let zb = self.gs.reg(0x4e);
            let te = self.gs.reg(0x47);
            let al = self.gs.reg(0x42);
            eprintln!(
                "VBL {} FRAME fbp=0x{:x} fbw={} psm={} ZBUF zbp=0x{:x} psm={} TEST=0x{:x} ALPHA=0x{:x} tme={} missing_texels={}",
                self.vblank_frames,
                fr & 0x1ff, (fr >> 16) & 0x3f, (fr >> 24) & 0x3f,
                zb & 0x1ff, (zb >> 24) & 0x3f, te, al,
                self.gs.stat_tme, self.gs.stat_texels_missing
            );
            if *envflag::STATS_SUMMARY {
                let cmds: Vec<String> = (0..128)
                    .filter(|&c| self.vu.vif1.cmd_count[c] > 0)
                    .map(|c| format!("{c:02x}:{}", self.vu.vif1.cmd_count[c]))
                    .collect();
                eprintln!("VBL {} VIF-CMDS-CUM {}", self.vblank_frames, cmds.join(" "));
                eprintln!("VBL {} {}", self.vblank_frames, self.vu.vif1.stats_line());
                let psm: Vec<String> = (0..64)
                    .filter(|&p| self.gs.local.trx_by_psm[p] > 0)
                    .map(|p| format!("psm{p:02x}:{}", self.gs.local.trx_by_psm[p]))
                    .collect();
                eprintln!("VBL {} TRX-PSM-CUM {}", self.vblank_frames, psm.join(" "));
            }
            // MTVU/MTGS report (`FFX_MTVU_STATS=1`), once per 100 VBlanks:
            // syncs (including those that waited), barriers, wait time,
            // worker occupancy (busy / idle) and **detail per call site**
            // (`mtgs::report_value`). Replaces the old display, which showed only
            // 4 counters and stayed silent because of the `gs_sync()` at the
            // entry of this block (see § 1 of the report).
            if crate::mtvu::active_value() {
                crate::mtgs::report_value(
                    self.vblank_frames,
                    self.mtgs.0.as_ref().map_or(0, |m| m.in_wait()),
                );
            }
            crate::prof::report_value("VBL", self.vblank_frames);
            if self.vblank_frames == 1000 {
                for ((st, nl, pr, eo), c) in kick_top() {
                    eprintln!("KICK-HIST start=0x{st:04x} NLOOP={nl} PRIM=0x{pr:03x} EOP={eo} n={c}");
                }
                if let Ok(g) = LATE_PKT.lock() {
                    if let Some((st, nl, pr, qws, len)) = g.as_ref() {
                        eprintln!("LATE-PKT start=0x{st:04x} NLOOP={nl} PRIM=0x{pr:03x} qwords={len}");
                        for (k, q) in qws.iter().enumerate() {
                            eprintln!("LATE-PKT [{k:02}] 0x{q:032x}");
                        }
                    }
                }
            }
        }
        // FFX_GS_RECORD=<dir>,<vbl>,...: recording of GSFR frames (gs_record.rs).
        // `on_vbl` takes `&mut self.gs`: the queue must be empty (catch-up) when
        // the deferred barrier is active. Without recording (`FFX_GS_RECORD`
        // absent), no flush is done: the variable is read only once.
        {
            static REC: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
            if *REC.get_or_init(|| std::env::var_os("FFX_GS_RECORD").is_some()) {
                self.gs_sync();
            }
        }
        crate::gs_record::on_vbl(self.vblank_frames, &mut self.gs, &self.gs_priv);
        // FFX_GS_VBL=<dir>: image of the display buffer at each VBlank
        // (FFX_GS_VBL_EVERY=N for the spacing, default 20).
        if let Ok(dir) = std::env::var("FFX_GS_VBL") {
            let every: u64 = std::env::var("FFX_GS_VBL_EVERY").ok().and_then(|v| v.parse().ok()).unwrap_or(20);
            if every > 0 && self.vblank_frames % every == 0 {
                let _ = std::fs::create_dir_all(&dir);
                let p = format!("{dir}/vbl_{:05}.ppm", self.vblank_frames);
                // Capture = observable output: full catch-up, otherwise the
                // deferred barrier of one frame would shift the image by one VBlank.
                self.gs_sync();
                let _pi = crate::prof::span(crate::prof::IO);
                self.gs.dump_now(&p);
            }
        }
        // FFX_VU1_DUMP_AT=<vbl> + FFX_VU1_DUMP=<dir>: VU1 data memory (and
        // microcode) at a precise vbl, instead of the first MSCAL.
        if let (Ok(t), Ok(dir)) = (std::env::var("FFX_VU1_DUMP_AT"), std::env::var("FFX_VU1_DUMP")) {
            if t.parse::<u64>().ok() == Some(self.vblank_frames) {
                // VU1 memory/microcode: belong to the GS thread (FFX_MTVU).
                self.gs_sync();
                let _ = std::fs::create_dir_all(&dir);
                let _ = std::fs::write(format!("{dir}/vu1_mem_at_{}.bin", self.vblank_frames), &self.vu.vif1.mem);
                let _ = std::fs::write(format!("{dir}/vu1_micro_at_{}.bin", self.vblank_frames), &self.vu.vif1.micro);
                let nz = self.vu.vif1.mem.iter().filter(|b| **b != 0).count();
                eprintln!("VU1-DUMP-AT vbl={} mem_non_zeros={nz} -> {dir}", self.vblank_frames);
            }
        }
        // `FFX_FPS60_CAM=1`: VU1 camera probe (preliminary step of the
        // re-render with interpolated camera). Without the variable: one test, zero cost.
        if *envflag::FPS60_CAM {
            self.probe_cam();
        }
        self.pad_script_vblank();
        if let Some((h, a)) = self.intc_handlers[2] {
            if self.vblank_frames <= 3 {
                eprintln!("VBLANK frame={} handler=0x{h:08x}", self.vblank_frames);
            }
            self.invoke_recompiled(h, a, 0, 0);
        }
        self.fire_alarms();
        // FFX_CD_VBL=1: deliver the end of the CD read at each VBlank, instead
        // of waiting for the game to pass through FUN_00163710 again (PCSX2 passes
        // through it once per frame after frame 0x46D).
        if self.cd_read_done && self.cd_vbl_deliver {
            self.deliver_cd_read();
        }
        if std::mem::take(&mut self.cd_pause_finished) {
            let cb = self.rw(0x0078_d600);
            if cb != 0 {
                self.invoke_recompiled(cb, 7, 0, 0);
            }
        }
        // End of VBlank: posts the barrier (awaited at the next VBlank) instead
        // of waiting for all the GS work of the current frame. `FFX_MTGS_LAG=0`
        // restores the full flush.
        self.gs_vbl_end();
        // FFX_RERENDER=1: produces the intermediate image by replaying the last
        // VIF1 stream with the interpolated camera, then stores the starting state
        // of the frame that has just finished for the next VBlank. With FFX_FPS,
        // it is `frontend::on_vblank` that requests a render by factor `t`;
        // here we only keep the preparation of the base state.
        if crate::rerender::active_value() {
            if !crate::presentation::presentation_generalized() {
                crate::rerender::rendering_intermediate(self, self.vblank_frames, crate::rerender::t_interp());
            }
            self.gs_sync();
            crate::rerender::prepare_base(&self.vu, &self.gs, &self.gs_priv);
        }
        // Window: paces the VBlank on the host clock at FFX_VBL_HZ (50 Hz).
        self.pace_vblank();
        crate::frontend::on_vblank(self);
    }

    /// `FFX_FPS60_CAM=1`: VU1 camera probe — measurable step of the real
    /// B1 (re-render with interpolated camera). Reads the view matrix in the VU1
    /// data memory (`cam::VIEW_QW`, location measured on real dumps),
    /// computes the position, the gap with the previous image and the
    /// interpolated position at mid-image, then logs a `FPS60-CAM` line every
    /// `FFX_FPS60_CAM_EVERY` VBlanks. Diagnostic only: changes nothing.
    fn probe_cam(&mut self) {
        use std::sync::Mutex;
        /// (last view matrix, number of images where the camera moved, images seen)
        static STATE: Mutex<Option<([[f32; 4]; 4], u64, u64)>> = Mutex::new(None);
        // The VU1 memory belongs to the GS thread (`FFX_MTVU`): we synchronize it.
        self.gs_sync();
        let cur = match crate::cam::read_value(&self.vu.vif1.mem, crate::cam::VIEW_QW) {
            Some(m) => m,
            None => return,
        };
        let mut g = match STATE.lock() {
            Ok(g) => g,
            Err(_) => return,
        };
        let (gap, interp, move_value, seen_value) = match *g {
            Some((prev, move_value, seen_value)) => {
                let e = crate::cam::gap_max(&prev, &cur);
                (
                    e,
                    crate::cam::interpolate(&prev, &cur, 0.5),
                    move_value + u64::from(e > 0.01),
                    seen_value + 1,
                )
            }
            None => (0.0, cur, 0, 1),
        };
        *g = Some((cur, move_value, seen_value));
        if self.vblank_frames % *envflag::FPS60_CAM_EVERY == 0 {
            let p = crate::cam::position(&cur);
            let i = crate::cam::position(&interp);
            eprintln!(
                "FPS60-CAM vbl={} pos=({:.2},{:.2},{:.2}) gap={:.4} interp=({:.2},{:.2},{:.2}) movement={}/{} images",
                self.vblank_frames, p[0], p[1], p[2], gap, i[0], i[1], i[2], move_value, seen_value
            );
        }
    }

    /// Paces the VBlank on the host clock at 50 Hz as soon as there is a window,
    /// whatever `FFX_FPS` (which only concerns the presentation).
    /// In test mode without a window (`FFX_PLAY_NOSDL`), nothing is paced unless
    /// explicitly requested (`FFX_PACE=1`, `FFX_PACE_FORCE=1`): the scripts want
    /// maximum speed. `FFX_PACE=0` explicitly disables it.
    ///
    /// All pacing goes through `crate::pace::wait_for_vblank`: a single
    /// clock with absolute deadlines, at `vbl_hz()` = `FFX_VBL_HZ`. The presentation
    /// rhythm is decided separately by `crate::presentation`.
    /// `FFX_PACE_SPIN=0` keeps the exact historical path (see frame_pacing.rs).
    fn pace_vblank(&self) {
        if !crate::frame_pacing::pace_required() || crate::frame_pacing::PASS.load(std::sync::atomic::Ordering::Relaxed) {
            return;
        }
        crate::frame_pacing::wait_for_vblank(self.vblank_frames, vbl_hz() * crate::frame_pacing::SPEED.load(std::sync::atomic::Ordering::Relaxed) as f64 / 100.0);
    }

    /// Delivery of the end of a CD read: libcdvd callback then SignalSema.
    fn deliver_cd_read(&mut self) {
        let _rwg = rw_ctx_enter(|| Some("CD-DELIVER".to_string()));
        self.cd_read_done = false;
        self.maj_tick_fast();
        // cbSema = 0: the n-command is no longer in progress.
        self.ww(0x0056_63f0, 0);
        // Callback CD (`lui 0x79; -0x2a00` = 0x78d600).
        let cb = self.rw(0x0078_d600);
        if self.trace {
            eprintln!("CD READ DONE cb=0x{cb:08x} vbl={}", self.vblank_frames);
        }
        if cb != 0 {
            self.invoke_recompiled(cb, 1, 0, 0);
        }
        // SignalSema(nCmdSemaId) like _CdCallbackLoop.
        let id = self.rw(0x0056_63e8) as i32;
        if let Some((_, max, count)) = self.semas.get_mut(&id) {
            if *count < *max {
                *count += 1;
            }
        }
        self.sema_ev("INT-CDSIG", id, 0, 0, self.pc, None, 0);
    }

    /// Target log of a semaphore (`FFX_SEMA_WATCH=<id>`).
    fn sema_watch_log(&mut self, what: &str, id: i32) {
        if self.sema_watch == Some(id) && self.sema_watch_left > 0 {
            self.sema_watch_left -= 1;
            eprintln!(
                "SEMA {what} id={id} pc=0x{:08x} ra=0x{:08x} depth={} slice={} count={:?} vbl={}",
                self.pc,
                self.u32(31),
                self.irq_depth,
                self.slice_entry_sp.is_some(),
                self.semas.get(&id).map(|s| s.2),
                self.vblank_frames
            );
        }
    }

    /// Mode 2: blocking semantics approximating `WaitSema`.
    /// - counter > 0: consumes;
    /// - deferred thread: yields its slice (restarts from its entry later);
    /// - main thread on the global sema: advances VBlank + threads
    ///   until the signal from worker 0 (FUN_002d2010 signals if a thread waits);
    /// - other semas on the main thread: no blocking (the IOP replies
    ///   are synthesized synchronously).
    fn wait_sema_blocking(&mut self, id: i32) -> u32 {
        let Some((_, _, count)) = self.semas.get_mut(&id) else {
            return 0xFFFF_FFFF;
        };
        if *count > 0 {
            *count -= 1;
            self.sema_watch_log("WAIT ok", id);
            return 0;
        }
        let in_slice = self.slice_entry_sp.is_some() && self.irq_depth == 1;
        if in_slice {
            self.sema_watch_log("WAIT yield", id);
            self.slice_force_yield();
            return 0;
        }
        let global_sema = self.rw(0x0078_ac80) as i32;
        if self.irq_depth == 0 && id == global_sema {
            self.sema_watch_log("WAIT block", id);
            *self.sema_waiters.entry(id).or_default() += 1;
            let mut rounds = 0u32;
            loop {
                // FFX_VBL_ONCE=1 (test 15/11, NOTES 29.46): a single VBlank per wait on the global semaphore,
                // instead of one per scheduling round (2 rounds/frame => 2 VBlanks per game frame, which
                // doubles the duration of script waits counted in passes, e.g. intro "push 240 ; cmd 0x0000").
                if rounds == 0 || !*envflag::VBL_ONCE {
                    self.fire_vblank();
                }
                self.run_pending_round();
                rounds += 1;
                let c = self.semas.get(&id).map(|s| s.2).unwrap_or(0);
                if c > 0 || rounds >= 8 || self.steps_left == 0 {
                    break;
                }
            }
            if let Some(w) = self.sema_waiters.get_mut(&id) {
                *w = w.saturating_sub(1);
            }
            if let Some((_, _, count)) = self.semas.get_mut(&id) {
                if *count > 0 {
                    *count -= 1;
                } else {
                    self.sema_block_timeouts += 1;
                }
            }
            return 0;
        }
        self.sema_watch_log("WAIT pass", id);
        0
    }

    /// Wait point of a deferred thread (`WaitSema`, `SleepThread`).
    /// If the quantum is exhausted and the call comes from the main loop
    /// of the thread (stack less than 0x100 bytes from the entry, so
    /// outside any callback), the slice ends here: `steps_left = 0`
    /// brings the recompiled code back at the next block. Returns `true` if
    /// the slice is cut (the caller must then not consume).
    fn slice_yield_point(&mut self) -> bool {
        // Mode 3: no slices (hack disabled).
        if self.sched_mode == 3 {
            return false;
        }
        let Some(esp) = self.slice_entry_sp else {
            return false;
        };
        if !self.slice_expired || self.irq_depth != 1 {
            return false;
        }
        let sp = self.u32(29);
        if esp.wrapping_sub(sp) <= 0x100 {
            // Unused grace returned to the budget.
            self.slice_extra = self.slice_extra.saturating_sub(self.steps_left);
            self.steps_left = 0;
            return true;
        }
        false
    }

    fn setup_thread(&mut self) -> u32 {
        let gp = self.u32(4);
        let stack = self.u32(5);
        let size = self.u32(6) as i32;
        if gp != 0 {
            self.set32(28, gp);
        }
        let mut sp = self.u32(29);
        if stack == 0xFFFF_FFFF {
            sp = if size > 0 {
                (RAM_SIZE as u32).saturating_sub(size as u32)
            } else {
                RAM_SIZE as u32
            };
        } else if stack != 0 {
            sp = if size > 0 {
                stack.wrapping_add(size as u32)
            } else {
                stack
            };
        }
        sp &= !0xf;
        sp
    }

    fn setup_heap(&mut self) -> u32 {
        let raw = self.u32(4);
        let size = self.u32(5);
        let base = raw.wrapping_add(0xf) & !0xf;
        let mut limit = DEFAULT_HEAP_END;
        if size != 0 && size != 0xFFFF_FFFF {
            let candidate = base as u64 + size as u64;
            limit = candidate.min(DEFAULT_HEAP_END as u64) as u32;
        }
        if limit <= base {
            limit = DEFAULT_HEAP_END;
        }
        self.heap_base = base;
        self.heap_end = limit;
        base
    }

    /// Trace of a semaphore call (`FFX_SEMA_TRACE`).
    fn sema_ev(&self, what: &str, id: i32, v1: u32, ra: u32, pc: u32, pre: Option<u32>, ret: u32) {
        if !sema_trace_on(id) || SEMA_TRACE_LEFT.load(std::sync::atomic::Ordering::Relaxed) == 0 {
            return;
        }
        SEMA_TRACE_LEFT.fetch_sub(1, std::sync::atomic::Ordering::Relaxed);
        eprintln!(
            "SEMA-TRACE vbl={} {what} id={id} v1=0x{v1:x} thread={} ra=0x{ra:08x} pc=0x{pc:08x} pre={pre:?} ret=0x{ret:08x} post={:?} exists={} irq={} slice={} yield={}",
            self.vblank_frames,
            SEMA_CUR_THREAD.load(std::sync::atomic::Ordering::Relaxed),
            self.semas.get(&id).map(|s| s.2),
            self.semas.contains_key(&id),
            self.irq_depth,
            self.slice_entry_sp.is_some(),
            self.slice_yielded,
        );
    }

    /// Creation of an object (sema, thread, event flag): they all share next_sema.
    fn sema_create_log(&self, what: &str, id: i32, ra: u32, extra: &str) {
        if sema_trace_ids().is_empty() {
            return;
        }
        eprintln!("SEMA-CREATE vbl={} {what} id={id} ra=0x{ra:08x} {extra}", self.vblank_frames);
    }

    /// Last WaitSema wait of each thread (0 = main), for the dump.
    fn sema_note_wait(&self, id: i32, pre: Option<u32>, ret: u32) {
        if sema_trace_ids().is_empty() {
            return;
        }
        let th = SEMA_CUR_THREAD.load(std::sync::atomic::Ordering::Relaxed);
        let yl = if self.slice_yielded { " YIELD" } else { "" };
        let s = format!("WaitSema({id}) vbl={} pre={pre:?} ret=0x{ret:08x}{yl}", self.vblank_frames);
        if let Ok(mut m) = SEMA_LAST_WAIT.lock() {
            m.insert(th, s);
        }
    }

    /// Dump (`FFX_SEMA_DUMP_AT`): tracked semas, all semas, threads, queue, globals.
    fn sema_dump(&mut self, tag: &str) {
        eprintln!("SEMA-DUMP {tag} vbl={} semas_count={} next_sema={}", self.vblank_frames, self.semas.len(), self.next_sema);
        for &id in sema_trace_ids() {
            match self.semas.get(&id) {
                Some((init, max, count)) => eprintln!("  sema tracking {id}: EXISTS init={init} max={max} count={count}"),
                None => eprintln!("  sema tracking {id}: ABSENT from the semas (thread={:?})", self.threads.get(&id)),
            }
        }
        let mut all: Vec<(i32, (u32, u32, u32))> = self.semas.iter().map(|(k, v)| (*k, *v)).collect();
        all.sort();
        for (id, (init, max, count)) in &all {
            eprintln!("  sema {id}: init={init} max={max} count={count}");
        }
        for (name, addr) in [
            ("globalSema", 0x0078_ac80u32),
            ("cbSema", 0x0056_63e0),
            ("nCmdSema", 0x0056_63e8),
            ("pollSema", 0x0056_63ec),
            ("cbFlag", 0x0056_63f0),
            ("cbFn", 0x0078_d600),
            ("cnt_78b100", 0x0078_b100),
            ("cdEtat_591ec0", 0x0059_1ec0),
            ("pollFlag_5663c8", 0x0056_63c8),
            ("helper_78c000", 0x0078_c000),
        ] {
            eprintln!("  mem {name} @0x{addr:08x} = 0x{:08x}", self.rw(addr));
        }
        let ready: Vec<i32> = self.pending_threads.iter().map(|t| t.0).collect();
        eprintln!("  ready thread queue (ids) = {ready:?}");
        let last = SEMA_LAST_WAIT.lock().map(|m| m.clone()).unwrap_or_default();
        let mut tids: Vec<i32> = self.threads.keys().copied().collect();
        tids.sort();
        for id in tids {
            let entry = self.threads[&id];
            let st = if ready.contains(&id) { "READY(file)" } else { "not in queue" };
            eprintln!("  thread id={id} entry=0x{entry:08x} {st} last={}", last.get(&id).map(|s| s.as_str()).unwrap_or("-"));
        }
        eprintln!("  main last={}", last.get(&0).map(|s| s.as_str()).unwrap_or("-"));
    }

    fn create_sema(&mut self) -> u32 {
        let addr = self.u32(4);
        if addr == 0 {
            return 0xFFFF_FFFF;
        }
        let init = self.rw(addr.wrapping_add(8));
        let max = self.rw(addr.wrapping_add(4));
        if self.trace {
            eprintln!("CREATESEMA addr=0x{addr:08x} attr=0x{:08x} max={max} init={init} [+0]=0x{:08x}", self.rw(addr), self.rw(addr.wrapping_add(12)));
        }
        let id = if self.sema_lowest {
            let mut n = 0i32;
            while self.sema_ids_in_use.contains(&n) {
                n += 1;
            }
            self.sema_ids_in_use.insert(n);
            n
        } else {
            let id = self.next_sema;
            self.next_sema += 1;
            id
        };
        self.semas.insert(id, (init, max, init));
        let ra_c = self.u32(31);
        self.sema_create_log("CreateSema", id, ra_c, &format!("init={init} max={max} addr=0x{addr:08x}"));
        id as u32
    }

    fn delete_sema(&mut self) -> u32 {
        let id = self.i32(4);
        self.sema_ids_in_use.remove(&id);
        if self.semas.remove(&id).is_some() { 0 } else { 0xFFFF_FFFF }
    }

    fn signal_sema(&mut self) -> u32 {
        let id = self.i32(4);
        let v1 = self.u32(3);
        let ra = self.u32(31);
        let pc = self.pc;
        let pre = self.semas.get(&id).map(|s| s.2);
        let ret = self.signal_sema_core();
        self.sema_ev("SignalSema", id, v1, ra, pc, pre, ret);
        ret
    }

    fn signal_sema_core(&mut self) -> u32 {
        let id = self.i32(4);
        *self.sema_signal_counts.entry(id).or_default() += 1;
        self.sema_watch_log("SIGNAL", id);
        if let Some((_, max, count)) = self.semas.get_mut(&id) {
            if *count < *max {
                *count += 1;
            }
        }
        // libcdvd CD callback: the _CdCallbackLoop thread is deferred
        // (StartThread), so it is our Signal that must invoke
        // sceCdCallbackFunc (pointer at 0x78d600, arg CdCallbackNum at
        // 0x566414), as WaitSema(callbackSema) would do in that thread.
        // (`lui 0x79; -0x2a00` = 0x78d600, signed offset!)
        let cb_sema = self.rw(0x0056_63e0) as i32;
        if id != 0 && id == cb_sema && self.irq_depth < 8 {
            let cb = self.rw(0x0078_d600);
            let num = self.rw(0x0056_6414);
            if cb != 0 {
                if let Some((_, _, c)) = self.semas.get_mut(&id) {
                    if *c > 0 {
                        *c -= 1;
                    }
                }
                if self.trace {
                    eprintln!("CD CB signal id={id} cb=0x{cb:08x} num={num}");
                }
                if num == 7 {
                    self.cd_pause_finished = true;
                } else {
                    self.invoke_recompiled(cb, num, 0, 0);
                }
                // End of the `_Cdvd_cbLoop` round: g_SceCdBusyFlag = 0, otherwise `sceCdSync` refuses any
                // next read (cutscenes frozen on their first image).
                self.ww(0x0056_63f0, 0);
                return 0;
            }
        }
        if self.semas.contains_key(&id) {
            0
        } else {
            0xFFFF_FFFF
        }
    }

    fn wait_sema(&mut self) -> u32 {
        let id = self.i32(4);
        let v1 = self.u32(3);
        let ra = self.u32(31);
        let pc = self.pc;
        let pre = self.semas.get(&id).map(|s| s.2);
        let ret = self.wait_sema_core();
        self.sema_ev("WaitSema", id, v1, ra, pc, pre, ret);
        self.sema_note_wait(id, pre, ret);
        ret
    }

    fn wait_sema_core(&mut self) -> u32 {
        // Mode 3: the WaitSema path goes through kthread.rs, never through the global_sema block.
        if self.sched_mode == 3 {
            return self.kt_syscall(0x44).unwrap_or(0xFFFF_FFFF);
        }
        let id = self.i32(4);
        *self.sema_wait_counts.entry(id).or_default() += 1;
        if self.slice_yield_point() {
            // Slice cut at the wait: the thread will restart from its
            // entry and call WaitSema again; consume nothing.
            return 0;
        }
        if self.sched_mode == 2 {
            return self.wait_sema_blocking(id);
        }
        self.sema_watch_log("WAIT", id);
        // Workaround for the deferred dispatcher (see start_thread): the main
        // thread waits on the global sema 0x78ac80; the handler that
        // increments the counter 0x78b100 (FUN_002d3e08, via the dispatcher
        // FUN_002d21a8) is run by slice, but the counter is read
        // here; we also simulate the signal of the libcdvd Poll sema (0x5663ec)
        // and the refill of the semas. The CD state (0x591ec0/0x591ec4) is now
        // driven by the real callback FUN_0015b808 (via tick, 0x78d600).
        let global_sema = self.rw(0x0078_ac80) as i32;
        if id != 0 && id == global_sema {
            let c = self.rw(0x0078_b100);
            self.ww(0x0078_b100, c.wrapping_add(1));
            // 64-bit counter (`lui 0x79; -20208` = 0x78b110, signed offset).
            let q = self.rq(0x0078_b110);
            self.wq(0x0078_b110, q.wrapping_add(1));
            // Also signal the libcdvd Poll sema (0x5663ec) that the
            // deferred dispatcher would have signalled, and switch the CD state
            // 0x591ec0/0x591ec4 to ready (1,0): the CD callback
            // FUN_0015b808 (deferred thread) is the only one to do it, without
            // it FUN_0015b850 loops on -1 and FUN_00163710 returns 1.
            self.ww(0x0059_1ec0, 1);
            self.ww(0x0059_1ec4, 0);
            let poll_sema = self.rw(0x0056_63ec) as i32;
            if let Some((_, max, count)) = self.semas.get_mut(&poll_sema) {
                if *count < *max {
                    *count += 1;
                }
            }
            self.sema_ev("INT-POLLINC", poll_sema, 0, 0, self.pc, None, 0);
            if self.sched_mode == 1 {
                // Corrected scheduling: let the ready threads run (workers,
                // dispatcher) and trigger a VBlank, instead of re-arming everything.
                self.run_pending_threads();
                if let Some((h, a)) = self.intc_handlers[2] {
                    self.invoke_recompiled(h, a, 0, 0);
                }
            } else {
                for (_, max, count) in self.semas.values_mut() {
                    *count = *max;
                }
            }
            if self.trace {
                eprintln!("WAIT global sema id={id} -> counter 0x78b100={}", c.wrapping_add(1));
            }
            return 0;
        }
        if let Some((_, _, count)) = self.semas.get_mut(&id) {
            if *count > 0 {
                *count -= 1;
            }
            0
        } else {
            0xFFFF_FFFF
        }
    }

    fn poll_sema(&mut self) -> u32 {
        let id = self.i32(4);
        let v1 = self.u32(3);
        let ra = self.u32(31);
        let pc = self.pc;
        let pre = self.semas.get(&id).map(|s| s.2);
        let ret = self.poll_sema_core();
        self.sema_ev("PollSema", id, v1, ra, pc, pre, ret);
        ret
    }

    fn poll_sema_core(&mut self) -> u32 {
        // `PollSema` returns the semaphore id if the counter is
        // decremented, -1 otherwise (EE convention).
        let id = self.i32(4);
        let mc_sema = self.rw(0x0056_638c) as i32;
        let mc_cmd = self.rw(0x0056_6388);
        let mc_init = self.rw(0x0078_c024);
        let vbl = self.vblank_frames;
        if let Some((_, _, count)) = self.semas.get_mut(&id) {
            if *count > 0 {
                *count -= 1;
                id as u32
            } else {
                static MC_STUCK: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
                if id == mc_sema {
                    let n = MC_STUCK.fetch_add(1, std::sync::atomic::Ordering::Relaxed) + 1;
                    if mc_cmd == 0 && mc_init != 0 && !MC_SNAP_RECOVERED.load(std::sync::atomic::Ordering::Relaxed) && n > 50 {
                        MC_STUCK.store(0, std::sync::atomic::Ordering::Relaxed);
                        MC_SNAP_RECOVERED.store(true, std::sync::atomic::Ordering::Relaxed);
                        if std::env::var("FFX_MC_TRACE").map(|v| v != "0").unwrap_or(false) {
                            eprintln!("MC-CARD recup PollSema id={id} vbl={vbl}");
                        }
                        return id as u32;
                    }
                    if mc_cmd != 0 || mc_init == 0 {
                        MC_STUCK.store(0, std::sync::atomic::Ordering::Relaxed);
                    }
                }
                0xFFFF_FFFF
            }
        } else {
            0xFFFF_FFFF
        }
    }

    fn refer_sema_status(&mut self) -> u32 {
        let id = self.i32(4);
        let out = self.u32(5);
        if let Some((init, max, count)) = self.semas.get(&id).copied() {
            if out != 0 {
                // ee_sema_t : count, max_count, init_count, wait_threads, attr, option.
                let waiters = self.sema_waiters.get(&id).copied().unwrap_or(0);
                self.ww(out, count);
                self.ww(out.wrapping_add(4), max);
                self.ww(out.wrapping_add(8), init);
                self.ww(out.wrapping_add(12), waiters);
                self.ww(out.wrapping_add(16), 0);
                self.ww(out.wrapping_add(20), 0);
            }
            0
        } else {
            0xFFFF_FFFF
        }
    }

    fn create_event_flag(&mut self) -> u32 {
        let id = self.next_sema;
        self.next_sema += 1;
        let ra_e = self.u32(31);
        self.sema_create_log("CreateEventFlag", id, ra_e, "");
        id as u32
    }

    fn copy_mem(&mut self) -> u32 {
        let dest = self.u32(4);
        let src = self.u32(5);
        let size = self.u32(6);
        for i in 0..size {
            let b = self.rb(src.wrapping_add(i));
            self.wb(dest.wrapping_add(i), b);
        }
        0
    }

    fn get_entry_address(&mut self) -> u32 {
        let n = self.u32(4);
        let addr = SYSCALL_TABLE.wrapping_add(n.wrapping_mul(4));
        self.rw(addr)
    }

    fn set_syscall(&mut self) -> u32 {
        let index = self.u32(4);
        let handler = self.u32(5);
        let addr = SYSCALL_TABLE.wrapping_add(index.wrapping_mul(4));
        self.ww(addr, handler);
        0
    }

    /// SIF `sceSifSetDma(dmat, count)` / `sceSifSetDChain(dmat, count)`
    /// (syscalls 0x77/0x78): `dmat` designates `count` structures
    /// `{src, dest, size, attr}` (16 bytes). Instant IOP model: the transfer
    /// is considered finished immediately (no copy, to avoid corrupting
    /// RAM: src/dest may designate IOP space). Returns the official
    /// `trid` `(generation<<16)|count` (non-zero: the game
    /// retries as long as it gets 0).
    fn sif_set_dma(&mut self) -> u32 {
        let _rwg = rw_ctx_enter(|| Some("SIF-DMA".to_string()));
        let dmat = self.u32(4);
        let count = self.u32(5);
        let n = count.min(32);
        if self.trace {
            for i in 0..n {
                let base = dmat.wrapping_add(i * 16);
                let src = self.rw(base);
                let dst = self.rw(base.wrapping_add(4));
                let size = self.rw(base.wrapping_add(8));
                let attr = self.rw(base.wrapping_add(0xc));
                eprintln!("SIF DMA[{i}] src=0x{src:08x} dst=0x{dst:08x} size=0x{size:08x} attr=0x{attr:08x}");
            }
        }
        if n == 0 || dmat == 0 {
            return 0;
        }

        self.sif_dma_gen = self.sif_dma_gen.wrapping_add(1).max(1);
        self.sif_dma_pending_events = self.sif_dma_pending_events.saturating_add(1);
        // Instant IOP (measured: 64-byte packet, word0 = size, word7 =
        // EE job pointer): the IOP reply is signalled by
        // [job+0x24] = 1, poll field read by FUN_002e1420 at 0x002e154c/0x002e15b0.
        // The address may be in cached segment (0x2.......): we normalize it.
        let norm = |x: u32| if (0x2000_0000..0x2200_0000).contains(&x) { x & 0x01ff_ffff } else { x };
        // Emulated IOP: EE -> IOP DATA transfers are copied into its RAM
        // (SIF command packets are handled further down, without copy).
        for i in 0..n {
            let base = dmat.wrapping_add(i * 16);
            let src = norm(self.rw(base));
            let dst = self.rw(base.wrapping_add(4));
            let size = self.rw(base.wrapping_add(8));
            if src != 0 && size != 0 {
                self.lle_sif_dma(src, dst, size);
            }
        }
        for i in 0..n {
            let src = self.rw(dmat.wrapping_add(i * 16));
            if src == 0 {
                continue;
            }
            let pkt_size = self.rw(src);
            let job = norm(self.rw(src.wrapping_add(0x1c)));
            if (4..=0x1000).contains(&pkt_size) && job != 0 && job < 0x0200_0000 {
                let ack = job.wrapping_add(0x24);
                if self.rw(ack) == 0 {
                    self.ww(ack, 1);
                    if self.trace {
                        eprintln!("SIF ACK: [0x{ack:08x}] = 1 (job 0x{job:08x})");
                    }
                }
            }
            let cid = self.rw(src.wrapping_add(8));
            // TEMP: full dump to identify the FFX RPC structure.
            if self.trace && (cid == 0x8000_000a || pkt_size == 0x40 || pkt_size == 0x400 || src == 0x0079_3dc0) {
                if src == 0x0079_3dc0 {
                    let word1 = self.rw(src.wrapping_add(4));
                    let mut ptrs = String::new();
                    for j in 0..64 {
                        let b = self.rb(word1.wrapping_add(j as u32));
                        if b == 0 {
                            break;
                        }
                        ptrs.push(b as char);
                    }
                    eprintln!("SIF CMDBUF ptrstr=0x{word1:08x} str={ptrs:?}");
                    let mut nz = Vec::new();
                    for j in 0..2076 {
                        let b = self.rb(src.wrapping_add(j as u32));
                        if b != 0 {
                            nz.push(j);
                        }
                    }
                    eprintln!(
                        "SIF CMDBUF nz count={} indices={:?}",
                        nz.len(),
                        &nz[..nz.len().min(80)]
                    );
                }
                let mut words = [0u32; 16];
                for (j, word) in words.iter_mut().enumerate() {
                    *word = self.rw(src.wrapping_add((j * 4) as u32));
                }
                eprintln!(
                    "SIF RPC PKT src=0x{src:08x} words=[0x{:08x},0x{:08x},0x{:08x},0x{:08x},0x{:08x},0x{:08x},0x{:08x},0x{:08x},0x{:08x},0x{:08x},0x{:08x},0x{:08x},0x{:08x},0x{:08x},0x{:08x},0x{:08x}]",
                    words[0], words[1], words[2], words[3], words[4], words[5], words[6], words[7],
                    words[8], words[9], words[10], words[11], words[12], words[13], words[14], words[15]
                );
                if job != 0 && job < 0x0200_0000 {
                    eprintln!(
                        "SIF RPC JOB job=0x{job:08x} words=[0x{:08x},0x{:08x},0x{:08x},0x{:08x},0x{:08x},0x{:08x},0x{:08x},0x{:08x},0x{:08x},0x{:08x},0x{:08x},0x{:08x}]",
                        self.rw(job),
                        self.rw(job.wrapping_add(4)),
                        self.rw(job.wrapping_add(8)),
                        self.rw(job.wrapping_add(12)),
                        self.rw(job.wrapping_add(16)),
                        self.rw(job.wrapping_add(20)),
                        self.rw(job.wrapping_add(24)),
                        self.rw(job.wrapping_add(28)),
                        self.rw(job.wrapping_add(32)),
                        self.rw(job.wrapping_add(36)),
                        self.rw(job.wrapping_add(40)),
                        self.rw(job.wrapping_add(44)),
                    );
                }
            }
            self.sif_last_send = if i > 0 {
                norm(self.rw(dmat.wrapping_add((i - 1) * 16)))
            } else {
                0
            };
            self.synthesize_sif_rpc_response(src, norm);
            if cid == 0x8000_000a {
                let recvbuf = norm(self.rw(src.wrapping_add(40)));
                let rsize = self.rw(src.wrapping_add(44));
                let rpc_number = self.rw(src.wrapping_add(32));
                if recvbuf == 0x0079_5140 && rsize == 4 {
                    if self.trace {
                        eprintln!("SIF RPC IOP verify rpc_number=0x{rpc_number:08x} recvbuf=0x{recvbuf:08x}");
                    }
                    // "2340" ASCII LE: first byte 0x32...
                    self.wb(recvbuf, 0x32);
                    self.wb(recvbuf.wrapping_add(1), 0x33);
                    self.wb(recvbuf.wrapping_add(2), 0x34);
                    self.wb(recvbuf.wrapping_add(3), 0x30);
                    if self.trace {
                        eprintln!("SIF RPC IOP: [0x{recvbuf:08x}] <- \"2340\" (rpc_number=0x{:08x})", self.rw(src.wrapping_add(32)));
                    }
                }
            }
        }
        (self.sif_dma_gen << 16) | (n & 0xff)
    }

    /// Synthesize a `SIF_CMD_RPC_END` packet from a BIND/CALL request. The
    /// hardware IOP->EE path is absent from this harness; without this the
    /// game's `_sceSifCmdIntrHdlr` would see a zero-size packet and never
    /// invoke `_request_end`, so internal RPC jobs stay "busy".
    fn synthesize_sif_rpc_response(&mut self, src: u32, norm: impl Fn(u32) -> u32) {
        let _rwg = rw_ctx_enter(|| Some("SIF-RPC-REPLY".to_string()));
        let cid = self.rw(src.wrapping_add(8));
        if cid != 0x8000_0009 && cid != 0x8000_000A {
            return;
        }
        // `_sif_cmd_data` is in the game's EE RAM (0x00792398 in FFX);
        // the SIF register 0x80000001 may hold it, but the game keeps it
        // here as a compiled global.
        let cmd_ptr = self
            .sif_regs
            .get(&0x8000_0001)
            .copied()
            .filter(|&v| v != 0)
            .unwrap_or(0x0079_2398);
        let pktbuf_raw = self.rw(cmd_ptr);
        let pktbuf = norm(pktbuf_raw);
        if pktbuf == 0 {
            return;
        }
        let rec_id = self.rw(src.wrapping_add(16));
        let pkt_addr = self.rw(src.wrapping_add(20));
        let rpc_id = self.rw(src.wrapping_add(24));
        let cd = self.rw(src.wrapping_add(28));
        let recvbuf = norm(self.rw(src.wrapping_add(40)));
        if self.rpc_log {
            // Compact log: 1st, 2nd, 3rd call then powers of two, per (client, fno).
            let fno = self.rw(src.wrapping_add(32));
            let key = (cd, if cid == 0x8000_000A { fno } else { 0xffff_ffff });
            let n = {
                let e = self.rpc_counts.entry(key).or_insert(0);
                *e += 1;
                *e
            };
            if n <= 3 || n.is_power_of_two() {
                let ssize = self.rw(src.wrapping_add(36));
                let rsize = self.rw(src.wrapping_add(44));
                let send = self.sif_last_send;
                let sw: Vec<String> = (0..8).map(|k| format!("{:08x}", self.rw(send.wrapping_add(4 * k)))).collect();
                eprintln!(
                    "RPC {} cd=0x{cd:08x} fno=0x{fno:x} send=0x{send:08x} ssize={ssize} recv=0x{recvbuf:08x} rsize={rsize} n={n} vbl={} send_words=[{}]",
                    if cid == 0x8000_000A { "CALL" } else { "BIND" },
                    self.vblank_frames,
                    sw.join(" ")
                );
            }
        }
        let lle_outcome = self.lle_rpc(src, cid, cd, recvbuf);
        let lle_done = lle_outcome != crate::iop::lle::LleOutcome::NotHandled;
        // 0x69bf48 (sound command queue, FUN_00251260/00251828): the ack
        // must return the batch number (send+4); otherwise FUN_002518c8 waits
        // forever for 0x327014 to catch up with 0x327010. After a p2s resume, the
        // freshly loaded LLE/IRX IOP may return a wrong ack -> frozen scene.
        // We force the correct ack even if LLE answered (except Deferred).
        if self.p2s_resume() && cid == 0x8000_000A && recvbuf != 0 && cd == 0x0069_bf48 && self.sif_last_send != 0
            && lle_outcome != crate::iop::lle::LleOutcome::Deferred
        {
            let seq = self.rw(self.sif_last_send.wrapping_add(4));
            self.ww(recvbuf, seq);
            self.ww(recvbuf.wrapping_add(4), 0);
        }
        if cid == 0x8000_000A && recvbuf != 0 && !lle_done {
            // Dummy data put by the IOP in the recvbuf: the `sceSifCallRpc`
            // library treats recvbuf == 0 as an error (-11).
            // Padman (cd 0x78bc40/68, buffer 0x78bf80): the result must
            // be 1, otherwise libpad loops on "pad port is already open".
            let is_pad = cd == 0x0078_bc40 || cd == 0x0078_bc68 || (0x0078_bf00..0x0078_c100).contains(&recvbuf);
            if is_pad {
                if *envflag::PAD_DEBUG {
                    let w: Vec<String> = (0..20).map(|k| format!("{:08x}", self.rw(pkt_addr.wrapping_add(4 * k)))).collect();
                    eprintln!("PAD-PKT pkt=0x{pkt_addr:08x} recv=0x{recvbuf:08x} words={}", w.join(" "));
                }
                let cmd_pad = self.rw(recvbuf);
                // New PADman emulation: the terminal's state machine
                // answers the SIF protocol commands (states, modes,
                // main mode). Unknown commands keep the historical generic handling below.
                let fno = self.rw(src.wrapping_add(32));
                let send = self.sif_last_send;
                let args: Vec<u32> = (0..6).map(|k| self.rw(send.wrapping_add(4 + 4 * k))).collect();
                let handled = if fno != 1 {
                    crate::padman::rpc_function(fno, &args, recvbuf, self)
                } else if let Some(r) = crate::padman::rpc_cmd(cmd_pad, args[1], args[5]) {
                    self.ww(recvbuf, r as u32);
                    true
                } else {
                    false
                };
                if *envflag::PAD_DEBUG {
                    eprintln!("PAD-RPC fno=0x{fno:x} cmd=0x{cmd_pad:x} args=[{}] handled={handled} padman={}",
                        args.iter().map(|a| format!("{a:08x}")).collect::<Vec<_>>().join(" "),
                        crate::padman::description());
                }
                if handled {
                    // The reply has already been written by padman.
                } else if cmd_pad == 18 {
                    self.ww(recvbuf, 4);
                    self.ww(recvbuf.wrapping_add(4), 0);
                    self.ww(recvbuf.wrapping_add(8), 0);
                    self.ww(recvbuf.wrapping_add(12), 0x400);
                } else {
                    let p4 = self.rw(recvbuf.wrapping_add(16));
                    let p5 = self.rw(recvbuf.wrapping_add(20));
                    if self.trace {
                        let cmd = self.rw(recvbuf);
                        let p1 = self.rw(recvbuf.wrapping_add(4));
                        let p2 = self.rw(recvbuf.wrapping_add(8));
                        let p3 = self.rw(recvbuf.wrapping_add(12));
                        eprintln!("PAD RPC cmd={cmd} args=[{p1},{p2},{p3},0x{p4:08x},0x{p5:08x}] buf=0x{recvbuf:08x}");
                    }
                    // Initialize the padman DMA buffer (padArea points to by +16/+20).
                    // FFX_PAD_STRUCT experiment: if the pointer is null, use the receive buffer.
                    let (p4, p5) = if *envflag::PAD_STRUCT && p4 == 0 {
                        (recvbuf, p5)
                    } else {
                        (p4, p5)
                    };
                    for base in [p4, p5] {
                        // The words +16/+20 of the receive buffer may contain
                        // our own previous reply (recv+20 = recvbuf): this is
                        // not a padArea zone. Writing pad states from
                        // recvbuf overflowed into the libmc client at 0x78C000.
                        let in_rpc = !*envflag::PAD_STRUCT
                            && base >= recvbuf
                            && base < recvbuf.wrapping_add(0x100);
                        // Valid padArea zone: user RAM, aligned on 64 bytes
                        // (libpad requirement). Excludes p4 = 0x0000FFFF (command 8).
                        if base >= 0x0010_0000 && base < 0x0200_0000 && base & 0x3f == 0 && !in_rpc {
                            for k in 0..2u32 {
                                let st = base.wrapping_add(k * 128);
                                self.wb(st.wrapping_add(112), 6); // state STABLE (new)
                                self.wb(st.wrapping_add(113), 0); // reqState COMPLETE
                                self.ww(st.wrapping_add(96), 32); // length
                                self.ww(st.wrapping_add(88), 1); // frame
                                self.wb(st.wrapping_add(4), 6); // state (old)
                                self.wb(st.wrapping_add(5), 0); // reqState (old)
                                self.ww(st.wrapping_add(0), 1); // frame (old)
                                self.ww(st.wrapping_add(40), 32); // length (old)
                                self.wb(st.wrapping_add(6), 1); // ok (old)
                                // Experiment: neutral pad state (active buttons at 0 => 0xFFFF).
                                if *envflag::PAD_NEUTRAL {
                                    self.wb(st.wrapping_add(1), 0x41); // mode digital
                                    self.wb(st.wrapping_add(2), 0xff);
                                    self.wb(st.wrapping_add(3), 0xff);
                                }
                            }
                        }
                    }
                    self.ww(recvbuf, 1);
                    self.ww(recvbuf.wrapping_add(4), 1);
                    self.ww(recvbuf.wrapping_add(8), 1);
                    self.ww(recvbuf.wrapping_add(12), 1);
                    self.ww(recvbuf.wrapping_add(16), 1);
                    self.ww(recvbuf.wrapping_add(20), recvbuf);
                    // Experiment: real padButtonStatus structure in the receive buffer.
                    if *envflag::PAD_STRUCT && cmd_pad != 18 {
                        let mut st = [0u8; 32];
                        st[0] = 1; // ok
                        st[1] = 0x41; // mode digital
                        st[2] = 0xff; // buttons: active at 0, nothing pressed
                        st[3] = 0xff;
                        for (k, b) in st.iter().enumerate().skip(4).take(4) {
                            let _ = (k, b);
                        }
                        st[4..8].fill(0x80); // sticks centered
                        for (k, b) in st.iter().enumerate() {
                            self.wb(recvbuf.wrapping_add(k as u32), *b);
                        }
                    }
                }
            } else if cd == 0x0078_c000 && {
                static MC2: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
                *MC2.get_or_init(|| std::env::var("FFX_MC_CARD").map(|v| v != "0").unwrap_or(true))
            } {
                // FFX_MC_CARD (active by default, =0 to disable): libmc client (mcserv).
                // The memory card is real: "host folder" server in memcard.rs
                // (ps2sdk mcserv functions 0xfe/0x01..0x12, data read and written
                // in the game's EE RAM as the SIF DMA would do). FFX_MC_DIR chooses
                // the folder (default ./memcard0), FFX_MC_TRACE=1 logs the calls.
                let fno = self.rw(src.wrapping_add(32));
                let send = self.sif_last_send;
                crate::memcard::rpc_call(self, send, recvbuf, fno);
            } else if cd == 0x0069_bf20 && !*crate::sound::LEGACY {
                // FFX sound driver: minimal model of the IOP server (sound.rs).
                // fno 0 = sending of the ring 0x69C940; fno 8 / 0x0E = STATUS
                // of the voices / of the streams (FUN_002524B8, FUN_00252AE8); the
                // other functions are accepted commands.
                // FFX_SND_LEGACY=1 returns to the previous behavior.
                let fno = self.rw(src.wrapping_add(32));
                let send = self.sif_last_send;
                let ssize = self.rw(src.wrapping_add(36));
                let now = self.vblank_frames;
                self.lle_join_up();
                if self.iop_lle.as_ref().map_or(false, |l| l.resumed_iop) {
                    crate::sound::seed_resume_fake(now, *crate::sound::FAKE_VBL);
                }
                crate::sound::rpc_call(self, fno, send, ssize, recvbuf, now);
            } else if cd == 0x0069_bf20
                && (1..=9).contains(&self.rw(src.wrapping_add(32)))
                && *envflag::SND_OLD
            {
                // Sound driver, functions 1-9 (recv = send buffer 0x69C400):
                // PCSX2 (saves 06/07) leaves recv[0] = 0 and the rest intact
                // (path "/proj/sound/us"). FFX_SND_OLD=1: old reply {2, 1}.
                self.ww(recvbuf, 0);
            } else if cd == 0x0069_bf48 && self.sif_last_send != 0 {
                // FFX sound driver, command queue (FUN_00251260, end of
                // FUN_00251828): send = {1, batch number}. The IOP returns the
                // number of the last batch processed in recv[0]; FUN_00251828 stores it
                // in [0x327014] and FUN_002518c8 waits for it to catch up with
                // [0x327010]. With the generic reply (2): infinite wait
                // at 0x251940.
                let seq = self.rw(self.sif_last_send.wrapping_add(4));
                self.ww(recvbuf, seq);
                self.ww(recvbuf.wrapping_add(4), 0);
                if self.trace {
                    eprintln!("SND RPC ack seq={seq} send=0x{:08x}", self.sif_last_send);
                }
            } else if cd == 0x0056_7e08 && self.rw(src.wrapping_add(32)) == 1 {
                // sceCdReadClock (SCMD 1): the wrapper (0x2e2128) copies 8 bytes
                // from recv+4 (sceCdCLOCK: stat, sec, min, hour, pad, day, month,
                // year, in BCD); the game uses it as a seed (0x1acdb8 -> 0x317130).
                // Fixed valid date: 12/11/2026 12:00:00. The PCSX2 value is not
                // known (structure on the stack): only the BCD validity is ensured.
                self.ww(recvbuf, 1);
                for (k, b) in [0u8, 0x00, 0x00, 0x12, 0x00, 0x12, 0x11, 0x26].iter().enumerate() {
                    self.wb(recvbuf.wrapping_add(4 + k as u32), *b);
                }
            } else if cd == 0x0056_7e08 && self.rw(src.wrapping_add(32)) == 3 {
                // sceCdGetDiskType (SCMD 3): PS2 DVD disc = 0x14 (SCECdPS2DVD).
                // Read at 0x164c4c (18/19 = CD -> 0x164c5c, otherwise -> 0x164f4c).
                self.ww(recvbuf, 0x14);
                self.ww(recvbuf.wrapping_add(4), 0);
            } else if cd == 0x0056_7e08 && self.rw(src.wrapping_add(32)) == 4 {
                // libcdvd SCMD client (0x567e08), function 4 = sceCdGetError
                // (FUN_002e1e68, reads recv[0]). The read callback
                // FUN_0015b808 stores this code in [0x591EC4]; any non-zero
                // code is an error and FUN_00163710 retries the same read
                // (LSN 280 in a loop). No error: SCECdErNO = 0.
                self.ww(recvbuf, 0);
                self.ww(recvbuf.wrapping_add(4), 0);
            } else if cd == 0x0079_5080 && self.sif_last_send != 0 && {
                // FFX_FILEIO_NEG (active by default, =0 to disable): as PCSX2 ("Unknown device 'hdd'"),
                // fails for the fileio requests targeting pfs:/hdd:.
                static FILEIO_NEG: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
                *FILEIO_NEG.get_or_init(|| std::env::var("FFX_FILEIO_NEG").map(|v| v != "0").unwrap_or(true))
            } && {
                let send = self.sif_last_send;
                let b: Vec<u8> = (0..64u32).map(|k| (self.rw(send.wrapping_add(k & !3)) >> (8 * (k & 3))) as u8).collect();
                b.windows(3).any(|w| w == b"hdd" || w == b"pfs")
            } {
                // fileXio client (0x2fec98): send[0] = semaphore, send[1] =
                // EE address of the result, written by the IOP before SignalSema;
                // recv[0] must be non-zero (request accepted).
                let send = self.sif_last_send;
                let sema = self.rw(send) as i32;
                let res_addr = self.rw(send.wrapping_add(4));
                self.ww(recvbuf, 1);
                self.ww(recvbuf.wrapping_add(4), 0);
                if res_addr > 0 && res_addr < 0x0200_0000 {
                    self.ww(res_addr, (-19i32) as u32); // -ENODEV
                }
                if let Some((_, max, count)) = self.semas.get_mut(&sema) {
                    if *count < *max {
                        *count += 1;
                    }
                }
                eprintln!("FILEIO-NEG sema={sema} res=0x{res_addr:08x} vbl={}", self.vblank_frames);
            } else {
                self.ww(recvbuf, 2);
                self.ww(recvbuf.wrapping_add(4), 1);
            }
        }
        // A CD read (`sceCdRead`) is accepted: the IOP will later send
        // the DMA end, which triggers `_CdAlignReadBuffer` then the callback
        // thread. As the threads are deferred, the completion is
        // delivered from `tick` at the next pass through `FUN_00163710`
        // (waiting for the end of the command). The recvbuf of a read is null,
        // so this test is outside the `recvbuf != 0` block above.
        if cid == 0x8000_000A && cd == 0x0056_7590 {
            if self.trace {
                eprintln!(
                    "CDNCMD rpcno=0x{:08x} rpc_id=0x{:08x} recv=0x{recvbuf:08x}",
                    self.rw(src.wrapping_add(32)),
                    self.rw(src.wrapping_add(24))
                );
                // The NCMD client (0x567590) holds at +0 the pointer
                // sendbuf (0x20792540 = KSEG mirror). We dump the
                // physical content of the sendbuf: read descriptor.
                let client = self.rw(src.wrapping_add(28));
                let sb = self.rw(client);
                if sb != 0 {
                    let phys = sb & (RAM_SIZE as u32 - 1);
                    let w: Vec<String> = (0..24)
                        .map(|j| format!("{:08x}", self.rw(phys.wrapping_add(j * 4))))
                        .collect();
                    eprintln!("CDNCMD sendbuf=0x{sb:08x} phys=0x{phys:08x} words={w:?}");
                    // Non-zero indexes over 0x400 bytes after the header.
                    let nz: Vec<String> = (0..256)
                        .filter_map(|j| {
                            let v = self.rw(phys.wrapping_add(j * 4));
                            (v != 0).then_some(format!("{}:{v:08x}", j))
                        })
                        .collect();
                    eprintln!("CDNCMD nz={nz:?}");
                    // The libcdvd user sendbuf (u32 x8) is in EE.
                    for (name, addr) in [("SB_EX", 0x0056_64c0u32), ("SB_SD", 0x0007_0000u32), ("SB_DMA", 0x0079_3dc0u32)] {
                        let w: Vec<String> = (0..16)
                            .map(|j| format!("{:08x}", self.rw(addr.wrapping_add(j * 4))))
                            .collect();
                        eprintln!("CDNCMD {name}=0x{addr:08x} words={w:?}");
                    }
                }
                let client2 = self.rw(src.wrapping_add(28));
                let _ = client2;
            }
            if self.rw(src.wrapping_add(32)) == 1 {
                self.cd_read_done = true;
                self.cd_pause_finished = false;
                self.maj_tick_fast();
                // libcdvd NCMD descriptor (EE sendbuf 0x5664C0):
                // {LSN, count (2048-byte sectors), dst, mode, ...}.
                // Real copy of the disc image, as the IOP->EE DMA does.
                if self.iso.is_some() {
                    use std::io::{Read as _, Seek as _, SeekFrom};
                    let lsn = self.rw(0x0056_64c0) as u64;
                    let count = self.rw(0x0056_64c0 + 4) as u64;
                    let dst = self.rw(0x0056_64c0 + 8) as usize;
                    if self.trace {
                        eprintln!("CDREAD lsn={lsn} count={count} dst=0x{dst:08x}");
                    }
                    // FFX_CD_DUMP_AT=N: dump of the table 0x78E530 at the N-th read.
                    static CD_READ_N: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
                    let n = CD_READ_N.fetch_add(1, std::sync::atomic::Ordering::Relaxed) + 1;
                    if *envflag::CD_DUMP_AT == Some(n) {
                        eprintln!("CDDUMP n={n} lsn={lsn} count={count} dst=0x{dst:08x} a0={lsn:#x} vbl={}", self.vblank_frames);
                        for j in 0..64u32 {
                            let a = 0x0078_e530u32 + j * 4;
                            eprintln!("CDDUMP 0x{a:08x}: 0x{:08x}", self.rw(a));
                        }
                    }
                    let nbytes = count.saturating_mul(2048).min(16 * 1024 * 1024) as usize;
                    let mut buf = vec![0u8; nbytes];
                    let off = lsn.saturating_mul(2048);
                    ffx_assets::announcement::note(lsn as u32);
                    let ok = if let Some(iso) = self.iso.as_ref() {
                        let mut f = iso.borrow_mut();
                        let _pi = crate::prof::span(crate::prof::IO);
                        // Transient error (USB key, SD card): we retry, zeros would freeze the game further on.
                        // The end of the ISO is not an error: the missing bytes stay at zero.
                        let mut lu = false;
                        for trial in 1..=5u64 {
                            match f.seek(SeekFrom::Start(off)).and_then(|_| f.read_exact(&mut buf)) {
                                Ok(()) => { lu = true; break; }
                                Err(e) if e.kind() == std::io::ErrorKind::UnexpectedEof => break,
                                Err(e) => {
                                    eprintln!("ISO: read lsn={lsn} sectors={count} failed (attempt {trial}/5): {e}");
                                    if trial < 5 { std::thread::sleep(std::time::Duration::from_millis(100 * trial)); }
                                }
                            }
                        }
                        lu
                    } else {
                        false
                    };
                    if ok || !buf.is_empty() {
                        let base = dst & (RAM_SIZE - 1);
                        let end = (base + buf.len()).min(RAM_SIZE);
                        if end > base {
                            self.watch_check(base as u32, (end - base) as u32, 0);
                            let _rwg = rw_ctx_enter(|| Some("CD-READ copy IOP->EE RAM".to_string()));
                            self.ramwatch(base as u32, (end - base) as u32, &buf[..end - base]);
                            self.ram[base..end].copy_from_slice(&buf[..end - base]);
                        }
                        if self.trace {
                            eprintln!("CDREAD copied {}/{nbytes} bytes", end - base);
                        }
                    }
                }
            }
        }
        let buf = if cid == 0x8000_000A && recvbuf != 0 {
            recvbuf
        } else {
            0x8007_0000
        };
        let words = [
            0x40,       // psize=64, dsize=0
            0,
            0x8000_0008, // SIF_CMD_RPC_END
            0,
            rec_id,
            pkt_addr,
            rpc_id,
            cd,
            cid,        // original cid (BIND or CALL)
            0x8007_0000, // fake sd (IOP side)
            buf,
            recvbuf,
            0,
            0,
            0,
            0,
        ];
        if lle_outcome == crate::iop::lle::LleOutcome::Deferred {
            // Emulated IOP: deferred call, the end will be delivered after its execution
            // (`sif_end_ready`, see dispatch_sif_dma_events).
            self.sif_end_deferred = Some((pktbuf, words));
            return;
        }
        for (i, word) in words.iter().enumerate() {
            self.ww(pktbuf.wrapping_add((i * 4) as u32), *word);
        }
        // Immediate HLE: as in the deferred path, unblocks CheckStatRpc
        // (cd+4 pkt_addr, srv+0x10 bit0) to avoid a spin at 0x251598.
        let cd_end = words[7];
        if self.p2s_resume() && cd_end != 0 {
            let pkt_addr_cli = self.rw(cd_end.wrapping_add(4));
            if pkt_addr_cli != 0 {
                self.ww(cd_end.wrapping_add(4), 0);
            }
            let srv = self.rw(cd_end);
            if srv != 0 {
                let mode = self.rw(srv.wrapping_add(0x10));
                if mode & 1 != 0 {
                    self.ww(srv.wrapping_add(0x10), mode & !1);
                }
            }
        }
        if self.trace {
            eprintln!(
                "SIF RPC END <- pktbuf=0x{pktbuf:08x} orig=0x{cid:08x} cd=0x{cd:08x} buf=0x{buf:08x} (req 0x{src:08x})"
            );
        }
    }

    /// SIF `sceSifDmaStat(trid)` (syscall 0x76): EE kernel convention
    /// (ps2sdk `sifdma.h`): > 0 = queued, 0 = in progress, < 0 = finished.
    /// The game tests `bgez` = busy (FUN_002517a8 -> flag 0x78ba18 that
    /// FUN_00163470 waits to be 0 before the next CD read).
    /// Instant IOP model: any emitted trid is immediately finished.
    fn sif_dma_stat(&mut self) -> u32 {
        0xFFFF_FFFF
    }

    /// Invokes a recompiled function synchronously and in isolation
    /// (use: DECI2 handler delivered by `Deci2Poll`, DMA handlers).
    /// Saves/restores the whole register file: the called code follows the
    /// MIPS callee-saved ABI, but we guard against a premature return
    /// (budget exhausted halfway).
    fn invoke_recompiled(&mut self, entry: u32, a0: u32, a1: u32, a2: u32) -> bool {
        if self.call_fn.is_none() || entry == 0 || self.irq_depth >= 16 {
            return false;
        }
        let f = self.call_fn.unwrap();
        let saved_gpr = self.gpr;
        let (saved_hi, saved_lo, saved_hi1, saved_lo1) = (self.hi, self.lo, self.hi1, self.lo1);
        let saved_sp = self.u32(29);
        let saved_ra = self.u32(31);
        let saved_entry = self.entry_pc.take();
        let saved_jump = self.jump.take();
        let saved_fpr = self.fpr;
        let saved_fcr31 = self.fcr31;
        let (saved_vi, saved_vf, saved_acc, saved_q) = (self.vi, self.vf, self.acc, self.q);
        self.irq_depth += 1;
        // Scratch stack below the main stack: 0x1f80000 minus the depth.
        let scratch = 0x01f8_0000u32.wrapping_sub(self.irq_depth * 0x4000);
        self.set32(29, scratch);
        self.set32(31, 0);
        self.set32(28, self.u32(28)); // gp unchanged
        self.set32(4, a0);
        self.set32(5, a1);
        self.set32(6, a2);
        self.set32(7, 0);
        f(self, entry);
        self.gpr = saved_gpr;
        self.hi = saved_hi;
        self.lo = saved_lo;
        self.hi1 = saved_hi1;
        self.lo1 = saved_lo1;
        self.set32(29, saved_sp);
        self.set32(31, saved_ra);
        self.entry_pc = saved_entry;
        self.jump = saved_jump;
        self.fpr = saved_fpr;
        self.fcr31 = saved_fcr31;
        self.vi = saved_vi;
        self.vf = saved_vf;
        self.acc = saved_acc;
        self.q = saved_q;
        self.irq_depth -= 1;
        // Mode 3: an interrupt delivery point ends; preemption if requested.
        if self.sched_mode == 3 {
            self.kt_check_resched();
        }
        true
    }

    /// `Deci2Call` (syscall 0x7C, see `ee/kernel/src/deci2.c` ps2sdk):
    /// `a0 = command, a1 = args[4]`. Commands:
    ///   1 Open(proto, opt, handler, userarea) -> socket
    ///   2 Close(s), 3 ReqSend(s, dest), 4 Poll(s),
    ///  -5 ExRecv(s, buf, len), -6 ExSend(s, buf, len),
    ///  -7 ExReqSend(s, dest), -8/-9 ExLock/Unlock(s), 16 kputs(str).
    /// "Host absent" loop: a `ReqSend` arms the socket, the next
    /// `Poll` delivers WRITE (3) then WRITE_DONE (4) via the handler.
    fn deci2_call(&mut self) -> u32 {
        let cmd = self.i32(4);
        let args = self.u32(5);
        let arg = |s: &Self, i: u32| s.rw(args.wrapping_add(i * 4));
        match cmd {
            1 => {
                let proto = arg(self, 0) & 0xffff;
                let opt = arg(self, 1);
                let handler = arg(self, 2);
                let id = self.deci2_next;
                self.deci2_next += 1;
                self.deci2_socks.insert(id, (proto, opt, handler));
                self.deci2_pending.remove(&id);
                if self.trace {
                    eprintln!("DECI2 Open proto=0x{proto:04x} opt=0x{opt:08x} handler=0x{handler:08x} -> sock {id}");
                }
                id as u32
            }
            2 => {
                let s = arg(self, 0) as i32;
                self.deci2_socks.remove(&s);
                self.deci2_pending.remove(&s);
                0
            }
            3 | -7 => {
                let s = arg(self, 0) as i32;
                if self.deci2_socks.contains_key(&s) {
                    self.deci2_pending.insert(s);
                    0
                } else {
                    // Unknown socket (or never opened): fictitious success
                    // rather than an error that would loop the game.
                    0
                }
            }
            4 => {
                let s = arg(self, 0) as i32;
                if !self.deci2_pending.contains(&s) {
                    return 0;
                }
                self.deci2_pending.remove(&s);
                if let Some(&(_, opt, handler)) = self.deci2_socks.get(&s) {
                    if self.trace && self.watch_left.get() > 0 {
                        self.watch_left.set(self.watch_left.get() - 1);
                        eprintln!(
                            "DECI2 Poll struct opt=0x{opt:08x} [+0]={} [+4]={} [+8]={} [+12]={} [+16]=0x{:08x} [+20]=0x{:08x}",
                            self.rw(opt),
                            self.rw(opt.wrapping_add(4)),
                            self.rw(opt.wrapping_add(8)),
                            self.rw(opt.wrapping_add(12)),
                            self.rw(opt.wrapping_add(16)),
                            self.rw(opt.wrapping_add(20))
                        );
                    }
                    if self.trace {
                        eprintln!("DECI2 Poll sock {s} -> WRITE(3)");
                    }
                    self.invoke_recompiled(handler, 3, s as u32, opt);
                    if self.trace {
                        eprintln!("DECI2 Poll sock {s} -> WRITE_DONE(4)");
                    }
                    self.invoke_recompiled(handler, 4, s as u32, opt);
                }
                0
            }
            -5 => 0, // ExRecv: no host data -> 0 bytes
            -6 => arg(self, 2) & 0xffff, // ExSend: everything consumed
            -8 | -9 => 0, // ExLock / ExUnlock
            16 => {
                let sptr = arg(self, 0);
                if self.trace {
                    // Prints the game's debug output without flooding stdout.
                    let mut txt = String::new();
                    for i in 0..256 {
                        let b = self.rb(sptr.wrapping_add(i));
                        if b == 0 {
                            break;
                        }
                        txt.push(b as char);
                    }
                    if !txt.trim().is_empty() {
                        eprintln!("kputs: {txt}");
                    }
                }
                0
            }
            _ => 0,
        }
    }

    /// SIF `SetReg`: the bits written accumulate (latch) for the
    /// re-reads, see `sif_get_reg`. The game uses one-bit writes
    /// (0x10000, 0x20000, 0x40000) then polls to read them back.
    fn sif_set_reg(&mut self) -> u32 {
        let reg = self.u32(4);
        let val = self.u32(5);
        if self.trace && self.sif_log_left > 0 {
            eprintln!("  SETREG reg=0x{reg:08x} val=0x{val:08x}");
        }
        let e = self.sif_regs.entry(reg).or_default();
        *e |= val;
        0
    }

    /// SIF `GetReg`: latched value forced with the hardware "ready" bits
    /// (SEND = 0x8000_0000, SNDATTN = 0x0002_0000, bits 16..18
    /// 0x0007_0000): the game's polls also wait for 0x10000/0x40000
    /// (latches writable via `SetReg`). The word read mixes the
    /// programmed value (control bits) and the channel state seen by the EE
    /// kernel: without this forcing, a poll on a register written
    /// loops indefinitely while the channel is open.
    fn sif_get_reg(&mut self) -> u32 {
        let reg = self.u32(4);
        let stored = self.sif_regs.get(&reg).copied().unwrap_or(0);
        stored | 0x8007_0000
    }

    pub fn breakpoint(&mut self) {
        self.unimplemented += 1;
        self.last_unimplemented = self.pc;
        if self.trace {
            eprintln!("BREAK pc=0x{:08x}", self.pc);
        }
    }

    pub fn trap(&mut self, code: u32) {
        self.unimplemented += 1;
        self.last_unimplemented = code;
    }

    pub fn unimplemented(&mut self, word: u32) {
        self.unimplemented += 1;
        self.last_unimplemented = word;
        if self.trace {
            let pc = self.pc;
            eprintln!("UNIMP word 0x{word:08x} pc=0x{pc:08x}");
        }
    }

    pub fn unimplemented_call(&mut self, addr: u32) {
        self.calls += 1;
        self.unimplemented += 1;
        self.last_unimplemented = addr;
        if self.trace {
            let pc = self.pc;
            eprintln!("UNIMP call 0x{addr:08x} pc=0x{pc:08x}");
        }
    }

    pub fn unimplemented_jump(&mut self, addr: u32) {
        self.unimplemented += 1;
        self.last_unimplemented = addr;
        if self.trace {
            let pc = self.pc;
            eprintln!("UNIMP jump 0x{addr:08x} pc=0x{pc:08x}");
        }
    }


    /// FFX_EE5: PCs that have an effect in `tick_body` when a CD read is
    /// pending (`cd_read_done`): delivery of the read end at 0x163710
    /// (`deliver_cd_read`) and mcboot fix at 0x132a60. They must go through
    /// `tick_slow`, as before FFX_EE5 when every block went through it.
    #[inline(always)]
    fn pc_special_cd(&self, pc: u32) -> bool {
        self.cd_read_done && (pc == 0x0016_3710 || pc == 0x0013_2a60)
    }

    /// Consumes one instruction. Returns `false` when the budget is exhausted;
    /// `pc` is then kept to diagnose the loop.
    ///
    /// Fast path (`tick_fast`, the usual case in game): store the pc and
    /// decrement the budget, nothing else is armed. Everything else
    /// (timer, probes, simulated VBlank, spread VIF1, slice grace)
    /// is in `tick_slow`, never inline: this is what makes the usual path
    /// independent of the size of `tick_body`.
    /// `FFX_EE_STATS` perf14 partition: switches the category of the time
    /// settled between ticks (see `ee_stats::pose_category`).
    ///
    /// Role: sets the original tag around a site that is not game
    /// code (resolution `ffx-dispatch::call` → `CAT_DISPATCH`, inline GIF
    /// front in the EE thread → `CAT_FRONT`, function body → `CAT_RECOMP`).
    /// Inputs: new category (`ee_stats::CAT_*`). Outputs: none
    /// (effect on the time counters if `FFX_EE_STATS` is armed).
    /// Without the variable: one boolean read, no effect — the call
    /// sites (dispatch) can call it without a test.
    #[inline(always)]
    pub fn ee_stats_pose_category(&mut self, category: u32) {
        crate::ee_stats::pose_category(
            &mut self.ee_stats_last_ns,
            &mut self.ee_stats_category,
            category,
        );
    }

    #[inline(always)]
    pub fn tick(&mut self, pc: u32) -> bool {
        // emit_p1: the diagnostic probes are behind the Cargo feature
        // `probes` (absent from the release binary, present for the tests).
        // The only FUNCTIONAL hook kept in release is anglefix: it is
        // called only on its three PCs, with the iteration counter reset
        // on the other blocks (identical behavior).
        #[cfg(feature = "probes")]
        {
            // Watchdog (FFX_GUARD): feeds the circular buffer of block pcs and
            // serves the report/snapshot requests of the monitoring thread.
            if crate::guard::active_value() {
                crate::guard::note_block(pc, self.u32(31), self.u32(29));
                crate::guard::tick_hook(self);
            }
            if crate::anglefix::active_value() {
                crate::anglefix::note_tick(self, pc);
            }
            if crate::angletrace::active_value() {
                crate::angletrace::note_tick(self, pc);
            }
            if crate::f21trace::active_value() {
                crate::f21trace::note_tick(self, pc);
            }
        }
        #[cfg(not(feature = "probes"))]
        {
            crate::anglefix::note_tick_hot(self, pc);
        }
        // FFX_EE_STATS: 1 block (and its decoded instructions) per call —
        // readable code convention. Without the variable: one boolean read.
        // (Never in `tick_slow`, so as not to recount the replayed `tick_front`.)
        if crate::ee_stats::active_value() {
            crate::ee_stats::note_tick(&self.abi.ram, pc, &mut self.ee_stats_pc_prec, &mut self.ee_stats_len_prec, self.ee_stats_category);
            crate::ee_stats::balance_time(&mut self.ee_stats_last_ns, self.ee_stats_category);
        }
        if self.tick_fast {
            self.pc = pc;
            // The only two FUNCTIONAL hooks per PC of `tick_body`
            // (HLE sceMcSync @0x2df8f0, scePadPortOpen @0x2dded8) stay here.
            // The FFX_RENDER_COPIES probe (LazyLock) is no longer read in release.
            #[cfg(feature = "probes")]
            let copies = *crate::rendercopies::COPIES_ON
                && pc == crate::rendercopies::COPY_ADDRESS;
            #[cfg(not(feature = "probes"))]
            let copies = false;
            if pc != 0x002d_f8f0 && pc != 0x002d_ded8 && !copies && self.steps_left != 0 && !self.pc_special_cd(pc) {
                // VBlank safety net (instant): counts here; the block that reaches it
                // goes through `tick_slow` (which increments and triggers the VBlank).
                if self.vbl_guard > 0 {
                    if self.vbl_guard_blocks + 1 >= self.vbl_guard {
                        return self.tick_slow(pc);
                    }
                    self.vbl_guard_blocks += 1;
                }
                self.steps_left -= 1;
                return true;
            }
        }
        self.tick_slow(pc)
    }


    /// Slow path of `tick_front`: replays the `n` passages per block via
    /// `tick_slow` (all functional effects: VBlank, HLE, CD, end of
    /// quantum). Role: same result as the original `tick_slow` loops,
    /// but compiled only once (out-of-line, cold) instead of being
    /// copied into each call site. Inputs: block `pc`, `n` blocks.
    /// Outputs: false = budget exhausted or HLE having returned control.
    /// Origin: `tick_front` loops (FFX_EE7; call order unchanged).
    #[cold]
    #[inline(never)]
    fn tick_front_slow(&mut self, pc: u32, n: u32) -> bool {
        // The counters of the fast path are taken here: with them armed, every front comes through.
        if crate::ee_stats::active_value() {
            let a = &self.abi;
            crate::ee_stats::note_front(&a.ram, pc, n, &mut self.ee_stats_pc_prec, &mut self.ee_stats_len_prec, self.ee_stats_category);
            crate::ee_stats::balance_time(&mut self.ee_stats_last_ns, self.ee_stats_category);
        }
        for _ in 0..n {
            if !self.tick_slow(pc) {
                return false;
            }
        }
        true
    }

    #[inline(never)]
    fn tick_slow(&mut self, pc: u32) -> bool {
        // FFX_EE7: three diagnostics (render copies, reasons, timer)
        // tested at a single glance when none is armed.
        if !ee7_active() || diag_slow_arme() {
            if *crate::rendercopies::COPIES_ON && pc == crate::rendercopies::COPY_ADDRESS {
                crate::rendercopies::copy_input(self);
            }
            if tick_active_reasons() {
                self.note_slow_reason(pc);
            }
        }
        if crate::prof::on() {
            return self.tick_measurement(pc);
        }
        // FFX_EE6: when no probe is armed (`tick_fast`), the reduced
        // variant gives exactly the same result as `tick_body`.
        if self.tick_fast && ee6_active() {
            return self.tick_body_fast(pc);
        }
        self.tick_body(pc)
    }

    /// Reason for `pc` passing through `tick_slow` (FFX_TICK_REASONS). Reads the state
    /// without modifying it; only used for diagnostics.
    pub fn slow_reason(&self, pc: u32) -> SlowReason {
        use SlowReason::*;
        if !self.tick_fast {
            return if !self.opt_tick { OptTickOff }
            else if crate::prof::on() { Depth }
            else if self.hist_on { Histogram }
            else if self.trace { Trace }
            else if self.cd_read_done && !ee5_active() { ReadCdWithoutEe5 }
            else if self.vblank_period != 0 { VblankSimulate }
            else if self.vbl_guard != 0 && !crate::oee_on() { ThinLineWithoutOee }
            else if self.vif_stream { Vif1Spread }
            else { ProbesPc };
        }
        if pc == 0x002d_f8f0 { PcMcSync }
        else if pc == 0x002d_ded8 { PcPadPortOpen }
        else if self.pc_special_cd(pc) { PcReadCd }
        else if self.steps_left == 0 { BudgetNull }
        else if self.vbl_guard > 0 && self.vbl_guard_blocks + 1 >= self.vbl_guard { ThinLineVblank }
        else { BoundaryQuantum }
    }

    #[cold]
    #[inline(never)]
    fn note_slow_reason(&self, pc: u32) {
        let r = self.slow_reason(pc) as usize;
        let n = REASONS_COUNT_VALUE[r].fetch_add(1, std::sync::atomic::Ordering::Relaxed) + 1;
        if n & 0xff_ffff == 0 {
            tick_reasons_resume();
        }
    }

    /// Reduced variant of `tick_body` when `tick_fast` is true.
    ///
    /// Role: same effect and same return as `tick_body`, without the tests of the
    /// hooks that `tick_fast` guarantees inactive: spread VIF1, simulated VBlank
    /// (`vblank_period == 0`), histogram, per-PC probes, trace.
    /// Inputs: block `pc`; `tick_fast == true` (checked by the caller).
    /// Outputs: false = budget exhausted or block replaced by an HLE.
    /// Origin: `tick_body` (lib.rs); the order of the effects is kept:
    /// VBlank safety net, mcboot fix, HLE sceMcSync/scePadPortOpen, delivery
    /// of the CD read, then budget consumption.
    fn tick_body_fast(&mut self, pc: u32) -> bool {
        if tick_active_reasons() {
            INPUTS_BODY.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        }
        self.pc = pc;
        // Resume safety net: VBlank forced after `vbl_guard` blocks without a VBlank.
        if self.vbl_guard > 0 {
            self.vbl_guard_blocks += 1;
            if self.vbl_guard_blocks >= self.vbl_guard {
                self.fire_vblank();
            }
        }
        // Blocks with a special effect (rare): mcboot fix, two HLEs, CD delivery.
        if pc == PC_MCBOOT_STATE9 {
            self.patch_mcboot(pc);
        }
        if pc == PC_MC_SYNC && self.hle_mc_sync(pc) {
            return false;
        }
        if pc == PC_PAD_PORT_OPEN && self.hle_pad_port_open(pc) {
            return false;
        }
        if self.cd_read_done && pc == PC_WAIT_END_CD {
            self.deliver_cd_read();
        }
        self.consume_budget()
    }

    /// mcboot fix (FUN_00132588, state 9, path 0x132a60), extracted from
    /// `tick_body` without change: forces state 18 when the save is
    /// found and the state is still 9.
    #[inline(never)]
    fn patch_mcboot(&mut self, pc: u32) {
        let s3 = self.u32(19);
        if self.rw(s3) == 9 {
            self.ww(s3, 18);
            if std::env::var("FFX_MC_TRACE").map(|v| v != "0").unwrap_or(false) {
                eprintln!("MCBOOT-FIX pc=0x{pc:08x} s3=0x{s3:08x} st=9 vbl={}", self.vblank_frames);
            }
        }
    }

    /// Common end of `tick_body` / `tick_body_fast`: consumes one block of
    /// budget; when it is exhausted, grants the grace of a deferred thread or
    /// returns false. Extracted from `tick_body` without change.
    #[inline(always)]
    fn consume_budget(&mut self) -> bool {
        if self.steps_left == 0 {
            if self.slice_entry_sp.is_some() && !self.slice_expired {
                let grace = self.slice_grace_cap;
                self.slice_expired = true;
                self.slice_extra = grace;
                self.steps_left = grace;
            } else {
                return false;
            }
        }
        self.steps_left -= 1;
        true
    }

    /// FFX_PROFILE variant: counts each block, times 1 in 1024.
    #[inline(never)]
    fn tick_measurement(&mut self, pc: u32) -> bool {
        let t = crate::prof::start_block();
        let r = self.tick_body(pc);
        crate::prof::end_block(t);
        r
    }

    /// Per-PC diagnostic probes (FFX_REGDUMP_PC, FFX_MACPROBE, FFX_VECPROBE, FFX_VM_PROBE,
    /// FFX_GAMELOG, FFX_PKT_DEBUG, FFX_PC_WATCH, FFX_HIST_SNAP_PC, FFX_TRACE_FROM_PC, trace).
    /// Called from `tick_body` only if a probe is active (`envflag::PC_PROBES`) or `trace`.
    #[cold]
    #[inline(never)]
    fn tick_probes(&mut self, pc: u32, first: bool) {
        // FFX_REGDUMP_PC=0xADDR[,max]: at each entry into block ADDR, prints
        // a0..a3/t0..t3/ra and the 16 bytes pointed to by a0..a3/t0 (vectors).
        if let Some((rp, left)) = regdump_cfg() {
            if pc == rp && left.load(std::sync::atomic::Ordering::Relaxed) > 0 {
                left.fetch_sub(1, std::sync::atomic::Ordering::Relaxed);
                let mut l = format!("REGDUMP pc=0x{pc:08x} vbl={} ra=0x{:08x}", self.vblank_frames, self.u32(31));
                for (n, r) in [("a0", 4u32), ("a1", 5), ("a2", 6), ("a3", 7), ("t0", 8), ("t1", 9)] {
                    let v = self.u32(r as usize);
                    l.push_str(&format!(" {n}=0x{v:08x}"));
                    if v > 0x1000 && (v & 0x01ff_ffff) < 0x0200_0000 - 16 && v < 0x0200_0000 {
                        let f: Vec<String> = (0..4u32).map(|k| format!("{:.4}", f32::from_bits(self.rw(v.wrapping_add(4 * k))))).collect();
                        l.push_str(&format!("[{}]", f.join(",")));
                    }
                }
                // Complete state useful for the floating-point tests: v0,v1,s0..s7, fcr31 and f0..f15.
                if std::env::var_os("FFX_REGDUMP_FULL").is_some() {
                    for (n, r) in [("v0", 2u32), ("v1", 3), ("s0", 16), ("s1", 17), ("s2", 18), ("s3", 19), ("s4", 20), ("s5", 21), ("s6", 22), ("s7", 23)] {
                        l.push_str(&format!(" {n}=0x{:08x}", self.u32(r as usize)));
                    }
                    l.push_str(&format!(" fcr31=0x{:08x} F[", self.fcr31));
                    for k in 0..32usize {
                        l.push_str(&format!("{}{:08x}", if k == 0 { "" } else { "," }, self.fbits(k)));
                    }
                    l.push(']');
                }
                eprintln!("{l}");
            }
        }
        if first && !self.pc_watch.is_empty() && self.pc_watch.contains(&pc) {
            eprintln!("PC-FIRST 0x{pc:08x} blocks={} vbl={}", self.vblank_blocks, self.vblank_frames);
        }
        if first && self.hist_snap_pc == Some(pc) {
            let path = std::env::var("FFX_HIST_SNAP_OUT").unwrap_or_else(|_| "/tmp/opencode/pchist_snap.txt".into());
            if let Ok(mut f) = std::fs::File::create(&path) {
                use std::io::Write as _;
                let mut all: Vec<(u32, u64)> = self.pc_hist.iter().map(|(k, v)| (*k, *v)).collect();
                all.sort_unstable_by_key(|(k, _)| *k);
                for (p, n) in all {
                    let _ = writeln!(f, "0x{p:08x} {n}");
                }
                let _ = writeln!(f, "snap pc=0x{pc:08x} vbl={} calls={}", self.vblank_frames, self.calls);
            }
            eprintln!("HIST-SNAP 0x{pc:08x} vbl={} -> {path}", self.vblank_frames);
        }
        // Game text log (FFX_GAMELOG=1): the game's log function
        // (0x0014d7b0) receives the string in a0. Gives the real init sequence
        // (INIT WORK, LOAD EVENT, ...) instead of guessing it.
        if pc == 0x0014_d7b0 && *envflag::GAMELOG {
            use std::sync::atomic::{AtomicU32, Ordering};
            static LEFT: AtomicU32 = AtomicU32::new(400);
            if LEFT.load(Ordering::Relaxed) > 0 {
                let p = self.u32(4);
                let mut s = String::new();
                for k in 0..96u32 {
                    let c = self.ram[self.idx(p.wrapping_add(k))];
                    if c == 0 {
                        break;
                    }
                    if !(0x20..0x7f).contains(&c) {
                        s.clear();
                        break;
                    }
                    s.push(c as char);
                }
                if !s.is_empty() {
                    crate::frontend::note_gamelog(&s);
                    LEFT.fetch_sub(1, Ordering::Relaxed);
                    eprintln!("GAMELOG {s} (vbl={}) ra=0x{:08x}", self.vblank_frames, self.u32(31));
                }
            }
        }
        // Packet probe (FFX_PKT_DEBUG=N): at the target of the `a2==0` test of
        // the loop 0x2adc18 (FUN_002ADB80), prints the table and its fields.
        if pc == 0x002a_e19c {
            if let Some(v) = envflag::PKT_DEBUG.as_deref() {
                let every: u32 = v.parse().unwrap_or(0);
                use std::sync::atomic::{AtomicU32, Ordering};
                static N: AtomicU32 = AtomicU32::new(0);
                let n = N.fetch_add(1, Ordering::Relaxed);
                if n < 5 || (every > 0 && n % every == 0) {
                    let s4 = self.u32(20);
                    let s6 = self.u32(22);
                    let a0 = self.u32(4);
                    let sz = if s4 != 0 { self.rw(s4) } else { 0xdead_beef };
                    let cnt = if s6 != 0 { self.rh(s6) as u32 } else { 0xdead_beef };
                    eprintln!(
                        "PKT #{n} a0={a0} s4=0x{s4:08x} s6=0x{s6:08x} size[s4]={sz} lhu[s6]={cnt} vbl={}",
                        self.vblank_frames
                    );
                }
            }
        }
        if first && self.trace_from_pc == Some(pc) {
            self.trace = true;
            self.maj_tick_fast();
            eprintln!("TRACE-FROM 0x{pc:08x} vbl={} calls={}", self.vblank_frames, self.calls);
        }
        // --- Temporary FFX_MACPROBE=1 probe: INSTRUCTION-LEVEL trace of the
        // CFC2 $cr17 / 0x2cd590 path. No effect (nor cost) if the variable is absent.
        {
            static CFG: std::sync::OnceLock<Option<Vec<u32>>> = std::sync::OnceLock::new();
            static LEFT: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
            let pcs = CFG.get_or_init(|| {
                if !*envflag::MACPROBE {
                    return None;
                }
                LEFT.store(300, std::sync::atomic::Ordering::Relaxed);
                Some(vec![
                    0x002c_d6fc, 0x002c_d700, 0x002c_d704, 0x002c_d708, 0x002c_d7c8, 0x002c_d858,
                ])
            });
            if let Some(pcs) = pcs {
                if pcs.contains(&pc) && LEFT.load(std::sync::atomic::Ordering::Relaxed) > 0 {
                    LEFT.fetch_sub(1, std::sync::atomic::Ordering::Relaxed);
                    let occ = self.pc_hist.get(&pc).copied().unwrap_or(0);
                    let (v0, v1, a0, a1, t7, s0) =
                        (self.u32(2), self.u32(3), self.u32(4), self.u32(5), self.u32(15), self.u32(16));
                    eprintln!(
                        "MACPROBE pc=0x{pc:08x} vbl={} occ={occ} v0=0x{v0:08x} v1=0x{v1:08x} a0=0x{a0:08x} a1=0x{a1:08x} t7=0x{t7:08x} s0=0x{s0:08x} vu_mac=0x{:08x} vu_clip=0x{:08x} vu_status=0x{:08x}",
                        self.vblank_frames, self.vu_mac, self.vu_clip, self.vu_status
                    );
                }
            }
        }
        // Temporary FFX_VECPROBE=1 probe: state of the vertex at the entry of the loop
        // 0x2cd6c4 (block). a1 + half-words, s3, [s3+0x10], 64 bytes pointed to, vf28..vf31.
        if pc == 0x002c_d6c4 {
            if *envflag::VECPROBE {
                let a1 = self.u32(5);
                let s3 = self.u32(19);
                let p = self.rw(s3.wrapping_add(0x10));
                let mut hs = String::new();
                for k in 0..8u32 {
                    hs.push_str(&format!(" {:04x}", self.rw(a1.wrapping_add(2 * k)) & 0xffff));
                }
                let mut mem = String::new();
                for k in 0..16u32 {
                    mem.push_str(&format!(" {:02x}", self.rw(p.wrapping_add(k)) & 0xff));
                }
                let q = |v: [f32; 4]| {
                    [
                        v[0].to_bits(),
                        v[1].to_bits(),
                        v[2].to_bits(),
                        v[3].to_bits(),
                    ]
                };
                eprintln!(
                    "VECPROBE a1=0x{a1:08x} halfs=[{hs}] s3=0x{s3:08x} ptr[s3+0x10]=0x{p:08x} v0=0x{:08x} t4=0x{:08x} vf28={:08x?} vf29={:08x?} vf30={:08x?} vf31={:08x?} mem=[{mem}]",
                    self.u32(2),
                    self.u32(12),
                    q(self.vf[28]),
                    q(self.vf[29]),
                    q(self.vf[30]),
                    q(self.vf[31]),
                );
            }
        }
        // Script VM probe (FFX_VM_PROBE=1): state of the loop 0x202c00
        // (FUN_00202B50) at passes 1, 2, 100, 10000, 1000000.
        if pc == 0x0020_2c00 && *envflag::VM_PROBE {
            let n = self.pc_hist.get(&pc).copied().unwrap_or(0);
            if matches!(n, 1 | 2 | 100 | 10_000 | 1_000_000) {
                let s0 = self.u32(16);
                let ptr = self.rw(s0.wrapping_add(124));
                let bytes: Vec<String> = (0..8).map(|k| format!("{:02x}", self.rb(ptr.wrapping_add(k)))).collect();
                eprintln!(
                    "VM-PROBE n={n} blocks={} s0=0x{s0:08x} ptr124=0x{ptr:08x} [132]=0x{:08x} cnt140={} lim144={} a0={} bytes@ptr={}",
                    self.vblank_blocks,
                    self.rw(s0.wrapping_add(132)),
                    self.rw(s0.wrapping_add(140)),
                    self.rw(s0.wrapping_add(144)),
                    self.u32(4),
                    bytes.join(" ")
                );
            }
        }
        // Watch of the game scheduler slot posters (1st pass):
        // who calls them, to find out why only slot 1 is active.
        if self.trace
            && self.pc_hist.get(&pc) == Some(&1)
            && matches!(
                pc,
                0x0016_4060 | 0x0016_4340 | 0x0016_4648 | 0x0016_5408 | 0x0016_4840 | 0x0017_1718 | 0x0016_2e00
            )
        {
            eprintln!("POSTER first-hit pc=0x{pc:08x} ra=0x{:08x}", self.u32(31));
        }
        // State of the continuation queue at the entry of the switch
        // (sampled): empty (no task ever queued) or full?
        // (`lui 0x58; -13416` = 0x57CB98, etc. — signed offset!)
        if self.trace && pc == 0x0017_10d4 {
            let n = self.pc_hist.get(&pc).copied().unwrap_or(0);
            if matches!(n, 1 | 100 | 10000 | 100000) {
                eprintln!(
                    "CTX hit={n} at 0x1710d4: ctx98=0x{:08x} cnt_a0={} head_a4=0x{:08x} buf_a8=0x{:08x}",
                    self.rw(0x0057_cb98),
                    self.rw(0x0057_cba0),
                    self.rw(0x0057_cba4),
                    self.rw(0x0057_cba8)
                );
                let ctx = self.rw(0x0057_cb98);
                eprintln!(
                    "NODE ctx=0x{ctx:08x} q300=0x{:032x} q2f0=0x{:032x} q2e0=0x{:032x} ra_b0=0x{:08x}",
                    self.rq(ctx.wrapping_add(0x300)),
                    self.rq(ctx.wrapping_add(0x2f0)),
                    self.rq(ctx.wrapping_add(0x2e0)),
                    self.rw(ctx.wrapping_add(0xb0))
                );
            }
        }
    }

    /// HLE sceMcSync (FUN_002df8f0), extracted from `tick_body` (FFX_EE6) without change.
    /// Input: block pc (0x2df8f0). Output: true = the block is replaced (the
    /// tick returns false), false = the recompiled code continues.
    #[inline(never)]
    fn hle_mc_sync(&mut self, pc: u32) -> bool {
            static MC: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
            if *MC.get_or_init(|| std::env::var("FFX_MC_CARD").map(|v| v != "0").unwrap_or(true)) {
                let cmd = self.rw(0x0056_6388);
                static STUCK_POLLS: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
                if cmd != 0 {
                    STUCK_POLLS.store(0, std::sync::atomic::Ordering::Relaxed);
                    let p_cmd = self.u32(5);
                    let p_res = self.u32(6);
                    let res = crate::memcard::result_for_cmd(cmd as i32);
                    self.ww(0x0058_cf00, 2);
                    self.ww(0x0058_cf04, 0x1f00);
                    self.ww(0x0058_cf08, 1);
                    if p_cmd != 0 {
                        self.ww(p_cmd, cmd);
                    }
                    if p_res != 0 {
                        self.ww(p_res, res as u32);
                    }
                    self.ww(0x0078_d5c0, res as u32);
                    self.ww(0x0056_6388, 0);
                    // As with sceMcSync: the lock is released as soon as the command is finished. The menu chains the next
                    // command in the same image; without this PollSema fails ("memory card read failed").
                    let mc_sema = self.rw(0x0056_638c) as i32;
                    if let Some((_, max, count)) = self.semas.get_mut(&mc_sema) {
                        if *count < *max {
                            *count += 1;
                        }
                    }
                    static N: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
                    if N.fetch_add(1, std::sync::atomic::Ordering::Relaxed) < 20
                        || std::env::var("FFX_MC_TRACE").map(|v| v != "0").unwrap_or(false)
                    {
                        eprintln!(
                            "MC-CARD sync cmd=0x{cmd:x} result={res} p_cmd=0x{p_cmd:08x} p_res=0x{p_res:08x} vbl={}",
                            self.vblank_frames
                        );
                    }
                    self.set32(2, 1);
                    self.pc = pc;
                    return true;
                } else {
                    // Snapshot recovery: only if the semaphore stays exhausted
                    // for a long time without any command being issued (restored-snapshot case),
                    // not in the normal window between WaitSema and issuing.
                    let mc_sema = self.rw(0x0056_638c) as i32;
                    if self.rw(0x0078_c024) != 0 && !MC_SNAP_RECOVERED.load(std::sync::atomic::Ordering::Relaxed) {
                        if let Some((_, _, count)) = self.semas.get_mut(&mc_sema) {
                            if *count == 0 {
                                let n = STUCK_POLLS.fetch_add(1, std::sync::atomic::Ordering::Relaxed) + 1;
                                if n > 2000 {
                                    *count = 1;
                                    MC_SNAP_RECOVERED.store(true, std::sync::atomic::Ordering::Relaxed);
                                    if std::env::var("FFX_MC_TRACE").map(|v| v != "0").unwrap_or(false) {
                                        eprintln!("MC-CARD recup semaphore id={mc_sema} a 1 vbl={}", self.vblank_frames);
                                    }
                                }
                            } else {
                                STUCK_POLLS.store(0, std::sync::atomic::Ordering::Relaxed);
                            }
                        }
                    }
                }
            }
        false
    }

    /// HLE scePadPortOpen (FUN_002dded8), extracted from `tick_body` (FFX_EE6) without change.
    /// Output: always true (the block is replaced).
    #[inline(never)]
    fn hle_pad_port_open(&mut self, pc: u32) -> bool {
            let port = self.u32(4);
            let slot = self.u32(5);
            let area = self.u32(6);
            let entry = 0x0078_bc90u32
                .wrapping_add(port.wrapping_mul(112))
                .wrapping_add(slot.wrapping_mul(28));
            self.ww(entry.wrapping_add(16), 1);
            self.ww(entry, area);
            for k in 0..2u32 {
                let st = area.wrapping_add(k * 128);
                self.wb(st.wrapping_add(112), 6);
                self.wb(st.wrapping_add(113), 0);
                self.ww(st.wrapping_add(96), 32);
                self.ww(st.wrapping_add(88), 1);
            }
            // FFX_PAD_P2S (active by default, =0 to disable): starting state of the two ports
            // (see `PAD_CONNECTED` and `MISSING_PAD`).
            static PAD_P2S: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
            if *PAD_P2S.get_or_init(|| std::env::var("FFX_PAD_P2S").map(|v| v != "0").unwrap_or(true)) {
                let tpl: &[u8; 256] = if port == 0 { &PAD_CONNECTED } else { &MISSING_PAD };
                for (k, b) in tpl.iter().enumerate() {
                    self.wb(area.wrapping_add(k as u32), *b);
                }
                eprintln!("PAD-P2S port={port} slot={slot} area=0x{area:08x}");
            }
            self.set32(2, 1);
            self.pc = pc;
            return true;
    }

    fn tick_body(&mut self, pc: u32) -> bool {
        if tick_active_reasons() {
            INPUTS_BODY.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        }
        // Probe: stores the PC of the current instruction (read-only for the game).
        self.pc = pc;
        // Spread VIF1 transfer: a few words per EE code block. The game waits
        // on the channel without yielding (recompiled wait loop): pumping
        // only at VBlanks would block; here the cursor advances while
        // the CPU runs, and the RDRAM is re-read at each slice.
        if *VIF1_STREAM && self.vif1_chain.is_some() {
            self.vif1_chain_pump(vif1_dma_wpb());
        }
        // Resume safety net: VBlank forced after `vbl_guard` blocks without a VBlank.
        if self.vbl_guard > 0 {
            self.vbl_guard_blocks += 1;
            if self.vbl_guard_blocks >= self.vbl_guard {
                self.fire_vblank();
            }
        }
        // Simulated VBlank: INTC handler of cause 2 (VBLANK start) at a fixed period.
        if self.vblank_period > 0 {
            self.vblank_blocks += 1;
            if self.vblank_blocks % self.vblank_period == 0 {
                self.fire_vblank();
                // Mode 3: VBlank = end of slice (rotation between threads of the same priority).
                if self.sched_mode == 3 {
                    self.kt.slice_expired = true;
                    self.kt_check_resched();
                }
            }
        }
        // Coverage histogram: only if a probe depends on it.
        let first = if self.hist_on {
            let c = self.pc_hist.entry(pc).or_default();
            *c += 1;
            *c == 1
        } else {
            false
        };
        // Per-PC diagnostic probes: a single boolean test when none is requested.
        if *envflag::PC_PROBES || self.trace {
            self.tick_probes(pc, first);
        }
        // VBL139 regression (mcboot): FUN_00132588, state 9, path 0x132a60.
        // When the save is found with an identical size and s3[11]==1, the
        // original code branches to the dispatch with a1=18 but never
        // writes state 18 into s3[0] (it only writes s3[12]=4),
        // which makes state 9 loop indefinitely and blocks startup at the
        // first VBL where the card is probed. We force state 18.
        if pc == PC_MCBOOT_STATE9 {
            self.patch_mcboot(pc);
        }
        // HLE scePadPortOpen (0x2dded8): the recompiled code reads a constant
        // PadState index (mult1 not integrated into the indexing), so
        // port 1 is seen as "already open" and the game's loop never exits.
        // Return 1 directly and initialize PadState/DMA.
        // FFX_MC_CARD (active by default, =0 to disable): libmc wait without blocking (FUN_002df8f0, type
        // sceMcSync(mode, &cmd, &result)): a command in progress ([0x566388])
        // is finished at once, like a formatted PS2 card
        // (getinfo: type=2, free=0x1F00, format=1 at 0x58CF00), result 0.
        if pc == 0x002d_f8f0 && self.hle_mc_sync(pc) {
            return false;
        }
        if pc == 0x002d_ded8 && self.hle_pad_port_open(pc) {
            return false;
        }
        if self.trace && self.steps_left % 1_000_000 == 0 {
            eprintln!("[{:>12}] pc=0x{pc:08x}", self.steps_left);
        }
        // Deferred delivery of the end of a CD read (see
        // `cd_read_done`): the libcdvd callback thread is deferred, so
        // we produce its effect here, just before the game waits for the end
        // of the command in FUN_00163710.
        if self.cd_read_done && pc == 0x0016_3710 {
            self.deliver_cd_read();
        }
        if self.trace {
            // TEMP: instrumentation of the CD/SIF path.
            match pc {
                0x0015_b850 => eprintln!(
                    "F15b850-IN stec0=0x{:08x} stec4=0x{:08x}",
                    self.rw(0x0059_1ec0),
                    self.rw(0x0059_1ec4)
                ),
                0x0017_1264 => {
                    let n = self.pc_hist.get(&pc).copied().unwrap_or(0);
                    if n <= 20 {
                        let r10 = self.u64(10) as u32;
                        let node = self.rq(r10) as u32;
                        let cnt = self.rq(node.wrapping_add(0x300)) as u128;
                        eprintln!(
                            "RESUME-CNT hit={n} entry=0x{r10:08x} node=0x{node:08x} counter_i64={}",
                            cnt as i64
                        );
                    }
                }
                0x0017_14_2c => {}
                0x0017_128c => eprintln!("RESUME-PATH ra31=0x{:08x}", self.u32(31)),
                0x0017_1264 => eprintln!(
                    "RESUME node=0x{:08x} counter=0x{:08x} ra31=0x{:08x}",
                    self.u64(9) as u32,
                    self.u64(1) as u32,
                    self.u32(31)
                ),
                0x0011_c470 if self.pc_hist.get(&pc) == Some(&2_000_000) => {
                    // Allocator loop FUN_0011c358: dump of the
                    // heap descriptor (s3) and of the nodes (s1).
                    let s3 = self.u32(19);
                    let d: Vec<String> = (0..6).map(|j| format!("{:08x}", self.rw(s3.wrapping_add(j * 4)))).collect();
                    eprintln!("HEAPLOOP s3=0x{s3:08x} desc={d:?} s1=0x{:08x} s4=0x{:08x} align=0x{:08x} ra=0x{:08x} a3sz=0x{:08x}",
                        self.u32(17), self.u32(20), self.rw(0x0058_08c0), self.rw(self.u32(29).wrapping_add(176)), self.rw(self.u32(29).wrapping_add(16)));
                    let mut n = self.u32(17);
                    for _ in 0..12 {
                        let w: Vec<String> = (0..4).map(|j| format!("{:08x}", self.rw(n.wrapping_add(j * 4)))).collect();
                        eprintln!("HEAPLOOP node 0x{n:08x} {w:?}");
                        n = self.rw(n);
                        if n == 0 { break; }
                    }
                }
                0x0011_c5b4 if self.pc_hist.get(&pc).copied().unwrap_or(0) <= 3 => {
                    // Allocation failure FUN_0011c358 ("Memory Not Enough"):
                    // heap s5, size s4, name fp, caller ra saved.
                    let fp = self.u32(30);
                    let mut name = String::new();
                    for k in 0..40u32 {
                        let b = self.rb(fp.wrapping_add(k));
                        if b == 0 { break; }
                        name.push(b as char);
                    }
                    eprintln!(
                        "ALLOCFAIL heap={} size=0x{:08x} name={name:?} fp=0x{fp:08x} ra_saved=0x{:08x} dir={}",
                        self.u32(21), self.u32(20), self.rw(self.u32(29).wrapping_add(176)), self.rw(self.u32(29))
                    );
                }
                0x0019_0ea8 if self.u32(5) > 0x0010_0000 => {
                    // rcbgAnime: alloc(n*4) with an aberrant n.
                    let a0 = self.u32(4);
                    let w: Vec<String> = (0..12).map(|j| format!("{:08x}", self.rw(a0.wrapping_add(j * 4)))).collect();
                    eprintln!("RCBG n=0x{:08x} obj=0x{a0:08x} ra=0x{:08x} s0=0x{:08x} s1=0x{:08x} s2=0x{:08x} obj={w:?}",
                        self.u32(5), self.u32(31), self.u32(16), self.u32(17), self.u32(18));
                    let st = self.u32(16);
                    let (b, cur) = (self.rw(st), self.rw(st.wrapping_add(4)));
                    let w: Vec<String> = (0..48).map(|j| format!("{:08x}", self.rw(cur.wrapping_sub(160).wrapping_add(j * 4)))).collect();
                    eprintln!("RCBG stream [0]=0x{b:08x} cur=0x{cur:08x} (cur-160..) {w:?}");
                }
                0x0016_38f0 => {
                    // FUN_00163788 large file: end of the backward copy.
                    let a0 = self.u32(4).wrapping_add(1);
                    eprintln!("BIGDECOMP start=0x{a0:08x} type={} s1=0x{:08x} bounce=0x{:08x}", self.rb(a0), self.u32(17), self.rw(0x0059_5f50));
                }
                0x0025_5cf8 | 0x0025_5ec8 => eprintln!(
                    "DECOMP{} a0=0x{:08x} a1=0x{:08x} a2=0x{:08x} a3=0x{:08x} ra=0x{:08x}",
                    if pc == 0x0025_5cf8 { 1 } else { 2 }, self.u32(4), self.u32(5), self.u32(6), self.u32(7), self.u32(31)
                ),
                0x0016_3a28 => {
                    // File read request (FUN_00163970, s2): size
                    // [s2+44] and neighboring fields.
                    let s2 = self.u32(18);
                    let w: Vec<String> = (0..16).map(|j| format!("{:08x}", self.rw(s2.wrapping_add(j * 4)))).collect();
                    eprintln!("FREQ s2=0x{s2:08x} s3=0x{:08x} ra=0x{:08x} words={w:?}", self.u32(19), self.u32(31));
                }
                0x0016_377c => eprintln!(
                    "F163710-RET v0=0x{:08x} st591ec4=0x{:08x} cbsem=0x{:08x} ncmds=0x{:08x}",
                    self.u32(2),
                    self.rw(0x0059_1ec4),
                    self.rw(0x0056_63f0),
                    self.rw(0x0056_63e8)
                ),
                0x0025_4980 => {
                    // Decompressor dispatch: type = [a1+0] (0..2 valid).
                    let a1 = self.u32(5);
                    let w: Vec<String> = (0..4).map(|j| format!("{:08x}", self.rw(a1.wrapping_add(j * 4)))).collect();
                    eprintln!(
                        "DECOMP a0=0x{:08x} a1=0x{a1:08x} ra=0x{:08x} data={w:?}",
                        self.u32(4),
                        self.u32(31)
                    );
                }
                0x0016_31f0 => eprintln!(
                    "F1631a0 a0=0x{:08x} a1=0x{:08x} a2=0x{:08x} a3=0x{:08x}",
                    self.u32(4),
                    self.u32(5),
                    self.u32(6),
                    self.u32(7)
                ),
                0x002f_b4c8 => eprintln!(
                    "SIF SUBMIT args a0=0x{:08x} a1=0x{:08x} a2=0x{:08x} a3=0x{:08x} t0=0x{:08x} t1=0x{:08x} t2=0x{:08x} t3=0x{:08x} ra=0x{:08x}",
                    self.u32(4), self.u32(5), self.u32(6), self.u32(7),
                    self.u32(8), self.u32(9), self.u32(10), self.u32(11), self.u32(31)
                ),
                0x0025_123c => eprintln!("SIF SUBMIT-RET v0=0x{:08x}", self.u32(2)),
                0x0025_11dc => eprintln!("SIF POLL-RET v0=0x{:08x} a0=0x{:08x} ra=0x{:08x}", self.u32(2), self.u32(4), self.u32(31)),

                0x002f_ed74 => eprintln!("DEVCTL-FAIL recv=0x{:08x} ra=0x{:08x}", self.rw(0x00794a00), self.u32(31)),
                0x002e_17d4 => eprintln!("CDBIND-RET v0=0x{:08x} client=0x{:08x} rid=0x{:08x}", self.u32(2), self.u32(16), self.rw(self.u32(16).wrapping_add(0x24))),
                0x002e_187c => eprintln!("CDCALL-RET v0=0x{:08x} recv0=0x{:08x}", self.u32(2), self.rw(0x0056_75c0)),
                0x002e_18cc => eprintln!("F1700-RET v0=0x{:08x} recv0=0x{:08x}", self.u32(2), self.rw(0x0056_75c0)),
                0x0016_50c4 => eprintln!("LOOP2D-RET v0=0x{:08x}", self.u32(2)),
                0x002e_1190 => eprintln!("F1108-RET v0=0x{:08x}", self.u32(2)),
                0x002e_1b7c => eprintln!("F2E19C0-RET v0=0x{:08x}", self.u32(2)),
                0x0016_3290 => eprintln!("F1631F0-RET v0=0x{:08x}", self.u32(2)),
                0x0016_5004 => eprintln!("LOOP1D-RET v0=0x{:08x} s0=0x{:08x}", self.u32(2), self.u32(16)),
                0x0016_4fe0 => eprintln!("LOOP1-RET v0=0x{:08x} s0=0x{:08x}", self.u32(2), self.u32(16)),
                0x0016_50a8 => eprintln!("LOOP2-RET v0=0x{:08x} s0=0x{:08x}", self.u32(2), self.u32(16)),
                0x002d_1e58 => eprintln!("FUN2070-RET v0=0x{:08x}", self.u32(2)),
                0x0025_13a4 => {} // reserve added
                _ => {}
            }
        }
        // The current pc is stored for the access instrumentation.
        self.pc = pc;
        // Quantum of a deferred thread exhausted: grace until the next
        // main-loop wait point (`slice_yield_point`),
        // bounded by the remaining budget (`slice_grace_cap`).
        self.consume_budget()
    }
}

#[cfg(test)]
mod ee_fast_tests;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn comparison_ps2_exponent_255_is_finished_and_ordered() {
        // 0x7fffffff is a finite number on the R5900 (exponent 255), not a host
        // NaN: 8.0 < PS2_MAX must be TRUE, otherwise the game skips the bounding
        // of f21 (fns_05/src/f05.rs:10414-10419).
        assert!(Ctx::ps2_fcmp_bits(0x34, 0x4100_0000, 0x7fff_ffff));
        assert!(!Ctx::ps2_fcmp_bits(0x32, 0x4100_0000, 0x7fff_ffff));
    }

    #[test]
    fn set32_preserve_64_bits_tops() {
        let mut c = Ctx::new();
        c.gpr[12] = 0xdeadbeef_cafebabe_0000_0000_0000_0000;
        c.set32(12, 0xffff_ff80);
        assert_eq!(c.gpr[12], 0xdeadbeef_cafebabe_ffff_ffff_ffff_ff80);
        c.set32(12, 0x7fff_ffff);
        assert_eq!(c.gpr[12], 0xdeadbeef_cafebabe_0000_0000_7fff_ffff);
    }

    #[test]
    fn sign_extension() {
        let mut ctx = Ctx::new();
        ctx.set32(2, 0x8000_0001);
        assert_eq!(ctx.gpr[2], (0x8000_0001u32 as i32 as i64 as u64) as u128);
        assert_eq!(ctx.u64(2), 0xffff_ffff_8000_0001);
        ctx.set32(2, 5);
        assert_eq!(ctx.u64(2), 5);
    }

    #[test]
    fn fx169_switch() {
        // Disabled by default: only the value "1" enables the option.
        assert!(!fx169_active(None));
        assert!(fx169_active(Some("1")));
        assert!(!fx169_active(Some("0")));
        assert!(!fx169_active(Some("")));
        assert!(!fx169_active(Some("true")));
        assert!(!fx169_active(Some("2")));
    }

    #[test]
    fn fx169_factor_readable_and_clamp() {
        // Default value = constant of the PCSX2 patch, exactly 0x3F19999A.
        assert_eq!(fx169_factor(None).to_bits(), 0x3F19_999A);
        assert_eq!(FX169_FACTOR_DEFAULT.to_bits(), 0x3F19_999A);
        assert_eq!(FX169_FACTOR_4_3.to_bits(), 0x3F4C_CCCD);
        assert_eq!(fx169_factor(Some("0.8")).to_bits(), FX169_FACTOR_4_3.to_bits());
        // Aberrant values -> default value.
        for bad_value in ["", "abc", "0", "-1", "4", "1e9", "NaN", "inf"] {
            assert_eq!(fx169_factor(Some(bad_value)).to_bits(), 0x3F19_999A, "{bad_value}");
        }
        assert_eq!(fx169_factor(Some("0.75")).to_bits(), 0.75f32.to_bits());
    }

    #[test]
    fn fx169_report_aspect_16_9() {
        // 0.8 x (4/3)/(16/9) = 0.6: this is indeed the factor applied to the camera.
        let r = (4.0f32 / 3.0) / (16.0 / 9.0);
        assert!((r - 0.75).abs() < 1e-6, "r={r}");
        let expected = FX169_FACTOR_4_3 * r;
        assert!(
            (expected - FX169_FACTOR_DEFAULT).abs() < 1e-6,
            "0.8*0.75={expected} != 0.6"
        );
    }

    #[test]
    fn fx169_application_counter() {
        // The counter serves as proof, in the execution log, that the 16:9 path
        // was taken in FUN_001a5710 (camera x3 per call).
        let before_value = FX169_APPLICATIONS.load(std::sync::atomic::Ordering::Relaxed);
        fx169_note_camera(FX169_FACTOR_DEFAULT);
        fx169_note_camera(0.75);
        let after = FX169_APPLICATIONS.load(std::sync::atomic::Ordering::Relaxed);
        assert_eq!(after - before_value, 2);
    }

    #[test]
    fn vu0_vrinit_vrget_vrnext() {
        let mut ctx = Ctx::new();
        ctx.vf[1] = [1.5, 0.0, 0.0, 0.0];
        // vrinit R, vf1x (0x4a00fc3e in FFX with vf31)
        ctx.vu_macro(0x4a00_0c3e);
        assert_eq!(ctx.vu_r, 0x3fc0_0000);
        // vrget.xyzw vf2, R
        ctx.vu_macro(0x4be2_043d);
        assert_eq!(ctx.vf[2], [1.5; 4]);
        // vrnext: stays in [1, 2)
        ctx.vu_macro(0x4be2_043c);
        assert!(ctx.vf[2][0] >= 1.0 && ctx.vf[2][0] < 2.0);
        assert_ne!(ctx.vu_r, 0x3fc0_0000);
    }

    #[test]
    fn r5900_mult_writes_rd_and_splits_hilo() {
        let mut ctx = Ctx::new();
        // `mult v1, s6, v0` (FUN_00171ad0) : v1 <- LO.
        ctx.mult(3, 2, 4880);
        assert_eq!(ctx.u64(3), 9760);
        assert_eq!(ctx.lo as u64, 9760);
        assert_eq!(ctx.hi as u64, 0);
        // 32x32 product: HI = bits 63:32 (GCC constant division).
        ctx.multu(0, 0xffff_ffff, 0xaaaa_aaab);
        assert_eq!(ctx.hi as u64, 0xffff_ffff_aaaa_aaaa);
        assert_eq!(ctx.lo as u64, 0x5555_5555);
        ctx.mult(0, (-7i32) as u32, 3);
        assert_eq!(ctx.lo as u64, (-21i64) as u64);
        assert_eq!(ctx.hi as u64, u64::MAX);
        // MADD accumulates on the 32-bit {HI,LO} and writes rd.
        ctx.mult(0, 0x10000, 0x10000);
        ctx.madd(5, 2, 3);
        assert_eq!(ctx.hi as u64, 1);
        assert_eq!(ctx.u64(5), 6);
    }

    /// Reference: byte-by-byte access (index `idx` then `ix` per byte), as before.
    fn ref_idx(spr_sep: bool, a: u32) -> usize {
        if spr_sep && (a & 0xFFFF_C000) == 0x7000_0000 {
            RAM_SIZE + (a as usize & 0x3FFF)
        } else {
            (a as usize) & (RAM_SIZE - 1)
        }
    }

    #[test]
    fn ram_slices_match_bytewise_ref() {
        let mut seed_value: u64 = 0x9e37_79b9_7f4a_7c15;
        let mut next_value = move || {
            seed_value ^= seed_value << 13;
            seed_value ^= seed_value >> 7;
            seed_value ^= seed_value << 17;
            seed_value
        };
        for spr_sep in [false, true] {
            let mut ctx = Ctx::new();
            ctx.spr_sep = spr_sep;
            for b in ctx.ram.iter_mut() {
                *b = next_value() as u8;
            }
            let mut ref_ram = ctx.ram.clone();
            for _ in 0..20_000 {
                let r = next_value();
                // RAM addresses (including the edges of the 32 MB and of the scratchpad), never IO/GS.
                let a = match (r >> 8) % 4 {
                    0 => (next_value() as u32) & 0x01ff_ffff,
                    1 => 0x7000_0000 | (next_value() as u32 & 0x3fff),
                    2 => (RAM_SIZE as u32).wrapping_sub(16 * (next_value() as u32 % 8)) | (next_value() as u32 & 0xf),
                    _ => 0x7000_3fe0 + 16 * (next_value() as u32 % 3) + (next_value() as u32 & 0xf),
                };
                let a_al = a & !0xF;
                match r % 6 {
                    0 => {
                        let n = 1 + (next_value() % 40) as usize;
                        let mut got = Vec::new();
                        ctx.rq_each(a, n, |q| got.push(q));
                        let exp: Vec<u128> = (0..n)
                            .map(|k| {
                                let b = ref_read(&ref_ram, spr_sep, a_al.wrapping_add(16 * k as u32), 16);
                                u128::from_le_bytes(b.try_into().unwrap())
                            })
                            .collect();
                        assert_eq!(got, exp, "rq_each a=0x{a:08x} n={n} spr={spr_sep}");
                    }
                    1 => {
                        let b = ref_read(&ref_ram, spr_sep, a_al, 16);
                        assert_eq!(ctx.rq(a), u128::from_le_bytes(b.try_into().unwrap()), "rq a=0x{a:08x}");
                    }
                    2 => {
                        let b = ref_read(&ref_ram, spr_sep, a, 4);
                        assert_eq!(ctx.rw(a), u32::from_le_bytes(b.try_into().unwrap()), "rw a=0x{a:08x}");
                        let b = ref_read(&ref_ram, spr_sep, a, 2);
                        assert_eq!(ctx.rh(a), u16::from_le_bytes(b.try_into().unwrap()), "rh a=0x{a:08x}");
                    }
                    3 => {
                        let b = ref_read(&ref_ram, spr_sep, a, 8);
                        assert_eq!(ctx.rd(a), u64::from_le_bytes(b.try_into().unwrap()), "rd a=0x{a:08x}");
                    }
                    4 => {
                        let v = ((next_value() as u128) << 64) | next_value() as u128;
                        ctx.wq(a, v);
                        ref_write(&mut ref_ram, spr_sep, a_al, &v.to_le_bytes());
                    }
                    _ => {
                        let v = next_value() as u32;
                        ctx.ww(a, v);
                        ref_write(&mut ref_ram, spr_sep, a, &v.to_le_bytes());
                        let w = next_value() as u64;
                        ctx.wd(a, w);
                        ref_write(&mut ref_ram, spr_sep, a, &w.to_le_bytes());
                    }
                }
            }
            assert!(ctx.ram == ref_ram, "RAM contents differ (spr_sep={spr_sep})");
        }
    }

    fn ref_read(ram: &[u8], spr_sep: bool, a: u32, n: usize) -> Vec<u8> {
        let i = ref_idx(spr_sep, a);
        (0..n).map(|k| ram[ix(i, k)]).collect()
    }

    fn ref_write(ram: &mut [u8], spr_sep: bool, a: u32, bytes: &[u8]) {
        let i = ref_idx(spr_sep, a);
        for (k, x) in bytes.iter().enumerate() {
            ram[ix(i, k)] = *x;
        }
    }

    #[test]
    fn memory_is_little_endian() {
        let mut ctx = Ctx::new();
        ctx.ww(0x100, 0x1234_5678);
        assert_eq!(ctx.rb(0x100), 0x78);
        assert_eq!(ctx.rh(0x100), 0x5678);
        assert_eq!(ctx.rw(0x100), 0x1234_5678);
        ctx.wq(0x200, 0x0011_2233_4455_6677_8899_aabb_ccdd_eeff);
        assert_eq!(ctx.rq(0x200), 0x0011_2233_4455_6677_8899_aabb_ccdd_eeff);
    }

    #[test]
    fn signed_division() {
        let mut ctx = Ctx::new();
        ctx.div(-7, 2);
        assert_eq!(ctx.lo as u64 as i64, -3);
        assert_eq!(ctx.hi as u64 as i64, -1);
        ctx.divu(7, 2);
        assert_eq!(ctx.lo as u64, 3);
        assert_eq!(ctx.hi as u64, 1);
    }

    /// Fast paths of 25/12 checked against their original definition: add/sub/mul, `cvt.w.s`, `lqc2`/`sqc2`.
    #[test]
    fn fast_paths_equal_origin() {
        let mut g = 0x2545_f491_4f6c_dd1du64;
        let mut pull = || {
            g ^= g << 13;
            g ^= g >> 7;
            g ^= g << 17;
            g
        };
        // Arbitrary bits, zeros and denormals, exponent 255, exponents close to 1 and 254.
        let pattern = |r: u64| {
            let b = (r >> 8) as u32;
            match r & 7 {
                0 => b & 0x8000_0000,
                1 => b & 0x807f_ffff,
                2 => b | 0x7f80_0000,
                3 => (b & 0x80ff_ffff) | 0x0080_0000,
                4 => (b & 0x807f_ffff) | 0x7f00_0000,
                5 => (b & 0x81ff_ffff) | 0x4e00_0000,
                _ => b,
            }
        };
        let origin = |op: fn(f32, f32) -> f32, d: fn(f64, f64) -> f64, a: f32, b: f32| {
            let r = op(a, b);
            if fspecial(a) | fspecial(b) | fspecial(r) { ps2_from_double(d(ps2_to_double(a), ps2_to_double(b))) } else { r }
        };
        let mut c = Ctx::new();
        for _ in 0..500_000 {
            let (a, b) = (f32::from_bits(pattern(pull())), f32::from_bits(pattern(pull())));
            let m = (a.to_bits(), b.to_bits());
            assert_eq!(ps2_fadd(a, b).to_bits(), origin(|x, y| x + y, |x, y| x + y, a, b).to_bits(), "add {m:x?}");
            assert_eq!(ps2_fsub(a, b).to_bits(), origin(|x, y| x - y, |x, y| x - y, a, b).to_bits(), "sub {m:x?}");
            assert_eq!(ps2_fmul(a, b).to_bits(), origin(|x, y| x * y, |x, y| x * y, a, b).to_bits(), "mul {m:x?}");
            c.set_fbits(1, m.0);
            c.fcvt_w_s(2, 1, 0x0d);
            let expected = ps2_to_double(a).clamp(i32::MIN as f64, i32::MAX as f64) as i32;
            // Beyond 2^30 the original path already saturates: only the usual case is compared with the exact value.
            if m.0 & 0x7fff_ffff <= 0x4e80_0000 {
                assert_eq!(c.fbits(2) as i32, expected, "cvt.w {m:x?}");
            }
        }
        for spr_sep in [false, true] {
            c.spr_sep = spr_sep;
            for _ in 0..20_000 {
                let r = pull();
                let i = (r & 31) as usize;
                let a = if r & 0x100 == 0 { 0x7000_0000 | ((r >> 16) as u32 & 0x3fff) } else { (r >> 16) as u32 & 0x01ff_ffff };
                let v = ((pull() as u128) << 64) | pull() as u128;
                c.wq(a, v);
                assert_eq!(c.rq(a), v);
                assert_eq!((0..16).fold(0u128, |t, k| t | (c.rb((a & !15) + k) as u128) << (8 * k)), v);
                c.lqc2(i, a);
                let lu = if i == 0 { 0x3f80_0000u128 << 96 } else { v };
                assert_eq!(c.vf_bits(i), lu);
                c.wq(a, !v);
                c.sqc2(i, a);
                assert_eq!(c.rq(a), lu);
            }
        }
    }

    #[test]
    fn fpu_arithmetic() {
        let mut ctx = Ctx::new();
        ctx.set_f(1, 1.5);
        ctx.set_f(2, 2.25);
        ctx.fadd_s(3, 1, 2);
        assert_eq!(ctx.f(3), 3.75);
        ctx.fmul_s(4, 1, 2);
        assert_eq!(ctx.f(4), 3.375);
        ctx.fcmp_s(0x32, 1, 2);
        assert_eq!(ctx.fcr31 & (1 << 23), 0);
        ctx.fcmp_s(0x3c, 1, 2);
        assert_ne!(ctx.fcr31 & (1 << 23), 0);
    }

    #[test]
    fn unaligned_doubleword_pair() {
        let mut ctx = Ctx::new();
        // Unaligned 8-byte word 0x11..0x18 at 0x103: LDR(0x103) then LDL(0x10a).
        for k in 0..8u32 {
            ctx.wb(0x103 + k, 0x11 + k as u8);
        }
        let rt = ctx.ldr(0x103, 0);
        let v = ctx.ldl(0x10a, rt);
        assert_eq!(v, 0x1817_1615_1413_1211);
        // SDR/SDL at 0x203 rewrite the same word.
        ctx.sdr(0x203, v);
        ctx.sdl(0x20a, v);
        for k in 0..8u32 {
            assert_eq!(ctx.rb(0x203 + k), 0x11 + k as u8);
        }
    }
}


/// State written by the console's pad driver (padman) into the game's zone: two copies of 128 bytes,
/// that the driver fills in turn (frame number at 88, the first copy one frame ahead).
/// `fields`: non-zero bytes of one copy, (position, value).
const fn zone_pad(fields: &[(usize, u8)]) -> [u8; 256] {
    let mut z = [0u8; 256];
    let mut i = 0;
    while i < fields.len() {
        z[fields[i].0] = fields[i].1;
        z[fields[i].0 + 128] = fields[i].1;
        i += 1;
    }
    z[88] = 0x3e;
    z[88 + 128] = 0x3d;
    z
}
/// Port 1: DualShock 2 at rest. 1 = analog mode (0x79), 2-3 = no button, 4-7 = sticks centered (0x7f),
/// 31 = end of the protocol frame (0x5a), 112 = ready (6).
const PAD_CONNECTED: [u8; 256] = zone_pad(&[
    (1, 0x79), (2, 0xff), (3, 0xff), (4, 0x7f), (5, 0x7f), (6, 0x7f), (7, 0x7f), (31, 0x5a), (40, 0x01), (42, 0xff), (43, 0xff), (44, 0xff), (45, 0xff), (46, 0x06), (48, 0x01), (49, 0x02), (51, 0x0a), (52, 0x01), (53, 0x01), (54, 0x01), (55, 0x14), (64, 0x02), (66, 0x01), (80, 0x04), (82, 0x07), (89, 0x03), (96, 0x20), (100, 0x02), (101, 0x79), (102, 0x03), (103, 0x01), (104, 0x02), (105, 0x01), (106, 0x02), (107, 0x01), (108, 0x01), (109, 0x01), (110, 0x03), (111, 0x06), (112, 0x06), (114, 0x01), (121, 0xff), (122, 0xff), (123, 0x03),
]);
/// Port 2: nothing connected.
const MISSING_PAD: [u8; 256] = zone_pad(&[(41, 0x01), (42, 0xff), (43, 0xff), (44, 0xff), (45, 0xff), (89, 0x03), (114, 0x02)]);

/// The native engine draws everything; the game's VIF1/VU1 and GIF/GS packets are ignored
/// (the transfers end normally for the game's logic).
/// Always true in this repository: the image comes from the native engine (ffx-engine). The compiler therefore removes from the program the
/// emulated GS, VIF1 and VU1 paths, kept here for the state-save format and for this crate's unit tests, which
/// check them (false in these tests only).
#[inline(always)]
pub const fn active_engine() -> bool { !cfg!(test) }

/// Reading of the image state (EE RAM), called when the game starts the display (start of the VIF1 channel).
static READING_ENGINE: std::sync::OnceLock<fn(&[u8])> = std::sync::OnceLock::new();
pub fn pose_reading_engine(reading: fn(&[u8])) {
    let _ = READING_ENGINE.set(reading);
}
