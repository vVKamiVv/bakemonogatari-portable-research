# Scene opcodes

Scenes are lists of 0x30-byte commands (layout in [formats.md](formats.md#scene-command-lists-scene_chramb-entries)):
`s32 start` (frame, −1 = immediately), `u32 opcode`, `f32 args[10]` (written here as `a0`–`a9`).

## How scenes run

- **Executor:** `FUN_0004f674(player, side, frame)` runs once per frame for each side (0 and 1). It walks that
  side's commands, which are sorted by `start`, and for each command whose `start == frame` calls
  `handlers[opcode](player, side, cmd, n)`. The handler table is at address `0x176F60` and has 70 entries
  (0x00–0x45). Null entries are skipped. Commands with `start == −1` run in the setup pass.
- **Preload pass:** before playback, `FUN_00054bdc` walks the commands and queues the motions, voices,
  sprites and particles they need.
- **Durations:** a "dur" argument is a frame count. A value ≤ 0 applies the change at once. A value > 0
  starts a task (linked into `player+0xA8`) that interpolates linearly over that many frames.
- **Camera cancel:** every camera command first cancels running camera animations (0x28, 0x42).
- **side0 ops:** commands marked *side0* only act from side 0's list.
- **Role and mirroring:** each side has a *role* (0 or 1). Many commands take an alternate argument for
  role 1, or a "mirror" flag that flips X or the Y rotation, so one scene works for either character
  position.
- **Frames:** "frame" selectors in positioning commands mean 0 = world, 1 = own character's space,
  2 = other character's space.

## Opcode table

How the meanings were found: a subagent read the decompiled handlers in Ghidra, then each used opcode was
checked against the argument values that appear across all 1,800 scenes. For example, in 0x30 mode 2,
`a1` is always 1–9 (numpad directions), and 0x22/0x25's blend/follow frame counts sit in `a6`/`a7`.
Confidence: **H** = mechanism clear in code and consistent with data; **M** = mechanism clear, purpose
partly inferred; **L** = guess. "Uses" = number of commands in the game's scenes.

### Flow

| Op | Uses | Name | Args | Notes | Conf |
|---|---:|---|---|---|---|
| 01 | 1802 | `END` | – | Empty handler. It is the last command of all 1,800 scenes, and at/after every other command's start in 1,797. Read as the scene-end frame elsewhere (reader not found yet). | M |
| 00 0C 12 13 18 19 1C 23 26 2F | 0 | `NOP` | – | empty handlers | H |

### Characters

| Op | Uses | Name | Args | Notes | Conf |
|---|---:|---|---|---|---|
| 04 | 105 | `MOTION_PLAY` | a0 motion index, a1 play mode, a2 blend frames | index into the character's motion table | H (mode/blend: M) |
| 1D | 340 | `MOTION_PLAY_EX` | a0 motion, a1 alt motion for role 1 (≥0), a2 blend, a3 mode, a4 start frame | | H |
| 3C | 113 | `MOTION_PLAY_TABLE` | a0 side, a1 index (per-character table), a2 alt, a3 blend, a4 mode, a5 start, a6 random start | | H |
| 39 | 32 | `RANDOM_MOTION` | a0 side, a1 category (<0 = default), a2 keep other actor visible | *side0*; up to 5 motions + face + camera preset; error "not found random motion category" | H |
| 02 | 0 | `CHAR_SET_POS` | a0–a2 xyz, a3 dur, a4 relative, a5 other side | | H |
| 1E | 326 | `CHAR_SET_POS_EX` | a0 target selector, a1–a3 offset, a4 frame, a5 mirror, a6 dur | | H |
| 17 | 0 | `CHAR_SET_ROT` | a0–a2 degrees XYZ, a3 other side | absolute | H |
| 1F | 334 | `CHAR_SET_ROT_EX` | a0 selector, a1–a3 degrees, a4 mirror | absolute | H |
| 03 | 0 | `CHAR_ROTATE` | a0–a2 degrees, a3 dur, a4 other side | relative | H |
| 20 | 3 | `CHAR_ROTATE_EX` | a0 selector, a1–a3 degrees, a4 mirror, a5 dur | relative | H |
| 1A | 341 | `CHAR_VISIBLE` | a0 side (0, 1, ≥2 = both), a1 visible | | H |
| 31 | 5 | `CHAR_TINT` | a0 other side, a1–a3 RGB 0–255, a4 dur | | M |
| 32 | 225 | `SET_FORMATION` | a0 1 = normal, 2 = swapped | *side0*; actors to preset slots (x = ±5) | M |
| 30 | 151 | `LOOK_AT` | a0 mode (0 off, 1 other's bone, 2 direction, 3 camera), a1 bone or numpad direction, a2 weight, a3 other side | | M |
| 16 | 560 | `FACE_SET` | a0 part (1 eyes, 2 mouth, 3, 4), a1 pattern, a2 let motion drive face | texture-pattern swap; e.g. KAN scene 101 sets eye pattern 0→1→2→1→0 over frames 5–12, a blink | H (parts 3/4: M) |
| 3D | 19 | `FACE_SET_TABLE` | a0 side, a1 part, a2 table index, a3 flag | | H |
| 38 | 0 | `AUTO_BLINK` | a0 enable, a1 pattern set | | H |

### Camera

Orbit camera: eye, target, distance, pitch, yaw, roll, FOV (default 45).

| Op | Uses | Name | Args | Notes | Conf |
|---|---:|---|---|---|---|
| 05 | 0 | `CAMERA_SET` | a0–a2 target, a3–a5 eye, a6 roll, a7 FOV, a8 dur | | H |
| 06 / 07 | 0 | `CAMERA_EYE` / `CAMERA_TARGET` | a0–a2 xyz, a3 dur, a4 relative | | H |
| 21 | 218 | `CAMERA_EYE_REL` | a0–a2 offset, a3 frame, a4 mirror, a5 dur | relative to a character | H |
| 24 | 214 | `CAMERA_TARGET_REL` | as 21 | | H |
| 22 | 27 | `CAMERA_EYE_BONE` | a0–a2 offset, a3 other side, a4 attach point, a5 mirror, a6 blend frames, a7 follow frames | tracks a bone | H |
| 25 | 28 | `CAMERA_TARGET_BONE` | as 22 | | H |
| 08 | 0 | `CAMERA_FOV` | a0 FOV, a1 dur, a2 relative | | H |
| 27 | 197 | `CAMERA_FOV2` | a0 FOV, a1 relative, a2 dur | arg order differs from 08. **Verified in-game** (test 1): a0 is the FOV in degrees, stored at camera+0x80 (camera = `*(0x175270)` + 0x10) | H |
| 09 0A 0B | 0 | `CAMERA_PITCH/YAW/ROLL` | a0 degrees, a1 dur, a2 relative | | H |
| 29 2A 2B | 3 | `CAMERA_PITCH/YAW/ROLL_EX` | a0 degrees, a1 relative, a2 dur, a3 negate for role 1 | | H |
| 28 | 189 | `CAMERA_ANIM` | a0 camera animation id, a1 alt for role 1, a2 mode, a3 dur (≤0 = until cancelled), a4 start frame | plays a camera path | M |
| 42 | 7 | `CAMERA_ANIM_CHAR` | a0 side, a1 per-character index, a2 alt, a3 mode, a4 dur, a5 start | *side0* | M |

### Sound

| Op | Uses | Name | Args | Notes | Conf |
|---|---:|---|---|---|---|
| 0F | 278 | `VOICE_START` | a1 = −1 disables lip-sync | *side0*; the voice was queued paused by the preload pass, this un-pauses it and starts lip-sync on the mouth slot | H |
| 44 | 12 | `VOICE_START_TABLE` | a0 voice index, a1 lip index (per-character table), a2 mouth variant, a4 = −1 no lip-sync | *side0*; side 1's voice channel | H |
| 10 / 45 | 0 | `VOICE_STOP` | a0 fade | side 0 / side 1 | M |
| 34 | 0 | `LIPSYNC_ENABLE` | a0 | | H |
| 0D | 206 | `SE_PLAY` | a0 sound id, a1 use character's bank | | H |
| 0E | 0 | `SE_STOP` | as 0D | | H |
| 3A | 16 | `STREAM_START` | – | *side0*; hides actors and stage, starts an audio stream (`AMFS` file) | M |
| 43 | 0 | `STREAM_STOP` | – | | M |

### Effects, sprites, stage

| Op | Uses | Name | Args | Notes | Conf |
|---|---:|---|---|---|---|
| 11 | 0 | `PARTICLE_PLAY` | a0 resource, a1–a3 position, a4 dur | | H |
| 2C | 14 | `PARTICLE_PLAY_REL` | a0 resource, a1–a5 as 1E, a6 dur, a7 variant flag | | H (flag: L) |
| 2D | 13 | `PARTICLE_ATTACH` | a0 resource, a1–a3 offset, a4 other side, a5 attach point, a6 mirror, a7 follow bone, a8 dur, a9 variant flag | | H |
| 14 / 15 | 0 | `SPRITE_PLAY` / `_B` | a0 resource, a1 anim, a2 start, a3 dur, a4 layer | *side0*; two sprite classes, difference unknown | M |
| 35 | 0 | `SPRITE_PLAY_RANDOM` | a0 resource, a1 chance %, a2/a3 delay range, a4/a5 duration range | | H |
| 36 / 3E / 40 | 99 / 0 / 28 | `SPRITE_SHOW` | 36: a0 sub-anim+1, a1 resource, a2 anim, a3 start, a4 dur, a5 layer. 3E: a0 side, rest shifted by one, character table. 40: stage table | | M |
| 37 / 3F / 41 | 241 / 5 / 0 | `SPRITE_SHOW_B` | as 36, plus a6 flag | | M |
| 2E | 277 | `SCENE_PRESET` | a0 preset (−1 random), a1 alt for role 1 | *side0*; per-stage camera path or reset, stage variant, clear colour, fog/light | M |
| 1B | 39 | `STAGE_PARTS_VISIBLE` | a0 visible | | M |
| 3B | 1 | `STAGE_ROT_Y` | a0 angle, a1 dur | *side0* | M |
| 33 | 0 | `SET_CLEAR_COLOR` | a0–a3 RGBA | | M |

## Not yet verified

- Only `CAMERA_FOV2` (0x27) has been checked in the running game so far; see [testing.md](testing.md) for the test loop and log.
- Exact meaning of the motion "mode" and "blend" args: the decompiler lost the float registers.
- The difference between the two sprite classes (0x14/0x15, 0x36/0x37).
- What `STREAM_START` plays (BGM or another audio stream).
- Where the scene length is read (0x01 `END`).

`tools/scripts/scene_dump.py` prints scenes with these names.
