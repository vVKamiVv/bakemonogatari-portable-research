# Scene viewer (`engine/`)

The first native piece of the PC engine is a Rust program. It draws a battle stage, characters playing motions,
and a camera shot, all from the game's own files. It uses [wgpu](https://wgpu.rs) for the GPU (Direct3D 12,
Vulkan or Metal) and has no other runtime dependencies.

```
cd engine
cargo run --release -- --data ../tools/BakeTranslation/BakeData --stage CLS --preset 14 \
    --char TUB:TUB_KIH_04_SML_000_2 --char KYM:KYM_KIH_00_NML_000 --camera TUB_EX:3 --frames 60 --out frames
```

| Option | Meaning |
|---|---|
| `--data DIR` | the patch tool's `BakeData` folder: `extract_CPK/rom` (files), `work/EBOOT_dec.BIN` (file registry), `work/names_rom.csv` (names) |
| `--stage S` | stage number or name (NSP, CLS, …; [stage-format.md](stage-format.md)) |
| `--preset N` | scene preset: layout, clear colour, fog and, without `--camera`, the stage camera |
| `--layout N` | use another layout than the preset's |
| `--char CHR[:MOTION[:x,z,yaw]]` | a character with a motion from `rom/chara/<CHR>/MOTION`; default places are the battle formation, x = −5 / +5 turned 45° towards each other (read from the running game) |
| `--camera FILE:SHOT[:N]` | a shot from `rom/camera/FILE.amc`, optionally anchored to character N |
| `--eye x,y,z --target x,y,z --fov RAD` | a fixed camera instead |
| `--frames N --start F` | render N frames (60 per second); motions start at frame F |
| `--out DIR --scale S` | PNG frames `DIR/frame_NNNN.png` at S × 480×272 (S even) |
| `--window` | show it in a window and play in real time instead of writing PNGs |

## Structure

- `src/formats.rs`: readers for `#AMB`, `#AMO` (nodes, meshes, skin), `#AMT`, `#AMM`, `#AMC`, the stage
  files, and the EBOOT's file registry. It follows the Python reference decoders in `tools/scripts` and the
  format docs. It also does posing and CPU skinning (`Model::pose`).
- `src/render.rs` and `src/shader.wgsl`: draw world-space triangles with texture, vertex colour, alpha test,
  blending and linear fog, using the material flags. Output goes to an offscreen target or a window.
- `src/main.rs`: command line, scene setup (stage layout, characters, camera) and the frame loop.

## Checked against the game

PPSSPP, tutorial, 2026-12-02. With the CPU paused, I saved:

- the camera object: `TUB_EX.amc` shot 3, eye (0, 7.5, 12.63), target (0, 6, 3), FOV 35°;
- both characters' world matrices;
- the stage layout (21; the stage is `*(player + 0x48)`);
- RAM, and a screenshot.

Hanekawa's in-RAM skinned mesh matched `TUB_SCN_002.amm` at frame 2 to 5e-6. The engine's render of that state
shows the same view as the game: the same desks, floor, sunlight patches and the same framing of the character.
Fitting the FOV against the screenshot gives the file's value exactly, so the FOV is vertical.

## Not done yet

- **Lighting:** characters are drawn unlit (texture only). The game lights them with the GE's lights and the
  material colours, so they look flatter and paler than in the game.
- **Not handled yet:**
  - culling (all faces are drawn);
  - camera-attached stage parts (skies);
  - part animations;
  - swappable face parts (`FACE_SET`);
  - motion cross-fades.
- **Not driven by scenes yet:** scene scripts (`SCENE_*.amb`) don't drive it. A scene interpreter for the
  positioning, motion and camera commands is the next step.
- **Window mode:** `--window` builds, but I haven't opened it here, so that the test runs stay off your desktop.
