#!/usr/bin/env python3
"""The single entry point: generates the game's code from YOUR disc image, compiles it and puts everything in one folder.

    python3 scripts/install.py --iso "/path/to/Final Fantasy X.iso" [--target linux|windows|handheld] [-j 2]

The result is in dist/<target>/. Keep it to yourself: the program is built from your disc."""
import argparse
import os
import platform
import shutil
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
TARGETS = {"linux": None, "windows": "x86_64-pc-windows-gnu", "handheld": "aarch64-unknown-linux-gnu"}


def run(command, env=None):
    print("==> " + " ".join(str(c) for c in command), flush=True)
    if subprocess.run([str(c) for c in command], env=env).returncode:
        sys.exit("error: the step above failed")


def main():
    p = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    p.add_argument("--iso", required=True, type=Path, help="European (PAL) disc image: English, French, German, Italian or Spanish")
    p.add_argument("--target", choices=TARGETS, help="default: the computer you are on")
    p.add_argument("-j", "--jobs", type=int, help="parallel compilation jobs (lower it if memory is short)")
    p.add_argument("--sdl2", type=Path, help="Windows target: path of SDL2.dll, copied next to the program")
    p.add_argument("--offline", action="store_true")
    a = p.parse_args()
    target = a.target or ("windows" if os.name == "nt" else "linux")
    iso = a.iso.resolve()
    offline = ["--offline"] if a.offline else []

    run([sys.executable, ROOT / "tools" / "generate.py", "--iso", iso, *offline])

    env = dict(os.environ)
    triple = TARGETS[target]
    if os.name == "nt" and target == "windows":
        triple = None  # native build
    elif target == "linux" and platform.machine() not in ("x86_64", "AMD64"):
        print("note: only x86-64 has been tried for the linux target")
    if target == "handheld":
        linker = str(ROOT / "scripts" / "handheld" / "zig-cc")
        env["CARGO_TARGET_AARCH64_UNKNOWN_LINUX_GNU_LINKER"] = linker
        env["CC_aarch64_unknown_linux_gnu"] = linker
        env["CARGO_TARGET_AARCH64_UNKNOWN_LINUX_GNU_RUSTFLAGS"] = "-C target-cpu=cortex-a53"
    build = ["cargo", "build", "--release", "--manifest-path", ROOT / "game" / "Cargo.toml", "--bin", "ffx-play", *offline]
    if triple:
        build += ["--target", triple]
    if a.jobs:
        build += ["-j", a.jobs]
    run(build, env)
    # The translated game is a library of its own, which the program loads.
    library = ["cargo", "build", "--release", "--manifest-path", ROOT / "game" / "generated" / "Cargo.toml", "-p", "game-code", *offline]
    library += build[build.index(ROOT / "game" / "Cargo.toml") + 3 + len(offline):]
    run(library, env)

    built = Path(env.get("CARGO_TARGET_DIR", ROOT / "game" / "target"))
    built_library = Path(env.get("CARGO_TARGET_DIR", ROOT / "game" / "generated" / "target"))
    exe = "ffx-play.exe" if target == "windows" else "ffx-play"
    out = ROOT / "dist" / target
    out.mkdir(parents=True, exist_ok=True)
    shutil.copy2(built / (triple or "") / "release" / exe, out / (exe if target == "handheld" else exe.replace("ffx-play", "OpenFayth")))
    name = "game_code.dll" if target == "windows" else "libgame_code.so"
    shutil.copy2(built_library / (triple or "") / "release" / name, out / name)
    if target == "windows":
        if a.sdl2:
            shutil.copy2(a.sdl2, out / "SDL2.dll")
        then = "put your disc image (.iso) in that folder" + ("" if a.sdl2 else " and SDL2.dll (64-bit)") + ", then start OpenFayth.exe"
    elif target == "handheld":
        launcher = (ROOT / "tools" / "setup" / "app" / "launchers" / "launch.sh").read_text(encoding="utf-8")
        (out / "launch.sh").write_text(launcher.replace("@LOGS@", "0"), encoding="utf-8", newline="\n")
        then = "copy this folder to the memory card, add your disc image named game.iso, and start launch.sh"
    else:
        then = f'run:  cd "{out}" && FFX_ISO="{iso}" ./OpenFayth'
    print(f"\nDone: {out}\nNow {then}")


if __name__ == "__main__":
    main()
