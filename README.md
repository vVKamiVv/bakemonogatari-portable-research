# Kamimashita Engine

A new engine for the PSP game *Bakemonogatari Portable* (2012). The long-term goal is to play the game directly on a PC,
without an emulator. The notes and tools for understanding how the game works are here too.

> **Work in progress.** This is research, not a finished port, and there is no download yet. The engine can already
> play the story's battles in a window, with sound. It opens on the game's own title, main menu and story list. A
> story chosen there plays its battles one after another, with the game's movies before and after them. Each of these
> battles ends with the game's result page, and then the game's list of what to do next shows. After a story's last
> battle is won, the main menu opens instead of the list. Not in the engine yet: saves, free battles and most of the
> other menus. What the first release has to do: [docs/release.md](docs/release.md). What works so far:
> [Status](#status).

**No game data is in this repository.** You need your own copy of the game as an ISO, one file that holds the whole
game disc. The engine needs no other file. At every start it reads the game from the ISO and decrypts the EBOOT, the
game's program file, by itself ([how](docs/release.md#the-eboot)). So far this has been tested with one ISO, of the
release NPJH50605. The research scripts here need your own copy of the game too.

## Status

"Decoded" means that it is known how the game stores or does something. An "update" is one step of the game, 1/30 of a
second. A "level" is one step of a colour's brightness, from 0 to 255. "Compared" means compared with the game running
in PPSSPP, a PSP emulator. Nothing has been compared with the game on a real PSP yet. Two small details of the engine
follow measurements that others made on a real PSP and published. One is how the numbers in a sound effect are rounded.
The other is how far past the screen's edge a triangle of the picture may reach before the PSP leaves it out.

| Area | State |
|---|---|
| Archives (`rom.cpk`, `exrom.cpk`) | Decoded. These two files on the disc hold the game's data ([file-system.md](docs/file-system.md#cpk-archives-cri-middleware)). The engine reads them straight from the ISO. What it reads from `rom.cpk` is the same, byte for byte, as the files another tool extracts. The research scripts use files extracted with that tool, [AGTTeam/BakeTranslation](https://github.com/AGTTeam/BakeTranslation) |
| File groups (CPK GTOC) | Decoded: every file in `rom.cpk` belongs to one of 17 groups ([file-system.md](docs/file-system.md#groups-gtoc)) |
| Original file names | 12,383 of the 14,314 files in `rom.cpk` have their original name back, from lists in the game itself. The rest have no name anywhere in the game |
| `#AMB` container | Decoded: a file that holds several other files ([formats.md](docs/formats.md#amb-container)) |
| Scene command lists (`SCENE_*.amb`) | Decoded: a scene is a list of timed commands, such as playing a motion or moving the camera. The game knows 70 commands, and its scenes use 35 of them. All 35 were seen running in the game. For 29 of them the effect was confirmed by a test, and for 2 it was only seen. For the other 4 the effect was not compared: 3 play sounds, and 1 hides the stage ([scene-opcodes.md](docs/scene-opcodes.md#checked-in-the-running-game)) |
| Stages (`STAGE_*.amb` + `stage_*.bin`) | Decoded: the 16 stages, their parts, and how a scene sets the view and the fog ([stage-format.md](docs/stage-format.md)). The engine plays the parts' animations with their sounds. It scrolls textures, such as a moving sky. It also turns the stage where a scene asks for it, and turns some parts to face the camera. Scenes on seven of the stages were compared with the game, and the engine's picture is close to it ([testing.md](docs/testing.md#scenes-compared-in-test-100)). The scrolling, the turning and two of the animations, a swing and a moving street, were compared there too. The other nine stages and the animations' sounds have not been compared. Two differences are known, both on the stage with the street (CTY): the street can stand at another point than in the game, and the windows of far houses are whole where the game shows them hatched ([stage-format.md](docs/stage-format.md#checked-in-the-running-game)) |
| Models (`#AMO`) and textures (`#AMT`) | Decoded: shapes, materials, textures, and the faces and hands that can be swapped ([model-format.md](docs/model-format.md)). Exported characters and the classroom look as they do in the game. Some surfaces show from the front only. The engine hides their backs as the game does; the effect of this alone was compared on the classroom stage only |
| Motions and CPU skinning | Decoded: how a character's bones move, and how the body follows them. With the game paused, all 4,049 points of Hanekawa's body matched the game's to within 0.000005 ([motion-format.md](docs/motion-format.md#checked)). A few motions also play a sound or swap a part of the model; the engine does not do this yet |
| Kamimashita Engine (`engine/`) | The new engine, written in Rust ([engine.md](docs/engine.md)). It draws the stages, the moving characters, the scenes' cameras, 2D pictures, particle effects and the battle screen. It plays battles in a window, from the game's title, main menu and story list. In a match, ←/→ move over the hand's cards; Z plays a card, X starts a combo and C starts a special. More keys answer the button prompts ([all keys](engine/README.txt)). In battles and menus, a key acts 2/30 s after it is pressed, as in the game. The engine can also write a battle, a single scene, a movie or the menus to image files, with a sound file for all but the menus. For testing, it can play a match or the menus from a list of button presses and save one picture for each update. The same list then gives the same pictures every time. Limits keep a damaged game file from filling the memory or running without end. Whole matches ran in the window with key presses sent by a script. One won match was also played from a list of button presses, on to its result page. 96 unit tests (small automatic checks of the code) pass ([engine.md](docs/engine.md#structure)) |
| Scene interpreter (`engine/src/scene.rs`) | Plays all 35 commands that the game's scenes use: where the characters stand and look, how they move, what the camera shows and which sounds play. The pictures of 46 scenes were compared with the game, about 25 to 30 for each scene, without the battle screen. In 45 of the scenes, a typical picture is 1 to 6 levels off on average. In the other one it is 8, because its streaks of light appear at random places ([testing.md](docs/testing.md#scenes-compared-in-test-100)). A new scene starts as in the game: both characters stand in their usual places, and a character without a new motion keeps its last pose. In a battle the engine follows the game's own timing ([engine.md](docs/engine.md#a-matchs-timing)). A scene lasts until its voices or its movie are over, or for a set length. Then comes the game's wait, for example 3 updates before the next line of the same turn. The picture keeps moving during the wait. Of 12 lines compared with a log of the game, 10 ended on the same update as in the game and 2 ended one update early. Some scenes pick a motion, a shot or a view of the stage at random. The engine uses its own random numbers for this, so its pick can differ from the game's |
| Character lighting | Decoded and in the engine: the colour that a stage's light gives the characters, the light along their edges, and the shadow that their hair throws on the face ([lighting.md](docs/lighting.md)). Hanekawa's colours match the game within a few levels. In the 46 compared scenes, on seven of the 16 stages, the characters look close to the game's. One difference is known: in one scene, the hair's shadow on Araragi's face is a little smaller and smoother than in the game. The cause is not yet known ([lighting.md](docs/lighting.md#hair-shadows)) |
| Cameras (`.amc`) | Decoded: where the camera stands and looks, its tilt and its zoom. In parts of three scenes, the engine's camera was compared with the one logged in the game. It matched to within 0.0008 on every update compared ([camera-format.md](docs/camera-format.md#the-view)). Cameras placed on a character's bone, for a close-up of an eye for example, are in the engine too. In five scenes such a camera was compared at the moment it starts, and it matched to within 0.0001. In a sixth scene the camera moves to the bone and then follows it; there it matched to within 0.004 ([scene-opcodes.md](docs/scene-opcodes.md#camera)) |
| Faces and motion cross-fades | In the engine: the swapped faces and hands, lips that move with the voice, pupils that turn up, down or to a side, and the smooth change from one motion to the next. During one such change, Hanekawa's body matched the game's to within 0.000006 on every frame checked ([motion-format.md](docs/motion-format.md#cross-fades)). Her mouth matched on 92 of 93 frames ([model-format.md](docs/model-format.md#lip-sync)). The pupils match the game in the scenes checked ([model-format.md](docs/model-format.md#the-pupils-look_at)). Faces that a scene picks by character match in the four scenes checked |
| Talk lines | Decoded: the 4,255 lines that the characters can say, in 11 files. Each line names its text, scene, voice, lip movement and movie. This was checked in the game's tutorial ([talk-lines.md](docs/talk-lines.md)). The engine plays a single line with `--line`. In 12 lines the listener reacts in a scene of its own, and the engine plays that scene too. One of these lines was compared with the game, and its picture matches. How a battle chooses lines: [battle-flow.md](docs/battle-flow.md) |
| Battle flow | Decoded: the decks, the hands, the order of a turn and the rules, with the type matchup, the gauge, combos, specials, counters and bonus rules ([battle-flow.md](docs/battle-flow.md)). In one battle logged in the game, the formula for the bar gave the right result for all 20 exchanges. The engine plays the 21 story battles and the 4 other battles as best-of-three matches. The tutorial plays as a normal battle, without its lessons. Between two scenes the engine waits as long as the game did in the logs. At a round's end the loser says a line and the round card shows, as in the game. The computer can interrupt the player's card, counter the player's special and answer a missed button press. The player cannot do any of this to the computer yet. Also not in the engine: the come-from-behind win (一発逆転), the offer to save a replay, the winner's line and the characters' other costumes. After a match, the engine shows a result text of its own. When the match is part of a story, the game's result pages follow. A match from the engine's own battle list ends with the text ([engine.md](docs/engine.md#not-done-yet)) |
| Sound | Decoded: the voices, the music, the stages' background sound and the sound effects ([audio-format.md](docs/audio-format.md)). The engine plays the scenes' voices, the listener's spoken replies and the sound effects, and the sounds of the battle screen, the button prompts, the menus and the stage parts. It plays the music of the battles, the menus and a match's end, and the movies' sound. In the menus and on the result pages it also plays the voices of the characters who comment on them. The battle music fades out at a round's end and starts again in the next round. Each sound plays at the volume measured in the game, but loud passages still distort. Not in the engine: each character's own music during a special, the volume options and the background sound (only free battles have it). Of the 46 scenes compared with the game, only the pictures were compared, not the sounds. How it all sounds to the ear has not been tested yet ([open-checks.md](docs/open-checks.md#sound)) |
| Sprites and effects | Decoded: the 151 animated 2D pictures that scenes show over or under the 3D view ([sprite-format.md](docs/sprite-format.md)), and the 12 particle effect files, for streaks or a "?" for example ([particles.md](docs/particles.md)). The engine draws both. The 46 compared scenes show only some of the 151 pictures, so most of them have not been compared. One of them, a full-screen cut-in, was compared from start to end and is at most 2 levels off on average. Eleven of the 12 particle effects were compared, and they look as in the game. Most of their particles appear at random places, so these differ each time. The last effect, a smaller "?", has not been compared |
| Battle screen | Decoded ([battle-screen.md](docs/battle-screen.md)). The engine draws the bar that shows who is ahead, both gauges, the player's hand, the type matchup, the combo count, the button prompts, the subtitles, the round titles and the round card. All of these were compared with pictures of the running game, most of them update by update. As in the game, a strong card shakes the bar, and a full gauge shows a △ when the player can start a special. As in the game, the player has 5 seconds to choose a card; after that, the front card is played. The engine judges the button presses by the game's rules. In the game, the player's hand stays on screen during the computer's card; the engine hides it. A few small points are still open ([open-checks.md](docs/open-checks.md#battle-screen)) |
| Menus | Known: the list of the game's 25 screens, and how the menus that the engine has are built ([menus.md](docs/menus.md)). From the game's own files, the engine draws the logo page, the title, the main menu, the story list, the yes/no questions, the result pages and the list of what to do after a story battle. The title, the main menu, the story list and the questions were compared with game captures update by update, and almost all of them fit. The game's movies play at the title, around the story battles and in some talk lines. A new game opens the first two stories. The first win in a story's last battle opens the next story. After each story battle, the result page shows the time the player took to choose cards, the awards, the rank and the doughnuts won. Doughnuts are a reward that the game's player can give to the character Shinobu. After a story's last battle is won, two more pages show the result of the whole story and which story comes next. After the tutorial, only the second of them shows. The compared parts of these pages are in the same place as in the game; the texts of the awards have not been compared. The engine has no saves, so it forgets the opened stories, the ranks and the doughnuts when it closes. The main menu's free battle item (フリー対戦モード) opens a battle list of the engine's own. Not in the engine: saves, the notices of newly opened items, the game's extra page after the tutorial, character select, the deck editor, the main menu's other items and its "new" marks, and the ranks in the story list |
| Save file (`SDGAME.BIN`) | Mostly decoded: the story's progress, the ranks, the decks, the options, counts such as battles won, and the titles and items that the player has unlocked ([save-format.md](docs/save-format.md)). What a few of its values are for is not yet known. The PSP encrypts the file, but PPSSPP can be set to save it without encryption ([how](docs/save-format.md#files)). One such file was compared with the game's memory: only the play clock differed, because it had run on. The game also loads such a file in PPSSPP. A real PSP probably refuses it, but this has not been tried. The engine does not read or write saves yet |
| Text font (PGF) | Decoded: the game has one font, and the engine reads it from the ISO ([font-format.md](docs/font-format.md)). The engine sizes and places the subtitles, the card texts and the menus' texts by the game's rules. The compared subtitles, card texts and menu texts lie within about a pixel of the game's, except for one subtitle row that ends 3 pixels too far right. The subtitle's dark edge looks the same by eye; how dark it is has not been measured |

## Docs

- [docs/file-system.md](docs/file-system.md): how the game stores and finds its files (CPK, groups, name lists, the
  EBOOT file registry).
- [docs/formats.md](docs/formats.md): file types and the formats decoded so far.
- [docs/scene-opcodes.md](docs/scene-opcodes.md): how scenes run, and what every scene command does.
- [docs/model-format.md](docs/model-format.md): models (`#AMO`) and textures (`#AMT`).
- [docs/motion-format.md](docs/motion-format.md): motions (`#AMM`) and CPU skinning.
- [docs/camera-format.md](docs/camera-format.md): camera shots (`#AMC`) and how they are chosen.
- [docs/stage-format.md](docs/stage-format.md): stages (battle backgrounds): parts, layouts, scene presets.
- [docs/engine.md](docs/engine.md): the Kamimashita Engine, the native reimplementation. It plays battles, single scenes
  and movies, and has the title, the main menu, the story list and the result pages.
- [docs/sprite-format.md](docs/sprite-format.md): scene sprites (`#AMA` + `#AMT`): which file a scene shows, the
  animation format, draw priorities.
- [docs/particles.md](docs/particles.md): particle effects (`#AME`): which effect a scene plays, the emitters, drawables
  and modifiers.
- [docs/battle-screen.md](docs/battle-screen.md): the battle screen (HUD): its sprite files, the bar, gauges, hand cards
  and other widgets.
- [docs/font-format.md](docs/font-format.md): the text font (`ESC_HGPMB.pgf`, PSP PGF): layout, glyphs and how text is
  drawn.
- [docs/lighting.md](docs/lighting.md): how characters are lit: the stage's light, the light along the edges and the
  hair's shadow on the face.
- [docs/audio-format.md](docs/audio-format.md): sound: ADX streams, sound-effect banks, which sound plays when.
- [docs/talk-lines.md](docs/talk-lines.md): talk lines: which scene, voice, lip-sync line and movie each battle line
  plays.
- [docs/menus.md](docs/menus.md): the game's sequences (screens), the menu manager's pages, the logo, the title, the
  main menu, the button bar, the story list, the dialog box, the story's movies, and the result pages and the list after
  a story battle.
- [docs/battle-flow.md](docs/battle-flow.md): battles: setups, decks and hands, scene slots, the order of a turn, and
  the rules.
- [docs/save-format.md](docs/save-format.md): the save file (`SDGAME.BIN`): when the game saves, the file's layout, the
  play record, the titles and the items.
- [docs/testing.md](docs/testing.md): changing scenes and checking the result in PPSSPP (in its window, or without one
  where a run must repeat exactly), testing the engine's window, the numbered test log, and the scenes compared with the
  game.
- [docs/open-checks.md](docs/open-checks.md): the full list of what is not yet checked, how to check each item, and the
  open research questions.
- [docs/release.md](docs/release.md): the first playable release: its scope, the one file it needs
  (the game's ISO) and its status.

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

The engine does not need these steps: it reads the ISO directly. How to build it with Rust and run it is in
[docs/engine.md](docs/engine.md), and its keys are in [engine/README.txt](engine/README.txt).

The steps below are for the research scripts. They take the game's files out of the ISO and sort them into folders by
their original names.

Requirements: Python 3, the BakeTranslation tool (Python package `hacktools[psp,cli]`),
and for the EBOOT work Ghidra 12.2 with [ghidra-allegrex](https://github.com/kotcrab/ghidra-allegrex).

Run all the commands in the BakeTranslation folder. In steps 3 to 5, replace `REPO` with the path of this repository.

1. Put the ISO into the BakeTranslation folder and name it `bake.iso`. Then run
   `python tool.py extract --iso --cpk`. It writes the game's files to `BakeData`.
2. Decrypt the EBOOT. This writes `EBOOT_dec.BIN`:
   `python -c "from hacktools import psp; psp.decryptBIN('BakeData/extract/PSP_GAME/SYSDIR/EBOOT.BIN', 'EBOOT_dec.BIN')"`
3. Write the file groups to `gtoc_rom.json`:
   `python REPO/tools/scripts/gtoc_dump.py BakeData/extract/PSP_GAME/USRDIR/rom/rom.cpk gtoc_rom.json`
4. Write the files' original names to `names_rom.csv`:
   `python REPO/tools/scripts/name_map.py BakeData/extract_CPK/rom EBOOT_dec.BIN names_rom.csv gtoc_rom.json`
5. Sort the files into the folder `sorted`:
   `python REPO/tools/scripts/sort_files.py BakeData/extract_CPK/rom gtoc_rom.json sorted names_rom.csv`

If Ghidra's command-line mode is started from a packaged Windows app, set `APPDATA` and `LOCALAPPDATA` to a normal
folder first. Otherwise Ghidra stops with "The data file must be inside the data dir".

## License

The code and documentation here are under the [Mozilla Public License 2.0](LICENSE). *Bakemonogatari Portable* and
its data belong to their owners and are not part of this repository.

The engine's Rust dependencies are under their own licenses (`engine/Cargo.toml`). The movies are decoded with the
`openh264` crate (0.9.10, BSD-2-Clause), which builds Cisco's OpenH264 from source into the program. H.264 may be
covered by patents in some countries. The Windows zip that `tools/scripts/package.py` builds carries the crates'
licence and notice texts in `THIRD-PARTY.txt`.
