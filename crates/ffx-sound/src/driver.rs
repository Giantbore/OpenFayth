//! Central state of the driver, startup (func_010100 and func_000000), 240 Hz
//! tick (func_000CD0) and fades (func_0003E0).

use crate::state::*;
use crate::stream::Video;
use crate::notes::NoteEnFile;
use crate::spu::{Preset, Spu};
use crate::tables::{Tables, BASE};
use crate::heap::Heap;

/// Reading of the ISO supplied by the caller: consecutive 2048-byte sectors.
pub trait DiscValue: Send {
    /// Fills `dst` (multiple of 2048 or truncated end) starting at sector `lsn`.
    fn read_value(&mut self, lsn: u32, dst: &mut [u8]) -> bool;
}

/// Work of the driver's threads, run after the tick.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Task {
    #[default]
    NothingValue,
    Reverb { core: i32, mode: i32, depth_value: i32 },
    Bank { case: i32, id: i32 },
    ExpectedBanks,
    MemoryBank,
    MusicReceived,
    MusicDisc,
    Seb,
    Packets { size_value: i32, charge: bool },
    FirstRead,
    VoiceDisc(i32, i32),
    VoiceBuffer(i32, i32, i32),
    VoiceBank(i32, i32, i32),
    Video(i32),
    Count,
}

impl crate::reader::State for Task {
    fn write_value(&self, w: &mut Vec<u8>) {
        use Task::*;
        let (c, a): (u8, [i32; 3]) = match *self {
            NothingValue => (0, [0; 3]),
            Reverb { core, mode, depth_value } => (1, [core, mode, depth_value]),
            Bank { case, id } => (2, [case, id, 0]),
            ExpectedBanks => (3, [0; 3]),
            MemoryBank => (4, [0; 3]),
            MusicReceived => (5, [0; 3]),
            MusicDisc => (6, [0; 3]),
            Seb => (7, [0; 3]),
            Packets { size_value, charge } => (8, [size_value, i32::from(charge), 0]),
            FirstRead => (9, [0; 3]),
            VoiceDisc(a, b) => (10, [a, b, 0]),
            VoiceBuffer(a, b, c) => (11, [a, b, c]),
            VoiceBank(a, b, c) => (12, [a, b, c]),
            Video(m) => (13, [m, 0, 0]),
            Count => (14, [0; 3]),
        };
        c.write_value(w);
        a.write_value(w);
    }
    fn read_value(&mut self, r: &mut crate::reader::Reader) {
        use Task::*;
        let mut c = 0u8;
        let mut a = [0i32; 3];
        c.read_value(r);
        a.read_value(r);
        let [x, y, z] = a;
        *self = match c {
            1 => Reverb { core: x, mode: y, depth_value: z },
            2 => Bank { case: x, id: y },
            3 => ExpectedBanks,
            4 => MemoryBank,
            5 => MusicReceived,
            6 => MusicDisc,
            7 => Seb,
            8 => Packets { size_value: x, charge: y != 0 },
            9 => FirstRead,
            10 => VoiceDisc(x, y),
            11 => VoiceBuffer(x, y, z),
            12 => VoiceBank(x, y, z),
            13 => Video(x),
            14 => Count,
            _ => NothingValue,
        };
    }
}

pub const IOP_SIZE: usize = 0x20_0000;
/// Addresses (IOP memory) of the module's fixed zones.
pub(crate) const WORK_BUFFER: u32 = BASE + 0x5CB70;
pub(crate) const VIDEO_BUFFER: u32 = BASE + 0x6D3F0;
pub(crate) const VOICE_BUFFER: u32 = BASE + 0x9E3F0;
pub(crate) const RING: u32 = BASE + 0x5AA70;
pub(crate) const RING_SIZE: u32 = 8448;

pub struct Driver {
    pub spu: Spu,
    /// Image of the IOP memory: same addresses as the original for everything the game sees.
    pub(crate) memory: Vec<u8>,
    pub(crate) tables: Tables,
    pub(crate) disc: Box<dyn DiscValue>,
    /// Reverb modes read in LIBSD by the caller (empty = no effect).
    pub presets_reverb: [Option<Preset>; 10],

    pub(crate) ready: bool,
    pub(crate) voice_value: [Voice; VOICE_COUNT],
    pub(crate) tracks: Vec<Track>,
    pub(crate) seq: [Sequence; 4],
    pub(crate) seq_short: usize,
    pub(crate) file: [NoteEnFile; 144],
    pub(crate) file_temp: [NoteEnFile; 144],
    pub(crate) notes_en_file: i32,
    pub(crate) activity: i32,
    pub(crate) flags_value: u32,
    /// D_0193A0 and D_01933C: voices to rewrite by the current track.
    pub(crate) dirty: u32,
    pub(crate) maj_dv: bool,

    pub(crate) cross: Ramp,
    pub(crate) tempo: Ramp,
    pub(crate) transp: Ramp,
    pub(crate) tempo_base: i32,
    pub(crate) acceleration: i32,
    pub(crate) mode_output: u32,
    pub(crate) options: u32,
    pub(crate) mute_value: [u32; 2],
    pub(crate) mode_reverb: i32,
    pub(crate) reverb_stream: bool,
    /// Volumes of the player, Q15: music, sound effects, spoken voices; not saved.
    player: [i32; 3],
    /// Music kept at its own speed while the game goes faster: ticks wanted out of `SHARE`, and the count; not saved.
    apart: Option<u32>,
    apart_count: u32,
    pub(crate) counter_tics: u32,
    pub(crate) random_no: u8,
    pub(crate) tics_music: i32,
    pub(crate) tics_jump: i32,
    pub(crate) measurements_a_skip: i32,
    pub(crate) jump_request: bool,
    pub(crate) resumes: Vec<i32>,
    /// Track arrays of the original (import only).
    pub(crate) arrays: Vec<(u32, u32, usize)>,

    pub(crate) heap_value: Heap,
    pub(crate) sound: Heap,
    pub(crate) banks: Vec<Bank>,
    pub(crate) packets: Vec<Packet>,
    pub(crate) musics: [LoadedMusic; 2],
    pub(crate) expected_value: Vec<i32>,
    pub(crate) seb: u32,
    pub(crate) table_banks: u32,
    pub(crate) table_musics: u32,
    pub(crate) base_banks: u32,
    pub(crate) base_musics: u32,
    pub(crate) music_requested: i32,

    pub(crate) stream_value: [Stream; 2],
    pub(crate) transfers: [Transfer; 2],
    pub(crate) half: [u32; 2],
    pub(crate) stream_buffer: u32,
    pub(crate) stream_lsn: u32,
    pub(crate) read_in_course: bool,
    pub(crate) video: Video,
    pub(crate) work_buffer: u32,
    pub(crate) video_buffer: u32,
    pub(crate) voice_buffer: u32,

    /// Counter 0x18718 of the finished jobs.
    pub(crate) counter: u32,
    pub(crate) word_busy: u32,
    pub(crate) word_errors: u32,
    pub(crate) words_value: [u32; 16],
    pub(crate) status_dirty: bool,
    pub(crate) status_address: u32,
    pub(crate) ring_write: u32,
    pub(crate) ring_lu: u32,
    pub(crate) tasks: Vec<Task>,
    pub(crate) writes: Vec<(u32, Vec<u8>)>,
    /// Samples remaining before the next tick.
    pub(crate) before_tic: u32,
}

impl Driver {
    /// `irx`: IOPSOUND.IRX taken from the user's disc.
    pub fn new(irx: &[u8], disc: Box<dyn DiscValue>) -> Option<Driver> {
        Some(Self::with_tables(Tables::from_irx(irx)?, disc))
    }

    pub fn with_tables(tables: Tables, disc: Box<dyn DiscValue>) -> Driver {
        Driver {
            spu: Spu::default(),
            memory: vec![0; IOP_SIZE],
            tables,
            disc,
            presets_reverb: [None; 10],
            ready: false,
            voice_value: [Voice::default(); VOICE_COUNT],
            tracks: vec![Track::default(); TRACKS_COUNT],
            seq: Default::default(),
            seq_short: 0,
            file: [NoteEnFile::default(); 144],
            file_temp: [NoteEnFile::default(); 144],
            notes_en_file: 0,
            activity: 0,
            flags_value: 0,
            dirty: 0,
            maj_dv: false,
            cross: Ramp::default(),
            tempo: Ramp::default(),
            transp: Ramp::default(),
            tempo_base: 120,
            acceleration: 0,
            mode_output: 0,
            options: 0,
            mute_value: [0; 2],
            mode_reverb: 0,
            reverb_stream: false,
            player: [0x8000; 3],
            apart: None,
            apart_count: 0,
            counter_tics: 0,
            random_no: 0,
            tics_music: 1,
            tics_jump: 1,
            measurements_a_skip: 0,
            jump_request: false,
            resumes: vec![0; 256],
            arrays: Vec::new(),
            heap_value: Heap::new(BASE + 0x196D8, 0x40000),
            sound: Heap::new(0, 0x20_0000),
            banks: vec![Bank::default(); 128],
            packets: vec![Packet::default(); 192],
            musics: Default::default(),
            expected_value: Vec::new(),
            seb: 0,
            table_banks: 0,
            table_musics: 0,
            base_banks: 0,
            base_musics: 0,
            music_requested: 0,
            stream_value: Default::default(),
            transfers: Default::default(),
            half: [0; 2],
            stream_buffer: 0,
            stream_lsn: 0,
            read_in_course: false,
            video: Video::default(),
            work_buffer: WORK_BUFFER,
            video_buffer: VIDEO_BUFFER,
            voice_buffer: VOICE_BUFFER,
            counter: 0,
            word_busy: 0,
            word_errors: 0,
            words_value: [0; 16],
            status_dirty: false,
            status_address: 0,
            ring_write: 0,
            ring_lu: 0,
            tasks: Vec::new(),
            writes: Vec::new(),
            before_tic: 0,
        }
    }

    // ---- memory ----

    /// Load address of the module (0x10000 here, elsewhere in a PCSX2 state).
    pub(crate) fn base(&self) -> u32 {
        self.work_buffer - (WORK_BUFFER - BASE)
    }
    pub(crate) fn ring_value(&self) -> u32 {
        self.base() + (RING - BASE)
    }
    fn adr(&self, a: u32) -> usize {
        a as usize & (IOP_SIZE - 1)
    }
    pub(crate) fn m8(&self, a: u32) -> u8 {
        self.memory[self.adr(a)]
    }
    pub(crate) fn m16(&self, a: u32) -> u16 {
        u16::from(self.m8(a)) | u16::from(self.m8(a.wrapping_add(1))) << 8
    }
    pub(crate) fn m32(&self, a: u32) -> u32 {
        u32::from(self.m16(a)) | u32::from(self.m16(a.wrapping_add(2))) << 16
    }
    pub(crate) fn write8(&mut self, a: u32, v: u8) {
        let i = self.adr(a);
        self.memory[i] = v;
    }
    pub(crate) fn write16(&mut self, a: u32, v: u16) {
        self.write8(a, v as u8);
        self.write8(a.wrapping_add(1), (v >> 8) as u8);
    }
    pub(crate) fn write32(&mut self, a: u32, v: u32) {
        self.write16(a, v as u16);
        self.write16(a.wrapping_add(2), (v >> 16) as u16);
    }

    // ---- state towards the EE ----

    pub(crate) fn status(&mut self, i: usize, v: i32) {
        self.words_value[i & 15] = v as u32;
        self.status_dirty = true;
    }
    pub(crate) fn pose_busy(&mut self, b: u32) {
        self.word_busy |= 1 << b;
        self.status(0, self.word_busy as i32);
    }
    pub(crate) fn clear_busy(&mut self, b: u32) {
        self.word_busy &= !(1 << b);
        self.status(0, self.word_busy as i32);
    }
    pub(crate) fn error_value(&mut self, b: u32) {
        self.word_errors |= 1 << b;
        self.status(1, self.word_errors as i32);
    }
    pub(crate) fn clear_error(&mut self, b: u32) {
        self.word_errors &= !(1 << b);
        self.status(1, self.word_errors as i32);
    }

    fn status_send(&mut self) {
        if self.status_dirty {
            self.status_dirty = false;
            let d = self.words_value.iter().flat_map(|m| m.to_le_bytes()).collect();
            self.writes.push((self.status_address, d));
        }
    }

    // ---- startup ----

    /// func_010100: chip setting mode then structures in the driver's order
    /// (the addresses returned to the game depend on it).
    pub(crate) fn start_value(&mut self, status_address: u32) {
        self.status_address = status_address;
        self.word_busy = 0;
        self.word_errors = 0;
        self.words_value = [0; 16];
        self.spu.reset();
        for (i, c) in self.spu.cores.iter_mut().enumerate() {
            c.mmix = if i == 0 { 0x0FC0 } else { 0x0FCC };
            c.mvol = [0x3FFF; 2];
            c.evol = [0x7FFF; 2];
            c.avol = [if i == 1 { 0x7FFF } else { 0 }; 2];
            c.active_effects = true;
        }
        let mute = self.tables.mute;
        self.spu.write_value(0x5010, &mute);
        self.rule_reverb(4);
        self.mode_reverb = 0;

        self.heap_value = Heap::new(self.base() + 0x196D8, 0x40000);
        self.table_banks = self.heap_allocate(0x5000);
        self.table_musics = self.heap_allocate(0x800);
        self.stream_buffer = self.heap_allocate(0x8000);
        for n in [0x278, 0x408, 0xC18, 0xC10, 0x48] {
            self.heap_allocate(n);
        }
        for n in [0x390 * 4, 0x74 * 48, 0x13C * 24, 1152, 1152, 1024] {
            self.heap_allocate(n);
        }

        self.sound = Heap::new(0, 0x20_0000);
        let zone = self.tables.zones_reverb.get(5).copied().unwrap_or(0xADE0);
        for (a, n) in [(0, 0x7100), (0x20000, 0x2000), (0x20_0000 - zone, zone), (0x20000 - zone, zone)] {
            self.sound.reserve(a, n);
        }

        self.banks = vec![Bank { ident: -1, ..Bank::default() }; 128];
        self.packets = vec![Packet { ident: -1, data_value: 0, size_value: 0 }; 192];
        self.musics = [LoadedMusic { ident: -1, ..Default::default() }; 2];
        self.tracks = vec![Track::default(); TRACKS_COUNT];
        self.voice_value = std::array::from_fn(|_| Voice { dv: 2, ..Voice::default() });
        for i in 0..24 {
            let t = &mut self.tracks[i];
            (t.voice_value, t.state_value, t.ident) = (24 + i as u8, 17, -1);
        }
        for k in 0..2 {
            let t = &mut self.tracks[TRACK_STREAM + k];
            (t.voice_value, t.state_value, t.ident) = (22 + k as u8, 2, -1);
        }
        self.seq = Default::default();
        for s in 0..2 {
            self.seq[s].ident = -1;
            self.seq[s].vol.val = 0x1F_F000;
        }
        for s in 0..3 {
            self.seq[s].acc_tempo = 1;
        }
        self.seq[2].count_value = 24;
        self.seq[2].tics = 1;
        self.tempo_base = 120;
        self.stream_value = Default::default();
        for f in &mut self.stream_value {
            f.vol.val = 0x03F8_0000;
            f.pan.val = 0x80000;
        }
        self.video = Video { size_value: 0xC800, volume: Ramp { val: 0x07FF_F000, step: 0, rest: 0 }, ..Video::default() };
        self.cross = Ramp::default();
        self.tempo = Ramp::default();
        self.transp = Ramp::default();
        self.resumes = vec![0; 256];
        self.file = [NoteEnFile::default(); 144];
        self.ring_write = 0;
        self.ring_lu = 0;
        self.tasks.clear();
        self.ready = true;
    }

    pub(crate) fn rule_reverb(&mut self, mode: u8) {
        self.mode_reverb = i32::from(mode);
        let p = self.presets_reverb.get(usize::from(mode)).copied().flatten();
        for c in &mut self.spu.cores {
            c.reverb.rule(p);
        }
    }

    // ---- time ----

    /// func_000CD0: one tick of 1/240 s.
    pub(crate) fn tic(&mut self) {
        if self.activity != 0 {
            self.cut_voice();
            self.maj_voice();
        }
        if self.notes_en_file != 0 {
            self.file = [NoteEnFile::default(); 144];
            self.notes_en_file = 0;
        }
        self.seq_short = 2;
        self.advance_sound_effects();
        self.seq_short = 0;
        for s in 0..2 {
            if self.spu.apart == Some(false) {
                break;
            }
            let q = &self.seq[s];
            if q.actives == 0 || s == 0 && q.flags_value & 0x10 != 0 {
                continue;
            }
            self.seq_short = s;
            let tempo = q.tempo.val;
            let mut step = tempo >> 12;
            let rate = self.tempo.val;
            let mul = (rate >> 12) & 0xFFFF;
            if s == 0 && mul != 0 {
                step = if rate < 0 {
                    step.wrapping_mul(mul) >> 16
                } else {
                    (step.wrapping_mul(mul + 1) >> 15) + (tempo >> 12)
                };
            }
            self.seq[s].acc_tempo = self.seq[s].acc_tempo.wrapping_sub(step as i16);
            for _ in 0..256 {
                if self.seq[s].acc_tempo > 0 {
                    break;
                }
                self.seq[s].acc_tempo = self.seq[s].acc_tempo.wrapping_add(300);
                self.advance_music(s);
            }
        }
        self.seq_short = 0;
        self.counter_tics = self.counter_tics.wrapping_add(1);
        if self.counter_tics & 3 == 0 {
            self.fades();
        }
        self.commands();
        if self.stream_value[0].mask_value != 0 || self.stream_value[1].mask_value != 0 {
            self.stream_watch();
        }
        self.status_send();
        self.execute_tasks();
    }

    fn dirty_music(&mut self, s: usize) {
        let base = usize::from(self.seq[s].base);
        for v in &mut self.voice_value {
            if v.track.is_some_and(|p| (base..base + usize::from(self.seq[s].count_value)).contains(&usize::from(p))) {
                v.dirty |= 2;
            }
        }
    }

    /// func_0003E0: fades, every four ticks.
    fn fades(&mut self) {
        if self.cross.rest != 0 {
            self.cross.rest -= 1;
            if self.cross.rest == 0 {
                if self.seq[1].ident >= 0 {
                    self.music_stop(self.seq[1].ident);
                }
            } else {
                self.cross.val = self.cross.val.wrapping_add(self.cross.step);
                self.dirty_music(0);
                self.dirty_music(1);
            }
        }
        self.tempo.advance_value(1);
        if self.transp.advance_value(1) {
            self.recompute_transposed();
        }
        for s in 0..2 {
            if self.seq[s].actives == 0 || self.seq[s].vol.rest == 0 {
                continue;
            }
            self.seq[s].vol.advance_value(1);
            self.dirty_music(s);
            let q = &self.seq[s];
            if q.flags_value & 0x10000 != 0 && q.vol.rest == 0 && q.ident >= 0 {
                let (id, guard_value) = (q.ident, q.flags_value & 0x20000 != 0);
                self.music_stop(id);
                if !guard_value {
                    self.music_forget(id);
                }
            }
        }
        for k in 0..2 {
            if self.stream_value[k].mask_value != 0 {
                let a = self.stream_value[k].vol.advance_value(1);
                let b = self.stream_value[k].pan.advance_value(1);
                if a || b {
                    self.stream_volume(k);
                }
            }
        }
        if self.video.volume.rest != 0 {
            self.video_fade();
        }
    }

    fn execute_tasks(&mut self) {
        let mut i = 0;
        while i < self.tasks.len() && i < 256 {
            let t = self.tasks[i];
            i += 1;
            self.execute(t);
        }
        self.tasks.clear();
        self.finish_jump();
        self.status_send();
    }

    fn execute(&mut self, t: Task) {
        match t {
            Task::NothingValue => {}
            Task::Reverb { core, mode, depth_value } => {
                for c in 0..2 {
                    if core == c as i32 || !(0..2).contains(&core) {
                        let p = self.presets_reverb.get((mode & 15) as usize).copied().flatten();
                        let q = &mut self.spu.cores[c];
                        q.reverb.rule(p);
                        q.active_effects = true;
                        q.evol = [depth_value as u16; 2];
                    }
                }
                self.counter = self.counter.wrapping_add(1);
            }
            Task::Bank { .. } | Task::ExpectedBanks => {
                self.pose_busy(1);
                self.video_stop(false);
                if let Task::Bank { case, id } = t {
                    if (0..10000).contains(&id) {
                        self.charge_bank(case, id);
                    } else {
                        self.error_value(3);
                    }
                } else {
                    for id in std::mem::take(&mut self.expected_value) {
                        if (0..10000).contains(&id) {
                            self.charge_bank(-1, id);
                        } else {
                            self.error_value(3);
                        }
                    }
                }
                self.clear_busy(1);
                self.counter = self.counter.wrapping_add(1);
            }
            Task::MemoryBank => {
                self.pose_busy(0);
                self.video_stop(false);
                let a = self.video_buffer;
                self.memory_bank(a);
                self.counter = self.counter.wrapping_add(1);
                self.clear_busy(0);
            }
            Task::MusicReceived => {
                self.pose_busy(8);
                let a = self.work_buffer;
                let id = i32::from(self.m16(a + 4) as i16);
                self.music_guard_bank(id);
                if self.music_receive(a) {
                    // the bank thread (0x14490) advances the counter
                    self.counter = self.counter.wrapping_add(1);
                }
                self.clear_busy(8);
            }
            Task::MusicDisc => {
                self.pose_busy(9);
                let id = self.music_requested;
                self.music_guard_bank(id);
                // success or failure, the counter advances once
                self.disc_music(id);
                self.counter = self.counter.wrapping_add(1);
                self.clear_busy(9);
            }
            Task::Seb => {
                self.pose_busy(12);
                let a = self.work_buffer;
                self.seb_install(a);
                self.clear_busy(12);
                self.counter = self.counter.wrapping_add(1);
            }
            Task::Packets { size_value, charge } => {
                self.pose_busy(13);
                self.packets_received(size_value);
                if charge {
                    self.execute(Task::ExpectedBanks);
                } else {
                    self.counter = self.counter.wrapping_add(1);
                }
                self.clear_busy(13);
            }
            Task::FirstRead => self.stream_first_read(),
            Task::VoiceDisc(pan, vol) => self.voice_disc(pan, vol),
            Task::VoiceBuffer(i, pan, vol) => self.voice_buffer_value(i, pan, vol),
            Task::VoiceBank(i, pan, vol) => self.voice_bank(i, pan, vol),
            Task::Video(mode) => self.video_start(mode),
            Task::Count => self.counter = self.counter.wrapping_add(1),
        }
    }

    /// Threads 0x14788 / 0x1488C: a replayed music keeps its bank when stopped.
    fn music_guard_bank(&mut self, id: i32) {
        for s in 0..2 {
            let q = &mut self.seq[s];
            let fade = q.flags_value & 0x10000 != 0 || s == 1 && self.cross.rest != 0;
            if q.actives != 0 && q.ident == id && fade {
                q.flags_value |= 0x20000;
            }
        }
    }

    /// Thread 0x149F4: SEP packets into the work buffer.
    pub(crate) fn packets_received(&mut self, size_value: i32) {
        self.clear_error(17);
        let mut rest = size_value;
        let mut a = self.work_buffer;
        while rest > 0 {
            let n = self.m32(a + 12) as i32;
            if self.m32(a) != 0x6553_6553 || self.m32(a + 4) != 0x2020_2070 {
                if rest as u32 >= 17 {
                    self.error_value(17);
                }
                break;
            }
            if n <= 0 || n & 3 != 0 {
                self.error_value(18);
                break;
            }
            let ident = self.m32(a + 8) | 0x8000_0000;
            self.write32(a + 8, ident);
            if !self.packet_register(a) {
                break;
            }
            rest -= n;
            a = a.wrapping_add(n as u32);
        }
    }

    /// Samples remaining before the next tick (timer phase, for the comparisons).
    pub fn align_tic(&mut self, n: u32) {
        self.before_tic = n;
    }

    /// Summary of the sequences, for debugging.
    pub fn resume(&self) -> String {
        let s: Vec<String> = self
            .seq
            .iter()
            .map(|q| {
                format!(
                    "[id {} base {} nb {} actives {} vol {:x}/{} volume {} drap {:x} tempo {:x}]",
                    q.ident, q.base, q.count_value, q.actives, q.vol.val, q.vol.rest, q.volume, q.flags_value, q.tempo.val
                )
            })
            .collect();
        format!("{} crossed {:x}/{} options {:x}", s.join(" "), self.cross.val, self.cross.rest, self.options)
    }

    /// Banks, SEB block, packets and pending jobs, for debugging.
    pub fn resume_sound_effects(&self) -> String {
        let b: Vec<String> = self.banks.iter().filter(|b| b.header != 0).map(|b| format!("{}@{:x}", b.ident, b.header)).collect();
        let k: Vec<String> = self.packets.iter().filter(|p| p.data_value != 0).map(|p| format!("{:x}@{:x}", p.ident & i32::MAX, p.data_value)).collect();
        let sum_value = |a: u32, n: usize| self.memory[a as usize..][..n].iter().fold(0u32, |s, &o| s.wrapping_mul(31).wrapping_add(u32::from(o)));
        format!("banks {} | seb {:x} nb {} sum {:x} | packets {} | errors {:x} counter {} tasks {} ring {}/{}", b.join(" "), self.seb,
            self.m16(self.seb + 0xA), sum_value(self.seb, 0x4000), k.join(" "), self.word_errors, self.counter, self.tasks.len(), self.ring_write, self.ring_lu)
    }

    /// State of a driver voice, for debugging.
    pub fn resume_voice(&self, i: usize) -> String {
        let v = self.voice_value[i];
        let t = v.track.map(|p| self.tracks[usize::from(p)]).unwrap_or_default();
        let s = self.spu.voice_value(i);
        format!(
            "track {:?} note_on {} dv {:x} state {} adsr {:x} | track pos {:x} wait {} prio {} dv {:x} | chip phase {:?} adsr {:x} {:x} nax {:x} lsax {:x} flag {}",
            v.track, v.note_on, v.dv, v.state_value, v.adsr, t.pos, t.wait_value, t.priority, t.dv, s.phase, s.adsr1, s.adsr2, s.nax, s.lsax, s.flags_value
        )
    }

    /// Player volumes, Q15: music, sound effects, spoken voices.
    pub fn rule_gains(&mut self, gains: [i32; 3]) {
        self.player = gains;
        self.sort_voices();
    }

    /// Sound of the films, Q15.
    pub fn film_gain(&mut self, gain: i32) {
        self.spu.film_gain = gain;
    }

    /// Music apart from the rest, advancing `ticks` times out of [`SHARE`](Self::SHARE) ticks of the sound: the rest may then go
    /// faster than it. `None`: everything together, as on the console. True if the music has just been taken apart.
    pub fn music_apart(&mut self, ticks: Option<u32>) -> bool {
        let begins = ticks.is_some() && self.apart.is_none();
        self.apart = ticks.map(|t| t.min(Self::SHARE));
        if ticks.is_none() {
            self.spu.apart = None;
        }
        begins
    }
    pub const SHARE: u32 = 24;

    /// Gives each voice the volume of what it plays. A voice left by its track fades as what it was.
    fn sort_voices(&mut self) {
        let [music, sound_effects, voice_value] = self.player;
        for i in 0..VOICE_COUNT {
            let is = match self.voice_value[i].track {
                Some(p) => self.is_music(p),
                None => self.spu.voice_value(i).active && self.spu.music >> i & 1 != 0,
            };
            self.spu.music = self.spu.music & !(1 << i) | u64::from(is) << i;
            self.spu.gains[i] = if is { music } else { sound_effects };
        }
        self.spu.speakers = 0;
        for k in 0..2 {
            if self.stream_value[k].mask_value != 0 {
                let v = self.voice_stream(k);
                let n = 1 + (self.stream_value[k].flags_value & 1) as usize;
                for i in v..(v + n).min(VOICE_COUNT) {
                    self.spu.gains[i] = voice_value;
                    self.spu.music &= !(1 << i);
                    self.spu.speakers |= 1 << i;
                }
            }
        }
    }

    /// Advances the sound by `output.len() / 2` samples (interleaved stereo, 48 kHz).
    /// `music`: receives the music when it is apart, as much as it has advanced.
    pub fn render(&mut self, output: &mut [i16], music: &mut Vec<i16>) {
        let mut o = 0;
        let total = output.len() & !1;
        while o < total {
            if self.before_tic == 0 {
                if let Some(ticks) = self.apart {
                    self.apart_count += ticks;
                    let plays = self.apart_count >= Self::SHARE;
                    if plays { self.apart_count -= Self::SHARE; }
                    self.spu.apart = Some(plays);
                }
                if self.ready {
                    self.tic();
                    self.sort_voices();
                }
                self.before_tic = crate::spu::BLOCK as u32;
            }
            let n = (self.before_tic as usize).min((total - o) / 2);
            let mut alone = [0i16; 2 * crate::spu::BLOCK];
            let crossed = self.spu.blend_value(&self.memory, &mut output[o..o + 2 * n], &mut alone[..2 * n]);
            if self.spu.apart == Some(true) {
                music.extend_from_slice(&alone[..2 * n]);
            }
            if crossed != 0 {
                self.video_half_buffer(crossed);
                self.status_send();
            }
            o += 2 * n;
            self.before_tic -= n as u32;
        }
    }
}
