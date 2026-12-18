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
- **Scene length (END):** at scene start, `FUN_0004df48` finds the first `END` (0x01) command; its `start`
  is the last frame (player+0x14). The frame counter stops there, so commands at that frame (including the
  empty `END` handler) run once. The scene then holds its last frame while looping motions keep looping.
  If the scene has a voice (0x0F / 0x44), `END.a0` is the number of frames to wait after the voice ends
  (−1 = ignore the voice); without a voice it is forced to −1. Game code polls `FUN_0005604c` ("finished")
  and moves on; the player does not loop or wait for input. *Checked in-game.*
- **Frame rate:** one scene frame per game frame, 30 per second (a 90-frame scene lasted 3 s in-game). With a
  pausing breakpoint on the sequence manager's per-update call (`FUN_000119a4`, at 0x119A8), the scene object's
  frame counter (+0x10) went up by exactly 1 per update through KYM scene 61 (frames 0–104) and the CPU's scenes
  (test 94). Each update draws the frame it leaves in +0x10 (test 94's VRAM captures against
  `--line KYM:151 --out`). KYM scene 61's cuts to white (frame 50) and to TUB (frame 72) landed on the same
  frames as in `--line KYM:151 --out` (test 94). Frames 0–49 are a still shot, so only the cuts could be timed.
  TUB scene 52 (line 49, played in the tutorial with the tutorial flag set) went from frame 0 to 200 in 200
  updates, then held (test 95). Each capture was compared with the frames of `--line TUB:49 --role 1 --out`, below
  the HUD bar and right of the hand (x 60–480, y 60–230). Over frames 0–119 the closest engine frame was the same
  frame or the one before. The mean difference there was 5.3–8.1 levels per channel (5.8 on average). It comes from
  parts of the game's matchup banner, the outlines of TUB and the room's furniture, and a brighter stage in the game
  (seen in a difference map of frames 30 and 90; [lighting.md](lighting.md#not-yet-known)). From frame 120 the
  line's movie plays, a close-up of TUB's lips (`MOVIE_START`, below; `movie/TUB/w02_tub_mouth.pmf`, test 7). The
  mean difference was 1.9 levels per channel over the movie (frames 120–169) and 2.4 over frames 170–199. Over
  frames 120–199 the closest engine frame lay between 4 frames before and 2 after, but these frames cannot time the
  scene. Neighbouring engine frames are often identical while the movie holds a picture, and over frames 175–199
  they differ from each other by under 0.9 levels per channel, less than the difference left against the game.
- **Playing scenes natively:** the PC engine's scene interpreter (`engine/src/scene.rs`, [engine.md](engine.md))
  runs the motion, placement, visibility, camera, preset, random-motion and `SPRITE_SHOW` commands, and matches the game frame
  for frame in Hanekawa's scene 52. It also collects the sounds `VOICE_START` and `SE_PLAY` start, for
  `audio.wav` ([audio-format.md](audio-format.md#in-the-engine)).
- **Durations:** a "dur" argument is a frame count. A value ≤ 0 applies the change at once. A value > 0
  starts a task (linked into `player+0xA8`) that interpolates linearly over that many frames. Its counter counts
  before the lerp, so its progress is 1 / dur on its start frame (`FUN_0005ca0c`; read from the code).
- **Tasks end with their scene:** at the next scene's start every task on `player+0xA8` ends (`FUN_0004ef5c` →
  `FUN_000587b4`): moves, turns, camera moves, the lip-sync, the random-motion task and the sprites; motions keep
  playing (read from the code). The lip-sync task (`FUN_0005f86c`) runs at task priority 4, before the characters'
  update at 5, so the lip value is written before the motion's face keys of that frame (read). The engine follows
  these since test 81.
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
| 01 | 1802 | `END` | a0 frames to wait after the voice ends (−1 = don't wait) | Empty handler; its `start` is the scene length (see *Scene length* above). Last command of all 1,800 scenes. | H ✓ |
| 00 0C 12 13 18 19 1C 23 26 2F | 0 | `NOP` | – | empty handlers | H |

### Characters

| Op | Uses | Name | Args | Notes | Conf |
|---|---:|---|---|---|---|
| 04 | 105 | `MOTION_PLAY` | a0 motion index, a1 mode, a2 blend frames | mode 0 = play once and hold the last frame, any other value = loop; blend = cross-fade from the previous motion over that many frames (≤ 1 = cut) | H (via 1D ✓) |
| 1D | 340 | `MOTION_PLAY_EX` | a0 motion, a1 alt motion for role 1 (≥0), a2 blend, a3 mode, a4 start frame | mode/blend as 04. In-game: blend 30 ran a 30-frame cross-fade; mode 0 played frames 0→50 and held 50 | H ✓ |
| 3C | 113 | `MOTION_PLAY_TABLE` | a0 side (absolute: 0 or 1, not relative to the scene's side), a1 row of the motion table (ID08076), a2 alt row for role 1, a3 blend, a4 mode, a5 start, a6 random start | mode/blend as 04; a6 = 1: start at a random frame. Motion indices → files: [motion-format.md](motion-format.md#which-motion-a-scene-plays) | H ✓ |
| 39 | 32 | `RANDOM_MOTION` | a0 side (absolute), a1 category (<0 = default), a2 keep the other side visible | *side0*; picks a row of the side's `random_motion_<chr>.bin`: face, up to 5 motions and 5 `CHR_RND.amc` shots, then a stage preset; error "not found random motion category". See [below](#random_motion-0x39). In-game: the category and row matched 14 of 14 calls | H ✓ |
| 02 | 0 | `CHAR_SET_POS` | a0–a2 xyz, a3 dur, a4 relative, a5 other side | | H |
| 1E | 326 | `CHAR_SET_POS_EX` | a0 target selector, a1–a3 offset, a4 frame, a5 mirror, a6 dur | | H ✓ |
| 17 | 0 | `CHAR_SET_ROT` | a0–a2 degrees XYZ, a3 other side | absolute | H |
| 1F | 334 | `CHAR_SET_ROT_EX` | a0 selector, a1–a3 degrees, a4 mirror | absolute; a2 = Y (facing); the matrix is Rz · Ry · Rx, X turning first (`FUN_000e4c48`; read) | H ✓ |
| 03 | 0 | `CHAR_ROTATE` | a0–a2 degrees, a3 dur, a4 other side | relative | H |
| 20 | 3 | `CHAR_ROTATE_EX` | a0 selector, a1–a3 degrees, a4 mirror, a5 dur | relative, in the character's own space (read); a1 = pitch. In-game (MYO 108): a1 −90 over 60 frames tips the actor over backwards out of the shot; a1 = 0 leaves her standing | H ✓ |
| 1A | 341 | `CHAR_VISIBLE` | a0 side (absolute: 0, 1, ≥2 = both), a1 visible | every scene's start shows both characters again (`FUN_0004edf0`, read) | H ✓ |
| 31 | 5 | `CHAR_TINT` | a0 other side, a1–a3 RGB 0–255, a4 dur | In-game (KYM 60, RGB 0,0,0, dur −1): the actor turned into a black silhouette at once | M ✓ |
| 32 | 225 | `SET_FORMATION` | a0 1 = normal, 2 = swapped | *side0*; actors to preset slots (x = ±5). Scenes usually re-place the actors right after, so the in-game test only showed a small shift | M |
| 30 | 151 | `LOOK_AT` | a0 mode (0 off, 1 other's bone, 2 direction, 3 camera), a1 bone or numpad direction, a2 weight, a3 other side | moves the pupils: char+0x1E0/0x1E4 (±0.07 in u, ±0.06 in v, `FUN_00028a64`) become the eye material's UV offset through effect callback 6 (`FUN_00027f6c`; read from the code, 2026-12-10, [model-format.md](model-format.md)). The engine does not do this yet | M |
| 16 | 560 | `FACE_SET` | a0 part (1 upper face + eyes, 2 mouth, 3 left hand, 4 right hand), a1 pattern, a2 let the motion's face keys change it again | swaps the part's mesh for variant (slot) a1 ([model-format.md](model-format.md#swappable-parts-faces-and-hands)); e.g. KAN scene 101 sets eye pattern 0→1→2→1→0 over frames 5–12, a blink. a2 goes to the part's key flag; parts 1 and 2 both write the upper face's (char+0xD4). In-game: Hanekawa's eye pattern 13 = closed smile, 0 = open; in KYM scene 58, `FACE_SET(4, 2)` at frame 73 shows the pointing right hand at frame 96 (test 90) | H ✓ (part 3: H; part 4 seen) |
| 3D | 19 | `FACE_SET_TABLE` | a0 side, a1 part, a2 table index, a3 flag | | H |
| 38 | 0 | `AUTO_BLINK` | a0 enable, a1 animation id | switches the character's automatic blink on or off (FUN_00053338); the only thing that does ([model-format.md](model-format.md#automatic-blink-unused)) | H |

### Camera

Orbit camera: eye, target, distance, pitch, yaw, roll, FOV (default 45).

| Op | Uses | Name | Args | Notes | Conf |
|---|---:|---|---|---|---|
| 05 | 0 | `CAMERA_SET` | a0–a2 target, a3–a5 eye, a6 roll, a7 FOV, a8 dur | | H |
| 06 / 07 | 0 | `CAMERA_EYE` / `CAMERA_TARGET` | a0–a2 xyz, a3 dur, a4 relative | | H |
| 21 | 218 | `CAMERA_EYE_REL` | a0–a2 offset, a3 frame, a4 mirror, a5 dur | relative to a character; a2 = distance | H ✓ |
| 24 | 214 | `CAMERA_TARGET_REL` | as 21 | a1 = height | H ✓ |
| 22 | 27 | `CAMERA_EYE_BONE` | a0–a2 offset, a3 other side, a4 attach point, a5 mirror, a6 blend frames, a7 follow frames | tracks a bone; in KYM scene 62, opcodes 22 and 25 at frame 114 show KYM's eye in close-up at frame 135 (test 90) | H |
| 25 | 28 | `CAMERA_TARGET_BONE` | as 22 | | H |
| 08 | 0 | `CAMERA_FOV` | a0 FOV, a1 dur, a2 relative | | H |
| 27 | 197 | `CAMERA_FOV2` | a0 FOV, a1 relative, a2 dur | arg order differs from 08. In-game (test 1): a0 is the FOV in degrees, stored at camera+0x80 (camera = `*(0x175270)` + 0x10) | H ✓ |
| 09 0A 0B | 0 | `CAMERA_PITCH/YAW/ROLL` | a0 degrees, a1 dur, a2 relative | | H |
| 29 2A 2B | 3 | `CAMERA_PITCH/YAW/ROLL_EX` | a0 degrees, a1 relative, a2 dur, a3 negate for role 1 | In-game (2A, NAD 50): +15° over 60 frames keeps Nadeko's face in the shot; +90° swung the camera round to the wall or behind the actors | H ✓ (2A) |
| 28 | 189 | `CAMERA_ANIM` | a0 camera animation id ([table](camera-format.md#which-shot-plays)), a1 alt for role 1, a2 mode, a3 dur, a4 start frame (camera +0x110) | plays a camera path, which stops on its last frame. a2 is stored at camera +0x104, which nothing reads; a3 > 0 only keeps the command's task until the next camera command or the scene's end, a3 ≤ 0 ends it with the shot, so neither changes what is seen (`FUN_0005252c`, `FUN_0000b2c8`, `FUN_0005e0d8`; read from the code, 2026-12-10). In-game: id 57 instead of 58 gave the other path's shot | H ✓ |
| 42 | 7 | `CAMERA_ANIM_CHAR` | a0 side, a1 row, a2 row for role 1, a3 mode, a4 dur, a5 start | *side0*; the camera animation id is ID08073[row][that side's battle index] (rows 0–3; database 0x23D480 + 0x68), then as 0x28 (`FUN_00053a74`; read from the code, 2026-12-10). The engine does not do this yet | H |

### Sound

| Op | Uses | Name | Args | Notes | Conf |
|---|---:|---|---|---|---|
| 0F | 278 | `VOICE_START` | a1 = −1 disables lip-sync | *side0*; the voice was queued paused by the preload pass, this un-pauses it and starts lip-sync on the mouth slot. Voice, line and mouth row come from the talk line that started the scene (player+0x54/0x58/0x5C, [talk-lines.md](talk-lines.md)), lip-sync: [model-format.md](model-format.md#lip-sync), the voice files: [audio-format.md](audio-format.md). In-game (TUB 52 @30): `B_TUB_004`, mouth matches the engine | H ✓ |
| 44 | 12 | `VOICE_START_TABLE` | a0 voice index, a1 lip index (per-character table), a2 mouth variant, a4 = −1 no lip-sync | *side0*; side 1's voice channel: ID08079[a0][side 1's battle index] (14 rows × 12 columns), the listener's reply `CH_<listener>_<speaker>.adx` (rows 12–13 `S_<chr>_O_…`). All 12 uses have a4 = −1, so no lip-sync runs; if it did, it would move side 0's mouth (`FUN_0005109c`; read from the code, 2026-12-10). The engine does not play this voice yet | H |
| 10 / 45 | 0 | `VOICE_STOP` | a0 fade | side 0 / side 1 | M |
| 34 | 0 | `LIPSYNC_ENABLE` | a0 | | H |
| 0D | 206 | `SE_PLAY` | a0 sound id, a1 use character's bank | `FUN_00050fc4`: a0 is a tone of the bank. a1 = 0 plays from bank 1 (`es_s_btl`), else from bank 2 + the command side's battle side (`FUN_0004e670`), that character's `es_s_<chr>` ([audio-format.md](audio-format.md#how-the-game-plays-sound)). Every id in the files is below its bank's tone count | H |
| 0E | 0 | `SE_STOP` | as 0D | | H |
| 3A | 16 | `MOVIE_START` | – (args ignored) | *side0*, only when the line has a movie (player+0x60 ≥ 0); `FUN_00053600`: hides both actors (`FUN_000289cc(chr, 0)`) and the stage (`FUN_0002c4b0(stage, 0)`), then un-pauses and shows the movie (`FUN_0004eb3c`; CRI Sofdec, PSMF video). The movie is not named in the scene: it comes from the talk line (player+0x60, [talk-lines.md](talk-lines.md); registry category 28 = 180 `.pmf` files in `rom.cpk`) and is opened paused before the scene starts (`FUN_0004eac0` → `FUN_0000ffb8(DAT_00175328, 0, file)`, binder 0 = `AMFS0000` = `rom.cpk`; sets +0x970). The movie player draws at priority 11 ([sprite-format.md](sprite-format.md#draw-priorities)), only while the movie plays (`FUN_0000ff10`). It plays until `MOVIE_STOP`, its end, or the scene's deactivation (+0x970 set). In-game: TUB scene 52 plays `movie/TUB/w02_tub_mouth.pmf` (a lips close-up) at frame 120. The stage stays hidden until the next scene's start, a preset change (a layout apply, `FUN_0002c888`) or `STAGE_PARTS_VISIBLE` (read). The engine plays it full screen at priority 11 and hides the actors and the stage, and shows the stage again at those points (since test 81) | H ✓ |
| 43 | 0 | `MOVIE_STOP` | – | *side0*, only when the line has a movie; `FUN_00053ba4` → `FUN_0004eb04`: stops the movie and clears +0x970. In the engine too | H |

### Effects, sprites, stage

| Op | Uses | Name | Args | Notes | Conf |
|---|---:|---|---|---|---|
| 11 | 0 | `PARTICLE_PLAY` | a0 resource (a row of ID08178), a1–a3 world position, a4 dur | does nothing unless a4 > 0 (`FUN_00051578`). Effects: [particles.md](particles.md) | H |
| 2C | 14 | `PARTICLE_PLAY_REL` | a0 resource, a1–a5 as 1E (`FUN_0004f7e8`), a6 dur, a7 mash flag | a6 > 0 cuts the effect off after that many frames; ≤ 0 lets it end with its last emitter and particle, or at the scene's end. With a7 set the effect's scale is [1, 1.5, 2, 2.5][min(side 0's mash count / 6, 3)] each frame (`FUN_00052614`, `FUN_0005ee3c`; read from the code, 2026-12-10). In-game (MYO 101, resource 4 `EFF_CHO_MYO_01`): a pink fight cloud with stars at the actor. The engine does not play particles yet | H ✓ |
| 2D | 13 | `PARTICLE_ATTACH` | a0 resource, a1–a3 offset in the bone's space, a4 other side, a5 attach slot (one of 31 node-name suffixes at 0x1761C8: 5 `_WAIST`, 15 `_HEAD`), a6 mirror (role 1 only), a7 follow bone, a8 dur, a9 mash flag | placed at the bone's matrix (`FUN_00028638`) times the offset; a7 ≠ 0 places it again every frame (no scene sets it); a8 and a9 as 0x2C's a6 and a7 (`FUN_0005270c` → `FUN_0005ec44`; read from the code, 2026-12-10). Draw priority 6, after the characters | H |
| 14 / 15 | 0 | `SPRITE_PLAY` / `_B` | a0 resource, a1 anim, a2 start, a3 dur, a4 layer | *side0*; class A / class B, see below | M |
| 35 | 0 | `SPRITE_PLAY_RANDOM` | a0 resource, a1 chance %, a2/a3 delay range, a4/a5 duration range | | H |
| 36 / 3E / 40 | 99 / 0 / 28 | `SPRITE_SHOW` | *side0*; 36: a0 background animation + 1 (resource 8, `CMN/bg`; 0 = none), a1 resource (a row of ID08246), a2 anim, a3 frame held (class A only), a4 dur (−1 = no end; class B also 0), a5 layer. 3E: a0 side, rest shifted by one, a1 a row of the character table ID08077. 40: a1 a row of the stage table ID08080 | In-game (40, CMN 117): anims 0–3 at frames 0/15/30/45, dur 15, show full-screen still pictures of the stage (the school building, then desks) | M ✓ (40) |
| 37 / 3F / 41 | 241 / 5 / 0 | `SPRITE_SHOW_B` | *side0*; as 36, plus a6 meter flag | | M |
| 2E | 277 | `SCENE_PRESET` | a0 preset (−1 random), a1 alt for role 1 | *side0*; picks a stage preset: camera shot or reset, layout, clear colour, fog (see [stage-format.md](stage-format.md)). Preset number modulo the stage's preset count; −1 = random: (a random number % 40) % the count, the battle's first random pick preset 0 (read). The number is the next of four drawn per scene request (`FUN_00055b10` → `FUN_0005c0e0`, cycled by `FUN_0004e61c`, each draw skipping a value whose % 80 matches one of the last 40) from the shift register `FUN_000e9aec`, seeded from the clock at start-up, so the picks differ from run to run (read from the code, 2026-12-10). In-game: preset 49 instead of 51 switched the background (the presets differ only in layout) | H ✓ |
| 1B | 39 | `STAGE_PARTS_VISIBLE` | a0 visible | `FUN_00051524`: shows (a0 ≠ 0) or hides the layout's parts (`FUN_0002c4b0`; read) | M |
| 3B | 1 | `STAGE_ROT_Y` | a0 degrees per frame, a1 frames (≤ 0: a0 is the angle, set at once) | *side0*; turns the stage about the vertical axis: stage+0x5A08 is added to each world part's Y rotation, while the parts' positions, the camera-attached parts and the characters are not turned by this code (`FUN_0002cb64`); a1 > 0 runs a task, and the angle goes back to 0 when it ends (`FUN_0005367c`, `FUN_000612b4`; read from the code, 2026-12-10). The engine does not do this yet. In-game (MYO 58, overhead shot): 0.25 (31° over 125 frames) vs 1.57 gave clearly different turns | H ✓ |
| 33 | 0 | `SET_CLEAR_COLOR` | a0–a3 RGBA | | M |

**Sprite classes.** Each pair is a class A (even: 14, 36, 3E, 40) and a class B (odd: 15, 37, 3F, 41)
command. 36/3E/40 share one handler (`FUN_00052e94`) and 37/3F/41 another (`FUN_000530d4`); within a class
they only differ in where the resource comes from. Both classes draw the same kind of sprite on the same layers
(layer arg −2→2, −1→3, 0→10, 1→11, 2→12, 3→14, others 10; `FUN_00060d70`). Layers −2 and −1 draw under the stage
(priority 4) and the characters (5), layers 0–3 over them. With a0 ≥ 1 the handler also shows a background:
resource 8 (`CMN/bg`), animation a0 − 1, frame 0. a4 is the duration (`FUN_0005ca78`). The difference: **class A shows the sprite frozen on frame a3;
class B plays it from frame 0** (the background stays frozen in both), or with a6 = 1 shows a meter driven by a counter at player+0x7E8 (side 0's mash count:
the presses after the first in a wide window, `FUN_000561e0`, reset to 0 at each scene's start, `FUN_0004f328`; read). The meter (`FUN_00060bec`) shows still frames (frame 0): for resource 134 (KRN's
`cho_krn04_white`) anim min(count / 3, 6) alone, nothing under 3; for any other (KYM's resource 49, `cho_kym05_sawaru`) anims 0 to min(count / 6, 4) − 1
(read from the code, 2026-12-09; the engine draws it so, `scene::Sprite::meter`). Only KRN's scene 102 and KYM's scene 113 set a6 (test 82). Class B shows frame 1 on its start frame and ends a frame after its duration
([sprite-format.md](sprite-format.md#the-command)). In KYM scene 71 (the "變態" combo cut-in), 0x36 holds the sprite for 45 frames and 0x37 then plays
it. In-game, changing that 0x36 into 0x37 made the sprite appear and move, where 0x36 showed a blank first
frame. (Static analysis: high confidence; in-game: consistent, but not a clean A/B.)

**Sprite resources.** a1 is a row of ID08246 (151 rows: the `.ama` and `.amt` of `rom/sprite/scene/<CHR>/`); 3E
takes it from ID08077 (row × battle character; row 0 = `CMN/player_<chr>`), 40 from ID08080 (row × stage; row 0
= `CMN/stage_<stage>`). The tables, the file format and the draw priorities: [sprite-format.md](sprite-format.md).
The engine draws these sprites ([engine.md](engine.md#scene-commands)).

## RANDOM_MOTION (0x39)

Decoded from the EBOOT (module addresses, base 0x08804000); checked live in the tutorial match
([testing.md](testing.md), test 27).

**Files** `rom/database/random_motion_<chr>.bin`, 11 files: u32 count, then 0x48-byte rows of 18 s32.

| Offset | Meaning |
|---|---|
| +0x00 | category |
| +0x04–0x14 | up to 5 `CAMERA_ANIM` ids (ID08072), −1 = none. All are 151–164: `CHR_RND.amc` shots |
| +0x18–0x28 | up to 5 motion indices (the same motion numbers as `MOTION_PLAY`) |
| +0x2C | upper-face pattern, −1 = keep |
| +0x30 | mouth pattern, −1 = keep |
| +0x34–0x3C | target offset in the face node's space (0 in every file) |
| +0x40 | ≠ 0: no target lock (only some KRN rows are 1) |
| +0x44 | stage preset (71 in every file) |

Rows are sorted by category. The categories are 0–6 (KAN also 13 and 14). `FUN_000656b4` loads the file for each
battle side (character database row +0x14, database category 7) to `*(0x177B38) + 0x90 + side × 0x3C` (rows
+0x24, count +0x28).

**The command** (`FUN_000533a4`, side 0's list only): a0 side (absolute), a1 category (< 0 = the default), a2
≠ 0 keeps the other side visible, else it is hidden. The own side is shown.

**Default category** (`FUN_0005c564`): side 0 reads table ID08180 (7 rows) at row player+0x64, side 1 table
ID08188 (49 rows) at row player+0x68. Both tables are a u32 count and rows of 12 s32; the column is the
character's battle index (char+0x1C). Row 0 is all −1: the game prints "not found random motion category" and
nothing plays.

- ID08180 rows 1–6 are categories 0, 1, 2, 4, 5, 6 for every character.
- ID08188: in the lines seen, row = 1 + speaker × 4 + (side 0's row − 1).
- The rows come from the talk line: line +0x6A → player +0x64, +0x6C → +0x68 (`FUN_00031a94` → `FUN_00055b10`
  → scene descriptor words 0xD/0xE → `FUN_0004df48`; [talk-lines.md](talk-lines.md)).
- With character model 0x1D (char+0x20; `KAB.amo`, a Kanbaru costume, registry category 2 index 29, read from the
  code, 2026-12-10) the category is swapped: 3 → 0xD, else 0xE.

**Row pick:** index = player+0x38 (side 0) or +0x3C (side 1) modulo the number of rows of that category. The
preload pass stores it at player+0x980 / +0x984 (float). +0x38 / +0x3C come from an LFSR that keeps a history (read
from the code); the engine takes them from `--seed`.

**The task** (0x70 bytes; `FUN_0005fb64`, `FUN_0005fd3c`, each frame `FUN_0005fc68`):

- sets the upper face and the mouth;
- plays the motions in order, the next when the current one has ended (`FUN_000269a0`), with blend 0. The last
  one (the one before a −1) loops;
- plays the camera shots in order, the next when the camera's done flag (camera +0x118) is set. Each shot is a
  `CHR_RND.amc` shot, anchored with the character's matrix copied at its start (`FUN_0000b1ac`). With row +0x40
  = 0 the target lock (camera +0x980) is set.

The handler then applies the row's stage preset (`FUN_0004fc64`, without the modulo of `SCENE_PRESET`). Preset 71
keeps the camera (−1) and sets a layout (CLS: layout 9). HAV has 11 presets, so there the game reads preset 71 from
past the end of its file (read); the engine takes it modulo the count.

**Target lock:** the target starts at the face point (node slot 0 of char+0x38, `FUN_00028638`) plus the row's
offset (mirrored for side 1). Each frame it moves 1/16 of the way to that point (`FUN_0005ff10`; `DAT_00177810` =
16.0). `FUN_0000b678` sets the target and rebuilds the view with the last eye, roll and FOV
([camera-format.md](camera-format.md#playing-a-shot)).

**Checked** (test 95, every update logged, KYM line 151 in the tutorial). At frame 71 of KYM scene 61,
`RANDOM_MOTION(1)` took TUB's row 6 of category 0. Player +0x984 held 6.0, and the row has shot 156, motions 12 and
13, upper face and mouth 0, +0x40 = 0 and preset 71. Shot 156 lasts 2 frames (camera +0x114 = 2). On frame 72 it
had ended (+0x118 set, the anchor back to identity, the lock cleared). The eye and the FOV then held, while the task
went on easing the target towards TUB's face. Each frame the task (`FUN_0005fc68`) eases the target
(`FUN_0005ff10`) while the row's +0x40 is 0 (`FUN_000603c8`), whether the target lock (camera +0x980) is set or
not (read from the code). The shot's FOV, 25°, replaced the 35° that `CAMERA_FOV2` had set earlier on the same
frame.

The engine was then run with a seed that picks the same row: `--line KYM:151 --seed 393216`. Its eye matched the
game's to 0.01: (−8.91, 11.97, 4.74), which is the logged eye (camera +0x90: −6.48, 11.97, 13.18) placed by the
shot's anchor (+0x890) at frame 71. Its FOV matched, and its target was within 0.03 of the game's over frames
71–100. Its frames differed from the captures by a mean of 1.3–2.2 levels per channel, the best-matching engine
frame being 1–3 frames before the captured one (a capture holds the frame drawn before its breakpoint stop). With
the default seed the engine takes row 0 (shot 155), a shot of TUB from the front (seen in the engine's frame 80
rendered with each seed, test 95). So after frame 71 the view comes from the random row, not from the scene's
camera commands. The camera differences seen in tests 90 and 94 fit this, but the rows the game took in those
tests were not logged.

## Checked in the running game

✓ in the tables = changed live in PPSSPP, and the result matched. The method and log are in
[testing.md](testing.md). All opcodes in the first two groups ran with exactly the arguments in the scene
files.

All 35 opcodes that the scene files use have run in-game.

- **Effect confirmed (A/B or live state), 17:** 01, 16, 1A, 1D (mode, blend; 04 and 3C call the same motion
  function), 1E, 1F, 20, 21, 24, 27, 28, 2A, 2E, 39 (category, row, shots; live state), 3A, 3B, 3C (index).
- **Effect seen with the file's arguments, 5:** 2C (particle cloud), 31 (black silhouette), 40 (stage
  pictures), 22 and 25 (bone cameras: in KYM scene 62, both run at frame 114 and show KYM's eye in close-up at frame
  135, test 90).
- **Ran with the file's arguments, effect not A/B-tested, 13:** 04, 0D, 0F, 1B, 2D, 30, 32, 3D, 3F, 42,
  44, and the sprite classes 36/37 (consistent, see above).
- **Never run:** the opcodes with 0 uses.

## Not yet verified

- The effects of the "ran, not A/B-tested" opcodes above (particles, look-at, face tables), and an A/B test of the
  bone cameras 22 and 25, which have only been seen with the files' arguments.
- Part 3 of `FACE_SET` in-game is not yet verified (the code sets the left hand). Part 4 (the right hand) was seen
  live: in KYM scene 58, `FACE_SET(4, 2)` at frame 73 shows the pointing hand at frame 96, matching the engine
  (test 90).

`tools/scripts/scene_dump.py` prints scenes with these names.
