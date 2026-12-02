# File formats

All values are little-endian. "Decoded" means the layout is confirmed across every file
of that type; "known" means the meaning is understood too.

## File types

| Ext | Magic | What it is | Status |
|---|---|---|---|
| `.adx` | `80 00` | CRI ADX audio (voices, music) | standard: vgmstream, ffmpeg |
| `.pmf` | `PSMF` | PSP movie (H.264 + ATRAC3plus) | standard: ffmpeg |
| `.phd` | `PPHD` | sound bank header | not decoded |
| `.amo` | `#AMO` | 3D model (contains bone names such as `BLK_HEAD`) | partly: see coreynguyen/mxs_bakemonogatari_psp |
| `.amt` | `#AMT` | texture(s) | partly: read by BakeTranslation |
| `.ama` | `#AMA` | sprite layout | partly: read by BakeTranslation |
| `.amm` | `#AMM` | motion (skeletal animation) | not decoded |
| `.bsk` | `#BSK` | skeleton | not decoded |
| `.amc` | `#AMC` | camera animation | not decoded |
| `.ame` | `#AME` | particle effect | not decoded |
| `.amb` | `#AMB` | container ("bundle") | **decoded**, see below |
| `.bin` | (none) | tables, name lists, lip-sync (`.bip`) | per file |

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

- model bundles: entries are `#AMO`;
- `rom/database/SCENE_<chr>.amb`: 150 scenes each (12 files: one per character plus `CMN`);
- `rom/stage/<stage>.amb`: 40 entries, a different layout, not decoded yet.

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
- A scene's command list is stored at `player + 0x80 + side × 0x1C` (pointer) and
  `+ 0x84` (count).
- `FUN_00054b3c` → `FUN_00054bdc` is a **preload pass**: before a scene plays, it walks the
  commands and queues the resources they need.

### Opcodes

Decoding in progress. Opcodes the preload pass treats as needing resources:

| Opcode | Preload behaviour (what it loads) |
|---|---|
| `0x04`, `0x1D` | a motion for a participant (`args[0]` = motion index; `0x1D` takes `args[1]` for side 1 when ≥ 0) |
| `0x0F`, `0x44` | a voice/line pair (`0x44` takes indices from `args[0..1]`) |
| `0x11`, `0x2C`, `0x2D` | resource `args[0]` via loader `FUN_00059568` |
| `0x14`, `0x15` | resource `args[0]` via loader `FUN_000592c8` (side 0 only) |
| `0x35` | same as `0x14`, but only with probability `args[1]` % |
| `0x36`, `0x37`, `0x3E`–`0x41` | indexed resources through lookup tables at `0x23d480` / `0x23d528` |
| `0x39` | a random motion from a category (`args[0]` = side, `args[1]` = category or −1) |
| `0x3C` | a motion picked through table `0x23d480` |
