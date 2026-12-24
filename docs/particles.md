# Particles (`.ame`)

Scenes start particle effects with the `PARTICLE_*` opcodes ([scene-opcodes.md](scene-opcodes.md)). An effect is
a `#AME` file in `rom/particle/`: a tree of emitters, drawables and modifiers. All effects draw with one texture
file, `rom/particle/cmn_texture.amt` (ID08550). Everything here was read from the code (2026-12-10) unless marked
otherwise. The engine plays all 12 files since test 99 ([below](#in-the-engine)).

## Which file a scene plays

A scene names an effect by a **resource number** (a0): a row of file ID08178, loaded into the table object at
0x23D450 (`FUN_0000df20(.., 0x1FF2, ..)`). It is a u32 count (12) and rows of 7 s32:
`{.ame index, .amt index, 0, 0, 0, 0, preload flag}`. Both indexes are in registry category 11 (the ID array at
EBOOT 0x174C04: 8560, 8558, 8559, 8561, 8552, 8553, 8554, 8555, 8556, 8557, 8551, 8550, 8562).

| Resource | File | Resource | File |
|---:|---|---:|---|
| 0 | `EFF_KYM_W05_01` | 6 | `EFF_CHO_SNB_02` |
| 1 | `EFF_HTG_W17_01` | 7 | `EFF_CHO_SNB_03` |
| 2 | `EFF_HTG_W17_02` | 8 | `EFF_CHO_SNB_04` |
| 3 | `EFF_MYO_W09_01` | 9 | `EFF_CHO_SNB_05` |
| 4 | `EFF_CHO_MYO_01` | 10 | `EFF_CHO_BLK_01` |
| 5 | `EFF_CHO_SNB_01` | 11 | `EFF_MYO_W09_02` |

Every row's `.amt` index is 11: `cmn_texture.amt` (counted in the files). All 12 rows have the preload flag; the
battle setup loads them all (`FUN_00059568`, case 6 of the battle loader), and the scene preload pass
(`FUN_00054bdc`) queues the ones a scene names into the player's list at player+0xAC+0x688. Resource 4 is the
smoke cloud with yellow, blue and orange stars, colour #f3c7dd, the pink cloud seen in MYO scene 101.

## File

Loading (`FUN_000e9d84` → `FUN_000ea3dc`, `FUN_000ea454`): the code checks `#AME`, adds the file's base to
header+0x0C, and then, node by node, to each node's child, sibling and parent offset. Afterwards byte 0 becomes `!`.

```
header (0x40)
0x00  char[4] "#AME"
0x04  u16 0, u16 2         not read
0x08  u32 node count + 1  true in all 12 files; not read
0x0C  u32 offset of the first top-level node (0x40)
0x10  vec4 bounding-sphere centre, 0x20 f32 radius   (copied with 0x24..0x2F to the instance, FUN_000dc224)
0x24  f32 zero in all files; probably the radius squared. Read for a visibility test (FUN_000d99dc), but only when
      the radius is above 0
0x28, 0x2C  zero in all files; no read found

node header (0x20)
0x00  u16 0
0x02  u16 type: class << 8 | subtype
0x04  u32 flags
0x08  char[12] name (no NUL when 12 long)
0x14  u32 first child, 0x18 next sibling, 0x1C parent (0 = none)
```

A radius > 0 makes the draw skip an effect outside the view (`FUN_000d99dc`); all files have radius 0.

| Type | Kind | Functions (init / update / draw) | Nodes in the files |
|---|---|---|---:|
| 0x100 | omni emitter | `FUN_000da448` / `FUN_000dcb54` | 2 |
| 0x101 | directional emitter | `FUN_000da508` / `FUN_000dceb0` | 10 |
| 0x102 | surface emitter | `FUN_000da5b0` / `FUN_000dd3bc` | 5 |
| 0x103 | circle emitter | `FUN_000da688` / `FUN_000dd920` | 4 |
| 0x200 | sprite (billboard) | `FUN_000dde80` / `FUN_000de0f4` / `FUN_000da75c` | 9 |
| 0x201 | rotating sprite | `FUN_000de4d4` / `FUN_000de7e0` / `FUN_000daaf0` | 10 |
| 0x202 | line (streak along the velocity) | `FUN_000debdc` / `FUN_000dee08` / `FUN_000daf7c` | 11 |
| 0x203 | plane (quad with a spinning quaternion) | `FUN_000df26c` / `FUN_000df5b0` / `FUN_000db34c` | 10 |
| 0x204 | quad scaled on 3 axes | `FUN_000db728` / `FUN_000db884` / `FUN_000dbafc` | 0 |
| 0x300–0x305 | modifiers | `FUN_000dbcd4` … `FUN_000dc0fc` | 7 (5 × 0x301, 2 × 0x305) |

The dispatch tables are at 0x17EC18 (emitters), 0x17ED18 (drawables) and 0x17EE18 (modifiers). Counts are over
the 12 files.

**Tree.** An emitter's emitter and drawable children are its spawn slots; its modifier children act on the
emitter itself. A drawable's drawable child is spawned once at the place where each of its particles dies
(`FUN_000dc7c8`); its modifier children act on each of its particles. A drawable at the top level is one particle
with no emitter. The "?" effects (resources 3 and 11) are a chain of three such sprites: fade in, hold, fade out.

### Emitter node (0x70; surface and circle 0x80)

| Offset | Field |
|---|---|
| 0x20 | vec4 offset |
| 0x30 | quaternion: turns the emission direction (directional, surface, circle) |
| 0x40 | factor on the parent's velocity |
| 0x44 | life in frames (−1 = forever) |
| 0x48 | delay in frames |
| 0x4C, 0x50 | spawn distance along the direction, + random range |
| 0x54, 0x58 | speed along the direction, + random range |
| 0x5C | most particles alive per slot; −1 = never spawns (no file uses −1) |
| 0x60 | particles per frame |
| 0x64, 0x68 | A and its change per second: directional cone half-angle (degrees), surface width, circle tilt (degrees) |
| 0x6C, 0x70 | B and its change per second: surface depth, circle radius |
| 0x74–0x7F | zero, not read |

Directions: omni, a random unit vector (`FUN_000e9c98`: a random point in [−0.5, 0.5)³, normalised); directional,
around +Y with y uniform in [cos A, 1) and a random azimuth (`FUN_000dceb0`: y from a random byte / 256, the
azimuth a random byte / 2 in radians); surface, +Y from a point (x in [−W/2, W/2], 0, z in
[−D/2, D/2]); circle, from a point at radius r · random (or r) in the XZ plane, +Y tilted outwards by A. The last
three are turned by the quaternion. Flags: surface bit 0 = edge only; circle bit 0 = ring only, bit 1 (with bit 0)
= evenly spaced angles, counted by spawn attempts (read; no file sets bit 1). The directional emitter's spawn
distance is not multiplied by the effect's scale; the other three types' is (`FUN_000dceb0`, read).

### Drawable nodes

| Field | Sprite, rotating sprite | Line | Plane |
|---|---|---|---|
| offset (vec4) | 0x20 | 0x20 | 0x20 |
| start quaternion; spin axis + rad/s (vec4) | – | – | 0x30; 0x40 |
| depth bias, along the camera's back vector | 0x40 | 0x40 | 0x50 |
| factor on the spawner's velocity | 0x44 | 0x44 | 0x54 |
| life (< 0 = forever), delay | 0x48, 0x4C | 0x48, 0x4C | 0x58, 0x5C |
| size s, + random range | 0x50, 0x54 | – | 0x60, 0x64 |
| half-width start/end (× s) | 0x58, 0x5C | – | 0x68, 0x6C |
| half-height start/end (× s) | 0x60, 0x64 | – | 0x70, 0x74 |
| length start/end; back half-width; front half-width | – | 0x50/0x54; 0x58/0x5C; 0x60/0x64 | – |
| angle, random range, spin rad/s (0x201 only) | 0x68, 0x6C, 0x70 | – | – |
| colour start/end (u32, bytes R G B A) | 0x74, 0x78 | back 0x68/0x6C, front 0x70/0x74 | 0x78, 0x7C |
| blend (the GE 0xDF value) | 0x7C | 0x78 | 0x80 |
| u16, 0 in all files, not read | 0x80 | 0x7C | 0x84 |
| texture index in `cmn_texture.amt` (s16) | 0x82 | 0x7E | 0x86 |
| UV rect u0 v0 u1 v1 | 0x84 | 0x80 | 0x88 |
| UV scroll u, v per second | 0x94, 0x98 | 0x90, 0x94 | 0x98, 0x9C |
| sum of the frame durations, not read | 0x9C | 0x98 | 0xA0 |
| frame count; frames `{f32 frames, u0, v0, u1, v1}` | 0xA0; 0xA4 | 0x9C; 0xA0 | 0xA4; 0xA8 |

| Flag | Meaning |
|---|---|
| 0x1 | alpha blending on, with the node's blend value |
| 0x2 | alpha test on (no drawable in the files) |
| 0x4 | 0x201: random sign of the spin; 0x203: random start orientation |
| 0x8 | 0x203: random spin axis (speed from 0x4C) |
| 0x1000 | textured (GE vertex type 0x19F; without it 0x19C, colour only) |
| 0x2000 | UV rect; else (0, 0, 1, 1) |
| 0x4000 | UV scroll |
| 0x8000 | UV frames; 0x10000 loops them, else the last frame holds; 0x80000 starts on a random frame |
| 0x20000, 0x40000 | flip U, V at random |
| 0x100000, 0x200000 | flip U, V |
| 0x1000000 | depth test (GE 0x23) |
| 0x2000000 | no depth write (GE 0xE7) |
| 0x8000000 | set in all 30 sprite and line nodes and in none of the 10 plane nodes; no function that reads it was found (test 101) |

Blend values in the files: 0x32 (source alpha, 1 − source alpha) and 0xA2 (source alpha, FIX: additive). Textures
used: 0, 1, 4, 5, 7–14 (counted in the files).

### Modifier node (0x40)

0x20 vec4 vector v, 0x30 strength s, 0x34 exponent. Flag bit 0: v is a point P relative to the effect's origin;
bit 1: v is turned by the effect's rotation (identity for scene effects). dt = 1/60.

| Type | Effect per update |
|---|---|
| 0x300 | pos += v·s·dt²/2, vel += v·s·dt |
| 0x301 | pos += v·s·dt |
| 0x302 | pos += normalize(pos − P)·s·dt / \|pos − P\|^exponent |
| 0x303 | vel += (v₂ × (pos − P))·dt, then vel += (v₂ × that)·dt, v₂ the vec4 at 0x30 |
| 0x304 | n = normalize(pos − P); pos += n·s·dt²/2, vel += n·s·dt |
| 0x305 | pos += (r − 0.5)·s·dt·v per axis, r random in [0, 1] |

## Update

`FUN_000dc424` updates an effect; dt = 1/60 s (`DAT_001ffd44`) for velocities and per-second rates, and ages grow
by 1 per update (`DAT_001ffd48`). r is a random byte / 255 (`FUN_000e9aec`); frame choices use `FUN_000cba04`.
Each effect's slots update in the order they were linked. An emitter comes before its child slots, so a particle
spawned with delay 0 has its first update in the same pass. The slot for a drawable's child is linked before the
drawable's own slot (`FUN_000d9e98`), so it updates first: a particle spawned at a death has its first update in
the next pass (read from the code, 2026-12-21).

```
create (FUN_000dc224):
  for each top-level node:
    emitter  -> E (age = -delay, pos = offset, vel = 0) and a slot per emitter/drawable child
    drawable -> a slot that spawns no more, with one particle spawned at the origin

spawn(slot, node d, offs, add, ppos, pvel):          # FUN_000d9fbc and the drawable's init
  age = -d.delay; pos = ppos + offs + d.offset; vel = d.inherit * pvel + add
  s = d.size + r * d.size_rnd; colour = col0
  0x201: angle = d.angle + r * d.angle_rnd; spin = d.spin (sign random with flag 4)
  0x203: q = d.quat (random with flag 4); spin axis = d.axis (random with flag 8)
  uv = frame 0 (random with 0x80000) | UV rect | (0,0,1,1); apply flips (swap u0/u1, v0/v1)
  age >= 0 ? alive : pending

emitter E (node e):
  E.age += 1; if E.age <= 0: done
  if e.life != -1 and E.age >= e.life: E dies; its slots spawn no more and go when empty
  E.pos += E.vel * dt; A += e.a_per_s * dt, B += e.b_per_s * dt where those are not 0
  for each slot:
    acc += e.rate
    while acc >= 1:
      acc -= 1
      if e.max != -1 and pending + alive < e.max:
        dir per emitter type; offs = dir * (dist + r * dist_rnd) * scale   # directional: without * scale
        spawn(slot, child, offs, dir * (speed + r * speed_rnd), E.pos, E.vel)   # or a nested emitter
  apply e's modifiers to E

drawable slot (node d):
  for p in pending: p.age += 1; if p.age > 0: p.age -= 1; move p to alive
  for p in alive:
    p.age += 1; t = p.age / d.life (0 if d.life < 0)
    p.pos += p.vel * dt
    if d.life >= 0 and p.age >= d.life:
      spawn(child slot, child, 0, 0, p.pos, p.vel) if d has a drawable child   # keeps p's flips and spin sign
      remove p; next
    sprite, plane: w = lerp(w0, w1, t) * scale * s; h = lerp(h0, h1, t) * scale * s
    line: length, back and front half-widths = lerp(start, end, t) * scale
    0x201: angle += spin * dt      0x203: q = axis_angle(axis, spin * dt) * q
    colour = lerp(col0, col1, t) per byte, rounded down; alpha * 0x100 / 256
    frames: timer += 1; at timer >= frame length: timer = 0, next frame (loop or hold); copy uv, re-flip
    scroll: u += su * dt, v += sv * dt (negated when flipped)
  apply d's modifiers to every alive particle
```

`scale` is the effect's scale, 1 unless the command's mash flag is set ([below](#tasks)). Speeds are not scaled.
The particle positions are in the effect's own space: the effect's world matrix is a translation to its origin,
so moving the origin moves the live particles with it.

The colour is rounded down in each byte by `vf2iz` and `vi2uc` (`FUN_000da75c`, read from the disassembly).

Pools (`FUN_000d94f0`, called with 0x80, 0x100, 0x100, 0x400): 128 effects, 256 slot links, 256 emitters and
slots, 1,024 particle and emitter states.

## Draw

`FUN_000d9908` draws each slot's alive particles with its draw function, 6 vertices (2 triangles) a particle,
through `FUN_000d77c4` with the effect's world matrix. X, Y and Z are the camera's right, up and back vectors in
world space, from the view matrix at 0x23F200 (read from the disassembly; Ghidra cannot decompile these four).

| Type | Corners |
|---|---|
| 0x200 | c = pos + Z · bias; c − X·w + Y·h, c + X·w + Y·h, c − X·w − Y·h, c + X·w − Y·h |
| 0x201 | as 0x200 with X' = X·cos a − Y·sin a, Y' = X·sin a + Y·cos a, a = −angle |
| 0x202 | P = pos + Z · bias, Q = P + normalize(vel) · length, n = normalize(normalize(vel) × (P − camera position)); front Q ± n · front half-width with the front colour, back P ± n · back half-width with the back colour |
| 0x203 | (−w, h, 0), (w, h, 0), (−w, −h, 0), (w, −h, 0) turned by q, at pos + Z · bias |

Vertices: v0 top-left (u0, v0), v1 top-right (u1, v0), v2 bottom-left (u0, v1); v3 = v2, v4 = v1, v5 bottom-right
(u1, v1). For the line, the "top" is the front end Q. GE state (`FUN_000d89ec`): depth test from flag 0x1000000,
no depth write with 0x2000000, blending with 0x1, alpha test with 0x2, texture wrap repeat (0xC7 = 0), texture
`cmn_texture.amt` image `tex` (`FUN_000e8e30`). Particles have no fog and no culling (`FUN_000da75c`,
`FUN_000d89ec`, read).

## Tasks

The opcodes (`FUN_00051578`, `FUN_00052614`, `FUN_0005270c`) create a scene task: 0xF0 bytes (`FUN_0005e5e4`), or
0x120 for `PARTICLE_ATTACH` (`FUN_0005e8b4`). It holds an exec entry "CParticleExec" at priority 5
(`FUN_00027954` → `FUN_000dc424`) and a draw entry "ParticleDraw" at draw priority 6 (`FUN_000279b8` →
`FUN_000d9908`): after the characters (5), before the shadows (9) and the sprite layers 0–3
([sprite-format.md](sprite-format.md#draw-priorities)).

- **Start:** `FUN_0005e800` / `FUN_0005ec44` create the effect (`FUN_00027a34` → `FUN_000dc224`) and set its
  origin (task+0xB0). The scene's commands run at exec priority 4 and the particles at 5, so the effect has its
  first update on its command's frame (read). KYM 62's "?" fits this live ([below](#in-the-engine)).
- **Duration > 0:** the task ends after that many frames (`FUN_0005ca78`, `FUN_0005ca0c`, `FUN_0005e7ac`) and the effect
  goes at once (`FUN_00027914` → `FUN_00027b1c`), live particles included. It is last drawn on its start frame +
  duration − 1 (`FUN_000586c4`, read). BLK scene 102 fits this live (test 100). Its lightning starts on frame 129 and
  lasts 63 frames, so its last frame is 191. Of two plays, one still showed it on frame 191, and neither showed it
  later.
- **Duration ≤ 0:** the task ends when no emitter or particle is left (effect+0x64 < 0). An emitter with life −1
  never ends, so such an effect lasts to the scene's end.
- **Scene end:** as a scene task it ends at the next scene's start.
- **Mash flag** (`PARTICLE_PLAY_REL` a7, `PARTICLE_ATTACH` a9): every frame the effect's scale (effect+0x54) is
  1.0, 1.5, 2.0 or 2.5 for min(player+0x7E8 / 6, 3) (`FUN_0005ee3c`, table 0x177778): side 0's mash count.
- **Follow** (`PARTICLE_ATTACH` a7 ≠ 0): the origin is placed again every frame from the bone (`FUN_0005ea5c`).
- **The bone's place** (read from the code, test 101): an attached effect starts at the place that its bone had on the
  frame before. `PARTICLE_ATTACH` reads the bone's matrix at exec priority 4 (`FUN_0005270c` → `FUN_0005ec44` →
  `FUN_00028638`), but the character's motion writes the matrices only at priority 5 (`FUN_000e5378`). There is one
  exception: a motion command earlier in the same frame works out the new pose at once (`FUN_000285b0` →
  `FUN_0002649c`). The character's own place and turn are the current ones.

  In the [scenes below](#scenes-that-use-particles), the ten "?" on frame 114 thus use the pose of frame 113. KYM 103
  and MYO 103 also use the frame before, and KYM 54 uses the first pose of its motion 41. The engine does the same. This
  was not seen in the game: no capture tells the two frames apart.

## Scenes that use particles

Counted in the files (2026-12-10): 27 commands, 14 `PARTICLE_PLAY_REL` and 13 `PARTICLE_ATTACH`, in 24 of the
1,800 scenes. No scene uses `PARTICLE_PLAY` or the follow flag.

| Scenes | Command, resource | Notes |
|---|---|---|
| BLK 56, HTG 71, KAN 60, KRN 55, KYM 62, NAD 61, SNB 55, TUB 60, TUK 55 | 0x2D, 3 at frame 114 | "?" over the head: attach point 15 (`_HEAD`), duration −1 |
| MEM 55 | 0x2D, 11 at frame 114 | the same, smaller (size 0.015 for 0.05) |
| KYM 54, KYM 103, MYO 103 | 0x2D, 0 | attach point 5 (`_WAIST`), 600 frames |
| HTG 68 | 0x2C, 1 at 14; 0x2C, 2 at 51 | duration −1 |
| MYO 101 | 0x2C, 4 at 55 | mash flag set; duration −1 |
| SNB 14, 15, 25, 100, 101 | 0x2C, 5 | |
| SNB 102 | 0x2C, 6 and 7 at 33 | |
| SNB 103 | 0x2C, 8 and 9 at 48 | 128 frames |
| BLK 102, 103 | 0x2C, 10 | 63 and 11 frames |

## In the engine

`engine/src/particle.rs` loads the `.ame` files, updates the effects once for each scene frame and builds their
triangles. They are drawn after the characters and before the sprite layers. The scene commands
`PARTICLE_PLAY_REL` and `PARTICLE_ATTACH` run with their duration, mirror, bone, follow and mash arguments
([engine.md](engine.md#scene-commands)).

The engine leaves out what no file uses (12 files dumped, 2026-12-21): node type 0x204, the modifiers other than
0x301 and 0x305, modifiers on emitters, the UV scroll, the fixed flips, held UV frames, the alpha test, quads
without a texture, spinning planes and evenly spaced circle angles. It also leaves out the spin sign that a particle
spawned at a death keeps, and counts the limit of 1,024 states for each effect, not for all together. An effect that
has used 4,096 node slots starts no more emitters (port-only; the game's files need 362 at most). Its random
sequences are its own. A file that links to a node twice, or has more than 1,024 nodes, is refused (port-only).

**Checked** live (test 99, 2026-12-20 and 2026-12-21, PPSSPP at 480 × 272):

- **KYM scene 62**, the "?" (resource 3): the engine's place, look and timing match the game's. It first shows on
  frame 167. The compared captures are of frames 116–175; through the fade-in they fit best with no offset.
- **KYM scene 54**, the streaks (resource 0): the look and the colour match. The streaks cover 10.0 % and 11.5 %
  of the compared box on average in two plays of the game, and 9.6 % in the engine. Their places are random.
- **KYM scene 54's first frames.** The effect starts with its scene (start −1, the setup pass). In 2 of 3 plays the game
  showed streaks already on scene frame 0. The effect gets no extra update for that: memory dumps of the game on frames
  0, 1, 2 and 5 (test 100) had 4, 8, 12 and 24 live particles. The engine also has 4 after its first update, and 24
  after the sixth (the mean over 400 seeds).

**Checked** live (test 100, 2026-12-22; the captures show every update,
[testing.md](testing.md#scenes-compared-in-test-100)):

- **KYM 103, HTG 68, SNB 14, 100 and 102, BLK 102:** the look, the colours and the timing match. The places of most
  particles are random, so their pixels differ.
- **MYO 101 with the mash flag:** side 0's mash count was set to 0, 6, 12 and 18, and the light grew as the scale table
  says ([above](#tasks)). The mean difference from the engine was 5.1, 7.6, 8.5 and 9.1 levels of 255. It is larger for
  a larger light.
- **SNB 103:** the scene matches (3.2 levels of 255 in the median frame), except for a flash, one big yellow particle on
  frames 48–52. In some plays the test PPSSPP does not show it.
  - With the camera that a match starts with, at (0, 0, 20), the test PPSSPP shows the flash, and it matches (1.2–2.9
    levels).
  - With the camera that SNB 102 leaves, the test PPSSPP leaves the particle out. Memory dumps on frames 48, 49, 50 and
    52 still had it. By its size and the camera, its side is 2,922 to 3,307 pixels on the screen. PPSSPP 1.20.4's
    software renderer drops a triangle that large by an error of its own
    ([testing.md](testing.md#headless-testing-no-window-no-sound-no-real-input), the debugger pitfalls). So the engine
    draws the flash. With the same error copied into a test build, frames 49–52 differ by 2.4–3.1 levels instead of
    36–63.
  - On frames 60–110 neither picture has the hard edge at x 288 that the engine of test 99 drew.

## Not yet known

- The random sequences cannot be matched frame for frame (an LFSR, `FUN_000e9aec`, and the game's LCG,
  `FUN_000cba04`).
- What the fields marked "not read" and flag 0x8000000 were made for. Test 101 looked for a reader again and found none.
