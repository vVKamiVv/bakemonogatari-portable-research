# Sprites (`#AMA` + `#AMT`)

Scene sprites are 2D animations drawn over or under the 3D scene: cut-ins such as KYM's "變態" card, the
stages' still pictures, the characters' name cards. Each is an `.ama` file (the animation) with an `.amt` file of
the same name (its textures, the same `#AMT` format as the models' textures: [model-format.md](model-format.md)).

- 151 pairs, in `rom/sprite/scene/<CHR>/` (`CMN` and the 11 characters).
- Registry category 9 is the list of the `.ama` files, category 10 the list of the `.amt` files, in the same
  order ([file-system.md](file-system.md#the-file-registry-eboot)).
- The battle screen's sprites (`menu` group, ID13659–ID13733, [battle-screen.md](battle-screen.md)) use the same
  format. The bar, gauge and hand files (ID13707, ID13713, ID13711) were checked against the game (test 30,
  2026-12-04). Menu pages captured in tests 84 and 89 were checked against `ama_dump.py` in test 90 (below); other
  menu pages are not yet checked.

`tools/scripts/ama_dump.py FILE.ama [ANIM FRAME OUT.png]` lists a file's animations (node tree, segment lengths,
the textures each one uses) or renders one animation frame to a 480×272 PNG.

Decoded from the data and the EBOOT's animation library at 0xF2000–0xF7FFF: `FUN_000f29a0`, `FUN_000f3380`,
`FUN_000f3588`, `FUN_000f5c28`, `FUN_000f6ba0`, `FUN_000f7c34`, `FUN_000f74a0`. Addresses here are module
addresses (base 0x08804000).

## Which file a scene shows

A scene names a sprite by a **resource number**: a row of file ID08246 (no name in the file list). It is a u32
count (151) and rows of 12 bytes: `{s32 .ama index in category 9, s32 .amt index in category 10, 0}`.
`FUN_000592c8` loads a resource (the table is at `*(0x23D440)`); `FUN_00059514` looks up a loaded one.

| Resource | Index (categories 9 and 10) | File |
|---|---:|---|
| 8 | 1 | `CMN/bg` |
| 13 | 6 | `CMN/cho_start` |
| 18 | 11 | `CMN/random` |
| 30 | 23 | `KYM/w12_hentai` (the "變態" cut-in of KYM scene 71) |
| 102 | 102 | `CMN/stage_nsp` |

Always go through ID08246. Reading category 9 by the resource number gives wrong files: category 9 index 18 is
`HTG/w07_doutei`, but resource 18 is `CMN/random`.

The character and stage variants of `SPRITE_SHOW` take the resource from a second table:

- **`SPRITE_SHOW_CHAR` / `SPRITE_SHOW_B_CHAR` (0x3E / 0x3F):** ID08077, u32 count (6) and rows of 12 s32, one
  column per battle character (the battle index, as in [camera-format.md](camera-format.md#which-shot-plays)).
  `FUN_00064c98` reads the table at `*(0x23D480) + 0x50`, entry row × 0x30 + character × 4. Row 0 is each
  character's `CMN/player_<chr>` (all 11 checked by name). Rows 1 and 2 are KAN's cut-ins; the other entries of rows
  1–5 are −1 (read).
- **`SPRITE_SHOW_STAGE` / `SPRITE_SHOW_B_STAGE` (0x40 / 0x41):** ID08080, u32 count (6) and rows of 16 s32, one
  column per stage. `FUN_0006507c` reads the table at `*(0x23D528) + 8`, entry row × 0x40 + stage × 4. Row 0 is
  `CMN/stage_<stage>` (stage 0 → resource 102 = `stage_nsp`; HAV → resource 97 = `stage_hai`). Rows 1–5 are all −1
  (read from the file, 2026-12-10).

## The command

`FUN_00052e94` (class A: 0x36, 0x3E, 0x40) and `FUN_000530d4` (class B: 0x37, 0x3F, 0x41) handle
`SPRITE_SHOW`. Arguments of 0x36 / 0x37 (the 0x3E / 0x3F variants have a0 = side and the rest one later):

| Arg | Meaning |
|---|---|
| a0 | background animation + 1: when a0 ≥ 1, a second sprite of resource 8 (`CMN/bg`), animation a0 − 1, frame 0 |
| a1 | resource (0x3E: a row of ID08077; 0x40: a row of ID08080) |
| a2 | animation |
| a3 | class A: the frame it holds (truncated to an integer); class B ignores it |
| a4 | duration in frames (`FUN_0005ca78`). Class A ends when a4 ≥ 0 (`FUN_0006084c`), class B only when a4 > 0 (`FUN_00060de0`); otherwise no end |
| a5 | layer → draw priority (`FUN_00060d70`): −2 → 2, −1 → 3, 0 → 10, 1 → 11, 2 → 12, 3 → 14, others 10 |
| a6 | class B only: meter flag (a meter driven by player+0x7E8, side 0's mash count; read from the code); with it set the main animation is not started. 2 of the 246 class B commands in the scene files set it: KRN's scene 102 (frame 135) and KYM's scene 113 (frame 139; test 82). How the meter is drawn: [scene-opcodes.md](scene-opcodes.md) (read from the code, `FUN_00060bec`; it matches the game in both scenes, test 100) |

Class A holds frame a3. Class B plays the animation from frame 0: `FUN_00060de0` sets frame a3, then `FUN_0002b568` (the only call that sets an entry playing, +0x14) restarts it at frame 0. Class B steps in its draw before its first draw (`FUN_0002bce0`), so it shows frame 1 on its start frame, and its update flags the end on the tick after its count is full (module address 0x60B4C), so it ends at start + a4 + 1 (read from the code; the engine does so since test 81). Every sprite ends at the next scene's start, with the scene's other tasks (`FUN_0004ef5c` → `FUN_000587b4` on player+0xA8; read). a2 = −1 in class B plays every animation of the file. The background entry never gets `FUN_0002b568`, so it stays on frame 0 in both classes ([scene-opcodes.md](scene-opcodes.md#effects-sprites-stage)).

### Draw priorities

The draw lists are registered with `FUN_00006d2c` and drawn in order of priority:

| Priority | What |
|---:|---|
| 1 | menu |
| 2, 3 | sprites, layers −2 and −1 |
| 4 | stage models (`Stage_Model`) |
| 5 | characters (the battle loader `FUN_00056ba8`) |
| 6 | translucent parts and particles |
| 8 | the hair shadows' volumes, into the stencil buffer ([lighting.md](lighting.md#hair-shadows)) |
| 9 | the hair shadows' balls ("Shadow Object Draw") |
| 10, 11, 12, 14 | sprites, layers 0, 1, 2, 3 |
| 11 | the movie player `DAT_00175328` (CCSofdecManager, `FUN_0000fbcc`; draws only while a movie plays, `FUN_0000ff10`) |
| 13 | HUD |
| 15 | dialog |
| 17 | now-loading |

So layers −2 and −1 draw under the stage and the characters, layers 0–3 over them.

## File

Offsets are file-relative; the game turns them into pointers when it loads the file (`FUN_000f572c`).

```
header
0x10  u32  animation count
0x14  u32  table of root nodes, one per animation
0x18  u32  segment count
0x1C  u32  segment list
0x20  u32  A track list
0x24  u32  B track list

node
0x04  u32  first child
0x08  u32  next sibling
0x0C  u32  previous node in the file
0x10  u32  segment (0 = none)
0x14  u32  index

segment
0x00  u32  flags
0x04  u32  track A (scale, position)
0x08  u32  track B (texture, colour)
0x0C  u32  track C (the children's transform)
0x10  u32  events (unused: read from the code)
0x14  u32  index
0x18  u32  next segment (in every file: the segment itself)
0x1C  u32  length (frames)
0x20  f32  rect x0, y0, x1, y1 (all 0 = no quad)

track
0x00  u32  loop bits, one per sub-track
0x04  4 × {s16 key count, s16 length}, one per sub-track
0x10  A, B: per sub-track i, {u32 key times, u32 key values} at 0x10 + 8 × i
0x18  C: the same at 0x18 + 8 × i
```

A key time is `{s16 frame, s16 interpolation}` (0 step, 1 linear, 2 Catmull-Rom). A key value is 32 bytes:

| Sub-track | Value | Default (no track) |
|---|---|---|
| A0 | f32 scale x, y, rotation (degrees) | 1, 1, 0 |
| A1 | f32 position x, y, z | 0, 0, 0 |
| B0 | s32 texture (−1 = none), u32 clamp, two words not read (+8, +0xC), f32 UV rect u0, v0, u1, v1 at +0x10 (texels) | no texture |
| B1 | f32 RGBA multiply, u8 RGBA flash at +0x10, s32 blend at +0x14 (1 alpha, 2 additive), two words not read (+0x18, +0x1C) | white, no flash, blend 1 |
| C0 | f32 position scale x, y, rect scale x, y, rotation | 1, 1, 1, 1, 0 |
| C1 | f32 position x, y, z | none |
| C2 | as B1 | none |

A quad's draw entry (`FUN_000f7c34`) takes B0's texture, clamp word and UV rect and B1's colour, flash and blend;
B0 +8/+0xC and B1 +0x18/+0x1C are not read. The segment flag 0x10000 is tested nowhere in the animation library
(0xF2000–0xF7FFF); the C track's flags 0x08, 0x10, 0x20 are (read from the code, 2026-12-10).

## Timing

- An animation has one time t, in frames, for all its nodes: animation frame N is t = N. Fractions interpolate.
- **Segments** (`FUN_000f5c28`): when t reaches a segment's length, the next segment plays with t − length.
  Every segment links to itself, so a segment loops.
- **Sub-tracks** (`FUN_000f3588` and its siblings): with the sub-track's loop bit, t becomes int(t) modulo the
  length plus the fraction (`FUN_000f530c`); without it, t is clamped to the length.
- **Keys** (`FUN_000f5340`): the key used is the last one whose time ≤ int(t) (at t = length: the last key). Step
  keys hold their value. Linear and Catmull-Rom keys move towards the next key. After the last key, a looping
  sub-track moves back to key 0 over the rest of the length; a non-looping one holds the last key.
- Catmull-Rom (`FUN_000f5594`) works on x, y, z; only position tracks use it.
- The flash bytes are interpolated and truncated back to integers.

## Transforms

The tree is walked from the animation's root node (`FUN_000f2e3c`, unsorted): a node, its children, then its
next siblings. Later quads draw on top.

Each node draws its own quad with its parent's state, then its track C changes the state **for its children
only**. The state holds a position, a position scale, a rect scale, a rotation, a colour multiply and a flash.

- **The quad:** the segment's rect, times the rect scale and A0's scale, turned by A0's rotation plus the
  state's rotation, placed at the state's position + the position scale × A1's x, y (turned by the state's
  rotation). Its colour is B1's times the state's; its flash is B1's plus the state's (at most 255).
- **Track C:**
  - position: C1, or A1 with flag 0x10; turned by the state's rotation, times the position scale, added;
  - colour: C2, or B1 with flag 0x20; multiplies the colour and adds to the flash;
  - with flag 0x08: rect scale × A0's scale and rotation + A0's rotation; otherwise C0: position scale × (x, y),
    rect scale × (x, y), rotation + C0's rotation.

The flags are the first word of the C track.

## Drawing

- **Screen:** 480 × 272, origin top left, y down. Positive angles turn clockwise.
- **Quad** (`FUN_000f74a0`): a rotated rectangle. With a texture: texture × colour, UVs in texels; a non-zero
  clamp word in the B0 key clamps the texture at its edges (GE wrap `0x101`), 0 repeats it. Without a texture, a
  flat colour. The engine does the same.
- **Flash:** the flash goes into the GE fog colour, and its alpha is the fog factor: the drawn colour becomes
  lerp(colour, flash RGB, flash alpha).
- **Blend:** 1 = alpha blending (GE 0x32), 2 = additive (GE 0xA2: source × alpha + destination), 0 = an alpha test
  with no blending, 3 = subtractive (read from the code). No drawn quad uses 0 or 3: across the 273 `.ama` files the
  quads' colour keys (B1) hold 1 (7,981 keys) and 2 (1,045 keys) only, and 0 appears only in 222 child-colour keys
  (C2, in 26 files), whose blend word sets no quad's blend (test 82). The engine blends 0 and 3 as 1.

## In the engine

`engine/src/sprite.rs` samples an animation into screen quads; `Scene::sprites` in `engine/src/main.rs` loads a
resource's files the first time it shows and draws its quads at the layer's priority
([engine.md](engine.md#scene-commands)). The background sprite gets the same class, duration and layer as the
sprite.

## Checked

2026-12-03 ([testing.md](testing.md), test 29):

- `ama_dump.py` renders `KYM/w12_hentai` animation 0 like a game frame captured earlier from KYM scene 71: the
  black face with 目 目, the hair strand, the letterbox bars and the grey background at the same place (the game's
  HUD and subtitles are drawn separately).
- The engine's `--scene KYM:71` holds the sprite on its start frame for frames 0–44 (0x36, 45 frames) and plays
  it from frame 45 (0x37), up to the pink 變 ("hen.") card. This agrees with the in-game class A/B test (test 10).

2026-12-16 (test 90):

- Captured game frames of KYM line 150 (KYM scene 71, `KYM/w12_hentai`) matched `--line KYM:150` at frames 1–9, 16,
  23 and 37 (mean per-channel difference 12.4–20.2 out of 255, mostly the HUD). HTG countered at frame 45, so test 90
  has no later frames. Test 100 captured the whole scene, frames 0–150 and a few updates after them. Outside the HUD it
  differs from the engine by 1.2 levels of 255 in the median frame and by 1.8 at most.
- Every menu page captured in tests 84 and 89 matched its `.ama` sprites drawn with `ama_dump.py` (`tree` and `draw`):
  the logos (ID14125), the title and its choices (ID14157), the main menu (ID14197, ID14199, ID14201, ID14203 and the
  button bar ID14131), the story list (ID14145, ID14147, ID14149, ID14151) and the dialog (ID14057, alone and over the
  story list and main menu).
- Across those menu comparisons, the mean difference was at most 0.78 per channel (out of 255; at most 0.67 across
  channels), and at most 0.95 % of pixels differed by more than 8, with font text and button-bar icons masked.
- Each page animation's own position keys placed it with no extra offset. Cursor bars and main-menu "new" marks sat on
  their item's root (or the dialog's chosen row y), matching `FUN_0002b808`. Animated parts' frames (such as skylines,
  cursor bars and "new" marks) were fitted to each capture. The dialog's whitening rectangle (0xC0FFFFFF) is drawn by
  `FUN_0008a6dc`, so the test 90 comparison script added it under the button bar.
- `ama_dump.py` clamps every texture at its edges. The main menu's skyline (clamp word 0) matched only after repeating
  its 512-pixel-wide texture twice side by side, matching the game's texture wrap.
- Not yet compared (no captures): the story animals (ID14147 animations 1–5), the other stories' skylines, the rank
  stamps (ID14145 animations 13–18), the main menu's opened columns (ID14199 animations 10–58), the title's flash
  (ID14157 animation 2), dialog kinds 8 and 9, and the other pages (character select, エクストラ, the net lobby).

## Not yet known

- Nothing in this file is open from the code (2026-12-10); checks still to make against the game are in
  [open-checks.md](open-checks.md).
