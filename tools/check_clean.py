#!/usr/bin/env python3
"""Fails if a file that git would track contains something from the game, something personal or an unexpected binary.

    python3 tools/check_clean.py

A safety net for common mistakes, not a proof. Python standard library only."""
import getpass
import os
import re
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
MAX_TEXT = 400_000          # bytes; ps2-rt/src/lib.rs is the largest source file
LARGE_TEXT = {"data/functions_SCES_504.91.csv": 600_000, "logic/src/addr.rs": 900_000}

# The only binary files allowed, all of them fonts with their licence next to them.
FONTS = {
    "crates/ffx-engine/fonts": {"BarlowSemiCondensed-Medium", "CabinCondensed-Medium", "ChakraPetch-Medium", "Electrolize-Regular",
                                  "MPLUSRounded1c-Medium", "Rajdhani-SemiBold", "ShareTech-Regular", "UbuntuCondensed-Regular"},
    "game/ffx-play/src/launcher/fonts": {"DejaVuSans", "DejaVuSans-Bold"},
}

FORBIDDEN_NAMES = [
    (r"(^|/)(fns_\d+|game-code|ffx-dispatch|modules_aot|aot_\d+|iop_aot\w*|generated|extraits)(/|$)", "generated game code"),
    (r"(^|/)(ovl_title|aot\d+|f\d\d)\.rs$", "generated game code"),
    (r"(^|/)(voix-japonais|japanese-voices|language-\w+)\.bin$|(^|/)textures/", "player data"),
    (r"(^|/)(ds|ref|_PRECIEUX|_SUPPRIMABLE|runs|game_files|target|build)(/|$)", "working or build folder"),
    (r"(^|/)(SCES|SLUS|SLES|SLPS|SLPM|SCUS)_\d", "game executable"),
    (r"\.(iso|bin|cue|chd|cso|elf|irx|rom\d?|p2s|ps2|psu|max|ffxsnap|ram|vram|gs|xz|zst|zip|7z|rar|gz|tar|wav|vag|adx|pss|ipu|mpg|mp4"
     r"|png|jpe?g|ppm|bmp|tga|dds|exe|dll|so|dylib|a|o|rlib|pdb|log)$", "game data, picture, archive or compiled file"),
]
EU_TABLE = "crates/ffx-rewritten/src/eu_discs.bin"


def eu_table_ok(data):
    """True if the file is only magic, lists of word positions and (size, checksum) records."""
    p = 8

    def number(n):
        nonlocal p
        p += n
        return int.from_bytes(data[p - n:p], "little")

    if data[:8] != b"FFXUE001":
        return False
    for _ in range(4):
        n = number(4)
        p += n
    for _ in range(number(4)):
        n = number(2)
        p += n
    n = number(4)
    p += 16 * n
    return p == len(data)


ALLOWED_NAMES = re.compile(r"^tools/templates/(game-code|modules_aot)/")

CONTENT = [
    (r"/home/[A-Za-z0-9_.-]+|/Users/[A-Za-z0-9_.-]+|[A-Za-z]:\\+Users\\+[A-Za-z0-9_.-]+", "personal path"),
    (r"[A-Za-z0-9._%+-]+@[A-Za-z0-9-]+(\.[A-Za-z0-9-]+)*\.[A-Za-z]{2,}", "e-mail address"),
    (r"pub fn (FUN|OVL)_[0-9a-f]{8}\(c: &mut Ctx\)", "translated game function"),
    (r"^\s*0x[0-9a-f]{8} => \{\s*$\n\s*(if !c\.tick|__nb)", "translated game code"),
    (r"\b(gh[pousr]_|github_pat_|sk-ant-|AKIA)[A-Za-z0-9_-]{12,}|-----BEGIN [A-Z ]*PRIVATE KEY", "secret"),
    (r"(\b0x[0-9a-fA-F]{6,8}\b[, \n]+){400}", "large table of 32-bit words (code?)"),
]
CONTENT = [(re.compile(p, re.M), why) for p, why in CONTENT]
# Font authors: their address belongs to the licence text.
EMAIL_ALLOWED = re.compile(r"/fonts/LICENSE-[\w-]+\.txt$")
COMMON_USERS = {"root", "user", "admin", "runner", "ubuntu", "debian", "build", "docker", "vscode", "home", "guest", "test"}


def git(*args):
    r = subprocess.run(["git", "-C", str(ROOT), *args], capture_output=True)
    return r.stdout.decode("utf-8", "surrogateescape") if r.returncode == 0 else None


def tracked():
    """Files known to git, and those that `git add .` would add."""
    out = git("ls-files", "-z", "--cached", "--others", "--exclude-standard")
    if out is None:
        sys.exit("error: git is required, and this folder must be a git repository (git init)")
    return sorted({f for f in out.split("\0") if f and (ROOT / f).is_symlink() | (ROOT / f).exists()})


def personal_words():
    """Name and address of whoever runs the check: never in a file, wherever the check is run."""
    words = {getpass.getuser(), os.path.basename(os.path.expanduser("~"))}
    for key in ("user.name", "user.email"):
        words.add((git("config", key) or "").strip())
    return {w for w in words if len(w) >= 4 and w.lower() not in COMMON_USERS}


def main():
    problems = []
    personal = [(re.compile(r"(?<![A-Za-z0-9])" + re.escape(w) + r"(?![A-Za-z0-9])", re.I), w) for w in personal_words()]
    files = tracked()
    for name in files:
        path = ROOT / name

        def bad(why, line=None):
            problems.append(f"{name}{':' + str(line) if line else ''}: {why}")

        if path.is_symlink():
            bad("symbolic link")
            continue
        if not ALLOWED_NAMES.match(name) and name != EU_TABLE:
            for pattern, why in FORBIDDEN_NAMES:
                if re.search(pattern, name, re.I if pattern.startswith(r"\.") else 0):
                    bad(why)
        folder, _, base = name.rpartition("/")
        if name == EU_TABLE:
            # Positions and checksums of the German and Spanish programs, parsed to the last byte.
            if not eu_table_ok(path.read_bytes()):
                bad("not the expected table of positions")
            continue
        if base.endswith(".ttf") and base[:-4] in FONTS.get(folder, ()):
            if path.read_bytes()[:4] != b"\0\1\0\0":
                bad("not a TrueType font")
            continue
        data = path.read_bytes()
        try:
            text = data.decode("utf-8")
        except UnicodeDecodeError:
            text = None
        if text is None or "\0" in text:
            bad(f"unexpected binary file ({len(data)} bytes)")
            continue
        if len(data) > LARGE_TEXT.get(name, MAX_TEXT):
            bad(f"unexpectedly large file ({len(data)} bytes)")
        for pattern, why in CONTENT:
            if why == "e-mail address" and EMAIL_ALLOWED.search("/" + name):
                continue
            for m in pattern.finditer(text):
                bad(f"{why}: {m[0].strip()[:60]!r}", text.count("\n", 0, m.start()) + 1)
        for pattern, _ in personal:
            for m in pattern.finditer(text):
                bad("name or address of the current user", text.count("\n", 0, m.start()) + 1)
        if name.startswith("data/") and name.endswith(".csv"):
            for i, line in enumerate(text.splitlines()[1:], 2):
                if not re.fullmatch(r"[\w.$:@~<>*&, -]+,(0x)?[0-9a-fA-F]+,(0x)?[0-9a-fA-F]+,\d+", line):
                    bad("not a function map line", i)
                    break
    for p in problems:
        print(p)
    if problems:
        sys.exit(f"\n{len(problems)} problem(s) in {len(files)} files")
    print(f"{len(files)} files checked, nothing forbidden found")


if __name__ == "__main__":
    main()
