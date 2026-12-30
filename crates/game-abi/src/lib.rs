//! Binary interface between the engine and the game code.
//!
//! The game code is compiled once on the player's computer into a shared library; the engine is shipped already
//! compiled and loads it. Both see only this crate: the state the translated code touches directly ([`Ctx`]), the
//! table of the engine's services ([`Ops`]) and the description of the library ([`GameCode`]).
//! Any change of a layout or of a signature here must raise [`ABI_VERSION`].

#![allow(clippy::all)]

pub mod float;
mod memory;
mod ops_cpu;
pub mod vu;

pub use float::*;
pub use ops_cpu::hilo32;

/// Version of the interface: checked when the library is loaded.
pub const ABI_VERSION: u32 = 1;

/// Name of the only symbol exported by the game code library (type [`EntryPoint`]).
pub const SYMBOL: &str = "openfayth_game_code";
pub type EntryPoint = extern "C" fn() -> *const GameCode;

/// `Option<u32>` with a fixed layout (`jump`, `entry_pc`).
#[repr(C, u32)]
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum OptAddr {
    #[default]
    None,
    Some(u32),
}

impl OptAddr {
    #[inline(always)]
    pub fn get(self) -> Option<u32> {
        match self { OptAddr::Some(v) => Option::Some(v), OptAddr::None => Option::None }
    }
    #[inline(always)]
    pub fn take(&mut self) -> OptAddr { std::mem::replace(self, OptAddr::None) }
    #[inline(always)]
    pub fn unwrap_or(self, other: u32) -> u32 { self.get().unwrap_or(other) }
    #[inline(always)]
    pub fn is_some(self) -> bool { self != OptAddr::None }
    #[inline(always)]
    pub fn is_none(self) -> bool { self == OptAddr::None }
}

impl From<Option<u32>> for OptAddr {
    #[inline(always)]
    fn from(v: Option<u32>) -> Self {
        match v { Option::Some(v) => OptAddr::Some(v), Option::None => OptAddr::None }
    }
}

/// Guest memory: a byte slice with a fixed layout. Created, cloned and freed by the engine only.
#[repr(C)]
pub struct Ram {
    ptr: *mut u8,
    len: usize,
}

// SAFETY: `Ram` owns its bytes, like a `Box<[u8]>`.
unsafe impl Send for Ram {}
unsafe impl Sync for Ram {}

impl From<Vec<u8>> for Ram {
    fn from(v: Vec<u8>) -> Self {
        let len = v.len();
        Ram { ptr: Box::into_raw(v.into_boxed_slice()) as *mut u8, len }
    }
}
impl Drop for Ram {
    fn drop(&mut self) {
        // SAFETY: `ptr`/`len` come from the boxed slice of `from`.
        unsafe { drop(Box::from_raw(std::ptr::slice_from_raw_parts_mut(self.ptr, self.len))) }
    }
}
impl PartialEq for Ram {
    fn eq(&self, other: &Self) -> bool { self[..] == other[..] }
}
impl Eq for Ram {}
impl std::fmt::Debug for Ram {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result { write!(f, "Ram({} bytes)", self.len) }
}
impl Clone for Ram {
    fn clone(&self) -> Self { Ram::from(self.to_vec()) }
}
impl std::ops::Deref for Ram {
    type Target = [u8];
    #[inline(always)]
    fn deref(&self) -> &[u8] {
        // SAFETY: valid for `len` bytes as long as `self` lives.
        unsafe { std::slice::from_raw_parts(self.ptr, self.len) }
    }
}
impl std::ops::DerefMut for Ram {
    #[inline(always)]
    fn deref_mut(&mut self) -> &mut [u8] {
        // SAFETY: as above, and `&mut self` is exclusive.
        unsafe { std::slice::from_raw_parts_mut(self.ptr, self.len) }
    }
}

/// State of the guest processor that the translated code reads and writes directly. The engine's context
/// (`ps2_rt::Ctx`) starts with it: the callbacks of [`Ops`] get the whole context back from this pointer.
#[repr(C)]
#[derive(Clone)]
pub struct Ctx {
    /// 128-bit general registers (the 32/64-bit operations sign-extend).
    pub gpr: [u128; 32],
    /// 128-bit HI/LO registers (shared between scalar and MMI).
    pub hi: u128,
    pub lo: u128,
    /// HI1/LO1 bank used by the MMI `*1` instructions.
    pub hi1: u128,
    pub lo1: u128,
    /// FPU: 32 registers of 32 bits (IEEE-754 patterns).
    pub fpr: [u32; 32],
    pub fcr31: u32,
    pub pc: u32,
    /// Entry PC imposed by the dispatcher: makes it possible to resume a
    /// function in the middle of its body (secondary entry points of the
    /// game's coroutines, which restore a saved `ra`).
    pub entry_pc: OptAddr,
    /// Pending inter-function control transfer (`jr ra`, jump or
    /// call outside the function). Consumed by the root loop of
    /// `dispatch::call`.
    pub jump: OptAddr,
    pub ram: Ram,
    /// Bound of the memory fast path (`MEM_FAST_LIM`, or 0 when a memory probe
    /// is active: the accesses then go through the slow paths,
    /// which contain the zone tests, the watchpoints and the traces).
    pub mem_fast_lim: u32,
    /// VU0 macro: vector/integer registers, accumulator, Q and flags.
    pub vi: [u16; 16],
    pub vf: [[f32; 4]; 32],
    pub acc: [f32; 4],
    pub q: f32,
    pub vu_i: f32,
    /// `SA` register of the R5900 (MTSAB/MTSAH), used by QFSRV.
    pub sa: u32,
    pub vu_status: u32,
    pub vu_mac: u32,
    pub vu_clip: u32,
    /// R register of the VU0 (pseudo-random generator, float [1,2)).
    pub vu_r: u32,
    /// COP0 minimal (Index, Random, EntryLo...).
    pub cop0: [u32; 32],
    /// Number of instructions still allowed (`u64::MAX` = unlimited).
    /// Allows running recompiled code without staying blocked on a
    /// hardware wait loop.
    pub steps_left: u64,
    /// VBlank safety net for resume (0 = inactive): after loading a state without a
    /// VBlank period, a VBlank is forced if `vbl_guard` blocks run without
    /// any VBlank (inactivity or period) having taken place. Replaces the old fixed
    /// period of 20000 blocks, which cut the frames into about 20 VBlanks.
    pub vbl_guard: u64,
    /// Blocks executed since the last VBlank (`vbl_guard` safety net).
    pub vbl_guard_blocks: u64,
    /// True when `tick` has nothing else to do than decrement the budget and
    /// store the pc: no per-block hook is armed. Maintained by the engine.
    pub tick_fast: bool,
    /// A CD read (`sceCdRead`, client NCMD 0x567590, rpc 1) was
    /// accepted by the IOP; the end of the DMA must deliver the CD callback and
    /// release the n-command semaphore, as the `_CdCallbackLoop` thread
    /// would do (deferred).
    pub cd_read_done: bool,
    /// Services of the engine.
    pub ops: &'static Ops,
}

impl Ctx {
    /// All registers at zero, budget unlimited, fast paths off: the engine sets the rest.
    pub fn new(ops: &'static Ops, ram: Vec<u8>) -> Self {
        Ctx {
            gpr: [0; 32], hi: 0, lo: 0, hi1: 0, lo1: 0, fpr: [0; 32], fcr31: 0, pc: 0,
            entry_pc: OptAddr::None, jump: OptAddr::None, ram: ram.into(), mem_fast_lim: 0,
            vi: [0; 16], vf: [[0.0; 4]; 32], acc: [0.0; 4], q: 0.0, vu_i: 0.0, sa: 0,
            vu_status: 0, vu_mac: 0, vu_clip: 0, vu_r: 0, cop0: [0; 32],
            steps_left: u64::MAX, vbl_guard: 0, vbl_guard_blocks: 0, tick_fast: false, cd_read_done: false, ops,
        }
    }
}

/// Services of the engine called by the game code: every slow or rare path. All get the context pointer
/// received by the translated function.
#[repr(C)]
pub struct Ops {
    /// [`ABI_VERSION`] and size of this table.
    pub version: u32,
    pub size: u32,
    // Memory outside the fast limit (scratchpad, I/O, GS registers, probes). 128-bit values go by pointer.
    pub rb_slow: unsafe extern "C-unwind" fn(*const Ctx, u32) -> u8,
    pub rh_slow: unsafe extern "C-unwind" fn(*const Ctx, u32) -> u16,
    pub rw_slow: unsafe extern "C-unwind" fn(*const Ctx, u32) -> u32,
    pub rd_slow: unsafe extern "C-unwind" fn(*const Ctx, u32) -> u64,
    pub rq_slow: unsafe extern "C-unwind" fn(*const Ctx, u32, *mut u128),
    pub wb_slow: unsafe extern "C-unwind" fn(*mut Ctx, u32, u8),
    pub wh_slow: unsafe extern "C-unwind" fn(*mut Ctx, u32, u16),
    pub ww_slow: unsafe extern "C-unwind" fn(*mut Ctx, u32, u32),
    pub wd_slow: unsafe extern "C-unwind" fn(*mut Ctx, u32, u64),
    pub wq_slow: unsafe extern "C-unwind" fn(*mut Ctx, u32, *const u128),
    // Block accounting when something is armed (VBlank, HLE, trace).
    pub tick_front_slow: unsafe extern "C-unwind" fn(*mut Ctx, u32, u32) -> bool,
    // System and instructions left to the engine.
    pub syscall: unsafe extern "C-unwind" fn(*mut Ctx),
    pub breakpoint: unsafe extern "C-unwind" fn(*mut Ctx),
    pub unimplemented: unsafe extern "C-unwind" fn(*mut Ctx, u32),
    pub unimplemented_call: unsafe extern "C-unwind" fn(*mut Ctx, u32),
    pub unimplemented_jump: unsafe extern "C-unwind" fn(*mut Ctx, u32),
    pub mmi: unsafe extern "C-unwind" fn(*mut Ctx, u32),
    pub vu_macro: unsafe extern "C-unwind" fn(*mut Ctx, u32),
    // 16:9 options of the player.
    pub ffx_169: unsafe extern "C-unwind" fn(*const Ctx) -> bool,
    pub ffx_169_fix: unsafe extern "C-unwind" fn(*const Ctx) -> bool,
    pub ffx_169_fx: unsafe extern "C-unwind" fn(*const Ctx) -> f32,
    pub fx169_note_camera: unsafe extern "C-unwind" fn(*const Ctx, f32),
    // Diagnostic probes: called only by a build with the `probes` feature.
    pub probe_read32: unsafe extern "C-unwind" fn(*const Ctx, u32, u32),
    pub probe_write32: unsafe extern "C-unwind" fn(*mut Ctx, u32, u32),
    pub probe_fpr: unsafe extern "C-unwind" fn(*mut Ctx, usize, u32),
}

/// Calls that only forward to [`Ops`].
impl Ctx {
    #[inline]
    pub fn syscall(&mut self) { unsafe { (self.ops.syscall)(self) } }
    #[cold]
    pub fn breakpoint(&mut self) { unsafe { (self.ops.breakpoint)(self) } }
    #[cold]
    pub fn unimplemented(&mut self, word: u32) { unsafe { (self.ops.unimplemented)(self, word) } }
    #[cold]
    pub fn unimplemented_call(&mut self, addr: u32) { unsafe { (self.ops.unimplemented_call)(self, addr) } }
    #[cold]
    pub fn unimplemented_jump(&mut self, addr: u32) { unsafe { (self.ops.unimplemented_jump)(self, addr) } }
    #[inline]
    pub fn mmi(&mut self, word: u32) { unsafe { (self.ops.mmi)(self, word) } }
    #[inline]
    pub fn vu_macro(&mut self, word: u32) { unsafe { (self.ops.vu_macro)(self, word) } }
    #[inline]
    pub fn ffx_169(&self) -> bool { unsafe { (self.ops.ffx_169)(self) } }
    #[inline]
    pub fn ffx_169_fix(&self) -> bool { unsafe { (self.ops.ffx_169_fix)(self) } }
    #[inline]
    pub fn ffx_169_fx(&self) -> f32 { unsafe { (self.ops.ffx_169_fx)(self) } }
    #[inline]
    pub fn fx169_note_camera(&self, f: f32) { unsafe { (self.ops.fx169_note_camera)(self, f) } }
}

/// A translated function of the game.
pub type GameFn = extern "C-unwind" fn(&mut Ctx);

/// Function covering the addresses `start..end`. `f` = `None`: the engine interprets this entry.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Entry {
    pub start: u32,
    pub end: u32,
    pub f: Option<GameFn>,
}

/// Next address and "it is a jump or a call" after one interpreted block.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Block {
    pub next: u32,
    pub jump: bool,
}

/// Engine functions used by the translated modules: a drawing taken by the native engine, and one interpreted block.
pub type Drawn = extern "C-unwind" fn(&mut Ctx, u32) -> bool;
pub type Interpret = extern "C-unwind" fn(&mut Ctx, u32) -> Block;
pub type ExecuteModule = extern "C-unwind" fn(&mut Ctx, Drawn, Interpret);

/// What the library gives to the engine. The first two fields are checked before anything else is read.
#[repr(C)]
pub struct GameCode {
    pub abi_version: u32,
    /// `size_of::<Ctx>()` as the library was compiled.
    pub ctx_size: u32,
    /// Functions of the executable, sorted by address.
    pub functions: *const Entry,
    pub function_count: usize,
    /// Functions of the module of the title screen, sorted by address.
    pub title: *const Entry,
    pub title_count: usize,
    /// Runs the translated modules loaded at 0x01B00000.
    pub execute_module: ExecuteModule,
}

// SAFETY: immutable tables of constants and function pointers.
unsafe impl Sync for GameCode {}

#[cfg(test)]
mod tests;
