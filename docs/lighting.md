# Character lighting

The characters are not lit with ordinary GE light sources. They get a flat ambient colour that depends on the
stage, plus a second pass with a **shade map**: a small texture indexed by how much each normal faces the
camera, which brightens the edges (rim light). Their hair throws a small shadow on the face
([below](#hair-shadows)). Stages are not lit at all: their lighting is baked into vertex colours.

Found by reading the GE display list the game had built in RAM (PPSSPP, tutorial, scene 52 frame 71) and the
code that writes it.

## How a character is drawn

`FUN_00026f3c` draws one character (`mc` = its motion controller) in two passes:

1. **Base pass.** Lighting on, all four lights off (`FUN_0000e550`): `0x17000001`, light mode 0, ambient
   colour (`0x5C`/`0x5D`) from the stage's light setup, `0x18`–`0x1B` = 0. The materials set their own colours
   (`0x55` ambient = white for the bodies, `0x56` diffuse, `0x57` specular), and lighting with only the ambient
   term gives **colour = ambient light × material ambient**, times the texture. Fog as usual.
2. **Shade-map pass.** The same meshes again (every draw of the base pass), with:
   - light 0 on, directional, all colours black; its vector is minus the camera's forward direction
     (`FUN_0000e440` writes `normalize(cam+0x10 − cam+0x00)` into every light, `FUN_000e3528` negates it);
   - lighting off, fog off, texture-map mode 2 (`0xC0000002`, "environment map"): the GE computes
     u = (1 + n·L₀)/2 and v = (1 + n·L₁)/2 from the world-space normal; both use light 0 here, so u = v;
   - the shade map texture (`mc+0xB8`), clamped;
   - blend `0xDF0000A0` with fixed B colour white (`0xE1FFFFFF`): **dst × src + dst**, so the result is
     base × (1 + shade map).

   `FUN_000d86dc(3)` sets this pass up (read from the code, 2026-12-10): reverse normals on (`0x50000001`),
   lighting off (`0x17000000`), blending and texturing on, texture-map mode 2, material ambient white with alpha 255
   (`0x55FFFFFF`, `0x580000FF`; with lighting off and no vertex colour this is the primitive colour), clamp
   (`0xC7000101`), UV offset 0, fog off, FIX B white. It also sets a flag (`DAT_0017eb88`) that makes the
   material setup (`FUN_000d8c70`) skip all material state for these draws. The texture function (`0xC9`) is not
   set here: the game's GE start-up list sets `0xC9000100` (modulate, RGBA; the word at 0x158B24), and the only
   code that writes `0xC9` is the movie player (`FUN_0000ff10` → `FUN_000d69b0`), which puts back `0xC9000100`
   after each movie frame. So the pass draws texture × white = the shade map as it is.

The light object is `*(mc+0xBC)`; its +8 points to the light block that `FUN_000e337c` turns into GE commands:
header {u32 lighting on, u32 light mode, u8 ambient RGBA}, then 4 lights × 0x60 bytes {u32 flags (bit 0 on,
bits 1–2 = specular / powered diffuse), u32 type (0 directional, 1 point, 2 spot), ambient, diffuse and specular
RGB, +0x20 direction or position, then the spot direction, attenuation, spot exponent and cutoff}.

## The data

- **Light setups: file ID08140** (no name in the file list). u32 count 32, then 0x118-byte records, two per
  stage (stage s = records 2s and 2s+1, equal in all stages). A character on side n uses record 2s + n (read from
  the code). +0 lighting on, +4 ambient RGB(A), then the
  lights: one directional light with black colours (its direction is replaced by the camera's every frame).
  Ambient colours: CLS (235, 205, 185), NSP (235, 235, 235), …
- **Shade maps: `rom/chara/<CHR>_SDM_<STAGE>.amt`**, one 128×128 8-bit texture (four mip levels in RAM).
  In the tutorial, Hanekawa used `HTG_SDM_CLS` and Araragi `KYM_SDM_CLS` (the texture objects at
  `mc+0xB4`/`mc+0xB8` hold the file IDs: the character's own `.amt` and the shade map). The maps are a flat colour,
  for example warm brown (60, 40, 8) in the classroom and dark blue-grey at NSP, fading to black in the corner that
  faces the camera: surfaces facing the viewer are unchanged, surfaces turned away gain about 24 %.
- **Which shade map a character gets: file ID08070** (no name in the file list). It has one row per battle character and
  one column per stage: u32 count 19, then rows of 16 s32. Word 2 of the model's row in ID08163
  ([battle-flow.md](battle-flow.md#models)) names the row: 0–11, the character's battle index. So a costume takes the
  row of its character. No model names rows 12–18. Each value is an index into the file registry's category 0x1B, a list
  of 28 entries that name 18 files. `FUN_00056ba8` looks the value up with `FUN_000686f0` when it loads a character, and
  passes it to `FUN_0002a344`. A negative value means no second pass, and so does 0 in word 12 of the model's row in
  ID08163. Neither occurs in the files (read from the code and the files).

  The table gives every character `HTG_SDM_<STAGE>`, with these exceptions:

  | Stage | KYM | Every other character |
  |---|---|---|
  | NSP | `KYM_SDM_NSP` | `HTG_SDM_NSP` |
  | CLS | `KYM_SDM_CLS` | `HTG_SDM_CLS` |
  | CTY | `KYM_SDM_NSP` | `HTG_SDM_NSP` |
  | KRM | `HTG_SDM_TKS` | `HTG_SDM_TKS` |
  | HAV | `HTG_SDM_HAI` | `HTG_SDM_HAI` |

  So the table never picks three of the files: `HTG_SDM_CTY`, `KYM_SDM_TKS` and `HTS_SDM_NSP`. *Checked in-game* on HAV
  and CTY (test 100): with the table's maps, the engine's picture of NAD's scene 54 on HAV went from 6.4 to 2.2 levels
  of 255 off in the median frame.

## Hair shadows

A character's hair throws a shadow on the face behind it. The game draws it with **shadow volumes**: closed shapes,
attached to the hair and the head, that are not meant to be seen. They only count, in the stencil buffer (a small
counter for each pixel), which pixels lie inside them. Those pixels are then darkened. This is read from the code and
the files, and was compared with the game in test 100.

**Data.**

- **File ID08071** (no name in the file list): u32 count 431, then rows of 10 words, in 37 parts. A part is a header
  `{−1, file, x, y, z, f32 radius, r, g, b, a}`, then one row `{attach slot, entry, x, y, z, …}` per volume, and a
  row that starts with `{−1, −1}` as its end. x, y and z are 0 in every row.
- Part k belongs to model number k ([battle-flow.md](battle-flow.md#models)), except for the first two: part 0 is HTG's
  (model 1) and part 1 is KYM's (model 0; `FUN_0002950c` and a jump table in `FUN_0002a344`).
- `file` is an index into the file registry's category 0x17: `rom/chara/<CHR>_SVA.amb`, a bundle of `#AMO` models named
  `X<CHR>_L<nn>_SVA`. `entry` is the model in the bundle. Several costumes use another model's file, for example KYS,
  KYH and KYL use `KYM_SVA`.
- The attach slot ([list](model-format.md#swappable-parts-faces-and-hands)) is the bone that a volume moves with. It is
  mostly 25–29 (`_HAIRF01`–`_HAIRF05`) or 15 (`_HEAD`). Slots 5, 17 and 30 occur once each.
- The radius is that of the ball in the last step below: 1.5 for HTG (not for the costumes) and 2.0 for every other
  model. The colour is (55, 53, 55) with alpha 42, and BLK has alpha 30. KAB has (0, 0, 0) with alpha 0, so KAB shows no
  shadow.

**Drawing.** The shadow takes three steps, each with its own stencil state (`FUN_000d86dc`) and
[draw priority](sprite-format.md#draw-priorities). The stencil buffer is cleared with each frame (`FUN_000d6748(7)`).

| Step | State | Priority | What it does |
|---|---|---:|---|
| a volume's back faces | 4 | 8 | where the stencil is 0 and the face lies behind what is already drawn, adds 1 |
| the same volume's front faces | 5 | 8 | where the stencil is not 0 and the face lies in front of what is already drawn, adds 1 |
| a ball round the head | 6 | 9 | where the stencil is 2 or more, blends in the part's colour |

- The volumes have no texture and a vertex alpha of 0–10 of 255, so they are nearly invisible themselves. They write
  depth.
- The ball has 6 × 12 facets (`FUN_00145854`) and sits on attach slot 0 (`_EYE`). Its blend is `0x32`, ordinary alpha
  blending, and the fog does not touch it.
- `FUN_000289cc` hides a character's volumes with the character. The ball has no such check, but it darkens nothing
  without volumes.
- `CHAR_TINT` does not change the shadow. *Checked in-game*: KYM scene 60 shows both characters as black silhouettes,
  and the shadow shows on them with a level of 9 of 255, which is 55 × 42 / 255.

**Not the same yet:** the game's shadow patches in KYM scene 60 are a little larger and blockier than the engine's. The
cause is not yet known. The depth buffer is at most a part of it: the PSP's has 16 bits and the engine's 24. A test
build that rounded the engine's depth to 16 bits made the patches larger and more like the game's, but not the same.
Over the face's dark area (467 pixels) the mean difference stayed at 1.4 levels of 255, and 27 pixels instead of 32 were
off by more than 4 levels (test 100, [open-checks.md](open-checks.md#scenes-and-sprites)).

## In the engine

`engine/src/main.rs` (`vertices`) does the base pass on the CPU: for materials with flag bit 0 (which the game
sends as GE `0x50`, reverse normals; lighting itself is `0x17`, on for the whole base pass),
vertex colour = stage ambient × material ambient (flag bit 2) or × vertex colour. `render.rs`/`shader.wgsl` draw
the shade-map pass with the light vector in the frame globals and a `Dst, One` blend, after the opaque pass. It
takes the texture as it is, as the game's modulate with white does. Its light vector points towards the viewer
and the normals are not reversed; the checks below match the game's screenshots with this direction.

The engine takes the shade map from ID08070 since test 100. Before, it picked the map by file name, and drew no second
pass on KRM and HAV.

The engine draws the hair shadows since test 100 (`Scene::hair_shadows` in `main.rs`, `Stencil` in `render.rs`), with
the same three steps in a 24-bit depth and 8-bit stencil buffer.

**Checked:** Hanekawa's pixels in scene 52 at frames 15, 71 and 120: mean absolute error against the game's
screenshots 7, 16 and 5 levels (out of 255), against 27, 34 and 26 for the unlit render. Her mean colour matches
within a few levels per channel.

**The stage** in the same scene: test 95 captured the game's frames 0–119 in the tutorial. They were compared with
`--line TUB:49 --role 1` right of the hand and below the HUD bar (x 60–480, y 60–230). With the engine of test 95 the
game was brighter there, by about 4 levels in red and green (measured on frames 30 and 90). With the engine of test 99
the mean difference is 2.4 levels (119 frames), and the brightness of frames 71–119 agrees within 0.5 %. The alpha test
closed the gap: until test 99 the engine dropped pixels with an alpha below 0.25, while the game drops only those with
alpha 0 ([model-format.md](model-format.md#material-list-and-materials)). Against test 100's new captures, an engine
with only the old limit put back was 5.0 levels off, and 2.6 with the game's limit.

## Stage sunlight: additive parts

Stages have no lighting, but their sunbeams and window glow are separate parts drawn **additively**. Only two
blend functions (material +0x34, GE `0xDF`) occur in all the game's models: `0x32` (src × src alpha +
dst × (1 − src alpha), ordinary alpha blending; 328 materials) and `0xA2` (src × src alpha + dst × FIX; 135
materials). The display list sets FIX B (`0xE1`) to white for the `0xA2` draws, so they add their colour. All
are stage materials; character materials never blend.

The engine draws `0xA2` with a `SrcAlpha, One` blend. In scene 52, the background's mean error against the game
dropped from 11–19.5 to 6–11 levels at the five captured frames, and the wall went from ×1.2–1.3 too dark to
equal at frames 15 and 35.
