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
0x1C  u32  size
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
| 0x18 | ambient colour ABGR (0x55, alpha → 0x58) |
| 0x1C | diffuse colour (0x56) |
| 0x20 | specular colour (0x57) |
| 0x24 | specular power, f32 (0x5B) |
| 0x28 | flags, below |
| 0x2C | texture id in the `.amt` (−1 = none) |
| 0x30 | texture wrap mode (0xC7) |
| 0x34 | alpha blend function (GE `0xDF`): only `0x32` (alpha blending) and `0xA2` (additive, FIX B = white) occur ([lighting.md](lighting.md#stage-sunlight-additive-parts)) |

Flags: bit 0 lighting (0x50), bit 1 back-face culling (0x1D), bit 2 use the material colours above, bit 3
texturing (0x1E), bit 4 fog (bit 8: the second fog setting), bit 5 alpha blending (0x21), bit 6 alpha test
(0x22), bit 7 specular, bits 12–13 colour source when bit 2 is clear, bits 16–17 billboarding, bits 22–25 and
26–29 effect callbacks (the eyes use 6), bit 31 draw in the depth-sorted transparent pass. Faces and bodies are
`0x109F` / `0x109D`: no alpha test, so the alpha channel of their textures is ignored.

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
| 0x04 | flags (0x80005110 …; not needed to decode) |
| 0x08 | pixel format: 3 = 32-bit ABGR8888, 4 = 4-bit indexed, 5 = 8-bit indexed |
| 0x0C, 0x0E | log2 width, log2 height (u16) |
| 0x10, 0x12 | width, height (u16) |
| 0x14 | pixel data offset (file) |
| 0x18 | pixel data size (all mip levels: 256² + 128² + … ) |
| 0x1C | 1 = swizzled (16-byte × 8-row blocks, the PSP's fast layout) |
| 0x20 | palette format (3 = ABGR8888) |
| 0x24 | palette offset (file) |
| 0x28 | palette size |

All 1,239 indexed textures are swizzled; the 3 direct-colour ones are not. 4-bit pixels are low nibble first.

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
are rigid. A variant is drawn with the node's matrix from the node tree, in place of the node's own mesh.
Hanekawa has 17 slots per node; slots past a part's last variant repeat it.

The game keeps one slot number per node in the model instance (`*(mc + 8)`: model, node count, then 8 bytes
per node with the slot as s16; −1 hides the node). The character finds its swappable nodes by name suffix
(FUN_000292fc with the table at 0x1761C8): `_EYE`, `_FACE`, `_THIN`, `_LHAND`, `_RHAND` → char+0x38…0x48.
In RAM: Hanekawa 24, 25, 26, 31, 36; Araragi 24, 23, 25, 35, 30.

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
- **Which line:** the talk script decides, not the scene: player+0x54 voice, +0x58 line id, +0x5C mouth row.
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

## Not yet known

- Material bits 12–13 and 16–17 and the effect callbacks in detail; the flags of texture entries.
- How the talk script picks a scene's voice and lip-sync line (player+0x54…0x5C); `VOICE_START_TABLE`'s
  table (static 0x23D480) for side 1's voice.
- Effects. Motions: [motion-format.md](motion-format.md); cameras: [camera-format.md](camera-format.md).
