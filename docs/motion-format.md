# Motions (`#AMM`) and skinning

A motion is a skeletal animation for one model: per-node rotation, translation and scale keys. Characters have
about 100 each (`rom/chara/<chr>/MOTION/*.amm`, 3,925 files in all, including stage part animations). Model and
motion nodes are matched by name, not by order ([below](#which-motion-node-drives-a-model-node)).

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
0x1C  u32  name table   (file offset) nodes × 32-byte names, e.g. MYO_WAIST; some are empty
0x20  u32  frames         motion length
0x24  u32  node table     (file offset) nodes × {u32 track count, u32 track list offset}
```

Nodes without tracks (count 0) keep their bind pose. Words 0x0C (2) and 0x10 (1) are the same in all 3,925 files
(counted in the files); the sampler and the skinning do not read them (read from the code, 2026-12-10).

The track word at 0x06 is 0 in every track whose key times are 0, 1, 2, … (one key per frame) and 1 in the
others; 6,334 tracks with one key per frame also have 1 (counted in the files, motions and cameras). The samplers
(`FUN_000e6260`, `FUN_000d5e2c`) read the key count as the u16 at 0x04 only (read from the code).

## Which motion node drives a model node

`FUN_000e4f28` attaches a motion to a model: for each model node (names from AMG 0's name table,
[model-format.md](model-format.md#amg-geometry)) it takes the **first** motion node whose name matches by
`FUN_000e56fc`, else none (the node keeps its bind pose). The result is a u16 per model node at
model + slot · 0x200 + 0x4B0, which `FUN_000e6260` reads (read from the code, 2026-12-10).

`FUN_000e56fc` compares two names from their ends. They match when the characters agree back to a '_' that both
reach at the same place, or when one name runs out where the other has its '_'. So only the part after the last
'_' counts: `HTG_HAIRB01` matches `TUB_HAIRB01`, and `XKYM_C00_EYE` matches any `…_EYE`. Two empty names match.

The order often differs (counted in the files, 2026-12-10): in 1,150 of the 3,094 pairs of a character model and a
motion of its folder, an animated node sits at another index. HTG has its hair bones elsewhere in 64 of 93
motions; SNB 48, KAN 23, KYM 6, MYO 5; most costumes differ too. Some motions have a different node count (KYM:
34 against the model's 36). The engine matches the nodes by name in the same way (`formats::names_match`).

## Tracks (16 bytes)

```
0x00  u16  kind        0 rotation, 1 translation, 2 scale
0x02  u16  time width  0 = u8 key times, 1 = u16 (only in motions longer than 256 frames)
0x04  u16  keys
0x06  u16  0 or 1, not read (above)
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
group:  f32 weight, u32 entries, s32 (−0x1080 in all checked models; not read), entries × u32 entry offset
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
   record whose first u16 is an index into the character's motion list (FUN_00028a2c). +0x28/+0x2C hold the
   motion's event lists ([below](#face-keys-and-other-motion-events)). The game reads nothing else of the record
   (FUN_00028a2c and FUN_0002abec are its only readers): words 1–5 are 0, 6–8 are −1 and 9 is 0 in all 1,738
   records (counted in the files, 2026-12-10).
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

## Face keys and other motion events

A `.bsk` record's +0x28 is a count of event lists and +0x2C points to them: `{s16 type, s16 count, u32 entries}`,
with 0x14-byte entries `{u16 frame, u16, s32 part or kind, s32 value, …}` (FUN_0002abec). The u16 at +2 is
0x200 + the entry's index and +0xC, +0x10 are 0 in every entry; none of them is read.

- **Type 6, face keys:** at motion frame `frame`, set face part `part` (0 left hand, 1 right hand, 2 upper face +
  eyes, 3 mouth) to pattern `value`, the same switch as `FACE_SET` ([model-format.md](model-format.md#swappable-parts-faces-and-hands)).
  A part only follows the keys while its flag is on (char+0xCC + part · 4, on by default; `FACE_SET` a2 sets
  it). Hanekawa's motions have 383 face keys, Araragi's 328.
- **Type 7** (read from the code, 2026-12-10), only in the per-frame update (FUN_000285b0's catch-up of skipped
  frames runs type 6 only):
  - kind < 1000 plays tone `value` of a sound bank: kind 1 the common bank 1 (`es_s_btl`), kind 2 bank 2 + the
    character's side (its own `es_s_<chr>`), kind 0 and other kinds bank 0 (`es_s_sys`). The tone plays only if
    the bank is loaded (`FUN_00006c24`).
  - kind ≥ 1000 sets node (kind − 1000) to slot `value` (≥ 0xFF hides it), if the node and slot exist. For TUB
    (battle index 4) in model 0x1E (`TUP.amo`), node 0x2F is changed to 0x35.

  In the 36 `.bsk` files there are 24 kind-2 sounds and 10 node switches, nothing else (counted in the files). The
  engine does not do type 7 yet.

Every frame the character update runs the keys of the motion's **current** frame, then advances the motion
(FUN_0002abec, then FUN_000262d8). A one-shot motion held on its last frame repeats that frame's keys every
frame. A motion started at a start frame > 0 runs the keys of the frames it skips at once (FUN_000285b0).

## Cross-fades

`MOTION_PLAY`'s blend argument b fades from what was on screen into the new motion (FUN_000267f4,
FUN_000e5134):

- The blend counter (motion controller +0x250: current, +0x254: end = b − 1) starts at 0 when the command runs
  and gains 1 per motion update, counting from the command, not from the start frame. With b ≤ 1 there is no fade.
- Each update with counter k < b − 1 takes, for every node, the pose stored from the last update (quaternion,
  translation, scale) and moves it towards the new motion's current frame by weight k / (b − 1). That is a
  plain lerp of the quaternion with the sign fixed (dot < 0 → negate), and the result is stored **without
  normalizing**. The bone matrices and the skin's nlerp(bind, pose, weight) normalize it.
- The old motion is not evaluated any more: the fade starts from the stored pose. Because each step lerps from
  the previous result, the curve is not linear in the two motions.

**Checked live** (2026-12-03): blend set to 30 on Hanekawa's `MOTION_PLAY_EX` at scene frame 70 of TUB scene 52
(written into the command in RAM before the scene reached it). The counter was 2 of 29 at frame 71 and 29 from
frame 99 on. All 4,049 skinned vertices matched the engine at frames 71, 72, 75, 80, 85, 90 and 99 to 6e-6. A cut
is up to 4.5 units off at those frames. Normalizing the quaternion after each step leaves up to 0.2 units of
error, and normalizing only for drawing leaves 0.006 in the partly weighted skin groups.

## The pose a scene starts with

A character that a new scene gives no motion keeps the pose of the last frame of the scene before. When a scene ends to
make place for the next, the game takes both characters' motions off (`FUN_0004ef5c` → `FUN_000266ec`): the motion
handle (motion controller +0xC0) becomes 0 and its index −1. While a pose is held, no face keys run. A later motion with
a blend fades from the held pose.

*Checked in-game* (test 100): in 47 logged scene changes, one or both characters got no new motion on the first frame,
55 characters in all. The handle was cleared each time. MYO's line 77 shows it on the screen. In its scene, MYO 56, the
listener has no motion of its own, and the close-up of the listener's eye matches the game only with the held pose. On
frames 117–207 the engine is then about 4.9 levels of 255 off, against 21 to 112 with the old motion going on.

The engine does the same since test 100 (`Play::hold` in `scene.rs`). A scene that is played alone (`--scene`, `--line`)
has no scene before it. There, such a character plays motion 0, its standing motion.

## Checked

- **Bind pose:** skinning with the bind rotations reproduces every stored body vertex of Mayoi (error 5e-7).
- **In the running game** (PPSSPP, tutorial, 2026-12-02): with the CPU paused, Hanekawa's model was read from RAM
  (`!AMO` at 0x093E2940: the game changes `#` to `!` and turns offsets into pointers). All 4,049 skinned vertices
  matched `TUB_KIH_04_SML_000_2.amm` at frame 36, the frame her motion controller showed, to 4.5e-6. The same
  motion at frames 35 and 37 is 0.015 off; every other TUB motion is at least 0.14 off.
- Mayoi posed by her win, idle, damage and intro motions renders with no torn or stretched mesh.

## Not yet known

- What the AMM header words 0x0C/0x10, the track word 0x06 and the group's −0x1080 word meant to the tools that
  wrote them; the game does not read them.
