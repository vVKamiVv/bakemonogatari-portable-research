# Stages (battle backgrounds)

A stage is the 3D set behind a battle: the classroom, the park and so on. There are 16. Each one is built from
**parts** (models). A **layout** says which parts to show and where. A **scene preset** picks a layout, a camera,
a clear colour and fog. Scenes switch presets with `SCENE_PRESET` (0x2E).

Everything here was decoded from the EBOOT and checked against the running game (see *Checked in the running
game* below). `tools/scripts/stage_dump.py ROM_DIR [STAGE]` prints all of it.

## Stage numbers and files

The stage number s comes from the battle setup (the battle loader's struct +0x1C; the tutorial uses 1). Each
stage's files are entries s + 0x00 … s + 0x60 of EBOOT registry category 4:

| Index | File | What |
|---|---|---|
| s + 0x00 | `rom/stage/<stage>.amb` | `#AMB` of `#AMO` models (the parts' meshes) |
| s + 0x10 | `rom/stage/<stage>.amt` | the textures |
| s + 0x20 | `rom/database/stage_<stage>.bin` | part list |
| s + 0x30 | `rom/database/stage_data_<stage>.bin` | preset count and camera ranges |
| s + 0x40 | `rom/database/stage_cam_<stage>.bin` | the 4 camera files |
| s + 0x50 | `rom/database/stage_<stage>_scene.bin` | scene presets |
| s + 0x60 | `rom/database/STAGE_<STAGE>.amb` | 40 layouts |

Category 4 entries from 112 on are the part animations. Stages 0–15: NSP, CLS, ROU, HAI, SGT, TKS, BRD, HOS,
SRE, KRM, SRM, CTY, NSM, NSN, SRN, HAV. HAV uses HAI's camera list and has only 11 presets; the others have 81.

All `.bin` files are `u32 count` + count records. The game loads them into the stage database at static
`0x23D358` and keeps a pointer to the first record (just past the count).

## Part list (`stage_<stage>.bin`), 32 bytes per part

```
0x00  s32  textures   registry category 4 index of the .amt (always 0x10 + stage)
0x04  s32  model      entry in rom/stage/<stage>.amb
0x08  s32  anim       registry category 4 index of an animation, −1 = none (only a few parts have one)
0x0C  s32  0
0x10  f32  anim start frame: −1 = from a global counter; any other value starts at frame 0
0x14  f32  sound      ≠ 0: play the tone below while the animation runs
0x18  f32  tone       tone of bank 1 (es_s_btl)
0x1C  f32  frame      the animation frame the tone plays on
```

**Part animations** (read from the code, 2026-12-10): each part with an animation is a motion controller. At every
layout change (`FUN_0002c888`) the animation starts again, looping: at frame 0, or for +0x10 = −1 at a global
counter (`*(0x1771F8) + 0x6C`) modulo (its frames − 1). The motion is attached by node names like a character's
([motion-format.md](motion-format.md#which-motion-node-drives-a-model-node)). With +0x14 ≠ 0, the motion update
(`FUN_000262d8`) plays tone +0x18 of bank 1 whenever the animation is on frame +0x1C. Earlier notes read +0x14–0x1C
as a loop range; that is wrong.

Parts with an animation (counted in the files): NSP part 26, NSM and NSN part 25 (tone 34 at frame 2 each), SRM
part 1 (tone 33 at frame 10), BRD part 22, CTY parts 5–10 (start −1). The engine does not play part animations or
their tones yet.

Several parts can use the same model (CLS parts 6–10 are all model 6, placed side by side).

## Layouts (`STAGE_<STAGE>.amb`), 40 entries

Each entry is `u32 count` + count placements of 68 bytes (17 words). 23 of the 640 layouts are empty.

| Word | Type | Meaning |
|---|---|---|
| 0 | s32 | part (index in the part list) |
| 1 | s32 | shown (0 = hidden; another function shows or hides all parts that have this set) |
| 2 | s32 | mode, for parts attached to the camera (word 3 ≠ 0): 0 placed in the world; 1 placed at an offset along the camera's axes; 2 the same with word 9 as the height (see below; read from the code) |
| 3 | s32 | 0 = placed in the world; ≠ 0 = attached to the camera, words 8–10 are offsets along the camera's axes (skies, far backdrops) |
| 4 | s32 | always 0 |
| 5–7 | f32 | scale x, y, z |
| 8–10 | f32 | position x, y, z |
| 11–13 | f32 | rotation x, y, z in degrees |
| 14 | s32 | ≠ 0: scroll the texture |
| 15–16 | f32 | texture scroll per frame in u and v (wraps at 1; e.g. 0.001 for a sky) |

The scroll (read from the code, `FUN_0002cb64`, 2026-12-10) adds words 15–16 each frame to an offset kept per
part (shared by the part's placements); a value of 1 or more wraps by −1. While the part draws, the offset is the
material effect slot 6's UV offset, so only materials with effect callback 6 scroll
([model-format.md](model-format.md#material-list-and-materials)). Some scrolling placements have no such
material: NSP part 24, BRD part 19, HOS part 7, NSM part 23 (counted in the files). The engine does not scroll
textures yet.

Scale and rotation are read from this data every frame. Position, shown and mode are copied into the part when
the layout is applied.

A part's matrix is T(position) · R · S with R = Rz · Ry · Rx (`FUN_000e4c48`). A camera-attached part in mode 1 or 2
is placed each frame at P = eye + w10 · F + w9 · U + w8 · Rt, where F is the camera's forward axis and U and Rt its
up and right axes turned by the camera's roll about world Z (`FUN_0002cb64`, `FUN_0000bc08`); mode 2 then sets
P.y = w9. Its matrix is then R · T(P) · S, so it moves with the camera and its rotation does not follow the camera.
A layout's parts are drawn in file order, camera-attached ones mixed with the rest (read from the code, 2026-12-09).
The engine places them so since 2026-12-09 (`formats::cam_placement_matrix`; test 85 rendered NSP, CTY, HOS and
NSN with their skies). The current layout number is at stage+0x5998, the stage number at stage+0x5994
(stage = player+0x48).

**Stage yaw** (stage +0x5A08, degrees, set by `STAGE_ROT_Y` through `FUN_0002c7a8`): `FUN_0002cb64` adds it to
the Y rotation of every world part, R = Rz · Ry(rot y + yaw) · Rx; the part's position is not turned, and
camera-attached parts do not get it. A timed `STAGE_ROT_Y` sets the yaw back to 0 when its task ends
(`FUN_000612b4`; read from the code, 2026-12-10). The engine does not add the yaw yet.

**Culling:** material flag bit 1 turns GE culling (`0x1D`) on; effect callbacks 5, 9 and 13 turn it off
([model-format.md](model-format.md#material-list-and-materials)). The cull direction (`0x9B`) is 0 for every
ordinary draw; only the passes of `FUN_000270f0` use 1 (`FUN_000d7628`; read from the code). In the engine's view and
projection, direction 0 culls faces that wind clockwise on screen (test 90). Every triangle of `CLS_FLOOR` (stage part
15, `CLS.amb` entry 11, material flag bit 1 set) has its vertex-order normal along +y, so seen from above it winds
counter-clockwise, and the floor is drawn in every test 90 game frame where it is in view (for example, KYM scene 114
frame 54 and line 554 frame 96). The engine draws without culling.

## Camera ranges (`stage_data_<stage>.bin`), 1 record of 40 bytes

```
s32 preset count   (81; HAV 11)
s32 lo0, hi0, lo1, hi1, lo2, hi2, lo3, hi3
s32 40             (HAV 11; unused: read from the code)
```

A preset's camera number c with lo_k < c < hi_k means camera file k (from `stage_cam`, registry category 0x18)
and n = c − lo_k − 1: a still camera at frame n of the file's one shot for k = 0–1, shot n played for k = 2–3
(see [camera-format.md](camera-format.md#which-shot-plays)). For CLS: 1–13 → file 0, 16–27 → file 1, 30–37 →
file 2, 40–45 → file 3.

## Scene presets (`stage_<stage>_scene.bin`), 44 bytes each

| Word | Meaning |
|---|---|
| 0 | camera: −2 = reset the camera, −1 = keep it, ≥ 0 = camera shot (see the ranges above) |
| 1 | layout (0–39) |
| 2–4 | clear colour R, G, B (what shows where there is no geometry) |
| 5–6 | fog start, fog end (f32) |
| 7–9 | fog colour R, G, B |
| 10 | 255 (ignored: the colour is masked to 24 bits) |

`SCENE_PRESET` takes its preset number modulo the preset count. −1 = random: (a random number % 40) % the preset
count, except the first random pick of a battle, which is preset 0 (read from the code). The random number is the
next of four numbers drawn for each scene (`FUN_0004e61c`: player +0x28…+0x34, cycling with +0x40). They are drawn
when the scene is requested (`FUN_00055b10` → `FUN_0005c0e0`), with the game's LFSR (`FUN_000e9aec`), skipping any
number whose value % 80 equals one of the last 40 drawn. The LFSR is seeded once at start-up from the clock
(`FUN_000001a0` → `FUN_000e99cc`), so the picks differ from run to run (read from the code, 2026-12-10). The engine
uses preset 0 for every random pick.

`RANDOM_MOTION` calls `FUN_0004fc64` with its row's preset (71 in every `random_motion_<chr>.bin`) without the
modulo ([scene-opcodes.md](scene-opcodes.md#random_motion-0x39)). Preset 71 keeps the camera (−1) and sets a
layout (CLS: layout 9). HAV has only 11 presets, so the game reads preset 71 from past the end of HAV's file (read
from the code); what shows then is not yet known. The engine takes the preset modulo the count.

## Checked in the running game

In the tutorial (stage 1, CLS, PPSSPP, 2026-12-02):

- The stage database in RAM (`0x23D358`) matched the files byte for byte: part list at +0x2C (count at +0x30),
  presets at +0x4C, layout table at +0x3C (40 × {records, count, ?}), preset count 81 through +0x14.
- stage+0x59B8 held the clear colour (90, 35, 0) and the GE fog colour was 0x00235A, as in the CLS presets.
- Writing scale y = 0.4 into the five placements of the live layout (1) squashed the whole classroom to the
  bottom of the screen, with the dark orange-brown clear colour above it; writing the file values back restored
  it. In test 8 ([testing.md](testing.md)), changing `SCENE_PRESET` 51 → 49 changed the background: those two
  presets differ only in their layout (21 vs 19).

## Not yet known

- Camera-attached placements are in 15 of the 16 stages' layouts, all but HAV: mode 1 in all 15 (NSN 42, NSM 38,
  NSP 35, HOS 34, CTY 24, BRD 14, and 1–3 in the rest), mode 2 in NSP, NSM and NSN (16 each), mode 0 in CTY, NSM,
  NSN, NSP and SGT (1–6 each; test 82). Not yet compared with a game frame.
- What HAV shows for `RANDOM_MOTION`'s preset 71: it is 3,128 bytes into a 512-byte heap block, past the 488-byte
  file (read from the code), so it depends on what the heap holds there.
- Models and textures: [model-format.md](model-format.md); camera files: [camera-format.md](camera-format.md).
