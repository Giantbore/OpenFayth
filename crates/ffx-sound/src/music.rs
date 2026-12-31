//! Music: loading of the tracks, playback, stop, volumes, tempo and
//! transposition (func_008214 to func_009298).

use crate::state::*;
use crate::driver::Driver;

impl Driver {
    /// Block of 128 tracks that no sequence uses.
    fn free_block(&self) -> Option<RefTrack> {
        (0..BLOCKS_COUNT).map(|b| (TRACK_MUSIC + b * PER_MUSIC) as RefTrack).find(|&b| {
            !self.seq.iter().enumerate().any(|(s, q)| s != 2 && q.heap_value != 0 && q.base == b)
        })
    }

    /// func_008214: installs the tracks of a music (header "BGM " at the address `h`).
    fn music_install(&mut self, h: u32, bank: u32, ident: i32, jump_value: i32) {
        let id_bank = i32::from(self.m16(h + 6) as i16);
        if self.header_bank(id_bank) == 0 {
            return;
        }
        self.seq[0].ident = ident;
        let guard_value = usize::try_from(ident).ok().filter(|&i| i < 256).map_or(0, |i| {
            std::mem::take(&mut self.resumes[i])
        });
        self.measurements_a_skip = if guard_value != 0 { guard_value } else { jump_value };
        let s = if self.measurements_a_skip != 0 { 3 } else { 0 };
        let count_value = self.m8(h + 8).clamp(1, 127);
        let slow = self.m32(h + 0x14) & 0x10000 != 0;
        let old_data = std::mem::take(&mut self.seq[s].heap_value);
        self.free_heap(old_data);
        let Some(base) = self.free_block() else { return self.error_value(12) };
        let heap_value = self.heap_allocate(u32::from(count_value) * 0x13C);
        if heap_value == 0 {
            return self.error_value(12);
        }
        (self.seq[s].base, self.seq[s].heap_value, self.seq[s].count_value) = (base, heap_value, count_value);
        let prof = self.m16(h + 0xA) as i16;
        if prof != 0 {
            self.seq[s].reverb.val = i32::from(prof) << 4;
        }
        self.seq[s].reverb.step = 0;
        self.seq[s].reverb.rest = 0;
        self.flags_value |= 4;
        let pause = self.seq[s].flags_value & 0x10;
        let mut p = h + 32;
        for i in 0..usize::from(count_value) {
            let length_value = self.m32(p);
            p += 4;
            let k = usize::from(base) + i;
            let voice_value = (i as u8).wrapping_sub(1);
            let mut t = Track {
                voice_value,
                ident: 0,
                state_value: if slow { 16 } else { 0 },
                bank,
                pos: p,
                dv: if i == 0 { 16 } else { 0 },
                general: Ramp { val: 0x7F000, step: 0, rest: 0 },
                pan: Ramp { val: 0x80000, step: 0, rest: 0 },
                vol: Ramp { val: 0x03FF_F000, step: 0, rest: 0 },
                expr: Ramp { val: 0x03FF_F000, step: 0, rest: 0 },
                bend_span: 2,
                dp: u32::from(!slow) << 21,
                last_note: -1,
                adsr: [0xFF; 8],
                ..Track::default()
            };
            p = p.wrapping_add(length_value);
            t.dv |= 0xC00;
            if voice_value != 255 {
                let mute = if voice_value < 24 {
                    self.mute_value[0] & (1 << voice_value)
                } else {
                    self.mute_value[1].checked_shr(u32::from(voice_value - 24)).unwrap_or(0) & 1
                };
                if mute != 0 {
                    t.dv |= 0x20;
                }
                if pause != 0 {
                    t.dv |= 8;
                }
            }
            self.tracks[k] = t;
            self.tracks[k].wait_value = self.variable(k as RefTrack) as i32 + 1;
        }
        let volume = (self.m8(h + 12) & 0x7F) as i8;
        let q = &mut self.seq[s];
        q.bank = id_bank;
        q.tics = 1;
        q.reserved = 0;
        q.word380 = 0;
        q.actives = i16::from(count_value);
        q.volume = volume;
        q.tempo.val = 4096;
        q.position = [1, -1, 10000, 0];
        q.acc_tempo = 1;
        q.errors_value = 0;
        q.flags_value = pause | if slow { 0x40000 } else { 0 };
        self.lru_bank(2, id_bank);
        self.music_lru(2, ident);
        if self.measurements_a_skip != 0 {
            self.jump_request = true;
        }
        self.clear_busy(16);
    }

    /// func_008824: changes the reverb mode if needed, then installs.
    fn music_launch(&mut self, h: u32, bank: u32, ident: i32, jump_value: i32) {
        self.clear_error(12);
        let mode = self.m8(h + 9);
        if self.mode_reverb != i32::from(mode) {
            self.rule_reverb(mode);
            if self.options & 0x100 == 0 {
                self.spu.cores.iter_mut().for_each(|c| c.active_effects = true);
            }
        }
        self.music_install(h, bank, ident, jump_value);
    }

    /// func_008D48: plays a music already in memory; false if it or its bank is missing.
    pub(crate) fn music_play(&mut self, ident: i32, jump_value: i32) -> bool {
        self.finish_jump();
        let Some(h) = self.musics.iter().find(|m| m.ident == ident && m.data_value != 0).map(|m| m.data_value) else {
            return false;
        };
        self.music_lru(2, ident);
        let id_bank = i32::from(self.m16(h + 6) as i16);
        let bank = self.header_bank(id_bank);
        if bank == 0 {
            return false;
        }
        if self.seq[0].ident != -1 {
            self.music_stop(self.seq[0].ident);
        }
        self.seq[0].ident = ident;
        self.seq[0].flags_value &= !0x10000;
        self.music_launch(h, bank, ident, jump_value);
        true
    }

    /// func_008AC4 (-1 = all).
    pub(crate) fn music_stop(&mut self, ident: i32) {
        self.finish_jump();
        for s in 0..2 {
            if ident != -1 && self.seq[s].ident != ident {
                continue;
            }
            let old_data = self.seq[s].ident;
            self.seq[s].errors_value = 0;
            self.seq[s].ident = -1;
            if self.seq[s].actives != 0 {
                self.release_voice(s, true);
                let base = usize::from(self.seq[s].base);
                for k in base..base + usize::from(self.seq[s].count_value) {
                    if self.tracks[k].pos != 0 {
                        Driver::file_remove(&mut self.file, k as RefTrack);
                        self.tracks[k].pos = 0;
                    }
                }
                self.seq[s].actives = 0;
                self.seq[s].count_value = 0;
                let heap_value = std::mem::take(&mut self.seq[s].heap_value);
                self.free_heap(heap_value);
                if self.seq[s].flags_value & 0x20000 == 0 {
                    let b = self.seq[s].bank;
                    self.lru_bank(4, b);
                }
                self.music_lru(1, old_data);
            }
        }
        if self.seq[0].ident < 0 && self.seq[1].ident >= 0 {
            self.seq.swap(0, 1);
        }
    }

    /// Music sequences targeted by an identifier (-1 = all, or free sequence).
    fn musics_aimed(&self, ident: i32) -> impl Iterator<Item = usize> {
        let v: [bool; 2] =
            std::array::from_fn(|s| ident == -1 || ident == self.seq[s].ident || self.seq[s].ident < 0);
        (0..2).filter(move |&s| v[s])
    }

    fn volume_20_12(vol: i32) -> i32 {
        if vol != 0 { (((vol + 1) << 2) - 1) << 12 } else { 0 }
    }

    /// func_008E60.
    pub(crate) fn music_volume(&mut self, ident: i32, vol: i32) {
        for s in self.musics_aimed(ident) {
            self.seq[s].vol.val = Self::volume_20_12(vol);
            self.seq[s].vol.rest = 0;
            if self.seq[s].actives != 0 {
                let base = usize::from(self.seq[s].base);
                for k in base..base + usize::from(self.seq[s].count_value) {
                    if self.tracks[k].pos != 0 {
                        self.dirty_voice(k as RefTrack, 2);
                    }
                }
            }
        }
    }

    /// func_008F64.
    pub(crate) fn music_volume_fade(&mut self, ident: i32, duration: i32, vol: i32) {
        let target_value = Self::volume_20_12(vol) | 0x800;
        let duration = self.en_tics(duration).max(1);
        for s in self.musics_aimed(ident) {
            let r = &mut self.seq[s].vol;
            r.step = target_value.wrapping_sub(r.val) / duration;
            r.rest = duration;
        }
    }

    /// func_009040: fade down to silence, then stop.
    pub(crate) fn music_off(&mut self, ident: i32, duration: i32) {
        let duration = self.en_tics(duration).max(1);
        for s in self.musics_aimed(ident) {
            let q = &mut self.seq[s];
            q.vol.step = 0x800i32.wrapping_sub(q.vol.val) / duration;
            q.vol.rest = duration;
            if q.actives != 0 {
                q.flags_value |= 0x10000;
            }
        }
    }

    fn tempo_20_12(v: i32) -> i32 {
        let mut v = v << 8;
        if v > 0 {
            v += 255;
        }
        v << 12
    }

    /// func_009120 and func_009148.
    pub(crate) fn tempo_rule(&mut self, duration: i32, target_value: i32) {
        if duration == 0 {
            self.tempo.val = Self::tempo_20_12(target_value);
            self.tempo.rest = 0;
        } else {
            let val = Self::tempo_20_12(target_value) | 0x800;
            let duration = self.en_tics(duration).max(1);
            self.tempo.step = val.wrapping_sub(self.tempo.val) / duration;
            self.tempo.rest = duration;
        }
    }

    /// func_0091E4.
    pub(crate) fn transpose(&mut self, v: i32) {
        self.transp.val = v << 12;
        self.transp.rest = 0;
        self.recompute_transposed();
    }

    pub(crate) fn recompute_transposed(&mut self) {
        for i in 0..VOICE_COUNT {
            let v = self.voice_value[i];
            let Some(p) = v.track else { continue };
            if v.state_value & 3 == 0 && v.ton != 0 {
                let t = self.tracks[usize::from(p)];
                let end_value = i32::from(t.mismatch) + i32::from(t.bend);
                let e = self.ton(v.ton).height_value;
                self.voice_value[i].height_value = self.height_value(v.note.wrapping_add(self.transp.val), end_value, e, t.height_end);
                self.voice_value[i].dirty |= 1;
            }
        }
    }

    /// func_009298.
    pub(crate) fn transpose_fade(&mut self, duration: i32, target_value: i32) {
        let val = (target_value << 12) | 0x800;
        let duration = self.en_tics(duration).max(1);
        self.transp.step = val.wrapping_sub(self.transp.val) / duration;
        self.transp.rest = duration;
    }
}
