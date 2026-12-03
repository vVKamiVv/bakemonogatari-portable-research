# Motions (`#AMM`) and skinning

A motion is a skeletal animation for one model: per-node rotation, translation and scale keys. Characters have
about 100 each (`rom/chara/<chr>/MOTION/*.amm`, 3,925 files in all, including stage part animations). Motion node
i drives model node i (the [`#AMO`](model-format.md) node order; Mayoi has 44 of each).

`tools/scripts/amo_export.py MODEL OUT_DIR --amt TEXTURES --motion AMM --frame F` exports a model posed at a frame.

Decoded from the data and the EBOOT: `FUN_000e6260` samples a track, `FUN_000e5fd4` evaluates the last key,
`FUN_000e77f4` builds the bone matrices and skins the body.

## `#AMM` header

```
0x00  "#AMM"
0x04  u32  0x20
0x0C  u32  2
0x10  u32  1
0x14  u32  0x20
0x18  u32  nodes
0x1C  u32  file size
0x20  u32  frames         motion length
0x24  u32  node table     (file offset) nodes × {u32 track count, u32 track list offset}
```

Nodes without tracks (count 0) keep their bind pose.

## Tracks (16 bytes)

```
0x00  u16  kind        0 rotation, 1 translation, 2 scale
0x02  u16  time width  0 = u8 key times, 1 = u16 (only in motions longer than 256 frames)
0x04  u16  keys        (the high half is 0 or 1; the sampler reads only the low half)
0x08  u32  times       file offset of keys × frame numbers
0x0C  u32  values      file offset of the key values
```

- **Rotation** values are 3 × s16 Euler angles, 32768 = 180°, x, y, z. They become a quaternion with
  R = Rz · Ry · Rx. Using half angles (cx = cos(x/2), sx = sin(x/2) and so on):
  `x = sx·cy·cz − cx·sy·sz`, `y = cx·sy·cz + sx·cy·sz`, `z = cx·cy·sz − sx·sy·cz`, `w = cx·cy·cz + sx·sy·sz`.
  They replace the bind rotation: a skirt bone's bind quaternion (0.113, 0, 0, 0.994) is 13°, and its track holds
  x = 2366 = 13°.
- **Translation** and **scale** values are 3 × f32.

**Sampling** at frame f: take the last key k with time ≤ f, and t = (f − time k) / (time k+1 − time k). Rotations
use normalized lerp between the two keys' quaternions (negating one if their dot product is negative).
Translation and scale interpolate linearly. Past the last key the last value holds.

**Translations are offsets from the bind position.** Character motions have them only on the root
(`<chr>_WAIST`, whose bind position is 0), for example (−13.4, 10.5, 0): the whole body moves.

## Skinning (in the `#AMO`)

The body mesh is skinned on the CPU. The game overwrites the body's vertices in place each frame, so the model in
RAM always holds the current pose. Each bone's data block ([model-format.md](model-format.md)) has skin data at
+0x0C:

```
skin:   u32 groups, groups × u32 group offset (rel AMG)
group:  f32 weight, u32 entries, s32 (−0x1080 in all checked models; unused here), entries × u32 entry offset
entry:  f32 position x, y, z, 1     in the bone's space
        f32 normal x, y, z
        u32 copies (1–10)
        copies × u32 vertex offset (rel AMG; points at the vertex's normal, followed by its position)
```

Each vertex belongs to exactly one group of one bone. There is no blending of several bones; the weight instead
says how much of the bone's **own** motion the vertex follows. For a group of weight w:

```
local = T(bind position + w · motion translation) · R(nlerp(bind rotation, motion rotation, w)) · S(scale)
M     = parent's world matrix (full weight) · local
vertex position = M · entry position,  vertex normal = M · entry normal
```

w = 1 is the bone itself; w = 0.3 bends a skirt or shoulder vertex 30 % of the way. A vertex shared by several
strips is stored several times in the GPU data, so an entry lists every copy. Some bones have 0 groups.

Every node's world matrix is parent's world × T(bind position + motion translation) × R(motion rotation) ×
S(scale); rigid parts (face, eyes, hands) are drawn with their node's matrix.

## Which motion a scene plays

Scene commands name motions by a small index (`MOTION_PLAY_EX` a0 = 48, for example). Three tables turn it into a
file:

1. **`rom/database/motion_no_<chr>.bin`**: u32 count, then `{u32 motion number, u32 flag}` per index. The
   numbers are grouped: 0–16, 100–102, 200–208, 300–308, 400–408, 500–507, 1000–1005, 1100–1131 for Hanekawa. The
   game keeps one of these per role at `*(0x1771F8) + role · 0x24 + 0x84`, the table of the character with that
   role.
2. **`rom/chara/<CHR>/<CHR>.bsk`** (`#BSK`, registry category 8, battle index; not a skeleton): 0x10 count
   (2048), 0x14 table of pointers indexed by motion number, null for unused numbers. Each points to a 0x30-byte
   record whose first u16 is an index into the character's motion list (FUN_00028a2c). The rest of the record
   is not decoded: about half the records have a count (1 or 2) and an offset at +0x28/+0x2C.
3. **The motion list:** registry category 0x29 + battle index (KYM 0, HTG 1, MYO 2, NAD 3, TUB 4, KAN 5, BLK 6,
   MEM 7, SNB 8, KRN 10, TUK 11) lists the character's `.amm` files in file-ID order. For Hanekawa it starts at
   ID 3757.

Example: Hanekawa's index 48 → motion number 501 → `.bsk` record 0x56 → list entry 86 = `TUB_SCN_002.amm`.
Motion number 0 is the standing motion (`TUB_KIH_00_NML_000`).

`MOTION_PLAY_TABLE` (0x3C) adds one step in front: its a1 is a row of file ID08076 (no name in the file list;
u32 count 45, then rows of 12 s32, one column per battle index), and the cell is the motion index for that
character (FUN_00064c74). Column 9 is always −1 (no character 9).

**Timing:** a motion advances one frame per scene frame, and also once in the frame it starts. Live, a motion
started at scene frame 70 was on its frame 2 at scene frame 71.

## Checked

- **Bind pose:** skinning with the bind rotations reproduces every stored body vertex of Mayoi (error 5e-7).
- **In the running game** (PPSSPP, tutorial, 2026-12-02): with the CPU paused, Hanekawa's model was read from RAM
  (`!AMO` at 0x093E2940: the game changes `#` to `!` and turns offsets into pointers). All 4,049 skinned vertices
  matched `TUB_KIH_04_SML_000_2.amm` at frame 36, the frame her motion controller showed, to 4.5e-6. The same
  motion at frames 35 and 37 is 0.015 off; every other TUB motion is at least 0.14 off.
- Mayoi posed by her win, idle, damage and intro motions renders with no torn or stretched mesh.

## Not yet known

- Cross-fades between motions (the motion controller's blend counter at +0x250; `MOTION_PLAY` blend argument).
- The model→motion node mapping array at model + (slot − 1) · 0x200 + 0x4B0 (identity in all checked cases).
- The high half of a track's key count, header words 0x0C/0x10, the group's −0x1080 word.
- The `.bsk` record fields after the motion list index.
