//! The Android application: the shell made by `android/build_apk.sh --shell` (interface, SDL2), the engine and the game code
//! library built on this computer, and a signature (APK Signature Scheme v2, ECDSA P-256 with SHA-256).

use std::fs::{self, File};
use std::io::{self, Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};

use p256::ecdsa::{signature::Signer as _, Signature, SigningKey};
use p256::pkcs8::EncodePublicKey as _;
use sha2::{Digest as _, Sha256};
use zip::write::SimpleFileOptions;

const ENGINE: &str = "lib/arm64-v8a/libmain.so";
const LIBRARY: &str = "lib/arm64-v8a/libgame_code.so";
/// Present if the player agreed to keep logs: the first value of the choice in the application's settings.
const KEEP_LOGS: &str = "assets/keep-logs";
const ECDSA_SHA256: u32 = 0x0201;
const BLOCK_V2: u32 = 0x7109_871a;
const MAGIC: &[u8; 16] = b"APK Sig Block 42";

fn other(e: impl std::fmt::Display) -> io::Error {
    io::Error::other(e.to_string())
}

/// `key`: file of the signing key, made at the first use. The same key is needed to update an installed application.
pub fn build(shell: &Path, engine: &Path, library: &Path, keep_logs: bool, key: &Path, out: &Path) -> io::Result<()> {
    let part = out.with_extension("part");
    let result = add_libraries(shell, engine, library, keep_logs, &part).and_then(|()| sign(&part, &signing_key(key)?));
    if let Err(e) = result {
        let _ = fs::remove_file(&part);
        return Err(e);
    }
    fs::rename(part, out)
}

/// Whether an application built earlier holds a game code library.
pub fn has_library(apk: &Path) -> bool {
    File::open(apk).ok().and_then(|f| zip::ZipArchive::new(f).ok()).is_some_and(|mut z| z.by_name(LIBRARY).is_ok())
}

/// Takes the game code library out of an application built earlier.
pub fn take_library(apk: &Path, out: &Path) -> io::Result<()> {
    let mut archive = zip::ZipArchive::new(File::open(apk)?).map_err(other)?;
    let mut entry = archive.by_name(LIBRARY).map_err(other)?;
    io::copy(&mut entry, &mut File::create(out)?).map(drop)
}

fn add_libraries(shell: &Path, engine: &Path, library: &Path, keep_logs: bool, out: &Path) -> io::Result<()> {
    let mut source = zip::ZipArchive::new(File::open(shell)?).map_err(other)?;
    let mut target = zip::ZipWriter::new(io::BufWriter::new(File::create(out)?));
    let stored = |name: &str| {
        // Android maps these files directly: resources on 4 bytes, libraries on a page.
        SimpleFileOptions::default().compression_method(zip::CompressionMethod::Stored).with_alignment(if name.ends_with(".so") { 16384 } else { 4 })
    };
    for i in 0..source.len() {
        let mut entry = source.by_index(i).map_err(other)?;
        let name = entry.name().to_string();
        if name == ENGINE || name == LIBRARY {
            return Err(other("the application shell already holds a game"));
        }
        if entry.compression() == zip::CompressionMethod::Stored {
            target.start_file(&name, stored(&name)).map_err(other)?;
            io::copy(&mut entry, &mut target)?;
        } else {
            target.raw_copy_file(entry).map_err(other)?;
        }
    }
    for (name, file) in [(ENGINE, engine), (LIBRARY, library)] {
        target.start_file(name, stored(name)).map_err(other)?;
        io::copy(&mut File::open(file)?, &mut target)?;
    }
    if keep_logs {
        target.start_file(KEEP_LOGS, stored(KEEP_LOGS)).map_err(other)?;
    }
    target.finish().map_err(other)?.flush()
}

/// The player's own folder for the key, so that games built in different folders install over one another.
fn personal_key() -> Option<PathBuf> {
    let folder = |name: &str| std::env::var_os(name).map(PathBuf::from).filter(|p| p.is_absolute());
    let base = if cfg!(windows) { folder("APPDATA") } else { folder("XDG_DATA_HOME").or_else(|| Some(folder("HOME")?.join(".local/share"))) };
    Some(base?.join("OpenFayth").join("android-signing.key"))
}

/// The key beside the game, else the player's, else a new one; then kept in both places.
fn signing_key(file: &Path) -> io::Result<SigningKey> {
    let personal = personal_key();
    let known = [Some(file), personal.as_deref()].into_iter().flatten().find_map(|f| Some((f, fs::read(f).ok()?)));
    let key = match known {
        Some((from, bytes)) => SigningKey::from_slice(&bytes).map_err(|_| other(format!("{} is damaged", from.display())))?,
        None => SigningKey::random(&mut p256::elliptic_curve::rand_core::OsRng),
    };
    if !file.exists() {
        fs::write(file, key.to_bytes())?;
    }
    if let Some(copy) = personal.filter(|p| !p.exists()) {
        // Only a convenience: the key beside the game is enough.
        let _ = copy.parent().map(fs::create_dir_all).transpose().and_then(|_| fs::write(&copy, key.to_bytes()));
    }
    Ok(key)
}

/// One DER element.
fn der(tag: u8, content: &[u8]) -> Vec<u8> {
    let mut out = vec![tag];
    match content.len() {
        n @ 0..=127 => out.push(n as u8),
        n @ 128..=255 => out.extend([0x81, n as u8]),
        n => out.extend([0x82, (n >> 8) as u8, n as u8]),
    }
    out.extend(content);
    out
}

/// A certificate signed by its own key: Android only compares it with that of the installed application.
fn certificate(key: &SigningKey) -> io::Result<Vec<u8>> {
    let algorithm = der(0x30, &der(0x06, &[0x2a, 0x86, 0x48, 0xce, 0x3d, 0x04, 0x03, 0x02])); // ecdsa-with-SHA256
    let common_name = der(0x30, &[der(0x06, &[0x55, 0x04, 0x03]), der(0x0c, b"OpenFayth, built by its player")].concat());
    let name = der(0x30, &der(0x31, &common_name));
    let validity = der(0x30, &[der(0x17, b"200101000000Z"), der(0x18, b"20591231235959Z")].concat());
    let public = key.verifying_key().to_public_key_der().map_err(other)?;
    let body = der(0x30, &[der(0xa0, &der(0x02, &[2])), der(0x02, &[1]), algorithm.clone(), name.clone(), validity, name, public.as_bytes().to_vec()].concat());
    let signature: Signature = key.sign(&body);
    let bits = [&[0][..], signature.to_der().as_bytes()].concat();
    Ok(der(0x30, &[body, algorithm, der(0x03, &bits)].concat()))
}

/// Length on 4 bytes, then the content.
fn sized(content: &[u8]) -> Vec<u8> {
    [&(content.len() as u32).to_le_bytes()[..], content].concat()
}

/// Digest of the three parts of the file, by pieces of 1 MB.
fn digest(file: &mut File, directory: u64, end: &[u8], length: u64) -> io::Result<[u8; 32]> {
    let (mut pieces, mut count) = (Vec::new(), 0u32);
    let mut piece = |data: &[u8]| {
        let mut h = Sha256::new();
        h.update([0xa5]);
        h.update((data.len() as u32).to_le_bytes());
        h.update(data);
        pieces.extend(h.finalize());
        count += 1;
    };
    let mut buffer = vec![0; 1 << 20];
    for (from, to) in [(0, directory), (directory, length)] {
        file.seek(SeekFrom::Start(from))?;
        let mut left = to - from;
        while left > 0 {
            let n = left.min(1 << 20) as usize;
            file.read_exact(&mut buffer[..n])?;
            piece(&buffer[..n]);
            left -= n as u64;
        }
    }
    piece(end);
    let mut h = Sha256::new();
    h.update([0x5a]);
    h.update(count.to_le_bytes());
    h.update(&pieces);
    Ok(h.finalize().into())
}

/// Puts the signature between the files of the archive and its directory.
fn sign(apk: &Path, key: &SigningKey) -> io::Result<()> {
    let mut file = File::options().read(true).write(true).open(apk)?;
    let size = file.metadata()?.len();
    // The archive was just written without a comment: its last 22 bytes are the end record.
    let mut end = [0; 22];
    file.seek(SeekFrom::Start(size.checked_sub(22).ok_or_else(|| other("not an archive"))?))?;
    file.read_exact(&mut end)?;
    if end[..4] != *b"PK\x05\x06" {
        return Err(other("unexpected end of the archive"));
    }
    let directory = u64::from(u32::from_le_bytes([end[16], end[17], end[18], end[19]]));
    let hash = digest(&mut file, directory, &end, size - 22)?;

    let algorithm = ECDSA_SHA256.to_le_bytes();
    let digests = sized(&sized(&[&algorithm[..], &sized(&hash)].concat()));
    let certificates = sized(&sized(&certificate(key)?));
    let signed = [digests, certificates, sized(&[])].concat();
    let signature: Signature = key.sign(&signed);
    let signatures = sized(&sized(&[&algorithm[..], &sized(signature.to_der().as_bytes())].concat()));
    let public = key.verifying_key().to_public_key_der().map_err(other)?;
    let signer = [sized(&signed), signatures, sized(public.as_bytes())].concat();
    let value = sized(&sized(&signer));

    let pair = [&(value.len() as u64 + 4).to_le_bytes()[..], &BLOCK_V2.to_le_bytes(), &value].concat();
    let length = (pair.len() as u64 + 24).to_le_bytes();
    let block = [&length[..], &pair, &length, MAGIC].concat();

    let mut central = Vec::new();
    file.seek(SeekFrom::Start(directory))?;
    (&mut file).take(size - 22 - directory).read_to_end(&mut central)?;
    end[16..20].copy_from_slice(&u32::try_from(directory + block.len() as u64).map_err(other)?.to_le_bytes());
    file.seek(SeekFrom::Start(directory))?;
    file.write_all(&[block, central, end.to_vec()].concat())
}
