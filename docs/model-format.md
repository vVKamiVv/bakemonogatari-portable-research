# Models (`#AMO`) and textures (`#AMT`)

Characters (`rom/chara/<chr>/<chr>.amo` + `.amt`) and stage parts (`rom/stage/<stage>.amb`, an `#AMB` of
`#AMO`, + `rom/stage/<stage>.amt`) use the same formats. 339 models in all.

`tools/scripts/amo_export.py MODEL OUT_DIR --amt TEXTURES [--entry N]` exports one to OBJ + MTL + PNG in its
bind pose (T-pose for characters); add `--motion AMM --frame F` to pose it.

Decoded from the data and the EBOOT's draw code (`FUN_000e6fdc` → `FUN_000e7488` walks the nodes →
`FUN_000d7a68` → `FUN_000d8c70` draws one material). All offsets below are byte offsets; "rel X" means relative
to the start of structure X. The game turns them into pointers when it loads the file.

## `#AMO` header

```
0x00  "#AMO"
0x04  u32  0x30          header size
0x10  u32  nodes         (52 for Hitagi)
0x14  u32  node table    nodes × 0x20 bytes
0x18  u32  AMG count     (41 for Hitagi)
0x1C  u32  AMG table     AMG count × u32 file offsets
0x20  u32  slots         variants per node (15)
0x24  u32  name table    nodes × 32-byte names (HTG_WAIST, HTG_HEAD, XHTG_C00_EYE, ...)
```

**Node table** (0x20 bytes): `id, slot list offset, child, sibling, parent` (the last three are file offsets of
other node entries, 0 = none). The slot list has `slots` × 16 bytes: `AMG index, record id, record offset, 0`,
one per variant of the node. Most nodes point all slots at their record in AMG 0. Swappable parts point at the
other AMGs: in Hitagi, `XHTG_C00_EYE` has 8 eye variants (AMG 1–7), `XHTG_L00_FACE` 7 (AMG 8–14), the two hands
6 each (AMG 15–26) and `XHTG_L00_THIN` 14 (AMG 27–40). See [Swappable parts](#swappable-parts-faces-and-hands).

## `#AMG` (geometry)

```
0x00  "#AMG"
0x04  u32  0x20
0x08  u32  1
0x10  u32  records
0x14  u32  record table (rel AMG), records × 0x50 bytes
0x1C  u32  name table (rel AMG), records × 32-byte names (AMG 0: XHTG_BODY, HTG_WAIST, …)
```

AMG 0 holds one record per node (the whole tree with the default meshes); the variant AMGs hold one record each.

**Record** (0x50 bytes):

| Offset | Meaning |
|---|---|
| 0x00 | rotation quaternion x, y, z, w (f32) |
| 0x10 | position x, y, z, 1 |
| 0x20 | scale x, y, z, 1 |
| 0x30 | flags (high byte seen: 0x60 skinned body, 0x90/0x98 bones, 0x48/0x00/0xC8 meshes) |
| 0x34 | data block (rel AMG) |
| 0x38, 0x3C, 0x40 | child, sibling, parent record (rel AMG, 0 = none) |

A node's world matrix = parent's world × T(position) × R(quaternion) × S(scale).

**Data block**: `u32 id, u32 material list (rel AMG, 0 = no mesh), u32, u32 skin data (rel AMG), …`.

- Nodes with a mesh (the body, face, eyes, hands, stage parts) have a material list.
- Bone nodes have skin data instead. The body's vertices carry no weights in the GPU format, so the game skins
  them on the CPU from these lists: see [motion-format.md](motion-format.md#skinning-in-the-amo).

## Material list and materials

```
material list:  u32 count, u32 table (rel list); table = count × u32 material offset (rel list)
```

**Material** (0x40 bytes, then the first draw chunk):

| Offset | Meaning (GE command it becomes) |
|---|---|
| 0x00 | f32 x, y, z: the mesh's middle, the point the transparent pass sorts by (below) |
| 0x18 | ambient colour ABGR (0x55, alpha → 0x58) |
| 0x1C | diffuse colour (0x56) |
| 0x20 | specular colour (0x57) |
| 0x24 | specular power, f32 (0x5B) |
| 0x28 | flags, below |
| 0x2C | texture id in the `.amt` (−1 = none) |
| 0x30 | texture wrap mode (0xC7) |
| 0x34 | alpha blend function (GE `0xDF`): only `0x32` (alpha blending) and `0xA2` (additive, FIX B = white) occur ([lighting.md](lighting.md#stage-sunlight-additive-parts)) |

Flags: bit 0 reverse normals (GE 0x50; lighting itself is 0x17, set per pass), bit 1 culling (0x1D; culls faces that
wind clockwise on screen, `FUN_000d7628`, test 90, [stage-format.md](stage-format.md)), bit 2 use
the material colours above, bit 3 texturing (0x1E), bit 4 fog (bit 8: the second fog setting), bit 5 alpha
blending (0x21), bit 6 alpha test (0x22), bit 7 specular, bits 12–13 colour source when bit 2 is clear, bits 16–17
billboarding, bits 22–25 and 26–29 effect callbacks (the eyes use 6), bit 31 draw in the transparent pass. Faces
and bodies are `0x109F` / `0x109D`: no alpha test, so the alpha channel of their textures is ignored.
The engine applies the stage ambient to materials with bit 0 set ([lighting.md](lighting.md#in-the-engine)).

Three of these flags in detail (read from the code, 2026-12-20; the engine follows all three since test 99):

- **Bit 1**, culling, also applies to a character's shade-map pass. That pass writes no material state
  (`FUN_000d86dc(3)`), so the last material's bit holds. The bit is set in all 36 character `.amo` files.
- **Bit 6**, the alpha test, passes every alpha above 0. The GE word is 0xDBFF0006 at 0x158B68, in the start-up display
  list at 0x158868. No other code or data was found that sets it (0xDB).
- **Bit 31**, the transparent pass, draws the farthest mesh first. It sorts by the distance from the eye to the
  point at +0x00, times 1000 and cut to an integer (`FUN_000d7a68`, `FUN_000d7fbc`, `FUN_000d7c9c`), with depth writes
  off (0xE7, `FUN_000d69e4`). No character file has a material with this bit, so the pass holds stage meshes only.

Two of these were checked against the game's captures, over the pixels that each one alters:

- The alpha test (stage CLS, tests 95, 97 and 98): with it alone, the mean error of TUB scene 101 fell from 27.2 to 1.4
  of 255.
- The sort (stages NSP and CTY, 8 scenes, test 100): the error is 4.7–12.5 of 255 with it and 17.8–92.4 without it
  ([stage-format.md](stage-format.md#checked-in-the-running-game)).

Read from `FUN_000d8c70` (2026-12-10); counts from all models (counted in the files):

- **Bits 12–13**, used only when bit 2 is clear: the ambient colour (0x55, alpha 0x58) is white for 0, the
  material's +0x1C colour for 1, and a global colour (`FUN_000d6b48`) for 2 and 3; emissive, diffuse and specular
  are 0. Every material with bit 2 clear has 0 here.
- **Bits 16–17:** a billboard. The world matrix is replaced by a turn about the vertical axis towards a direction
  projected on the ground plane: (0, 0, 1) through the inverse view rotation, or with bit 17 an axis of the node's
  own matrix. No material sets these bits.
- **Effect callbacks** (bits 22–25 and 26–29, table at 0x17EBA8; each gets its own number n):

  | n | Function | What it adds to the material |
  |---|---|---|
  | 4 | `FUN_000d8228` | texture level (0xC8) from a table at 0x23F460 |
  | 5 | `FUN_000d8268` | culling off |
  | 6–9 | `FUN_000d8288` | UV offset (0x4A / 0x4B) from the tables at 0x23F240 / 0x23F280; 9 also culling off |
  | 10–13 | `FUN_000d8300` | the same UV offset, and an ambient colour from 0x23F420 multiplied with the colour bits 12–13 pick; 13 also culling off |

  Only 6 (518 character materials, the eyes; 18 stage materials) and 7 (4 NSM materials) occur; bits 26–29 are 0
  everywhere. Slot 6 is written in two places: `FUN_00027f6c` puts the character's char+0x1E0/+0x1E4 there while
  it draws the character, which `LOOK_AT` computes (`FUN_00028a64`: the look direction in the eye node's space,
  clamped to ±0.07 in u and ±0.06 in v), so the pupils move by texture offset; and `FUN_0002cb64` puts a stage
  part's texture scroll there ([stage-format.md](stage-format.md#layouts-stage_stageamb-40-entries)). Slot 7 is
  only set by the transparent pass (`FUN_000d8098`), from per-draw values. The engine does the stage's scroll
  since test 99 and the pupils' offset ([below](#the-pupils-look_at)) since test 100. It does not do slot 7 yet.

**Draw chunk** (16 bytes, the first one at material + 0x40):

```
u32 next chunk (rel list, 0 = last)
u32 vertices   (rel list)
u32 GE VTYPE command (0x12xxxxxx)
u32 GE PRIM command (0x04xxxxxx): bits 16-18 = 3 triangles / 4 triangle strip, low 16 bits = vertex count
```

The game copies these words straight into the display list (base/vertex address, VTYPE, PRIM). Vertex types
used (PSP order: texcoord, colour, normal, position):

| VTYPE | Vertex | Size | Use |
|---|---|---|---|
| 0x1E3 | f32 u, v; f32 normal; f32 position | 32 | characters, most parts |
| 0x19F | f32 u, v; ABGR8888 colour; f32 position | 24 | stages (baked lighting) |
| 0x19C | ABGR8888 colour; f32 position | 16 | stages |
| 0x1E0 | f32 normal; f32 position | 24 | rare (28 chunks) |

Triangle strips alternate winding (every other triangle flipped).

## `#AMT` (textures)

```
0x00  "#AMT"
0x04  u32  0x20
0x10  u32  count
0x14  u32  table (file offsets of count × 0x30-byte entries)
```

Entry:

| Offset | Meaning |
|---|---|
| 0x00 | id (what materials refer to) |
| 0x04 | flags (0x80005110 …), below |
| 0x08 | pixel format: 3 = 32-bit ABGR8888, 4 = 4-bit indexed, 5 = 8-bit indexed |
| 0x0C, 0x0E | log2 width, log2 height (u16) |
| 0x10, 0x12 | width, height (u16) |
| 0x14 | pixel data offset (file) |
| 0x18 | pixel data size (all mip levels: 256² + 128² + … ) |
| 0x1C | 1 in the indexed textures, 0 in the direct-colour ones; ≥ 2 with 4-bit pixels would set TEXMODE bit 8 (one palette per mip level). Does not control swizzling; flags bit 31 does (`FUN_000e9544`, below) |
| 0x20 | palette format (3 = ABGR8888) |
| 0x24 | palette offset (file) |
| 0x28 | palette size |

All 1,242 textures are swizzled, including the 3 direct-colour ones (flags bit 31, `FUN_000e9544`, test 90). 4-bit
pixels are low nibble first.

`FUN_000e9544` turns an entry into GE commands (read from the code, 2026-12-10):

| Flags bits | GE command |
|---|---|
| 2–4 | mip levels after the first (TEXMODE 0xC2 bits 16–18; one TBP/TBW/TSIZE per level) |
| 8–11 | magnification filter (TEXFILTER 0xC6 bits 8–10; 1 = linear) |
| 12–15 | minification filter (TEXFILTER bits 0–2; 5 and 7 = linear with mipmaps) |
| 31 | TEXMODE bit 0, swizzled pixels |

Bits 0–1 are not read. +0x2C goes to the texture level (0xC8). All 1,242 entries have bit 31 set (counted in the
files), also the three direct-colour ones: `SNB.amt` entry 2, `KYM/w25_pants.amt` entry 2 and `KRM.amt` entry 5.
Read as swizzled, these three decode to smooth images (`SNB.amt` entry 2 is an atlas of Shinobu's dress, skin and
donuts). Read as linear, they break into stripes or tiled bands (test 90). The mean per-channel difference between
neighbouring pixels (out of 255) is 2.72 swizzled versus 13.43 linear for `SNB.amt`, 7.16 versus 28.67 for
`w25_pants.amt` and 0.74 versus 1.06 for `KRM.amt` (test 90). Since test 90, the engine (`formats::textures`, unit
test `direct_colour_texture_swizzled_by_flags`) and `amo_export.py` (`textures`) read the swizzle flag from bit 31.
Before that, both read +0x1C and decoded the three direct-colour textures as linear.

## Checked

- Hitagi, Mayoi and Nadeko export as complete, correctly textured T-pose characters (3,587 triangles for
  Hitagi), and Mayoi matches her in-game look (pink backpack, white blouse, red ribbon, star badge).
- The classroom (stage CLS, layout 1, placed with [stage-format.md](stage-format.md)) renders with the same
  walls, coffered ceiling, tiled floor with baked sunlight, and notice boards as in the game, with vertex
  colour × texture.
- The walk over all 339 models finds only the four vertex types and two primitive types above.

## Swappable parts: faces and hands

A slot list entry is `{u32 AMG index, u32 record id, u32 record offset (from the file start), 0}`. Slot 0 is the
node's own record in AMG 0. The other slots point at one-record AMGs that hold only a mesh, with no skin data. The
skin data only moves the body mesh (Hanekawa: all 4,049 skinned vertices are in `XTUB_BODY`), so faces and hands
are rigid. A variant is drawn in place of the node's own mesh. It stands at the position in its own record (+0x10,
`FUN_000e760c`), not at the node's (read, 2026-12-20). The two differ only for the eyes: the variants' records are
at 0, while the `_EYE` nodes are at y 0.10 to 0.72 (35 of the 36 character files; HTM's is at 0 too; counted in the
files). The engine places the variants so since test 99. Checked against the game's captures for KYM and TUB (tests
97 and 98), and for HTG, MYO, NAD and KAN (test 100).

Hanekawa has 17 slots per node; slots past a part's last variant repeat it.

The game keeps one slot number per node in the model instance (`*(mc + 8)`: model, node count, then 8 bytes
per node with the slot as s16; −1 hides the node). The character finds its swappable nodes by name suffix
(FUN_000292fc with the table at 0x1761C8): `_EYE`, `_FACE`, `_THIN`, `_LHAND`, `_RHAND` → char+0x38…0x48.
In RAM: Hanekawa 24, 25, 26, 31, 36; Araragi 24, 23, 25, 35, 30.

**Attach slots.** The table holds 31 suffixes. The swappable parts are its first five; the bone cameras and
`PARTICLE_ATTACH` can name any slot ([scene-opcodes.md](scene-opcodes.md)). In order from slot 0:

| Slots | Suffixes |
|---|---|
| 0–5 | `_EYE`, `_FACE`, `_THIN`, `_LHAND`, `_RHAND`, `_WAIST` |
| 6–11 | `_LLEGROT`, `_LLEG2`, `_LFOOT1`, `_RLEGROT`, `_RLEG2`, `_RFOOT1` |
| 12–15 | `_STMC`, `_CHEST`, `_NECK`, `_HEAD` |
| 16–19 | `_LCHN`, `_LARMROT`, `_LARM2`, `_LHANDROT` |
| 20–23 | `_RCHIN`, `_RARMROT`, `_RARM2`, `_RHANDROT` |
| 24–30 | `_BODY`, `_HAIRF01` to `_HAIRF05`, `_HAIR` |

The slot is the first node whose name ends with the suffix (`FUN_0000eb3c`). A missing node, or node 0, gives the
identity matrix (`FUN_00028638`). The scenes use slots 0, 1, 5, 14 and 15 (read and counted in the files,
2026-12-20).

| Switch | Nodes | `FACE_SET` part | face-key part |
|---|---|---|---|
| upper face and eyes (same pattern) | `_FACE` + `_EYE` | 1 | 2 |
| mouth (lower face) | `_THIN` | 2 | 3 |
| left hand | `_LHAND` | 3 | 0 |
| right hand | `_RHAND` | 4 | 1 |

FUN_00028198 (`_FACE`, then `_EYE` through FUN_00028110), FUN_0002822c (`_THIN`), FUN_000282b4 and
FUN_0002833c (hands) set the slot if it is below the model's slot count. Four things drive them: `FACE_SET`,
the motions' face keys ([motion-format.md](motion-format.md#face-keys-and-other-motion-events)), the automatic
blink and lip-sync (below).

### Automatic blink: unused

The character has an eye animation object (char+0x204). Its file is registry category 2 at the character
database row (`*(0x23D330) + char · 0x38 + 0x20`): 0x10-byte records `{u32 animation id, u32 wait min, u32 wait
max, u32 pattern}`, an animation being the run of records with the same id. Each frame (FUN_0002950c) a counter
rises; when it reaches the wait, the record's pattern goes to the upper face (FUN_00028198), the next record
(wrapping to the first of the animation) is taken, and its wait is drawn at random between min and max. It only
runs when switched on (object +0x20), and only `AUTO_BLINK` (scene opcode 0x38: a0 on, a1 animation id,
FUN_00053338) switches it on. No scene uses 0x38. In the scenes, blinks are written out with `FACE_SET`
(KAN scene 101: eye patterns 0→1→2→1→0 over frames 5–12).

### Lip-sync

When a scene's `VOICE_START` (0x0F) plays the voice with lip-sync, a voice task (FUN_0005f950, updated by
FUN_0005f86c) sets side 0's `_THIN` every frame from the voice's lip-sync line:

- **Line:** `rom/clipper/<chr>/*.bip`, u32 count, then one 12-byte entry per frame `{u16 frame, u16, s16 level,
  s8 vowel 0–5, u8, u32}` (FUN_00061b30); level −96 = silence. 3,816 files. The character's lines are a
  registry category, one per character: 0x0C KYM, 0x0D HTG, 0x0E MYO, 0x0F KAN, 0x10 NAD, 0x11 TUB, 0x12 BLK,
  0x13 KRN, 0x14 TUK, 0x15 MEM. The id the game uses is the index in that list (`B_<CHR>_nnn` first, then
  `S_<CHR>_…`).
- **Which line:** the talk line decides, not the scene ([talk-lines.md](talk-lines.md)): player+0x54 voice,
  +0x58 line id, +0x5C mouth row.
  The game looks the id up in its table of loaded lines (static 0x177A28: per role `{…, records, count}`,
  0x14-byte records `{id, −1, entry count, entries, …}`). In the tutorial, scene 52 plays `B_TUB_004` with row 0.
- **Mouth table:** `rom/database/model_clipper_<chr>.bin` (char+0x208). From +4: one word, three level
  thresholds (+8, +0xC, +0x10; Hanekawa −17, −10, −8), then rows of four patterns from +0x14, six rows (one
  per vowel) per mouth row. The pattern is column 0 for a level at or below the first threshold, and one column
  further per threshold the level is above (FUN_00063d40).
- **Timing:** the task's counter is 1 in the frame the voice starts and rises by 1 a frame, indexing the line.
  When the task ends with the voice, the mouth gets level 0, vowel 0 (FUN_0005f7e8), the closed mouth in the
  first row.
- It needs player+0x97c (set by `VOICE_START`), and ignores the face-key flags.

**Checked:** in the tutorial (TUB scene 52) `FACE_SET(1, 13)` at frame 170 gives the closed smiling eyes in
the game and in the engine. Lip-sync, live (2026-12-03): the voice task in RAM had `B_TUB_004`, row 0, counter
6 at frame 35 and 42 at frame 71 (`VOICE_START` at frame 30). Hanekawa's `_THIN` slot read at every frame from
28 to 140 equals the engine at 92 of the 93 frames where she is drawn (frame 70 showed the previous entry's
value, probably read before that frame's lip update). Both include the mouth closing at frame 122, when the line ends.

### Side 1's voice: `VOICE_START_TABLE`

`VOICE_START_TABLE` (0x44, `FUN_0005109c`; read from the code, 2026-12-10) plays side 1's voice from tables, not
from the talk line. The database at static 0x23D480 holds seven tables (an object of 0x18 bytes each, the data
pointer at +8), each a u32 count and rows of 12 s32, one column per battle character:

| Database + | File | Use |
|---|---|---|
| 0x08 | ID08075 | `FACE_SET_TABLE`'s upper face, 8 rows |
| 0x20 | ID08078 | `FACE_SET_TABLE`'s mouth, 6 rows |
| 0x38 | ID08076 | `MOTION_PLAY_TABLE` ([motion-format.md](motion-format.md#which-motion-a-scene-plays)) |
| 0x50 | ID08077 | `SPRITE_SHOW_CHAR` ([sprite-format.md](sprite-format.md#which-file-a-scene-shows)) |
| 0x68 | ID08073 | `CAMERA_ANIM_CHAR`: 6 rows, a `CAMERA_ANIM` id per character in rows 0–3; rows 4 and 5 are all −1 |
| 0x80 | ID08079 | `VOICE_START_TABLE`'s voice (index in the voice list) |
| 0x98 | ID08074 | its lip-sync line (all −1 except row 0, KYM = 0) |

The voice is ID08079 row a0, column of side 1's character: the listener's reply to the speaker,
`CH_<listener>_<speaker>.adx` (rows 0–11; rows 12 and 13 are `S_<chr>_O_…`). With a4 = −1 no lip-sync runs, and
all 12 uses in the scene files have a4 = −1 (counted in the files). If one ran, it would drive side 0's `_THIN`
with side 1's line, and the handler reads the line id from ID08079 where the preload pass (`FUN_00054bdc`) reads
ID08074. The engine plays this voice since test 100. If the scene's `END` waits for voices (a0 ≥ 0; with this command
only CMN 103 and 108), the scene lasts until both voices have ended
([scene-opcodes.md](scene-opcodes.md#how-scenes-run)).

### Face patterns by character: `FACE_SET_TABLE`

`FACE_SET_TABLE` (0x3D; `FUN_00053988`, `FUN_00064c2c`, `FUN_00064c50`; read from the code, 2026-12-20) sets a face
pattern that depends on the character:

- a0 is the side (absolute).
- a1 is the part: 1 = the upper face, from ID08075; 2 = the mouth, from ID08078.
- a2 is the row. The column is the character's battle index.
- a3 is the flag that `FACE_SET`'s a2 sets (char+0xD4).

The scenes that use it are HTG 67, MYO 54, NAD 59, TUB 103, KAN 66, MEM 101, TUK 101 and CMN 103, 105 and 108
(counted in the files). The engine runs it since test 99. The faces of TUB 103, NAD 59, HTG 67 and MYO 54 match the
game's (test 100).

### The pupils: `LOOK_AT`

`LOOK_AT` (0x30; `FUN_00054054`, `FUN_00028a64`) moves the pupils. It sets the texture offset of the eye material
(char+0x1E0 in u, +0x1E4 in v), which the draw code hands to effect callback 6 ([above](#material-list-and-materials)).

- a0 is the mode: 0 = straight ahead, 1 = to a bone of side 1's character (the listener), 2 = in a direction, 3 = to the
  camera. The scene files use only 0 and 2.
- a1 is the direction in mode 2, laid out like a number pad: 4 and 6 are −x and +x in the eye node's space, 2 and 8 are
  down and up, 1, 3, 7 and 9 are the corners, and 5 is none. In mode 1 it is the bone's
  [attach slot](#swappable-parts-faces-and-hands).
- a2 is the weight, 0 to 1, in modes 2 and 3. Mode 1 always has weight 1.
- a3 ≠ 0 picks the other side's character.

In mode 2 the pupils look at a point 10 units from the eye, or 5 units along each axis for a corner. The offset is then
clamped to ±0.07 in u and ±0.06 in v. The point is always far enough to reach the clamp, so on each axis the offset is
either 0 or full: u = −0.07 × weight towards +x, v = +0.06 × weight upwards. The offset stays until the next `LOOK_AT`
or the next scene's start, which sets it to 0 (`FUN_0005c33c`). The engine does nothing for modes 1 and 3.

*Checked in-game* (test 100): with `LOOK_AT(2, 6, 0.7)` in KYM scene 52, the game's memory held (−0.049, 0), and the
pupils stand as in the engine's picture. TUB scenes 52, 54 and 58 match too.

## Not yet known

- Particles: [particles.md](particles.md); motions: [motion-format.md](motion-format.md); cameras:
  [camera-format.md](camera-format.md).
