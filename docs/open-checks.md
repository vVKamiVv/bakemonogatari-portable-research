# Checks still to do

Things the engine does, or the docs claim, that have not been checked yet, or not fully. This is the full list. Each
item names the test that left it open ([testing.md](testing.md)), or how it is known so far, and how it could be
checked. An item leaves this list once a test settles it. The open research questions are listed at the end
([Not yet known](#not-yet-known)).

## Sound

- **How the window's sound sounds.** Test 46 recorded what the window handed the sound device (`--sound-tap`)
  through a whole match: no gaps, so no stutter from the device side, but clipping in 204 of 402 seconds, worst
  during the specials. That clipping came from every sound playing at full volume; with test 48's levels the
  `--out` mix clips far less (see "Volume"). Not yet
  checked: how it sounds to a listener at full volume (level, the clipping heard, a short stall when a sound effect
  starts). Check: play a match at full volume and listen.
- **The wide window's mashes, live.** Test 55 saw the sequence tones (24 / 25, 成功 46 / 失敗 47) live; the tone of
  each mash after the wide window's landing press is read from the code (0x17, `FUN_00069f44` in `FUN_00030efc`),
  but test 55's tone breakpoint gave nothing in that run. Check: test 53's logging with the tone breakpoint alone and
  ○ sent during the wide window after its landing press.
- **成功 / 失敗 near a scene's end.** Both show and sound 15 frames after a combo's buttons are decided. When that
  falls past the scene's end (a sequence decided less than 15 frames before it, or missed at the end), the engine
  drops them with the scene; whether the game carries them into the next scene is not yet known. Check: in the
  test PPSSPP, enter a combo's last button in its scene's last frames and watch the next scene.
- **Volume.** The pan is settled: every sound plays centred, in the game and the engine (test 49). Test 48 measured the game's levels and the engine now plays them: stereo ADX at full level,
  mono ADX at −3 dB a side, every bank's tones at word 8 / 8192, the character banks included (tests 48–52;
  [audio-format.md](audio-format.md#levels)). Still open: the volume options, all three taken at their default,
  100. Check: set an option lower, record, and fit.
- **Which voice file a line plays.** The engine plays voice category 0 entry +0x6E of the line; 3,970 of the 3,981
  voiced lines name a file in the speaker's own folder (read from the line files). No call to `FUN_00010be4` was
  seen during battle lines, so how the game reaches the file is not yet checked live
  ([talk-lines.md](talk-lines.md#checked), [audio-format.md](audio-format.md#how-the-game-plays-sound)). Check: fit
  the line's file to a `DumpAudio` recording, as test 48 fitted 11 voice files; KYM's lines 43–52 and TUB's line
  43, which name another character's file, are the ones that tell.
- **The cursor's tone, live.** The window plays tone 0 on each cursor move (`FUN_00078278`, read from the code;
  found in the window's tap in test 54). Test 53's live match sent no cursor keys. Check: test 53's breakpoint on
  `FUN_00006c4c` with ← and → sent at side 0's choice.
- **The PS-ADPCM rounding.** The engine rounds a tone's prediction as (h1 · k1 + h2 · k2 + 32) >> 6; ffmpeg's
  decode differs from it by up to 60. Which rounding the PSP's SPU uses is not yet known
  ([audio-format.md](audio-format.md)). Check: not yet planned.

## Start screen and match end

- **The sounds stopping on leaving a match.** Test 44 ran at volume 0, so the BGM and voices stopping when Z or
  Esc goes back to the start screen were not heard. Check: play to a match's end at full volume, press Z, listen.
- **Leaving a match during a press scene.** Test 45 left matches during their first scenes and started new ones;
  leaving while a timed press or a combo's buttons wait is not yet tried.
- **A double-click start.** Test 47 started the unzipped program as a double-click does (no options, its own
  folder, Explorer's environment) on a desktop of its own and without a console window: it showed the start screen
  and Esc ended it with exit code 0. Since test 74 the program opens on the game's title instead; a double-click
  start was not run again. Not covered: the console window a real double-click opens (on the test machine
  Windows hands it to Windows Terminal, test 47), and whether the program's window then takes focus. Check:
  double-click the unzipped program with the two files beside it.

## The window

- **The window since test 58.** The last `--window` run in the log is test 58 (2026-12-04). Since then the window
  gained the race's start, result and wrong-key tone (tests 69–71), the counter line and side 0's outcome line
  (test 71), and the end of a press scene 2 frames after a key decides the press (test 73, commit 69dbfd2). These
  were checked with `--out` renders and logs and unit tests only; the `--window` build was not run after the last
  change. Check: test 40's scripted window run (`--battle 0:0 --seed 1 --background`), with a narrow press sent
  early and a wrong key in a wide window, as test 73 sent them in the game.
- **Wrong keys in the window.** A wrong sequence button (tone 25) was not reached in test 40's run (unit test
  `prompts`), and a race's wrong key (0x19) is checked by a unit test only (test 71). Check: test 54's tap
  (`--sound-tap`) with a wrong key sent during a combo's sequence and during a race.
- **`--window` on a single scene.** Test 40 played a whole match in the window; `--window` with `--scene` or
  `--line` is not yet tested ([engine.md](engine.md#not-done-yet)). Check: run one scene with `--window` and watch
  it to its end.
- **The other crates' notices in the download.** The release zip ships the project's LICENSE and OpenH264's notice
  (`engine/LICENSE-OpenH264.txt`), not the notices of the other Rust crates built into the program (wgpu, winit,
  image and the rest, mostly MIT or Apache-2.0, which ask for their notice in a binary too). Check: list them with a
  tool such as `cargo about` and ship the result in the zip.

## Battle rules

- **Before the first round.** Which phase runs before the rounds (a story or extra battle's movie, a free battle's
  intro of three talk lines with the stage's ambience) is read from the code only
  ([battle-flow.md](battle-flow.md#before-the-first-round)); the engine has no free battles, and plays a story
  battle's movie before its match in the window ([menus.md](menus.md#story-movies)), not in `--battle --out`. Check: start a free battle and a story battle in the test PPSSPP and log `FUN_00037eac` and
  `FUN_0007a784`.
- **A CPU's press scene ending early.** Test 73 saw side 0's press scenes end 2 frames after a key decided the
  press. The engine also ends a CPU's press scene 2 frames after a landed narrow press's frame, and plays it whole
  after a CPU's miss (a failed roll leaves the widget undecided, `FUN_00030efc`); the CPU's side is read from the
  code only. Check: in the test PPSSPP, break on `FUN_00030efc`
  for the CPU's press widget during its special and log when the next press's widget starts.
- **The combo percent.** A combo line pushes int(int(strength × against% / 100) × combo% / 100) × the type factor
  (read from the code). Test 25's live combo had 100 in both percent columns of all 3 lines, so the combo% step is
  not yet tested ([battle-flow.md](battle-flow.md#checked)). Check: in the test PPSSPP, play a combo
  whose line has another combo percent (written into the talk database in RAM if no line file has one) and fit the
  push.
- **The cut-in card's gauge threshold.** A card is playable as a cut-in only with line +0x1F set and a gauge at or
  above its +0x1A (`FUN_0004b3b0`, read from the code). Test 57's live cut-in (TUB's line 52, +0x1A = 750) came at
  a gauge of 783, which fits, but a CPU holding a cut-in card below its threshold was not watched. Check: in the
  test PPSSPP, hold TUB's gauge under 750 with line 52 in its hand and log its choices through KYM's cards.
- **L and R.** Input codes 14 and 15 are taken as L and R, since 16 also counts when both are held; which is which
  is not checked ([battle-flow.md](battle-flow.md#specials)). Check: in the test PPSSPP, hold L alone during a
  press and read the code `FUN_00030efc` gets.
- **Side 0's line after a race.** The line for the race's outcome (slots 31–38) is read from the code
  (`FUN_00036b3c`, `FUN_00036abc`) and drawn by the engine (test 71); test 72 saw the special go on to press 2
  after each won race, but which line played was not logged. Check: test 72's set-up with a breakpoint on
  `FUN_00036b3c` logging the slot.

## Battle screen

- **Side 0's matchup banner.** The engine draws it from the card's scene start (its icon from frame 10); the game
  starts it 10 frames after the choice ends (`FUN_00077b08`, read from the code). How that falls against the
  scene's start is not yet compared, and test 36 compared only side 1's banner with a game frame
  ([battle-screen.md](battle-screen.md#hand-cards-id13711)). Check: screenshots of side 0's card scene in the test
  PPSSPP, as test 30 took them, compared with `--battle 0:0 --out` at the same scene frames.
- **The banners' frames.** The banner parts' fades over time are not compared (test 36), and when the banners are
  hidden is not yet known. Check: screenshots every few frames through a card scene, as test 37 took them.
- **The bar-tip icon's state anims.** The engine draws anim 1 in every state; the anims for a push, a special, a
  full gauge and the match's end are read from the code and not yet checked (test 30;
  [battle-screen.md](battle-screen.md#bar)). Check: screenshots of the icon after a push and with a full gauge.
- **The gauges' steps.** Each gauge steps 10 a frame towards its value (`hud::Shown`); test 35 read only the
  gauges' stored values. Check: poll the gauge widget's shown value, as test 35 polled the bar widget's.
- **The round title's other cards.** Test 34 compared the 壹試合目 card only; the 開始 card (anim 4) that follows
  and rounds 2 and 3 are not compared. The free battle's × intro cannot be reached: none of the 28 setups is a
  free battle. Check: screenshots at round 2's start compared with `--out`.
- **The combo counter's play-in and side 1.** The digits' 20-frame play-in is not compared frame by frame, and side
  1's counter, drawn 300 pixels to the right, is checked by eye in the engine only (test 37). Check: screenshots
  during a CPU combo (seen live in test 66) compared with `--out`.
- **Name plates in other battles.** Test 38 saw the plates stay hidden in the tutorial only (the code path is the
  same). Check: test 38's polling with another CPU swapped in, as in test 68.
- **The race's frames.** The race's start, prompts, markers and result are drawn on test 69's frames and from the
  code, not compared with a game frame (tests 70, 71). Check: screenshots of a race in the test PPSSPP (test 65's
  set-up) compared with `--battle 0:0 --seed 1 --out` frames 3385–3693.
- **The hit flash at a press scene's early end.** The engine ends a press scene 2 frames after a key decides it
  (`hud::Prompt::ends`, test 73). A landed press's hit (anim 19) and its 3-frame flash (`FUN_0007276c`) start on
  that frame; whether the engine cuts them or carries them into the next scene as the game does is not checked.
  Test 39 could not see anim 19 (the scene turns white there). Check: test 73's breakpoint on `FUN_00030efc` with
  screenshots on the 2–4 frames after a landed narrow press, compared with `--out`.
- **割込's tone frame.** The engine plays 0x1A as the cut-in card's scene starts, about a frame after the game's
  cut frame (read from the code); test 57 saw the tone in a log sampled every 1.5 s. Check: test 53's breakpoint on
  `FUN_00006c4c` with the scene player's frame read, as test 55 read it.

## Font

- **The outline's width.** The engine draws the subtitle's and card text's outline one font pixel wide; the game's
  width is not compared (tests 31, 32). Check: compare the outline's pixels in test 30's shots at the scale fitted
  in test 31.
- **Subtitle pages.** Texts of more than two rows show in pages of two rows, each for line +0x0A frames and one
  more (`FUN_0006d92c`, `FUN_000214b0`; read from the code). Test 33 compared one two-row page; texts of three or
  more rows and the page timing are not compared. Check: screenshots through a line with a longer text (+0x0A
  60–270) in the test PPSSPP, timing the page change.
- **A card text with line breaks.** The engine sets one column per row, right to left, `LINE_PITCH` (31.2 font
  pixels) apart; how the game sets it is not yet known ([font-format.md](font-format.md#vertical-text)). Check: a
  screenshot of a hand card whose text has a line break, compared as in test 32.
- **Other card texts.** Test 32 compared one front card's text. Other cards' texts while the hand turns, texts
  longer than the card, and the window's card text (seen in test 40's screenshots) are not compared with a game
  frame. Check: screenshots as in test 30 with the cursor moved, compared with the window's.

## Scenes and sprites

- **KYM's 變態 cut-in, frame by frame.** `--scene KYM:71` holds the sprite for frames 0–44 and plays it from 45, and
  `ama_dump.py` draws animation 0 like a game frame (test 29); not yet compared frame by frame. Check: capture the
  scene's frames in the test PPSSPP and compare them with `--scene KYM:71`.
- **A sprite's first frame.** The engine shows the animation's first time (class A: a3; class B: 0) on the
  command's frame; whether the game advances the animation before its first draw is not yet known
  ([sprite-format.md](sprite-format.md#not-yet-known)). Check: the frame-by-frame capture above, at the command's
  frame.
- **Sprites at a scene's end.** The engine clears a scene's sprites when the scene ends, also those with no
  duration (a4 = −1); whether the game keeps them is not yet known ([engine.md](engine.md#not-done-yet)). Check:
  watch a scene with a no-duration sprite into the next scene in the test PPSSPP.
- **The random-motion task at a scene's end.** In `--battle --out` the engine ends the `RANDOM_MOTION` task with its
  scene; whether the game keeps it is not yet known ([engine.md](engine.md)). Check: read the task's state on the
  next scene's first frames, as test 27 read its picks.
- **Other menu sprites.** The battle screen's menu sprites were checked against the game (test 30); the other menu
  screens' sprites are not yet checked ([sprite-format.md](sprite-format.md)). Check: draw a menu `.ama` with
  `ama_dump.py` and compare it with a screenshot of its screen, as test 30 did.
- **`CHAR_SET_ROT_EX`'s Euler order.** The engine turns Y·X·Z; only 5 of the 334 commands turn about more than one
  axis, so the order is assumed ([engine.md](engine.md#not-done-yet)). Check: read the character's world matrix in
  RAM after one of those 5 commands, as the 2026-12-02 checks read world matrices.
- **`CHAR_ROTATE_EX`'s space.** The engine turns in the character's own space (assumed). Check: the same world
  matrix read after a `CHAR_ROTATE_EX`.
- **Random presets after the first.** A battle's first random preset is preset 0 and later ones are random among
  the first 40 ([stage-format.md](stage-format.md#scene-presets-stage_stage_scenebin-44-bytes-each)); the engine's
  later picks are assumed. Check: not yet planned.
- **The order of a frame's interpolations and commands.** Assumed by the engine. Check: not yet planned.
- **HAV's 11 presets.** `RANDOM_MOTION` sets its row's preset (71) without a modulo; HAV has only 11 presets and the
  engine takes the preset modulo the count. What the game does is not yet known
  ([stage-format.md](stage-format.md#scene-presets-stage_stage_scenebin-44-bytes-each)). Check: not yet planned.
- **The opcodes not A/B-tested.** 04, 0D, 0F, 1B, 22, 25, 2D, 30, 32, 3D, 3F, 42 and 44 ran with the files'
  arguments, but their effects were not changed and compared ([scene-opcodes.md](scene-opcodes.md#not-yet-verified)).
  Check: change an argument in the test ISO and compare, as for the ✓ opcodes.
- **`FACE_SET`'s parts 3 and 4.** The code sets the left and right hand; not seen in the game
  ([scene-opcodes.md](scene-opcodes.md#not-yet-verified)). Check: not yet planned.
- **Both characters at a scene's start.** The engine shows both characters at every scene's start and resets
  their faces, as a scene object that becomes active does (`FUN_0004edf0`: `FUN_000289cc` shows them,
  `FUN_0005c33c` resets the face parts; read); it leaves them where they stood, where the game also puts them back in
  their formation slots (`FUN_0005c33c`) and resets a costume part (`FUN_00027dd4`). In
  `--battle 0:0 --seed 1 --out --frames 2000` showing both changed only KYM's line 151, its first 50 frames (her
  figure at the bottom of the ceiling shot), and the face reset 290 more frames: TUB's line 49 from its frame 50,
  and all of KYM's lines 63 and 56 (in line 63 KYM's right hand goes back to pattern 0; test 78). Not compared with
  the game. Check: capture KYM's lines 151 and 63 of that match in the test PPSSPP.
- **Lip-sync at frame 70.** The engine's mouth equals the game's at 92 of 93 frames of scene 52; at frame 70 the
  game showed the previous entry's value, probably read before that frame's lip update (not checked;
  [model-format.md](model-format.md#lip-sync)). Check: not yet planned.

## Menus

- **START on the title.** The engine takes Enter as START on the title page. That the game wants START there is read
  from the screen's "press START button" and from the handler's vtable slot (0x1AC, `FUN_000a788c`); the input code
  that maps buttons to the page's slots is not yet found. Check: in the test PPSSPP, press ○ on the title, then
  START, and see which one opens the choices.
- **The menus' update rate.** The engine steps the title, the main menu and the story list 30 times a second, read from the code:
  the game's frame rate is the float at `DAT_001682f0` + 4, set to 30.0 (`FUN_00002f1c`), and the title's idle time
  is that rate × 60, so 60 seconds (`FUN_0001ebec`); scene frames run 30 a second (seen live,
  [scene-opcodes.md](scene-opcodes.md)). Not measured for the menus.
  Check: in the test PPSSPP, log the title page's anim 1 frame against the emulator's frame count over a few
  seconds.
- **The menus' tones.** The title, the main menu and the story list play `es_s_sys` tones (`FUN_00006c4c(DAT_00174fb8, 0, id)`,
  read). Tests 74–76 ran with `--background`, so none was heard, and none was compared with the game's. Check: the
  window run with sound and test 53's breakpoint on `FUN_00006c4c` on the game's title, main menu and story list.
- **The end of a played-once animation.** A page's animation played to its own end (the title's START flash, anim
  2) ends, in the engine, at its root node's first segment's length (`sprite::Ama::len`). The game asks the
  animation (`FUN_0002bdf0` → `FUN_000f2f78` == 0xFF), not yet read. Check: read `FUN_000f2f78`, or time the flash
  live.
- **The title's choices against the game.** Test 74 compared the engine's title with a capture of the game's
  "press START button" screen (the logo within about 1 level). The choices, the cursor bar's place on each choice
  and the bar's 200–210 exit were not compared with the game (no capture of them). Check: capture the game's title
  after START, with the cursor on each choice, and compare with the engine's.
- **Centred text placement.** The main menu's descriptions, the story list's and the dialog's texts are drawn by
  one rule fitted to captures (`text_block`: rows left-aligned in a block centred on the anchor, 1.5 × size apart).
  It puts the story list's one-row description within 1 pixel, but two-row texts about 3–4 pixels high (the dialog's
  message, test 76; the main menu's descriptions now sit 3.5 pixels above test 74's fit). The code's alignment value
  (2, `FUN_00021860` / `FUN_00021890`) and layout are not yet read; the main menu's second row starts about 7 pixels
  right of the game's and the game's glyphs are a little bolder and closer. Check: read `FUN_00021628`'s layout.
- **The main menu against the game, beyond two captures.** Test 74 compared the idle main menu and the opened
  シングルモード with captures. Not compared: the intro (frames 0–11), the cursor bar on other items, the closing
  and leaving animations, and the description of each item. Check: capture the game's main menu on each item and
  during its transitions.
- **The main menu's input.** ← adds one and → takes one, read from `FUN_0009424c`'s handlers; whether the pad bits
  (`DAT_0023f09c`) are a press or auto-repeat, and what the second source `DAT_0023f0a4` is, are not yet known.
  Check: hold ← in the test PPSSPP and watch the cursor.
- **The main menu's music.** The sequence calls `FUN_0009744c(0)` as the page opens, probably a BGM; the engine
  plays none on the title or main menu. Check: break on it and log what starts.
- **A held frame stays still.** Play mode 2 (hold) is taken to keep the animation on its frame, and mode 3 with
  −1 to play it from its own start, read from `FUN_00093750`'s callers; the stepping function `FUN_0002b400` is not
  yet read, so whether a held animation's frame still advances is not known. The engine never advances it. Check:
  read `FUN_0002b400`, or watch an item held on frame 20 in the game's main menu for a second.
- **The story list's buttons.** → and ← on the story list are vtable slots +0x164 and +0x174, and △ is +0x17C:
  read from the PSP's pad bit order and the button bar's 暦語録選択, not seen live (only ↑ +0x15C and ↓ +0x16C are
  known from the title). Check: in the test PPSSPP, press ← on the story list and see the cursor move left.
- **The story list beyond one capture.** Test 75 compared the idle list on the tutorial only, with a save that had
  two stories open. Not compared: the intro, moving (the animals and skylines going out and in), leaving, the other
  stories' cursor bar places and descriptions, the "new" marks and rank stamps. Check: capture the game's story list
  on each story and during a move, with a save that opens more stories.
- **The story list's first idle frame and early input.** The engine holds the titles on 120 / 20 in the same step
  that applies the idle table; the game applies the table in `FUN_000a5d24` and holds them from the next
  `FUN_000a5ec8`, so one frame may differ. The engine also refuses ○ and ✕ during the intro, where the game's
  handlers check only +0x80; whether the manager passes input then is not read. Check: read the page manager's
  state 3 → 4 step (`FUN_00094bb8`'s update), or press ○ during the intro in the test PPSSPP.
- **The stories without a save.** The engine opens all six stories and marks none new or ranked (no saves). Which
  stories a new game opens (`FUN_000c6e78`) is not yet read. Check: read `FUN_000c6e78` and `FUN_000c6a7c`, or open
  the story list in the test PPSSPP right after the tutorial.
- **The tutorial from はじめから.** The engine plays it as the story list's chapter 0 (test 79): its movie, then the
  match, then the list after a story battle, and Esc goes back to the story list. The game goes to sequence 24 with
  its own scene and dialogs ([menus.md](menus.md#sequences)); what follows the tutorial there is not yet read. Check:
  play はじめから to the tutorial's end in the test PPSSPP.
- **The story's movies.** A story battle starts with its movie and ends with another, and a chapter's last battle
  with a third (55 movies in `exrom.cpk`, [menus.md](menus.md#story-movies)). The engine plays them (test 79): the
  title's before the title page, a story battle's before its match (again on a retry), and after a win the battle's
  own and then the chapter's end, both before the list. Which movie plays where is read from the code and the
  archive's file pairs; when they play, whether a retry plays the movie again, the order of the after-win movies and
  the list, and what happens to the BGM around a movie (the engine stops every sound) are not checked live. Test 79
  compared the decoded frames with ffmpeg's (within 3 levels), not with the PSP's own picture. はい's tone 4
  may be cut short when the match's BGM starts about 18 frames later (the dialog's close table, then the page's leave
  table; `Output::stop`), as on the title's はじめから. Check: log `FUN_0007a784`'s arguments through a story battle
  in the test PPSSPP, and listen to the story's はい with sound on.
- **The list after a story battle against the game.** The engine draws it (dialog kind 9) from the decoded anchors
  and the shared tables, over the battle's last frame with the "!" icon and the bar's ○ 決定 only; none of it was
  compared with a capture. Test 77 ran it after two won battles: 次へ, the main menu's confirm answered いいえ, and
  the story list's confirm answered はい. Not run: the list after a loss (再戦する, the same battle again) and the
  main menu's はい; both are covered by the unit test `decide_after_battle` only. The game shows its result screens
  first, which the engine does not (its 勝利 / 敗北 stands in, and shows faintly through the list's box, test 77),
  and fades out before the next sequence (`FUN_00097270(0.2, 1)`), not done. Check: capture the game's list after a
  won and a lost story battle, and the screens before it; lose a story battle in the engine and take 再戦する.
- **✕ on the list after a story battle.** The game closes the list on ✕ too (`FUN_0008ad68` refuses only kinds 0
  and 2), and `FUN_00047ac4` then reads the cursor's row without a check seen, so ✕ may act as ○; the engine ignores
  ✕ there. Check: press ✕ on the list in the test PPSSPP.
- **The end of a chapter.** A win in a chapter's battle 3 or in the tutorial goes to the main menu whatever the row
  (`FUN_00047df8`; read, not run: test 77 played battles 0 and 1 only). The engine takes the same path; what the
  game shows before (an ending scene, a rank) is not yet read. Check: win a chapter's last battle in the test PPSSPP.
- **The player's deck in chapters 1–5.** Sequence 21 takes side 0's deck from the save there (`FUN_0002ece0`); the
  engine, with no saves, gives the new game's deck for that character. Check: compare once saves are read.
- **The dialog box against the game.** Test 76 compared one frame of the story's dialog, on いいえ, with a capture.
  Not compared: its opening and closing, the cursor on はい, the main menu's quit dialog. The engine closes the box
  as soon as it is answered (the game when the sequence calls vt+0x1D4, not read). It draws its texts at full
  strength from the start of the open table (`FUN_0008e120` draws them from state 2, the open table); whether the
  game fades them in is not yet read. The voice 0x3A of the quit dialog is not played. Check:
  capture the game's dialogs opening, on はい, and closing.
- **The button bar's text.** The labels are right- and bottom-aligned on y 270, read as alignment 1; each label's
  width is its texture's less the 2-pixel pad on each side, fitted to two captures (test 75), not read from the text
  object (+0x10 × 0x108 + 0x2C). The engine draws the bar on the main menu and the story list whenever they show;
  the game hides it while the main menu's movie object is in state 5, and its show / hide animation (states 2–5 of
  `FUN_000961e4`'s table) is not drawn. Check: compare more pages' bars, and read `FUN_00021628`'s layout.

## Not yet known

Open research questions, one line each; the details are in each document's own section.

- The battle's end after a match's last round (state 0x14, test 66) and what plays between rounds: the engine's
  result screen is its own ([battle-flow.md](battle-flow.md#the-round), [engine.md](engine.md#not-done-yet)).
- The movie player (`DAT_00175328`, a CCSofdecManager at draw priority 11, `FUN_0000fbcc`; its draw `FUN_0000ff10`
  draws only while a movie plays, read): what `FUN_000100d0`, `FUN_0001025c` and `FUN_00010144` do, and how it keeps
  a movie in step with its separate `.adx` sound (the engine starts both together and shows frames by the clock); what `FUN_00047554` plays movie 1 for; whether the word that picks the movie after a story
  battle (`FUN_00041e80`) means a win; and the page `FUN_00098bd4`, which starts any movie
  ([menus.md](menus.md#story-movies)).
- The main menu's "new" marks' tests (`FUN_000a676c`, `FUN_00091b44`); which file each navigator voice id plays
  (`FUN_000ca10c`) ([menus.md](menus.md#the-main-menu-page-2)).
- The dialog box's other 11 kinds (+0x80; kinds 4 and 9 are read, kind 8's anchors too) and the fifth word of its
  table rows ([menus.md](menus.md#the-dialog-box-page-22)).
- What the battle end does after ✕ on its list, and the result screens before the list (states before 0xF of the
  battle's end, `FUN_00046dd0` and the functions near it) ([menus.md](menus.md#after-a-story-battle)).
- The story list's navigator voice (vt+0x9C with 0x66 + the story) and the stories' progress and rank words
  (`DAT_00176320` + 0x20 and + 0x38) ([menus.md](menus.md#the-story-list-page-13)).
- What the word at `DAT_00176320` + 8 holds: when it is set, sequence 24 (the first tutorial) goes straight on to
  the main menu (`FUN_00014c68`) ([menus.md](menus.md#sequences)).
- The game's menus past the story list, the story's order and saves (`SDGAME.BIN` is encrypted) ([release.md](release.md#scope),
  [battle-flow.md](battle-flow.md#not-yet-known)).
- Movies (`.pmf`): the engine plays the 55 in `exrom.cpk` ([menus.md](menus.md#story-movies)) and a talk line's
  `MOVIE_START` (test 79). Not done: `MOVIE_START` also hides the stage (`FUN_0002c4b0`), and what shows it again is
  not yet known ([scene-opcodes.md](scene-opcodes.md#sound)); the engine leaves the stage shown, which the movie covers
  while it plays.
- Particles (`.ame`, the `PARTICLE_*` opcodes): not decoded ([formats.md](formats.md#file-types)).
- The 343 bytes after the EBOOT in PPSSPP's dump ([release.md](release.md#the-decrypted-eboot)).
- Sound: ambience, other modes' BGM, the tones' other words, the missing tones of test 52, where the −3 dB is
  applied, the options below 100 ([audio-format.md](audio-format.md#not-yet-known)); and a sound at about
  108–115 s of test 51's recording that fits no bank ([testing.md](testing.md), test 51).
- Battle rules: the event recorder, the deck editor, the system lines, the result screen's numbers, setup words
  4–6 ([battle-flow.md](battle-flow.md#not-yet-known)).
- Battle screen: the rock-paper-scissors widget, the text size's scale, when the banners hide
  ([battle-screen.md](battle-screen.md#not-yet-known)).
- The font: one size rule for the subtitle (size / 24) and the card text (13 / 20)
  ([font-format.md](font-format.md#drawing)).
- Cameras: the unnamed files, the second camera object, the random motion's last-shot flag, the exact view matrix
  ([camera-format.md](camera-format.md#not-yet-known)).
- Lighting: the shade-map pass's texture function, which record of a stage's pair is used, the wall about 7 %
  brighter at frames 71–120 ([lighting.md](lighting.md#not-yet-known)).
- Models: material bits, texture flags, `VOICE_START_TABLE`'s table for side 1's voice
  ([model-format.md](model-format.md#not-yet-known)).
- Motions: the node mapping array, header words, the `.bsk` fields ([motion-format.md](motion-format.md#not-yet-known)).
- Sprites: the event track, blend modes 0 and 3, class B's meter, rows 1–5 of ID08077 and ID08080
  ([sprite-format.md](sprite-format.md#not-yet-known)).
- Stages: modes 1 and 2, the last word of `stage_data` ([stage-format.md](stage-format.md#not-yet-known)).
- Talk lines: the reaction tables and the other line fields ([talk-lines.md](talk-lines.md#not-yet-known)).
- `RANDOM_MOTION`'s row pick: where player +0x38 / +0x3C come from
  ([scene-opcodes.md](scene-opcodes.md#random_motion-0x39)).
- What the engine does not do yet: [engine.md](engine.md#not-done-yet).
