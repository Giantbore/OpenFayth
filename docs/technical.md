# Technical notes

To play, the [README](../README.md) is enough. This page is for the curious and for developers.

## How it works

1. `tools/generate.py` reads your disc image and translates the game's program (MIPS machine code) into Rust. This is
   static recompilation: the game logic stays the original one.
2. That code is compiled into a library of its own, loaded by the engine: a program that provides what the console's
   system provided (threads, memory card, controller, disc access) and needs no game code to be compiled.
3. Everything you see is drawn by a new graphics engine (Vulkan or OpenGL ES). It reads models, textures and maps
   directly from the disc image instead of imitating the console's graphics chip.
4. The sound driver is rewritten too; it reads the game's sound banks and driver file from the disc image.

More in [architecture.md](architecture.md).

## OpenFayth Setup without its window

`openfayth-setup --check <iso>` and
`openfayth-setup --build <iso> --target <windows|linux|handheld> --out <folder>`.

The release of OpenFayth Setup is made by `.github/workflows/setup.yml` from `tools/setup/`. It carries the engine compiled for each system,
the compiler and the sources of the game code library, so it needs neither an installation nor an internet connection.
Run again over a game folder, it only replaces the engine when `game-code.txt` shows that the library there still fits
(same interface version, system and disc). Its window (egui) needs OpenGL, and on Linux an X11 or Wayland desktop.
About 5 GB of free disk space and preferably 8 GB of memory are needed.

## Files of the game's folder

| File | Content |
|---|---|
| `game_code.dll`, `libgame_code.so` | the game translated from your disc (on Android: inside the APK) |
| `game-code.txt` | interface version, system and disc of that library |
| `openfayth.ini` | `disc=` the disc image, `keep_logs=` 1 to write a log of each run |
| `settings.txt` | the choices made in the menu |
| `memcard0/` | the game's saves |
| `states/` | save states |
| `language-*.bin`, `japanese-voices.bin` | texts and voices taken from your other discs: never share them |
| `textures/` | texture packs |
| `font.ttf`, `font-numbers.ttf` | a font of your own (optional) |

On a FAT32 card, the disc image is cut in parts: `game.iso.001`, `game.iso.002`... (OpenFayth Setup does it).

## Building with your own tools

The same build with your own tools: a recent stable [Rust](https://rustup.rs) (the authors use 1.99), a C linker,
Python 3.9 or later, and SDL2 at run time.

```sh
python3 scripts/install.py --iso "/path/to/Final Fantasy X.iso"                  # this computer
python3 scripts/install.py --iso "/path/to/Final Fantasy X.iso" --target windows  # or handheld
cd dist/linux && FFX_ISO="/path/to/Final Fantasy X.iso" ./OpenFayth
```

Add `-j 2` or less if memory is short. `python3 tools/generate.py --check-iso <iso>` only tells whether your image is
supported. The `windows` target is cross-compiled from Linux with MinGW-w64 (add `--sdl2 <SDL2.dll>`); the `handheld`
target needs `rustup target add aarch64-unknown-linux-gnu` and [Zig](https://ziglang.org), and fills `dist/handheld/`, to copy to
the memory card with your disc image named `game.iso`.

### Android

Developers can also build the APK with Google's tools, on Linux: the Android NDK, the SDK (platform and build tools 34), a JDK
and the source of SDL2; `android/env.sh` lists the variables to set.

```sh
python3 tools/generate.py --iso "/path/to/Final Fantasy X.iso"
rustup target add aarch64-linux-android
android/build_game.sh
android/build_apk.sh build/android/libmain.so build/android/openfayth.apk
```

Keep `android-signing.key`, which OpenFayth Setup writes next to the APK: without it, a new version cannot be installed over the old one.
A copy is kept in your user folder and used again by itself.

## Languages and voices from the command line

```sh
./OpenFayth --extract-language "/path/to/Final Fantasy X (other language).iso"   # writes language-<name>.bin
cd tools/disc-converter && cargo run --release                                   # the same with a window
```

The Japanese voices come from the 2001 Japanese disc (`SLPS-25050`).

## Options in detail

- **A font of your own**: put a `font.ttf` (or `.otf`) next to `settings.txt` and start the game again: **Your own** appears in the
  list of text fonts. Add a `font-numbers.ttf` to draw the damage digits with another one. Letters the font lacks keep another drawing.
  On Android that folder is `Android/data/org.openfayth.game/files`.
- **PCSX2 texture packs**: put a pack made for PCSX2 in a `textures/` folder next to the program (or set
  `FFX_TEXTURES`) and turn on **HD textures**. PC only. Packs are not included, and support for pictures other than the
  3D scenery has not been tried with a real pack.
- **Detailed models** (off by default, under Mods): the disc holds two models of each main character, a light one for exploration and
  battles (about 1,700 vertices) and a detailed one for close-ups in cutscenes (about 4,700). This option dresses the light one's motions
  with the detailed one everywhere, for Tidus, Yuna, Auron, Kimahri, Wakka, Lulu, Rikku and Seymour. Limits: where the game uses the light
  model, faces keep a still expression and Auron always has his arm in his coat; other outfits, such as Rikku's diving suit, exist
  in one version only. It costs a little graphics power.
- **Fonts**: a sharp font can replace the original letters, separately for subtitles, menus, and icons and damage
  (which includes the words drawn in battle and the damage numbers).
- **Speed up the game** (under Mods, with a button combination of your choice): x1.5 to x8, as far as the computer can follow.
- **Skip cutscenes** (off by default, under Mods): hold Cross for a second; the screen stays black, through cutscenes and
  films, until you have control again.
- **Realistic shadows** (experimental, off by default): may show defects in some places and costs speed. They did not
  appear on a real Linux handheld; a fix has been made since and is not yet confirmed on one.
- **FSR** (AMD FidelityFX Super Resolution 1): renders a smaller picture and upscales it. Not recommended on Linux handhelds,
  where direct 720p is faster.

## Keys

Game controllers known to SDL2 work. On the keyboard:

| Key | Button | | Key | Action |
|---|---|---|---|---|
| arrows | D-pad | | F2 | settings menu (also Select held for 0.4 s, anywhere; a short press is the game's own button) |
| W A S D | left stick | | F1 | show or hide the speed in the window title |
| X, C, Z, V | cross, circle, square, triangle | | F5, F6 | save state (quick, new file) |
| Enter, Space | Start, Select | | F11 | full screen |
| Q, E / 1, 3 | L1, R1 / L2, R2 | | Escape | quit |

## Variables

On Linux, `FFX_GLES=1 ./OpenFayth` uses OpenGL ES instead of Vulkan.

| Variable | Meaning |
|---|---|
| `FFX_ISO` | path of the disc image, instead of the one in `openfayth.ini` |
| `FFX_GLES=1` | OpenGL ES instead of Vulkan (Linux only) |
| `FFX_NATIVE_SCALE` | number of lines of the picture (`720`, `1080`...); `1` = as on the console |
| `FFX_PLAY_SCALE` | size of the window, 1 to 6 |
| `FFX_PLAY_FULLSCREEN=1` | full screen |
| `FFX_AUDIO=0` | no sound |
| `FFX_PLAY_STATS_STDOUT=1` | write the speed every second (50 vbl/s is the normal speed) |
| `FFX_LAUNCHER=1` | open the old launcher page before the game |
