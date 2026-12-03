# Cameras (`#AMC`)

A camera file holds **shots**: animated eye position, target, roll and field of view. There are 158 files
(`rom/camera/*.amc`, 601 shots).

- `CAM_<STAGE>_{M,P}_{CHR,STG}.amc`: each stage's four files (see the stage's camera ranges in
  [stage-format.md](stage-format.md)).
- `<CHR>_EX.amc`: per-character shots for `CAMERA_ANIM`.
- `CHR_RND.amc`: the shots of random motions, placed relative to the character.

`tools/scripts/amc_dump.py CAMERA.amc [SHOT FRAME]` lists the shots or prints one shot's camera at a frame.

Decoded from the data and the EBOOT. `FUN_000d5e2c` samples a shot. The camera object is at `*(0x175270) + 0x10`:
`FUN_0000b1ac` starts a shot, `FUN_0000be58` plays it each frame, and `FUN_0000b744` turns eye/target into the
view.

## File

```
0x00  "#AMC"
0x04  u32  0x20
0x0C  u32  2
0x10  u32  shots
0x14  u32  shot table (file offset), shots × {u16 frames, u16 tracks (always 4), u32 track list offset}
```

Tracks are 16 bytes, laid out like motion tracks ([motion-format.md](motion-format.md)):

```
0x00  u16  kind    3 eye, 4 target (3 × f32 per key), 5 roll, 6 FOV (1 × f32 per key, radians)
0x02  u16  key time width: 0 u8, 1 u16, 2 u32
0x04  u16  keys    (high half 0 or 1, not read)
0x08  u32  key times (file offset)
0x0C  u32  key values (file offset)
```

Shots run 2–400 frames. FOVs are mostly 20–45° (30° is the most common). 46 shots use roll.

## Playing a shot

- **Sampling** at frame f: the last key with time ≤ f, linear interpolation to the next key for all four tracks.
  At f ≥ frames − 1 the last key holds, and the FOV is then clamped to 5–175°.
- The camera object keeps the frame at +0x110 and the speed at +0x10C (1). It samples, then adds the speed. At
  the shot's length (+0x114) it stops on the last frame and flags the shot done (+0x118).
- **Anchor:** the sampled eye (and target) are multiplied by a base matrix (+0x890). It is identity for scene
  and stage shots. For random-motion shots it is the character's world matrix: in the tutorial,
  Hanekawa's was turned 45° and moved to x = −5.
- **Target lock** (+0x980): when set, the file's target is ignored and the previous target is kept. Random-motion
  shots set it when the motion's camera entry asks for it.
- The view is a look-at from eye to target, with the roll and FOV converted to degrees. A height offset (+0x884)
  is added to both y values.
- Output in the camera object: eye +0x90, target +0xA0, roll +0xC0, FOV +0xC4.
- **Timing:** a shot started at scene frame t shows its frame f − t at scene frame f (the frame counter at +0x110
  is advanced after sampling). Live, in Hanekawa's scene 52, the camera at scene frames 15 and 35 equalled the
  decoder at shot frames 15 and 35 to 4 decimals.
- **The orbit camera** (`CAMERA_EYE_REL`, `CAMERA_TARGET_REL`, `CAMERA_FOV2`) cancels the shot. It keeps its FOV
  in degrees at +0x80; the shot's eye and target stay in +0x90/+0xA0 and are not updated by these commands.

## Which shot plays

- **`CAMERA_ANIM` (0x28) ids** index a table of 251 `{s32 slot, s32 shot}` entries in file ID08072
  (`u32 count` + entries; loaded at `*(0x23D318)`). The slot is the battle character index: 0 KYM, 1 HTG, 2 MYO,
  3 NAD, 4 TUB, 5 KAN, 6 BLK, 7 MEM, 8 SNB, 10 KRN, 11 TUK. The shot is taken from that character's
  `<CHR>_EX.amc`. Slot 12 is `CHR_RND.amc`.

  | Slot | ids | | Slot | ids |
  |---|---|---|---|---|
  | 1 HTG | 0–15 | | 8 SNB | 101–128 |
  | 0 KYM | 16–41 | | 5 KAN | 129–150 |
  | 2 MYO | 42–53 | | 12 CHR_RND | 151–164 |
  | 4 TUB | 54–85 | | 6 BLK | 165–189 |
  | 3 NAD | 86–100 | | 10 KRN | 190–209 |
  | | | | 11 TUK | 210–224 |
  | | | | 7 MEM | 225–250 |

- **Stage presets** (`SCENE_PRESET`, `FUN_0004fc64`) turn the preset's camera number c into range k and
  n = c − lo_k − 1 with the stage's camera ranges ([stage-format.md](stage-format.md)). Range k's file is entry k
  of the stage's camera list (registry category 0x18), in the order `P_STG`, `P_CHR`, `M_STG`, `M_CHR` (CLS: files
  21, 20, 19, 18). `FUN_0000c0d8` then:
  - ranges 0–1 (`P` files, one shot each): holds shot 0 at **frame n**. Each frame of that shot is a still
    camera position (CLS `P_STG`: 13 frames for cameras 1–13);
  - ranges 2–3 (`M` files): plays **shot n** from frame 0 (CLS `M_STG`: 8 shots for cameras 30–37).

  Presets use only ranges 0 and 2 (CLS: 22 and 19 presets; the rest keep or reset the camera).

## Checked in the running game

PPSSPP, tutorial, 2026-12-02. With the CPU paused, I read the camera object and found which file it played by
comparing shot tables:

- **`CHR_RND.amc`:** shots 1 and 2, with the character anchor and target lock.
- **`TUB_EX.amc`:** shots 3 and 4.

In every sample, the game's eye, roll and FOV equal `amc_dump.sample` at the stored frame − 1 (the frame advances
after sampling) to 4 decimals. The target matched too when the lock was off. The ID table in RAM had the same
bytes as ID08072.

## Not yet known

- 94 of the 158 files have no name: the three stages missing from the name list, and others.
- The second camera object at `*(0x175270) + 0x9A0`, and how `CAMERA_ANIM`'s mode and duration end a shot.
- The exact view matrix (roll direction, the orbit form at +0x70–0x80) beyond "look-at with roll".
