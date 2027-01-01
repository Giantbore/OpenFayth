//! Full save and restore of the runtime state.
//!
//! Origin: original work for this runtime (not a port). GPL-3.0-or-later
//! licence, like the rest of the crate.
//!
//! # Environment variables
//!
//! - `FFX_SNAPSHOT_SAVE=<vbl>,<file>`: at the moment the VBlank counter reaches
//!   `<vbl>`, the whole state is written to `<file>` and
//!   execution continues normally.
//! - `FFX_SNAPSHOT_LOAD=<file>`: the state is read at startup (after
//!   the runtime initialisation and the ELF loading) and execution
//!   resumes at the saved PC.
//!
//! # Format (little-endian, unsigned integers unless stated)
//!
//! 48-byte header:
//!
//! ```text
//! offset  size    content
//! 0       8       magic "FFXSNAP\0"
//! 8       4       format version (1)
//! 12      4       byte-order marker, 0x01020304 (LE)
//! 16      8       total file length
//! 24      4       size of the EE RDRAM (32 MiB)
//! 28      4       size of the separate scratchpad (16 KiB)
//! 32      4       size of the GS VRAM (4 MiB)
//! 36      4       number of blocks that follow
//! 40      8       reserved (0)
//! ```
//!
//! Then the blocks, in a fixed order. Each block: 4-byte ASCII label,
//! body length as u64, body. The reader checks the label and the length
//! (fixed-size blocks are validated exactly: any difference is an error).
//!
//! ```text
//! label      body
//! "CORE"     scalars and collections of the Ctx (CPU registers, semaphores,
//!            deferred threads, counters, hardware registers other than GS)
//! "RAM "     EE RDRAM then the separate scratchpad zone (FFX_SPR_SEP), raw bytes
//! "IO  "     EE hardware registers: number of entries, (key u32, value u32)
//! "VU0 "     VU0 macro: vf[32][4], vi[16], acc[4], q, i, status, mac, clip, r
//! "VU1S"     persistent VU1 state (crate::vu1::State): vf/vi/acc/q/i/p/r,
//!            clip/mac/status, top/itop, next_pc, cycle, pending divisions
//! "VIF1"     VIF1: 16 KiB micro-memory, 16 KiB data memory, queue of
//!            pending words, registers (tops/itop/itops/base/offset/dbf/top/
//!            cl/wl/mode/mask/row/col), counters
//! "GS  "     GS: 4 MiB VRAM, 256 registers, GIF parser state per path,
//!            pending vertices, CLUT, transfer buffer, RGB framebuffer,
//!            statistics
//! "GLOB"     global counters (XGKICKS, UNPACK_NZ, KICK_OK, KICK_BAD,
//!            UNPACK_LOW, UNPACK_MIN, Q_OLD, ITOF_N)
//! "END "     empty terminating block
//! ```
//!
//! Purely diagnostic fields that are not needed for the resume are deliberately
//! omitted: `pc_hist` (coverage histogram), `trace`,
//! `call_fn`/`iso` (host process resources), `watch_left`.
//! `gpr` is stored as 128 bits (two u64) because the R5900's MMI operations
//! handle the 128 bits of the register.

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet, VecDeque};
use std::io;

use crate::{Ctx, RAM_SIZE};

pub const MAGIC: [u8; 8] = *b"FFXSNAP\0";
pub const VERSION: u32 = 1;
/// Byte-order marker: detects a file written by another machine.
const ENDIAN_MARK: u32 = 0x0102_0304;
pub const HEADER_LEN: usize = 48;
/// Size of the separate scratchpad zone (`ram[RAM_SIZE..]`).
pub const SPR_SIZE: usize = 0x4000;
pub const VRAM_SIZE: usize = 4 * 1024 * 1024;

fn inv(msg: String) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, msg)
}

// ------------------------------------------------------------------ write

/// Little-endian writer (accumulates into a `Vec<u8>`).
pub struct W {
    pub b: Vec<u8>,
}

impl W {
    pub fn new() -> Self {
        W { b: Vec::with_capacity(1 << 20) }
    }
    #[inline]
    pub fn u8(&mut self, v: u8) {
        self.b.push(v);
    }
    #[inline]
    pub fn bool(&mut self, v: bool) {
        self.b.push(v as u8);
    }
    #[inline]
    pub fn u16(&mut self, v: u16) {
        self.b.extend_from_slice(&v.to_le_bytes());
    }
    #[inline]
    pub fn u32(&mut self, v: u32) {
        self.b.extend_from_slice(&v.to_le_bytes());
    }
    #[inline]
    pub fn i32(&mut self, v: i32) {
        self.u32(v as u32);
    }
    #[inline]
    pub fn u64(&mut self, v: u64) {
        self.b.extend_from_slice(&v.to_le_bytes());
    }
    #[inline]
    pub fn usize(&mut self, v: usize) {
        self.u64(v as u64);
    }
    #[inline]
    pub fn f32(&mut self, v: f32) {
        self.u32(v.to_bits());
    }
    #[inline]
    pub fn f64(&mut self, v: f64) {
        self.u64(v.to_bits());
    }
    #[inline]
    pub fn u128(&mut self, v: u128) {
        self.u64(v as u64);
        self.u64((v >> 64) as u64);
    }
    #[inline]
    pub fn bytes(&mut self, s: &[u8]) {
        self.b.extend_from_slice(s);
    }
    /// Variable-length block: u64 length then bytes.
    pub fn blob(&mut self, s: &[u8]) {
        self.u64(s.len() as u64);
        self.bytes(s);
    }
    /// `Option<u32>`: u8 flag then value.
    pub fn opt_u32(&mut self, v: Option<u32>) {
        self.bool(v.is_some());
        self.u32(v.unwrap_or(0));
    }
    /// `Option<i32>`: u8 flag then value.
    pub fn opt_i32(&mut self, v: Option<i32>) {
        self.bool(v.is_some());
        self.i32(v.unwrap_or(0));
    }
    pub fn opt_str(&mut self, v: Option<&str>) {
        match v {
            Some(s) => {
                self.bool(true);
                self.blob(s.as_bytes());
            }
            None => self.bool(false),
        }
    }
}

// -------------------------------------------------------------------- read

/// Reader symmetric to [`W`].
pub struct R<'a> {
    b: &'a [u8],
    pub o: usize,
}

impl<'a> R<'a> {
    pub fn new(b: &'a [u8]) -> Self {
        R { b, o: 0 }
    }
    pub fn remaining(&self) -> usize {
        self.b.len() - self.o
    }
    fn take(&mut self, n: usize) -> io::Result<&'a [u8]> {
        if self.remaining() < n {
            return Err(inv(format!(
                "truncated snapshot: {} bytes requested at offset {}, {} left",
                n,
                self.o,
                self.remaining()
            )));
        }
        let s = &self.b[self.o..self.o + n];
        self.o += n;
        Ok(s)
    }
    pub fn u8(&mut self) -> io::Result<u8> {
        Ok(self.take(1)?[0])
    }
    pub fn bool(&mut self) -> io::Result<bool> {
        Ok(self.u8()? != 0)
    }
    pub fn u16(&mut self) -> io::Result<u16> {
        Ok(u16::from_le_bytes(self.take(2)?.try_into().unwrap()))
    }
    pub fn u32(&mut self) -> io::Result<u32> {
        Ok(u32::from_le_bytes(self.take(4)?.try_into().unwrap()))
    }
    pub fn i32(&mut self) -> io::Result<i32> {
        Ok(self.u32()? as i32)
    }
    pub fn u64(&mut self) -> io::Result<u64> {
        Ok(u64::from_le_bytes(self.take(8)?.try_into().unwrap()))
    }
    pub fn usize(&mut self) -> io::Result<usize> {
        Ok(self.u64()? as usize)
    }
    pub fn f32(&mut self) -> io::Result<f32> {
        Ok(f32::from_bits(self.u32()?))
    }
    pub fn f64(&mut self) -> io::Result<f64> {
        Ok(f64::from_bits(self.u64()?))
    }
    pub fn u128(&mut self) -> io::Result<u128> {
        let lo = self.u64()? as u128;
        let hi = self.u64()? as u128;
        Ok(lo | (hi << 64))
    }
    pub fn bytes(&mut self, n: usize) -> io::Result<&'a [u8]> {
        self.take(n)
    }
    pub fn blob(&mut self) -> io::Result<&'a [u8]> {
        let n = self.usize()?;
        self.take(n)
    }
    pub fn opt_u32(&mut self) -> io::Result<Option<u32>> {
        let some = self.bool()?;
        let v = self.u32()?;
        Ok(if some { Some(v) } else { None })
    }
    pub fn opt_i32(&mut self) -> io::Result<Option<i32>> {
        let some = self.bool()?;
        let v = self.i32()?;
        Ok(if some { Some(v) } else { None })
    }
    pub fn opt_str(&mut self) -> io::Result<Option<String>> {
        if self.bool()? {
            let s = self.blob()?;
            Ok(Some(String::from_utf8_lossy(s).into_owned()))
        } else {
            Ok(None)
        }
    }
}

// --------------------------------------------------- table keys/values

/// Serialisable key of a table.
pub trait SnapKey: Sized {
    fn w(&self, w: &mut W);
    fn r(r: &mut R) -> io::Result<Self>;
}

/// Serialisable value of a table.
pub trait SnapVal: Sized {
    fn w(&self, w: &mut W);
    fn r(r: &mut R) -> io::Result<Self>;
}

macro_rules! snap_scalar {
    ($($t:ty => $m:ident),* $(,)?) => {$(
        impl SnapKey for $t {
            fn w(&self, w: &mut W) { w.$m(*self); }
            fn r(r: &mut R) -> io::Result<Self> { r.$m() }
        }
        impl SnapVal for $t {
            fn w(&self, w: &mut W) { w.$m(*self); }
            fn r(r: &mut R) -> io::Result<Self> { r.$m() }
        }
    )*};
}

snap_scalar!(u8 => u8, u16 => u16, u32 => u32, u64 => u64, i32 => i32);

impl SnapVal for (u32, u32) {
    fn w(&self, w: &mut W) {
        w.u32(self.0);
        w.u32(self.1);
    }
    fn r(r: &mut R) -> io::Result<Self> {
        Ok((r.u32()?, r.u32()?))
    }
}

impl SnapVal for (u32, u32, u32) {
    fn w(&self, w: &mut W) {
        w.u32(self.0);
        w.u32(self.1);
        w.u32(self.2);
    }
    fn r(r: &mut R) -> io::Result<Self> {
        Ok((r.u32()?, r.u32()?, r.u32()?))
    }
}

impl SnapKey for (u32, u32) {
    fn w(&self, w: &mut W) {
        w.u32(self.0);
        w.u32(self.1);
    }
    fn r(r: &mut R) -> io::Result<Self> {
        Ok((r.u32()?, r.u32()?))
    }
}

impl SnapKey for (u32, u8) {
    fn w(&self, w: &mut W) {
        w.u32(self.0);
        w.u8(self.1);
    }
    fn r(r: &mut R) -> io::Result<Self> {
        Ok((r.u32()?, r.u8()?))
    }
}

impl SnapVal for (u32, u8) {
    fn w(&self, w: &mut W) {
        w.u32(self.0);
        w.u8(self.1);
    }
    fn r(r: &mut R) -> io::Result<Self> {
        Ok((r.u32()?, r.u8()?))
    }
}

pub fn w_map<K: SnapKey, V: SnapVal, S: std::hash::BuildHasher>(w: &mut W, m: &HashMap<K, V, S>) {
    w.usize(m.len());
    for (k, v) in m.iter() {
        k.w(w);
        v.w(w);
    }
}

pub fn r_map<K, V, S>(r: &mut R, m: &mut HashMap<K, V, S>) -> io::Result<()>
where
    K: SnapKey + Eq + std::hash::Hash,
    V: SnapVal,
    S: std::hash::BuildHasher + Default,
{
    let n = r.usize()?;
    m.clear();
    m.reserve(n.min(1 << 20));
    for _ in 0..n {
        let k = K::r(r)?;
        let v = V::r(r)?;
        m.insert(k, v);
    }
    Ok(())
}

pub fn w_btree<K: SnapKey, V: SnapVal>(w: &mut W, m: &BTreeMap<K, V>) {
    w.usize(m.len());
    for (k, v) in m.iter() {
        k.w(w);
        v.w(w);
    }
}

pub fn r_btree<K, V>(r: &mut R, m: &mut BTreeMap<K, V>) -> io::Result<()>
where
    K: SnapKey + Ord,
    V: SnapVal,
{
    let n = r.usize()?;
    m.clear();
    for _ in 0..n {
        let k = K::r(r)?;
        let v = V::r(r)?;
        m.insert(k, v);
    }
    Ok(())
}

pub fn w_set<T: SnapKey, S: std::hash::BuildHasher>(w: &mut W, s: &HashSet<T, S>) {
    w.usize(s.len());
    for k in s.iter() {
        k.w(w);
    }
}

pub fn r_set<T, S>(r: &mut R, s: &mut HashSet<T, S>) -> io::Result<()>
where
    T: SnapKey + Eq + std::hash::Hash,
    S: std::hash::BuildHasher + Default,
{
    let n = r.usize()?;
    s.clear();
    for _ in 0..n {
        s.insert(T::r(r)?);
    }
    Ok(())
}

pub fn w_bset<T: SnapKey>(w: &mut W, s: &BTreeSet<T>) {
    w.usize(s.len());
    for k in s.iter() {
        k.w(w);
    }
}

pub fn r_bset<T>(r: &mut R, s: &mut BTreeSet<T>) -> io::Result<()>
where
    T: SnapKey + Ord,
{
    let n = r.usize()?;
    s.clear();
    for _ in 0..n {
        s.insert(T::r(r)?);
    }
    Ok(())
}

pub fn w_deque_triple(w: &mut W, d: &VecDeque<(i32, u32, u32)>) {
    w.usize(d.len());
    for (a, b, c) in d.iter() {
        w.i32(*a);
        w.u32(*b);
        w.u32(*c);
    }
}

pub fn r_deque_triple(r: &mut R, d: &mut VecDeque<(i32, u32, u32)>) -> io::Result<()> {
    let n = r.usize()?;
    d.clear();
    for _ in 0..n {
        let a = r.i32()?;
        let b = r.u32()?;
        let c = r.u32()?;
        d.push_back((a, b, c));
    }
    Ok(())
}

// ------------------------------------------------------------------- blocks

pub fn put_block(out: &mut Vec<u8>, tag: &[u8; 4], payload: &[u8]) {
    out.extend_from_slice(tag);
    out.extend_from_slice(&(payload.len() as u64).to_le_bytes());
    out.extend_from_slice(payload);
}

/// Reads a block and checks its label; returns its body.
pub fn expect_block<'a>(r: &mut R<'a>, tag: &[u8; 4]) -> io::Result<&'a [u8]> {
    let t = r.bytes(4)?;
    if t != tag {
        return Err(inv(format!(
            "unexpected block: expected {:?}, found {:?} (offset {})",
            String::from_utf8_lossy(tag),
            String::from_utf8_lossy(t),
            r.o - 4
        )));
    }
    let n = r.usize()?;
    r.bytes(n)
}

/// Checks that a body is exactly `n` bytes long.
pub fn expect_len(tag: &[u8; 4], body: &[u8], n: usize) -> io::Result<()> {
    if body.len() != n {
        return Err(inv(format!(
            "block {:?}: size {} bytes, expected {}",
            String::from_utf8_lossy(tag),
            body.len(),
            n
        )));
    }
    Ok(())
}

fn opt_pair(w: &mut W, v: &Option<(u32, u32)>) {
    match v {
        Some((a, b)) => {
            w.bool(true);
            w.u32(*a);
            w.u32(*b);
        }
        None => w.bool(false),
    }
}

fn read_opt_pair(r: &mut R) -> io::Result<Option<(u32, u32)>> {
    if r.bool()? {
        Ok(Some((r.u32()?, r.u32()?)))
    } else {
        Ok(None)
    }
}

/// Writes a built state beside, then renames: a full disk or a cut does not leave a truncated state in place of the
/// previous one (the automatic save always rewrites the same two files).
pub(crate) fn write_snapshot(path: &str, bytes: &[u8]) -> io::Result<()> {
    let target_value = std::path::Path::new(path);
    let tmp = crate::memcard::tmp_name(target_value);
    let done = std::fs::write(&tmp, bytes).and_then(|_| crate::memcard::replace_value(&tmp, target_value));
    if done.is_err() {
        let _ = std::fs::remove_file(&tmp);
    }
    done
}

// --------------------------------------------------------------------- Ctx

impl Ctx {
    /// Writes the complete state of the runtime to `path`.
    ///
    /// The VIF1/VU1 (and GS) state belongs to the GS thread when `FFX_MTVU` /
    /// `FFX_MTGS` is active: `gs_sync()` drains the queue before reading.
    pub fn snapshot_save(&self, path: &str) -> io::Result<()> {
        let out = self.snapshot_bytes()?;
        write_snapshot(path, &out)?;
        eprintln!("{}", self.snapshot_line(path, out.len()));
        Ok(())
    }

    /// The picture of the state, to be written with [`write_snapshot`].
    pub(crate) fn snapshot_bytes(&self) -> io::Result<Vec<u8>> {
        self.snapshot_build(None)
    }

    /// Log line of a written state, taken at the time of the picture.
    pub(crate) fn snapshot_line(&self, path: &str, len: usize) -> String {
        format!("SNAPSHOT-SAVE vbl={} pc=0x{:08x} {} bytes -> {}", self.vblank_frames, self.pc, len, path)
    }

    /// F5 in GS-LIGHT: the GS state (full VRAM, registers, CLUT, transfer in
    /// progress) comes from the render front (`frontend::StateGsFront`), the rest of the
    /// runtime is saved as usual. Same file format: the
    /// resume (`snapshot_load`) is unchanged and independent of the GPU.
    pub fn snapshot_save_front(&self, path: &str, state_value: &crate::frontend::StateGsFront) -> io::Result<()> {
        if state_value.vm.len() != VRAM_SIZE || state_value.regs.len() != 256 || state_value.clut.len() != 512 {
            return Err(io::Error::new(io::ErrorKind::InvalidData, "exported GS state incomplete"));
        }
        let out = self.snapshot_build(Some(state_value))?;
        write_snapshot(path, &out)?;
        eprintln!("{}", self.snapshot_line(path, out.len()));
        Ok(())
    }

    fn snapshot_build(&self, front: Option<&crate::frontend::StateGsFront>) -> io::Result<Vec<u8>> {
        if self.iop_task.in_course() {
            return Err(io::Error::other("IOP slice in progress: call lle_join_up before saving"));
        }
        // Native engine: no image depends on the VRAM, the state is complete without it.
        if !crate::active_engine() && (crate::gs::active_light_weight() || crate::gs::light_weight_capture_active()) && front.is_none() {
            // Choice: REFUSE cleanly rather than save an incomplete state.
            // In light mode the CPU mirror of VRAM/CLUT/framebuffer is no longer
            // fed (GPU rendering has its own VRAM): `Gs::snap_write`
            // would write an empty VRAM and a resume would show a wrong picture.
            // perf3: same in light+capture mode: the selective TRX only keeps the
            // capture's transfers in the CPU VRAM; F5 must go through the
            // front's export (frontend.rs `f5_start_vbl`), as in light mode.
            // The GPU VRAM is not read back here (no GPU->CPU read path in
            // ps2-gs-front); resuming stays possible, though,
            // because `snapshot_load` fills the mirror before the first packet.
            return Err(io::Error::new(
                io::ErrorKind::Unsupported,
                "FFX_GS_LIGHT=1: state saving refused (CPU VRAM/CLUT/framebuffer not kept up to date; the GPU renderer has its own VRAM)",
            ));
        }
        self.gs_sync();
        if self.sched_mode == 3 {
            return Err(io::Error::new(
                io::ErrorKind::Unsupported,
                "FFX_SCHED_FIX=3: snapshot refused (host thread stacks cannot be saved)",
            ));
        }
        // Sized from the previous state: no copy to grow the buffer.
        static LAST_LEN: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
        let guess = match LAST_LEN.load(std::sync::atomic::Ordering::Relaxed) {
            0 => RAM_SIZE + VRAM_SIZE + (20 << 20),
            n => n + (1 << 20),
        };
        let mut out: Vec<u8> = Vec::with_capacity(guess);
        out.resize(HEADER_LEN, 0);
        let mut blocks = 0u32;

        // ---- CORE
        let mut w = W::new();
        for g in self.gpr.iter() {
            w.u128(*g);
        }
        w.u128(self.hi);
        w.u128(self.lo);
        w.u128(self.hi1);
        w.u128(self.lo1);
        for f in self.fpr.iter() {
            w.u32(*f);
        }
        w.u32(self.fcr31);
        w.u32(self.pc);
        w.opt_u32(self.entry_pc.get());
        w.opt_u32(self.jump.get());
        for c in self.cop0.iter() {
            w.u32(*c);
        }
        w.u32(self.sa);
        w.u64(self.calls);
        w.u64(self.syscalls);
        w_map(&mut w, &self.syscall_counts);
        w.u64(self.unimplemented);
        w.u32(self.last_unimplemented);
        w.u32(self.last_syscall);
        w.u32(self.heap_base);
        w.u32(self.heap_end);
        w.i32(self.next_sema);
        w.bool(self.sema_lowest);
        w_bset(&mut w, &self.sema_ids_in_use);
        w_map(&mut w, &self.semas);
        w.u64(self.steps_left);
        // threads
        w_map(&mut w, &self.threads);
        w_deque_triple(&mut w, &self.pending_threads);
        w.opt_u32(self.slice_entry_sp);
        w.bool(self.slice_expired);
        w.u64(self.slice_extra);
        w.u64(self.slice_grace_cap);
        w.bool(self.slice_yielded);
        w.u64(self.slice_left_at_yield);
        w.u64(self.sema_block_timeouts);
        // DMA / interruptions
        for h in self.dmac_handlers.iter() {
            opt_pair(&mut w, h);
        }
        w.u32(self.dmac_enabled_mask);
        w.u32(self.sif_dma_pending_events);
        w.u32(self.irq_depth);
        for h in self.intc_handlers.iter() {
            opt_pair(&mut w, h);
        }
        // DECI2 / SIF
        w.i32(self.deci2_next);
        w_map(&mut w, &self.deci2_socks);
        w_set(&mut w, &self.deci2_pending);
        w.u32(self.sif_dma_gen);
        w.u32(self.sif_last_send);
        w_map(&mut w, &self.sif_regs);
        w.u64(self.sif_log_left);
        // remaining logs
        w.u64(self.full_log_left);
        w.u64(self.write_watch_left);
        w.opt_u32(self.watch_addr);
        // CD
        w.bool(self.cd_read_done);
        w.bool(self.cd_vbl_deliver);
        // VIF / MFIFO
        w.bool(self.vif1_fifo_on);
        w.u64(self.vif1_fifo_words);
        w.bool(self.mfifo_on);
        w.bool(self.mfifo_vif1_active);
        w.u32(self.mfifo_tadr);
        w_map(&mut w, &self.vu.vu1_entries);
        // ordonnancement / semaphores
        w.u8(self.sched_mode);
        w_map(&mut w, &self.sema_waiters);
        w.opt_i32(self.sema_watch);
        w.u32(self.sema_watch_left);
        w_map(&mut w, &self.sema_wait_counts);
        w_map(&mut w, &self.sema_signal_counts);
        w.bool(self.rpc_log);
        w_map(&mut w, &self.rpc_counts);
        // VBlank and counters
        w.u64(self.vblank_period);
        w.u64(self.vblank_blocks);
        w.u64(self.vblank_frames);
        w_map(&mut w, &self.gs_priv);
        // memory
        w.bool(self.spr_sep);
        w.bool(self.spr_dma);
        // probes
        w.usize(self.pc_watch.len());
        for p in self.pc_watch.iter() {
            w.u32(*p);
        }
        w.opt_u32(self.hist_snap_pc);
        w.opt_u32(self.trace_from_pc);
        put_block(&mut out, b"CORE", &w.b);
        blocks += 1;

        // ---- RAM
        put_block(&mut out, b"RAM ", &self.ram);
        blocks += 1;

        // ---- IO
        let mut w = W::new();
        w.usize(self.io.len());
        let mut keys: Vec<u32> = self.io.keys_value();
        keys.sort_unstable();
        for k in keys {
            w.u32(k);
            w.u32(self.io[&k]);
        }
        put_block(&mut out, b"IO  ", &w.b);
        blocks += 1;

        // ---- VU0
        let mut w = W::new();
        for v in self.vf.iter() {
            for x in v.iter() {
                w.f32(*x);
            }
        }
        for x in self.vi.iter() {
            w.u16(*x);
        }
        for x in self.acc.iter() {
            w.f32(*x);
        }
        w.f32(self.q);
        w.f32(self.vu_i);
        w.u32(self.vu_status);
        w.u32(self.vu_mac);
        w.u32(self.vu_clip);
        w.u32(self.vu_r);
        put_block(&mut out, b"VU0 ", &w.b);
        blocks += 1;

        // ---- VU1 (persistent state)
        let mut w = W::new();
        self.vu.vu1_state.snap_write(&mut w);
        put_block(&mut out, b"VU1S", &w.b);
        blocks += 1;

        // ---- VIF1
        let mut w = W::new();
        self.vu.vif1.snap_write(&mut w);
        put_block(&mut out, b"VIF1", &w.b);
        blocks += 1;

        // ---- GS
        let mut w = W::new();
        self.gs_sync();
        self.gs.snap_write_front(&mut w, front);
        put_block(&mut out, b"GS  ", &w.b);
        blocks += 1;

        // ---- GLOB
        use std::sync::atomic::Ordering::Relaxed;
        let mut w = W::new();
        w.u64(crate::XGKICKS.load(Relaxed));
        w.u64(crate::UNPACK_NZ.load(Relaxed));
        w.u64(crate::KICK_OK.load(Relaxed));
        w.u64(crate::KICK_BAD.load(Relaxed));
        w.u32(crate::UNPACK_LOW.load(Relaxed));
        w.u32(crate::UNPACK_MIN.load(Relaxed));
        w.u64(crate::Q_OLD.load(Relaxed));
        w.u64(crate::ITOF_N.load(Relaxed));
        put_block(&mut out, b"GLOB", &w.b);
        blocks += 1;

        // ---- SPU2 (sound addition): present only if the LLE IOP exists
        if let Some(lle) = self.iop_lle.as_ref() {
            let mut w = W::new();
            lle.emu.spu2.snap_write(&mut w);
            put_block(&mut out, b"SPU2", &w.b);
            blocks += 1;
            // ---- IOPE: rest of the emulated IOP (RAM, threads, RPC, modules...)
            // + end of SIF RPCs, deferred on the EE side.
            let mut w = W::new();
            lle.snap_write(&mut w);
            let wend = |w: &mut W, e: &(u32, [u32; 16])| {
                w.u32(e.0);
                for v in e.1.iter() {
                    w.u32(*v);
                }
            };
            w.bool(self.sif_end_deferred.is_some());
            if let Some(e) = self.sif_end_deferred.as_ref() {
                wend(&mut w, e);
            }
            w.usize(self.sif_end_ready.len());
            for e in self.sif_end_ready.iter() {
                wend(&mut w, e);
            }
            put_block(&mut out, b"IOPE", &w.b);
            blocks += 1;
            // ---- SONN: native sound player, if it is playing.
            if let Some(p) = lle.native.as_ref() {
                put_block(&mut out, b"SONN", &p.save());
                blocks += 1;
            }
        }

        // ---- PADM: HLE state of padman
        let mut w = W::new();
        crate::padman::snap_write(&mut w);
        put_block(&mut out, b"PADM", &w.b);
        blocks += 1;

        // ---- ALRM: armed EE alarms (SetAlarm). A thread put to sleep by one of them no longer woke up after
        // a resume. Written only if there are some: the other files stay readable by the old versions.
        let alarms = crate::ALARMS.lock().unwrap_or_else(|e| e.into_inner()).clone();
        if !alarms.is_empty() {
            let mut w = W::new();
            w.u32(crate::NEXT_ALARM_ID.load(Relaxed));
            w.usize(alarms.len());
            for a in alarms.iter() {
                w.i32(a.id);
                w.u64(a.due_vbl);
                w.u32(a.ticks);
                w.u32(a.handler);
                w.u32(a.arg);
                w.u32(a.gp);
            }
            put_block(&mut out, b"ALRM", &w.b);
            blocks += 1;
        }

        put_block(&mut out, b"END ", &[]);
        blocks += 1;

        // ---- header
        out[0..8].copy_from_slice(&MAGIC);
        out[8..12].copy_from_slice(&VERSION.to_le_bytes());
        out[12..16].copy_from_slice(&ENDIAN_MARK.to_le_bytes());
        let total = out.len() as u64;
        out[16..24].copy_from_slice(&total.to_le_bytes());
        out[24..28].copy_from_slice(&(RAM_SIZE as u32).to_le_bytes());
        out[28..32].copy_from_slice(&(SPR_SIZE as u32).to_le_bytes());
        out[32..36].copy_from_slice(&(VRAM_SIZE as u32).to_le_bytes());
        out[36..40].copy_from_slice(&blocks.to_le_bytes());
        // reserve: already zero

        LAST_LEN.store(out.len(), Relaxed);
        Ok(out)
    }

    /// Reads back a state written by [`Ctx::snapshot_save`].
    ///
    /// The header checks (magic, version, sizes) are done before
    /// any change. An error further on (inconsistent block, truncated
    /// file) leaves the context partly written: the caller must
    /// stop execution, as `ffx-run` does.
    pub fn snapshot_load(&mut self, path: &str) -> io::Result<()> {
        self.lle_join_up();
        // VIF1/VU1/GS state: owned by the GS thread (FFX_MTVU); the queue is
        // drained before overwriting the state, and nothing is sent from here.
        self.gs_sync();
        if self.sched_mode == 3 {
            return Err(io::Error::new(
                io::ErrorKind::Unsupported,
                "FFX_SCHED_FIX=3: snapshot refused (host thread stacks cannot be saved)",
            ));
        }
        let data = std::fs::read(path)?;
        if data.len() < HEADER_LEN {
            return Err(inv(format!("snapshot too short ({} bytes)", data.len())));
        }
        let hdr = &data[..HEADER_LEN];
        if hdr[0..8] != MAGIC {
            return Err(inv(format!(
                "invalid magic {:?} (expected \"FFXSNAP\")",
                String::from_utf8_lossy(&hdr[0..8])
            )));
        }
        let rd32 = |o: usize| u32::from_le_bytes(hdr[o..o + 4].try_into().unwrap());
        let rd64 = |o: usize| u64::from_le_bytes(hdr[o..o + 8].try_into().unwrap());
        let ver = rd32(8);
        if ver != VERSION {
            return Err(inv(format!(
                "version {} not supported (this runtime reads version {})",
                ver, VERSION
            )));
        }
        if rd32(12) != ENDIAN_MARK {
            return Err(inv("invalid byte marker (file from another machine?)".into()));
        }
        let total = rd64(16) as usize;
        if total != data.len() {
            return Err(inv(format!(
                "total size {} in header, file of {} bytes",
                total,
                data.len()
            )));
        }
        if rd32(24) as usize != RAM_SIZE {
            return Err(inv(format!(
                "unexpected RDRAM size {} (runtime: {})",
                rd32(24),
                RAM_SIZE
            )));
        }
        if rd32(28) as usize != SPR_SIZE {
            return Err(inv(format!(
                "unexpected scratchpad size {} (runtime: {})",
                rd32(28),
                SPR_SIZE
            )));
        }
        if rd32(32) as usize != VRAM_SIZE {
            return Err(inv(format!(
                "unexpected VRAM size {} (runtime: {})",
                rd32(32),
                VRAM_SIZE
            )));
        }
        let nblocks = rd32(36) as usize;

        // Read into a temporary context: `self` is only replaced at the end.
        let mut r = R::new(&data[HEADER_LEN..]);

        // ---- CORE
        {
            let body = expect_block(&mut r, b"CORE")?;
            let mut c = R::new(body);
            for i in 0..32 {
                self.gpr[i] = c.u128()?;
            }
            self.hi = c.u128()?;
            self.lo = c.u128()?;
            self.hi1 = c.u128()?;
            self.lo1 = c.u128()?;
            for i in 0..32 {
                self.fpr[i] = c.u32()?;
            }
            self.fcr31 = c.u32()?;
            self.pc = c.u32()?;
            self.entry_pc = c.opt_u32()?.into();
            self.jump = c.opt_u32()?.into();
            for i in 0..32 {
                self.cop0[i] = c.u32()?;
            }
            self.sa = c.u32()?;
            self.calls = c.u64()?;
            self.syscalls = c.u64()?;
            r_map(&mut c, &mut self.syscall_counts)?;
            self.unimplemented = c.u64()?;
            self.last_unimplemented = c.u32()?;
            self.last_syscall = c.u32()?;
            self.heap_base = c.u32()?;
            self.heap_end = c.u32()?;
            self.next_sema = c.i32()?;
            self.sema_lowest = c.bool()?;
            r_bset(&mut c, &mut self.sema_ids_in_use)?;
            r_map(&mut c, &mut self.semas)?;
            // Execution budget: read to respect the format, but ignored.
            // The budget given on the command line is kept (already in `self`).
            let _steps_left_saved = c.u64()?;
            r_map(&mut c, &mut self.threads)?;
            r_deque_triple(&mut c, &mut self.pending_threads)?;
            self.slice_entry_sp = c.opt_u32()?;
            self.slice_expired = c.bool()?;
            self.slice_extra = c.u64()?;
            self.slice_grace_cap = c.u64()?;
            self.slice_yielded = c.bool()?;
            self.slice_left_at_yield = c.u64()?;
            self.sema_block_timeouts = c.u64()?;
            for i in 0..self.dmac_handlers.len() {
                self.dmac_handlers[i] = read_opt_pair(&mut c)?;
            }
            self.dmac_enabled_mask = c.u32()?;
            self.sif_dma_pending_events = c.u32()?;
            self.irq_depth = c.u32()?;
            for i in 0..self.intc_handlers.len() {
                self.intc_handlers[i] = read_opt_pair(&mut c)?;
            }
            self.deci2_next = c.i32()?;
            r_map(&mut c, &mut self.deci2_socks)?;
            r_set(&mut c, &mut self.deci2_pending)?;
            self.sif_dma_gen = c.u32()?;
            self.sif_last_send = c.u32()?;
            r_map(&mut c, &mut self.sif_regs)?;
            self.sif_log_left = c.u64()?;
            self.full_log_left = c.u64()?;
            self.write_watch_left = c.u64()?;
            // FFX_WATCH (env, read at construction) takes priority over the save:
            // the save must not erase the requested observation.
            let watch_saved = c.opt_u32()?;
            if self.watch_addr.is_none() {
                self.watch_addr = watch_saved;
            }
            self.cd_read_done = c.bool()?;
            self.maj_tick_fast();
            self.cd_vbl_deliver = c.bool()?;
            self.vif1_fifo_on = c.bool()?;
            self.vif1_fifo_words = c.u64()?;
            self.mfifo_on = c.bool()?;
            self.mfifo_vif1_active = c.bool()?;
            self.mfifo_tadr = c.u32()?;
            r_map(&mut c, &mut self.vu.vu1_entries)?;
            self.sched_mode = c.u8()?;
            r_map(&mut c, &mut self.sema_waiters)?;
            self.sema_watch = c.opt_i32()?;
            self.sema_watch_left = c.u32()?;
            r_map(&mut c, &mut self.sema_wait_counts)?;
            r_map(&mut c, &mut self.sema_signal_counts)?;
            self.rpc_log = c.bool()?;
            r_map(&mut c, &mut self.rpc_counts)?;
            self.vblank_period = c.u64()?;
            self.maj_tick_fast();
            self.vblank_blocks = c.u64()?;
            self.vblank_frames = c.u64()?;
            r_map(&mut c, &mut self.gs_priv)?;
            self.spr_sep = c.bool()?;
            self.spr_dma = c.bool()?;
            // New DMAC (dmac.rs): transient state not saved (pauses,
            // shadow VIF, MFIFO ring wait). The hardware registers
            // (CHCR/MADR/QWC/TADR) come from the loaded `io` map.
            self.dma = crate::dmac::State::default();
            let n = c.usize()?;
            self.pc_watch.clear();
            for _ in 0..n {
                self.pc_watch.push(c.u32()?);
            }
            self.hist_snap_pc = c.opt_u32()?;
            self.trace_from_pc = c.opt_u32()?;
            if c.remaining() != 0 {
                return Err(inv(format!("CORE block: {} extra bytes", c.remaining())));
            }
        }

        // ---- RAM
        {
            let body = expect_block(&mut r, b"RAM ")?;
            expect_len(b"RAM ", body, RAM_SIZE + SPR_SIZE)?;
            self.ram.copy_from_slice(body);
        }

        // ---- IO
        {
            let body = expect_block(&mut r, b"IO  ")?;
            let mut c = R::new(body);
            let n = c.usize()?;
            self.io.clear();
            for _ in 0..n {
                let k = c.u32()?;
                let v = c.u32()?;
                self.io.insert(k, v);
            }
            if c.remaining() != 0 {
                return Err(inv(format!("IO block: {} extra bytes", c.remaining())));
            }
        }

        // ---- VU0
        {
            let body = expect_block(&mut r, b"VU0 ")?;
            let mut c = R::new(body);
            for v in self.vf.iter_mut() {
                for x in v.iter_mut() {
                    *x = c.f32()?;
                }
            }
            for x in self.vi.iter_mut() {
                *x = c.u16()?;
            }
            for x in self.acc.iter_mut() {
                *x = c.f32()?;
            }
            self.q = c.f32()?;
            self.vu_i = c.f32()?;
            self.vu_status = c.u32()?;
            self.vu_mac = c.u32()?;
            self.vu_clip = c.u32()?;
            self.vu_r = c.u32()?;
            if c.remaining() != 0 {
                return Err(inv(format!("VU0 block: {} extra bytes", c.remaining())));
            }
        }

        // ---- VU1
        {
            let body = expect_block(&mut r, b"VU1S")?;
            let mut c = R::new(body);
            self.vu.vu1_state.snap_read(&mut c)?;
            if c.remaining() != 0 {
                return Err(inv(format!("VU1S block: {} extra bytes", c.remaining())));
            }
        }

        // ---- VIF1
        {
            let body = expect_block(&mut r, b"VIF1")?;
            let mut c = R::new(body);
            self.vu.vif1.snap_read(&mut c)?;
            if c.remaining() != 0 {
                return Err(inv(format!("VIF1 block: {} extra bytes", c.remaining())));
            }
        }

        // ---- GS
        {
            let body = expect_block(&mut r, b"GS  ")?;
            let mut c = R::new(body);
            self.gs_sync();
            self.gs.snap_read(&mut c)?;
            if c.remaining() != 0 {
                return Err(inv(format!("GS block: {} extra bytes", c.remaining())));
            }
        }

        // ---- GLOB
        {
            use std::sync::atomic::Ordering::Relaxed;
            let body = expect_block(&mut r, b"GLOB")?;
            let mut c = R::new(body);
            crate::XGKICKS.store(c.u64()?, Relaxed);
            crate::UNPACK_NZ.store(c.u64()?, Relaxed);
            crate::KICK_OK.store(c.u64()?, Relaxed);
            crate::KICK_BAD.store(c.u64()?, Relaxed);
            crate::UNPACK_LOW.store(c.u32()?, Relaxed);
            crate::UNPACK_MIN.store(c.u32()?, Relaxed);
            crate::Q_OLD.store(c.u64()?, Relaxed);
            crate::ITOF_N.store(c.u64()?, Relaxed);
            if c.remaining() != 0 {
                return Err(inv(format!("GLOB block: {} extra bytes", c.remaining())));
            }
        }

        // ---- SPU2 (optional: absent from old snapshots)
        let mut tag = r.bytes(4)?;
        if tag == b"SPU2" {
            let n = r.usize()?;
            let body = r.bytes(n)?;
            let mut c = R::new(body);
            let lle = self.iop_lle.get_or_insert_with(|| Box::new(crate::iop::lle::IopLle::new()));
            lle.emu.spu2.snap_read(&mut c)?;
            if c.remaining() != 0 {
                return Err(inv(format!("SPU2 block: {} extra bytes", c.remaining())));
            }
            eprintln!("SNAPSHOT-LOAD: SPU2 restored ({} bytes)", n);
            tag = r.bytes(4)?;
        }
        // ---- IOPE (optional: absent from old snapshots)
        if tag == b"IOPE" {
            let n = r.usize()?;
            let body = r.bytes(n)?;
            let mut c = R::new(body);
            let lle = self.iop_lle.get_or_insert_with(|| Box::new(crate::iop::lle::IopLle::new()));
            lle.snap_read(&mut c)?;
            let render = |c: &mut R| -> io::Result<(u32, [u32; 16])> {
                let a = c.u32()?;
                let mut v = [0u32; 16];
                for x in v.iter_mut() {
                    *x = c.u32()?;
                }
                Ok((a, v))
            };
            self.sif_end_deferred = if c.bool()? { Some(render(&mut c)?) } else { None };
            let k = c.usize()?;
            self.sif_end_ready.clear();
            for _ in 0..k {
                let e = render(&mut c)?;
                self.sif_end_ready.push(e);
            }
            if c.remaining() != 0 {
                return Err(inv(format!("IOPE block: {} extra bytes", c.remaining())));
            }
            let lle = self.iop_lle.as_ref().unwrap();
            eprintln!(
                "SNAPSHOT-LOAD: IOP restored ({} bytes) modules={} threads={} RPC servers={} cycles={} iopsound={}",
                n,
                lle.emu.loaded_module_count(),
                lle.emu.thread_count(),
                lle.emu.rpc_server_count(),
                lle.emu.cycles(),
                lle.sound_loaded
            );
            tag = r.bytes(4)?;
        }
        // ---- SONN (optionnel)
        if tag == b"SONN" {
            let n = r.usize()?;
            let body = r.bytes(n)?.to_vec();
            if let Some(lle) = self.iop_lle.as_mut() {
                lle.native_state = Some(body);
            }
            tag = r.bytes(4)?;
        }
        // ---- SONP (optional): sound memories of a converted PCSX2 state
        if tag == b"SONP" {
            let n = r.usize()?;
            let body = r.bytes(n)?.to_vec();
            self.lle_state_pcsx2(body);
            tag = r.bytes(4)?;
        }
        // ---- PADM (optionnel)
        if tag == b"PADM" {
            let n = r.usize()?;
            let body = r.bytes(n)?;
            let mut c = R::new(body);
            crate::padman::snap_read(&mut c)?;
            eprintln!("SNAPSHOT-LOAD: padman restored ({})", crate::padman::description());
            tag = r.bytes(4)?;
        }
        // ---- ALRM (optionnel)
        let mut alarms = Vec::new();
        if tag == b"ALRM" {
            let body = {
                let n = r.usize()?;
                r.bytes(n)?
            };
            let mut c = R::new(body);
            crate::NEXT_ALARM_ID.store(c.u32()?, std::sync::atomic::Ordering::Relaxed);
            for _ in 0..c.usize()? {
                alarms.push(crate::Alarm {
                    id: c.i32()?,
                    due_vbl: c.u64()?,
                    ticks: c.u32()?,
                    handler: c.u32()?,
                    arg: c.u32()?,
                    gp: c.u32()?,
                });
            }
            if c.remaining() != 0 {
                return Err(inv(format!("ALRM block: {} extra bytes", c.remaining())));
            }
            tag = r.bytes(4)?;
        }
        *crate::ALARMS.lock().unwrap_or_else(|e| e.into_inner()) = alarms;
        if tag != b"END " {
            return Err(inv(format!("unexpected block {:?} before END", String::from_utf8_lossy(tag))));
        }
        let n_end = r.usize()?;
        r.bytes(n_end)?;
        if r.remaining() != 0 {
            return Err(inv(format!(
                "{} bytes after the END block (concatenated file?)",
                r.remaining()
            )));
        }
        // p2s/snapshot resume: without a periodic VBlank, an EE loop waiting
        // for a deferred IOP RPC (0x1001 fno 0) or for a VBlank while actively polling
        // deadlocks (lle_vblank and the idle VBlanks do not run).
        // We do NOT impose a fixed period (20000 blocks cut one game frame,
        // ~390000 blocks, into ~20 VBlanks: half the VBlanks with no drawing, black
        // frames): a safety net forces a VBlank only after FFX_VBLANK_GUARD blocks
        // (default 450 000, beyond a heavy frame of ~390 000) with no VBlank at all. FFX_VBLANK_BLOCKS=N keeps the old
        // behaviour (fixed period).
        // Diagnostic: the converted states (st01..st07) carry a fixed VBlank period
        // that forces the slow path of tick at each block; FFX_SNAP_VBLANK_ZERO=1 resets
        // it to 0 (safety net, as for snap_adv5970).
        if self.vblank_period != 0 && std::env::var("FFX_SNAP_VBLANK_ZERO").as_deref() == Ok("1") {
            eprintln!("SNAPSHOT-LOAD: vblank_period {} -> 0 (FFX_SNAP_VBLANK_ZERO)", self.vblank_period);
            self.vblank_period = 0;
        }
        if self.vblank_period == 0 {
            if let Some(n) = std::env::var("FFX_VBLANK_BLOCKS").ok().and_then(|v| v.parse().ok()) {
                self.vblank_period = n;
                eprintln!("SNAPSHOT-LOAD: vblank_period=0 -> {} (FFX_VBLANK_BLOCKS)", n);
            } else {
                self.vbl_guard = std::env::var("FFX_VBLANK_GUARD")
                    .ok()
                    .and_then(|v| v.parse().ok())
                    .unwrap_or(450_000);
                self.vbl_guard_blocks = 0;
                eprintln!("SNAPSHOT-LOAD: vblank_period=0 -> VBlank safety net after {} blocks without VBlank", self.vbl_guard);
            }
            self.maj_tick_fast();
        }
        eprintln!(
            "SNAPSHOT-LOAD vbl={} pc=0x{:08x} blocks={} {} bytes <- {}",
            self.vblank_frames, self.pc, nblocks, data.len(), path
        );
        Ok(())
    }
}

/// Configuration of `FFX_SNAPSHOT_EVERY=<n>,<prefix>` (read only once).
pub fn every_cfg() -> Option<(u64, String)> {
    static CFG: std::sync::OnceLock<Option<(u64, String)>> = std::sync::OnceLock::new();
    CFG.get_or_init(|| {
        let v = std::env::var("FFX_SNAPSHOT_EVERY").ok()?;
        let (n, p) = v.split_once(',')?;
        let n: u64 = n.trim().parse().ok()?;
        let p = p.trim().to_string();
        if p.is_empty() {
            return None;
        }
        Some((n, p))
    })
    .clone()
}

/// Configuration of `FFX_SNAPSHOT_SAVE=<vbl>,<file>` (read only once).
pub fn save_cfg() -> Option<(u64, String)> {
    static CFG: std::sync::OnceLock<Option<(u64, String)>> = std::sync::OnceLock::new();
    CFG.get_or_init(|| {
        let v = std::env::var("FFX_SNAPSHOT_SAVE").ok()?;
        let (n, p) = v.split_once(',')?;
        let n: u64 = n.trim().parse().ok()?;
        let p = p.trim().to_string();
        if p.is_empty() {
            eprintln!("SNAPSHOT-SAVE: empty path in FFX_SNAPSHOT_SAVE");
            return None;
        }
        Some((n, p))
    })
    .clone()
}

// --------------------------------------------------------------- VU1 state
//
// `Ctx::vu1_state` is now a `vu1p::model::Vu1State` (full port).
// The "VU1S" block format stays that of the old `vu1::State` (same order and
// same sizes) so that existing snapshots remain readable:
//   vf (32x4 f32), vi (16 x u16), acc (4 f32), q, i, p, r, clip,
//   mac (u16), status, top (u16), itop (u16), pc (u32), cycles (u64),
//   q_hang (bool,f32,u64), p_hang (bool,f32,u64).
// The fields specific to the scheduler (latency queues) and the D/T bits
// are not serialised, as before.

impl crate::vu1p::model::Vu1State {
    pub fn snap_write(&self, w: &mut W) {
        for v in self.vf.iter() {
            for x in v.iter() {
                w.f32(*x);
            }
        }
        for x in self.vi.iter() {
            w.u16(*x as i16 as u16);
        }
        for x in self.acc.iter() {
            w.f32(*x);
        }
        w.f32(self.q);
        w.f32(self.i);
        w.f32(self.p);
        w.u32(self.r);
        w.u32(self.clip);
        w.u16(self.mac as u16);
        w.u32(self.status);
        w.u16(self.top as u16);
        w.u16(self.itop as u16);
        w.u32(self.pc);
        w.u64(self.cycles);
        w.bool(false);
        w.f32(0.0);
        w.u64(0);
        w.bool(false);
        w.f32(0.0);
        w.u64(0);
    }

    pub fn snap_read(&mut self, r: &mut R) -> io::Result<()> {
        for v in self.vf.iter_mut() {
            for x in v.iter_mut() {
                *x = r.f32()?;
            }
        }
        for x in self.vi.iter_mut() {
            *x = r.u16()? as i16 as i32;
        }
        for x in self.acc.iter_mut() {
            *x = r.f32()?;
        }
        self.q = r.f32()?;
        self.i = r.f32()?;
        self.p = r.f32()?;
        self.r = r.u32()?;
        self.clip = r.u32()?;
        self.mac = r.u16()? as u32;
        self.status = r.u32()?;
        self.top = r.u16()? as u32;
        self.itop = r.u16()? as u32;
        self.pc = r.u32()?;
        self.cycles = r.u64()?;
        let _has = r.bool()?;
        let _v = r.f32()?;
        let _c = r.u64()?;
        let _has = r.bool()?;
        let _v = r.f32()?;
        let _c = r.u64()?;
        Ok(())
    }
}
