//! Interface with the game: RPC servers 0x1000 and 0x1001, command ring
//! (table 0x190BC) and data transfers.

use crate::state::*;
use crate::driver::*;

impl Driver {
    /// EE -> IOP transfer (sceSifSetDma): `dst` address in IOP memory.
    pub fn transfer(&mut self, dst: u32, data_value: &[u8]) {
        let a = dst as usize & (IOP_SIZE - 1);
        let n = data_value.len().min(IOP_SIZE - a);
        self.memory[a..a + n].copy_from_slice(&data_value[..n]);
    }

    /// Writes to make in EE memory (address, bytes), in order.
    pub fn writes_ee(&mut self) -> Vec<(u32, Vec<u8>)> {
        std::mem::take(&mut self.writes)
    }

    /// Considers a batch of commands never finished as done.
    pub fn force_counter(&mut self, n: u32) {
        self.counter = n;
    }

    pub fn counter(&self) -> u32 {
        self.counter
    }

    /// RPC call from the game. `None`: the reply is not ready (server 0x1001 waits
    /// for the counter to reach the requested value): call again after `render`.
    pub fn rpc(&mut self, sid: u32, fno: u32, sending: &[u8], answer_size: usize) -> Option<Vec<u8>> {
        let mut rep = sending.to_vec();
        rep.resize(answer_size.max(sending.len()).max(64), 0);
        let a = |i: usize| {
            sending.get(4 * i..4 * i + 4).map_or(0, |b| i32::from_le_bytes([b[0], b[1], b[2], b[3]]))
        };
        let pose = |rep: &mut Vec<u8>, i: usize, v: u32| {
            if rep.len() < 4 * i + 4 {
                rep.resize(4 * i + 4, 0);
            }
            rep[4 * i..4 * i + 4].copy_from_slice(&v.to_le_bytes());
        };
        match sid {
            0x1001 => {
                if fno == 0 && a(0) != 0 && self.counter != a(1) as u32 {
                    return None;
                }
                let v = if fno == 0 { self.counter } else { 0 };
                pose(&mut rep, 0, v);
            }
            0x1000 if fno == 0 => {
                self.push_value(sending);
                let c = self.counter;
                pose(&mut rep, 0, c);
                pose(&mut rep, 4, self.musics_actives() as u32);
                let se = self.tracks[..24].iter().any(|t| t.pos != 0);
                pose(&mut rep, 6, u32::from(se));
                pose(&mut rep, 12, self.stream_value[1].mask_value);
                pose(&mut rep, 13, self.stream_value[0].mask_value);
            }
            0x1000 if fno == 1 => {
                self.start_value(a(1) as u32);
                for (i, v) in
                    [self.work_buffer, self.table_banks, self.table_musics, self.video_buffer, self.voice_buffer]
                        .into_iter()
                        .enumerate()
                {
                    pose(&mut rep, i, v);
                }
            }
            0x1000 => {
                let v = self.rpc_direct(fno, &mut rep, sending);
                pose(&mut rep, 0, v as u32);
            }
            _ => {}
        }
        rep.truncate(answer_size);
        Some(rep)
    }

    pub(crate) fn musics_actives(&self) -> i32 {
        i32::from(self.seq[0].actives | self.seq[1].actives)
    }

    fn sound_effects_mask(&self) -> i32 {
        (0..24).filter(|&i| self.tracks[i].pos != 0).fold(0, |m, i| m | 1 << i)
    }

    fn remaining_tracks(&self, id: i32) -> i32 {
        (0..24).position(|i| self.tracks[i].pos != 0 && self.tracks[i].ident == id).map_or(0, |i| 24 - i as i32)
    }

    fn rpc_direct(&mut self, fno: u32, rep: &mut Vec<u8>, sending: &[u8]) -> i32 {
        let a = |i: usize| {
            sending.get(4 * i..4 * i + 4).map_or(0, |b| i32::from_le_bytes([b[0], b[1], b[2], b[3]]))
        };
        let words_value = |rep: &mut Vec<u8>, i: usize, v: u32| {
            if rep.len() < 4 * i + 4 {
                rep.resize(4 * i + 4, 0);
            }
            rep[4 * i..4 * i + 4].copy_from_slice(&v.to_le_bytes());
        };
        match fno {
            4 => {
                self.base_banks = a(0) as u32;
                a(0)
            }
            5 => {
                self.base_musics = a(0) as u32;
                a(0)
            }
            6 | 7 => a(0),
            8 => i32::from(self.musics_actives() as i16),
            9 => {
                self.free_packets(a(0));
                0
            }
            10 => {
                let guard_value: Vec<i32> = (0..8).map(|i| a(i) | i32::MIN).collect();
                self.packets_guard(&guard_value);
                0
            }
            12 => self.remaining_tracks(a(0)),
            13 => self.remaining_tracks(a(0) | i32::MIN),
            14 => self.sound_effects_mask(),
            15 => self.stream_value[1].mask_value as i32,
            16 => self.stream_value[0].mask_value as i32,
            18 => self.video_state_block() as i32,
            21 => {
                let d = self.complete_state();
                self.writes.push((a(0) as u32, d));
                a(0)
            }
            22 => {
                for (i, &(b, n)) in self.sound.blocks.iter().take(128).enumerate() {
                    words_value(rep, 2 * i, b);
                    words_value(rep, 2 * i + 1, n);
                }
                self.sound.blocks.first().map_or(0, |b| b.0 as i32)
            }
            23 => {
                for (i, &(b, n)) in self.heap_value.blocks.iter().take(256).enumerate() {
                    words_value(rep, 2 * i, b - self.heap_value.base);
                    words_value(rep, 2 * i + 1, n);
                }
                self.heap_value.blocks.first().map_or(0, |b| (b.0 - self.heap_value.base) as i32)
            }
            25 => {
                let e = self.header_bank(a(0));
                if e != 0 { self.m32(e + 0x10) as i32 } else { 0 }
            }
            28 => 3,
            30 => {
                words_value(rep, 1, 0);
                0x96000
            }
            31 => {
                let id = a(0).wrapping_add(i32::MIN);
                let known = self.packets[0].ident == id;
                for i in 0..24 {
                    let v = if known { u32::from(self.tracks[i].codes_count) } else { 0 };
                    words_value(rep, i, v);
                }
                if known { i32::from(self.tracks[0].codes_count) } else { 0 }
            }
            32 => {
                self.tracks[..24].iter_mut().for_each(|t| t.codes_count = 0);
                a(0)
            }
            33 => (0..24).rev().find(|&i| self.tracks[i].pos != 0).map_or(-1, |i| self.tracks[i].age),
            // 17 (DTS), 26..29, 34..38 (tests and traces): no effect here
            _ => 0,
        }
    }

    /// func_012B70: snapshot of 0x4C0 bytes.
    fn complete_state(&mut self) -> Vec<u8> {
        let mut d = vec![0u8; 0x4C0];
        let w32 = |d: &mut Vec<u8>, o: usize, v: u32| d[o..o + 4].copy_from_slice(&v.to_le_bytes());
        let q = &self.seq[0];
        let (mut bottom, mut top_value) = (0u32, 0u32);
        if q.actives != 0 {
            for i in 0..usize::from(q.count_value).min(64) {
                if self.tracks[usize::from(q.base) + i].pos != 0 {
                    if i < 32 { bottom |= 1 << i } else { top_value |= 1 << (i - 32) }
                }
            }
        }
        w32(&mut d, 0, bottom);
        w32(&mut d, 4, top_value);
        w32(&mut d, 8, q.errors_value);
        w32(&mut d, 0xC, self.seq[2].errors_value);
        w32(&mut d, 0x10, (q.tempo.val >> 12) as u32);
        let f = if self.stream_value[0].mask_value != 0 && self.stream_value[1].mask_value == 0 { &self.stream_value[0] } else { &self.stream_value[1] };
        w32(&mut d, 0x14, f.mask_value);
        w32(&mut d, 0x18, f.lu);
        w32(&mut d, 0x1C, f.initial_blocks);
        w32(&mut d, 0x20, q.word380 as u32);
        let w16 = |d: &mut Vec<u8>, o: usize, v: u16| d[o..o + 2].copy_from_slice(&v.to_le_bytes());
        w16(&mut d, 0x24, q.volume as u16);
        w16(&mut d, 0x26, q.bank as u16);
        w16(&mut d, 0x28, self.mode_reverb as u16);
        w16(&mut d, 0x2A, self.mode_reverb as u16);
        w16(&mut d, 0x2C, self.spu.cores[0].evol[0]);
        w16(&mut d, 0x2E, self.spu.cores[1].evol[0]);
        for (i, v) in q.position.iter().enumerate() {
            w32(&mut d, 0x30 + 4 * i, *v as u32);
        }
        for i in 0..48 {
            let o = 0x40 + 24 * i;
            let s = *self.spu.voice_value(i);
            let v = self.voice_value[i];
            let extended = |x: u16| x | ((x & 0x4000) << 1);
            w16(&mut d, o + 4, s.env as u16);
            w16(&mut d, o + 6, extended(s.vol[0]));
            w16(&mut d, o + 8, extended(s.vol[1]));
            w16(&mut d, o + 10, s.height_value);
            let fields = match v.track.map(|p| self.tracks[usize::from(p)]) {
                Some(t) if t.dv & 0x20 == 0 && v.ton != 0 => [
                    self.m32(v.ton + 16),
                    u32::from(t.voice_value),
                    u32::from(v.note_on),
                    u32::from(t.no_bank),
                    u32::from(t.prog),
                    u32::from(t.state_value),
                ],
                _ => [u32::MAX, u32::MAX, u32::MAX, u32::MAX, u32::MAX, 0],
            };
            w32(&mut d, o, fields[0]);
            for (k, c) in fields[1..].iter().enumerate() {
                w16(&mut d, o + 12 + 2 * k, *c as u16);
            }
        }
        d
    }

    /// func_0105F4: stores the commands received in the ring.
    fn push_value(&mut self, sending: &[u8]) {
        for block_value in sending.chunks_exact(32) {
            self.transfer(self.ring_value() + self.ring_write, block_value);
            self.ring_write = (self.ring_write + 32) % RING_SIZE;
        }
    }

    /// Argument `i` of the current command (the ring wraps around).
    fn arg(&self, i: u32) -> i32 {
        self.m32(self.ring_value() + (self.ring_lu + 4 + 4 * i) % RING_SIZE) as i32
    }

    /// func_013D8C.
    pub(crate) fn commands(&mut self) {
        for _ in 0..RING_SIZE / 32 {
            if self.ring_lu == self.ring_write {
                return;
            }
            let n = self.m32(self.ring_value() + self.ring_lu) as i32;
            self.command_value(n);
            let size_value = match n {
                52 => 128,
                14 => 64,
                _ => 32,
            };
            self.ring_lu = (self.ring_lu + size_value) % RING_SIZE;
        }
    }

    fn command_value(&mut self, n: i32) {
        let a: [i32; 8] = std::array::from_fn(|i| self.arg(i as u32));
        let se = |a: [i32; 8]| if a[0] & 1 != 0 { a[1] | i32::MIN } else { a[1] };
        match n {
            0 => self.bullet_reset(),
            3 => {
                self.mode_output = 1u32.wrapping_shl(a[0] as u32);
                self.voice_value.iter_mut().for_each(|v| v.dirty |= 2);
                self.stream_mode_output();
            }
            4 => self.tempo_base = if a[0] != 0 { 100 } else { 120 },
            5 => self.option(1, a[0] != 0),
            6 => self.option(0x10000, a[0] != 0),
            7 => {
                let on = a[0] != 0;
                self.option(0x100, !on);
                self.spu.cores.iter_mut().for_each(|c| c.active_effects = on);
                if on {
                    self.flags_value |= 4;
                } else {
                    self.spu.cores.iter_mut().for_each(|c| c.evol = [0; 2]);
                }
            }
            9 => self.mute_data(a[0] as u32, a[1] != 0),
            10 => self.tasks.push(Task::Reverb { core: a[0], mode: a[1], depth_value: i32::from(a[2] as i16) }),
            11 => {
                for c in 0..2 {
                    if a[0] == c as i32 || !(0..2).contains(&a[0]) {
                        self.spu.cores[c].evol = [a[1] as u16; 2];
                    }
                }
            }
            12 => self.reverb_stream = a[0] != 0,
            13 => self.forget_bank(a[0]),
            14 => (0..16).for_each(|i| self.free_bank(i)),
            15 => self.tasks.push(Task::Bank { case: a[0], id: a[1] }),
            16 => self.tasks.push(Task::ExpectedBanks),
            17 => self.tasks.push(Task::MemoryBank),
            18 => self.music_stop(a[0]),
            19 => self.music_forget(a[0]),
            20 => self.tasks.push(Task::MusicReceived),
            21 => {
                self.music_requested = a[0];
                self.tasks.push(Task::MusicDisc);
            }
            22 => self.request_music(a[0], 0, false),
            23 => self.request_music(a[0], a[1], false),
            24 => self.request_music(a[0], 0, true),
            25 => self.fade_chain_on(a[0], a[1]),
            26 => match usize::try_from(a[0]) {
                Ok(i) if i < 256 => self.resumes[i] = 0,
                Ok(_) => {}
                Err(_) => self.resumes.iter_mut().for_each(|r| *r = 0),
            },
            27 => {
                let q = &self.seq[0];
                if q.actives != 0 && q.flags_value & 0x40000 == 0 {
                    if let Some(r) = usize::try_from(q.ident).ok().and_then(|i| self.resumes.get_mut(i)) {
                        *r = q.position[0];
                    }
                }
            }
            28 => self.music_volume(a[0], a[1]),
            29 => {
                if a[1] != 0 {
                    self.music_volume_fade(a[0], a[1], a[2]);
                } else {
                    self.music_volume(a[0], a[2]);
                }
            }
            30 => self.tempo_rule(0, i32::from(a[0] as i8)),
            31 => self.tempo_rule(a[0], i32::from(a[1] as i8)),
            32 => self.transpose(i32::from(a[0] as i16)),
            33 => {
                if a[0] != 0 {
                    self.transpose_fade(a[0], i32::from(a[1] as i16));
                } else {
                    self.transpose(i32::from(a[1] as i16));
                }
            }
            34 => self.tracks_mask([a[0] as u32, a[1] as u32]),
            35 => self.acceleration = a[0],
            36 => self.music_off(a[0], if a[1] == 0 { 1 } else { a[1] }),
            37 => self.noise_stop(se(a)),
            38 => self.tasks.push(Task::Seb),
            39 => {
                if a[0] > 0 {
                    self.tasks.push(Task::Packets { size_value: a[0], charge: a[1] != 0 });
                }
            }
            40 => self.sound_effect_bank(a[0], a[1] != 0),
            41 | 42 => {
                if a[0] & 1 != 0 {
                    self.noise_sep(a[1], a[2], a[3], a[4]);
                } else {
                    self.noise_seb(a[1], a[2], a[3], a[4]);
                }
                self.seq[2].tics = if n == 41 { 1 } else { a[5] + 1 };
            }
            43 => self.noise_volume(se(a), a[2]),
            44 => {
                if a[2] != 0 {
                    self.noise_fade(se(a), a[2], a[3], 0);
                } else {
                    self.noise_volume(se(a), a[3]);
                }
            }
            45 => self.noise_pan(se(a), a[2]),
            46 => {
                if a[2] != 0 {
                    self.noise_fade(se(a), a[2], a[3], 1);
                } else {
                    self.noise_pan(se(a), a[3]);
                }
            }
            47 => self.noise_height(se(a), i32::from(a[2] as i16)),
            48 => {
                if a[2] != 0 {
                    self.noise_fade(se(a), a[2], i32::from(a[3] as i16), 2);
                } else {
                    self.noise_height(se(a), i32::from(a[3] as i16));
                }
            }
            49 => self.noise_off(se(a), if a[2] == 0 { 1 } else { a[2] }),
            50 => self.stream_stop(2, false),
            51 => {
                self.video_stop(a[0] != 0);
                if a[0] == 0 {
                    self.video.resume_value = [0; 2];
                }
            }
            52 => self.open_stream(a[0] as u32, a[1] as u32),
            53 => self.tasks.push(Task::VoiceDisc(a[0], a[1])),
            54 => self.tasks.push(Task::VoiceBuffer(a[0], a[1], a[2])),
            55 => self.tasks.push(Task::VoiceBank(a[0], a[1], a[2])),
            56 => self.tasks.push(Task::Video(a[0])),
            57 => self.tasks.push(Task::Count),
            58 => self.stream_vol_rule(0, a[0]),
            59 => {
                if a[0] != 0 {
                    self.stream_vol_rule(a[0], a[1]);
                } else {
                    self.stream_vol_rule(0, a[1]);
                }
            }
            60 => self.stream_pan_rule(0, a[0]),
            61 => {
                if a[0] != 0 {
                    self.stream_pan_rule(a[0], a[1]);
                } else {
                    self.stream_pan_rule(0, a[1]);
                }
            }
            62 => self.video_volume(0, a[0]),
            63 => {
                if a[0] != 0 {
                    self.video_volume(a[0], a[1]);
                } else {
                    self.video_volume(0, a[1]);
                }
            }
            64 => self.video.size_value = a[0] as u32,
            // 1, 2 (digital output), 8 (focus synchronization sync), 65: nothing audible
            _ => {}
        }
    }

    fn option(&mut self, bit: u32, on: bool) {
        self.options = if on { self.options | bit } else { self.options & !bit };
    }

    /// func_00E260/00E2A8: volume of stream 1.
    fn stream_vol_rule(&mut self, duration: i32, vol: i32) {
        let v = if vol != 0 { (((vol + 1) << 7) - 1) << 12 } else { 0 };
        if duration == 0 {
            self.stream_value[1].vol.val = v;
            self.stream_value[1].vol.rest = 0;
            self.stream_volume(1);
        } else {
            let r = &mut self.stream_value[1].vol;
            r.step = (v | 0x800).wrapping_sub(r.val) / duration;
            r.rest = duration;
        }
    }

    /// func_00E308/00E344: pan of stream 1.
    fn stream_pan_rule(&mut self, duration: i32, pan: i32) {
        let v = (pan + 64) << 12;
        if duration == 0 {
            self.stream_value[1].pan.val = v;
            self.stream_value[1].pan.rest = 0;
            self.stream_volume(1);
        } else {
            let r = &mut self.stream_value[1].pan;
            r.step = v.wrapping_sub(r.val) / duration;
            r.rest = duration;
        }
    }

    /// func_00F34C.
    fn bullet_reset(&mut self) {
        for c in 0..2 {
            self.spu.cores[c].active_effects = false;
            self.spu.adma_stop(c);
            self.spu.key_off(c, 0x00FF_FFFF);
        }
        for i in 0..VOICE_COUNT {
            self.voice_value[i].track = None;
            let s = self.spu.voice_mut(i);
            (s.adsr1, s.adsr2, s.vol) = (0x00FF, 0x5FC4, [0; 2]);
        }
    }

    /// func_010AF4: pause (1 music, 2 sound effects, 4 streams).
    fn mute_data(&mut self, what_value: u32, mute: bool) {
        let mut tracks: Vec<usize> = Vec::new();
        if what_value & 1 != 0 {
            for q in &mut self.seq[..2] {
                if q.actives != 0 {
                    let base = usize::from(q.base);
                    tracks.extend(base + 1..base + usize::from(q.count_value));
                }
                q.flags_value = if mute { q.flags_value | 0x10 } else { q.flags_value & !0x10 };
            }
        }
        if what_value & 2 != 0 {
            tracks.extend(0..24);
        }
        for k in tracks {
            if self.tracks[k].pos == 0 {
                continue;
            }
            let t = &mut self.tracks[k];
            t.dv = if mute { t.dv | 8 } else { t.dv & !8 };
            let fixed = usize::from(t.voice_value) % VOICE_COUNT;
            for i in 0..VOICE_COUNT {
                if (k < 24 && i == fixed) || (k >= 24 && self.voice_value[i].track == Some(k as RefTrack)) {
                    let v = &mut self.voice_value[i];
                    v.dv = if mute { v.dv | 8 } else { v.dv & !8 };
                    let adsr = v.adsr;
                    if mute {
                        let s = self.spu.voice_mut(i);
                        (s.adsr1, s.adsr2, s.height_value) = (0x7FFF, 0x5FFF, 0);
                    } else {
                        v.dirty |= 1;
                        self.write_adsr(i, adsr);
                    }
                }
            }
        }
        if what_value & 4 != 0 {
            self.stream_pause(0, mute);
            self.stream_pause(1, mute);
        }
        self.flags_value |= 1;
    }

    /// func_0117D4: tracks of the music cut one by one.
    fn tracks_mask(&mut self, masks: [u32; 2]) {
        self.mute_value = masks;
        let q = &self.seq[0];
        if q.actives == 0 {
            return;
        }
        let (base, count_value) = (usize::from(q.base), usize::from(q.count_value));
        let n = count_value.min(32);
        for i in 1..count_value {
            let (mask_value, bit) = if i < n { (masks[0], i - 1) } else { (masks[1], i - n) };
            let k = base + i;
            if self.tracks[k].pos == 0 {
                continue;
            }
            let on = mask_value.checked_shr(bit as u32).unwrap_or(0) & 1 != 0;
            let t = &mut self.tracks[k];
            t.dv = if on { t.dv | 0x20 } else { t.dv & !0x20 };
            for v in self.voice_value.iter_mut().filter(|v| v.track == Some(k as RefTrack)) {
                v.dv = if on { v.dv | 0x20 } else { v.dv & !0x20 };
            }
        }
        self.flags_value |= 1;
    }

    fn resume_bank_kept(&mut self, id: i32) {
        for k in 0..2 {
            let q = &mut self.seq[(self.seq_short + k).min(3)];
            if q.ident == id {
                q.flags_value &= !0x20000;
            }
        }
    }

    /// func_0111F4: music and bank in memory?
    fn available_music(&mut self, id: i32) -> bool {
        self.clear_error(8);
        self.clear_error(0);
        let Some(h) = self.musics.iter().find(|m| m.size_value != 0 && m.ident == id).map(|m| m.data_value) else {
            self.error_value(8);
            return false;
        };
        let b = i32::from(self.m16(h + 6) as i16);
        if self.header_bank(b) == 0 {
            self.error_value(0);
            return false;
        }
        true
    }

    /// func_0112EC, 0113D0, 011494.
    fn request_music(&mut self, id: i32, jump_value: i32, exchange: bool) {
        self.finish_jump();
        self.resume_bank_kept(id);
        if id == self.seq[0].ident || id == self.seq[1].ident || !self.available_music(id) {
            return;
        }
        if exchange {
            self.seq.swap(0, 1);
        }
        self.music_play(id, jump_value);
    }

    /// func_011594.
    fn fade_chain_on(&mut self, id: i32, duration: i32) {
        self.finish_jump();
        self.resume_bank_kept(id);
        if id == self.seq[1].ident {
            if self.cross.rest != 0 {
                self.seq.swap(0, 1);
                if duration != 0 {
                    let x = 512 - (self.cross.val >> 12);
                    self.cross = Ramp { val: x << 12, rest: duration, step: ((512 - x) << 12) / duration };
                }
            }
            return;
        }
        if id == self.seq[0].ident {
            return;
        }
        if !self.available_music(id) {
            self.music_off(self.seq[0].ident, duration.max(1));
            return;
        }
        if duration != 0 {
            self.seq.swap(0, 1);
            self.cross = Ramp { val: 0, rest: duration, step: 0x20_0000 / duration };
        }
        self.music_play(id, 0);
    }

    /// func_011E6C: bank of the entry `i` of the SEB, right away or later.
    fn sound_effect_bank(&mut self, i: i32, now_value: bool) {
        let seb = self.seb;
        let count_value = i32::from(self.m16(seb + 0xA) as i16);
        if seb == 0 || !(0..count_value).contains(&i) {
            return;
        }
        let off = self.m32(seb + 0x10 + 4 * i as u32);
        if off != u32::MAX {
            let p = (seb + 0x10 + 4 * count_value as u32).wrapping_add(off);
            let id = (i32::from(self.m8(p + 2)) << 8) + i32::from(self.m8(p + 1));
            if now_value {
                self.tasks.push(Task::Bank { case: -1, id });
            } else if self.expected_value.len() < 32 && !self.expected_value.contains(&id) {
                self.expected_value.push(id);
            }
        } else if now_value {
            self.counter = self.counter.wrapping_add(1);
        }
    }
}
