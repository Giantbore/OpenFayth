//! Native sound (crate `ffx-sound`) in place of the emulated IOP and SPU2: the game keeps the same calls (`lle.rs`).
//! Active by default, `FFX_NATIVE_SOUND=0` keeps the old one; a snapshot recorded with the native sound (block "SONN") also activates it.
use super::lle::IopLle;
use ffx_assets::disc_image::DiscValue;
use ffx_sound::{speech::{Listener, Mouth}, Driver};
use std::io::{Read, Seek, SeekFrom};
use std::sync::{atomic::{AtomicBool, AtomicU8, Ordering::Relaxed}, LazyLock, Mutex};

/// Stereo samples of one VBlank (48 kHz, 50 Hz).
const PER_VBL: usize = 2 * 960;

pub fn wanted() -> bool {
    static ON: LazyLock<bool> = LazyLock::new(|| std::env::var("FFX_NATIVE_SOUND").map_or(true, |v| v != "0"));
    *ON
}

pub fn is_sound_server(sid: u32) -> bool {
    sid == 0x1000 || sid == 0x1001
}

struct Reader(Option<DiscValue>);

impl ffx_sound::DiscValue for Reader {
    fn read_value(&mut self, lsn: u32, dst: &mut [u8]) -> bool {
        if lsn >= ffx_assets::voices::SECTOR_VOICE { return ffx_assets::voices::read_sectors(lsn, dst); }
        let Some(d) = self.0.as_mut() else { return false };
        if d.seek(SeekFrom::Start(u64::from(lsn) * 2048)).is_err() {
            return false;
        }
        let mut lu = 0;
        while lu < dst.len() {
            match d.read(&mut dst[lu..]) {
                Ok(0) => break,
                Ok(n) => lu += n,
                Err(_) => return false,
            }
        }
        dst[lu..].fill(0);
        true
    }
}

/// `irx`: IOPSOUND.IRX read from the player's disc.
pub fn create_value(irx: &[u8]) -> Option<Box<Driver>> {
    let disc = std::env::var("FFX_ISO").ok().and_then(|p| DiscValue::open_data(p).ok());
    Driver::new(irx, Box::new(Reader(disc))).map(Box::new)
}

/// Driver taken over from the loaded state: native block if it exists, otherwise emulated IOP memory and SPU2 registers.
pub fn resume(lle: &mut IopLle, irx: &[u8]) -> bool {
    let Some(mut p) = create_value(irx) else { return false };
    let ok = match (lle.native_state.take(), lle.pcsx2_state.take()) {
        (Some(e), _) => p.restore(&e),
        (None, Some(m)) => m.split_at_checked(0x20_0000).is_some_and(|(iop, spu)| p.import_pcsx2(iop, spu)),
        (None, None) => {
            let mut w = crate::snapshot::W::new();
            lle.emu.spu2.snap_write(&mut w);
            p.import_memory(lle.emu.mem.ram()) && p.import_spu2(&w.b)
        }
    };
    eprintln!("NATIVE SOUND: resumed from the state: {}", if ok { "yes" } else { "FAILED, previous sound kept" });
    if ok {
        lle.native = Some(p);
    }
    ok
}

/// Player volumes in percent: master, music, sound effects, voices (options menu).
pub static VOLUMES: [AtomicU8; 4] = [const { AtomicU8::new(100) }; 4];

/// While the game is accelerated: music at its own speed, sound effects and voices cut.
pub static FAST_MUSIC_NORMAL: AtomicBool = AtomicBool::new(true);
pub static FAST_EFFECTS_CUT: AtomicBool = AtomicBool::new(false);
/// Music kept ready for the speakers, in frames: the 180 ms that the rest of the sound waits too, so that the music passes from
/// one to the other without a hole or a repeat.
const MUSIC_READY: usize = 8640;

/// Shape of the speaking mouth at each of the last VBlanks, latest last; `None` when no voice was playing.
static MOUTHS: Mutex<([Option<Mouth>; MOUTH_DELAY + 1], Option<Listener>)> = Mutex::new(([None; MOUTH_DELAY + 1], None));
/// The sound waits about 180 ms before the speakers, the picture two or three VBlanks; lips lead the sound a little.
const MOUTH_DELAY: usize = 6;

/// Mouth of the voice that the player hears now, if one is playing.
pub fn mouth() -> Option<Mouth> { MOUTHS.lock().unwrap_or_else(|e| e.into_inner()).0[0] }

/// Somebody draws lips: without the detailed models nothing is listened to.
pub static LIPS: AtomicBool = AtomicBool::new(false);

fn listen(p: &mut Driver) {
    let mut speech = std::mem::take(&mut p.spu.speech);
    if !LIPS.load(Relaxed) { speech.clear(); }
    let (last, listener) = &mut *MOUTHS.lock().unwrap_or_else(|e| e.into_inner());
    last.rotate_left(1);
    last[MOUTH_DELAY] = if speech.is_empty() { *listener = None; None } else { Some(listener.get_or_insert_default().listen(&speech)) };
}

/// One sound VBlank; returns the writes to make in the game's RAM.
pub fn turn(p: &mut Driver) -> Vec<(usize, Vec<u8>)> {
    let mut pcm = [0i16; PER_VBL];
    // Signed volumes, as the chip: read unsigned, the weakly negative effects came out at full volume.
    p.spu.volumes = ffx_sound::spu::Volumes::Hardware;
    let fast = crate::frame_pacing::SPEED.load(Relaxed) > 100;
    let cut = fast && FAST_EFFECTS_CUT.load(Relaxed);
    // As much music as the speakers have used since: it keeps its speed whatever that of the game.
    let begins = p.music_apart((fast && FAST_MUSIC_NORMAL.load(Relaxed)).then(|| {
        let wanted = MUSIC_READY.saturating_sub(crate::sound::music_waiting());
        (wanted * Driver::SHARE as usize).div_ceil(PER_VBL / 2) as u32
    }));
    if begins { crate::sound::push_music(&vec![0; 2 * MUSIC_READY.saturating_sub(crate::sound::music_waiting())]); }
    let [general, mut rest @ ..] = [0, 1, 2, 3].map(|i| i32::from(VOLUMES[i].load(Relaxed)) * 0x8000 / 100);
    if cut { rest[1..].fill(0); }
    p.film_gain(if cut { 0 } else { 0x8000 });
    p.rule_gains(rest);
    let mut music = Vec::new();
    p.render(&mut pcm, &mut music);
    listen(p);
    if general != 0x8000 {
        pcm.iter_mut().chain(&mut music).for_each(|s| *s = ((i32::from(*s) * general) >> 15) as i16);
    }
    crate::sound::push_music(&music);
    crate::sound::push_pcm(&pcm);
    writes(p)
}

pub fn writes(p: &mut Driver) -> Vec<(usize, Vec<u8>)> {
    p.writes_ee()
        .into_iter()
        .map(|(a, o)| ((a & 0x01FF_FFFF) as usize, o))
        .filter(|(a, o)| a + o.len() <= 0x0200_0000)
        .collect()
}
