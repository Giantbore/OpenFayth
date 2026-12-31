//! Plain ISO 9660 image (2048-byte sectors) and the checks on the game's program.

use std::collections::HashMap;
use std::fs::File;
use std::io::{Read, Seek, SeekFrom};
use std::path::Path;

use crate::eu::{self, EuTable};
use crate::Error;

pub const SECTOR: u64 = 2048;
pub const ENGLISH: &str = "SCES_504.90";
/// Bytes of code, from 0x1000 in the program file.
pub const CODE_SIZE: usize = 0x20049C;
const CODE_HASH: u64 = 0x259681F7A28C7F30;
/// The European discs share one program (German and Spanish: the same, shifted by 16 instructions).
const SUPPORTED: [&str; 5] = ["SCES_504.90", "SCES_504.91", "SCES_504.92", "SCES_504.93", "SCES_504.94"];
const SHIFTED: [&str; 2] = ["SCES_504.92", "SCES_504.94"];

pub fn language(serial: &str) -> &'static str {
    match serial {
        "SCES_504.90" => "English",
        "SCES_504.91" => "French",
        "SCES_504.92" => "German",
        "SCES_504.93" => "Italian",
        "SCES_504.94" => "Spanish",
        _ => "unknown",
    }
}

fn known(serial: &str) -> &'static str {
    match serial {
        "SCES_504.90" => "PAL, United Kingdom / English",
        "SCES_504.91" => "PAL, France",
        "SCES_504.92" => "PAL, Germany",
        "SCES_504.93" => "PAL, Italy",
        "SCES_504.94" => "PAL, Spain",
        "SLUS_203.12" => "NTSC-U, North America",
        _ => "not a known version of Final Fantasy X",
    }
}

fn le32(data: &[u8], at: usize) -> Result<u32, Error> {
    let bytes = data.get(at..at + 4).ok_or_else(|| Error::new("the disc image is damaged or truncated"))?;
    Ok(u32::from_le_bytes(bytes.try_into().unwrap()))
}

pub struct Disc {
    file: File,
    /// Files of the root folder: name -> (first sector, size).
    files: HashMap<String, (u32, u32)>,
}

impl Disc {
    fn new(path: &Path) -> Result<Disc, Error> {
        let file = File::open(path).map_err(|e| Error::new(format!("cannot open the disc image: {e}")))?;
        let mut disc = Disc { file, files: HashMap::new() };
        let pvd = disc.sectors(16, 1)?;
        if pvd.get(1..6) != Some(b"CD001".as_slice()) {
            return Err(Error::new(format!(
                "{} is not an ISO 9660 image with 2048-byte sectors.\nRaw (.bin/.cue) and compressed (.chd, .cso) images must be converted to .iso first.",
                path.display()
            )));
        }
        let (lsn, size) = (le32(&pvd, 158)?, le32(&pvd, 166)?);
        if size > 1 << 20 {
            return Err(Error::new("the disc image is damaged (root folder too large)"));
        }
        let data = disc.sectors(lsn as u64, (size as u64).div_ceil(SECTOR))?;
        for base in (0..data.len()).step_by(SECTOR as usize) {
            let mut p = base;
            while p < base + SECTOR as usize && data.get(p).is_some_and(|&n| n != 0) {
                let length = data.get(p + 32).copied().unwrap_or(0) as usize;
                let raw = data.get(p + 33..p + 33 + length).unwrap_or(&[]);
                let name = String::from_utf8_lossy(raw).split(';').next().unwrap_or("").to_ascii_uppercase();
                disc.files.insert(name, (le32(&data, p + 2)?, le32(&data, p + 10)?));
                p += data[p] as usize;
            }
        }
        Ok(disc)
    }

    /// `count` sectors from `lsn`; fewer bytes at the end of the image.
    pub fn sectors(&mut self, lsn: u64, count: u64) -> Result<Vec<u8>, Error> {
        let error = |e: std::io::Error| Error::new(format!("cannot read the disc image: {e}"));
        self.file.seek(SeekFrom::Start(lsn * SECTOR)).map_err(error)?;
        let mut data = Vec::new();
        (&mut self.file).take(count * SECTOR).read_to_end(&mut data).map_err(error)?;
        Ok(data)
    }

    /// Bytes up to the end of the last file of the game's own table: an unfinished copy starts well, then freezes the game.
    fn needed(&mut self) -> Result<u64, Error> {
        let table = self.sectors(280, 64)?;
        let mut last = 0;
        for word in table.chunks_exact(4) {
            let sector = u32::from_le_bytes(word.try_into().unwrap()) & 0x3F_FFFF;
            if sector < last {
                break;
            }
            last = sector;
        }
        Ok(last as u64 * SECTOR)
    }

    fn read(&mut self, name: &str) -> Result<Vec<u8>, Error> {
        let &(lsn, size) =
            self.files.get(name).ok_or_else(|| Error::new(format!("{name} is missing from the disc")))?;
        if size > 64 << 20 {
            return Err(Error::new(format!("the disc image is damaged ({name} is too large)")));
        }
        let mut data = self.sectors(lsn as u64, (size as u64).div_ceil(SECTOR))?;
        data.truncate(size as usize);
        Ok(data)
    }
}

/// The value of `BOOT2 = cdrom0:\NAME` in SYSTEM.CNF.
fn boot_name(text: &[u8]) -> Option<String> {
    let text = String::from_utf8_lossy(text);
    text.match_indices("BOOT2").find_map(|(at, key)| {
        let rest = text[at + key.len()..].trim_start().strip_prefix('=')?.trim_start().strip_prefix("cdrom0:")?;
        let rest = rest.strip_prefix('\\').unwrap_or(rest);
        let name: String =
            rest.chars().take_while(|&c| c.is_ascii_uppercase() || c.is_ascii_digit() || c == '_' || c == '.').collect();
        (!name.is_empty()).then_some(name)
    })
}

/// FNV-1a of the code, one word at a time.
fn code_hash(elf: &[u8]) -> u64 {
    elf[0x1000..0x1000 + CODE_SIZE].chunks_exact(4).fold(0xCBF29CE484222325, |h, w| {
        (h ^ u32::from_le_bytes(w.try_into().unwrap()) as u64).wrapping_mul(0x100000001B3)
    })
}

pub struct Opened {
    pub disc: Disc,
    /// The program, brought to the translated addresses.
    pub elf: Vec<u8>,
    pub serial: String,
    /// Only for the German and Spanish discs.
    pub eu: Option<EuTable>,
}

pub fn open(path: &Path) -> Result<Opened, Error> {
    let mut disc = Disc::new(path)?;
    let serial = if disc.files.contains_key("SYSTEM.CNF") { boot_name(&disc.read("SYSTEM.CNF")?) } else { None };
    let serial = match serial {
        Some(s) if SUPPORTED.contains(&s.as_str()) => s,
        other => {
            let what = match other {
                Some(s) => format!("{s} ({})", known(&s)),
                None => "unknown (no SYSTEM.CNF)".to_string(),
            };
            return Err(Error::new(format!(
                "this disc is not supported.\nFound:    {what}\nRequired: a European (PAL) disc ({})",
                SUPPORTED.join(", ")
            )));
        }
    };
    let (have, need) = (disc.file.metadata().map_or(u64::MAX, |m| m.len()), disc.needed()?);
    if have < need {
        return Err(Error::new(format!(
            "this disc image is incomplete: {have} bytes instead of at least {need}. Copy the disc again."
        )));
    }
    let mut elf = disc.read(&serial)?;
    let mut table = None;
    if SHIFTED.contains(&serial.as_str()) {
        let t = eu::table()?;
        elf = eu::unshift_program(&elf, &t)?;
        table = Some(t);
    }
    if elf.len() < 0x1000 + CODE_SIZE || code_hash(&elf) != CODE_HASH {
        return Err(Error::new(format!(
            "{serial} was found, but its code is not the expected one (modified or damaged image, or unknown revision)."
        )));
    }
    Ok(Opened { disc, elf, serial, eu: table })
}
