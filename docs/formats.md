# File formats

All values are little-endian. "Decoded" means the layout is confirmed across every file
of that type; "known" means the meaning is understood too.

## File types

| Ext | Magic | What it is | Status |
|---|---|---|---|
| `.adx` | `80 00` | CRI ADX audio (voices, music, stage ambience). Its length in seconds is samples (+0x0C) / rate (+0x08), both big-endian u32 | decoded, see [audio-format.md](audio-format.md#adx-streams); standard: vgmstream, ffmpeg |
| `.pmf` | `PSMF` | PSP movie: a PSMF header (the stream's offset and size, big-endian u32 at +8 and +0xC; the start and end time, big-endian u32 at +0x56 and +0x5C, in 1/90000 s), then an MPEG-2 program stream whose video stream 0xE0 is H.264 Main, 480 × 272, 30000/1001 frames a second. `exrom.cpk`'s movie 21 has no audio stream (ffprobe); the story's movies take their sound from the `.adx` beside them ([menus.md](menus.md#story-movies)). The movie's length is (end − start) / 90000 seconds, or / 3000 in frames at 30 a second (`movie::length`). All 227 `.pmf` files start at 90000 and last a whole number of 3003-tick frames (counted in the files). Whether the scene movies in `rom.cpk` carry sound is not yet known | decoded by the engine (`engine/src/movie.rs`, OpenH264; test 79); standard: ffmpeg |
| `.phd` | `PPHD` | sound-effect bank: tones and sample table | partly: tone → sample, see [audio-format.md](audio-format.md#sound-effect-banks-phd--pbd) |
| `.pbd` | (none) | the bank's PS-ADPCM samples | decoded, see [audio-format.md](audio-format.md#sound-effect-banks-phd--pbd) |
| `.amo` | `#AMO` | 3D model (contains bone names such as `BLK_HEAD`) | partly: see coreynguyen/mxs_bakemonogatari_psp |
| `.amt` | `#AMT` | texture(s); `rom/chara/*_SDM_<STAGE>.amt` are the characters' shade maps ([lighting.md](lighting.md)) | partly: read by BakeTranslation |
| `.ama` | `#AMA` | sprite animation (scene sprites, `rom/sprite/scene/`; menu sprites) | decoded for the 151 scene sprites, see [sprite-format.md](sprite-format.md); the battle screen's menu sprites use the same format ([battle-screen.md](battle-screen.md)); the menu pages captured in tests 84 and 89 match `ama_dump.py` (test 90); other menu pages are not yet checked |
| `.amm` | `#AMM` | motion (skeletal animation) | decoded, see [motion-format.md](motion-format.md) |
| `.bsk` | `#BSK` | motion table: motion number → the character's motion file | partly, see [motion-format.md](motion-format.md#which-motion-a-scene-plays) |
| `.amc` | `#AMC` | camera animation | decoded, see [camera-format.md](camera-format.md) |
| `.ame` | `#AME` | particle effect (`rom/particle/`, 12 files): a tree of emitters, drawables and modifiers; scenes name them through ID08178 | decoded and known for all 12 files (read from the code, 2026-12-10), see [particles.md](particles.md); the engine plays them (`engine/src/particle.rs`) |
| `.amb` | `#AMB` | container ("bundle") | **decoded**, see below |
| `.bin` | (none) | tables, name lists; talk lines and their text ([talk-lines.md](talk-lines.md)), deck tables ([battle-flow.md](battle-flow.md)) | per file |
| `.bip` | (none) | lip-sync line, one level and vowel per frame (`rom/clipper/`) | decoded, see [model-format.md](model-format.md#lip-sync) |
| `.pgf` | `PGF0` at 0x04 | PSP font: the game's text font `rom/font/ESC_HGPMB.pgf`, outside the CPKs | decoded, see [font-format.md](font-format.md) |

## `#AMB` container

```
0x00  char[4] "#AMB"
0x04  u32     0x20
0x0C  u32     3            version
0x10  u32     count
0x14  u32     table_offset
table_offset: count × { u32 offset; u32 size; s32 flag; u32 pad }
```

Uses seen so far:

- model bundles: entries are `#AMO` (see [model-format.md](model-format.md));
- `rom/database/SCENE_<chr>.amb`: 150 scenes each (12 files: one per character plus `CMN`);
- `rom/chara/<CHR>_SVA.amb`: the shapes of a character's hair shadows, `#AMO` models (registry category 0x17; see
  [lighting.md](lighting.md#hair-shadows));
- `rom/stage/<stage>.amb`: the stage's `#AMO` models;
- `rom/database/STAGE_<STAGE>.amb`: 40 stage layouts (HAV 11), see [stage-format.md](stage-format.md).

## Scene command lists (`SCENE_<chr>.amb` entries)

Each of the 150 entries is one scene:

```
u32 count
count × command (0x30 bytes):
  0x00  s32    start   frame the command fires on, or -1 = immediately
  0x04  u32    opcode
  0x08  f32/s32 args[10]   mostly floats; meaning depends on the opcode
```

All 1,800 scenes (6,468 commands) in the 12 files fit `size = 4 + count × 0x30`.
35 distinct opcodes are used; the highest is `0x44` (68).

### Runtime

- `FUN_000656b4` loads, for each of the two participants, their `SCENE_<chr>.amb`,
  `scene_table_<chr>.bin` and `scene_reaction_table_<chr>.bin`, plus the `CMN` versions.
  They are database categories 7/0–38 in the [file registry](file-system.md#the-file-registry-eboot).
  It also loads each side's `random_motion_<chr>.bin` (11 files, rows of 18 s32): the rows that
  `RANDOM_MOTION` (0x39) picks from. Its default categories come from the unnamed files ID08180
  and ID08188 (u32 count, rows of 12 s32, one column per battle index). Both are in
  [scene-opcodes.md](scene-opcodes.md#random_motion-0x39).
- A scene's command list is stored at `player + 0x80 + side × 0x1C` (pointer) and
  `+ 0x84` (count).
- `FUN_00054b3c` → `FUN_00054bdc` is a **preload pass**: before a scene plays, it walks the
  commands and queues the resources they need.

### Opcodes

See [scene-opcodes.md](scene-opcodes.md): the executor, the handler table and all 70 opcodes.
