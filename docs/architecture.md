# Architecture

```
your disc image ──► tools/generate.py ──► game/generated/   (ignored by git)
                      │  ps2-emit            fns_00..28      the executable, 11,445 functions
                      │  gen-modules         modules_aot     code modules loaded during the game
                      │                      game-code       address → function tables, title module
                      ▼
crates/  ───────────────────────────────►  game/ffx-play     window, input, menu, engine thread
```

On Android, `game/ffx-play` is built as a library (`src/lib.rs`) and `android/` packages it.

The program is in two parts. The engine (`game/ffx-play`) holds nothing of the game and can be compiled beforehand by
anybody. The translated game is a shared library (`game_code.dll`, `libgame_code.so`) that the engine loads at start,
through the frozen interface of `crates/game-abi`; `crates/dispatch` (`ffx-dispatch`) calls its functions.

There are three Cargo workspaces: the root one and `game/` (the engine) hold no game code and always build;
`game/generated/` is the workspace of the library, written by the generation.

## Generation

- `data/functions_SCES_504.91.csv` is the map of the functions (address, size and, for a few, a name). It contains no
  code. `ps2-analyze` finds the basic blocks and jump tables, `ps2-emit` writes one Rust function per game function.
- A few places of the game are changed by the translator (`crates/ps2-emit/src/code_patches.rs`: 16:9 display).
- Game modules (battle effects, title card) are found on the disc, decompressed and translated by `gen-modules` as shared
  templates: many modules contain the same functions with different addresses.
- Code that is not in any table, or was changed in memory, is run by the interpreter of `ffx-dispatch`. Its instruction
  table is derived from `ps2-emit`'s rules (`tools/interpreter_ops.py`), so both have the same effects.

By default the generated code is byte for byte the code the game was tested with. It departs from the processor's rules
in two rare cases: some functions cut too early by the map return instead of continuing, and an instruction in a branch
delay slot is dropped when it is itself the target of another branch. `--strict` fixes both, but has not been played.

## Crates

| Crate | Role |
|---|---|
| `ps2-elf`, `r5900`, `ps2-analyze`, `ps2-emit` | reading, decoding, analysing and translating the executable |
| `gen-modules`, `maot_base` | translation of the modules, and what the result needs at run time |
| `ps2-rt` | runtime: memory, vector unit, threads, disc, memory card, controller, timing, audio output, save states |
| `ffx-assets`, `ffx-scenery`, `ffx-models`, `ffx-fmv` | the game's file formats: disc table, maps, characters, films |
| `ffx-sound` | the sound driver and voices |
| `ffx-engine` | graphics engine (wgpu): scenery, characters, effects, interface, post-processing |
| `ffx-rewritten` | hand-written Rust versions of game functions, and the hooks that connect the game to the engine |
| `p2s-import` | import of PCSX2 save states |

`ps2-rt` still contains the console's graphics path (GS, VIF1, VU1), ported from PS2Recomp. It is not used to draw:
`moteur_actif()` is a constant, so the compiler removes it. It remains for its unit tests and because the save state
format describes these units.

## A frame

The game thread runs the translated code. When the game would start the graphics chip, `ffx-rewritten` copies the few
values the engine needs (camera, list of objects, poses, interface elements). At each vertical blank `ffx-play` reads the
controller and sends the picture to the engine thread, which reads new files from the disc image when needed and draws.
