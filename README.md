# Bakemonogatari Portable — engine research

Notes and tools for understanding how *Bakemonogatari Portable* (PSP, 2012) works,
with the long-term goal of a native PC reimplementation of its engine: the **Kamimashita Engine**.

> **Work in progress.** This is research, not a playable port yet. The engine can render the game's
> battle scenes, with their sound and part of the battle screen, to image and audio files, and play a battle
> in a window, read straight from your ISO. The window opens on the game's own title, main menu and story list; a
> story plays its battles one after another through the game's list after each battle, with the game's movies before
> and after them. The battle list for free battles is the engine's own. The first release's plan:
> [docs/release.md](docs/release.md). See [Status](#status).

**No game data is in this repository.** You need your own dump of the game. The
scripts here only read files extracted from your copy.

## Status

| Area | State |
|---|---|
| Archives (`rom.cpk`, `exrom.cpk`) | Decoded: the engine reads `rom.cpk` straight from the ISO (TOC, ITOC, GTOC, CRILAYLA; equal to the extraction byte for byte, [testing.md](docs/testing.md) test 43), and `exrom.cpk` (no TOC: the ITOC's sizes, [file-system.md](docs/file-system.md#cpk-archives-cri-middleware)). The research scripts use files extracted with [AGTTeam/BakeTranslation](https://github.com/AGTTeam/BakeTranslation) |
| File groups (CPK GTOC) | Decoded: every file belongs to one of 17 groups |
| Original file names | 12,383 of 14,314 files named from the game's own name lists + EBOOT registry; the rest have no name anywhere in the game |
| `#AMB` container | Decoded |
| Scene command lists (`SCENE_*.amb`) | Layout and all 70 opcodes decoded from the EBOOT's handlers; all 35 used opcodes run in-game: 17 confirmed live (A/B tests or live state), 3 with their effect seen, 15 seen running with the files' arguments |
| Stages (`STAGE_*.amb` + `stage_*.bin`) | Decoded: parts, 40 layouts per stage, scene presets (camera, layout, clear colour, fog); checked against the running game. The engine places the parts attached to the camera (skies and far backdrops, in 15 of the 16 stages, test 82) as the code does and draws a layout's parts in file order (read from the code; test 85 rendered four stages with their skies, not compared with a game frame). The parts' animations, their tones and the materials' texture scroll are read from the code; the engine does not play them yet |
| Models (`#AMO`) and textures (`#AMT`) | Decoded: node tree, meshes, materials, GE vertex data, swappable face/hand parts, swizzled indexed textures; exported characters and the classroom match the game |
| Motions and CPU skinning | Decoded; matched the running game's skinned mesh exactly ([motion-format.md](docs/motion-format.md)). A motion's tracks drive the model nodes whose names match, as in the game's code; the engine does so since test 86 (it matched them by index before, which differs in 1,150 of the 3,094 model and motion pairs). The motions' type-7 events (a tone, a node's slot) are read from the code, not yet in the engine |
| Kamimashita Engine (`engine/`) | The native reimplementation, so far a scene viewer (Rust + wgpu): stage + skinned, animated characters + camera shots, matched against a game frame ([engine.md](docs/engine.md)). It also plays a battle in a window with `--battle --window` (keys for the choices, the timed presses and the combo buttons; the battle screen, the hand and the button prompts are drawn, with the scenes' sounds and the prompts' tones; a whole match played with posted keys, [testing.md](docs/testing.md) tests 40 and 80: in test 80 every wrong key played its tone, a race was won from its printed prompts, and leaving a match silenced every sound). The window starts with the game's own title and main menu (test 74), then a start screen of its own lists the battles, starts the chosen one and comes back after the match's result (test 44). A single scene or talk line plays in the window too, and Esc closes it (test 83). It plays the game's movies in the window, and `--movie A,B,C` writes one's frames and sound to files ([engine.md](docs/engine.md)) |
| Scene interpreter (`engine/src/scene.rs`) | Plays the game's scene scripts: motions, placement, visibility, camera shots and orbit camera, stage presets, random motions (`RANDOM_MOTION`: the row the game picks matched 14 of 14 live calls; [scene-opcodes.md](docs/scene-opcodes.md#random_motion-0x39)). Hanekawa's tutorial scene 52 matches the game at 7 checked frames ([engine.md](docs/engine.md#checked-against-the-game)). The timing details read from the code (a sprite's first and last frame, a task's first step, the lip value before the face keys, what ends at the next scene) are in since test 81, as is the stage hidden while a scene's movie plays. After a camera shot the orbit camera keeps the shot's roll and FOV, as the code does (test 86). The listener's reaction scene runs as side 1 beside the speaker, in a battle and in `--line` with a second `--char` (read from the code; 12 lines have one; not compared with the game) |
| Character lighting | Decoded and in the engine: stage ambient colour (ID08140) + a shade-map pass (`<CHR>_SDM_<STAGE>.amt`) for rim light; Hanekawa's colours match the game within a few levels. Stage sunbeams are drawn additively, as in the game ([lighting.md](docs/lighting.md)) |
| Cameras (`.amc`) | Decoded, incl. the `CAMERA_ANIM` id table; matched the running game ([camera-format.md](docs/camera-format.md)) |
| Faces and motion cross-fades | Swappable faces and hands (`FACE_SET` and the motions' face keys) and cross-fades in the engine; Hanekawa's mesh matched the game through a 30-frame fade to 6e-6 ([motion-format.md](docs/motion-format.md#cross-fades)). Lip-sync (`.bip` lines + mouth tables) matches the game frame by frame; which line a scene plays comes from the talk script (given with `--line`, or by the battle with `--battle --out`) |
| Talk lines | Decoded: the 11 line files (4,255 lines) with their text, scene tables, voice, lip-sync and movie; the engine plays a line with `--line`. Checked live on the tutorial ([talk-lines.md](docs/talk-lines.md)). How a battle chooses lines: [battle-flow.md](docs/battle-flow.md) |
| Battle flow | Decoded: the 28 battle setups in the EBOOT, the deck tables, hands, the scene slots and the turn order (card → reply after a push of 300 or more → gauge), and the rules: type matchup, the bar (its formula matched 20 of 20 exchanges in a whole traced battle), gauge, specials and winning ([battle-flow.md](docs/battle-flow.md)). Draws (random for the player, in order for the CPU in a battle's first round, random for both after it, test 60) and the CPU's card choice are decoded; the draw matched 14 of 14 live refills. The save's decks are decoded (checked in RAM). The engine plays all 21 story battles and the 4 other battles with `--battle`, as best-of-three matches, with side 0's choices from its own rule, from `--picks` or, with `--window` and from the start screen, from the keys; with `--out` it also renders the match's round-start, card, reply, combo and special scenes as one frame sequence ([engine.md](docs/engine.md)). Specials are decoded (timed presses from ID14307, counters, the CPU's odds) and played by `--battle`; so is a counter's 12-press race, read from the code and seen live (test 65; its tones, test 72), with the CPU's counter line before it and side 0's line for the outcome after it (test 71), as is one special or counter per battle. Interrupts (a defender's special or cut-in card during the attacker's card) are read from the code; `--battle` plays the CPU's (test 56): the cut card plays 52 frames, and a cut-in shows 割込 from its frame 46, as the game did live (test 85). A special's cut matched the tutorial traces (test 55), and a live cut-in matched the engine's cut-in rules (test 57). Combos are decoded (starting, the next line, the button sequence, the push) and played by `--battle`; a live combo matched the push formula on all 3 lines (their combo percents were 100, so that factor is not yet tested). Bonus rules are decoded and played by `--battle`; rules 1–6, 10, 13–16 and 18 matched live matches (tests 63, 66, 68; the CPU swapped to HTG or NAD in RAM for test 68), and rules 7–9, 11, 12 and 17 are in no line file. CPU combos and a whole match to its result screen were seen live (test 66), and a side-0 cut-in combo through its later lines (tests 66, 67). What happens between rounds and after a match (the lines, the round's result card, the replay offer, the result numbers), the system lines and each side's model from the setup are read from the code ([battle-flow.md](docs/battle-flow.md#between-rounds)); the engine does not do them yet |
| Sound | Decoded ([audio-format.md](docs/audio-format.md)): ADX voices, BGM and stage ambience, the sound-effect banks (`.phd` + PS-ADPCM `.pbd`), the registry's sound categories, `SE_PLAY`'s bank rule and each battle's BGM. With `--out` the engine writes `audio.wav`: the line's voice, the scene's sound effects and, with `--battle`, side 0's button prompt tones (test 42) and the BGM; `--window` plays the same sounds live (test 41; test 46 recorded what the sound device was handed: no gaps, but clipping from the then full volumes; test 87's had 6 short gaps while a build ran beside it; how it sounds to a listener is not yet tested). Each sound plays at the game's level, measured in its recorded output (test 48: stereo ADX at full level, mono ADX at −3 dB a side, from the ADX library's pan table, a tone at its word 8 / 8192); every sound is centred, as in the game (test 49); the battle screen plays its own tones too (the bar push, the gauges, the round title, a combo's next line; test 53; a cut-in's 割込 on the cut card's frame 46, tests 57 and 85), the window also the hand's (test 54; its cursor tone matched the game live, test 87) and the menus' tones, which match the game's (test 84; a dialog's tone 3 when its message is ready); the window plays the menus' BGM and a match's win or loss music, and a movie's sound on the BGM stream, as read from the code; the window's sound tap of the main menu and of a lost match's end holds `bgm01_efx` and `bgm16_efx` (0x1B) at full level, the BGM the game played there (tests 86, 87); a won match's music and the movies' sound are not yet compared. The battle's other BGM requests were logged live through a tutorial match (test 86): the battle theme again at each round's start with a 30-frame fade (a fade steps once per game update, so 1 s; test 87), a special's own theme, back to the battle theme with a 15-frame fade at its end, and 0x1B after a loss; the engine plays the battle theme from the start without these switches and fades. The volume options' formula is read from the code, and the effect and BGM levels the game set at options 80 and 60 matched it live (test 87); the engine does not apply them. Stage ambience (logged live in a free battle, test 87) and side 1's voices are not played. Checked live: the tutorial's BGM and its `SE_PLAY` ids |
| Sprites and effects | Scene sprites (`.ama` + `.amt`, 151 pairs) decoded: the resource tables, the animation tree, timing, transforms and drawing ([sprite-format.md](docs/sprite-format.md)). The engine draws `SPRITE_SHOW` sprites (0x36/0x37/0x3E–0x41) under or over the 3D scene by their layer; KYM's "變態" cut-in matches a game frame (not yet compared frame by frame). The two blend modes the engine draws are the only ones any drawn quad uses (test 82); class B's mash meter (in 2 scenes) is drawn as read from the code, not compared with the game. A sprite's texture repeats when its key's clamp word is 0 and is clamped otherwise, as in the game (test 86). Particles (`.ame`, 12 files, the `PARTICLE_*` opcodes) are decoded from the code ([particles.md](docs/particles.md)); the engine does not play them yet |
| Battle screen | Files and widgets decoded from the code ([battle-screen.md](docs/battle-screen.md)). The engine draws the bar, both gauges with their labels, the bar-tip icon and, in `--battle --window`, side 0's hand while it chooses; matched against captured game frames; the bar-tip icon's state anims (a push, a special, a round's end) and the gauges' anims at 250, 500 and 1000 are drawn as read from the code (not compared with a game frame). The bar eases to new values as the game does (checked frame by frame), the gauges step 10 a frame (read), and the round title (壹試合目 and 貳試合目 match captures, tests 34 and 85), matchup banner (placed as in a game frame; side 0's from its card scene's frame 6, read) and combo counter show at their lines. The subtitle (in pages of two rows) and the front card's vertical text are drawn with the game's PGF font; both matched a game frame. The game never shows the name plates (checked live), so the engine does not draw them. Side 0's timed presses and combo button sequences are played from the keys in `--window`, judged by the game's rules, with their button prompts drawn as the game draws them (compared live, test 39) and their `es_s_btl` tones played (test 42; the timed presses' tones match the ones the game queues, on the same updates, test 53; a sequence's tones too, test 55, and each mash in the wide window, test 87); `--out` draws the prompts and writes their tones as the engine's own side 0 lands them. When the banners and type icons hide and the rock-paper-scissors widget of free battles are read from the code, not yet in the engine (the game starts a free battle from フリー対戦モード, test 87; the widget is not yet captured) |
| Menus | The game's 25 sequences (screens) and the menu manager's pages are decoded from the EBOOT ([menus.md](docs/menus.md)). The engine draws the title, the main menu, the story list and the button bar from the game's sprite files, animation tables and texts, compared with captures of the game (tests 74, 75, 84; the main menu's skyline scrolls as in the game since test 86; the "new" marks, the dialog kinds and the fades are read from the code, and the navigator's voices were logged live, test 87; none of these is in the engine yet), with the game's tones and held-arrow repeat (test 84); a story asks the game's yes/no dialog and plays its first battle (test 76), then after each battle the game's list of what next: the next battle, the same again, the story list or the main menu (test 77 ran a story's first two battles, the next battle, the confirm's いいえ and the story list); as read from the code, a new game opens the first two stories and a chapter's first win of its last battle opens the next (kept in memory: no saves yet), and the list after a battle fades to black over 6 updates; the engine plays the game's movies (`.pmf`, H.264, decoded with OpenH264) where the code plays them: the title's, a story battle's before its match and after a win (which battle plays which is read from the EBOOT, not checked live), and a talk line's `MOVIE_START`; movie 21's decoded frames match ffmpeg's within 3 levels (test 79); the engine shows 29.97 pictures a second, the game's rate (CRI's vsync callback ran at the display's rate, test 87); character select and the other screens are not yet decoded |
| Text font (PGF) | Decoded: the game's one font, `rom/font/ESC_HGPMB.pgf` (a PSP PGF font, outside the CPKs), read by the engine; its glyphs match the game's subtitle ([font-format.md](docs/font-format.md)). The text scale comes from the font's header, as in the game's font library (size / 24 for a row, size / 20 for a vertical column; the font info in RAM confirmed the fields, test 86). The outline (the text in black one screen pixel left, right, up and down) and the menus' text layout follow the game's code (test 81); test 84 compared the menus' texts with captures. A hand card's text is set in one column, its line breaks dropped and, from 14 characters, cut to 13 + "…" (read from the code; not compared with such a card in the game) |

## Docs

- [docs/file-system.md](docs/file-system.md): how the game stores and finds its files (CPK, groups, name lists, the EBOOT file registry).
- [docs/formats.md](docs/formats.md): file types and the formats decoded so far.
- [docs/scene-opcodes.md](docs/scene-opcodes.md): how scenes run, and what every scene command does.
- [docs/model-format.md](docs/model-format.md): models (`#AMO`) and textures (`#AMT`).
- [docs/motion-format.md](docs/motion-format.md): motions (`#AMM`) and CPU skinning.
- [docs/camera-format.md](docs/camera-format.md): camera shots (`#AMC`) and how they are chosen.
- [docs/stage-format.md](docs/stage-format.md): stages (battle backgrounds): parts, layouts, scene presets.
- [docs/engine.md](docs/engine.md): the Kamimashita Engine, the native reimplementation (so far a scene viewer that can also play a battle).
- [docs/sprite-format.md](docs/sprite-format.md): scene sprites (`#AMA` + `#AMT`): which file a scene shows, the animation format, draw priorities.
- [docs/particles.md](docs/particles.md): particle effects (`#AME`): which effect a scene plays, the emitters, drawables and modifiers.
- [docs/battle-screen.md](docs/battle-screen.md): the battle screen (HUD): its sprite files, the bar, gauges, hand cards and other widgets.
- [docs/font-format.md](docs/font-format.md): the text font (`ESC_HGPMB.pgf`, PSP PGF): layout, glyphs and how text is drawn.
- [docs/lighting.md](docs/lighting.md): how characters are lit (stage ambient colour + shade-map rim pass).
- [docs/audio-format.md](docs/audio-format.md): sound: ADX streams, sound-effect banks, which sound plays when.
- [docs/talk-lines.md](docs/talk-lines.md): talk lines: which scene, voice, lip-sync line and movie each battle line plays.
- [docs/menus.md](docs/menus.md): the game's sequences (screens), the menu manager's pages, the title, the main menu, the button bar, the story list, the dialog box, the story's movies and the list after a story battle.
- [docs/battle-flow.md](docs/battle-flow.md): battles: setups, decks and hands, scene slots, the order of a turn, and the rules.
- [docs/testing.md](docs/testing.md): changing scenes and checking the result in PPSSPP (in its window, or headless where a run must repeat exactly), testing the engine's window, and the numbered test log.
- [docs/open-checks.md](docs/open-checks.md): the full list of what is not yet checked, how to check each item, and the open research questions.
- [docs/release.md](docs/release.md): the first playable release: its scope, the files it needs (the ISO and PPSSPP's decrypted EBOOT dump) and its status.

## Tools

| Script | What it does |
|---|---|
| `tools/scripts/gtoc_dump.py` | Dumps a CPK's GTOC (group table) to JSON |
| `tools/scripts/name_map.py` | Matches the game's name lists to the EBOOT's ID arrays → `id,name` CSV |
| `tools/scripts/sort_files.py` | Hardlinks extracted files into `rom/<original path>` or `_unnamed/<group>/<type>/`, writes `index.csv` |
| `tools/scripts/amb_list.py` | Lists the entries of `#AMB` containers |
| `tools/scripts/scene_dump.py` | Prints `SCENE_*.amb` scenes as named command lists |
| `tools/scripts/amo_export.py` | Exports a model and its textures to OBJ + MTL + PNG, in bind pose or posed by a motion (`--motion`, `--frame`); needs `numpy` and `Pillow` |
| `tools/scripts/ama_dump.py` | Lists a sprite file's animations (node tree, segments, textures) or renders one animation frame to a 480×272 PNG; needs `numpy` and `Pillow` |
| `tools/scripts/amc_dump.py` | Lists a camera file's shots or prints a shot's eye/target/roll/FOV at a frame |
| `tools/scripts/stage_dump.py` | Prints a stage's parts, camera ranges, scene presets and 40 layouts |
| `tools/scripts/scene_patch.py` | Changes one argument of matching scene commands (same file size), for testing |
| `tools/scripts/ppsspp_dbg.py` | Minimal PPSSPP WebSocket-debugger client: screenshots, button presses, raw events |
| `tools/scripts/scene_trace.py` | Logs scene commands as the running game executes them; can change arguments live (`--set`), swap in another scene (`--inject`) and take screenshots |
| `tools/scripts/battle_dump.py` | Prints the battle setups and both decks of a battle (lines, power, cost, text) |
| `tools/scripts/battle_trace.py` | Logs a running battle: scene-slot preloads and plays, card picks, hands and gauges, and (`--draws`) each hand refill with the random state |
| `tools/scripts/scene_state.py` | Prints the running scene player's frame/END state and the characters' motion state |
| `tools/scripts/package.py` | Builds the engine's Windows download, `dist/kamimashita-engine-<version>-windows.zip` ([release.md](docs/release.md)) |
| `tools/scripts/notices.py` | Writes `THIRD-PARTY.txt`: the licence and notice texts of the Rust crates built into the engine, for the download ([release.md](docs/release.md)) |
| `tools/scripts/frame_diff.py` | Compares two folders of rendered frames: the pixels off by more than 8 and the mean difference per frame, and the runs of frames that differ |
| `tools/scripts/start_test.py` | Starts the unzipped engine as a double-click does, on a desktop of its own, and checks that its window draws its first frame and Esc ends it ([testing.md](docs/testing.md)) |
| `tools/ghidra/scripts/DumpAll.java` | Ghidra headless script: decompiles every function to one C file |
| `tools/ghidra/scripts/DecompHandlers.java` | Ghidra headless script: decompiles every entry of a function-pointer table (used for the scene opcodes) |

## Reproducing

The engine needs no extraction: it reads the ISO and PPSSPP's decrypted EBOOT dump directly
([release.md](docs/release.md)). The steps below are for the research scripts.

Requirements: Python 3, the BakeTranslation tool (Python package `hacktools[psp,cli]`),
and for the EBOOT work Ghidra 12.2 with [ghidra-allegrex](https://github.com/kotcrab/ghidra-allegrex).

1. Put the ISO next to BakeTranslation as `bake.iso`, then run `python tool.py extract --iso --cpk`.
2. Decrypt the EBOOT:
   `python -c "from hacktools import psp; psp.decryptBIN('BakeData/extract/PSP_GAME/SYSDIR/EBOOT.BIN', 'EBOOT_dec.BIN')"`
3. `python tools/scripts/gtoc_dump.py BakeData/extract/PSP_GAME/USRDIR/rom/rom.cpk gtoc_rom.json`
4. `python tools/scripts/name_map.py BakeData/extract_CPK/rom EBOOT_dec.BIN names_rom.csv gtoc_rom.json`
5. `python tools/scripts/sort_files.py BakeData/extract_CPK/rom gtoc_rom.json sorted names_rom.csv`

Running Ghidra headless from a packaged Windows app:
set `APPDATA` and `LOCALAPPDATA` to a normal folder first, or its OSGi framework fails
with "The data file must be inside the data dir".

## License

The code and documentation here are under the [MIT License](LICENSE). *Bakemonogatari Portable* and
its data belong to their owners and are not part of this repository.

The engine's Rust dependencies are under their own licenses (`engine/Cargo.toml`). The movies are decoded with the
`openh264` crate (0.9.10, BSD-2-Clause), which builds Cisco's OpenH264 from source into the program. H.264 may be
covered by patents in some countries. The download carries the crates' licence and notice texts in `THIRD-PARTY.txt`.
