//! Complete state of the player (except tables and disc, supplied at creation).

use crate::reader::{state_fields, State, Reader};
use crate::driver::Driver;

const MARK: [u8; 8] = *b"FFXSON01";

state_fields!(Driver: spu, memory, ready, voice_value, tracks, seq, seq_short, file, file_temp, notes_en_file, activity,
    flags_value, dirty, maj_dv, cross, tempo, transp, tempo_base, acceleration, mode_output, options, mute_value,
    mode_reverb, reverb_stream, counter_tics, random_no, tics_music, tics_jump, measurements_a_skip,
    jump_request, resumes, heap_value, sound, banks, packets, musics, expected_value, seb, table_banks,
    table_musics, base_banks, base_musics, music_requested, stream_value, transfers, half, stream_buffer,
    stream_lsn, read_in_course, video, work_buffer, video_buffer, voice_buffer, counter, word_busy,
    word_errors, words_value, status_dirty, status_address, ring_write, ring_lu, tasks, writes, before_tic);

impl Driver {
    pub fn save(&self) -> Vec<u8> {
        let mut w = MARK.to_vec();
        self.write_value(&mut w);
        w
    }

    /// `false` if the data is not a complete state of this version.
    pub fn restore(&mut self, d: &[u8]) -> bool {
        if d.get(..8) != Some(&MARK[..]) {
            return false;
        }
        let mut r = Reader::new(&d[8..]);
        self.read_value(&mut r);
        self.spu.reverb_resume(&self.presets_reverb, self.mode_reverb);
        let whole = !r.ko && r.rest() == 0;
        // States recorded before 1.3.7 may hold a music left behind by a jump: it silenced all the following ones.
        if whole && !self.jump_request {
            self.release_jump();
        }
        whole
    }
}
