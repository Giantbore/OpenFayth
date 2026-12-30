//! Japanese voices: `japanese-voices.bin`, taken from the 2001 Japanese ISO (SLPS-25050).
//!
//! The lines carry the same number on all discs and are stored in 42 archives according to a table
//! (file 17). The game reads them by sectors: those of the extracted file are presented after the disc, starting at
//! `SECTOR_VOICE`. The films have the same length everywhere; only their sound is kept, in packets of four frames.
use crate::iso::Iso;
use std::{fs::File, io::{Error, ErrorKind, Read, Result, Seek, SeekFrom, Write}, path::{Path, PathBuf}, sync::{atomic::{AtomicBool, AtomicU8, Ordering::Relaxed}, Mutex}};

/// First sector of the voices: beyond the end of a single-layer DVD.
pub const SECTOR_VOICE: u32 = 0x24_0000;
pub const NAME: &str = "japanese-voices.bin";
const MARK: &[u8; 8] = b"FFXVOIX1";
const SECTOR_VALUE: u64 = 2048;
const ARCHIVES: usize = 42;
const TABLE_FILE: u32 = 17;
/// One sound block: 256 left samples then 256 right samples.
pub const BLOCK: usize = 512;
/// Blocks per packet of a Japanese film (0x6400 bytes).
const BLOCKS_PACKET: usize = 25;

/// The player wants the Japanese voices.
pub static JAPANESE: AtomicBool = AtomicBool::new(false);
/// Extraction in progress: progress from 1 to 100; 0 = none.
pub static PREPARATION: AtomicU8 = AtomicU8::new(0);
static VOICE: Mutex<Option<Voice>> = Mutex::new(None);

fn invalid(m: &str) -> Error { Error::new(ErrorKind::InvalidData, m) }

/// Archive of the line group `group`: scene voices, then short combat voices.
fn archive_file(group: usize) -> u32 { if group < 21 { 18 + group as u32 } else { 60 + group as u32 } }

/// Rank of a film counted from the end of the table: the same on all discs. `sector_value`: that of its frames.
pub fn film_key(inputs: &[crate::iso::Input], sector_value: u32) -> Option<u32> {
    let i = inputs.iter().rposition(|e| e.sector_value == sector_value && e.disc_size > 0 && !e.separator)?;
    Some((inputs.len() - i) as u32)
}

/// Films on the disc: key, entry of the frame sizes (that of the frames follows).
fn films(iso: &Iso) -> Vec<(u32, u32)> {
    let e = &iso.inputs;
    (e.len().saturating_sub(141)..e.len() - 1)
        .filter(|&i| !e[i].separator && !e[i].compressed && !e[i + 1].separator && !e[i + 1].compressed && (1..200_000).contains(&e[i].disc_size) && e[i + 1].disc_size > 300_000)
        .map(|i| ((e.len() - i - 1) as u32, i as u32)).collect()
}

pub struct Voice {
    file_value: File,
    table: Vec<u8>,
    archives: [u32; ARCHIVES],
    /// Film key, then (position / 16, size) of each sound packet.
    films: Vec<(u32, Vec<(u32, u32)>)>,
    /// Last unpacked packet: movie, rank, samples.
    packet: Option<(u32, usize, Vec<i16>)>,
}

/// Position of line `x` in a table: group, sector in the archive, number of sectors (`SndStreamDVDPos`).
fn line_spoken(table: &[u8], x: u32) -> Option<(usize, u32, u32)> {
    let word_value = |o: usize| table.get(o..o + 2).map(|m| u16::from_le_bytes([m[0], m[1]]) as usize);
    let (group, hundred, rest) = ((x / 10000 % 100) as usize, (x / 100 % 100) as usize, (x % 100) as usize);
    let line_value = |base: usize, i: usize| (i < word_value(base)?).then(|| word_value(base + 2 + 2 * i)).flatten();
    let t = line_value(line_value(0, group)?, hundred)?;
    let start_data = line_value(t, rest).filter(|&d| d != 0xffff)?;
    let next_value = (1..).map(|k| word_value(t + 2 + 2 * (rest + k))).find(|&n| n != Some(0xffff))??;
    Some((group, start_data as u32, next_value.saturating_sub(start_data) as u32))
}

impl Voice {
    pub fn open_data(path_value: &Path) -> Result<Voice> {
        let mut file_value = File::open(path_value)?;
        let mut read_value = |n: usize| -> Result<Vec<u8>> { let mut v = vec![0; n]; file_value.read_exact(&mut v)?; Ok(v) };
        let u32s = |v: Vec<u8>| -> Vec<u32> { v.chunks_exact(4).map(|m| u32::from_le_bytes(m.try_into().unwrap())).collect() };
        if read_value(8)? != MARK { return Err(invalid("not a voice file")); }
        let t = u32s(read_value(8)?);
        if t[0] > 1 << 17 || t[1] > 200 { return Err(invalid("damaged voice file")); }
        let archives = u32s(read_value(4 * ARCHIVES)?).try_into().unwrap();
        let table = read_value(t[0] as usize)?;
        let mut films = Vec::new();
        for _ in 0..t[1] {
            let e = u32s(read_value(8)?);
            if e[1] > 1 << 16 { return Err(invalid("damaged voice file")); }
            films.push((e[0], u32s(read_value(8 * e[1] as usize)?).chunks_exact(2).map(|p| (p[0], p[1])).collect()));
        }
        Ok(Voice { file_value, table, archives, films, packet: None })
    }

    /// Sector (after the disc) and length of line `x`; `None`: absent from the Japanese version.
    pub fn line_spoken(&self, x: u32) -> Option<(u32, u32)> {
        let (g, s, n) = line_spoken(&self.table, x)?;
        Some((SECTOR_VOICE + self.archives.get(g)? + s, n))
    }

    fn read_data(&mut self, position: u64, dst: &mut [u8]) -> Result<()> {
        self.file_value.seek(SeekFrom::Start(position))?;
        self.file_value.read_exact(dst)
    }

    /// Sound of film `key_value` from block `first_value`; silence after the end. False if the film is not in the file.
    pub fn film(&mut self, key_value: u32, first_value: usize, dst: &mut [i16]) -> bool {
        let Some(f) = self.films.iter().position(|f| f.0 == key_value) else { return false };
        for (k, block_value) in dst.chunks_mut(BLOCK).enumerate() {
            let (p, b) = ((first_value + k) / BLOCKS_PACKET, (first_value + k) % BLOCKS_PACKET);
            if self.packet.as_ref().map(|q| (q.0, q.1)) != Some((key_value, p)) {
                let Some(&(position, size_value)) = self.films[f].1.get(p) else { block_value.fill(0); continue };
                let mut raw_value = vec![0; size_value as usize];
                if self.read_data(position as u64 * 16, &mut raw_value).is_err() { return false; }
                let Some(sound) = unfold_value(&raw_value) else { return false };
                self.packet = Some((key_value, p, sound));
            }
            block_value.copy_from_slice(&self.packet.as_ref().unwrap().2[b * BLOCK..][..block_value.len()]);
        }
        true
    }
}

/// Sound packet of a film (16-byte header included): 25 blocks. `None`: unknown format or damaged data.
fn unfold_value(p: &[u8]) -> Option<Vec<i16>> {
    let word_value = |o: usize| Some(u32::from_le_bytes(p.get(o..o + 4)?.try_into().unwrap()));
    let n = BLOCKS_PACKET * BLOCK;
    let sound = match word_value(0)? {
        0x40 => differences(p.get(16..16 + word_value(4)? as usize)?),
        0x50 | 0x51 => differences(&decompress(p.get(16..)?)?),
        0x6400 | 0x8000 | 0x8700 => p.get(16..16 + 2 * n)?.chunks_exact(2).map(|o| i16::from_le_bytes([o[0], o[1]])).collect(),
        _ => return None,
    };
    (sound.len() >= n).then_some(sound)
}

/// `AudioDeltaDecode`: 7-bit deltas, or 15-bit ones on two bytes, from the previous sample.
fn differences(p: &[u8]) -> Vec<i16> {
    let (mut sound, mut i, mut v) = (Vec::with_capacity(p.len()), 0, 0i32);
    while i < p.len() {
        let d = ((p[i] << 1) as i8 >> 1) as i32;
        if p[i] & 0x80 != 0 { v += d; i += 1; } else { v += (d << 8) | p.get(i + 1).copied().unwrap_or(0) as i32; i += 2; }
        v = v as i16 as i32;
        sound.push(v as i16);
    }
    sound
}

/// `sa_decode`: method byte, size, then data as-is (0) or LZ (1 and 2).
fn decompress(p: &[u8]) -> Option<Vec<u8>> {
    let size_value = u32::from_le_bytes(p.get(1..5)?.try_into().unwrap()) as usize;
    let bits = match p[0] { 0 => return Some(p.get(5..5 + size_value)?.to_vec()), 1 => 3, 2 => 4, _ => return None };
    let mut o = p[5..].iter().map(|&b| b as usize);
    let mut v: Vec<u8> = Vec::with_capacity(size_value);
    loop {
        match o.next()? {
            0 => break,
            c if c & 0x80 != 0 => {
                let distance = ((c & ((1 << bits) - 1)) << 8 | o.next()?) + 1;
                for _ in 0..((c & 0x7f) >> bits) + 3 { v.push(if v.len() >= distance { v[v.len() - distance] } else { 0 }); }
            }
            c if c >= 0x7e => {
                let n = if c == 0x7e { o.next()? + 4 } else { o.next()? | o.next()? << 8 };
                let b = o.next()? as u8;
                v.extend(std::iter::repeat(b).take(n));
            }
            c => for _ in 0..c { v.push(o.next()? as u8); },
        }
    }
    (v.len() == size_value).then_some(v)
}

/// True for the 2001 Japanese ISO (the "International" edition has the English voices).
pub fn is_japanese(path_value: &Path) -> bool {
    let read_value = || -> Result<Vec<u8>> {
        let mut f = File::open(path_value)?;
        f.seek(SeekFrom::Start(261 * SECTOR_VALUE))?;
        let mut root_value = vec![0; SECTOR_VALUE as usize];
        f.read_exact(&mut root_value)?;
        Ok(root_value)
    };
    read_value().is_ok_and(|r| r.windows(11).any(|m| m == b"SLPS_250.50"))
}

/// Extracts the voices and the film sound of `iso` to `dest`, first under a temporary name. `advance_value` receives 0 to 1.
pub fn extract_value(iso: &Path, dest: &Path, mut advance_value: impl FnMut(f32)) -> Result<()> {
    let mut disc = Iso::open_data(iso)?;
    let mut reader = File::open(iso)?;
    let mut read_a = |position: u64, n: usize| -> Result<Vec<u8>> { let mut v = vec![0; n]; reader.seek(SeekFrom::Start(position))?; reader.read_exact(&mut v)?; Ok(v) };
    if disc.inputs.len() < 400 { return Err(invalid("file table unreadable")); }
    let table = disc.read_raw(TABLE_FILE)?;
    if line_spoken(&table, 10000).is_none() && !(0..100_000).any(|x| line_spoken(&table, x).is_some()) { return Err(invalid("voice table unreadable")); }
    // sound packets: (position on the ISO, size) without the Dolby track that follows them.
    let mut packets: Vec<(u32, Vec<(u64, u32)>)> = Vec::new();
    for (key_value, i) in films(&disc) {
        let sizes = disc.read_raw(i)?;
        let mut position = disc.inputs[i as usize + 1].sector_value as u64 * SECTOR_VALUE;
        let mut film = Vec::new();
        // The first 32 words are the quantization matrices.
        for t in sizes.chunks_exact(4).skip(32).map(|m| u32::from_le_bytes(m.try_into().unwrap())) {
            if t == 0 { break; }
            let video = u32::from_le_bytes(read_a(position, 4)?.try_into().unwrap());
            if video.saturating_add(32) > t { return Err(invalid("film illisible")); }
            let sound = position + 16 + video as u64;
            let e: Vec<u32> = read_a(sound, 16)?.chunks_exact(4).map(|m| u32::from_le_bytes(m.try_into().unwrap())).collect();
            if e[0] != 0 {
                if e[2] < e[3] || e[2] as u64 + 32 + video as u64 > t as u64 { return Err(invalid("movie sound unreadable")); }
                film.push((sound, 16 + match e[0] { 0x40 | 0x50 | 0x51 => e[2] - e[3], _ => e[2].min(0x6400) }));
            }
            position += t as u64;
        }
        packets.push((key_value, film));
    }
    let header = 16 + 4 * ARCHIVES + table.len() + packets.iter().map(|f| 8 + 8 * f.1.len()).sum::<usize>();
    let sectors = |n: u64| n.div_ceil(SECTOR_VALUE);
    let mut position = sectors(header as u64);
    let mut starts = [0u32; ARCHIVES];
    for (g, d) in starts.iter_mut().enumerate() {
        *d = position as u32;
        position += sectors(disc.inputs[archive_file(g) as usize].disc_size);
    }
    let mut bytes_value = position * SECTOR_VALUE;
    let mut head = MARK.to_vec();
    for v in [table.len() as u32, packets.len() as u32].iter().chain(&starts) { head.extend(v.to_le_bytes()); }
    head.extend(&table);
    for (key_value, film) in &packets {
        head.extend(key_value.to_le_bytes());
        head.extend((film.len() as u32).to_le_bytes());
        for &(_, n) in film {
            head.extend(((bytes_value / 16) as u32).to_le_bytes());
            head.extend(n.to_le_bytes());
            bytes_value += (n as u64).next_multiple_of(16);
        }
    }
    let temporary = dest.with_extension("tmp");
    let write_value = (|| -> Result<()> {
        let mut s = std::io::BufWriter::with_capacity(1 << 20, File::create(&temporary)?);
        let mut done_value = 0u64;
        let mut pose = |s: &mut std::io::BufWriter<File>, v: &[u8], step: u64| -> Result<()> {
            s.write_all(v)?;
            s.write_all(&vec![0; (v.len() as u64).next_multiple_of(step) as usize - v.len()])?;
            done_value += (v.len() as u64).next_multiple_of(step);
            advance_value(done_value as f32 / bytes_value as f32);
            Ok(())
        };
        pose(&mut s, &head, SECTOR_VALUE)?;
        for g in 0..ARCHIVES {
            let e = disc.inputs[archive_file(g) as usize];
            let (start_data, end_value) = (e.sector_value as u64 * SECTOR_VALUE, e.disc_size);
            for p in (0..end_value).step_by(1 << 20) { pose(&mut s, &read_a(start_data + p, (end_value - p).min(1 << 20) as usize)?, SECTOR_VALUE)?; }
        }
        for (_, film) in &packets { for &(p, n) in film { pose(&mut s, &read_a(p, n as usize)?, 16)?; } }
        s.into_inner().map_err(|e| e.into_error())?.sync_all()
    })();
    if let Err(e) = write_value.and_then(|_| std::fs::rename(&temporary, dest)) { let _ = std::fs::remove_file(&temporary); return Err(e); }
    Ok(())
}

fn folders() -> Vec<PathBuf> {
    let mut d = vec![PathBuf::from(".")];
    if let Some(p) = std::env::var_os("FFX_ISO").and_then(|i| Path::new(&i).parent().map(Path::to_path_buf)) { if !p.as_os_str().is_empty() { d.push(p); } }
    d
}

/// At startup: opens the voice file; failing that, if the Japanese ISO is next to the game, builds it without stopping.
pub fn prepare() {
    let force = std::env::var_os("FFX_VOICE_JA").map(PathBuf::from);
    // Whatever its name: the first bytes tell what the file is.
    let renamed = crate::files_with(&folders(), "bin").into_iter().filter(|f| { let mut m = [0; 8]; File::open(f).and_then(|mut f| f.read_exact(&mut m)).is_ok() && m == *MARK });
    for f in force.iter().cloned().chain(folders().into_iter().map(|d| d.join(NAME))).chain(renamed) {
        match Voice::open_data(&f) {
            Ok(v) => { eprintln!("VOICES Japanese: {}", f.display()); *VOICE.lock().unwrap() = Some(v); return; }
            Err(e) if e.kind() == ErrorKind::NotFound => {}
            Err(e) => eprintln!("VOICES {}: {e}", f.display()),
        }
    }
    let iso = folders().iter().filter_map(|d| std::fs::read_dir(d).ok()).flatten().flatten().map(|f| f.path())
        .find(|f| f.extension().is_some_and(|e| e.eq_ignore_ascii_case("iso")) && is_japanese(f));
    let Some(iso) = iso else { return };
    PREPARATION.store(1, Relaxed);
    let _ = std::thread::Builder::new().name("voice".into()).spawn(move || {
        eprintln!("VOICES: extracting from {}", iso.display());
        let r = extract_value(&iso, Path::new(NAME), |f| PREPARATION.store((f * 99.0) as u8 + 1, Relaxed)).and_then(|_| Voice::open_data(Path::new(NAME)));
        match r { Ok(v) => { eprintln!("VOICES: {NAME} ready"); *VOICE.lock().unwrap() = Some(v); } Err(e) => eprintln!("VOICES: extraction failed: {e}") }
        PREPARATION.store(0, Relaxed);
    });
}

pub fn available() -> bool { VOICE.lock().unwrap().is_some() }

fn actives<T>(f: impl FnOnce(&mut Voice) -> T) -> Option<T> {
    if !JAPANESE.load(Relaxed) { return None; }
    VOICE.lock().unwrap().as_mut().map(f)
}

/// Japanese line to play instead of the English one, if the player wants it and it exists.
pub fn line_spoken_chosen(x: u32) -> Option<(u32, u32)> { actives(|v| v.line_spoken(x)).flatten() }

/// Japanese sound of a film, if the player wants it.
pub fn film_chosen(key_value: u32, first_value: usize, dst: &mut [i16]) -> bool { actives(|v| v.film(key_value, first_value, dst)).unwrap_or(false) }

/// Reads sectors located after `SECTOR_VOICE`, even if the player has just switched back to the English voices.
pub fn read_sectors(lsn: u32, dst: &mut [u8]) -> bool {
    VOICE.lock().unwrap().as_mut().is_some_and(|v| v.read_data((lsn - SECTOR_VOICE) as u64 * SECTOR_VALUE, dst).is_ok())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sound_films() {
        assert_eq!(differences(&[0x81, 0x82, 0xff, 0x01, 0x00, 0x7f, 0x00]), [1, 3, 2, 258, 2]);
        // Three bytes as they are, a copy of three bytes, a repetition.
        assert_eq!(decompress(&[2, 11, 0, 0, 0, 3, 7, 8, 9, 0x80, 2, 0x7e, 1, 5, 0]).unwrap(), [7, 8, 9, 7, 8, 9, 5, 5, 5, 5, 5]);
        assert!(decompress(&[2, 9, 0, 0, 0, 3, 7]).is_none());
        assert!(unfold_value(&[0x51, 0, 0]).is_none());
    }

    #[test]
    fn lines_spoken_table() {
        // One group, a hundred, three lines of which one is absent.
        let t: Vec<u8> = [1u16, 4, 1, 8, 3, 0, 0xffff, 5, 9].iter().flat_map(|v| v.to_le_bytes()).collect();
        assert_eq!([0, 1, 2, 3, 100, 10000].map(|x| line_spoken(&t, x)), [Some((0, 0, 5)), None, Some((0, 5, 4)), None, None, None]);
    }

    /// Real discs, if `FFX_ISO_JA` and `FFX_VOICE_TEST` (file to write) are given.
    #[test]
    fn extraction_real() {
        let (Some(iso), Some(dest)) = (std::env::var_os("FFX_ISO_JA"), std::env::var_os("FFX_VOICE_TEST")) else { return };
        assert!(is_japanese(Path::new(&iso)));
        if !Path::new(&dest).exists() { extract_value(Path::new(&iso), Path::new(&dest), |_| ()).unwrap(); }
        let mut v = Voice::open_data(Path::new(&dest)).unwrap();
        let mut e = [0u8; 32];
        let mut n = 0;
        for x in 0..420_000 {
            let Some((s, l)) = v.line_spoken(x) else { continue };
            v.read_data((s - SECTOR_VOICE) as u64 * SECTOR_VALUE, &mut e).unwrap();
            assert!(&e[..2] == b"VS" && e[8..12] == [0; 4] && l > 0, "line_spoken {x}");
            n += 1;
        }
        println!("{n} lines, {} movies", v.films.len());
        let keys_value: Vec<(u32, usize)> = v.films.iter().map(|f| (f.0, f.1.len())).collect();
        for (key_value, packets) in keys_value {
            let mut b = vec![0i16; packets.min(200) * BLOCKS_PACKET * BLOCK];
            assert!(v.film(key_value, 0, &mut b), "movie {key_value}");
            let jumps = b.chunks(256).flat_map(|c| c.windows(2)).filter(|w| w[0].abs_diff(w[1]) > 20000).count();
            assert!(jumps * 10_000 < b.len(), "movie {key_value}: {jumps} jumps");
            if let Some(d) = std::env::var_os("FFX_VOICE_PCM") { std::fs::write(Path::new(&d).join(format!("{key_value}.pcm")), b.iter().flat_map(|e| e.to_le_bytes()).collect::<Vec<u8>>()).unwrap(); }
        }
    }
}
