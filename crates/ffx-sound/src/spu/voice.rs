//! One voice: ADPCM playback, pitch (linear interpolation), envelope.

use super::adpcm::{decode, PER_BLOCK};
use super::{BLOCK, RAM_SIZE_VALUE};
use crate::reader::{state_fields, State, Reader};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Phase {
    #[default]
    Stop,
    Attack,
    Decline,
    Hold,
    Release,
}

impl Phase {
    pub fn de_code(c: u8) -> Phase {
        match c {
            1 => Phase::Attack,
            2 => Phase::Decline,
            3 => Phase::Hold,
            4 => Phase::Release,
            _ => Phase::Stop,
        }
    }
}

impl State for Phase {
    fn write_value(&self, w: &mut Vec<u8>) {
        (*self as u8).write_value(w);
    }
    fn read_value(&mut self, r: &mut Reader) {
        let mut c = 0u8;
        c.read_value(r);
        *self = Phase::de_code(c);
    }
}

#[derive(Clone, Copy, Debug)]
pub struct VoiceSpu {
    pub vol: [u16; 2],
    pub height_value: u16,
    pub adsr1: u16,
    pub adsr2: u16,
    pub ssa: u32,
    pub lsax: u32,
    pub nax: u32,
    pub active: bool,
    pub phase: Phase,
    pub env: i32,
    pub env_count: i32,
    pub counter: u32,
    pub buffer_value: [i16; PER_BLOCK],
    pub idx: usize,
    pub prec: i32,
    pub short_value: i32,
    pub hist: [i16; 2],
    pub flags_value: u8,
}

impl Default for VoiceSpu {
    fn default() -> Self {
        VoiceSpu {
            vol: [0; 2],
            height_value: 0x1000,
            adsr1: 0,
            adsr2: 0,
            ssa: 0,
            lsax: 0,
            nax: 0,
            active: false,
            phase: Phase::Stop,
            env: 0,
            env_count: 1,
            counter: 0,
            buffer_value: [0; PER_BLOCK],
            idx: PER_BLOCK,
            prec: 0,
            short_value: 0,
            hist: [0; 2],
            flags_value: 0,
        }
    }
}
state_fields!(VoiceSpu: vol, height_value, adsr1, adsr2, ssa, lsax, nax, active, phase, env, env_count,
    counter, buffer_value, idx, prec, short_value, hist, flags_value);

impl VoiceSpu {
    fn charge(&mut self, ram: &[u8]) {
        let a = self.nax as usize & (RAM_SIZE_VALUE - 1) & !0xF;
        self.flags_value = decode(&ram[a..a + 16], &mut self.hist, &mut self.buffer_value);
        self.idx = 0;
        if self.flags_value & 4 != 0 {
            self.lsax = a as u32;
        }
    }

    pub fn key_on(&mut self, ram: &[u8]) {
        // The loop address is left alone: the game writes it before the note, and many of its
        // samples hold no loop start mark (the piano then replayed whole notes).
        self.nax = self.ssa;
        self.hist = [0; 2];
        self.counter = 0;
        self.prec = 0;
        self.short_value = 0;
        self.env = 0;
        self.env_count = 1;
        self.phase = Phase::Attack;
        self.active = true;
        self.charge(ram);
    }

    pub fn key_off(&mut self) {
        if self.active {
            self.phase = Phase::Release;
            self.env_count = 1;
        }
    }

    /// Next source sample; `true` if a loop end was crossed.
    fn advance_value(&mut self, ram: &[u8]) -> bool {
        let mut end_value = false;
        self.prec = self.short_value;
        if self.idx >= PER_BLOCK {
            if self.flags_value & 1 != 0 {
                end_value = true;
                if self.flags_value & 2 != 0 {
                    self.nax = self.lsax;
                } else {
                    self.active = false;
                    self.phase = Phase::Stop;
                    self.env = 0;
                    self.short_value = 0;
                    return true;
                }
            } else {
                self.nax = (self.nax + 16) & (RAM_SIZE_VALUE as u32 - 1);
            }
            self.charge(ram);
        }
        self.short_value = i32::from(self.buffer_value[self.idx]);
        self.idx += 1;
        end_value
    }

    fn envelope(&mut self) {
        self.env_count -= 1;
        if self.env_count > 0 {
            return;
        }
        let (dec, step, expo, lower_value) = match self.phase {
            Phase::Stop => return,
            Phase::Attack => {
                let t = u32::from((self.adsr1 >> 8) & 0x7F);
                (t >> 2, 7 - (t & 3) as i32, self.adsr1 & 0x8000 != 0, false)
            }
            Phase::Decline => (u32::from((self.adsr1 >> 4) & 0xF), -8, true, true),
            Phase::Hold => {
                let t = u32::from((self.adsr2 >> 6) & 0x7F);
                let lower_value = self.adsr2 & 0x4000 != 0;
                let p = (t & 3) as i32;
                (t >> 2, if lower_value { -8 + p } else { 7 - p }, self.adsr2 & 0x8000 != 0, lower_value)
            }
            Phase::Release => (u32::from(self.adsr2 & 0x1F), -8, self.adsr2 & 0x20 != 0, true),
        };
        let mut cycles = 1i32 << dec.saturating_sub(11).min(20);
        let mut s = step << 11u32.saturating_sub(dec).min(20);
        if expo && !lower_value && self.env > 0x6000 {
            cycles = cycles.saturating_mul(4);
        }
        if expo && lower_value {
            s = ((i64::from(s) * i64::from(self.env)) >> 15) as i32;
        }
        self.env_count = cycles.max(1);
        self.env = (self.env + s).clamp(0, 0x7FFF);
        match self.phase {
            Phase::Attack if self.env >= 0x7FFF => self.phase = Phase::Decline,
            Phase::Decline if self.env <= (i32::from(self.adsr1 & 0xF) + 1) * 0x800 => self.phase = Phase::Hold,
            Phase::Release if self.env <= 0 => {
                self.phase = Phase::Stop;
                self.active = false;
            }
            _ => {}
        }
    }

    /// Adds the samples (after envelope) into `out` (set to zero by the caller).
    /// `modul`: output of the previous voice (pitch modulation); `noise`: noise source.
    /// Returns `true` if the end of a sound was crossed (ENDX).
    pub fn render(&mut self, ram: &[u8], modul: Option<&[i32; BLOCK]>, noise: Option<&[i32; BLOCK]>, out: &mut [i32]) -> bool {
        let mut end_value = false;
        for (k, o) in out.iter_mut().enumerate() {
            let mut step = u32::from(self.height_value).min(0x3FFF);
            if let Some(m) = modul {
                step = ((i64::from(step) * i64::from(m[k] + 0x8000)) >> 15).clamp(0, 0x3FFF) as u32;
            }
            self.counter += step;
            while self.counter >= 0x1000 && self.active {
                self.counter -= 0x1000;
                end_value |= self.advance_value(ram);
            }
            if !self.active {
                break;
            }
            let s = match noise {
                Some(b) => b[k],
                None => self.prec + (((self.short_value - self.prec) * self.counter as i32) >> 12),
            };
            self.envelope();
            *o = (s * self.env) >> 15;
        }
        end_value
    }
}
