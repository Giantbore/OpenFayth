//! Sequencer: musics (func_00617C, 006530, 000824, 000914, 000BCC) and
//! sound effects (func_006954). A sequence advances by 1 step per 300 tempo units.

use crate::state::*;
use crate::driver::Driver;

impl Driver {
    /// Ticks to wait after an opcode: duration offset and randomness.
    fn delay_value(&mut self, p: RefTrack) -> i32 {
        let mut d = self.variable(p) as i32;
        if d != 0 {
            let t = self.tracks[usize::from(p)];
            d = d.wrapping_add(i32::from(t.gap_duration));
            if d <= 0 {
                d = 1;
            } else if t.dv & 0x20000 != 0 {
                let r = d.wrapping_mul(t.random_duration) >> 8;
                let h = i32::from(self.random_value() as i8);
                d = d.wrapping_add(r.wrapping_mul(h) >> 7).max(1);
            }
        }
        d
    }

    /// Sliding reverb depth and position in the measure.
    fn advance_measurement(&mut self, s: usize, tics: i32) {
        let q = &mut self.seq[s];
        q.position[1] = q.position[1].wrapping_add(tics);
        if q.position[2] > 0 {
            q.position[0] = q.position[0].wrapping_add(q.position[1].div_euclid(q.position[2]));
            q.position[1] = q.position[1].rem_euclid(q.position[2]);
        }
        if q.reverb.advance_value(tics) {
            self.flags_value |= 4;
        }
    }

    /// One pass over the active tracks of a music sequence.
    fn pass_music(&mut self, s: usize, temp: bool, tics: i32) {
        let base = usize::from(self.seq[s].base);
        let mut rest = self.seq[s].actives;
        let mut k = base;
        while rest > 0 && k < base + PER_MUSIC {
            let p = k as RefTrack;
            if self.tracks[k].pos != 0 {
                let wait_value = self.tracks[k].wait_value;
                self.dirty = 0;
                self.maj_dv = false;
                self.tracks[k].wait_value = wait_value.wrapping_sub(tics);
                self.advance_track_music(p, wait_value.min(tics));
                if self.tracks[k].dp & 0x200000 == 0 && self.tracks[k].wait_value == 1 {
                    self.note_end(p, temp);
                }
                self.read_codes(s, p, temp, false);
                if self.maj_dv || self.dirty != 0 {
                    let (bits, mask_value) = (self.dirty, self.tracks[k].dv & !3);
                    for v in self.voice_value.iter_mut().filter(|v| v.track == Some(p)) {
                        v.dirty |= bits;
                        v.dv = (v.dv & 3) | mask_value;
                        self.flags_value |= 1;
                    }
                }
                rest -= 1;
            }
            k += 1;
        }
    }

    /// Executes the due opcodes of a track.
    fn read_codes(&mut self, s: usize, p: RefTrack, temp: bool, sound_effect: bool) {
        let k = usize::from(p);
        // guard bound: a sequence without duration would loop forever
        for _ in 0..4096 {
            if self.tracks[k].pos == 0 || self.tracks[k].wait_value > 0 {
                return;
            }
            if sound_effect {
                self.tracks[k].codes_count = self.tracks[k].codes_count.wrapping_add(1);
            }
            let mut op = self.byte(p);
            if op & 0x80 != 0 {
                op = 0;
                self.error_value(28);
            }
            self.code(op, s, p, temp);
            if self.tracks[k].pos == 0 {
                return;
            }
            let d = self.delay_value(p);
            let a = self.tracks[k].wait_value;
            if a < -1 {
                if sound_effect {
                    let n = if a.wrapping_add(d) > 0 { -a } else { d };
                    self.advance_track_sound_effect(p, n);
                } else {
                    let n = if a.wrapping_add(d) <= 0 { d } else { -a };
                    self.advance_track_music(p, n);
                }
            }
            self.tracks[k].wait_value = self.tracks[k].wait_value.wrapping_add(d);
        }
        self.error_value(28);
        self.tracks[k].pos = 0;
    }

    fn requested_end(&mut self, s: usize) -> bool {
        let q = &mut self.seq[s];
        q.tics = 1;
        if q.flags_value & 2 != 0 {
            q.flags_value &= !2;
            if q.flags_value & 1 != 0 {
                q.actives = 0;
            }
        }
        q.actives != 0
    }

    /// func_00617C: one step of music. False when no track is active any more.
    fn music_step(&mut self, s: usize) -> bool {
        let tics = 1 << (self.acceleration & 7);
        self.tics_music = tics;
        self.advance_measurement(s, tics);
        self.pass_music(s, false, tics);
        self.requested_end(s)
    }

    /// func_006530: same thing for the temporary sequence, skipping measures.
    fn jump_step(&mut self) -> bool {
        let mut tics = 1 << (self.acceleration & 7);
        for _ in 0..4096 {
            self.seq[3].tics = tics;
            self.tics_jump = tics;
            self.advance_measurement(3, tics);
            self.pass_music(3, true, tics);
            if self.measurements_a_skip != 0 && self.seq[3].actives != 0 && self.seq[3].flags_value & 2 == 0 {
                tics = self.seq[3].position[2].max(1);
                self.measurements_a_skip -= 1;
            }
            if self.measurements_a_skip == 0 || self.seq[3].actives == 0 {
                break;
            }
        }
        self.requested_end(3)
    }

    /// Return to the loop marker of a sequence.
    fn resume_frame_of_reference(&mut self, s: usize) {
        let q = &mut self.seq[s];
        q.actives = q.rep_actives as i16;
        q.position = q.rep_position;
        q.tempo = q.rep_tempo;
        let base = usize::from(q.base);
        for (i, r) in q.markers.iter().enumerate() {
            let t = &mut self.tracks[base + i];
            (t.pos, t.wait_value, t.dp) = (r.pos, r.wait_value, r.dp);
            [t.note, t.velocity, t.state_value, t.note3] = r.note;
        }
    }

    /// func_000824: one step of the current sequence, with looping.
    pub(crate) fn advance_music(&mut self, s: usize) {
        let mut again = self.music_step(s);
        for _ in 0..4 {
            if again || self.seq[s].flags_value & 1 == 0 {
                break;
            }
            self.resume_frame_of_reference(s);
            again = self.music_step(s);
        }
    }

    /// func_000BCC then func_000914: skips measures then copies onto music 0.
    pub(crate) fn skip_measurements(&mut self) {
        self.file_temp = [Default::default(); 144];
        let mut again = self.jump_step();
        for _ in 0..4 {
            if again || self.seq[3].flags_value & 1 == 0 {
                break;
            }
            self.resume_frame_of_reference(3);
            again = self.jump_step();
        }
        if self.seq[0].ident < 0 {
            return self.release_jump();
        }
        for k in 0..48 {
            if self.file_temp[k].track.is_some() && self.file[k].track.is_none() {
                self.file[k] = self.file_temp[k];
                self.notes_en_file += 1;
            }
        }
        for de in [48, 96] {
            let mut place = (de..de + 48).find(|&k| self.file[k].track.is_none()).unwrap_or(de + 48);
            for k in de..de + 48 {
                if place >= de + 48 {
                    break;
                }
                if self.file_temp[k].track.is_some() {
                    self.file[place] = self.file_temp[k];
                    place += 1;
                    self.notes_en_file += 1;
                }
            }
        }
        (self.seq[3].ident, self.seq[3].vol) = (self.seq[0].ident, self.seq[0].vol);
        self.seq[0] = self.seq[3].clone();
        // Handed over: the temporary sequence no longer owns anything.
        (self.seq[3].heap_value, self.seq[3].actives, self.seq[3].count_value) = (0, 0, 0);
        self.flags_value |= 7;
        self.activity += 1;
    }

    /// A jump asked for earlier in the same tick is done before the next music order (the original driver does it at once, in
    /// its own thread). Otherwise a stop would leave the jumped music behind, holding its bank for ever.
    pub(crate) fn finish_jump(&mut self) {
        if std::mem::take(&mut self.jump_request) {
            self.skip_measurements();
        }
    }

    /// Gives back what the temporary sequence holds when no music took it over: tracks, heap and bank.
    pub(crate) fn release_jump(&mut self) {
        let old = self.seq[3].clone();
        (self.seq[3].heap_value, self.seq[3].actives, self.seq[3].count_value) = (0, 0, 0);
        if old.heap_value == 0 {
            return;
        }
        if !self.seq[..2].iter().any(|q| q.heap_value != 0 && q.base == old.base) {
            let base = usize::from(old.base);
            self.tracks[base..base + usize::from(old.count_value)].iter_mut().for_each(|t| t.pos = 0);
        }
        // The address may have been given to something else since.
        let owned = self.seq[..2].iter().any(|q| q.heap_value == old.heap_value) || self.banks.iter().any(|b| b.header == old.heap_value)
            || self.packets.iter().any(|p| p.data_value == old.heap_value) || self.musics.iter().any(|m| m.data_value == old.heap_value);
        if !owned {
            self.free_heap(old.heap_value);
        }
        self.lru_bank(4, old.bank);
        self.music_lru(1, old.ident);
    }

    /// func_006954: the 24 sound effect tracks.
    pub(crate) fn advance_sound_effects(&mut self) {
        let tics = self.seq[2].tics;
        let base = usize::from(self.seq[2].base);
        for k in base..base + 24 {
            let p = k as RefTrack;
            if self.tracks[k].pos == 0 || self.tracks[k].dv & 8 != 0 {
                continue;
            }
            let t = &mut self.tracks[k];
            t.acc_tic = t.acc_tic.wrapping_sub(self.tempo_base as i16);
            let mut guard_value = 0;
            while self.tracks[k].acc_tic <= 0 && guard_value < 64 {
                guard_value += 1;
                self.dirty = 0;
                self.maj_dv = false;
                let t = &mut self.tracks[k];
                t.acc_tic = t.acc_tic.wrapping_add(300);
                let wait_value = t.wait_value;
                t.wait_value = wait_value.wrapping_sub(tics);
                self.advance_track_sound_effect(p, wait_value.min(tics));
                if self.tracks[k].dp & 0x200000 == 0 && self.tracks[k].wait_value == 1 {
                    self.note_end(p, false);
                }
                self.read_codes(2, p, false, true);
                if self.maj_dv || self.dirty != 0 {
                    let t = self.tracks[k];
                    let v = &mut self.voice_value[usize::from(t.voice_value) % VOICE_COUNT];
                    v.dirty |= self.dirty;
                    v.dv = (v.dv & 3) | (t.dv & !3);
                    self.flags_value |= 1;
                }
            }
        }
        self.seq[2].tics = 1;
    }
}
