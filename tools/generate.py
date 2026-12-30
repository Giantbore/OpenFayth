#!/usr/bin/env python3
"""Generates, from YOUR disc image, the Rust code of the game. Nothing produced here may be redistributed.

    python3 tools/generate.py --iso "/path/to/Final Fantasy X (France).iso"

The French, German, Italian and Spanish PAL discs are accepted: they all yield the same code.

Everything is written to game/generated/ (ignored by git):
  fns_00 .. fns_28   the game executable, translated function by function by crates/ps2-emit
  modules_aot        the battle modules the game loads from the disc, translated by crates/gen-modules
  game-code          the library the game program loads: address tables and the title module
It is a Cargo workspace of its own, compiled apart from the game program.

`--stub` writes empty crates with the same names instead, without any disc: enough for `cargo check`
(this is what the continuous integration uses), but the resulting program cannot run the game.

Python 3.9+ standard library only. Requires cargo (Rust)."""
import argparse
import hashlib
import json
import os
import re
import shutil
import struct
import subprocess
import sys
import time
import zlib
from pathlib import Path

sys.dont_write_bytecode = True
ROOT = Path(__file__).resolve().parent.parent
sys.path.insert(0, str(ROOT / "tools"))
import overlays  # noqa: E402

GEN = ROOT / "game" / "generated"
TEMPLATES = ROOT / "tools" / "templates"
DATA = ROOT / "data"
STAMP = "GENERATED.json"

SERIAL = "SCES_504.91"
# The European discs share one program (German and Spanish: the same, shifted by 16 instructions).
SUPPORTED = ("SCES_504.90", "SCES_504.91", "SCES_504.92", "SCES_504.93", "SCES_504.94")
SHIFTED = ("SCES_504.92", "SCES_504.94")
ENGLISH = "SCES_504.90"
ENGLISH_GAP = (434, 28)  # files that only the English disc lacks: later numbers are lower there
CODE_SIZE = 0x20049C     # bytes of code, from 0x1000 in the program file
CODE_HASH = 0x259681F7A28C7F30
EU_TABLE = ROOT / "crates" / "ffx-rewritten" / "src" / "eu_discs.bin"
KNOWN = {
    "SCES_504.90": "PAL, United Kingdom / English", "SCES_504.91": "PAL, France",
    "SCES_504.92": "PAL, Germany", "SCES_504.93": "PAL, Italy", "SCES_504.94": "PAL, Spain",
    "SLUS_203.12": "NTSC-U, North America",
}

SECTOR = 2048
CHUNK = 400              # functions per crate
CRATES = 29              # number of fns_NN crates 
MODULE_CRATES = 12       # number of modules_aot/aot_NN crates 
# Return points of the game's task switcher, in the middle of functions.
EXTRA_ENTRIES = ["0x171264", "0x17142c", "0x17124c"]
FILE_TABLE_LSN = 280     # `cdrom.mdg`, the game's own file table
MODULES = range(9072, 9786)  # code modules, among them the title card
TITLE_MODULE = 9783

LICENCE = 'license = "GPL-3.0-or-later"'


def die(message):
    sys.exit("error: " + message)


def step(message):
    print("==> " + message, flush=True)


# ------------------------------------------------------------------ disc

class Disc:
    """Plain ISO 9660 image (2048-byte sectors)."""

    def __init__(self, path):
        try:
            self.f = open(path, "rb")
        except OSError as e:
            die(f"cannot open the disc image: {e}")
        pvd = self.sectors(16, 1)
        if pvd[1:6] != b"CD001":
            die(f"{path} is not an ISO 9660 image with 2048-byte sectors.\n"
                "       Raw (.bin/.cue) and compressed (.chd, .cso) images must be converted to .iso first.")
        lsn, size = struct.unpack_from("<I", pvd, 156 + 2)[0], struct.unpack_from("<I", pvd, 156 + 10)[0]
        self.files = {}
        data = self.sectors(lsn, (size + SECTOR - 1) // SECTOR)
        for base in range(0, len(data), SECTOR):
            p = base
            while p < base + SECTOR and data[p]:
                n = data[p + 32]
                name = data[p + 33:p + 33 + n].decode("ascii", "replace").split(";")[0].upper()
                self.files[name] = (struct.unpack_from("<I", data, p + 2)[0], struct.unpack_from("<I", data, p + 10)[0])
                p += data[p]

    def sectors(self, lsn, count):
        self.f.seek(lsn * SECTOR)
        return self.f.read(count * SECTOR)

    def read(self, name):
        lsn, size = self.files[name]
        return self.sectors(lsn, (size + SECTOR - 1) // SECTOR)[:size]


# ------------------------------------------------------------------ German and Spanish discs
# Same steps as crates/ffx-rewritten/src/eu_discs.rs. The table holds positions and checksums only, no code.

def positions(data):
    """Increasing word positions, stored as variable-length differences."""
    out, p, v, shift = [], 0, 0, 0
    for x in data:
        v |= (x & 127) << shift
        if x & 128:
            shift += 7
        else:
            p += v
            out.append(p)
            v = shift = 0
    return out


def eu_table():
    data, p = EU_TABLE.read_bytes(), 8

    def take(n):
        nonlocal p
        p += n
        return data[p - n:p]

    def number(n):
        return int.from_bytes(take(n), "little")

    jumps, immediates, _, pointers = [positions(take(number(4))) for _ in range(4)]
    blocks = [take(number(2)) for _ in range(number(4))]
    modules = {}
    for _ in range(number(4)):
        size, before = number(4), number(4)
        modules[before] = (size, number(2), number(2), number(4))
    return jumps, immediates, pointers, blocks, modules


def address(v):
    """Address in the translated program of a German or Spanish code address."""
    return v if v < 0x1CEAE8 else v - 8 if v < 0x2F7FC8 else v - 0x40


def jump(word):
    return word & 0xFC000000 | address((word & 0x03FFFFFF) << 2) >> 2


def patch(data, words, change):
    for i in words:
        if 4 * i + 4 <= len(data):
            struct.pack_into("<I", data, 4 * i, change(struct.unpack_from("<I", data, 4 * i)[0]) & 0xFFFFFFFF)


def unshift_program(elf, table):
    start, first, second = 0x1000, 0xCEAE8, 0x1F7FC8
    g = elf[start:start + 0x47CB0C]
    out = bytearray(elf[:start] + g[:first] + g[first + 8:second] + g[second + 56:CODE_SIZE + 64] + elf[start + CODE_SIZE:])
    out[start + CODE_SIZE:start + CODE_SIZE + 64] = bytes(64)
    body = bytearray(out[start:])
    jumps, immediates, pointers = table[:3]
    patch(body, jumps, jump)
    patch(body, immediates, lambda m: m & 0xFFFF0000 | (m - 8) & 0xFFFF)
    patch(body, pointers, address)
    patch(body, [0xAD168 // 4], lambda m: 0x10400027)
    patch(body, [0xCEAE0 // 4], lambda m: 0x10820004)
    return bytes(out[:start] + body)


def unshift_module(data, table):
    """Brings the calls of a battle module back to the translated addresses."""
    blocks, modules = table[3], table[4]
    found = modules.get(zlib.crc32(data))
    if found is None or found[0] != len(data):
        return data
    _, jumps, pointers, after = found
    out = bytearray(data)
    patch(out, positions(blocks[jumps]), jump)
    patch(out, positions(blocks[pointers]), address)
    if zlib.crc32(out) != after:
        die("conversion of a battle module failed")
    return bytes(out)


def code_hash(elf):
    """FNV-1a of the code, one word at a time."""
    h = 0xCBF29CE484222325
    for (word,) in struct.iter_unpack("<I", elf[0x1000:0x1000 + CODE_SIZE]):
        h = (h ^ word) * 0x100000001B3 & 0xFFFFFFFFFFFFFFFF
    return h


def open_disc(path):
    """The disc, its program brought to the translated addresses, its serial and the German/Spanish table."""
    disc = Disc(path)
    serial = None
    if "SYSTEM.CNF" in disc.files:
        m = re.search(rb"BOOT2\s*=\s*cdrom0:\\?([A-Z0-9_.]+)", disc.read("SYSTEM.CNF"))
        serial = m and m[1].decode()
    if serial not in SUPPORTED:
        what = f"{serial} ({KNOWN.get(serial, 'not a known version of Final Fantasy X')})" if serial else "unknown (no SYSTEM.CNF)"
        die(f"this disc is not supported.\n       Found:    {what}\n"
            f"       Required: a European (PAL) disc ({', '.join(SUPPORTED)})")
    elf, table = disc.read(serial), None
    if serial in SHIFTED:
        table = eu_table()
        elf = unshift_program(elf, table)
    if len(elf) < 0x1000 + CODE_SIZE or code_hash(elf) != CODE_HASH:
        die(f"{serial} was found, but its code is not the expected one (modified or damaged image, or unknown revision).")
    return disc, elf, serial, table


def disc_modules(disc, eu=None, english=False):
    """Code modules loaded at 0x01B00000: (file number, code, functions, block starts)."""
    base = overlays.BASE
    table = struct.unpack("<32768I", disc.sectors(FILE_TABLE_LSN, 64))
    if english:
        first, count = ENGLISH_GAP
        table = table[:first] + (table[first],) * count + table[first:]
    for number in MODULES:
        a, z = table[number], table[number + 1]
        lsn = a & 0x3FFFFF
        size = ((z & 0x3FFFFF) - lsn) * SECTOR - (a >> 24) * 8
        if a & 0x800000 or size <= 64:
            continue
        raw = disc.sectors(lsn, (size + SECTOR - 1) // SECTOR)[:size]
        data = overlays.decode(raw) if a & 0x400000 else raw
        if eu:
            data = unshift_module(data, eu)
        if len(data) < 64:
            continue
        w = struct.unpack("<%dI" % (len(data) // 4), data[:len(data) // 4 * 4])
        if sum(1 for x in w[:16] if base + 0x40 <= x < 0x02000000 and x % 4 == 0) < 3:
            continue
        end = w[7] - base
        if not 0x100 < end <= len(data):
            end = len(w) * 4
        seen, entries, _ = overlays.discover(w, end)
        if not seen:
            continue
        lo, hi = min(seen), max(seen) + 4
        functions = overlays.split(w, lo, hi, entries)
        # Pointers to code (jump tables, callbacks) are block starts too.
        points = set(entries)
        points |= {x - base for x in w if base + lo <= x < base + hi and x % 4 == 0}
        points |= {p for p in overlays.lohi_pointers(w, lo, hi) if lo <= p < hi and p % 4 == 0}
        yield number, data, hi, functions, sorted(points)


# ------------------------------------------------------------------ tools

def cargo_env():
    env = dict(os.environ)
    env.pop("FFX_EMIT_FRONTS", None)
    env.pop("FFX_VU0_NATIVE", None)
    env.pop("FFX_169_PATCHES", None)
    env.pop("FFX_EMIT_STRICT", None)
    return env


def build_tools(offline):
    extra = ["--offline"] if offline else []
    manifest = ["--manifest-path", str(ROOT / "Cargo.toml")]
    try:
        subprocess.run(["cargo", "build", "--release", "-p", "ps2-emit", "-p", "gen-modules", *manifest, *extra], check=True)
        meta = subprocess.run(["cargo", "metadata", "--no-deps", "--format-version", "1", *manifest, *extra],
                              check=True, capture_output=True, text=True).stdout
    except FileNotFoundError:
        die("cargo was not found: install Rust from https://rustup.rs")
    except subprocess.CalledProcessError:
        die("the translators could not be compiled (see the messages above).")
    out = Path(json.loads(meta)["target_directory"]) / "release"
    exe = ".exe" if os.name == "nt" else ""
    return out / ("ps2-emit" + exe), out / ("gen-modules" + exe)


def run(command, env, log):
    with open(log, "w", encoding="utf-8") as f:
        r = subprocess.run([str(c) for c in command], env=env, stdout=f, stderr=subprocess.STDOUT)
    if r.returncode:
        sys.stderr.write(Path(log).read_text(encoding="utf-8", errors="replace")[-4000:])
        die(f"{Path(command[0]).name} failed (full log: {log})")


# ------------------------------------------------------------------ output

def write(path, text):
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(text, encoding="utf-8", newline="\n")


def manifest(name, deps):
    return (f'[package]\nname = "{name}"\nversion = "0.1.0"\nedition = "2021"\n{LICENCE}\n\n[dependencies]\n'
            + "".join(f'{n} = {{ path = "{p}" }}\n' for n, p in deps))


def write_fns(out, n, code):
    name = f"fns_{n:02d}"
    write(out / name / "Cargo.toml", manifest(name, [("game-abi", "../../../crates/game-abi")]))
    write(out / name / "src" / "lib.rs",
          f"//! Recompiled functions, blocks f{n:02d} (splitting, copy).\n//! Generated automatically: do not edit by hand.\n\n"
          "#![allow(unused_imports, non_snake_case, non_camel_case_types, unused_mut, unused_assignments, unused_variables)]\n\n"
          f"pub use game_abi::Ctx;\n\npub mod f{n:02d};\n")
    write(out / name / "src" / f"f{n:02d}.rs", library_code(code))


def library_code(text):
    """An emitted source for the game code library: C calling convention, only `game-abi` visible."""
    text = re.sub(r"^use ps2_rt::Ctx;$", "use game_abi::{Ctx, OptAddr};", text, flags=re.M)
    text = re.sub(r"^pub fn (\w+)\(c: &mut Ctx", r'pub extern "C-unwind" fn \1(c: &mut Ctx', text, flags=re.M)
    text = re.sub(r"\bc\.(jump|entry_pc) = (Some\(|None\b)", r"c.\1 = OptAddr::\2", text)
    if "ps2_rt" in text:
        die("the translator wrote code that the game library cannot use (ps2_rt)")
    return text


def dispatch_functions(emitted):
    """Lines of the address table, plus the entries that only the interpreter can execute."""
    lines = re.findall(r"^    \(0x[0-9a-f]{8}, 0x[0-9a-f]{8}, crate::f\d+::\w+\),$", emitted, re.M)
    rows = [(int(line[5:15], 16), int(line[17:27], 16),
             re.sub(r"^    \((.*), (.*), crate::f(\d+)::(\w+)\),$", r"    e(\1, \2, Some(fns_\3::f\3::\4)),", line)) for line in lines]
    for text in (DATA / f"interpreted_entries_{SERIAL}.txt").read_text().splitlines():
        if not text or text.startswith("#"):
            continue
        a = int(text, 16)
        before = [r for r in rows if r[0] < a]
        if not before or not a < before[-1][1]:
            die(f"interpreted entry {text} is outside of the function map")
        end = before[-1][1]
        rows.insert(len(before), (a, end, f"    e(0x{a:08x}, 0x{end:08x}, None),"))
    return "\n".join(r[2] for r in rows)


def write_library(out, functions, title_table, title_code):
    """The crate `game-code`, its workspace and its lock file (only local crates: nothing to download)."""
    d = out / "game-code"
    fns = [f"fns_{n:02d}" for n in range(CRATES)]
    aot = [f"aot_{n:02d}" for n in range(MODULE_CRATES)]
    write(d / "Cargo.toml", "# The game code library. Generated by tools/generate.py.\n"
          f'[package]\nname = "game-code"\nversion = "0.1.0"\nedition = "2021"\n{LICENCE}\npublish = false\n\n'
          '[lib]\nname = "game_code"\ncrate-type = ["cdylib"]\n\n[dependencies]\n'
          'game-abi = { path = "../../../crates/game-abi" }\nmodules_aot = { path = "../modules_aot/aot" }\n'
          + "".join(f'{n} = {{ path = "../{n}" }}\n' for n in fns))
    src = TEMPLATES / "game-code" / "src"
    write(d / "src" / "lib.rs", (src / "lib.rs").read_text(encoding="utf-8"))
    tables = (src / "tables.rs").read_text(encoding="utf-8")
    for mark, rows in (("//@FUNCS@\n", functions), ("//@TITLE@\n", title_table)):
        tables = tables.replace(mark, rows + "\n" if rows else "")
    write(d / "src" / "tables.rs", tables)
    write(d / "src" / "title.rs", "#![allow(unused_imports)]\n" + library_code(title_code))
    members = ["game-code"] + fns + ["modules_aot/aot"] + ["modules_aot/" + n for n in aot]
    write(out / "Cargo.toml", "# Workspace of the game code library, built once on the player's computer. Generated by tools/generate.py.\n"
          '[workspace]\nresolver = "2"\nmembers = [\n' + "".join(f'    "{m}",\n' for m in members) + "]\n\n"
          '[profile.release]\nopt-level = 3\nlto = "thin"\ncodegen-units = 1\ndebug = 0\ndebug-assertions = false\n'
          'overflow-checks = false\n\n# Faster to build, slower to run.\n[profile.quick]\ninherits = "release"\nlto = false\n'
          "codegen-units = 16\nincremental = true\n")
    write(out / "Cargo.lock", lock_file(fns))


def lock_file(fns):
    """The lock file of that workspace, as cargo writes it (packages in name order)."""
    maot = [f"maot_{n:02d}" for n in range(MODULE_CRATES)]
    packages = {n: ["game-abi"] for n in fns}
    packages.update({n: ["game-abi", "maot_base"] for n in maot})
    packages.update({"game-abi": [], "game-code": fns + ["game-abi", "modules_aot"], "maot_base": ["game-abi"],
                     "modules_aot": maot + ["game-abi", "maot_base"]})
    out = "# This file is automatically @generated by Cargo.\n# It is not intended for manual editing.\nversion = 4\n"
    for name, deps in sorted(packages.items()):
        out += f'\n[[package]]\nname = "{name}"\nversion = "0.1.0"\n'
        if deps:
            out += "dependencies = [\n" + "".join(f' "{d}",\n' for d in sorted(deps)) + "]\n"
    return out


def module_elf(code):
    """Wraps a raw module in the smallest ELF that ps2-emit accepts."""
    names = b"\0.text\0.shstrtab\0"
    offset = 52
    header = struct.pack("<4sBBB9xHHIIIIIHHHHHH", b"\x7fELF", 1, 1, 1, 2, 8, 1, overlays.BASE, 0,
                         offset + len(code) + len(names), 0, 52, 0, 0, 40, 3, 2)
    sections = bytes(40)
    sections += struct.pack("<10I", 1, 1, 6, overlays.BASE, offset, len(code), 0, 0, 4, 0)
    sections += struct.pack("<10I", 7, 3, 0, 0, offset + len(code), len(names), 0, 0, 1, 0)
    return header + code + names + sections


def generate(args):
    started = time.time()
    step("checking the disc")
    disc, elf, serial, eu = open_disc(args.iso)
    print(f"    {serial} ({KNOWN[serial]}), {len(elf)} bytes, code ok")

    step("compiling the translators")
    emit, gen_modules = build_tools(args.offline)

    out = GEN.with_name("generated.tmp")
    if out.exists():
        shutil.rmtree(out)
    tmp = out / "tmp"
    tmp.mkdir(parents=True)
    env = cargo_env()
    if args.strict:
        env["FFX_EMIT_STRICT"] = "1"
    env["PS2RECOMP_CRATES"] = str(ROOT / "crates")

    step("translating the executable")
    (tmp / SERIAL).write_bytes(elf)
    entries = [x for e in EXTRA_ENTRIES for x in ("--entry", e)]
    run([emit, tmp / SERIAL, DATA / f"functions_{SERIAL}.csv", tmp / "emit", "--chunk", CHUNK, *entries], env, tmp / "emit.log")
    parts = sorted((tmp / "emit" / "src").glob("f[0-9]*.rs"))
    if len(parts) != CRATES:
        die(f"{len(parts)} parts generated, {CRATES} expected")
    for n, p in enumerate(parts):
        write_fns(out, n, p.read_text(encoding="utf-8"))
    functions = dispatch_functions((tmp / "emit" / "src" / "dispatch.rs").read_text(encoding="utf-8"))

    step("extracting the modules loaded from the disc (a few minutes)")
    count, title = 0, None
    with open(tmp / "modules.bin", "wb") as f:
        for number, data, size, funcs, points in disc_modules(disc, eu, serial == ENGLISH):
            if number == TITLE_MODULE:
                title = data
            f.write(struct.pack("<IIII", number, size, len(funcs), len(points)))
            f.write(data[:size])
            for a, b in funcs:
                f.write(struct.pack("<II", a, b))
            f.write(struct.pack("<%dI" % len(points), *points))
            count += 1
    if title is None:
        die("the title module was not found on the disc")
    print(f"    {count} modules")

    step("translating the title module")
    title_map = DATA / f"title_module_{SERIAL}.csv"
    rows = [line.split(",") for line in title_map.read_text().split()[1:]]
    last = int(rows[-1][2], 16) - overlays.BASE
    (tmp / "title.elf").write_bytes(module_elf(title[:last]))
    run([emit, tmp / "title.elf", title_map, tmp / "title"], env, tmp / "title.log")
    title_code = "".join(p.read_text(encoding="utf-8") for p in sorted((tmp / "title" / "src").glob("f[0-9]*.rs")))
    title_table = "\n".join(f"    e({a}, {b}, Some(crate::title::{name}))," for name, a, b, _ in rows)
    write_library(out, functions, title_table, title_code)

    step("translating the battle modules")
    aot = out / "modules_aot"
    write(aot / "aot" / "src" / "lib.rs", (TEMPLATES / "modules_aot/src/lib.rs").read_text(encoding="utf-8"))
    run([gen_modules, tmp / "modules.bin", ROOT / "crates/dispatch/src/interpreted_ops.rs", aot], env, tmp / "modules.log")
    if len(list(aot.glob("aot_[0-9]*"))) != MODULE_CRATES:
        die(f"{len(list(aot.glob('aot_[0-9]*')))} module crates generated, {MODULE_CRATES} expected")

    if not args.keep_temp:
        shutil.rmtree(tmp)
    finish(out, {"kind": "game", "serial": serial, "strict": args.strict, "modules": count})
    print(f"\nDone in {time.time() - started:.0f} s. Now compile the game and its code library:\n"
          "    cargo build --release --manifest-path game/Cargo.toml\n"
          "    cargo build --release --manifest-path game/generated/Cargo.toml")


def stub():
    out = GEN.with_name("generated.tmp")
    if out.exists():
        shutil.rmtree(out)
    for n in range(CRATES):
        write_fns(out, n, "")
    write_library(out, "", "", "")
    aot = out / "modules_aot"
    write(aot / "aot/src/lib.rs", (TEMPLATES / "modules_aot/src/lib.rs").read_text(encoding="utf-8"))
    crates = "../../../../crates"
    for n in range(MODULE_CRATES):
        write(aot / f"aot_{n:02d}" / "Cargo.toml", manifest(f"maot_{n:02d}", [("game-abi", f"{crates}/game-abi"), ("maot_base", f"{crates}/maot_base")]))
        write(aot / f"aot_{n:02d}" / "src/lib.rs", "")
    write(aot / "aot/Cargo.toml", manifest("modules_aot", [("game-abi", f"{crates}/game-abi"), ("maot_base", f"{crates}/maot_base")]
          + [(f"maot_{n:02d}", f"../aot_{n:02d}") for n in range(MODULE_CRATES)]))
    write(aot / "aot/src/tables.rs", "pub static STENCILS: &[Stencil] = &[];\npub static WORDS: &[u8] = &[];\npub static REREAD: &[u16] = &[];\n"
          "pub static INPUTS: &[u32] = &[];\npub static MODULES: &[Module] = &[];\n")
    finish(out, {"kind": "stub"})
    print("Empty crates written: `cargo check` works, but the program cannot run the game.")


def digest(folder):
    """One SHA-256 for all the generated files, to compare two generations."""
    h = hashlib.sha256()
    for p in sorted(folder.rglob("*"), key=lambda p: p.relative_to(folder).as_posix()):
        if p.is_file() and p.name != STAMP and "tmp" not in p.relative_to(folder).parts:
            h.update(p.relative_to(folder).as_posix().encode() + b"\0" + hashlib.sha256(p.read_bytes()).digest())
    return h.hexdigest()


def finish(out, info):
    info["sha256"] = digest(out)
    write(out / STAMP, json.dumps(info, indent=2) + "\n")
    if GEN.exists():
        shutil.rmtree(GEN)
    out.rename(GEN)
    print(f"    game/generated: {sum(p.stat().st_size for p in GEN.rglob('*') if p.is_file()) / 1e6:.0f} MB, sha256 {info['sha256'][:16]}")


def main():
    p = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    what = p.add_mutually_exclusive_group(required=True)
    what.add_argument("--iso", help="your disc image: French, German, Italian or Spanish PAL version")
    what.add_argument("--check-iso", metavar="ISO", help="only check that a disc image is supported")
    what.add_argument("--stub", action="store_true", help="write empty crates, without a disc (cargo check only)")
    p.add_argument("--strict", action="store_true", help="strict MIPS semantics in the translator (see docs/architecture.md); less tested")
    p.add_argument("--force", action="store_true", help="with --stub: replace an existing generation")
    p.add_argument("--keep-temp", action="store_true", help="keep the intermediate files in game/generated/tmp")
    p.add_argument("--offline", action="store_true", help="pass --offline to cargo")
    args = p.parse_args()
    if args.check_iso:
        serial = open_disc(args.check_iso)[2]
        print(f"{serial} ({KNOWN[serial]}): supported")
    elif args.stub:
        stamp = GEN / STAMP
        if stamp.exists() and json.loads(stamp.read_text())["kind"] == "game" and not args.force:
            die("game/generated already contains the translated game; use --force to replace it with empty crates.")
        stub()
    else:
        generate(args)


if __name__ == "__main__":
    main()
