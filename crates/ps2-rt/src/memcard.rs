//! "Real" PS2 memory card (host folder): mcserv server of the libmc client.
//!
//! The game (FFX) embeds its own libmc; its functions are decompiled in
//! `ghidra_out/t15_mcf.c` and send RPC packets to the client 0x78c000 with
//! EXACTLY the ps2sdk structures (ee/rpc/memorycard):
//!
//! * function 0xfe  = INIT      -> recv = {result, mcserv version, mcman version}
//! * function 0x01  = GET_INFO  (desc_param)
//! * function 0x02  = OPEN      (name_param; flags |= 0x40 = folder creation)
//! * function 0x03  = CLOSE     (desc_param: fd)
//! * function 0x04  = SEEK      (desc_param: fd, offset, origin)
//! * function 0x05  = READ      (desc_param: fd, size, EE buffer, EE param)
//! * function 0x06  = WRITE     (desc_param: fd, size, origin, EE buffer, data[16])
//! * function 0x0a  = FLUSH     (desc_param: fd)
//! * function 0x0b  = MKDIR     (name_param)
//! * function 0x0c  = CH_DIR    (name_param; +16 = current directory buffer)
//! * function 0x0d  = GET_DIR   (name_param: +8 mode, +12 maxent, +16 EE table)
//! * function 0x0e  = SET_INFO  (name_param: +16 = EE sceMcTblGetDir)
//! * function 0x0f  = DELETE    (name_param)
//! * function 0x10  = FORMAT    (desc_param: port, slot)
//! * function 0x11  = UNFORMAT  (desc_param: port, slot)
//! * function 0x12  = GET_ENT   (name_param: path)
//!
//! Locations (globals of the game's libmc, see decompilation):
//!   0x0078c080 desc_param_t  (= pointer to send for the "desc" functions)
//!   0x0078c0b0 name_param    (= pointer to send for the "name" functions)
//!   0x0078c028/2c/30         = EE pointers type/free/format of sceMcGetInfo
//!   0x0078c500 mcEndParam    (= desc.param, 0xc0 bytes: result of the reads)
//!
//! Data transfers go by EE address contained in the packet:
//! on write, the first `origin` bytes travel in `data[16]` of the packet
//! and the rest is read from EE RAM at `buffer`; on read, the server writes
//! to `buffer`. This is what the SIF DMA of the real console does.

use std::collections::HashMap;
use std::fs::{self, File, OpenOptions};
use std::io::{Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard, OnceLock};

// ---------------------------------------------------------------------------
// mcserv function numbers (XMCMAN/XMCSERV table of ps2sdk libmc.c)
// ---------------------------------------------------------------------------
pub const FNO_INIT: u32 = 0xfe;
pub const FNO_GET_INFO: u32 = 0x01;
pub const FNO_OPEN: u32 = 0x02;
pub const FNO_CLOSE: u32 = 0x03;
pub const FNO_SEEK: u32 = 0x04;
pub const FNO_READ: u32 = 0x05;
pub const FNO_WRITE: u32 = 0x06;
pub const FNO_FLUSH: u32 = 0x0a;
pub const FNO_MKDIR: u32 = 0x0b;
pub const FNO_CHDIR: u32 = 0x0c;
pub const FNO_GET_DIR: u32 = 0x0d;
pub const FNO_SET_INFO: u32 = 0x0e;
pub const FNO_DELETE: u32 = 0x0f;
pub const FNO_FORMAT: u32 = 0x10;
pub const FNO_UNFORMAT: u32 = 0x11;
pub const FNO_GET_ENT: u32 = 0x12;
pub const FNO_CHG_PRIORITY: u32 = 0x14;

// Old MCSERV/MCMAN protocol (libmc automatically picks the right set
// of numbers after the init RPC). We accept them too: some versions of the
// FFX libmc still call the "0x7x" functions.
pub const OLD_FNO_INIT: u32 = 0x70;
pub const OLD_FNO_OPEN: u32 = 0x71;
pub const OLD_FNO_CLOSE: u32 = 0x72;
pub const OLD_FNO_READ: u32 = 0x73;
pub const OLD_FNO_WRITE: u32 = 0x74;
pub const OLD_FNO_SEEK: u32 = 0x75;
pub const OLD_FNO_GET_DIR: u32 = 0x76;
pub const OLD_FNO_FORMAT: u32 = 0x77;
pub const OLD_FNO_GET_INFO: u32 = 0x78;
pub const OLD_FNO_DELETE: u32 = 0x79;
pub const OLD_FNO_FLUSH: u32 = 0x7a;
pub const OLD_FNO_CHDIR: u32 = 0x7b;
pub const OLD_FNO_SET_INFO: u32 = 0x7c;
pub const OLD_FNO_UNFORMAT: u32 = 0x80;

// Numbers returned by sceMcSync (libmc.h, MC_FUNC_NUMBERS)
pub const CMD_NONE: i32 = 0x00;
pub const CMD_GET_INFO: i32 = 0x01;
pub const CMD_OPEN: i32 = 0x02;
pub const CMD_CLOSE: i32 = 0x03;
pub const CMD_SEEK: i32 = 0x04;
pub const CMD_READ: i32 = 0x05;
pub const CMD_WRITE: i32 = 0x06;
pub const CMD_FLUSH: i32 = 0x0a;
pub const CMD_MK_DIR: i32 = 0x0b;
pub const CMD_CH_DIR: i32 = 0x0c;
pub const CMD_GET_DIR: i32 = 0x0d;
pub const CMD_SET_INFO: i32 = 0x0e;
pub const CMD_DELETE: i32 = 0x0f;
pub const CMD_FORMAT: i32 = 0x10;
pub const CMD_UNFORMAT: i32 = 0x11;
pub const CMD_GET_ENT: i32 = 0x12;
pub const CMD_CHG_PRIORITY: i32 = 0x14;

// ps2sdk error codes (libmc-common.h)
pub const RES_OK: i32 = 0;
pub const RES_NO_FORMAT: i32 = -2;
pub const RES_FULL: i32 = -3;
pub const RES_NO_ENTRY: i32 = -4;
pub const RES_DENIED: i32 = -5;
pub const RES_NOT_EMPTY: i32 = -6;
pub const RES_TOO_MANY: i32 = -7;

// PS2 8 MB card: 0x1F00 free clusters (~7936 KB) on an empty card.
const FREE_CLUSTERS_EMPTY: i32 = 0x1f00;
const MAX_OPEN: usize = 32;
// mcserv/xmcserv announces 1024 free directory entries on an empty card
// (see ps2xIOP/modules/mcserv.cpp, Operation::GetEnt).
const MAX_ENTRIES: usize = 1024;

// Entry attributes (not the 64 bytes of sceMcTblGetDir)
const ATTR_FILE: u16 = 0x0001 | 0x0002 | 0x0010 | 0x0080 | 0x8000; // R|W|file|closed|exists
const ATTR_DIR: u16 = 0x0001 | 0x0002 | 0x0020 | 0x8000; // R|W|subdir|exists

// Globals of the game's libmc.
const G_TYPE_PTR: u32 = 0x0078_c028;
const G_FREE_PTR: u32 = 0x0078_c02c;
const G_FMT_PTR: u32 = 0x0078_c030;

// ---------------------------------------------------------------------------
// EE memory access (implemented for the runtime's Ctx and for the tests)
// ---------------------------------------------------------------------------
pub trait Mem {
    fn mc_rd(&self, addr: u32, len: usize) -> Vec<u8>;
    fn mc_wr(&mut self, addr: u32, d: &[u8]);
}

impl Mem for crate::Ctx {
    fn mc_rd(&self, addr: u32, len: usize) -> Vec<u8> {
        let a = addr & 0x1fff_ffff;
        (0..len as u32).map(|k| self.rb(a.wrapping_add(k))).collect()
    }
    fn mc_wr(&mut self, addr: u32, d: &[u8]) {
        let a = addr & 0x1fff_ffff;
        for (k, b) in d.iter().enumerate() {
            self.wb(a.wrapping_add(k as u32), *b);
        }
    }
}

fn rd32<M: Mem + ?Sized>(m: &M, a: u32) -> u32 {
    let b = m.mc_rd(a, 4);
    u32::from_le_bytes([b[0], b[1], b[2], b[3]])
}

fn wr32<M: Mem + ?Sized>(m: &mut M, a: u32, v: u32) {
    m.mc_wr(a, &v.to_le_bytes());
}

fn rd_cstr<M: Mem + ?Sized>(m: &M, a: u32, max: usize) -> String {
    let b = m.mc_rd(a, max);
    let end = b.iter().position(|&c| c == 0).unwrap_or(max);
    String::from_utf8_lossy(&b[..end]).to_string()
}

// ---------------------------------------------------------------------------
// Card state
// ---------------------------------------------------------------------------
struct OpenFile {
    f: File,
    path: PathBuf,
    /// Working copy of a file open for writing: it replaces `path` only on close, so a cut
    /// or a full disk leaves the old save intact. `None` = read only.
    tmp: Option<PathBuf>,
    modify: bool,
    /// First write error: closing returns it and abandons the copy.
    error_value: i32,
}

/// Suffix of the working copies (hidden from the game, overwritten at the next write if the program was cut).
const SUFFIX_TMP: &str = ".new";

pub(crate) fn tmp_name(p: &Path) -> PathBuf {
    let mut s = p.as_os_str().to_os_string();
    s.push(SUFFIX_TMP);
    PathBuf::from(s)
}

/// Moves `tmp` in place of `target_value` (existing or not, Windows included). Under Windows an antivirus may hold the
/// file for a moment: a few attempts before giving up.
pub(crate) fn replace_value(tmp: &Path, target_value: &Path) -> std::io::Result<()> {
    let mut trial = 0;
    loop {
        match fs::rename(tmp, target_value) {
            Ok(()) => return Ok(()),
            Err(_) if cfg!(windows) && trial < 10 => {
                trial += 1;
                std::thread::sleep(std::time::Duration::from_millis(50));
            }
            Err(e) => return Err(e),
        }
    }
}

/// Data actually on disk; some file systems cannot do it, which is not a failure.
fn synchronise(f: &File) -> std::io::Result<()> {
    match f.sync_all() {
        Err(e) if matches!(e.kind(), std::io::ErrorKind::InvalidInput | std::io::ErrorKind::Unsupported) => Ok(()),
        r => r,
    }
}

/// Opens the working copy of `host`, filled with its current content unless `empty_value` (empty).
fn open_copy(host: &Path, empty_value: bool) -> std::io::Result<(File, PathBuf)> {
    let old_data = match fs::metadata(host) {
        Ok(md) if md.permissions().readonly() => {
            return Err(std::io::Error::new(std::io::ErrorKind::PermissionDenied, "read-only file"));
        }
        Ok(_) if !empty_value => fs::read(host)?,
        _ => Vec::new(),
    };
    let tmp = tmp_name(host);
    let mut f = OpenOptions::new().read(true).write(true).create(true).truncate(true).open(&tmp)?;
    if let Err(e) = f.write_all(&old_data).and_then(|_| f.seek(SeekFrom::Start(0))) {
        drop(f);
        let _ = fs::remove_file(&tmp);
        return Err(e);
    }
    Ok((f, tmp))
}

/// Logs a disk error (never swallowed) and translates it into an mcserv code so that the game shows the failure.
fn failure(what_value: &str, p: &Path, e: &std::io::Error) -> i32 {
    eprintln!("MEMORY CARD: {what_value} impossible ({}): {e}", p.display());
    let full_value: &[i32] = if cfg!(windows) { &[112, 39] } else { &[28, 122] }; // ENOSPC/EDQUOT, ERROR_DISK_FULL
    if e.raw_os_error().map_or(false, |c| full_value.contains(&c)) {
        RES_FULL
    } else if e.kind() == std::io::ErrorKind::NotFound {
        RES_NO_ENTRY
    } else {
        RES_DENIED
    }
}

/// A save folder of a PlayStation 2 game ("BESCES-50491..."): the only thing that format, the free space and a change
/// of folder touch. The card's folder is chosen by the player and may hold other files.
fn is_game_save(name: &str) -> bool {
    let code = ["BE", "BA", "BI"].iter().find_map(|p| name.strip_prefix(p)).unwrap_or(name);
    ["SCES", "SLES", "SCUS", "SLUS", "SLPS", "SLPM", "SCPS", "SCAJ"].iter().any(|c| code.starts_with(c))
}

/// The save folders of the card in `root`.
fn save_folders(root: &Path) -> std::io::Result<Vec<fs::DirEntry>> {
    let mut saves = Vec::new();
    for e in fs::read_dir(root)? {
        let e = e?;
        if is_game_save(&e.file_name().to_string_lossy()) {
            saves.push(e);
        }
    }
    Ok(saves)
}

/// Copies the content of a save folder into the empty folder `to`, without the working copies.
fn copy_folder(from: &Path, to: &Path) -> std::io::Result<()> {
    for e in fs::read_dir(from)? {
        let e = e?;
        let name = e.file_name();
        if name.to_string_lossy().ends_with(SUFFIX_TMP) {
            continue;
        }
        let (source, target) = (e.path(), to.join(&name));
        if source.is_dir() {
            fs::create_dir(&target)?;
            copy_folder(&source, &target)?;
        } else {
            fs::copy(&source, &target)?;
        }
    }
    Ok(())
}

pub struct Mc {
    root: PathBuf,
    cwd: String,
    formatted: bool,
    files: HashMap<i32, OpenFile>,
    next_fd: i32,
    dir_cursor: usize,
    dir_key: String,
    /// Last processed function (mcserv function number) and its result.
    last_fno: u32,
    last_cmd: i32,
    pub last_result: i32,
    trace: bool,
}

impl Mc {
    pub fn new(root: PathBuf) -> Self {
        let trace = std::env::var("FFX_MC_TRACE").map(|v| v != "0").unwrap_or(false);
        if let Err(e) = fs::create_dir_all(&root) {
            failure("folder creation", &root, &e);
        }
        Mc {
            root,
            cwd: "/".to_string(),
            formatted: true,
            files: HashMap::new(),
            next_fd: 0,
            dir_cursor: 0,
            dir_key: String::new(),
            last_fno: 0,
            last_cmd: CMD_NONE,
            last_result: RES_OK,
            trace,
        }
    }

    pub fn root(&self) -> &PathBuf {
        &self.root
    }

    /// Moves the card to the folder `new`: copies there the saves that it does not have (the old folder keeps its
    /// files, nothing is overwritten), then uses it. Returns the number of saves copied.
    pub fn change_folder(&mut self, new: &Path) -> std::io::Result<usize> {
        if !self.files.is_empty() {
            return Err(std::io::Error::other("a file of the card is open"));
        }
        fs::create_dir_all(new)?;
        let new_real = fs::canonicalize(new)?;
        // No old folder (erased during the game): nothing to copy.
        let old_real = fs::canonicalize(&self.root).ok();
        if let Some(old_real) = &old_real {
            if *old_real == new_real {
                return Ok(0);
            }
            if new_real.starts_with(old_real) || old_real.starts_with(&new_real) {
                return Err(std::io::Error::other("one folder is inside the other"));
            }
        }
        let probe = new.join(format!("openfayth-probe-{}{SUFFIX_TMP}", std::process::id()));
        OpenOptions::new().write(true).create_new(true).open(&probe)?;
        fs::remove_file(&probe)?;
        let saves = if old_real.is_some() { save_folders(&self.root)? } else { Vec::new() };
        let mut copied = 0;
        for e in saves {
            let (name, source) = (e.file_name(), e.path());
            let target = new.join(&name);
            if !source.is_dir() || name.to_string_lossy().ends_with(SUFFIX_TMP) || target.exists() {
                continue;
            }
            // Copied beside, then renamed: a cut leaves no half save under the name that the game reads.
            let mut part = name.clone();
            part.push(format!(".{}", std::process::id()));
            let tmp = tmp_name(&new.join(part));
            fs::create_dir(&tmp)?;
            if let Err(err) = copy_folder(&source, &tmp).and_then(|_| replace_value(&tmp, &target)) {
                let _ = fs::remove_dir_all(&tmp);
                return Err(err);
            }
            copied += 1;
        }
        self.root = new.to_path_buf();
        self.cwd = "/".to_string();
        self.dir_cursor = 0;
        self.dir_key.clear();
        Ok(copied)
    }

    pub fn cwd(&self) -> &str {
        &self.cwd
    }

    pub fn last_cmd(&self) -> i32 {
        self.last_cmd
    }

    // -- paths ------------------------------------------------------------
    /// Normalized absolute PS2 path ("/DIR/FILE", without "." or "..").
    fn resolve(&self, name: &str) -> String {
        let mut parts: Vec<&str> = Vec::new();
        if !name.starts_with('/') {
            for seg in self.cwd.split('/').filter(|s| !s.is_empty()) {
                parts.push(seg);
            }
        }
        for seg in name.split('/') {
            if seg.is_empty() || seg == "." {
                continue;
            }
            if seg == ".." {
                parts.pop();
                continue;
            }
            parts.push(seg);
        }
        format!("/{}", parts.join("/"))
    }

    fn host_path(&self, ps2: &str) -> PathBuf {
        let mut p = self.root.clone();
        for seg in ps2.split('/').filter(|s| !s.is_empty() && *s != "." && *s != "..") {
            p.push(seg);
        }
        p
    }

    fn used_kb(&self) -> i32 {
        fn walk(p: &PathBuf) -> u64 {
            let mut total = 0;
            if let Ok(rd) = fs::read_dir(p) {
                for e in rd.flatten() {
                    let path = e.path();
                    if path.is_dir() {
                        total += walk(&path);
                    } else if path.to_string_lossy().ends_with(SUFFIX_TMP) {
                        continue;
                    } else if let Ok(md) = e.metadata() {
                        total += md.len();
                    }
                }
            }
            total
        }
        let saves = save_folders(&self.root).unwrap_or_default();
        ((saves.iter().map(|e| walk(&e.path())).sum::<u64>() + 1023) / 1024) as i32
    }

    fn free_clusters(&self) -> i32 {
        (FREE_CLUSTERS_EMPTY - self.used_kb()).max(0)
    }

    // -- directory entry ----------------------------------------------
    fn entry_bytes(name: &str, size: u32, attr: u16) -> [u8; 64] {
        let mut e = [0u8; 64];
        // sceMcStDateTime : Resv2, Sec, Min, Hour, Day, Month, Year(u16)
        let date = [0u8, 0, 0, 12, 14, 11];
        e[0..6].copy_from_slice(&date);
        e[6..8].copy_from_slice(&2026u16.to_le_bytes());
        e[8..14].copy_from_slice(&date);
        e[14..16].copy_from_slice(&2026u16.to_le_bytes());
        e[16..20].copy_from_slice(&size.to_le_bytes());
        e[20..22].copy_from_slice(&attr.to_le_bytes());
        let n = name.as_bytes();
        let n = &n[..n.len().min(31)];
        e[32..32 + n.len()].copy_from_slice(n);
        e
    }

    fn list_matches(&self, dir: &str, pat: &str) -> Vec<(String, u32, u16)> {
        let mut out: Vec<(String, u32, u16)> = Vec::new();
        let hp = self.host_path(dir);
        let wildcard = pat.contains('*') || pat.contains('?') || pat.is_empty();
        if wildcard {
            // As with the other names, only if the pattern covers them: the game looks for "BESCES-50491FF0906??" and takes
            // a save number from the returned name.
            out.extend([".", ".."].into_iter().filter(|n| glob_match(pat, n)).map(|n| (n.to_string(), 0, ATTR_DIR)));
            if let Ok(rd) = fs::read_dir(&hp) {
                let mut names: Vec<(String, u32, u16)> = Vec::new();
                for e in rd.flatten() {
                    let nm = e.file_name().to_string_lossy().to_string();
                    if !glob_match(pat, &nm) || nm.ends_with(SUFFIX_TMP) {
                        continue;
                    }
                    let md = match e.metadata() {
                        Ok(m) => m,
                        Err(_) => continue,
                    };
                    if md.is_dir() {
                        names.push((nm, 0, ATTR_DIR));
                    } else {
                        names.push((nm, md.len() as u32, ATTR_FILE));
                    }
                }
                names.sort_by(|a, b| a.0.cmp(&b.0));
                out.extend(names);
            }
        } else if let Ok(md) = fs::metadata(hp.join(pat)) {
            let attr = if md.is_dir() { ATTR_DIR } else { ATTR_FILE };
            let size = if md.is_dir() { 0 } else { md.len() as u32 };
            out.push((pat.to_string(), size, attr));
        }
        out
    }

    /// Closes without saving: all the files, or only the working copy of `target_value`.
    fn abandon(&mut self, target_value: Option<&Path>) {
        self.files.retain(|_, of| {
            if target_value.map_or(false, |p| of.tmp.is_none() || of.path.as_path() != p) {
                return true;
            }
            if let Some(t) = &of.tmp {
                let _ = fs::remove_file(t);
            }
            false
        });
    }

    fn create_folder(&self, host: &Path) -> i32 {
        // Card folder erased during the game: recreate it (a failure shows on the next line).
        let _ = fs::create_dir_all(&self.root);
        match fs::create_dir(host) {
            Ok(()) => RES_OK,
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => RES_OK,
            Err(e) => failure("folder creation", host, &e),
        }
    }

    // -- operations ---------------------------------------------------------
    pub fn get_info<M: Mem + ?Sized>(&mut self, m: &mut M, send: u32) -> i32 {
        // mcDescParam_t : fd @0, port @4, slot @8.
        let port = rd32(m, send + 4);
        let slot = rd32(m, send + 8);
        let free = self.free_clusters();
        // Output pointers of the game's libmc (may be null).
        let p_type = rd32(m, G_TYPE_PTR);
        let p_free = rd32(m, G_FREE_PTR);
        let p_fmt = rd32(m, G_FMT_PTR);
        let r = if port > 1 || slot > 0 { RES_NO_ENTRY } else { RES_OK };
        let (ty, fr, fm) = if r == RES_OK { (2u32, free as u32, 1u32) } else { (0, 0, 0) };
        if p_type != 0 {
            wr32(m, p_type, ty);
        }
        if p_free != 0 {
            wr32(m, p_free, fr);
        }
        if p_fmt != 0 {
            wr32(m, p_fmt, fm);
        }
        // mcEndParam2_t (0xc0) : type @0, free @4, formatted @144.
        let param = rd32(m, send + 28);
        if param != 0 {
            m.mc_wr(param, &[0u8; 0xc0]);
            wr32(m, param, ty);
            wr32(m, param + 4, fr);
            wr32(m, param + 144, fm);
        }
        self.trace_line(&format!("getinfo port={port} slot={slot} type={ty} free={fr} fmt={fm}"));
        r
    }

    pub fn open<M: Mem + ?Sized>(&mut self, m: &mut M, send: u32) -> i32 {
        let port = rd32(m, send);
        let slot = rd32(m, send + 4);
        let flags = rd32(m, send + 8);
        let name = rd_cstr(m, send + 20, 1024);
        if port > 1 || slot > 0 {
            return RES_NO_ENTRY;
        }
        if name.is_empty() {
            return RES_NO_ENTRY;
        }
        let ps2 = self.resolve(&name);
        let host = self.host_path(&ps2);
        // flags & 0x40: directory creation (libmc mcMkDir).
        if flags & 0x40 != 0 {
            let r = self.create_folder(&host);
            self.trace_line(&format!("mkdir '{ps2}' flags=0x{flags:x} -> {r}"));
            self.last_cmd = CMD_MK_DIR;
            return r;
        }
        let write_value = flags & (0x0002 | 0x0200 | 0x0400) != 0;
        if write_value {
            // Descriptor left open after a failure (the game does not close it): the new attempt replaces it.
            self.abandon(Some(&host));
        }
        if self.files.len() >= MAX_OPEN {
            return RES_TOO_MANY;
        }
        if host.is_dir() {
            return RES_DENIED;
        }
        let exists_value = host.exists();
        if !exists_value {
            // Creation ONLY on O_CREAT (0x0200): an open for reading or
            // for writing without O_CREAT on a missing file returns -4.
            if flags & 0x0200 != 0 {
                if let Some(p) = host.parent() {
                    let _ = fs::create_dir_all(p);
                }
            } else {
                self.trace_line(&format!("open '{ps2}' flags=0x{flags:x} -> -4 (absent)"));
                return RES_NO_ENTRY;
            }
        }
        // Read (flags 1): no write right requested; a protected save loads anyway.
        // sceMcFile0400 (= O_TRUNC): the working copy starts empty.
        let open_value = if write_value {
            open_copy(&host, flags & 0x0400 != 0).map(|(f, t)| (f, Some(t)))
        } else {
            File::open(&host).map(|f| (f, None))
        };
        let (mut f, tmp) = match open_value {
            Ok(x) => x,
            Err(e) => return failure("ouverture", &host, &e),
        };
        // O_APPEND: the following writes start at the end of the file.
        if flags & 0x0800 != 0 {
            if f.seek(SeekFrom::End(0)).is_err() {
                return RES_DENIED;
            }
        }
        let fd = self.next_fd;
        self.next_fd += 1;
        let modify = !exists_value || flags & 0x0400 != 0;
        self.files.insert(fd, OpenFile { f, path: host, tmp, modify, error_value: RES_OK });
        self.trace_line(&format!("open '{ps2}' flags=0x{flags:x} -> fd={fd}"));
        fd
    }

    pub fn close<M: Mem + ?Sized>(&mut self, m: &mut M, send: u32) -> i32 {
        let fd = rd32(m, send) as i32;
        let Some(OpenFile { f, path, tmp, modify, error_value }) = self.files.remove(&fd) else {
            return RES_NO_ENTRY;
        };
        let Some(tmp) = tmp else { return RES_OK };
        if error_value != RES_OK || !modify {
            drop(f);
            let _ = fs::remove_file(&tmp);
            return error_value;
        }
        let sync = synchronise(&f);
        drop(f);
        if let Err(e) = sync.and_then(|_| replace_value(&tmp, &path)) {
            let _ = fs::remove_file(&tmp);
            return failure("record", &path, &e);
        }
        // The rename itself on disk (power cut); not applicable under Windows.
        #[cfg(unix)]
        {
            if let Some(d) = path.parent().and_then(|d| File::open(d).ok()) {
                let _ = d.sync_all();
            }
        }
        self.trace_line(&format!("close fd={fd} -> saved {}", path.display()));
        RES_OK
    }

    pub fn seek<M: Mem + ?Sized>(&mut self, m: &mut M, send: u32) -> i32 {
        let fd = rd32(m, send) as i32;
        let offset = rd32(m, send + 16) as i32;
        let origin = rd32(m, send + 20) as i32;
        let of = match self.files.get_mut(&fd) {
            Some(o) => o,
            None => return RES_NO_ENTRY,
        };
        let pos = match origin {
            0 => SeekFrom::Start(offset.max(0) as u64),
            1 => SeekFrom::Current(offset as i64),
            2 => SeekFrom::End(offset as i64),
            _ => return RES_NO_ENTRY,
        };
        match of.f.seek(pos) {
            Ok(p) => p as i32,
            Err(_) => RES_NO_ENTRY,
        }
    }

    pub fn read<M: Mem + ?Sized>(&mut self, m: &mut M, send: u32) -> i32 {
        let fd = rd32(m, send) as i32;
        let size = rd32(m, send + 12) as i32;
        let buf = rd32(m, send + 24);
        // The server writes directly into the game's EE RAM (SIF DMA).
        let param = rd32(m, send + 28);
        if param != 0 {
            m.mc_wr(param, &[0u8; 0xc0]);
        }
        let of = match self.files.get_mut(&fd) {
            Some(o) => o,
            None => return RES_NO_ENTRY,
        };
        if size <= 0 {
            return RES_OK;
        }
        let mut data = vec![0u8; size as usize];
        let n = match of.f.read(&mut data) {
            Ok(n) => n,
            Err(e) => return failure("read", &of.path, &e),
        };
        if buf != 0 && n > 0 {
            m.mc_wr(buf, &data[..n]);
        }
        self.trace_line(&format!("read fd={fd} size={size} buf=0x{buf:08x} -> {n}"));
        n as i32
    }

    pub fn write<M: Mem + ?Sized>(&mut self, m: &mut M, send: u32) -> i32 {
        let fd = rd32(m, send) as i32;
        let size = rd32(m, send + 12) as i32;
        let origin = rd32(m, send + 20) as i32;
        let buf = rd32(m, send + 24);
        if size < 0 || origin < 0 || origin > 16 {
            return RES_NO_ENTRY;
        }
        let mut data = m.mc_rd(send + 32, origin as usize);
        if size > 0 && buf != 0 {
            data.extend(m.mc_rd(buf, size as usize));
        } else if size > 0 {
            data.extend(std::iter::repeat(0u8).take(size as usize));
        }
        let of = match self.files.get_mut(&fd) {
            Some(o) => o,
            None => return RES_NO_ENTRY,
        };
        let off = match of.f.stream_position() {
            Ok(p) => p,
            Err(_) => return RES_NO_ENTRY,
        };
        let cur_len = of.f.metadata().map(|m| m.len()).unwrap_or(off);
        let res = match of.f.write_all(&data).and_then(|_| of.f.flush()) {
            Ok(()) => {
                if !data.is_empty() {
                    of.modify = true;
                    // PS2/mcserv: a write EXTENDS the size to the end of the
                    // write if it goes beyond, but never truncates the end of the
                    // file by writing in the middle or by rewriting a header.
                    // (truncation only via O_TRUNC at open.)
                    // Size = max(current size, end of the write).
                    let end = off + data.len() as u64;
                    let new_len = cur_len.max(end);
                    if new_len != cur_len {
                        let _ = of.f.set_len(new_len);
                    }
                }
                data.len() as i32
            }
            Err(e) => {
                of.error_value = failure("write", &of.path, &e);
                of.error_value
            }
        };
        self.trace_line(&format!(
            "write fd={fd} size={size} origin={origin} buf=0x{buf:08x} -> {res}"
        ));
        res
    }

    pub fn flush<M: Mem + ?Sized>(&mut self, m: &mut M, send: u32) -> i32 {
        let fd = rd32(m, send) as i32;
        match self.files.get_mut(&fd) {
            Some(of) if of.tmp.is_none() => RES_OK, // read-only: Windows would refuse
            Some(of) => match synchronise(&of.f) {
                Ok(()) => RES_OK,
                Err(e) => {
                    of.error_value = failure("write", &of.path, &e);
                    of.error_value
                }
            },
            None => RES_NO_ENTRY,
        }
    }

    pub fn chdir<M: Mem + ?Sized>(&mut self, m: &mut M, send: u32) -> i32 {
        let name = rd_cstr(m, send + 20, 1024);
        let ps2 = self.resolve(&name);
        let host = self.host_path(&ps2);
        if host.is_dir() {
            self.cwd = ps2.clone();
            let src = rd32(m, send + 16);
            if src != 0 {
                let bytes = ps2.as_bytes();
                m.mc_wr(src, bytes);
                m.mc_wr(src + bytes.len() as u32, &[0u8]);
            }
            self.trace_line(&format!("chdir '{ps2}' -> 0"));
            RES_OK
        } else {
            self.trace_line(&format!("chdir '{ps2}' -> -4"));
            RES_NO_ENTRY
        }
    }

    pub fn get_dir<M: Mem + ?Sized>(&mut self, m: &mut M, send: u32) -> i32 {
        let port = rd32(m, send);
        let slot = rd32(m, send + 4);
        let mode = rd32(m, send + 8);
        let maxent = rd32(m, send + 12) as i32;
        let table = rd32(m, send + 16);
        let name = rd_cstr(m, send + 20, 1024);
        if port > 1 || slot > 0 {
            return RES_NO_ENTRY;
        }
        let abs = self.resolve(&name);
        let (dir, pat) = match abs.rfind('/') {
            Some(i) => (abs[..i].to_string(), abs[i + 1..].to_string()),
            None => ("/".to_string(), abs.clone()),
        };
        // Missing folder -> -4 (sceMcResNoEntry), as ps2sdk.
        if !self.host_path(&dir).is_dir() {
            self.trace_line(&format!("getdir '{abs}' -> -4 (folder absent)"));
            return RES_NO_ENTRY;
        }
        if mode == 0 || self.dir_key != abs {
            self.dir_cursor = 0;
            self.dir_key = abs.clone();
        }
        let all = self.list_matches(&dir, &pat);
        let start = self.dir_cursor.min(all.len());
        let n = if maxent <= 0 { 0 } else { (all.len() - start).min(maxent as usize) };
        // mcserv writes the whole table: unused entries must
        // be zero (the game may scan maxent entries without looking at the
        // returned count). The size is bounded to avoid a RAM overflow.
        if table != 0 && maxent > 0 {
            let zero = (maxent as usize).min(512) * 64;
            m.mc_wr(table, &vec![0u8; zero]);
        }
        for (k, (nm, size, attr)) in all[start..start + n].iter().enumerate() {
            let e = Mc::entry_bytes(nm, *size, *attr);
            if table != 0 {
                m.mc_wr(table + (k * 64) as u32, &e);
            }
        }
        self.dir_cursor = start + n;
        self.trace_line(&format!("getdir '{abs}' mode={mode} maxent={maxent} -> {n}"));
        n as i32
    }

    pub fn set_file_info<M: Mem + ?Sized>(&mut self, m: &mut M, send: u32) -> i32 {
        let name = rd_cstr(m, send + 20, 1024);
        let ps2 = self.resolve(&name);
        let host = self.host_path(&ps2);
        if host.exists() {
            self.trace_line(&format!("setinfo '{ps2}' -> 0"));
            RES_OK
        } else {
            RES_NO_ENTRY
        }
    }

    pub fn delete<M: Mem + ?Sized>(&mut self, m: &mut M, send: u32) -> i32 {
        let name = rd_cstr(m, send + 20, 1024);
        let ps2 = self.resolve(&name);
        let host = self.host_path(&ps2);
        if !host.exists() {
            self.trace_line(&format!("delete '{ps2}' -> -4"));
            return RES_NO_ENTRY;
        }
        if host.is_dir() {
            let non_empty = fs::read_dir(&host)
                .map(|mut rd| rd.next().is_some())
                .unwrap_or(false);
            if non_empty {
                self.trace_line(&format!("delete '{ps2}' -> -6 (not empty)"));
                return RES_NOT_EMPTY;
            }
            let r = fs::remove_dir(&host).map_or_else(|e| failure("suppression", &host, &e), |_| RES_OK);
            self.trace_line(&format!("delete '{ps2}' -> {r}"));
            return r;
        }
        let r = fs::remove_file(&host).map_or_else(|e| failure("suppression", &host, &e), |_| RES_OK);
        self.trace_line(&format!("delete '{ps2}' -> {r}"));
        r
    }

    pub fn format<M: Mem + ?Sized>(&mut self, _m: &mut M, _send: u32) -> i32 {
        self.abandon(None);
        // Only the saves: the folder is chosen by the player and may hold other files.
        for e in save_folders(&self.root).unwrap_or_default() {
            if e.file_type().is_ok_and(|t| t.is_dir()) {
                if let Err(err) = fs::remove_dir_all(e.path()) {
                    failure("suppression", &e.path(), &err);
                }
            }
        }
        let _ = fs::create_dir_all(&self.root);
        self.cwd = "/".to_string();
        self.formatted = true;
        self.trace_line("format -> 0");
        RES_OK
    }

    pub fn get_ent_space<M: Mem + ?Sized>(&mut self, m: &mut M, send: u32) -> i32 {
        let name = rd_cstr(m, send + 20, 1024);
        let ps2 = self.resolve(&name);
        let host = self.host_path(&ps2);
        if !host.is_dir() {
            return RES_NO_ENTRY;
        }
        let used = fs::read_dir(&host).map(|r| r.count()).unwrap_or(0);
        ((MAX_ENTRIES.saturating_sub(used)) as i32).max(0)
    }

    // -- aiguillage ---------------------------------------------------------
    pub fn is_formatted(&self) -> bool {
        self.formatted
    }

    fn cmd_of(fno: u32) -> i32 {
        match fno {
            FNO_GET_INFO => CMD_GET_INFO,
            FNO_OPEN => CMD_OPEN,
            FNO_CLOSE => CMD_CLOSE,
            FNO_SEEK => CMD_SEEK,
            FNO_READ => CMD_READ,
            FNO_WRITE => CMD_WRITE,
            FNO_FLUSH => CMD_FLUSH,
            FNO_MKDIR => CMD_MK_DIR,
            FNO_CHDIR => CMD_CH_DIR,
            FNO_GET_DIR => CMD_GET_DIR,
            FNO_SET_INFO => CMD_SET_INFO,
            FNO_DELETE => CMD_DELETE,
            FNO_FORMAT => CMD_FORMAT,
            FNO_UNFORMAT => CMD_UNFORMAT,
            FNO_GET_ENT => CMD_GET_ENT,
            FNO_CHG_PRIORITY | OLD_FNO_INIT => CMD_NONE,
            OLD_FNO_OPEN => CMD_OPEN,
            OLD_FNO_CLOSE => CMD_CLOSE,
            OLD_FNO_READ => CMD_READ,
            OLD_FNO_WRITE => CMD_WRITE,
            OLD_FNO_SEEK => CMD_SEEK,
            OLD_FNO_GET_DIR => CMD_GET_DIR,
            OLD_FNO_FORMAT => CMD_FORMAT,
            OLD_FNO_GET_INFO => CMD_GET_INFO,
            OLD_FNO_DELETE => CMD_DELETE,
            OLD_FNO_FLUSH => CMD_FLUSH,
            OLD_FNO_CHDIR => CMD_CH_DIR,
            OLD_FNO_SET_INFO => CMD_SET_INFO,
            OLD_FNO_UNFORMAT => CMD_UNFORMAT,
            _ => CMD_NONE,
        }
    }

    /// Translates the numbers of the old mcserv to those of xmcserv.
    fn normalize_fno(fno: u32) -> u32 {
        match fno {
            OLD_FNO_INIT => FNO_INIT,
            OLD_FNO_OPEN => FNO_OPEN,
            OLD_FNO_CLOSE => FNO_CLOSE,
            OLD_FNO_READ => FNO_READ,
            OLD_FNO_WRITE => FNO_WRITE,
            OLD_FNO_SEEK => FNO_SEEK,
            OLD_FNO_GET_DIR => FNO_GET_DIR,
            OLD_FNO_FORMAT => FNO_FORMAT,
            OLD_FNO_GET_INFO => FNO_GET_INFO,
            OLD_FNO_DELETE => FNO_DELETE,
            OLD_FNO_FLUSH => FNO_FLUSH,
            OLD_FNO_CHDIR => FNO_CHDIR,
            OLD_FNO_SET_INFO => FNO_SET_INFO,
            OLD_FNO_UNFORMAT => FNO_UNFORMAT,
            other => other,
        }
    }

    fn fno_name(fno: u32) -> &'static str {
        match fno {
            FNO_INIT => "INIT",
            FNO_GET_INFO => "GET_INFO",
            FNO_OPEN => "OPEN",
            FNO_CLOSE => "CLOSE",
            FNO_SEEK => "SEEK",
            FNO_READ => "READ",
            FNO_WRITE => "WRITE",
            FNO_FLUSH => "FLUSH",
            FNO_MKDIR => "MKDIR",
            FNO_CHDIR => "CHDIR",
            FNO_GET_DIR => "GET_DIR",
            FNO_SET_INFO => "SET_INFO",
            FNO_DELETE => "DELETE",
            FNO_FORMAT => "FORMAT",
            FNO_UNFORMAT => "UNFORMAT",
            FNO_GET_ENT => "GET_ENT",
            FNO_CHG_PRIORITY => "CHG_PRIORITY",
            OLD_FNO_INIT => "OLD_INIT",
            OLD_FNO_OPEN => "OLD_OPEN",
            OLD_FNO_CLOSE => "OLD_CLOSE",
            OLD_FNO_READ => "OLD_READ",
            OLD_FNO_WRITE => "OLD_WRITE",
            OLD_FNO_SEEK => "OLD_SEEK",
            OLD_FNO_GET_DIR => "OLD_GET_DIR",
            OLD_FNO_FORMAT => "OLD_FORMAT",
            OLD_FNO_GET_INFO => "OLD_GET_INFO",
            OLD_FNO_DELETE => "OLD_DELETE",
            OLD_FNO_FLUSH => "OLD_FLUSH",
            OLD_FNO_CHDIR => "OLD_CHDIR",
            OLD_FNO_SET_INFO => "OLD_SET_INFO",
            OLD_FNO_UNFORMAT => "OLD_UNFORMAT",
            _ => "UNKNOWN",
        }
    }

    fn trace_line(&self, s: &str) {
        if self.trace {
            eprintln!("MC-TRACE {s}");
        }
    }

    /// Handles an RPC call from the libmc client 0x78c000.
    pub fn handle<M: Mem + ?Sized>(&mut self, m: &mut M, send: u32, recv: u32, raw_fno: u32) -> i32 {
        let fno = Self::normalize_fno(raw_fno);
        let words: Vec<u32> = if self.trace {
            (0..9).map(|k| rd32(m, send + 4 * k)).collect()
        } else {
            Vec::new()
        };
        if self.trace {
            let w: Vec<String> = words.iter().map(|v| format!("{v:08x}")).collect();
            eprintln!(
                "MC-RPC cmd=0x{raw_fno:02x} ({}) send=0x{send:08x} recv=0x{recv:08x} params=[{}]",
                Self::fno_name(raw_fno),
                w.join(" ")
            );
        }
        self.last_fno = fno;
        // Before the call: `open` puts CMD_MK_DIR there for a folder creation. Overwriting it afterwards made
        // sceMcSync return "0" (a different command) when the creation had failed.
        self.last_cmd = Mc::cmd_of(fno);
        let r = match fno {
            FNO_INIT => {
                // mcRpcStat_t: result 0, mcserv version, mcman version.
                let mut b = [0u8; 12];
                b[4..8].copy_from_slice(&0x20au32.to_le_bytes());
                b[8..12].copy_from_slice(&0x20eu32.to_le_bytes());
                if recv != 0 {
                    m.mc_wr(recv, &b);
                }
                self.abandon(None);
                self.cwd = "/".to_string();
                self.formatted = true;
                self.trace_line("init -> versions mcserv 0x20a / mcman 0x20e");
                RES_OK
            }
            FNO_GET_INFO => self.get_info(m, send),
            FNO_OPEN => self.open(m, send),
            FNO_CLOSE => self.close(m, send),
            FNO_SEEK => self.seek(m, send),
            FNO_READ => self.read(m, send),
            FNO_WRITE => self.write(m, send),
            FNO_FLUSH => self.flush(m, send),
            FNO_MKDIR => {
                let port = rd32(m, send);
                let slot = rd32(m, send + 4);
                let name = rd_cstr(m, send + 20, 1024);
                let ps2 = self.resolve(&name);
                let host = self.host_path(&ps2);
                if port > 1 || slot > 0 {
                    RES_NO_ENTRY
                } else {
                    self.create_folder(&host)
                }
            }
            FNO_CHDIR => self.chdir(m, send),
            FNO_GET_DIR => self.get_dir(m, send),
            FNO_SET_INFO => self.set_file_info(m, send),
            FNO_DELETE => self.delete(m, send),
            FNO_FORMAT => self.format(m, send),
            FNO_UNFORMAT => {
                self.formatted = false;
                RES_OK
            }
            FNO_GET_ENT => self.get_ent_space(m, send),
            FNO_CHG_PRIORITY => RES_OK,
            _ => {
                self.trace_line(&format!("fno=0x{fno:02x} unknown -> 0 (success without data)"));
                RES_OK
            }
        };
        // The function's result travels in recv (m_rpc_rdata.m_result).
        if recv != 0 {
            wr32(m, recv, r as u32);
        }
        if self.trace {
            eprintln!(
                "MC-RPC DONE cmd=0x{raw_fno:02x} ({}) result={} last_cmd=0x{:02x}",
                Self::fno_name(raw_fno),
                r,
                Self::cmd_of(fno)
            );
        }
        self.last_result = r;
        r
    }
}

/// Does the pattern contain PS2 wildcards ('*' and '?')?
fn glob_match(pat: &str, name: &str) -> bool {
    if pat.is_empty() || pat == "*" {
        return true;
    }
    fn go(p: &[u8], n: &[u8]) -> bool {
        if p.is_empty() {
            return n.is_empty();
        }
        match p[0] {
            b'*' => go(&p[1..], n) || (!n.is_empty() && go(p, &n[1..])),
            b'?' => !n.is_empty() && go(&p[1..], &n[1..]),
            c => !n.is_empty() && n[0] == c && go(&p[1..], &n[1..]),
        }
    }
    go(pat.as_bytes(), name.as_bytes())
}

// ---------------------------------------------------------------------------
// Global runtime state (used by lib.rs)
// ---------------------------------------------------------------------------
pub fn global() -> MutexGuard<'static, Mc> {
    static MC: OnceLock<Mutex<Mc>> = OnceLock::new();
    MC.get_or_init(|| {
        let root = std::env::var("FFX_MC_DIR").unwrap_or_else(|_| "./memcard0".to_string());
        if std::env::var("FFX_MC_TRACE").map(|v| v != "0").unwrap_or(false) {
            eprintln!("MC-RPC memory card root = {root}");
        }
        Mutex::new(Mc::new(PathBuf::from(root)))
    })
    .lock()
    .unwrap_or_else(|e| e.into_inner())
}

/// The folder of the card at present.
pub fn folder() -> PathBuf {
    global().root.clone()
}

/// See `Mc::change_folder`.
pub fn change_folder(new: &Path) -> std::io::Result<usize> {
    global().change_folder(new)
}

/// RPC call from the libmc client (cd 0x78c000). Returns the mcserv result.
pub fn rpc_call<M: Mem + ?Sized>(m: &mut M, send: u32, recv: u32, fno: u32) -> i32 {
    global().handle(m, send, recv, fno)
}

/// Result recorded for a function number returned by sceMcSync.
pub fn result_for_cmd(cmd: i32) -> i32 {
    let mc = global();
    if mc.last_cmd == cmd {
        mc.last_result
    } else {
        RES_OK
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Ram(Vec<u8>);
    impl Mem for Ram {
        fn mc_rd(&self, a: u32, n: usize) -> Vec<u8> {
            self.0[a as usize..a as usize + n].to_vec()
        }
        fn mc_wr(&mut self, a: u32, d: &[u8]) {
            self.0[a as usize..a as usize + d.len()].copy_from_slice(d);
        }
    }
    const P: u32 = 0x100;
    const D: u32 = 0x1000;

    fn map_value(name_value: &str) -> (Mc, Ram, PathBuf) {
        let r = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(format!("test_map_{name_value}_{}", std::process::id()));
        let _ = fs::remove_dir_all(&r);
        (Mc::new(r.clone()), Ram(vec![0; 0x2000]), r)
    }
    fn open_data(mc: &mut Mc, m: &mut Ram, name_value: &str, flags: u32) -> i32 {
        m.mc_wr(P, &[0; 0x500]);
        wr32(m, P + 8, flags);
        m.mc_wr(P + 20, name_value.as_bytes());
        mc.handle(m, P, 0, FNO_OPEN)
    }
    fn write_value(mc: &mut Mc, m: &mut Ram, fd: i32, d: &[u8]) -> i32 {
        m.mc_wr(P, &[0; 0x30]);
        wr32(m, P, fd as u32);
        wr32(m, P + 12, d.len() as u32);
        wr32(m, P + 24, D);
        m.mc_wr(D, d);
        mc.handle(m, P, 0, FNO_WRITE)
    }
    fn close_value(mc: &mut Mc, m: &mut Ram, fd: i32) -> i32 {
        wr32(m, P, fd as u32);
        mc.handle(m, P, 0, FNO_CLOSE)
    }

    #[test]
    fn save_cut_old_guard() {
        let (mut mc, mut m, r) = map_value("cut");
        fs::write(r.join("s"), b"old save").unwrap();
        let fd = open_data(&mut mc, &mut m, "/s", 0x202);
        assert_eq!(write_value(&mut mc, &mut m, fd, b"FRSH"), 4);
        assert_eq!(fs::read(r.join("s")).unwrap(), b"old save", "nothing before close");
        // Program cut here: the next card only shows the old save.
        let mut mc2 = Mc::new(r.clone());
        assert_eq!(mc2.list_matches("/", "s*"), vec![("s".to_string(), 8, ATTR_FILE)]);
        // Retry on a descriptor never closed, then close: replaced, without truncating the end.
        let fd = open_data(&mut mc2, &mut m, "/s", 0x202);
        write_value(&mut mc2, &mut m, fd, b"xx");
        let fd = open_data(&mut mc2, &mut m, "/s", 0x202);
        write_value(&mut mc2, &mut m, fd, b"FRSH");
        assert_eq!(close_value(&mut mc2, &mut m, fd), RES_OK);
        assert_eq!(fs::read(r.join("s")).unwrap(), b"FRSHsave");
        assert!(!tmp_name(&r.join("s")).exists());
        let _ = fs::remove_dir_all(&r);
    }

    #[test]
    fn read_save_protected() {
        let (mut mc, mut m, r) = map_value("protected");
        let p = r.join("s");
        fs::write(&p, b"part").unwrap();
        let before_value = fs::metadata(&p).unwrap().permissions();
        let mut ro = before_value.clone();
        ro.set_readonly(true);
        fs::set_permissions(&p, ro).unwrap();
        assert!(open_data(&mut mc, &mut m, "/s", 1) >= 0, "loading");
        assert_eq!(open_data(&mut mc, &mut m, "/s", 0x202), RES_DENIED, "ecrasement refuse");
        fs::set_permissions(&p, before_value).unwrap();
        let _ = fs::remove_dir_all(&r);
    }

    #[test]
    fn mkdir_failure_seen_per_mcsync() {
        let (mut mc, mut m, r) = map_value("mkdir");
        fs::write(r.join("f"), b"").unwrap();
        assert!(open_data(&mut mc, &mut m, "/f/d", 0x40) < 0, "the parent is a file");
        assert_eq!(mc.last_cmd(), CMD_MK_DIR);
        assert_eq!(open_data(&mut mc, &mut m, "/d", 0x40), RES_OK);
        let _ = fs::remove_dir_all(&r);
    }

    #[test]
    fn format_leaves_foreign_files() {
        let (mut mc, mut m, r) = map_value("format");
        fs::create_dir_all(r.join("BESCES-50491FF090600")).unwrap();
        fs::create_dir_all(r.join("holidays")).unwrap();
        fs::write(r.join("letter.txt"), b"mine").unwrap();
        assert_eq!(mc.format(&mut m, P), RES_OK);
        assert!(!r.join("BESCES-50491FF090600").exists());
        assert!(r.join("holidays").is_dir() && r.join("letter.txt").is_file());
        let _ = fs::remove_dir_all(&r);
    }

    #[test]
    fn change_folder_copies_without_overwriting() {
        let (mut mc, mut m, r) = map_value("move");
        let new = PathBuf::from(format!("{}_new", r.display()));
        let _ = fs::remove_dir_all(&new);
        let (first, second) = ("BESCES-50491FF090600", "BESCES-50491FF090601");
        for (folder, data) in [(r.join(first), "one"), (r.join(second), "two"), (new.join(second), "kept")] {
            fs::create_dir_all(&folder).unwrap();
            fs::write(folder.join("s"), data).unwrap();
        }
        assert!(mc.change_folder(&r.join("inside")).is_err());
        assert_eq!(mc.change_folder(&new).unwrap(), 1);
        assert_eq!(fs::read(new.join(first).join("s")).unwrap(), b"one");
        assert_eq!(fs::read(new.join(second).join("s")).unwrap(), b"kept");
        let fd = open_data(&mut mc, &mut m, &format!("/{first}/s"), 0x202);
        write_value(&mut mc, &mut m, fd, b"new");
        assert_eq!(close_value(&mut mc, &mut m, fd), RES_OK);
        assert_eq!(fs::read(new.join(first).join("s")).unwrap(), b"new");
        assert_eq!(fs::read(r.join(first).join("s")).unwrap(), b"one");
        let _ = fs::remove_dir_all(&r);
        let _ = fs::remove_dir_all(&new);
    }
}
