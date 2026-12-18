# Character lighting

The characters are not lit with ordinary GE light sources. They get a flat ambient colour that depends on the
stage, plus a second pass with a **shade map**: a small texture indexed by how much each normal faces the
camera, which brightens the edges (rim light). Stages are not lit at all: their lighting is baked into vertex
colours.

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
  `HTG_SDM_<STAGE>` is the default for every character, for 14 stages (no file for KRM and HAV). Some characters
  have their own: `KYM_SDM_CLS`, `KYM_SDM_NSP`, `KYM_SDM_TKS`, `HTS_SDM_NSP`. In the tutorial, Hanekawa used
  `HTG_SDM_CLS` and Araragi `KYM_SDM_CLS` (the texture objects at `mc+0xB4`/`mc+0xB8` hold the file IDs: the
  character's own `.amt` and the shade map). The maps are a flat colour, for example warm brown (60, 40, 8) in
  the classroom and dark blue-grey at NSP, fading to black in the corner that faces the camera: surfaces facing
  the viewer are unchanged, surfaces turned away gain about 24 %.

## In the engine

`engine/src/main.rs` (`vertices`) does the base pass on the CPU: for materials with flag bit 0 (which the game
sends as GE `0x50`, reverse normals; lighting itself is `0x17`, on for the whole base pass),
vertex colour = stage ambient × material ambient (flag bit 2) or × vertex colour. `render.rs`/`shader.wgsl` draw
the shade-map pass with the light vector in the frame globals and a `Dst, One` blend, after the opaque pass. It
takes the texture as it is, as the game's modulate with white does. Its light vector points towards the viewer
and the normals are not reversed; the checks below match the game's screenshots with this direction.

**Checked:** Hanekawa's pixels in scene 52 at frames 15, 71 and 120: mean absolute error against the game's
screenshots 7, 16 and 5 levels (out of 255), against 27, 34 and 26 for the unlit render. Her mean colour matches
within a few levels per channel.

## Not yet known

- In Hanekawa's (TUB's) scene 52 the game's stage is brighter than the engine's in places. At scene frames 71–120
  the classroom wall is still about 7 % brighter in the game (equal at frames 15 and 35; see
  [Stage sunlight: additive parts](#stage-sunlight-additive-parts) below). In test 95 (the tutorial, every update captured),
  the game's frames 0–119 differed from `--line TUB:49 --role 1` by a mean of 5.3–8.1 levels per channel right of
  the hand and below the HUD bar (x 60–480, y 60–230). That area includes parts of the game's matchup banner, which
  the engine's render lacks. At frames 30 and 90 the game was brighter there by about 4, 3–4 and 2 levels in red,
  green and blue, mostly in the sunlit floor and wall (seen in a difference map of the two frames). Why is not yet
  known.

## Stage sunlight: additive parts

Stages have no lighting, but their sunbeams and window glow are separate parts drawn **additively**. Only two
blend functions (material +0x34, GE `0xDF`) occur in all the game's models: `0x32` (src × src alpha +
dst × (1 − src alpha), ordinary alpha blending; 328 materials) and `0xA2` (src × src alpha + dst × FIX; 135
materials). The display list sets FIX B (`0xE1`) to white for the `0xA2` draws, so they add their colour. All
are stage materials; character materials never blend.

The engine draws `0xA2` with a `SrcAlpha, One` blend. In scene 52, the background's mean error against the game
dropped from 11–19.5 to 6–11 levels at the five captured frames, and the wall went from ×1.2–1.3 too dark to
equal at frames 15 and 35.
