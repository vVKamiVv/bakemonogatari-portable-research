# Cameras (`#AMC`)

A camera file holds **shots**: animated eye position, target, roll and field of view. There are 158 files
(`rom/camera/*.amc`, 601 shots).

- `CAM_<STAGE>_{M,P}_{CHR,STG}.amc`: each stage's four files (see the stage's camera ranges in
  [stage-format.md](stage-format.md)).
- `<CHR>_EX.amc`: per-character shots for `CAMERA_ANIM`.
- `CHR_RND.amc`: the shots of random motions (`RANDOM_MOTION`), placed relative to the character. 14 shots:
  0–3 run 76 frames, 4–7 2, 8–10 6, 11 36, 12 35, 13 20.
- 94 files have no name. 93 of them are in no code table, and 92 of those are single shots equal at every frame
  to a shot of a named file: the separate shots the EX files were built from (counted in the files,
  2026-12-10):

  | IDs | Same as |
  |---|---|
  | 1–9 | `BLK_EX` shots 12–20 |
  | 38–48 | `CHR_RND` shots 0–10 (43 and 45 equal shots 5 and 7) |
  | 75–81, 83–85 | `HTG_EX` shots 0–9 |
  | 88–101, 103–110 | `KYM_EX` shots 0–21 |
  | 112–119 | `MYO_EX` shots 0–7 |
  | 122–124 | `NAD_EX` shots 8–10 |
  | 127, 128, 130–137 | `SNB_EX` shots 17, 19, 0–7 |
  | 142–157 | `TUB_EX` shots 0–15 |
  | 125, 126, 140 | a shot found in several EX files |

  ID00138 (20 two-frame shots) is also unused. ID00139 (66 shots of 300 frames) is the camera of the Shinobu
  viewer (`SEQ_SHINO_VIEWER`): `FUN_00062644` loads it by raw ID 0x8B (read from the code). The stages without
  camera files of their own use other stages' files through their `stage_cam` list: NSM and NSN use NSP's, SRN
  uses SRE's, HAV uses HAI's. `CAM_ATR_*` are named but no stage list points at them (read from the files).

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
- **Anchor:** a base matrix (+0x890). `FUN_0000be58` applies it to the eye and target only when it builds the
  view (`FUN_0000b744`). It is identity for scene and stage shots. For random-motion shots it is the character's
  world matrix, copied when the shot starts (`FUN_0000b1ac`): in the tutorial, Hanekawa's was turned 45° and
  moved to x = −5.
- **Target lock** (+0x980): when set, the file's target is ignored. Random-motion shots set it when the row's
  +0x40 is 0; the random-motion task then eases the target towards the character's face, and `FUN_0000b678` sets
  it and rebuilds the view with the last eye, roll and FOV
  ([scene-opcodes.md](scene-opcodes.md#random_motion-0x39)).
- **End of a shot:** when the frame reaches the shot's length, `FUN_0000be58` calls `FUN_0000b1ac(cam, 0, …)`,
  which clears the shot (+0x11C = 0, lock 0, identity anchor); the view holds.
- **A new scene** stops the shot too: `FUN_0004ef5c`, which ends a scene, calls `FUN_0000b1ac(cam, 0, …)` and
  `FUN_0000b734(0, cam)`. The view stays where it is and the roll goes to 0, both before the next scene's frame 0.
  Logged live (test 99, run h6): KYM's press 1 ended with a roll of −13.503°, and line 4 after it started with the
  same eye, target and FOV and no roll (3 of 3 times). A shot that was still running stopped the same way, on its frame
  60 of 76.
- The view is a look-at from eye to target, with the roll and FOV converted to degrees. A height offset (+0x884)
  is added to both y values. `FUN_0000b744` stores the roll and FOV in degrees at +0x7C / +0x80.
- Output in the camera object: eye +0x90, target +0xA0 (the raw sample, without the anchor), roll +0xC0,
  FOV +0xC4.
- **Timing:** a shot started at scene frame t shows its frame f − t at scene frame f (the frame counter at +0x110
  is advanced after sampling). Live, in Hanekawa's scene 52, the camera at scene frames 15 and 35 equalled the
  decoder at shot frames 15 and 35 to 4 decimals. A shot that starts in the setup pass (start −1) counts as started at
  scene frame 0 ([scene-opcodes.md](scene-opcodes.md#how-scenes-run)).
- **The orbit camera** (`CAMERA_EYE_REL`, `CAMERA_TARGET_REL`, `CAMERA_FOV2`) cancels the shot. It keeps its FOV
  in degrees at +0x80; the shot's eye and target stay in +0x90/+0xA0 and are not updated by these commands.
  `FUN_0000b744` writes the shot's roll and FOV to +0x7C / +0x80 on every shot frame, and `CAMERA_EYE_REL` reuses
  both (`FUN_00051d3c` → `FUN_0000b5c8`, `FUN_0000b5d0`). So after a shot, the orbit camera keeps the shot's last
  roll and FOV (read from the code, 2026-12-10). The engine keeps them too (`scene::Player::orbit`, 2026-12-10). The
  roll is kept within one scene only, because the next scene sets it to 0 (above). In the files, no scene has such a
  command after a shot with a roll (counted in test 90).

## The view

Read from the code (2026-12-10):

- **Orbit form** at camera +0x70 (`FUN_0000b744` fills it from eye and target, `FUN_0000bc08` turns it back):

  | Offset | Meaning |
  |---|---|
  | +0x70 | distance from target to eye |
  | +0x74 | pitch in degrees, −atan2(dy, horizontal length) of eye − target |
  | +0x78 | yaw in degrees, atan2(dx, dz) of eye − target |
  | +0x7C | roll in degrees |
  | +0x80 | FOV in degrees (clamped to 5–175° when used) |
  | +0x84 | target |

- `FUN_0000bc08` rebuilds eye = target + Ry(yaw) · Rx(pitch) · (0, 0, distance). It also turns (0, 1, 0) and
  (1, 0, 0) the same way, then turns them about the world Z axis by the roll: the up and right axes used by
  camera-attached stage parts. The angles become 65,536 steps per turn and go through a sine table
  (`FUN_000e8258`).
- **Every write moves the eye a little** (read and logged, 2026-12-21). `FUN_0000b9cc` and `FUN_0000ba78` cut the
  pitch and the yaw down to whole steps (a C cast to int, toward 0; one step is 0.0055°), and the eye that later
  code reads (`FUN_0000b324`) is the one rebuilt from them. Three things follow:
  - A playing shot writes the view once a frame from its file, so its error stays below one step.
  - Setting only the target (`FUN_0000b678`) takes the rebuilt eye and cuts it again. While the random-motion task
    moves the target every frame after its shot has ended, the errors add up and the eye creeps: by (0.004, 0.027,
    0.023) in 33 frames in test 95's log. In KYM's line 152 this moves the background by about 3 pixels left and 2
    up in 88 frames, while the face stays in place (test 99).
  - `CAMERA_EYE_REL` and `CAMERA_TARGET_REL` each keep the other point from the last view. So the camera after both
    depends a little on the camera of the scene before. *Checked in-game* (test 100): the logged eye of KYM scene 61
    differed by 0.0013 between two plays, one after scene 60 and one after scene 113. The engine's camera is 0.0003 off
    when it plays scene 60 first, and equal to 4 decimals when it plays scene 113 first. It is 0.0026 off when it plays
    scene 61 alone.

    A shift seen in test 99 fits this: the background of KYM scene 61 stood (0.3, 1.0) pixels beside the engine's. The
    scene before it, 71, takes a random stage preset. Of the 21 cameras that such a preset can have on CLS, only 12 and
    35 give this shift: (0.32, 1.06), computed. They belong to presets 11, 29 and 37. Test 100 logged scene 71 taking
    preset 29 once. Which preset test 99's run took was not logged.
- **In the engine:** `CameraState::stored` in `src/formats.rs` does the same at each write. The camera was compared
  with the game's logged one on every update of three stretches. The frames are counted from the scene's frame 0, also
  past its `END`:

  | Scene | Frames | Largest difference |
  |---|---|---|
  | KYM scene 61, after its random motion (`--line KYM:151 --seed 393216`, test 95's log) | 71–104 | 0.0001 |
  | KYM scene 111, press 1: six shots, two of them with a roll (`--line KYM:0`, test 99's run h6) | 0–239 | 0.00004 |
  | CMN 133: two random motions at once, up to its `END` on frame 120 and the first 107 updates after it (`--line KYM:152 --seed 196615`, test 99's run h5) | 0–227 | 0.0008 (about one step of the angles) |
- **The GE view** (`FUN_000d5d14`): the pitch and yaw of target − eye make a quaternion (`FUN_000d5d84`); its
  conjugate gives the rotation, then Rz(−roll) is applied (`FUN_000e4d1c`), then the translation by −eye
  (`FUN_000e4d84`). The projection (`FUN_000d7330`) uses the FOV and the aspect 480 / 272.
- The engine builds a look-at view with the up vector turned by −roll about the forward axis (`Scene::view_proj`).
  Before test 90 it turned by +roll, which tilted the image the opposite way. In KYM scene 114 (`CAMERA_ANIM` 28,
  `KYM_EX` shot 12, roll −8.7° at scene frame 54), the game capture differed from the engine render by a mean
  per-channel difference of 34.7 out of 255 below the HUD bar with +roll (best match over engine frames 50–57, at
  frame 50; those +roll renders were later replaced by the −roll ones), and by 7.1 with −roll (test 90).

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

- **`CAMERA_ANIM`'s other arguments** (`FUN_0005252c` → `FUN_0004fe38` → `FUN_0005e18c`; read from the code,
  2026-12-10): a4 is the start frame (camera +0x110). The mode a2 goes to camera +0x104 (`FUN_0000b2c8`), which
  nothing in the EBOOT reads: the only accesses are two stores (0xACC8, 0xB2CC). The duration a3 > 0 marks the
  task as timed, but its update (`FUN_0005e0d8`) advances the counter only once the task is already done
  (`FUN_0005e12c`), so a timed task lasts until the next camera command or the scene's end. With a3 ≤ 0 the task
  ends with the shot's done flag (+0x118). The shot itself stops on its last frame either way; when the task is
  removed while its shot still plays, the task's destructor (`FUN_0005e02c`) clears the shot and the view holds.
  So a2 and a3 do not change what is seen.
- **Random-motion shots** (`FUN_0006024c`) set +0x104 to 1 for the row's last shot; it is not read either.
- **Two camera objects:** the camera manager `*(0x175270)` holds two cameras of 0x990 bytes, at +0x10 and +0x9A0;
  +0x1330 points at the active one (`FUN_0000c444`). Only the Shinobu viewer (`FUN_00062644`, `FUN_00062c08`)
  selects the second one and plays ID00139 there; battles use the first (read from the code).
- **Stage presets** (`SCENE_PRESET`, `FUN_0004fc64`) turn the preset's camera number c into range k and
  n = c − lo_k − 1 with the stage's camera ranges ([stage-format.md](stage-format.md)). Range k's file is entry k
  of the stage's camera list (registry category 0x18), in the order `P_STG`, `P_CHR`, `M_STG`, `M_CHR` (CLS: files
  21, 20, 19, 18). `FUN_0000c0d8` then:
  - ranges 0–1 (`P` files, one shot each): holds shot 0 at **frame n**. Each frame of that shot is a still
    camera position (CLS `P_STG`: 13 frames for cameras 1–13);
  - ranges 2–3 (`M` files): plays **shot n** from frame 0 (CLS `M_STG`: 8 shots for cameras 30–37).

  Presets use only ranges 0 and 2 (CLS: 22 and 19 presets; the rest keep or reset the camera).
- **A preset that resets the camera** has the camera number −2 (`FUN_0000addc`). The camera then stands at the origin
  and looks along −Z, with a field of view of 45° and no roll. These presets do it: 69 on NSP, CLS, HAI, NSM and NSN, 39
  on SGT, and 38 and 39 on SRM. TUB scene 59 is the only scene that names one (69). A random preset can also be SGT's or
  SRM's, because it is always below 40. *Checked in-game* (test 100, TUB scene 59 on NSM): the logged camera had these
  values on the shot's 60 frames. The engine's picture differs from the game's by 3.2 levels of 255 in the median frame
  and 4.3 at most. The engine resets the camera since test 100. Before, it kept the camera it had.

## Checked in the running game

PPSSPP, tutorial, 2026-12-02. With the CPU paused, the camera object was read and the file it played found by
comparing shot tables:

- **`CHR_RND.amc`:** shots 1 and 2, with the character anchor and target lock.
- **`TUB_EX.amc`:** shots 3 and 4.

In every sample, the game's eye, roll and FOV equal `amc_dump.sample` at the stored frame − 1 (the frame advances
after sampling) to 4 decimals. The target matched too when the lock was off. The ID table in RAM had the same
bytes as ID08072.

PPSSPP, the tutorial match as a normal battle, 2026-12-03 ([testing.md](testing.md), test 27): random-motion rows
with cameras 151–153 started `CHR_RND.amc` shots 0–2 with lock 1 and anchor translation (−5, 0, 0) (Araragi, in
the side 0 slot). The eye at +0x90 equalled the shot's unanchored sample in 3 of 3. Rows with cameras 155–157
(2-frame shots) were already cleared 0.3 s later.

## Not yet known

- Nothing in this file is open from the code (2026-12-16). Checks still to make against the game are in
  [open-checks.md](open-checks.md).

