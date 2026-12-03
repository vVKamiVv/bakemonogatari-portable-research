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

The light object is `*(mc+0xBC)`; its +8 points to the light block that `FUN_000e337c` turns into GE commands:
header {u32 lighting on, u32 light mode, u8 ambient RGBA}, then 4 lights × 0x60 bytes {u32 flags (bit 0 on,
bits 1–2 = specular / powered diffuse), u32 type (0 directional, 1 point, 2 spot), ambient, diffuse and specular
RGB, +0x20 direction or position, then the spot direction, attenuation, spot exponent and cutoff}.

## The data

- **Light setups: file ID08140** (no name in the file list). u32 count 32, then 0x118-byte records, two per
  stage (stage s = records 2s and 2s+1, equal in all stages). +0 lighting on, +4 ambient RGB(A), then the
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

`engine/src/main.rs` (`vertices`) does the base pass on the CPU: for materials with lighting on (flag bit 0),
vertex colour = stage ambient × material ambient (flag bit 2) or × vertex colour. `render.rs`/`shader.wgsl` draw
the shade-map pass with the light vector in the frame globals and a `Dst, One` blend, after the opaque pass.

**Checked:** Hanekawa's pixels in scene 52 at frames 15, 71 and 120: mean absolute error against the game's
screenshots 7, 16 and 5 levels (out of 255), against 27, 34 and 26 for the unlit render. Her mean colour matches
within a few levels per channel.

## Not yet known

- The texture function (`0xC9`) of the shade-map pass: it is not set in that part of the display list. The
  engine uses the texture as it is (modulate with white gives the same).
- Which record of a stage's pair is used (they are equal everywhere).
- Stages: part of the classroom's sunlight is brighter in the game than in the engine (the wall: about ×1.2–1.3);
  floor and desks match. Probably a stage part with an additive blend function (material +0x34), which the
  engine draws with ordinary alpha blending.
