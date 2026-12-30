//! The generated crates.

use std::fs;
use std::io::Write as _;
use std::path::{Path, PathBuf};

use crate::disc::{self, Disc, SECTOR};
use crate::eu::{self, EuTable};
use crate::overlays::{self, BASE};
use crate::{guarded, sha256::sha256, Error};

/// The data files are those of this disc; the other discs are brought to its addresses.
const SERIAL: &str = "SCES_504.91";
/// Files that only the English disc lacks: later numbers are lower there.
const ENGLISH_GAP: (usize, usize) = (434, 28);
const CHUNK: &str = "400"; // functions per crate
const CRATES: usize = 29; // number of fns_NN crates
const MODULE_CRATES: usize = 12; // number of modules_aot/aot_NN crates
/// Return points of the game's task switcher, in the middle of functions.
const EXTRA_ENTRIES: [&str; 3] = ["0x171264", "0x17142c", "0x17124c"];
const FILE_TABLE_LSN: u64 = 280; // `cdrom.mdg`, the game's own file table
const MODULES: std::ops::Range<usize> = 9072..9786; // code modules, among them the title card
const TITLE_MODULE: usize = 9783;
const STAMP: &str = "GENERATED.json";

fn io(path: &Path) -> impl Fn(std::io::Error) -> Error + '_ {
    move |e| Error::new(format!("{}: {e}", path.display()))
}

/// A text file with `\n` line ends, however it was checked out.
fn read_text(path: &Path) -> Result<String, Error> {
    Ok(fs::read_to_string(path).map_err(io(path))?.replace("\r\n", "\n"))
}

fn write_bytes(path: &Path, data: &[u8]) -> Result<(), Error> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(io(parent))?;
    }
    fs::write(path, data).map_err(io(path))
}

fn write(path: &Path, text: &str) -> Result<(), Error> {
    write_bytes(path, text.as_bytes())
}

fn manifest<N: AsRef<str>, P: AsRef<str>>(name: &str, deps: &[(N, P)]) -> String {
    let mut s = format!(
        "[package]\nname = \"{name}\"\nversion = \"0.1.0\"\nedition = \"2021\"\nlicense = \"GPL-3.0-or-later\"\n\n[dependencies]\n"
    );
    for (n, p) in deps {
        s += &format!("{} = {{ path = \"{}\" }}\n", n.as_ref(), p.as_ref());
    }
    s
}

fn write_fns(out: &Path, n: usize, code: &str) -> Result<(), Error> {
    let name = format!("fns_{n:02}");
    let dir = out.join(&name);
    write(&dir.join("Cargo.toml"), &manifest(&name, &[("game-abi", "../../../crates/game-abi")]))?;
    let lib = format!(
        "//! Recompiled functions, blocks f{n:02} (splitting, copy).\n//! Generated automatically: do not edit by hand.\n\n\
         #![allow(unused_imports, non_snake_case, non_camel_case_types, unused_mut, unused_assignments, unused_variables)]\n\n\
         pub use game_abi::Ctx;\n\npub mod f{n:02};\n"
    );
    write(&dir.join("src").join("lib.rs"), &lib)?;
    write(&dir.join("src").join(format!("f{n:02}.rs")), &library_code(code)?)
}

/// An emitted source for the game code library: C calling convention, only `game-abi` visible.
fn library_code(text: &str) -> Result<String, Error> {
    let mut out = String::with_capacity(text.len() + text.len() / 64);
    for line in text.split_inclusive('\n') {
        if line.trim_end() == "use ps2_rt::Ctx;" {
            out += "use game_abi::{Ctx, OptAddr};\n";
        } else if line.starts_with("pub fn ") && line.contains("(c: &mut Ctx") {
            out += "pub extern \"C-unwind\" fn ";
            out += &line["pub fn ".len()..];
        } else {
            out += line;
        }
    }
    for field in ["c.jump", "c.entry_pc"] {
        for value in ["Some(", "None"] {
            out = out.replace(&format!("{field} = {value}"), &format!("{field} = OptAddr::{value}"));
        }
    }
    if out.contains("ps2_rt") {
        return Err(Error::new("the translator wrote code that the game library cannot use (ps2_rt)"));
    }
    Ok(out)
}

fn hex(text: &str) -> Result<u32, Error> {
    let t = text.trim();
    let t = t.strip_prefix("0x").unwrap_or(t);
    u32::from_str_radix(t, 16).map_err(|_| Error::new(format!("'{text}' is not an address")))
}

/// A line `    (0x<start>, 0x<end>, crate::fNN::name),` of the emitted table, as an entry of the library.
fn table_row(line: &str) -> Option<(u32, u32, String)> {
    let address = |s: &str| {
        let digits = s.strip_prefix("0x")?;
        let ok = digits.len() == 8 && digits.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'));
        ok.then(|| u32::from_str_radix(digits, 16).ok()).flatten()
    };
    let rest = line.strip_prefix("    (")?.strip_suffix("),")?;
    let (start, rest) = rest.split_once(", ")?;
    let (end, path) = rest.split_once(", ")?;
    let (number, name) = path.strip_prefix("crate::f")?.split_once("::")?;
    let word = |c: char| c.is_alphanumeric() || c == '_';
    if number.is_empty() || !number.bytes().all(|b| b.is_ascii_digit()) || name.is_empty() || !name.chars().all(word) {
        return None;
    }
    let line = format!("    e({start}, {end}, Some(fns_{number}::f{number}::{name})),");
    Some((address(start)?, address(end)?, line))
}

/// Lines of the address table, plus the entries that only the interpreter can execute.
fn dispatch_functions(root: &Path, emitted: &str) -> Result<String, Error> {
    let mut rows: Vec<(u32, u32, String)> = emitted.split('\n').filter_map(table_row).collect();
    let entries = read_text(&root.join("data").join(format!("interpreted_entries_{SERIAL}.txt")))?;
    for text in entries.lines().filter(|t| !t.is_empty() && !t.starts_with('#')) {
        let a = hex(text)?;
        let before = rows.iter().filter(|r| r.0 < a).count();
        let end = match before.checked_sub(1).map(|i| rows[i].1) {
            Some(end) if a < end => end,
            _ => return Err(Error::new(format!("interpreted entry {text} is outside of the function map"))),
        };
        rows.insert(before, (a, end, format!("    e(0x{a:08x}, 0x{end:08x}, None),")));
    }
    Ok(rows.iter().map(|r| r.2.as_str()).collect::<Vec<_>>().join("\n"))
}

fn template(root: &Path, path: &[&str]) -> Result<String, Error> {
    let mut p = root.join("tools").join("templates");
    p.extend(path);
    read_text(&p)
}

/// The crate `game-code`, its workspace and its lock file (only local crates: nothing to download).
fn write_library(root: &Path, out: &Path, functions: &str, title_table: &str, title_code: &str) -> Result<(), Error> {
    let d = out.join("game-code");
    let fns: Vec<String> = (0..CRATES).map(|n| format!("fns_{n:02}")).collect();
    let aot: Vec<String> = (0..MODULE_CRATES).map(|n| format!("aot_{n:02}")).collect();
    let mut toml = "# The game code library. Generated by tools/generate.py.\n[package]\nname = \"game-code\"\nversion = \"0.1.0\"\n\
                    edition = \"2021\"\nlicense = \"GPL-3.0-or-later\"\npublish = false\n\n[lib]\nname = \"game_code\"\n\
                    crate-type = [\"cdylib\"]\n\n[dependencies]\ngame-abi = { path = \"../../../crates/game-abi\" }\n\
                    modules_aot = { path = \"../modules_aot/aot\" }\n"
        .to_string();
    for name in &fns {
        toml += &format!("{name} = {{ path = \"../{name}\" }}\n");
    }
    write(&d.join("Cargo.toml"), &toml)?;
    write(&d.join("src").join("lib.rs"), &template(root, &["game-code", "src", "lib.rs"])?)?;
    let tables = template(root, &["game-code", "src", "tables.rs"])?;
    let rows = |rows: &str| if rows.is_empty() { String::new() } else { format!("{rows}\n") };
    let tables = tables.replace("//@FUNCS@\n", &rows(functions)).replace("//@TITLE@\n", &rows(title_table));
    write(&d.join("src").join("tables.rs"), &tables)?;
    let title = library_code(title_code)?;
    write(&d.join("src").join("title.rs"), &format!("#![allow(unused_imports)]\n{title}"))?;

    let mut members = vec!["game-code".to_string()];
    members.extend(fns.iter().cloned());
    members.push("modules_aot/aot".into());
    members.extend(aot.iter().map(|n| format!("modules_aot/{n}")));
    let mut toml = "# Workspace of the game code library, built once on the player's computer. Generated by tools/generate.py.\n\
                    [workspace]\nresolver = \"2\"\nmembers = [\n"
        .to_string();
    for m in &members {
        toml += &format!("    \"{m}\",\n");
    }
    toml += "]\n\n[profile.release]\nopt-level = 3\nlto = \"thin\"\ncodegen-units = 1\ndebug = 0\ndebug-assertions = false\n\
             overflow-checks = false\n\n# Faster to build, slower to run.\n[profile.quick]\ninherits = \"release\"\nlto = false\n\
             codegen-units = 16\nincremental = true\n";
    write(&out.join("Cargo.toml"), &toml)?;
    write(&out.join("Cargo.lock"), &lock_file(&fns))
}

/// The lock file of that workspace, as cargo writes it (packages in name order).
fn lock_file(fns: &[String]) -> String {
    let maot: Vec<String> = (0..MODULE_CRATES).map(|n| format!("maot_{n:02}")).collect();
    let both = vec!["game-abi".to_string(), "maot_base".to_string()];
    let mut packages: Vec<(String, Vec<String>)> = fns.iter().map(|n| (n.clone(), vec!["game-abi".to_string()])).collect();
    packages.extend(maot.iter().map(|n| (n.clone(), both.clone())));
    let mut library = fns.to_vec();
    library.extend(["game-abi".to_string(), "modules_aot".to_string()]);
    let mut switch = maot.clone();
    switch.extend(both);
    packages.extend([
        ("game-abi".to_string(), vec![]),
        ("game-code".to_string(), library),
        ("maot_base".to_string(), vec!["game-abi".to_string()]),
        ("modules_aot".to_string(), switch),
    ]);
    packages.sort();
    let mut out = "# This file is automatically @generated by Cargo.\n# It is not intended for manual editing.\nversion = 4\n".to_string();
    for (name, mut deps) in packages {
        out += &format!("\n[[package]]\nname = \"{name}\"\nversion = \"0.1.0\"\n");
        if !deps.is_empty() {
            deps.sort();
            out += "dependencies = [\n";
            for d in deps {
                out += &format!(" \"{d}\",\n");
            }
            out += "]\n";
        }
    }
    out
}

/// Wraps a raw module in the smallest ELF that ps2-emit accepts.
fn module_elf(code: &[u8]) -> Vec<u8> {
    let names = b"\0.text\0.shstrtab\0";
    let offset = 52u32;
    let size = code.len() as u32;
    let mut out = vec![0x7f, b'E', b'L', b'F', 1, 1, 1];
    out.resize(16, 0);
    let half = |out: &mut Vec<u8>, v: u16| out.extend_from_slice(&v.to_le_bytes());
    let word = |out: &mut Vec<u8>, v: u32| out.extend_from_slice(&v.to_le_bytes());
    half(&mut out, 2);
    half(&mut out, 8);
    for v in [1, BASE, 0, offset + size + names.len() as u32, 0] {
        word(&mut out, v);
    }
    for v in [52, 0, 0, 40, 3, 2] {
        half(&mut out, v);
    }
    out.extend_from_slice(code);
    out.extend_from_slice(names);
    out.extend_from_slice(&[0; 40]);
    for v in [1, 1, 6, BASE, offset, size, 0, 0, 4, 0, 7, 3, 0, 0, offset + size, names.len() as u32, 0, 0, 1, 0] {
        word(&mut out, v);
    }
    out
}

/// A code module loaded at 0x01B00000, in the format read by gen-modules.
fn module_record(number: usize, data: &[u8]) -> Option<Vec<u8>> {
    if data.len() < 64 {
        return None;
    }
    let w: Vec<u32> = data.chunks_exact(4).map(|c| u32::from_le_bytes(c.try_into().unwrap())).collect();
    let base = BASE as i64;
    let code = w[..16].iter().filter(|&&x| (BASE + 0x40..0x0200_0000).contains(&x) && x % 4 == 0).count();
    if code < 3 {
        return None;
    }
    let mut end = w[7] as i64 - base;
    if !(0x100 < end && end <= data.len() as i64) {
        end = w.len() as i64 * 4;
    }
    let (seen, entries) = overlays::discover(&w, end);
    let (lo, hi) = (*seen.first()?, *seen.last()? + 4);
    let functions = overlays::split(&w, lo, hi, &entries);
    // Pointers to code (jump tables, callbacks) are block starts too.
    let mut points = entries.clone();
    points.extend(w.iter().map(|&x| x as i64 - base).filter(|&p| lo <= p && p < hi && p % 4 == 0));
    points.extend(overlays::lohi_pointers(&w, lo, hi).into_iter().filter(|&p| lo <= p && p < hi && p % 4 == 0));

    let mut out = Vec::new();
    let word = |out: &mut Vec<u8>, v: u32| out.extend_from_slice(&v.to_le_bytes());
    for v in [number as u32, hi as u32, functions.len() as u32, points.len() as u32] {
        word(&mut out, v);
    }
    out.extend_from_slice(&data[..(hi as usize).min(data.len())]);
    for (a, b) in functions {
        word(&mut out, a as u32);
        word(&mut out, b as u32);
    }
    for p in points {
        word(&mut out, p as u32);
    }
    Some(out)
}

/// Writes `modules.bin`; returns the number of modules and the title module.
fn extract_modules(
    disc: &mut Disc,
    eu: Option<&EuTable>,
    english: bool,
    path: &Path,
    progress: &mut dyn FnMut(&str, f32),
) -> Result<(usize, Vec<u8>), Error> {
    let raw = disc.sectors(FILE_TABLE_LSN, 64)?;
    if raw.len() != 64 * SECTOR as usize {
        return Err(Error::new("the file table of the disc cannot be read (truncated image)"));
    }
    let mut table: Vec<u32> = raw.chunks_exact(4).map(|c| u32::from_le_bytes(c.try_into().unwrap())).collect();
    if english {
        let (first, count) = ENGLISH_GAP;
        let value = table[first];
        table.splice(first..first, std::iter::repeat(value).take(count));
    }
    let mut file = std::io::BufWriter::new(fs::File::create(path).map_err(io(path))?);
    let (mut count, mut title) = (0, None);
    for number in MODULES {
        progress("extracting the modules loaded from the disc", 0.3 + 0.4 * (number - MODULES.start) as f32 / MODULES.len() as f32);
        let (a, z) = (table[number], table[number + 1]);
        let lsn = (a & 0x3FFFFF) as i64;
        let size = ((z & 0x3FFFFF) as i64 - lsn) * SECTOR as i64 - (a >> 24) as i64 * 8;
        if a & 0x800000 != 0 || size <= 64 {
            continue;
        }
        if size > 64 << 20 {
            return Err(Error::new("the file table of the disc is damaged"));
        }
        let mut data = disc.sectors(lsn as u64, (size as u64).div_ceil(SECTOR))?;
        data.truncate(size as usize);
        if a & 0x400000 != 0 {
            data = overlays::decode(&data)?;
        }
        if let Some(eu) = eu {
            data = eu::unshift_module(data, eu)?;
        }
        if let Some(record) = module_record(number, &data) {
            file.write_all(&record).map_err(io(path))?;
            count += 1;
            if number == TITLE_MODULE {
                title = Some(data);
            }
        }
    }
    file.flush().map_err(io(path))?;
    let title = title.ok_or_else(|| Error::new("the title module was not found on the disc"))?;
    Ok((count, title))
}

/// Runs ps2-emit in-process, its report going to `log`.
fn emit(arguments: &[&Path], options: &[&str], log: &Path) -> Result<(), Error> {
    let mut args = vec!["ps2-emit".to_string()];
    for a in arguments {
        let a = a.to_str().ok_or_else(|| Error::new(format!("{}: the path is not valid Unicode", a.display())))?;
        args.push(a.to_string());
    }
    args.extend(options.iter().map(|o| o.to_string()));
    let mut file = fs::File::create(log).map_err(io(log))?;
    ps2_emit::driver::run(&args, &mut file).map_err(|(_, message)| Error::new(format!("ps2-emit failed: {message}")))
}

/// The `fNN.rs` files of an emitted crate, in name order.
fn parts(dir: &Path) -> Result<Vec<PathBuf>, Error> {
    let mut out = Vec::new();
    for entry in fs::read_dir(dir).map_err(io(dir))? {
        let path = entry.map_err(io(dir))?.path();
        let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("");
        let numbered = name.starts_with('f') && name[1..].starts_with(|c: char| c.is_ascii_digit());
        if numbered && name.ends_with(".rs") {
            out.push(path);
        }
    }
    out.sort();
    Ok(out)
}

/// A new empty folder next to `out`, renamed to `out` at the end.
fn work_folder(out: &Path) -> Result<PathBuf, Error> {
    let name = out.file_name().ok_or_else(|| Error::new(format!("{}: not a folder name", out.display())))?;
    let ours = out.join(STAMP).is_file();
    let empty = fs::read_dir(out).map(|mut d| d.next().is_none()).unwrap_or(!out.exists());
    if !ours && !empty {
        return Err(Error::new(format!(
            "{} is not empty and was not written by this program: it is left untouched",
            out.display()
        )));
    }
    let mut work = name.to_os_string();
    work.push(".tmp");
    let work = out.with_file_name(work);
    if work.exists() {
        fs::remove_dir_all(&work).map_err(io(&work))?;
    }
    fs::create_dir_all(&work).map_err(io(&work))?;
    Ok(work)
}

/// One SHA-256 for all the generated files, to compare two generations.
fn digest(folder: &Path) -> Result<String, Error> {
    fn walk(dir: &Path, prefix: &str, files: &mut Vec<(String, PathBuf)>) -> Result<(), Error> {
        for entry in fs::read_dir(dir).map_err(io(dir))? {
            let entry = entry.map_err(io(dir))?;
            let (path, name) = (entry.path(), entry.file_name().to_string_lossy().into_owned());
            if name == "tmp" {
                continue;
            }
            if path.is_dir() {
                walk(&path, &format!("{prefix}{name}/"), files)?;
            } else if name != STAMP {
                files.push((format!("{prefix}{name}"), path));
            }
        }
        Ok(())
    }
    let mut files = Vec::new();
    walk(folder, "", &mut files)?;
    files.sort();
    let mut all = Vec::new();
    for (name, path) in files {
        all.extend_from_slice(name.as_bytes());
        all.push(0);
        all.extend_from_slice(&sha256(&fs::read(&path).map_err(io(&path))?));
    }
    Ok(sha256(&all).iter().map(|b| format!("{b:02x}")).collect())
}

/// Writes the stamp (`info`: its fields before `sha256`, as JSON lines) and puts the folder in place.
fn finish(work: &Path, out: &Path, info: &str) -> Result<(), Error> {
    let text = format!("{{\n{info}  \"sha256\": \"{}\"\n}}\n", digest(work)?);
    write(&work.join(STAMP), &text)?;
    if out.exists() {
        fs::remove_dir_all(out).map_err(io(out))?;
    }
    fs::rename(work, out).map_err(io(out))
}

pub fn generate(root: &Path, iso: &Path, out: &Path, progress: &mut dyn FnMut(&str, f32)) -> Result<(), Error> {
    // The progress callback stays on the caller's thread: the work sends it its messages.
    let (send, receive) = std::sync::mpsc::channel::<(&'static str, f32)>();
    std::thread::scope(|scope| {
        let worker = scope.spawn(move || {
            guarded(move || {
                run(root, iso, out, &mut |message, done| {
                    let _ = send.send((message, done));
                })
            })
        });
        for (message, done) in receive {
            progress(message, done);
        }
        worker.join().unwrap_or_else(|_| Err(Error::new("generation failed")))
    })
}

fn run(root: &Path, iso: &Path, out: &Path, progress: &mut dyn FnMut(&'static str, f32)) -> Result<(), Error> {
    // The translator reads these switches; a generation must not depend on the player's environment.
    for name in ["FFX_EMIT_FRONTS", "FFX_VU0_NATIVE", "FFX_169_PATCHES", "FFX_EMIT_STRICT"] {
        if std::env::var_os(name).is_some() {
            std::env::remove_var(name);
        }
    }
    progress("checking the disc", 0.0);
    let mut opened = disc::open(iso)?;
    let work = work_folder(out)?;
    let tmp = work.join("tmp");
    fs::create_dir_all(&tmp).map_err(io(&tmp))?;
    let data = root.join("data");

    progress("translating the executable", 0.05);
    let elf = tmp.join(&opened.serial);
    write_bytes(&elf, &opened.elf)?;
    let entries: Vec<&str> = EXTRA_ENTRIES.iter().flat_map(|&e| ["--entry", e]).collect();
    let mut options = vec!["--chunk", CHUNK];
    options.extend(entries);
    let emitted = tmp.join("emit");
    emit(&[&elf, &data.join(format!("functions_{SERIAL}.csv")), &emitted], &options, &tmp.join("emit.log"))?;
    let files = parts(&emitted.join("src"))?;
    if files.len() != CRATES {
        return Err(Error::new(format!("{} parts generated, {CRATES} expected", files.len())));
    }
    for (n, p) in files.iter().enumerate() {
        write_fns(&work, n, &read_text(p)?)?;
    }
    let functions = dispatch_functions(root, &read_text(&emitted.join("src").join("dispatch.rs"))?)?;

    let modules = tmp.join("modules.bin");
    let english = opened.serial == disc::ENGLISH;
    let mut report = |_: &str, done| progress("extracting the modules loaded from the disc", done);
    let (count, title) = extract_modules(&mut opened.disc, opened.eu.as_ref(), english, &modules, &mut report)?;

    progress("translating the title module", 0.7);
    let title_map = data.join(format!("title_module_{SERIAL}.csv"));
    let map = read_text(&title_map)?;
    let rows: Vec<Vec<&str>> = map.split_whitespace().skip(1).map(|l| l.split(',').collect()).collect();
    if rows.is_empty() || rows.iter().any(|r| r.len() != 4) {
        return Err(Error::new(format!("{}: unexpected content", title_map.display())));
    }
    let last = (hex(rows[rows.len() - 1][2])? - BASE) as usize;
    let title_elf = tmp.join("title.elf");
    write_bytes(&title_elf, &module_elf(&title[..last.min(title.len())]))?;
    let title_crate = tmp.join("title");
    emit(&[&title_elf, &title_map, &title_crate], &[], &tmp.join("title.log"))?;
    let mut title_code = String::new();
    for p in parts(&title_crate.join("src"))? {
        title_code += &read_text(&p)?;
    }
    let title_table: Vec<String> =
        rows.iter().map(|r| format!("    e({}, {}, Some(crate::title::{})),", r[1], r[2], r[0])).collect();
    write_library(root, &work, &functions, &title_table.join("\n"), &title_code)?;

    progress("translating the battle modules", 0.75);
    let aot = work.join("modules_aot");
    write(&aot.join("aot").join("src").join("lib.rs"), &template(root, &["modules_aot", "src", "lib.rs"])?)?;
    // The same instruction table as the engine's interpreter.
    let ops = root.join("crates").join("dispatch").join("src").join("interpreted_ops.rs");
    let log_path = tmp.join("modules.log");
    let mut log = fs::File::create(&log_path).map_err(io(&log_path))?;
    gen_modules::run(&modules, &ops, &aot, false, &mut log);
    drop(log);
    let mut crates = 0;
    for entry in fs::read_dir(&aot).map_err(io(&aot))? {
        let name = entry.map_err(io(&aot))?.file_name().to_string_lossy().into_owned();
        crates += name.strip_prefix("aot_").is_some_and(|n| n.starts_with(|c: char| c.is_ascii_digit())) as usize;
    }
    if crates != MODULE_CRATES {
        return Err(Error::new(format!("{crates} module crates generated, {MODULE_CRATES} expected")));
    }

    progress("finishing", 0.95);
    fs::remove_dir_all(&tmp).map_err(io(&tmp))?;
    let info = format!(
        "  \"kind\": \"game\",\n  \"serial\": \"{}\",\n  \"strict\": false,\n  \"modules\": {count},\n",
        opened.serial
    );
    finish(&work, out, &info)?;
    progress("done", 1.0);
    Ok(())
}

pub fn stub(root: &Path, out: &Path) -> Result<(), Error> {
    if let Ok(stamp) = fs::read_to_string(out.join(STAMP)) {
        if stamp.contains("\"kind\": \"game\"") {
            return Err(Error::new(format!(
                "{} already contains the translated game: delete it first to replace it with empty crates",
                out.display()
            )));
        }
    }
    let work = work_folder(out)?;
    for n in 0..CRATES {
        write_fns(&work, n, "")?;
    }
    write_library(root, &work, "", "", "")?;
    let aot = work.join("modules_aot");
    write(&aot.join("aot/src/lib.rs"), &template(root, &["modules_aot", "src", "lib.rs"])?)?;
    let crates = "../../../../crates";
    let dep = |name: &str| (name.to_string(), format!("{crates}/{name}"));
    for n in 0..MODULE_CRATES {
        let dir = aot.join(format!("aot_{n:02}"));
        write(&dir.join("Cargo.toml"), &manifest(&format!("maot_{n:02}"), &[dep("game-abi"), dep("maot_base")]))?;
        write(&dir.join("src/lib.rs"), "")?;
    }
    let mut deps = vec![dep("game-abi"), dep("maot_base")];
    deps.extend((0..MODULE_CRATES).map(|n| (format!("maot_{n:02}"), format!("../aot_{n:02}"))));
    write(&aot.join("aot/Cargo.toml"), &manifest("modules_aot", &deps))?;
    write(
        &aot.join("aot/src/tables.rs"),
        "pub static STENCILS: &[Stencil] = &[];\npub static WORDS: &[u8] = &[];\npub static REREAD: &[u16] = &[];\n\
         pub static INPUTS: &[u32] = &[];\npub static MODULES: &[Module] = &[];\n",
    )?;
    finish(&work, out, "  \"kind\": \"stub\",\n")
}
