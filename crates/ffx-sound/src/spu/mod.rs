//! Native mixer: 2 cores x 24 voices, 2 MB sound memory, ADPCM, pitch,
//! ADSR envelope, volumes, noise, pitch modulation, looped PCM input
//! (movie sound) and optional reverb. Integers only.
//!
//! Reference: the emulation `ps2-rt/src/iop/spu2.rs` (linear interpolation,
//! same envelope steps). In `Volumes::Reference` the output must follow it
//! to rounding; `Volumes::Hardware` reads the volumes as the chip does.

pub mod adpcm;
pub mod reverb;
pub mod voice;

use crate::reader::{state_fields, State, Reader};
pub use reverb::{Preset, Reverb};
pub use voice::{Phase, VoiceSpu};

pub const RAM_SIZE_VALUE: usize = 2 * 1024 * 1024;
pub const VOICE_PER_CORE: usize = 24;
/// Largest block mixed at once (one tick of 240 Hz at 48 kHz).
pub const BLOCK: usize = 200;

/// Reading of the volume registers.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Volumes {
    /// As the old emulation: 0x3FFF and above = full, never negative. WRONG, for the comparisons only:
    /// the driver writes negative volumes (0x7FF8 = -8, almost mute) which came out at full volume.
    #[default]
    Reference,
    /// As the chip: voice/general on 15 signed bits, inputs on 16 signed bits.
    Hardware,
}

impl Volumes {
    /// Q15 gain of a voice or general volume.
    fn voice_value(self, r: u16) -> i32 {
        match self {
            _ if r & 0x8000 != 0 => 0x8000, // sweep: approximated as full volume
            Volumes::Reference => (i32::from(r.min(0x3FFF)) * 0x8000) / 0x3FFF,
            Volumes::Hardware => i32::from((r << 1) as i16),
        }
    }
    /// Q15 gain of an input volume (AVOL, BVOL, EVOL).
    fn input(self, r: u16) -> i32 {
        match self {
            Volumes::Reference => self.voice_value(r),
            Volumes::Hardware => i32::from(r as i16),
        }
    }
}

/// Looped PCM input read in IOP memory (blocks of 0x400 bytes: 256 L then 256 R).
#[derive(Clone, Copy, Debug, Default)]
pub struct Adma {
    pub address_value: u32,
    pub size_value: u32,
    pub pos: u32,
    pub loop_value: bool,
    pub active_value: bool,
    pub half_signaled: bool,
}
state_fields!(Adma: address_value, size_value, pos, loop_value, active_value, half_signaled);

#[derive(Clone, Debug)]
pub struct Core {
    pub voice_value: [VoiceSpu; VOICE_PER_CORE],
    pub mmix: u16,
    /// Raw volumes: general, input A (previous core), input B (ADMA), effect return.
    pub mvol: [u16; 2],
    pub avol: [u16; 2],
    pub bvol: [u16; 2],
    pub evol: [u16; 2],
    pub vmixl: u32,
    pub vmixr: u32,
    pub vmixel: u32,
    pub vmixer: u32,
    pub pmon: u32,
    pub non: u32,
    pub endx: u32,
    pub active_effects: bool,
    pub clock_noise: u16,
    pub adma: Adma,
    pub reverb: Reverb,
    noise_level: u16,
    noise_count: i32,
}

impl Default for Core {
    fn default() -> Self {
        Core {
            voice_value: [VoiceSpu::default(); VOICE_PER_CORE],
            mmix: 0xFFF,
            mvol: [0; 2],
            avol: [0; 2],
            bvol: [0; 2],
            evol: [0; 2],
            vmixl: 0,
            vmixr: 0,
            vmixel: 0,
            vmixer: 0,
            pmon: 0,
            non: 0,
            endx: 0,
            active_effects: false,
            clock_noise: 0,
            adma: Adma::default(),
            reverb: Reverb::default(),
            noise_level: 1,
            noise_count: 0,
        }
    }
}
state_fields!(Core: voice_value, mmix, mvol, avol, bvol, evol, vmixl, vmixr, vmixel, vmixer, pmon, non, endx,
    active_effects, clock_noise, adma, reverb, noise_level, noise_count);

impl Core {
    /// Noise generator of the chip (shift register), one sample.
    fn noise(&mut self) -> i32 {
        let offset = (self.clock_noise >> 2) & 0xF;
        let step = i32::from(self.clock_noise & 3) + 4;
        self.noise_count -= step;
        if self.noise_count < 0 {
            let n = self.noise_level;
            let bit = ((n >> 15) ^ (n >> 12) ^ (n >> 11) ^ (n >> 10) ^ 1) & 1;
            self.noise_level = (n << 1) | bit;
            self.noise_count += 0x20000 >> offset;
            if self.noise_count < 0 {
                self.noise_count += 0x20000 >> offset;
            }
        }
        i32::from(self.noise_level as i16)
    }
}

pub struct Spu {
    pub ram: Vec<u8>,
    pub cores: [Core; 2],
    pub volumes: Volumes,
    /// Reverb mixed into the output (the emulation ignores it: false by default).
    pub reverberation: bool,
    /// Q15 gain chosen by the player for each voice (music, sound effects, voices); not saved.
    pub gains: [i32; 2 * VOICE_PER_CORE],
    /// Same for the sound of the films.
    pub film_gain: i32,
    /// Voices of the music, one bit each.
    pub music: u64,
    /// Voices that speak, one bit each, and what they said since the last time it was taken (mono, before any volume).
    pub speakers: u64,
    pub speech: Vec<f32>,
    /// The music is mixed apart (see `Driver::music_apart`): `Some(false)` leaves its voices still during this block.
    pub apart: Option<bool>,
    /// Echo of the music mixed apart.
    apart_reverb: [Reverb; 2],
}

impl Default for Spu {
    fn default() -> Self {
        Spu { ram: vec![0; RAM_SIZE_VALUE], cores: Default::default(), volumes: Volumes::Reference, reverberation: false, gains: [0x8000; 2 * VOICE_PER_CORE], film_gain: 0x8000, music: 0, speakers: 0, speech: Vec::new(), apart: None, apart_reverb: Default::default() }
    }
}

impl Spu {
    /// After restoration: the preset is not saved.
    pub(crate) fn reverb_resume(&mut self, presets: &[Option<Preset>; 10], mode: i32) {
        let p = usize::try_from(mode).ok().and_then(|m| presets.get(m)).copied().flatten();
        for c in &mut self.cores {
            if p.is_some() && c.reverb.preset.is_none() {
                c.reverb.rule(p);
            }
        }
    }

    pub fn ram(&self) -> &[u8] {
        &self.ram
    }

    pub fn reset(&mut self) {
        self.cores = Default::default();
    }

    /// Hardware voice 0..47 (0..23: core 0).
    pub fn voice_value(&self, v: usize) -> &VoiceSpu {
        &self.cores[v / 24].voice_value[v % 24]
    }
    pub fn voice_mut(&mut self, v: usize) -> &mut VoiceSpu {
        &mut self.cores[v / 24].voice_value[v % 24]
    }

    pub fn key_on(&mut self, core: usize, mask_value: u32) {
        let c = &mut self.cores[core & 1];
        for i in 0..VOICE_PER_CORE {
            if mask_value & (1 << i) != 0 {
                c.voice_value[i].key_on(&self.ram);
                c.endx &= !(1 << i);
            }
        }
    }

    pub fn key_off(&mut self, core: usize, mask_value: u32) {
        for (i, v) in self.cores[core & 1].voice_value.iter_mut().enumerate() {
            if mask_value & (1 << i) != 0 {
                v.key_off();
            }
        }
    }

    /// Write into sound memory (truncated at the end).
    pub fn write_value(&mut self, address_value: u32, d: &[u8]) {
        let a = address_value as usize & (RAM_SIZE_VALUE - 1);
        let n = d.len().min(RAM_SIZE_VALUE - a);
        self.ram[a..a + n].copy_from_slice(&d[..n]);
    }

    /// Move within the sound memory (defragmentation).
    pub fn move_value(&mut self, de: u32, to_value: u32, n: u32) {
        let (de, to_value) = (de as usize & (RAM_SIZE_VALUE - 1), to_value as usize & (RAM_SIZE_VALUE - 1));
        let n = (n as usize).min(RAM_SIZE_VALUE - de.max(to_value));
        self.ram.copy_within(de..de + n, to_value);
    }

    /// Starts the PCM playback of the core.
    pub fn adma_start(&mut self, core: usize, address_value: u32, size_value: u32, loop_value: bool) {
        self.cores[core & 1].adma = Adma { address_value, size_value, pos: 0, loop_value, active_value: size_value != 0, half_signaled: false };
    }
    pub fn adma_stop(&mut self, core: usize) {
        self.cores[core & 1].adma.active_value = false;
    }
    /// 0 if stopped; otherwise current address (24 bits) and, bit 24, the half being read.
    pub fn adma_state(&self, core: usize) -> u32 {
        let a = &self.cores[core & 1].adma;
        if !a.active_value {
            return 0;
        }
        (u32::from(a.pos >= a.size_value / 2) << 24) | (a.address_value.wrapping_add(a.pos) & 0x00FF_FFFF).max(1)
    }

    /// Mixes `output.len()/2` frames (at most `BLOCK`). `iop`: memory read by the ADMA.
    /// `apart` receives the music alone when `self.apart` says that it plays.
    /// Returns a mask of the cores whose ADMA has crossed a half buffer.
    pub fn blend_value(&mut self, iop: &[u8], output: &mut [i16], apart: &mut [i16]) -> u32 {
        let n = (output.len() / 2).min(BLOCK);
        let mut crossed = 0;
        // Two mixes: the whole sound, then the music when it is apart.
        let mixes = if self.apart == Some(true) { 2 } else { 1 };
        let mut ext = [[[0i32; BLOCK]; 2]; 2];
        let mut prec = [0i32; BLOCK];
        let mut noise = [0i32; BLOCK];
        let vols = self.volumes;
        if self.speech.len() > 48_000 { self.speech.clear(); } // nobody listens
        let said = self.speech.len();
        if self.speakers != 0 { self.speech.resize(said + n, 0.0); }
        for ci in 0..2 {
            let c = &mut self.cores[ci];
            let mut sec = [[[0i32; BLOCK]; 2]; 2];
            let mut eff = [[[0i32; BLOCK]; 2]; 2];
            if c.non != 0 {
                noise[..n].iter_mut().for_each(|b| *b = c.noise());
            }
            for i in 0..VOICE_PER_CORE {
                let bit = 1u32 << i;
                let mut v = c.voice_value[i];
                let music = self.apart.is_some() && self.music >> (ci * VOICE_PER_CORE + i) & 1 != 0;
                if !v.active || music && self.apart == Some(false) {
                    if c.pmon & (bit << 1) != 0 {
                        prec = [0; BLOCK];
                    }
                    continue;
                }
                let g = v.vol.map(|r| times(vols.voice_value(r), self.gains[ci * VOICE_PER_CORE + i]));
                let modul = (c.pmon & bit != 0 && i > 0).then_some(&prec);
                let source = (c.non & bit != 0).then_some(&noise);
                let mut mono = [0i32; BLOCK];
                if v.render(&self.ram, modul, source, &mut mono[..n]) {
                    c.endx |= bit;
                }
                c.voice_value[i] = v;
                if self.speakers >> (ci * VOICE_PER_CORE + i) & 1 != 0 {
                    for (d, s) in self.speech[said..].iter_mut().zip(&mono) { *d += *s as f32; }
                }
                let (sec, eff) = (&mut sec[music as usize], &mut eff[music as usize]);
                let add_value = |bus: &mut [i32; BLOCK], g: i32| {
                    for (d, s) in bus[..n].iter_mut().zip(&mono[..n]) {
                        *d += (s * g) >> 15;
                    }
                };
                if c.vmixl & bit != 0 {
                    add_value(&mut sec[0], g[0]);
                }
                if c.vmixr & bit != 0 {
                    add_value(&mut sec[1], g[1]);
                }
                if self.reverberation && c.vmixel & bit != 0 {
                    add_value(&mut eff[0], g[0]);
                }
                if self.reverberation && c.vmixer & bit != 0 {
                    add_value(&mut eff[1], g[1]);
                }
                prec = mono;
            }
            let bv = [vols.input(c.bvol[0]), vols.input(c.bvol[1])];
            let av = [vols.input(c.avol[0]), vols.input(c.avol[1])];
            let mv = [vols.voice_value(c.mvol[0]), vols.voice_value(c.mvol[1])];
            let ev = [vols.input(c.evol[0]), vols.input(c.evol[1])];
            let adma = read_adma(&mut c.adma, iop, n, &mut crossed, ci);
            let effect = self.reverberation && c.active_effects && c.reverb.preset.is_some();
            for mix in 0..mixes {
            let (sec, eff, ext) = (&sec[mix], &eff[mix], &mut ext[mix]);
            let mut wet = [[0i32; BLOCK]; 2];
            if effect {
                if mix == 0 {
                    c.reverb.process(eff, &mut wet, n);
                } else {
                    let r = &mut self.apart_reverb[ci];
                    if r.preset != c.reverb.preset { r.rule(c.reverb.preset); }
                    r.process(eff, &mut wet, n);
                }
            }
            let mut out = [[0i32; BLOCK]; 2];
            for side_value in 0..2 {
                let (bit_sec, bit_b, bit_a) = if side_value == 0 { (0x800, 0x80, 0x8) } else { (0x400, 0x40, 0x4) };
                for k in 0..n {
                    let mut x = 0i32;
                    if c.mmix & bit_sec != 0 {
                        x += sec[side_value][k];
                    }
                    if mix == 0 && c.mmix & bit_b != 0 {
                        x += times(times(adma[side_value][k], self.film_gain), bv[side_value]);
                    }
                    if ci == 1 && c.mmix & bit_a != 0 {
                        x += times(ext[side_value][k], av[side_value]);
                    }
                    let mut y = times(x, mv[side_value]);
                    if effect {
                        y += times(wet[side_value][k], ev[side_value]);
                    }
                    out[side_value][k] = y;
                }
            }
            if ci == 0 {
                *ext = out;
            } else {
                let output = if mix == 0 { &mut *output } else { &mut *apart };
                for k in 0..n {
                    for side_value in 0..2 {
                        output[2 * k + side_value] = out[side_value][k].clamp(-32768, 32767) as i16;
                    }
                }
            }
            }
        }
        crossed
    }
}

#[inline]
fn times(x: i32, gain: i32) -> i32 {
    ((i64::from(x) * i64::from(gain)) >> 15) as i32
}

fn read_adma(a: &mut Adma, iop: &[u8], n: usize, crossed: &mut u32, ci: usize) -> [[i32; BLOCK]; 2] {
    let mut r = [[0i32; BLOCK]; 2];
    for k in 0..n {
        if !a.active_value || a.size_value < 0x400 {
            break;
        }
        let block_value = a.pos & !0x3FF;
        let s = (a.pos - block_value) / 4;
        for (side_value, dec) in [(0usize, 0u32), (1, 0x200)] {
            let p = a.address_value.wrapping_add(block_value + dec + s * 2) as usize;
            r[side_value][k] = iop.get(p..p + 2).map_or(0, |b| i32::from(i16::from_le_bytes([b[0], b[1]])));
        }
        a.pos += 4;
        if a.pos >= a.size_value / 2 && !a.half_signaled {
            a.half_signaled = true;
            *crossed |= 1 << ci;
        }
        if a.pos >= a.size_value {
            *crossed |= 1 << ci;
            a.half_signaled = false;
            if a.loop_value {
                a.pos = 0;
            } else {
                a.active_value = false;
            }
        }
    }
    r
}

impl State for Spu {
    fn write_value(&self, w: &mut Vec<u8>) {
        w.extend_from_slice(&self.ram);
        self.cores.write_value(w);
        (self.volumes == Volumes::Hardware).write_value(w);
        self.reverberation.write_value(w);
    }
    fn read_value(&mut self, r: &mut Reader) {
        let ram = r.bytes_value(RAM_SIZE_VALUE);
        if ram.len() == RAM_SIZE_VALUE {
            self.ram.copy_from_slice(ram);
        }
        self.cores.read_value(r);
        let mut m = false;
        m.read_value(r);
        self.volumes = if m { Volumes::Hardware } else { Volumes::Reference };
        self.reverberation.read_value(r);
    }
}
