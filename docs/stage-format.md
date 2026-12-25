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
| s + 0x60 | `rom/database/STAGE_<STAGE>.amb` | 40 layouts (HAV 11) |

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
counter (`*(0x1771F8) + 0x6C`) modulo (its frames − 2): `FUN_00026980` returns the frames − 1, and `FUN_0002c888`
takes 1 more off. The update that applies the layout already moves the motion to frame 1. Hidden parts stand still
(`FUN_0002c438`; read, 2026-12-20). The motion is attached by node names like a character's
([motion-format.md](motion-format.md#which-motion-node-drives-a-model-node)). With +0x14 ≠ 0, the motion update
(`FUN_000262d8`) plays tone +0x18 of bank 1 whenever the animation is on frame +0x1C. Earlier notes read +0x14–0x1C
as a loop range; that is wrong.

Parts with an animation (counted in the files): NSP part 26, NSM and NSN part 25 (tone 34 at frame 2 each), SRM
part 1 (tone 33 at frame 10), BRD part 22, CTY parts 5–10 (start −1).

The engine plays the motions (`Scene::part_motion`) and their tones since test 99. The motions were compared with the
game ([below](#checked-in-the-running-game)); the tones were not. Seen in the engine: the parts move in NSP, NSM and NSN
with preset 69, SRM with 38, BRD with 0 and CTY with 22. The tones come on scene frames 1 and 91 (NSP, preset 69) and 9
(SRM, preset 38).

The global counter that CTY's parts start from goes up once per update of the scene manager (`FUN_000565ec`), from the
match's loading on. The engine counts from the scene player's start instead (a shortcut), so CTY's street stands at
another place in the engine.

Several parts can use the same model (CLS parts 6–10 are all model 6, placed side by side).

## Layouts (`STAGE_<STAGE>.amb`), 40 entries

Each entry is `u32 count` + count placements of 68 bytes (17 words). HAV has only 11 entries, so there are 611
layouts in all; 23 of them are empty (counted in the files).

| Word | Type | Meaning |
|---|---|---|
| 0 | s32 | part (index in the part list) |
| 1 | s32 | shown (0 = hidden; another function shows or hides all parts that have this set) |
| 2 | s32 | mode: 0 = turned by words 11–13; 1 = faces the camera; 2 = turns to the camera about the vertical only. It also applies to parts placed in the world (see below; read from the code) |
| 3 | s32 | 0 = placed in the world; ≠ 0 = attached to the camera (skies, far backdrops): in modes 1 and 2, words 8–10 are offsets along the camera's axes |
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
material: NSP part 24, BRD part 19, HOS part 7, NSM part 23 (counted in the files). The texture has already moved one
step on the first drawn frame, and hidden parts scroll too (read). The engine scrolls them so since test 99. Its skies
move in NSP preset 7, BRD preset 1 and HOS preset 1 (checked in the engine).

Scale and rotation are read from this data every frame. Position, shown and mode are copied into the part when
the layout is applied. The shown flag is kept per part, so a part's last placement decides (`FUN_0002c888`). Only
NSN layouts 18 (part 9) and 20 (part 8) place a part both shown and hidden; it is hidden (counted in the files).

**Matrix** (read from the code, 2026-12-20). A part's matrix is T(P) · turn · S. The turn comes from the mode
(`FUN_000269f0`, `FUN_000276f0`), and the place P is put in afterwards (`FUN_000e4d5c`):

- **Mode 0:** Rz · Ry · Rx from words 11–13 (`FUN_000e4c48`).
- **Mode 1:** the inverse of the camera's rotation, roll included. The part faces the camera.
- **Mode 2:** as mode 1, but the X and Z axes lose their height (y = 0) without being normalised again, and the Y axis
  is (0, 1, 0). The part turns only about the vertical.

P is words 8–10, except for a camera-attached part in mode 1 or 2. That one is placed each frame at
P = eye + w10 · F + w9 · U + w8 · Rt. F is the camera's forward axis; U and Rt are its up and right axes turned by the
camera's roll about world Z (`FUN_0002cb64`, `FUN_0000bc08`). Mode 2 then sets P.y = w9. Last, words 11–13 turn this P
about the world's origin (inferred from the code's matrix order, not checked in a run). Modes 1 and 2 use words 11–13
for nothing else.

| Mode | In the world | Attached to the camera |
|---:|---:|---:|
| 0 | 5,437 | 15 |
| 1 | 10 | 201 |
| 2 | 280 | 48 |

(Placements counted over all 611 layouts, 2026-12-21.) The parts in the world with mode 1 or 2 are in ROU, HAI, SGT,
TKS, BRD, HOS, SRE, KRM, SRM, NSN, SRN and HAV, for example BRD's lamp streaks (parts 12–17). 20 placements have both
a mode and a rotation. The engine uses these matrices (`formats::placement_matrix`).

The camera-attached placements are in the layouts of 15 of the 16 stages, all but HAV (counted in test 82). Mode 1 is in
all 15 (NSN 42, NSM 38, NSP 35, HOS 34, CTY 24, BRD 14, and 1–3 in the rest). Mode 2 is in NSP, NSM and NSN (16 each).
Mode 0 is in CTY, NSM, NSN, NSP and SGT (1–6 each). On CLS only presets 46, 66 and 75 use them.

**Draw order:** a layout's parts are drawn in file order, camera-attached ones mixed with the rest (read,
2026-12-09). Meshes whose material has flag bit 31 come after them, the farthest first
([model-format.md](model-format.md#material-list-and-materials)).

The current layout number is at stage+0x5998, the stage number at stage+0x5994 (stage = player+0x48).

**Stage yaw** (stage +0x5A08, degrees, set by `STAGE_ROT_Y` through `FUN_0002c7a8`): `FUN_0002cb64` adds it to
the Y rotation of every world part, R = Rz · Ry(rot y + yaw) · Rx; the part's position is not turned, and
camera-attached parts do not get it. A timed `STAGE_ROT_Y` sets the yaw back to 0 when its task ends
(`FUN_000612b4`; read from the code, 2026-12-10). At frame f the yaw is a0 · (f − start + 1) up to the last of its a1
frames, then 0. One scene uses it: MYO 58, 0.25° a frame for 125 frames (counted in the 12 scene files). The engine
adds it (`scene::stage_yaw`), but does nothing for a1 ≤ 0, which no scene uses.

**Culling:** material flag bit 1 turns GE culling (`0x1D`) on; effect callbacks 5, 9 and 13 turn it off
([model-format.md](model-format.md#material-list-and-materials)). The cull direction (`0x9B`) is 0 for every
ordinary draw; only the passes of `FUN_000270f0` use 1 (`FUN_000d7628`; read from the code). In the engine's view and
projection, direction 0 culls faces that wind clockwise on screen (test 90). Every triangle of `CLS_FLOOR` (stage part
15, `CLS.amb` entry 11, material flag bit 1 set) has its vertex-order normal along +y, so seen from above it winds
counter-clockwise, and the floor is drawn in every test 90 game frame where it is in view (for example, KYM scene 114
frame 54 and line 554 frame 96).

The engine culls the same way since test 99. In TUB scene 101 culling alone took the mean error against the game
from 42.7 to 2.3 of 255, over the pixels it changed.

**The GE's drawing range.** The GE, the PSP's graphics chip, draws only inside a range of 4096 × 4096 pixels around the
screen. When a corner of a triangle lies outside this range, the GE drops the whole triangle. Before that it cuts the
triangle at the near plane; the game's GE start-up list turns this cut on (`0x1C000001` at 0x15889C). A PC graphics card
instead cuts the triangle at the screen's edge and draws the rest. So the engine showed parts that the game does not: in
MYO scene 101, the tips of two benches in the lower corners.

The engine drops these triangles since test 100 (`in_range` in `render.rs`), and MYO 101 then matches. In its lower
right corner the mean difference is 2.5 levels of 255 with the rule and 53.7 without it. Few other pictures change. Of
64 stage pictures (16 stages, 4 presets each), the rule changed SGT presets 7 and 10 by 1.1 % and 1.8 % of their pixels,
and CTY presets 0 and 10 by less than 0.1 %.

Two public sources confirm the rule for a real PSP (looked up in test 103):

- **The range** is measured on a PSP, in the test [pspautotests,
  `clipping/guardband`](https://github.com/hrydgard/pspautotests/blob/master/tests/gpu/clipping/guardband.expected). A
  triangle with a corner one pixel outside the range is not drawn, on any of the four sides. A triangle with its corners
  exactly on the range's edge is drawn. The engine counts the edge as inside too, since test 103.
- **The near plane** is described in PPSSPP's
  [notes on the GE](https://www.ppsspp.org/docs/psp-hardware/gpu/ge-vertex-pipeline/). The cut comes first, so a corner
  that is cut away does not drop the triangle, even when it lies outside the range. No measured result for this part was
  looked at.

One detail differs in the engine. When the near plane cuts off one corner of a triangle, a shape with four corners is
left. The GE splits it into two triangles (PPSSPP's notes) and checks each on its own, so it can draw one and drop the
other (PPSSPP's source, `Clipper.cpp`). The engine drops both when a corner of either lies outside.

Test 103 looked for such triangles in 176 stage pictures (16 stages, presets 0–10 each). It found 20, in 11 pictures.
Drawing the half that the GE keeps changed no pixel. Scenes were not looked at
([open-checks.md](open-checks.md#scenes-and-sprites)).

PPSSPP 1.20.4's software renderer leaves out more triangles than that, by an error of its own. The engine does not copy
the error ([testing.md](testing.md#headless-testing-no-window-no-sound-no-real-input), the debugger pitfalls).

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
| 0 | camera: −2 = [reset the camera](camera-format.md#which-shot-plays), −1 = keep it, ≥ 0 = camera shot (see the ranges above) |
| 1 | layout (0–39) |
| 2–4 | clear colour R, G, B (what shows where there is no geometry) |
| 5–6 | fog start, fog end (f32) |
| 7–9 | fog colour R, G, B |
| 10 | 255 (ignored: the colour is masked to 24 bits) |

`SCENE_PRESET` takes its preset number modulo the preset count. −1 = a random preset: (a random number % 40) % the
preset count. The first random pick of a battle is always preset 0 (`FUN_000528ac`). *Checked in-game* (test 100):
in all 10 scenes with a random preset, the logged layout is that of the preset which this rule gives. The presets were
29, 25 and 3 in KYM scene 71, 37, 10 and 39 in CMN 130, and 0 for the first random pick of four battles.

The random number is the next of four numbers drawn for each scene (`FUN_0004e61c`: player +0x28…+0x34, cycling with
+0x40). They are drawn when the scene is requested (`FUN_00055b10` → `FUN_0005c0e0`), with the game's LFSR, a shift
register that makes random numbers (`FUN_000e9aec`). A number whose value % 80 equals one of the last 40 drawn is
skipped. The LFSR is seeded once at start-up from the clock (`FUN_000001a0` → `FUN_000e99cc`), so the picks differ from
run to run (read from the code, 2026-12-10).

The engine follows the rule since test 100. Its random numbers are its own, from `--seed`, and it does not skip the last
40.

`RANDOM_MOTION` calls `FUN_0004fc64` with its row's preset (71 in every `random_motion_<chr>.bin`) without the
modulo ([scene-opcodes.md](scene-opcodes.md#random_motion-0x39)). Preset 71 keeps the camera (−1) and sets a
layout (CLS: layout 9).

### HAV

On HAV (stage 15) the game crashed when the first scene with a `RANDOM_MOTION` was due to play (test 100, seen in PPSSPP
only). Three battles on HAV stopped at this point. The scene was CMN 116, which plays behind side 0's choice.

The likely cause is preset 71, which `RANDOM_MOTION` sets without a modulo. HAV has only 11 presets. So the game reads
3,128 bytes into its file's heap block of 512 bytes, past the 488 bytes of the file. In the third battle the main thread
stood in the loop that applies the layout (0x2C920 in `FUN_0002c888`), with 0x28282828 in a register. That is the value
the heap's code writes into its block headers, so the game took a layout from outside the file. That the crash comes
from there is inferred. The engine takes the preset modulo the count, so it does not crash.

A player does not meet this crash. Test 100 made its battles on HAV with a debugger, by writing HAV into the battle's
setup. No story battle uses HAV ([battle-flow.md](battle-flow.md#models)). The place lists of the free battle and of 妄想,
the mode for making a conversation, have names for only 15 stages (ID14267). With every place owned in the save, 妄想
offered those 15 and おまかせ (leave it to the game), never HAV (live, test 101).

**What HAV is for:** it is Shinobu's room in しのビューアー, the Shinobu viewer (sequence 23; `FUN_000630bc` sets stage 15).
Seen live in test 101: the scene object's stage (`*(0x1771F8)` + 0x1C) was 15 there.

HAV is the stage HAI with three of its parts changed (4, 10 and 16) and 11 objects added, `HAV_OBJ_00SNB` to
`HAV_OBJ_10MEM`. Each object is a keepsake of one character: a cap, a basketball, a bag with a chick, cat ears and so
on. HAV's 11 layouts show them step by step:

- Layout 0 shows no keepsake. Each layout after it adds some, up to layout 9, which shows all. Layout 10 shows none
  again.
- The viewer's points, save +0x7080 ([save-format.md](save-format.md#layout)), pick the layout. ID08243 holds the nine
  limits, from 36,000 for layout 1 to 504,000 for layout 9. With 504,000 points written into memory, the game set layout
  9 (`FUN_0005611c`) and showed every keepsake.
- The points rise by 1 about every 5 seconds, and by 720 for each doughnut given to Shinobu. ○ also has another action,
  which sometimes adds 100 (`FUN_000675c4`: never on layout 0, always on layout 9). The points stop at 1,000,000
  (`FUN_00063018`).

**Other stages in the viewer** (read from the code, test 101). At 10, 30 and 50 minutes past each hour the viewer may
change to another stage (`FUN_00062870`). The chance depends on the layout (ID08243, `FUN_00067634`): 0 on layouts 0 and
1, about 30 % on 2 and 3, about 50 % on 4 to 6 and about 80 % on 7 to 9. The new stage is a random one of those that
pass three tests (ID08242, `FUN_000676a4`): it fits the hour, the layout is high enough, and its place is owned in the
save ([save-format.md](save-format.md#unlocks-and-items)).

| Time | Stages, each with the lowest layout that allows it |
|---|---|
| 6:00–11:59 | SRN (8) |
| 12:00–15:59 | HOS (2), BRD (3), SRN (4) |
| 16:00–17:59 | HOS (5), BRD (7) |
| 18:00–6:59 | SRN (2), HOS (6), BRD (9) |

The crash above should not happen in the viewer: none of Shinobu's scenes (SNB) has a `RANDOM_MOTION` (inferred).

## Checked in the running game

In the tutorial (stage 1, CLS, PPSSPP, 2026-12-02):

- The stage database in RAM (`0x23D358`) matched the files byte for byte: part list at +0x2C (count at +0x30),
  presets at +0x4C, layout table at +0x3C (40 × {records, count, ?}), preset count 81 through +0x14.
- stage+0x59B8 held the clear colour (90, 35, 0) and the GE fog colour was 0x00235A, as in the CLS presets.
- Writing scale y = 0.4 into the five placements of the live layout (1) squashed the whole classroom to the
  bottom of the screen, with the dark orange-brown clear colour above it; writing the file values back restored
  it. In test 8 ([testing.md](testing.md)), changing `SCENE_PRESET` 51 → 49 changed the background: those two
  presets differ only in their layout (21 vs 19).

In test 100 each feature below was switched off in the engine. The table gives the error against the game with the
feature and without it, over the pixels that it changes (mean levels of 255). The scenes are in brackets, on NSP unless
the row names another stage:

| Feature | With it | Without it |
|---|---:|---:|
| parts attached to the camera, modes 1 and 2 (HTG 55) | 6.2 | 39.8 |
| the same, mode 1 (HTG 67; MYO 58 from frame 125; MYO 106) | 3.5; 4.4; 5.5 | 34.6; 18.5; 22.7 |
| the sky's scroll (HTG 55; MYO 54) | 5.3; 1.0 | 29.5; 15.5 |
| transparent meshes, farthest first (HTG 55; HTG 67) | 6.6; 4.7 | 35.2; 26.7 |
| the stage's yaw (MYO 58, frames 62–124) | 5.2 | 24.7 |
| parts in the world that face the camera, mode 1: BRD's lamp streaks (KYM 118, frames 63–93) | 8.2 | 23.4 |
| parts in the world that turn about the vertical, mode 2: HAV's part 7 (KAN 103, frames 159–225) | 3.8 | 9.0 |
| a part's motion: the swing on NSM, preset 69 (TUB 59) | 7.3 | 37.4 |

**CTY's street** (parts 5–10, test 100). These parts start from the global counter, and the test shows that rule to be
right to the update. Frame 61 of KYM scene 118 was compared with the engine's, with the engine's counter at the scene's
start set to each value from 1564 to 1580. The best match was 1576, with a mean difference of 3.7 levels over the
picture's lower part. Its neighbours had 5.0 and 4.4. The game's counter should have been 1576 there too: in another run
of the same capture script, a memory dump had it 1,310 ahead of the script's update number, and this scene started on
update 266.

**CTY's far windows.** The windows of CTY's far houses are hatched in the game and whole in the engine (KYM scene 118).
The cause is the depth buffer. The PSP's has 16 bits, so two close surfaces mix; the engine's has 24. A test build that
rounded the engine's depth to 16 bits cut the same windows in the same slanted pattern (test 100). The engine keeps the
windows whole.

## Not yet known

- Models and textures: [model-format.md](model-format.md); camera files: [camera-format.md](camera-format.md).
