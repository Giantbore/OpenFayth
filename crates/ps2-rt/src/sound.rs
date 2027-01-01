//! IOP-side sound driver, phase 0: minimal model of the « IopSoundDriver » server.
//!
//! The game talks to the FFX sound driver through TWO RPC clients whose structures
//! live in its RAM (addresses taken from the state saves):
//!
//! * `0x0069C000`: send buffer of the command client (`0x69BF20`), 0x400 bytes;
//! * `0x0069C400`: receive buffer of the same client (0x40 useful bytes);
//! * `0x0069C800`: send buffer of the acknowledgement queue (`0x69BF48`);
//! * `0x0069C840`: receive buffer of the acknowledgement queue;
//! * `0x0069C940`..`0x0069CD40`: RING of command batches (see below);
//! * `0x00327028` / `0x0032702C`: READ / WRITE cursors of the ring;
//! * `0x00327010` / `0x00327014`: number of the batch sent / acknowledged.
//!
//! Ring protocol (EE decompilation, ghidra_out/t12_son2.c,
//! FUN_00251360): each batch starts with a code word and its size depends on the
//! code:
//!   0x0E            -> batch of 0x40 bytes: code then 32 bytes of data at +0x20;
//!   0x34            -> batch of 0x80 bytes: code, a1, a2 then 0x74 bytes of data
//!                      (bulk transfer: « INIT WAVE » / « MUSIC INFO »);
//!   any other code  -> batch of 0x20 bytes: code, a0, a1, a2, t0..t3.
//!
//! `FUN_00251548` sends the ring (rpc 0 of client 0x69BF20) then resets the
//! write cursor to the read cursor: on the IOP side, consuming the ring
//! therefore means processing all the batches in `[0x327028, 0x32702C)` and
//! delivering equal cursors.
//!
//! PHASE 0: no sound is produced. We keep the state of the voices and streams
//! (started / estimated duration) so that the STATUS RPCs — which the script
//! engine polls (fno 8 and 0x0E, see FUN_002524B8 / FUN_00252AE8) — return a
//! CONSISTENT value: "something is playing" for the estimated duration, then
//! "finished". Without this, the runtime's generic fallback answered
//! `{2, 1}`, which the game can read as "a voice is still playing".
//!
//! Environment variables:
//!   FFX_SND_TRACE=1      logs each batch consumed and each status;
//!   FFX_SND_FAKE_VBL=N   lifetime of a simulated voice/stream (default 200
//!                        vbl, i.e. 4 s at 50 vbl/s);
//!   FFX_SND_LEGACY=1     old behaviour (the `{2, 1}` fallback of lib.rs), to
//!                        compare two runs;
//!   FFX_SND_BEEP=1       each batch that starts a voice triggers the mixer
//!                        (audio.rs) on a synthetic 880 Hz BEEP, replacing the
//!                        real samples (not located).
//!                        Without this variable, the mixer stays silent.

use std::sync::LazyLock;
use std::sync::{Mutex, OnceLock};

use crate::audio::{self, Mixer};

// ---------------------------------------------------------------------------
// Fixed locations of the game (EE RAM, physical addresses)
// ---------------------------------------------------------------------------
/// Start of the command batch ring.
pub const RING_START: u32 = 0x0069_c940;
/// End of the ring (excluded).
pub const RING_END: u32 = 0x0069_cd40;
/// READ cursor of the ring (EE side, but it is the IOP that advances it).
pub const RING_RD: u32 = 0x0032_7028;
/// WRITE cursor of the ring.
pub const RING_WR: u32 = 0x0032_702c;
/// Batch counter sent by the game (returned by rpc 0).
pub const SEQ: u32 = 0x0032_7010;
/// Receive buffer of the command client (0x69BF20).
pub const RECV_STATUS: u32 = 0x0069_c400;

/// Batch codes whose size is not 0x20 bytes.
pub const CODE_MIDSIZE: u32 = 0x0e;
pub const CODE_BIG: u32 = 0x34;

/// Number of simulated voices (the hardware has 48; the game uses <= 24).
pub const NVOICES: usize = 48;
/// Number of streams (voice off, music).
pub const NSTREAMS: usize = 8;

/// FFX_SND_TRACE : journalisation.
pub static TRACE: LazyLock<bool> = LazyLock::new(|| std::env::var_os("FFX_SND_TRACE").is_some());
/// FFX_SND_LEGACY: old behaviour.
pub static LEGACY: LazyLock<bool> =
    LazyLock::new(|| std::env::var("FFX_SND_LEGACY").map(|v| v == "1").unwrap_or(false));
/// FFX_SND_BEEP=1: triggers the mixer (substitute beep).
pub static BEEP: LazyLock<bool> =
    LazyLock::new(|| std::env::var("FFX_SND_BEEP").map(|v| v == "1").unwrap_or(false));
/// Beep volume (half scale).
const BEEP_VOL: u16 = audio::VOL_MAX / 2;
/// Substitute beep: 0.1 s 880 Hz sine at 48 kHz, faded at the ends,
/// encoded as VAG. This is NOT the game's sound.
static BEEP_VAG: LazyLock<Vec<u8>> = LazyLock::new(|| {
    const N: usize = 4800;
    const FADE: usize = 480;
    let rate = audio::OUT_RATE;
    let pcm: Vec<i16> = (0..N)
        .map(|i| {
            let t = 2.0 * std::f32::consts::PI * 880.0 * i as f32 / rate as f32;
            let env = (i.min(N - 1 - i) as f32 / FADE as f32).min(1.0);
            (6000.0 * env * t.sin()) as i16
        })
        .collect();
    audio::encode_vag(&pcm, rate)
});

/// Simulated lifetime of a voice, in vbl.
pub static FAKE_VBL: LazyLock<u64> = LazyLock::new(|| {
    std::env::var("FFX_SND_FAKE_VBL")
        .ok()
        .and_then(|v| v.parse::<u64>().ok())
        .filter(|v| *v > 0)
        .unwrap_or(200)
});

// ---------------------------------------------------------------------------
// Memory access (same form as memcard::Mem, so it can be tested without Ctx)
// ---------------------------------------------------------------------------
pub trait Mem {
    fn snd_rd(&self, addr: u32, len: usize) -> Vec<u8>;
    fn snd_wr(&mut self, addr: u32, d: &[u8]);
}

impl Mem for crate::Ctx {
    fn snd_rd(&self, addr: u32, len: usize) -> Vec<u8> {
        let a = addr & 0x1fff_ffff;
        (0..len as u32).map(|k| self.rb(a.wrapping_add(k))).collect()
    }
    fn snd_wr(&mut self, addr: u32, d: &[u8]) {
        let a = addr & 0x1fff_ffff;
        for (k, b) in d.iter().enumerate() {
            self.wb(a.wrapping_add(k as u32), *b);
        }
    }
}

fn rd32<M: Mem + ?Sized>(m: &M, a: u32) -> u32 {
    let b = m.snd_rd(a, 4);
    u32::from_le_bytes([b[0], b[1], b[2], b[3]])
}

fn wr32<M: Mem + ?Sized>(m: &mut M, a: u32, v: u32) {
    m.snd_wr(a, &v.to_le_bytes());
}

// ---------------------------------------------------------------------------
// Model state
// ---------------------------------------------------------------------------
/// A voice: the vbl until which it is supposed to play.
#[derive(Clone, Copy, Default)]
pub struct Voice {
    /// Last command code received for this voice.
    pub code: u32,
    /// End vbl (0 = free).
    pub until: u64,
    /// Start vbl.
    pub start: u64,
}

/// A stream (voice off or music): identifier and end vbl.
#[derive(Clone, Copy, Default)]
pub struct Stream {
    pub id: u32,
    pub until: u64,
}

pub struct Snd {
    pub voices: [Voice; NVOICES],
    pub streams: [Stream; NSTREAMS],
    /// Last batch code consumed (diagnostic).
    pub last_code: u32,
    /// Batches consumed since startup.
    pub batches: u64,
    /// Commands that started something.
    pub starts: u64,
    /// Replies served (all functions).
    pub status_calls: u64,
    /// vbl of the last batch consumed.
    pub last_vbl: u64,
    /// Contents (32-bit words, up to 0x400 bytes) of the last send buffer
    /// processed: the game often sends the same buffer again without changing the
    /// cursors, so it is only processed once per content.
    pub last_send: Vec<u32>,
    pub last_send_len: u32,
    /// Mixer (audio.rs): fed only if `beep` is true.
    pub mixer: Mixer,
    /// Triggers the mixer on each batch that starts a voice (FFX_SND_BEEP).
    pub beep: bool,
    /// p2s resume: fake voices/streams seeded so the script sees
    /// "in progress" then "finished".
    pub resume_seeded: bool,
}

impl Default for Snd {
    fn default() -> Self {
        Self {
            voices: [Voice::default(); NVOICES],
            streams: [Stream::default(); NSTREAMS],
            last_code: 0,
            batches: 0,
            starts: 0,
            status_calls: 0,
            last_vbl: 0,
            last_send: Vec::new(),
            last_send_len: 0,
            mixer: Mixer::new(),
            beep: *BEEP,
            resume_seeded: false,
        }
    }
}

static SND: OnceLock<Mutex<Snd>> = OnceLock::new();

pub fn global() -> &'static Mutex<Snd> {
    SND.get_or_init(|| Mutex::new(Snd::default()))
}

fn lock() -> std::sync::MutexGuard<'static, Snd> {
    global().lock().unwrap_or_else(|e| e.into_inner())
}

/// Resets the state (tests and loading of a state save).
pub fn reset() {
    *lock() = Snd::default();
}

/// p2s resume without IOP state: simulates active voices/streams for `duration`
/// vbl so that scripts see a transition "in progress -> finished".
pub fn seed_resume_fake(now: u64, duration_vbl: u64) {
    let mut s = lock();
    if s.resume_seeded {
        return;
    }
    let until = now.saturating_add(duration_vbl.max(1));
    // A few voices and the two "voice off/music" streams to cover fno 8/0xE.
    for i in 0..4.min(NVOICES) {
        s.voices[i].code = 1;
        s.voices[i].start = now;
        s.voices[i].until = until;
    }
    for i in 0..2.min(NSTREAMS) {
        s.streams[i].id = i as u32;
        s.streams[i].until = until;
    }
    s.resume_seeded = true;
    if *TRACE {
        eprintln!("SND seed_resume_fake vbl={now} until={until} voices=4 streams=2");
    }
}

/// Access to the mixer (tests, audio output). Do not call from an RPC: the
/// sound state lock is already held at that moment.
pub fn with_mixer<R>(f: impl FnOnce(&mut Mixer) -> R) -> R {
    let mut s = lock();
    f(&mut s.mixer)
}

/// Enables or disables the mixer trigger (equivalent of FFX_SND_BEEP=1).
pub fn set_beep(on: bool) {
    lock().beep = on;
}

// ---------------------------------------------------------------------------
// Audio output (FFX_AUDIO=1): mixing at each VBlank
// ---------------------------------------------------------------------------
/// FFX_AUDIO=1: each VBlank mixes to SDL2, or to `FFX_AUDIO_WAV` if set.
pub static AUDIO: LazyLock<bool> =
    LazyLock::new(|| std::env::var("FFX_AUDIO").map(|v| v == "1").unwrap_or(false));
/// Stereo frames per VBlank at 50 Hz (PAL, SCES): 960. Reference constant,
/// used by the tests; the runtime uses `frames_per_vbl()`.
pub const FRAMES_PER_VBL: usize = (audio::OUT_RATE / 50) as usize;

/// Stereo frames mixed per VBlank at the current frequency (`FFX_VBL_HZ`):
/// 960 at 50 Hz (PAL), 800 at 60 Hz (NTSC). The audio rate stays 48 000 frames/s
/// whatever the VBlank frequency, so changing `FFX_VBL_HZ` does not change
/// the pitch of the sound, only the number of VBlanks that produce it.
pub fn frames_per_vbl() -> usize {
    frames_per_vbl_for(crate::vbl_hz())
}

/// Stereo frames per VBlank at a given frequency (pure, testable without
/// environment variable). `OUT_RATE / hz`, at least 1.
pub fn frames_per_vbl_for(hz: f64) -> usize {
    ((audio::OUT_RATE as f64) / hz).round().max(1.0) as usize
}

/// Output shared by all the VBlanks; created on the first call.
static OUT: Mutex<Option<audio::AudioOut>> = Mutex::new(None);

/// Mixes `frames` stereo frames and pushes them to `out`.
pub fn mix_into(out: &mut audio::AudioOut, frames: usize) {
    let mut buf = vec![0i16; frames * 2];
    with_mixer(|m| m.mix(&mut buf));
    out.push(&buf);
}

/// Called at each VBlank (lib.rs, `fire_vblank`). Without FFX_AUDIO=1: does
/// nothing (no cost).
/// Music played at its own speed while the game goes faster: waits here for the speakers (interleaved stereo, 48 kHz).
static MUSIC: Mutex<std::collections::VecDeque<i16>> = Mutex::new(std::collections::VecDeque::new());

pub fn push_music(samples: &[i16]) {
    if !samples.is_empty() && *AUDIO { MUSIC.lock().unwrap_or_else(|e| e.into_inner()).extend(samples); }
}

/// Frames of music waiting.
pub fn music_waiting() -> usize { MUSIC.lock().unwrap_or_else(|e| e.into_inner()).len() / 2 }

/// Adds the waiting music to what leaves for the speakers.
pub(crate) fn mix_music(out: &mut [i16]) {
    let mut m = MUSIC.lock().unwrap_or_else(|e| e.into_inner());
    let n = m.len().min(out.len());
    for (o, s) in out.iter_mut().zip(m.drain(..n)) { *o = o.saturating_add(s); }
}

/// Pushes already-mixed 48 kHz i16 stereo frames (from the emulated IOP's SPU2) to
/// the output. Without FFX_AUDIO=1: ignored.
pub fn push_pcm(samples: &[i16]) {
    if !*AUDIO || samples.is_empty() {
        return;
    }
    let mut g = OUT.lock().unwrap_or_else(|e| e.into_inner());
    let out = g.get_or_insert_with(|| {
        let o = audio::AudioOut::from_env();
        if let Some(n) = &o.notice {
            eprintln!("FFX_AUDIO: {n}");
        }
        o
    });
    out.push(samples);
    out.sync();
}

// ---------------------------------------------------------------------------
// IOP -> EE mailbox 0x0069BF90..0x0069BF9F (fix for the « Listen to my story » freeze)
// ---------------------------------------------------------------------------
//
// PROVEN (measurements + decompilation, see LOG.md « freeze: cause »):
// * the game sets 1 in 0x0069BF98 (FUN_00252C10 cmd 0x35, FUN_00253730 cmd 0x36) and in
//   0x0069BF94 (FUN_00253860 cmd 0x37) at each volume/fade sound command; NO
//   EE instruction resets these words to 0 (scan of all the code: 5 writes, all
//   « sw 1 » or « sw 0 » on 0x69BF90 only); the neighbouring word 0x69BF90 is READ by
//   FUN_002530B0 as a value written by the IOP (SIF DMA): the zone is therefore an IOP -> EE
//   mailbox, and it is the real IOP that resets these flags at the end of the fade;
// * FUN_002D6528 (called each frame by FUN_002D65D0) reads 0x69BF98 / 0x69BF94 again and
//   folds them into 0x78BA08 (the "sound busy" mask); the script command 0xD9
//   (poll FUN_0012CE58 -> FUN_002D7948) only "finishes" if this mask is zero;
// * in the frozen game, 0x69BF98 = 1 since vbl 8369 (RAMWATCH: a single write, pc
//   0x252C40, ra 0x2D78AC) and the script (entity 16, PC 0xB95871) waits for 0xD9 forever.
//   Setting 0x69BF98 to 0 in save 11910 makes this script advance (PC -> 0xB958E1,
//   new sound command, seq 0x6C -> 0x6D).
//
// Without a real IOP (FFX_IOP_LLE absent) nobody resets these flags: we emulate the end
// of the fade after `MBX_VBL` vbl (FFX_SND_MBX_VBL, default 30 = 0.6 s; 0 = disabled).
/// "Stream 0 busy" word (set by command 0x37).
pub const MBX_FLAG0: u32 = 0x0069_bf94;
/// "Stream 1 busy" word (set by commands 0x35 / 0x36).
pub const MBX_FLAG1: u32 = 0x0069_bf98;

/// Simulated duration of a fade, in vbl (FFX_SND_MBX_VBL; 0 disables the correction).
pub static MBX_VBL: LazyLock<u64> = LazyLock::new(|| {
    std::env::var("FFX_SND_MBX_VBL").ok().and_then(|v| v.parse::<u64>().ok()).unwrap_or(30)
});

/// vbl at which each flag was first seen at 1 (0 = seen at 0).
static MBX_SINCE: [std::sync::atomic::AtomicU64; 2] =
    [std::sync::atomic::AtomicU64::new(0), std::sync::atomic::AtomicU64::new(0)];

/// To call at each VBlank (lib.rs, fire_vblank): resets to 0 the IOP mailbox flags still
/// at 1 since `MBX_VBL` vbl. Returns the number of flags reset to 0.
pub fn vblank_mailbox<M: Mem + ?Sized>(m: &mut M, now: u64) -> u32 {
    let life = *MBX_VBL;
    if life == 0 {
        return 0;
    }
    mailbox_step(m, now, life)
}

/// Testable core of `vblank_mailbox` (duration passed as a parameter).
pub fn mailbox_step<M: Mem + ?Sized>(m: &mut M, now: u64, life: u64) -> u32 {
    use std::sync::atomic::Ordering;
    let mut cleared = 0u32;
    for (i, addr) in [MBX_FLAG0, MBX_FLAG1].into_iter().enumerate() {
        if rd32(m, addr) == 0 {
            MBX_SINCE[i].store(0, Ordering::Relaxed);
            continue;
        }
        let since = MBX_SINCE[i].load(Ordering::Relaxed);
        if since == 0 || since > now {
            // First observation (or a state save reloaded backwards): we date it.
            MBX_SINCE[i].store(now.max(1), Ordering::Relaxed);
        } else if now - since >= life {
            wr32(m, addr, 0);
            MBX_SINCE[i].store(0, Ordering::Relaxed);
            cleared += 1;
            if *TRACE {
                eprintln!("SND mailbox 0x{addr:08x} reset to 0 vbl={now} (set since vbl {since})");
            }
        }
    }
    cleared
}

pub fn vblank_audio() {
    if !*AUDIO || crate::iop::lle::enabled() {
        return;
    }
    let mut g = OUT.lock().unwrap_or_else(|e| e.into_inner());
    let out = g.get_or_insert_with(|| {
        let o = audio::AudioOut::from_env();
        if let Some(n) = &o.notice {
            eprintln!("FFX_AUDIO: {n}");
        }
        o
    });
    mix_into(out, frames_per_vbl());
    out.sync();
}

// ---------------------------------------------------------------------------
// Batch semantics
// ---------------------------------------------------------------------------
/// Size of a batch from its code.
pub fn batch_size(code: u32) -> u32 {
    if code == CODE_MIDSIZE {
        0x40
    } else if code == CODE_BIG {
        0x80
    } else {
        0x20
    }
}

impl Snd {
    /// Processes a batch: updates the state of the voices and streams.
    ///
    /// PHASE 0: not all the command codes are decoded yet; we only keep enough to make
    /// the STATUSES consistent. A batch starts the voice `a0 & 0x3f` (or stream 0 for the big
    /// transfer batches) for `FAKE_VBL` vbl. This is an accepted approximation, documented as such
    /// in the working notes.
    pub fn apply_batch(&mut self, code: u32, a0: u32, now: u64) {
        self.last_code = code;
        self.batches += 1;
        self.last_vbl = now;
        let life = *FAKE_VBL;
        if code == CODE_BIG {
            // Bulk transfer (wave / music data): not a voice,
            // but a stream that takes some time to be consumed.
            self.streams[0] = Stream { id: a0, until: now + life };
            self.starts += 1;
            return;
        }
        let slot = (a0 as usize) % NVOICES;
        self.voices[slot] = Voice { code, until: now + life, start: now };
        self.starts += 1;
        if self.beep {
            // Codes are not decoded yet: any batch that starts a
            // voice is taken as "playing", and plays the substitute beep.
            self.mixer.key_on(slot, &BEEP_VAG[..], audio::NATIVE_PITCH, (BEEP_VOL, BEEP_VOL));
        }
    }

    /// Voices still active at `now` (bit mask, as the driver does).
    pub fn voice_mask(&self, now: u64) -> u32 {
        let mut m = 0u32;
        for (i, v) in self.voices.iter().enumerate() {
            if i < 32 && v.until > now {
                m |= 1 << i;
            }
        }
        m
    }

    /// Number of active voices (all positions combined).
    pub fn voice_count(&self, now: u64) -> u32 {
        self.voices.iter().filter(|v| v.until > now).count() as u32
    }

    /// Streams still active at `now`.
    pub fn stream_mask(&self, now: u64) -> u32 {
        let mut m = 0u32;
        for (i, s) in self.streams.iter().enumerate() {
            if s.until > now {
                m |= 1 << i;
            }
        }
        m
    }
}

// ---------------------------------------------------------------------------
// RPC server
// ---------------------------------------------------------------------------
/// Consumes the ring `[0x327028, 0x32702C)` and logs each batch.
///
/// Returns the number of batches consumed. The cursors are set equal: this is
/// what the real driver does, since the game resets its write cursor to the read cursor
/// after sending anyway (FUN_00251548).
pub fn pump<M: Mem + ?Sized>(m: &mut M, now: u64) -> u32 {
    let mut snd = lock();
    pump_locked(m, now, &mut snd)
}

fn pump_locked<M: Mem + ?Sized>(m: &mut M, now: u64, snd: &mut Snd) -> u32 {
    let rd = rd32(m, RING_RD);
    let wr = rd32(m, RING_WR);
    let trace = *TRACE;
    if rd < RING_START || rd > RING_END || wr < rd || wr > RING_END {
        // Aberrant cursors: we realign them rather than loop.
        if trace {
            eprintln!("SND ring cursors aberrant rd=0x{rd:08x} wr=0x{wr:08x} (readjusted)");
        }
        wr32(m, RING_RD, RING_START);
        wr32(m, RING_WR, RING_START);
        return 0;
    }
    let mut p = rd;
    let mut n = 0u32;
    while p < wr {
        let code = rd32(m, p);
        let a0 = rd32(m, p.wrapping_add(4));
        let a1 = rd32(m, p.wrapping_add(8));
        let a2 = rd32(m, p.wrapping_add(12));
        let size = batch_size(code);
        if p + size > RING_END {
            break;
        }
        snd.apply_batch(code, a0, now);
        if trace {
            eprintln!(
                "SND batch vbl={now} @0x{p:08x} code=0x{code:02x} size=0x{size:x} a0=0x{a0:08x} a1=0x{a1:08x} a2=0x{a2:08x} voice_actives={}",
                snd.voice_count(now)
            );
        }
        n += 1;
        p = p.wrapping_add(size);
    }
    if n > 0 {
        wr32(m, RING_RD, p);
        wr32(m, RING_WR, p);
    }
    n
}

// ---------------------------------------------------------------------------
// RPC server
// ---------------------------------------------------------------------------
/// Decodes a sequence of batches from a send buffer of `len` bytes.
///
/// Stops on a null code (free slot) or on a truncated batch.
pub fn parse_batches<M: Mem + ?Sized>(
    m: &mut M,
    buf: u32,
    len: u32,
    now: u64,
    snd: &mut Snd,
) -> u32 {
    let end = buf.wrapping_add(len);
    let mut p = buf;
    let mut n = 0u32;
    while p.wrapping_add(0x20) <= end {
        let code = rd32(m, p);
        if code == 0 {
            break;
        }
        let size = batch_size(code);
        if p.wrapping_add(size) > end {
            break;
        }
        let a0 = rd32(m, p.wrapping_add(4));
        let a1 = rd32(m, p.wrapping_add(8));
        let a2 = rd32(m, p.wrapping_add(12));
        snd.apply_batch(code, a0, now);
        if *TRACE {
            eprintln!(
                "SND batch vbl={now} @0x{p:08x} code=0x{code:02x} size=0x{size:x} a0=0x{a0:08x} a1=0x{a1:08x} a2=0x{a2:08x} voice_actives={}",
                snd.voice_count(now)
            );
        }
        n += 1;
        p = p.wrapping_add(size);
    }
    n
}

/// Handles an RPC call of the sound driver and writes the reply into `recv`.
///
/// `fno` is the function number of the packet (`src + 32`), `send`/`send_len`
/// the send buffer and its size (`src + 36`), `now` the current vbl.
/// Returns the value written in `recv[0]`.
pub fn rpc_call<M: Mem + ?Sized>(
    m: &mut M,
    fno: u32,
    send: u32,
    send_len: u32,
    recv: u32,
    now: u64,
) -> u32 {
    let mut snd = lock();
    snd.status_calls += 1;
    let value = match fno {
        // 0: send of the ring contents (FUN_00251548). The IOP processes the
        // batches then returns the number of the last acknowledged batch.
        0 => {
            let mut batches = pump_locked(m, now, &mut snd);
            if batches == 0 && send_len >= 0x20 && send != 0 {
                // The game sends a buffer of fixed size (0x40 bytes) to 0x69C940
                // without moving the cursors: so we also decode the send buffer
                // itself, once per content (it is sent back unchanged at each turn).
                let n = (send_len.min(0x400) / 4) as usize;
                let sig: Vec<u32> =
                    (0..n).map(|k| rd32(m, send.wrapping_add(4 * k as u32))).collect();
                if sig != snd.last_send || send_len != snd.last_send_len {
                    snd.last_send = sig;
                    snd.last_send_len = send_len;
                    batches = parse_batches(m, send, send_len, now, &mut snd);
                }
            }
            let seq = rd32(m, SEQ);
            if *TRACE {
                eprintln!(
                    "SND rpc0 vbl={now} batches={batches} seq={seq} ssize=0x{send_len:x} send=0x{send:08x} voices={} stream=0x{:x}",
                    snd.voice_count(now),
                    snd.stream_mask(now)
                );
                let w: Vec<String> = (0..8)
                    .map(|k| format!("{:08x}", rd32(m, send.wrapping_add(4 * k))))
                    .collect();
                if w.iter().any(|x| x != "00000000") {
                    eprintln!("SND raw send vbl={now} @0x{send:08x} [{}]", w.join(" "));
                }
            }
            seq
        }
        // 8: VOICE STATUS (FUN_002524B8). Bit mask, bit n = voice n
        // still in progress; +4 = number of active voices.
        8 => {
            let mask = snd.voice_mask(now);
            let count = snd.voice_count(now);
            wr32(m, recv.wrapping_add(4), count);
            if *TRACE {
                eprintln!(
                    "SND status8 vbl={now} voice_in_course=0x{mask:08x} n={count} last_code=0x{:02x}",
                    snd.last_code
                );
            }
            mask
        }
        // 0x0E: STREAM STATUS (FUN_00252AE8). Bit 0 = voice off, bit 1 =
        // music; +4 = identifier of stream 0.
        0x0e => {
            let mask = snd.stream_mask(now);
            wr32(m, recv.wrapping_add(4), snd.streams[0].id);
            if *TRACE {
                eprintln!(
                    "SND status0e vbl={now} stream_in_course=0x{mask:08x} id0=0x{:08x}",
                    snd.streams[0].id
                );
            }
            mask
        }
        // All other command functions: success (=0), as the driver does
        // for a command accepted without a return value.
        _ => {
            if *TRACE {
                eprintln!(
                    "SND rpc vbl={now} fno=0x{fno:02x} send=0x{send:08x} recv=0x{recv:08x} -> 0"
                );
            }
            0
        }
    };
    drop(snd);
    // Safety guard: for the ring send (fno 0), the packet may designate
    // the ring itself as the reply buffer; writing to it would corrupt it.
    if !(recv >= RING_START - 0x40 && recv < RING_END) {
        wr32(m, recv, value);
    }
    value
}


#[cfg(test)]
mod tests_fps60 {
    use super::*;

    /// FFX_VBL_HZ=50 (PAL, default): 960 frames per VBlank, i.e. 48 000/s.
    /// FFX_VBL_HZ=60 (NTSC): 800 frames per VBlank, same rate of 48 000/s.
    #[test]
    fn audio_per_vblank_suit_frequency() {
        assert_eq!(frames_per_vbl_for(50.0), 960);
        assert_eq!(frames_per_vbl_for(60.0), 800);
        assert_eq!(FRAMES_PER_VBL, 960);
        for hz in [50.0, 60.0, 100.0, 120.0] {
            let rate_value = frames_per_vbl_for(hz) as f64 * hz;
            assert!((rate_value - audio::OUT_RATE as f64).abs() <= hz, "rate {rate_value} at {hz} Hz");
        }
        // Absurd frequency: at least one frame, never zero (no division by 0).
        assert_eq!(frames_per_vbl_for(1e9), 1);
    }
}
