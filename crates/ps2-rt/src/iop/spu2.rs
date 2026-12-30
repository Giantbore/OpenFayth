//! SPU2 model at the "libsd" level: 2 cores x 24 voices, 2 MB sound RAM,
//! ADPCM decoding from the sound RAM (loop flags), ADSR, pitch,
//! volumes, AutoDMA (BlockTrans); the reverberation is ignored.
//!
//! The ADPCM decoder is that of `audio.rs` (`decode_block`), not copied.
//! The output is a stereo i16 48 kHz buffer (`out`), emptied by `drain_output`
//! and pushed to `audio.rs` by `lle.rs`.
//!
//! The SPU2 advances at the rate of the IOP cycles: 1 sample / 768 cycles
//! (36 864 000 / 48 000). The events (end of transfer...) that must
//! call a guest function are stacked in `events`.

use super::memory::IopMemory;
use crate::audio::{decode_block, VagState, SAMPLES_PER_BLOCK};

pub const SPU_RAM_SIZE: usize = 2 * 1024 * 1024;
pub const CYCLES_PER_SAMPLE: u64 = 768;
const VOICES: usize = 24;

// libsd inputs (ps2sdk): voice = (idx << 8) | (voice << 1) | core; core
// parameters = (idx << 8) | 0x80 | core; switches = (idx << 8) | core.
pub const P_VOLL: u32 = 0x00;
pub const P_VOLR: u32 = 0x01;
pub const P_PITCH: u32 = 0x02;
pub const P_ADSR1: u32 = 0x03;
pub const P_ADSR2: u32 = 0x04;
pub const P_ENVX: u32 = 0x05;
pub const P_VOLXL: u32 = 0x06;
pub const P_VOLXR: u32 = 0x07;
pub const C_MMIX: u32 = 0x08;
pub const C_MVOLL: u32 = 0x09;
pub const C_MVOLR: u32 = 0x0A;
pub const C_AVOLL: u32 = 0x0D;
pub const C_AVOLR: u32 = 0x0E;
pub const C_BVOLL: u32 = 0x0F;
pub const C_BVOLR: u32 = 0x10;
pub const S_PMON: u32 = 0x13;
pub const S_NON: u32 = 0x14;
pub const S_KON: u32 = 0x15;
pub const S_KOFF: u32 = 0x16;
pub const S_ENDX: u32 = 0x17;
pub const S_VMIXL: u32 = 0x18;
pub const S_VMIXEL: u32 = 0x19;
pub const S_VMIXR: u32 = 0x1A;
pub const S_VMIXER: u32 = 0x1B;
pub const A_SSA: u32 = 0x20;
pub const A_LSAX: u32 = 0x21;
pub const A_NAX: u32 = 0x22;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Phase {
    Off,
    Attack,
    Decay,
    Sustain,
    Release,
}

#[derive(Clone)]
struct Voice {
    voll: u16,
    volr: u16,
    pitch: u16,
    adsr1: u16,
    adsr2: u16,
    ssa: u32,
    loop_start: u32,
    nax: u32,
    active: bool,
    phase: Phase,
    env: i32,
    env_counter: i32,
    counter: u32,
    buf: [i16; SAMPLES_PER_BLOCK],
    idx: usize,
    last: i32,
    cur: i32,
    vag: VagState,
    flags: u8,
    /// `fixed_vol(voll)` and `fixed_vol(volr)`, kept up to date on write (read at each sample).
    gain: [f32; 2],
}

impl Default for Voice {
    fn default() -> Self {
        Voice {
            voll: 0,
            volr: 0,
            pitch: 0x1000,
            adsr1: 0,
            adsr2: 0,
            ssa: 0,
            loop_start: 0,
            nax: 0,
            active: false,
            phase: Phase::Off,
            env: 0,
            env_counter: 1,
            counter: 0,
            buf: [0; SAMPLES_PER_BLOCK],
            idx: SAMPLES_PER_BLOCK,
            last: 0,
            cur: 0,
            vag: VagState::default(),
            flags: 0,
            gain: [0.0; 2],
        }
    }
}

fn fixed_vol(v: u16) -> f32 {
    if v & 0x8000 != 0 {
        1.0 // scan: approximation, full volume
    } else {
        // Fixed 15-bit volume. The old `((v << 1) as i16) / 32768` overflowed for v >= 0x4000:
        // 0x7FFF (full volume, set by the driver on AVOL = core 0 input -> core 1) gave
        // ~0, hence a silent music (working-notes diagnostic). Cautious variant: we
        // bound to 0x3FFF (level already calibrated), never negative.
        (v.min(0x3FFF) as f32) / 0x3FFF as f32
    }
}

#[cfg(test)]
mod test_volume {
    use super::fixed_vol;
    #[test]
    fn volume_full_non_null_and_never_negative() {
        assert_eq!(fixed_vol(0x7FFF), 1.0);
        assert_eq!(fixed_vol(0x3FFF), 1.0);
        assert!(fixed_vol(0x2000) > 0.49 && fixed_vol(0x2000) < 0.51);
        for v in 0..0x8000u16 {
            assert!(fixed_vol(v) >= 0.0);
        }
    }
}

impl Voice {
    fn load_block(&mut self, ram: &[u8]) {
        let a = (self.nax as usize) & (SPU_RAM_SIZE - 1) & !0xF;
        let block = &ram[a..a + 16];
        let info = decode_block(block, &mut self.vag, &mut self.buf);
        self.flags = info.flags;
        self.idx = 0;
        if self.flags & 4 != 0 {
            self.loop_start = a as u32;
        }
    }

    fn key_on(&mut self, ram: &[u8]) {
        // The loop address written before the note is kept, as on the console.
        self.nax = self.ssa;
        self.vag = VagState::default();
        self.counter = 0;
        self.last = 0;
        self.cur = 0;
        self.env = 0;
        self.env_counter = 1;
        self.phase = Phase::Attack;
        self.active = true;
        self.load_block(ram);
    }

    fn advance(&mut self, ram: &[u8], endx: &mut bool) {
        self.last = self.cur;
        if self.idx >= SAMPLES_PER_BLOCK {
            let f = self.flags;
            if f & 1 != 0 {
                *endx = true;
                if f & 2 != 0 {
                    self.nax = self.loop_start;
                } else {
                    self.active = false;
                    self.phase = Phase::Off;
                    self.env = 0;
                    self.cur = 0;
                    return;
                }
            } else {
                self.nax = (self.nax + 16) & (SPU_RAM_SIZE as u32 - 1);
            }
            self.load_block(ram);
        }
        self.cur = self.buf[self.idx] as i32;
        self.idx += 1;
    }

    fn env_rate(shift: u32, step: i32, exp: bool, decreasing: bool, level: i32) -> (i32, i32) {
        let mut cycles: i32 = 1i32 << shift.saturating_sub(11).min(20);
        let mut s: i32 = step << (11u32.saturating_sub(shift)).min(20);
        if exp && !decreasing && level > 0x6000 {
            cycles = cycles.saturating_mul(4);
        }
        if exp && decreasing {
            s = ((s as i64 * level as i64) >> 15) as i32;
        }
        (cycles, s)
    }

    fn env_step(&mut self) {
        self.env_counter -= 1;
        if self.env_counter > 0 {
            return;
        }
        let (shift, step, exp, dec) = match self.phase {
            Phase::Off => return,
            Phase::Attack => {
                let rate = ((self.adsr1 >> 8) & 0x7F) as u32;
                (rate >> 2, 7 - (rate & 3) as i32, self.adsr1 & 0x8000 != 0, false)
            }
            Phase::Decay => (((self.adsr1 >> 4) & 0xF) as u32, -8, true, true),
            Phase::Sustain => {
                let rate = ((self.adsr2 >> 6) & 0x7F) as u32;
                let dec = self.adsr2 & 0x4000 != 0;
                let st = (rate & 3) as i32;
                (rate >> 2, if dec { -8 + st } else { 7 - st }, self.adsr2 & 0x8000 != 0, dec)
            }
            Phase::Release => ((self.adsr2 & 0x1F) as u32, -8, self.adsr2 & 0x20 != 0, true),
        };
        let (cycles, s) = Self::env_rate(shift, step, exp, dec, self.env);
        self.env_counter = cycles.max(1);
        self.env = (self.env + s).clamp(0, 0x7FFF);
        match self.phase {
            Phase::Attack if self.env >= 0x7FFF => self.phase = Phase::Decay,
            Phase::Decay => {
                let sl = (((self.adsr1 & 0xF) as i32) + 1) * 0x800;
                if self.env <= sl {
                    self.phase = Phase::Sustain;
                }
            }
            Phase::Release if self.env <= 0 => {
                self.phase = Phase::Off;
                self.active = false;
            }
            _ => {}
        }
    }

    fn sample(&mut self, ram: &[u8], endx: &mut bool) -> f32 {
        let step = (self.pitch as u32).min(0x3FFF);
        self.counter += step;
        while self.counter >= 0x1000 && self.active {
            self.counter -= 0x1000;
            self.advance(ram, endx);
        }
        if !self.active {
            return 0.0;
        }
        let frac = self.counter as f32 / 4096.0;
        let s = self.last as f32 + (self.cur - self.last) as f32 * frac;
        self.env_step();
        // 16-bit PCM sample -> [-1, 1] (the mixer and the output work in
        // normalized floating point, as the ADMA stream). Without this normalization each
        // voice saturated the output at ±32767 from the first note.
        (s / 32768.0) * (self.env as f32 / 32767.0)
    }
}

#[derive(Clone, Default)]
struct Adma {
    addr: u32,
    size: u32,
    pos: u32,
    looping: bool,
    running: bool,
    half_sent: bool,
    handler_fn: u32,
}

#[derive(Clone)]
struct Core {
    voices: Vec<Voice>,
    mmix: u16,
    mvoll: u16,
    mvolr: u16,
    avoll: u16,
    avolr: u16,
    bvoll: u16,
    bvolr: u16,
    vmixl: u32,
    vmixr: u32,
    endx: u32,
    attr: u32,
    muted: bool,
    adma: Adma,
    in_l: f32,
    in_r: f32,
    out_l: f32,
    out_r: f32,
    params: std::collections::HashMap<u32, u32>,
    /// `fixed_vol` of mvoll, mvolr, avoll, avolr, bvoll, bvolr.
    gains: [f32; 6],
    /// Bit i: voice i active. Avoids re-reading 48 voices at each sample.
    actives: u32,
}

impl Core {
    fn new() -> Self {
        Core {
            voices: vec![Voice::default(); VOICES],
            mmix: 0xFFF,
            mvoll: 0,
            mvolr: 0,
            avoll: 0,
            avolr: 0,
            bvoll: 0,
            bvolr: 0,
            vmixl: 0,
            vmixr: 0,
            endx: 0,
            attr: 0,
            muted: false,
            adma: Adma::default(),
            in_l: 0.0,
            in_r: 0.0,
            out_l: 0.0,
            out_r: 0.0,
            params: std::collections::HashMap::new(),
            gains: [0.0; 6],
            actives: 0,
        }
    }

    fn maj_gains(&mut self) {
        self.gains = [self.mvoll, self.mvolr, self.avoll, self.avolr, self.bvoll, self.bvolr].map(fixed_vol);
    }
}

/// Event to turn into a guest function call by the emulator.
#[derive(Clone, Copy, Debug)]
pub struct SpuEvent {
    pub function: u32,
    pub gp: u32,
    pub a0: u32,
    pub a1: u32,
    /// IOP cycles before the call.
    pub delay_value: u64,
}

#[derive(Clone, Copy, Default)]
pub struct IntrHandler {
    pub function: u32,
    pub gp: u32,
    pub arg: u32,
}

static NZ_CALLS: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
static NZ_TOT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
static NZ_NONZERO: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
static NZ_MAX: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

fn nz_diag_on() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| std::env::var("FFX_SPU_NZ").map(|v| v == "1").unwrap_or(false))
}

pub struct Spu2 {
    pub ram: Vec<u8>,
    cores: [Core; 2],
    pub trans_handlers: [IntrHandler; 2],
    pub spu2_handler: IntrHandler,
    pub events: Vec<SpuEvent>,
    out: Vec<i16>,
    cycle_carry: u64,
    pub trace: bool,
    lax: bool,
    pub stat_kon: u64,
    pub stat_trans_bytes: u64,
    voice_trans_busy: [bool; 2],
    /// IOP cycles received by `advance_cycles` since the start (not saved; only the differences are used).
    pub cycles_advances: u64,
}

impl Default for Spu2 {
    fn default() -> Self {
        Spu2::new()
    }
}

impl Spu2 {
    pub fn new() -> Self {
        Spu2 {
            ram: vec![0u8; SPU_RAM_SIZE],
            cores: [Core::new(), Core::new()],
            trans_handlers: [IntrHandler::default(); 2],
            spu2_handler: IntrHandler::default(),
            events: Vec::new(),
            out: Vec::new(),
            cycle_carry: 0,
            trace: std::env::var_os("FFX_SPU_TRACE").is_some(),
            lax: std::env::var("FFX_SPU_LAX").map(|v| v == "1").unwrap_or(false),
            stat_kon: 0,
            stat_trans_bytes: 0,
            voice_trans_busy: [false; 2],
            cycles_advances: 0,
        }
    }

    pub fn reset_cores(&mut self) {
        self.cores = [Core::new(), Core::new()];
    }

    fn log(&self, s: &str) {
        if self.trace {
            eprintln!("SPU2 {s}");
        }
    }

    pub fn take_events(&mut self) -> Vec<SpuEvent> {
        std::mem::take(&mut self.events)
    }

    /// Empties the output buffer (interleaved stereo).
    pub fn drain_output(&mut self) -> Vec<i16> {
        let v = std::mem::take(&mut self.out);
        if nz_diag_on() {
            use std::sync::atomic::Ordering::Relaxed;
            let nz = v.iter().filter(|&&s| s != 0).count() as u64;
            let mx = v.iter().map(|&s| (s as i32).abs()).max().unwrap_or(0) as u64;
            let calls = NZ_CALLS.fetch_add(1, Relaxed) + 1;
            NZ_TOT.fetch_add(v.len() as u64, Relaxed);
            NZ_NONZERO.fetch_add(nz, Relaxed);
            NZ_MAX.fetch_max(mx, Relaxed);
            if calls % 60 == 0 {
                eprintln!(
                    "SPU2-NZ calls={} samples={} nonzero={} max={} kon={}",
                    calls,
                    NZ_TOT.load(Relaxed),
                    NZ_NONZERO.load(Relaxed),
                    NZ_MAX.load(Relaxed),
                    self.stat_kon
                );
            }
        }
        v
    }

    pub fn pending_output_frames(&self) -> usize {
        self.out.len() / 2
    }

    // ----------------------------------------------------------------- libsd

    pub fn set_param(&mut self, entry: u32, value: u32) {
        let core = (entry & 1) as usize;
        let idx = (entry >> 8) & 0xFF;
        if entry & 0x80 != 0 {
            let c = &mut self.cores[core];
            let v = value as u16;
            match idx {
                C_MMIX => c.mmix = v,
                C_MVOLL => c.mvoll = v,
                C_MVOLR => c.mvolr = v,
                C_AVOLL => c.avoll = v,
                C_AVOLR => c.avolr = v,
                C_BVOLL => c.bvoll = v,
                C_BVOLR => c.bvolr = v,
                _ => {
                    c.params.insert(idx, value);
                }
            }
            c.maj_gains();
            if self.trace && idx != 0 {
                self.log(&format!("SetParam core{core} cp=0x{idx:02x} v=0x{value:04x}"));
            }
            return;
        }
        let voice = ((entry >> 1) & 0x1F) as usize;
        if voice >= VOICES {
            return;
        }
        let v = &mut self.cores[core].voices[voice];
        let x = value as u16;
        match idx {
            P_VOLL => (v.voll, v.gain[0]) = (x, fixed_vol(x)),
            P_VOLR => (v.volr, v.gain[1]) = (x, fixed_vol(x)),
            P_PITCH => v.pitch = x,
            P_ADSR1 => v.adsr1 = x,
            P_ADSR2 => v.adsr2 = x,
            _ => {}
        }
    }

    pub fn get_param(&self, entry: u32) -> u32 {
        let core = (entry & 1) as usize;
        let idx = (entry >> 8) & 0xFF;
        let c = &self.cores[core];
        if entry & 0x80 != 0 {
            return match idx {
                C_MMIX => c.mmix as u32,
                C_MVOLL => c.mvoll as u32,
                C_MVOLR => c.mvolr as u32,
                C_AVOLL => c.avoll as u32,
                C_AVOLR => c.avolr as u32,
                C_BVOLL => c.bvoll as u32,
                C_BVOLR => c.bvolr as u32,
                _ => c.params.get(&idx).copied().unwrap_or(0),
            };
        }
        let voice = ((entry >> 1) & 0x1F) as usize;
        if voice >= VOICES {
            return 0;
        }
        let v = &c.voices[voice];
        match idx {
            P_VOLL => v.voll as u32,
            P_VOLR => v.volr as u32,
            P_PITCH => v.pitch as u32,
            P_ADSR1 => v.adsr1 as u32,
            P_ADSR2 => v.adsr2 as u32,
            P_ENVX => v.env as u32,
            P_VOLXL | P_VOLXR => 0,
            _ => 0,
        }
    }

    pub fn set_switch(&mut self, entry: u32, value: u32) {
        let core = (entry & 1) as usize;
        let idx = (entry >> 8) & 0xFF;
        let mask = value & 0x00FF_FFFF;
        let ram_ptr: *const Vec<u8> = &self.ram;
        let _ = ram_ptr;
        match idx {
            S_KON => {
                for i in 0..VOICES {
                    if mask & (1 << i) != 0 {
                        let (ram, cores) = (&self.ram, &mut self.cores);
                        cores[core].voices[i].key_on(ram);
                        cores[core].endx &= !(1 << i);
                        cores[core].actives |= 1 << i;
                        self.stat_kon += 1;
                        if self.trace {
                            let v = &self.cores[core].voices[i];
                            let msg = format!(
                                "KON core{core} v{i} ssa=0x{:x} pitch=0x{:x} vol={:04x}/{:04x} adsr={:04x}/{:04x}",
                                v.ssa, v.pitch, v.voll, v.volr, v.adsr1, v.adsr2
                            );
                            self.log(&msg);
                        }
                    }
                }
            }
            S_KOFF => {
                for i in 0..VOICES {
                    if mask & (1 << i) != 0 {
                        let v = &mut self.cores[core].voices[i];
                        if v.active {
                            v.phase = Phase::Release;
                            v.env_counter = 1;
                        }
                    }
                }
            }
            S_VMIXL => self.cores[core].vmixl = mask,
            S_VMIXR => self.cores[core].vmixr = mask,
            S_ENDX => self.cores[core].endx = mask,
            S_PMON | S_NON | S_VMIXEL | S_VMIXER => {}
            _ => {
                if self.trace {
                    self.log(&format!("unknown SetSwitch 0x{entry:04x} = 0x{value:x}"));
                }
            }
        }
    }

    pub fn get_switch(&self, entry: u32) -> u32 {
        let core = (entry & 1) as usize;
        let idx = (entry >> 8) & 0xFF;
        let c = &self.cores[core];
        match idx {
            S_ENDX => c.endx,
            S_VMIXL => c.vmixl,
            S_VMIXR => c.vmixr,
            S_KON | S_KOFF => {
                let mut m = 0;
                for (i, v) in c.voices.iter().enumerate() {
                    if v.active {
                        m |= 1 << i;
                    }
                }
                m
            }
            _ => 0,
        }
    }

    pub fn set_addr(&mut self, entry: u32, value: u32) {
        let core = (entry & 1) as usize;
        let idx = (entry >> 8) & 0xFF;
        let a = value & (SPU_RAM_SIZE as u32 - 1);
        if entry & 0x40 != 0 {
            let voice = ((entry >> 1) & 0x1F) as usize;
            if voice >= VOICES {
                return;
            }
            let v = &mut self.cores[core].voices[voice];
            match idx {
                A_SSA => v.ssa = a,
                A_LSAX => v.loop_start = a,
                A_NAX => v.nax = a,
                _ => {}
            }
        }
        // Effect addresses (ESA/EEA/TSA...): ignored.
    }

    pub fn get_addr(&self, entry: u32) -> u32 {
        let core = (entry & 1) as usize;
        let idx = (entry >> 8) & 0xFF;
        if entry & 0x40 != 0 {
            let voice = ((entry >> 1) & 0x1F) as usize;
            if voice >= VOICES {
                return 0;
            }
            let v = &self.cores[core].voices[voice];
            return match idx {
                A_SSA => v.ssa,
                A_LSAX => v.loop_start,
                A_NAX => v.nax,
                _ => 0,
            };
        }
        0
    }

    /// Core attribute: 0/1 effect, 2/3 IRQ, 4/5 mute, 6/7 noise, 8/9 SPDIF.
    pub fn set_core_attr(&mut self, entry: u32, value: u32) {
        let core = (entry & 1) as usize;
        let c = &mut self.cores[core];
        if (entry >> 1) == 2 {
            c.muted = value != 0;
        }
        c.params.insert(0x1000 + (entry >> 1), value);
        self.log(&format!("SetCoreAttr 0x{entry:x} = 0x{value:x}"));
    }

    pub fn get_core_attr(&self, entry: u32) -> u32 {
        let core = (entry & 1) as usize;
        self.cores[core].params.get(&(0x1000 + (entry >> 1))).copied().unwrap_or(0)
    }

    /// Writes `data` into the sound RAM. Returns the number of bytes copied.
    pub fn write_ram(&mut self, spu_addr: u32, data: &[u8]) -> usize {
        let a = (spu_addr as usize) & (SPU_RAM_SIZE - 1);
        let n = data.len().min(SPU_RAM_SIZE - a);
        self.ram[a..a + n].copy_from_slice(&data[..n]);
        self.stat_trans_bytes += n as u64;
        n
    }

    pub fn read_ram(&self, spu_addr: u32, out: &mut [u8]) {
        let a = (spu_addr as usize) & (SPU_RAM_SIZE - 1);
        let n = out.len().min(SPU_RAM_SIZE - a);
        out[..n].copy_from_slice(&self.ram[a..a + n]);
    }

    pub fn start_block_trans(&mut self, core: usize, addr: u32, size: u32, looping: bool) {
        let c = &mut self.cores[core & 1];
        c.adma = Adma {
            addr,
            size,
            pos: 0,
            looping,
            running: size != 0,
            half_sent: false,
            handler_fn: 0,
        };
        self.log(&format!("BlockTrans core{core} addr=0x{addr:x} size=0x{size:x} loop={looping}"));
    }

    pub fn stop_block_trans(&mut self, core: usize) {
        self.cores[core & 1].adma.running = false;
    }

    /// 0 if stopped, otherwise the current IOP address (low 24 bits) and, bit 24, the half of the buffer being read.
    /// The driver returns this bit to the game (0x69BF90), which fills the other half: always 0, the sound of the videos
    /// was no longer fed after the first send.
    pub fn block_trans_status(&self, core: usize) -> u32 {
        let a = &self.cores[core & 1].adma;
        if a.running {
            let half = u32::from(a.pos >= a.size / 2);
            (half << 24) | (a.addr.wrapping_add(a.pos) & 0x00FF_FFFF).max(1)
        } else {
            0
        }
    }

    pub fn set_voice_trans_busy(&mut self, ch: usize, b: bool) {
        self.voice_trans_busy[ch & 1] = b;
    }

    // ------------------------------------------------------------- generation

    fn queue_trans_event(&mut self, core: usize) {
        let h = self.trans_handlers[core & 1];
        if h.function != 0 {
            self.events.push(SpuEvent { function: h.function, gp: h.gp, a0: core as u32, a1: h.arg, delay_value: 32 });
        }
    }

    fn adma_fetch(&mut self, core: usize, mem: &IopMemory) -> (f32, f32) {
        // Block of 0x400 B: 256 L samples (0x200 B) then 256 R (0x200 B).
        let (running, addr, size, pos) = {
            let a = &self.cores[core].adma;
            (a.running, a.addr, a.size, a.pos)
        };
        if !running || size < 0x400 {
            return (0.0, 0.0);
        }
        let block = pos & !0x3FF;
        let n = (pos & 0x3FF) / 2; // sample index in the block (0..256) via an internal counter
        let _ = n;
        // We track a sample counter in `pos`: pos advances by 4 per stereo sample.
        let s = (pos - block) / 4;
        let l = mem.read16(addr.wrapping_add(block + s * 2)) as i16 as f32 / 32768.0;
        let r = mem.read16(addr.wrapping_add(block + 0x200 + s * 2)) as i16 as f32 / 32768.0;
        let mut fire_half = false;
        let mut fire_end = false;
        {
            let a = &mut self.cores[core].adma;
            a.pos += 4;
            // pos measures the "consumed" bytes (4 per stereo sample);
            // an IOP block of 0x400 B = 256 samples = 0x400 of pos.
            if a.pos >= size / 2 && !a.half_sent {
                a.half_sent = true;
                fire_half = true;
            }
            if a.pos >= size {
                fire_end = true;
                a.half_sent = false;
                if a.looping {
                    a.pos = 0;
                } else {
                    a.running = false;
                }
            }
        }
        if fire_half || fire_end {
            self.queue_trans_event(core);
        }
        (l, r)
    }

    /// Advances the SPU2 by `cycles` IOP cycles.
    pub fn advance_cycles(&mut self, cycles: u64, mem: &IopMemory) {
        self.cycles_advances += cycles;
        self.cycle_carry += cycles;
        let n = self.cycle_carry / CYCLES_PER_SAMPLE;
        self.cycle_carry %= CYCLES_PER_SAMPLE;
        for _ in 0..n {
            self.step_sample(mem);
        }
    }

    fn step_sample(&mut self, mem: &IopMemory) {
        let mut ext = (0.0f32, 0.0f32);
        for ci in 0..2 {
            let (min_l, min_r) = self.adma_fetch(ci, mem);
            let ram = &self.ram;
            let c = &mut self.cores[ci];
            let mut dry_l = 0.0f32;
            let mut dry_r = 0.0f32;
            let mut endx = false;
            let mut rest = c.actives;
            while rest != 0 {
                let i = rest.trailing_zeros() as usize;
                rest &= rest - 1;
                let v = &mut c.voices[i];
                let s = v.sample(ram, &mut endx);
                if !v.active {
                    c.actives &= !(1 << i);
                }
                if endx {
                    c.endx |= 1 << i;
                    endx = false;
                }
                if c.vmixl & (1 << i) != 0 {
                    dry_l += s * v.gain[0];
                }
                if c.vmixr & (1 << i) != 0 {
                    dry_r += s * v.gain[1];
                }
            }
            let mut l = 0.0f32;
            let mut r = 0.0f32;
            if c.mmix & 0x800 != 0 {
                l += dry_l;
            }
            if c.mmix & 0x400 != 0 {
                r += dry_r;
            }
            if c.mmix & 0x80 != 0 {
                l += min_l * c.gains[4];
            }
            if c.mmix & 0x40 != 0 {
                r += min_r * c.gains[5];
            }
            if ci == 1 {
                if c.mmix & 0x8 != 0 {
                    l += ext.0 * c.gains[2];
                }
                if c.mmix & 0x4 != 0 {
                    r += ext.1 * c.gains[3];
                }
            }
            let (ml, mr) = (c.gains[0], c.gains[1]);
            c.out_l = if c.muted { 0.0 } else { l * ml };
            c.out_r = if c.muted { 0.0 } else { r * mr };
            if ci == 0 {
                ext = (c.out_l, c.out_r);
            }
        }
        let (mut fl, mut fr) = (self.cores[1].out_l, self.cores[1].out_r);
        if self.lax {
            fl += self.cores[0].out_l;
            fr += self.cores[0].out_r;
        }
        self.out.push((fl * 32767.0).clamp(-32768.0, 32767.0) as i16);
        self.out.push((fr * 32767.0).clamp(-32768.0, 32767.0) as i16);
        if self.out.len() > 48_000 * 2 * 4 {
            // Safeguard: nobody drains.
            let drop = self.out.len() - 48_000 * 2;
            self.out.drain(..drop);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::audio::{encode_block, FLAG_LOOP_END};

    #[test]
    fn voice_plays_and_stops_without_loop() {
        let mut spu = Spu2::new();
        let mem = IopMemory::new();
        let pcm = [8000i16; SAMPLES_PER_BLOCK];
        let blk = encode_block(&pcm, 0);
        let mut end = encode_block(&pcm, 0);
        end[1] = 0x01; // end without repetition
        let _ = FLAG_LOOP_END;
        spu.write_ram(0x5000, &blk);
        spu.write_ram(0x5010, &end);
        spu.set_param(0x0380 * 0 + (P_ADSR1 << 8) | 0, 0x00FF); // fast attack
        spu.set_param((P_ADSR2 << 8) | 0, 0x0000);
        spu.set_param((P_VOLL << 8) | 0, 0x3FFF);
        spu.set_param((P_VOLR << 8) | 0, 0x3FFF);
        spu.set_param((P_PITCH << 8) | 0, 0x1000);
        spu.set_param((C_MVOLL << 8) | 0x80, 0x3FFF);
        spu.set_param((C_MVOLR << 8) | 0x80, 0x3FFF);
        spu.set_param((C_MVOLL << 8) | 0x80 | 1, 0x3FFF);
        spu.set_param((C_MVOLR << 8) | 0x80 | 1, 0x3FFF);
        spu.set_param((C_AVOLL << 8) | 0x80 | 1, 0x3FFF);
        spu.set_param((C_AVOLR << 8) | 0x80 | 1, 0x3FFF);
        spu.set_addr((A_SSA << 8) | 0x40, 0x5000);
        spu.set_switch((S_VMIXL << 8) | 0, 1);
        spu.set_switch((S_VMIXR << 8) | 0, 1);
        spu.set_switch((S_KON << 8) | 0, 1);
        assert_eq!(spu.get_switch((S_KOFF << 8) | 0) & 1, 1);
        spu.advance_cycles(CYCLES_PER_SAMPLE * 200, &mem);
        let out = spu.drain_output();
        assert_eq!(out.len(), 400);
        assert!(out.iter().any(|&s| s != 0));
        // Source at 8000/32768: the output must not saturate (bug fixed:
        // non-normalized voice sample -> ±32767 permanent).
        let pic = out.iter().map(|&s| (s as i32).abs()).max().unwrap_or(0);
        assert!(pic > 0 && pic < 9000, "output peak {pic}"); // volumes 0x3FFF = gain 1
        // 56 source samples at native pitch: the voice stops.
        assert_eq!(spu.get_switch((S_KOFF << 8) | 0) & 1, 0);
        assert_eq!(spu.get_switch((S_ENDX << 8) | 0) & 1, 1);
    }

    #[test]
    fn stream_status_half_give_read_back() {
        // Buffer of 0x800 B: 512 samples, half 0 then half 1, looping.
        let mut spu = Spu2::new();
        let mem = IopMemory::new();
        assert_eq!(spu.block_trans_status(1), 0);
        spu.start_block_trans(1, 0x7000, 0x800, true);
        let mut views = Vec::new();
        for _ in 0..4 {
            views.push(spu.block_trans_status(1) >> 24);
            spu.advance_cycles(CYCLES_PER_SAMPLE * 256, &mem);
        }
        assert_eq!(views, [0, 1, 0, 1]);
        spu.stop_block_trans(1);
        assert_eq!(spu.block_trans_status(1), 0);
    }

    #[test]
    fn input_a_core0_to_core1() {
        // A voice of core 0 must reach the final output (core 1) through input A
        // (AVOL of core 1). Without AVOL, nothing must come out; with AVOL, the sound must pass.
        let mut pic = [0i32; 2];
        for (i, avol) in [0u32, 0x3FFF].into_iter().enumerate() {
            let mut spu = Spu2::new();
            let mem = IopMemory::new();
            let pcm = [8000i16; SAMPLES_PER_BLOCK];
            spu.write_ram(0x5000, &encode_block(&pcm, 0));
            spu.set_param((P_ADSR1 << 8) | 0, 0x00FF);
            spu.set_param((P_ADSR2 << 8) | 0, 0x0000);
            spu.set_param((P_VOLL << 8) | 0, 0x3FFF);
            spu.set_param((P_VOLR << 8) | 0, 0x3FFF);
            spu.set_param((P_PITCH << 8) | 0, 0x1000);
            spu.set_param((C_MVOLL << 8) | 0x80, 0x3FFF);
            spu.set_param((C_MVOLR << 8) | 0x80, 0x3FFF);
            spu.set_param((C_MVOLL << 8) | 0x80 | 1, 0x3FFF);
            spu.set_param((C_MVOLR << 8) | 0x80 | 1, 0x3FFF);
            spu.set_param((C_AVOLL << 8) | 0x80 | 1, avol);
            spu.set_param((C_AVOLR << 8) | 0x80 | 1, avol);
            spu.set_addr((A_SSA << 8) | 0x40, 0x5000);
            spu.set_switch((S_VMIXL << 8) | 0, 1);
            spu.set_switch((S_VMIXR << 8) | 0, 1);
            spu.set_switch((S_KON << 8) | 0, 1);
            spu.advance_cycles(CYCLES_PER_SAMPLE * 200, &mem);
            pic[i] = spu.drain_output().iter().map(|&s| (s as i32).abs()).max().unwrap_or(0);
        }
        assert_eq!(pic[0], 0, "without AVOL, core 0 must not reach the output");
        assert!(pic[1] > 1000, "input A: output peak {}", pic[1]);
    }
}

// ------------------------------------------------------------ SPU2 snapshot
// "SPU2" block of the .ffxsnap: SPU2 RAM (2 MiB), cores, voices (including the
// decoded ADPCM buffer and the filter state), interrupt handlers, counters. The
// event queues and the output buffer are not saved.

fn phase_code(p: Phase) -> u8 {
    match p {
        Phase::Off => 0,
        Phase::Attack => 1,
        Phase::Decay => 2,
        Phase::Sustain => 3,
        Phase::Release => 4,
    }
}

fn phase_from(c: u8) -> std::io::Result<Phase> {
    Ok(match c {
        0 => Phase::Off,
        1 => Phase::Attack,
        2 => Phase::Decay,
        3 => Phase::Sustain,
        4 => Phase::Release,
        _ => return Err(std::io::Error::new(std::io::ErrorKind::InvalidData, "unknown SPU2 phase")),
    })
}

impl Spu2 {
    pub fn snap_write(&self, w: &mut crate::snapshot::W) {
        w.blob(&self.ram);
        for c in self.cores.iter() {
            w.usize(c.voices.len());
            for v in c.voices.iter() {
                w.u16(v.voll);
                w.u16(v.volr);
                w.u16(v.pitch);
                w.u16(v.adsr1);
                w.u16(v.adsr2);
                w.u32(v.ssa);
                w.u32(v.loop_start);
                w.u32(v.nax);
                w.bool(v.active);
                w.u8(phase_code(v.phase));
                w.i32(v.env);
                w.i32(v.env_counter);
                w.u32(v.counter);
                for s in v.buf.iter() {
                    w.u16(*s as u16);
                }
                w.usize(v.idx);
                w.i32(v.last);
                w.i32(v.cur);
                w.u16(v.vag.s1 as u16);
                w.u16(v.vag.s2 as u16);
                w.u8(v.flags);
            }
            for x in [c.mmix, c.mvoll, c.mvolr, c.avoll, c.avolr, c.bvoll, c.bvolr] {
                w.u16(x);
            }
            w.u32(c.vmixl);
            w.u32(c.vmixr);
            w.u32(c.endx);
            w.u32(c.attr);
            w.bool(c.muted);
            w.u32(c.adma.addr);
            w.u32(c.adma.size);
            w.u32(c.adma.pos);
            w.bool(c.adma.looping);
            w.bool(c.adma.running);
            w.bool(c.adma.half_sent);
            w.u32(c.adma.handler_fn);
            for x in [c.in_l, c.in_r, c.out_l, c.out_r] {
                w.f32(x);
            }
            let mut ps: Vec<(u32, u32)> = c.params.iter().map(|(k, v)| (*k, *v)).collect();
            ps.sort();
            w.usize(ps.len());
            for (k, v) in ps {
                w.u32(k);
                w.u32(v);
            }
        }
        for h in self.trans_handlers.iter().chain(std::iter::once(&self.spu2_handler)) {
            w.u32(h.function);
            w.u32(h.gp);
            w.u32(h.arg);
        }
        w.u64(self.cycle_carry);
        w.u64(self.stat_kon);
        w.u64(self.stat_trans_bytes);
        w.bool(self.voice_trans_busy[0]);
        w.bool(self.voice_trans_busy[1]);
    }

    pub fn snap_read(&mut self, r: &mut crate::snapshot::R) -> std::io::Result<()> {
        let ram = r.blob()?;
        if ram.len() != SPU_RAM_SIZE {
            return Err(std::io::Error::new(std::io::ErrorKind::InvalidData, "SPU2 RAM: unexpected size"));
        }
        self.ram.copy_from_slice(ram);
        for ci in 0..2 {
            let nv = r.usize()?;
            if nv != VOICES {
                return Err(std::io::Error::new(std::io::ErrorKind::InvalidData, "unexpected SPU2 voice count"));
            }
            let mut voices = Vec::with_capacity(nv);
            for _ in 0..nv {
                let mut v = Voice::default();
                v.voll = r.u16()?;
                v.volr = r.u16()?;
                v.gain = [fixed_vol(v.voll), fixed_vol(v.volr)];
                v.pitch = r.u16()?;
                v.adsr1 = r.u16()?;
                v.adsr2 = r.u16()?;
                v.ssa = r.u32()?;
                v.loop_start = r.u32()?;
                v.nax = r.u32()?;
                v.active = r.bool()?;
                v.phase = phase_from(r.u8()?)?;
                v.env = r.i32()?;
                v.env_counter = r.i32()?;
                v.counter = r.u32()?;
                for s in v.buf.iter_mut() {
                    *s = r.u16()? as i16;
                }
                v.idx = r.usize()?;
                v.last = r.i32()?;
                v.cur = r.i32()?;
                v.vag.s1 = r.u16()? as i16;
                v.vag.s2 = r.u16()? as i16;
                v.flags = r.u8()?;
                voices.push(v);
            }
            let c = &mut self.cores[ci];
            c.actives = (0..VOICES).filter(|&i| voices[i].active).fold(0, |m, i| m | 1 << i);
            c.voices = voices;
            c.mmix = r.u16()?;
            c.mvoll = r.u16()?;
            c.mvolr = r.u16()?;
            c.avoll = r.u16()?;
            c.avolr = r.u16()?;
            c.bvoll = r.u16()?;
            c.bvolr = r.u16()?;
            c.maj_gains();
            c.vmixl = r.u32()?;
            c.vmixr = r.u32()?;
            c.endx = r.u32()?;
            c.attr = r.u32()?;
            c.muted = r.bool()?;
            c.adma = Adma {
                addr: r.u32()?,
                size: r.u32()?,
                pos: r.u32()?,
                looping: r.bool()?,
                running: r.bool()?,
                half_sent: r.bool()?,
                handler_fn: r.u32()?,
            };
            c.in_l = r.f32()?;
            c.in_r = r.f32()?;
            c.out_l = r.f32()?;
            c.out_r = r.f32()?;
            let np = r.usize()?;
            c.params.clear();
            for _ in 0..np {
                let k = r.u32()?;
                let v = r.u32()?;
                c.params.insert(k, v);
            }
        }
        for h in self.trans_handlers.iter_mut() {
            *h = IntrHandler { function: r.u32()?, gp: r.u32()?, arg: r.u32()? };
        }
        self.spu2_handler = IntrHandler { function: r.u32()?, gp: r.u32()?, arg: r.u32()? };
        self.cycle_carry = r.u64()?;
        self.stat_kon = r.u64()?;
        self.stat_trans_bytes = r.u64()?;
        self.voice_trans_busy = [r.bool()?, r.bool()?];
        self.events.clear();
        self.out.clear();
        Ok(())
    }
}
