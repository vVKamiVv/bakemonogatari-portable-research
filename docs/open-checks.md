# Checks still to do

Things the engine does, or the docs claim, that have not been checked yet, or not fully. This is the full list. Each
item names the test that left it open ([testing.md](testing.md)), or how it is known so far, and how it could be
checked. An item leaves this list once a test settles it, or once the code is read and the engine follows it. The
open research questions are listed at the end ([Not yet known](#not-yet-known)).

## Sound

- **How the window's sound sounds.** Test 46 recorded what the window handed the sound device (`--sound-tap`)
  through a whole match: no gaps, so no stutter from the device side, but clipping in 204 of 402 seconds, worst
  during the specials; test 80's tap still has a clipped sample in 223 of 611 seconds. Not yet checked: how it
  sounds to a listener at full volume (level, the clipping heard, a short stall when a sound effect starts). This
  needs a person listening. Check: play a match at full volume and listen.
- **The wide window's mashes, live.** Test 55 saw the sequence tones (24 / 25, 成功 46 / 失敗 47) live; the tone of
  each mash after the wide window's landing press is read from the code (0x17, `FUN_00069f44` in `FUN_00030efc`),
  but test 55's tone breakpoint gave nothing in that run. Check: test 53's logging with the tone breakpoint alone and
  ○ sent during the wide window after its landing press.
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
- **The BGM around movies and menus.** The menus play BGM 1 (`bgm01_efx`, category 29 entry 1; `FUN_0009744c(0)` →
  `FUN_00033c28`), a match's end plays 0x1A after a win or 0x1B after a loss (`FUN_00041534`), and a movie's sound
  replaces the BGM stream (stream 0 of `DAT_00176540`); all read from the code, and the engine plays them so since
  test 80. Test 80's tap has sound after the match's end, not identified as 0x1B. Check: fit the BGM files to a tap
  of the title, the main menu and a match's end.

## Start screen and match end

- **A double-click start, at the desktop.** `start_test.py` starts the unzipped program as a double-click does (no
  options, its own folder, Explorer's environment) on a desktop of its own and without a console window; test 82 ran
  it again on the build that opens on the title: the title movie's first frame after 2.1 s, Esc, exit code 0. Not
  covered: the console window a real double-click opens (on the test machine Windows hands it to Windows Terminal,
  test 47), and whether the program's window then takes focus. This needs a person at the desktop. Check:
  double-click the unzipped program with the two files beside it.

## The window

- **A narrow press sent early in the window.** Test 80 played a whole match in the window with wrong keys in combos
  and in a race; a narrow press sent early and a wrong key in a wide window, as test 73 sent them in the game, were
  not sent. Check: test 80's script with those two keys added.
- **`--window` on a single scene.** Test 40 played a whole match in the window; `--window` with `--scene` or
  `--line` is not yet tested ([engine.md](engine.md#not-done-yet)). Check: run one scene with `--window` and watch
  it to its end.
- **Arrow repeat.** A held arrow repeats in the menus on frames 6, 9, 12… after the press (`DAT_0023f0a4`, press plus
  repeat; read from the code). The engine times it by the clock from the key's press; not compared with the game, and
  not tried in a window test. The game also hands input to the pages two frames late (read); the engine acts on a key
  when it comes. Check: hold ← on the game's main menu in the test PPSSPP and count the cursor's steps against
  frames.

## Battle rules

- **Before the first round.** Which phase runs before the rounds (a story or extra battle's movie, a free battle's
  intro of three talk lines with the stage's ambience) is read from the code only
  ([battle-flow.md](battle-flow.md#before-the-first-round)); the engine has no free battles, and plays a story
  battle's movie before its match in the window ([menus.md](menus.md#story-movies)), not in `--battle --out`. Check: start a free battle and a story battle in the test PPSSPP and log `FUN_00037eac` and
  `FUN_0007a784`.
- **A CPU's press scene ending early.** Test 73 saw side 0's press scenes end 2 frames after a key decided the
  press. The engine also ends a CPU's press scene 2 frames after a landed narrow press's frame, and plays it whole
  after a CPU's miss (a failed roll leaves the widget undecided, `FUN_00030efc`); the CPU's side is read from the
  code only (read twice). Check: in the test PPSSPP, break on `FUN_00030efc` for the CPU's press widget during its
  special and log when the next press's widget starts.
- **The combo percent.** A combo line pushes int(int(strength × against% / 100) × combo% / 100) × the type factor
  (read from the code twice). Test 25's live combo had 100 in both percent columns of all 3 lines, so the combo% step
  is not yet tested ([battle-flow.md](battle-flow.md#checked)). Check: in the test PPSSPP, play a combo
  whose line has another combo percent (written into the talk database in RAM if no line file has one) and fit the
  push.
- **The cut-in card's gauge threshold.** A card is playable as a cut-in only with line +0x1F set and a gauge at or
  above its +0x1A (`FUN_0004b3b0`, read from the code twice). Test 57's live cut-in (TUB's line 52, +0x1A = 750) came
  at a gauge of 783, which fits, but a CPU holding a cut-in card below its threshold was not watched. Check: in the
  test PPSSPP, hold TUB's gauge under 750 with line 52 in its hand and log its choices through KYM's cards.
- **L and R, live.** The button-to-slot table gives L code 14 (slot +0x19C) and R code 15 (+0x1A4), read from the
  code; not pressed live. Check: in the test PPSSPP, hold L alone during a press and read the code `FUN_00030efc`
  gets.
- **Side 0's line after a race.** The line for the race's outcome (slots 31–34) is read from the code
  (`FUN_00036b3c`, `FUN_00036abc`) and drawn by the engine (test 71); test 72 saw the special go on to press 2
  after each won race, but which line played was not logged. Check: test 72's set-up with a breakpoint on
  `FUN_00036b3c` logging the slot.

## Battle screen

- **Side 0's matchup banner.** The engine draws it from the card's scene start (its icon from frame 10). Read from the
  code, the game starts it 10 frames after the choice ends (`FUN_00077b08`), which falls about scene frame 7 (±1);
  not applied, as the ±1 is not settled. Test 36 compared only side 1's banner with a game frame
  ([battle-screen.md](battle-screen.md#hand-cards-id13711)). Check: screenshots of side 0's card scene in the test
  PPSSPP, as test 30 took them, compared with `--battle 0:0 --out` at the same scene frames.
- **The banners' frames.** The banner parts' fades over time are not compared (test 36). The type icons are held
  across scenes (read from the code). Check: screenshots every few frames through a card scene, as test 37 took them.
- **The bar-tip icon's state anims.** The engine draws anim 1 in every state. Read from the code: idle 1; a push 2
  with 6, 13 or 14; pushed against 3 with 7 (and 8 at 300 or more); a special 2 with 12; a won round 4 with 9; a lost
  round 5 with 10; a full gauge 11. Not drawn: which of 6, 13 and 14 plays when, and each anim's timing, are not
  yet read ([battle-screen.md](battle-screen.md#bar)). Check: read the icon's update (`FUN_0006eccc`'s callers), then
  screenshots of the icon after a push and with a full gauge.
- **The gauges' anims.** Each gauge steps 10 a frame towards its value (read from the code twice). The gauge's anims
  6–9 at 250, 500 and 1000 are read from the code and not drawn. Check: read when each plays, then poll the gauge
  widget's shown value, as test 35 polled the bar widget's.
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
- **The prompt's hit and 成功 / 失敗 in the next scene.** The prompt widget belongs to the battle screen, so a landed
  press's hit (anims 19 / 20) and its flash, and a sequence's 成功 / 失敗, play on into the next scene (read from the
  code); the engine draws them so since test 81 (`hud::View::carried`). Not compared with a game frame (test 39
  could not see anim 19: the scene turns white there). Check: test 73's breakpoint on `FUN_00030efc` with screenshots
  on the frames after a landed narrow press, compared with `--out`.
- **割込's timing.** The engine plays 0x1A as the cut-in card's scene starts. Read from the code, the tone falls about
  frame 47 of the cut card and the cut-in scene starts about frame 52; not applied, as only the order is sure. Test 57
  saw the tone in a log sampled every 1.5 s. Check: test 53's breakpoint on `FUN_00006c4c` with the scene player's
  frame read, as test 55 read it.
- **The battle's result pages.** After a match the game shows page 0xF (time, award, rank), 0x10 (the story's result),
  page 24 after the tutorial and 0x12 (the clear card, with voices), then the titles and the save (read from the
  code). The engine shows its own 勝利 / 敗北 instead. Check: capture them in the test PPSSPP after a won story battle.

## Font

- **The outline, against a capture.** The engine draws the outline as the game's code does since test 81: the text
  in black one screen pixel left, right, up and down, blended under the white text (read from the code). Not
  compared with test 30's shots. Check: compare the outline's pixels in test 30's shots at the scale fitted in test 31.
- **Subtitle pages.** Texts of more than two rows show in pages of two rows, each for line +0x0A frames and one
  more (`FUN_0006d92c`, `FUN_000214b0`; read from the code twice). Test 33 compared one two-row page; texts of three
  or more rows and the page timing are not compared. Check: screenshots through a line with a longer text (+0x0A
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
- **Other menu sprites.** The battle screen's menu sprites were checked against the game (test 30); the other menu
  screens' sprites are not yet checked ([sprite-format.md](sprite-format.md)). Check: draw a menu `.ama` with
  `ama_dump.py` and compare it with a screenshot of its screen, as test 30 did.
- **The scene player's timing, live.** Read from the code and applied in test 81: a class B sprite shows its frame 1
  on its start frame and ends one frame later; a task's progress is 1 / duration on its start frame; the lip value is
  written before the face keys; sprites, the random-motion task and every task at player +0xA8 end at the next scene;
  `CHAR_SET_ROT_EX` turns Rz · Ry · Rx (`FUN_000e4c48`) and `CHAR_ROTATE_EX` in the character's own space. Test 81
  found the `--out` render moved by these by one frame at most; not compared with the game, and lip-sync frame 70 of
  scene 52 not compared again. Check: capture scene 52 and KYM's scene 61 in the test PPSSPP and compare frame by
  frame.
- **The stage shown again after a movie.** `MOVIE_START` (opcode 0x3A) hides the stage's parts; the next scene's
  start, a preset change and opcode 0x1B show them again (read from the code; the engine since test 81). Not seen
  live. Check: watch TUB's scene 52 (its movie) into the next scene in the test PPSSPP.
- **HAV's 11 presets.** `RANDOM_MOTION` sets its row's preset (71) without a modulo; HAV has only 11 presets, so the
  game reads past the file's end (read from the code); the engine takes the preset modulo the count. What shows then
  is not yet known ([stage-format.md](stage-format.md#scene-presets-stage_stage_scenebin-44-bytes-each)). Check:
  play a HAV battle in the test PPSSPP until that row is picked.
- **The opcodes not A/B-tested.** 04, 0D, 0F, 1B, 22, 25, 2D, 30, 32, 3D, 3F, 42 and 44 ran with the files'
  arguments, but their effects were not changed and compared ([scene-opcodes.md](scene-opcodes.md#not-yet-verified)).
  Check: change an argument in the test ISO and compare, as for the ✓ opcodes.
- **`FACE_SET`'s parts 3 and 4.** The code sets the left and right hand; not seen in the game
  ([scene-opcodes.md](scene-opcodes.md#not-yet-verified)). Check: not yet planned.
- **Both characters at a scene's start.** The engine shows both characters at every scene's start and resets
  their faces, as a scene object that becomes active does (`FUN_0004edf0`: `FUN_000289cc` shows them,
  `FUN_0005c33c` resets the face parts; read); it leaves them where they stood, where the game also puts them back in
  their formation slots (`FUN_0005c33c`) and resets a costume part (`FUN_00027dd4`), and it keeps the camera's anchor
  and lock, which the game may clear. In
  `--battle 0:0 --seed 1 --out --frames 2000` showing both changed only KYM's line 151, its first 50 frames (her
  figure at the bottom of the ceiling shot), and the face reset 290 more frames: TUB's line 49 from its frame 50,
  and all of KYM's lines 63 and 56 (in line 63 KYM's right hand goes back to pattern 0; test 78). Not compared with
  the game. Check: capture KYM's lines 151 and 63 of that match in the test PPSSPP.
- **The listener's scene.** Side 1's scene comes from the scene table's reaction row (word 17, `FUN_00066270`; read);
  the engine plays only the speaker's scene ([talk-lines.md](talk-lines.md)). Check: once played, compare a reply's
  scene with a capture.
- **Class B's meter.** A class B sprite with its a6 flag shows a meter of side 0's mash count (player +0x7E8; read
  from the code); the engine does not draw it. Only 2 of the 246 class B commands set the flag: KRN's scene 102 and
  KYM's scene 113 (test 82). Check: read how the meter is drawn, then capture one of the two scenes.
- **Camera-attached stage parts.** Parts attached to the camera (skies, far backdrops) are in 15 of the 16 stages'
  layouts (all but HAV), mostly mode 1, and mode 2 in NSP, NSM and NSN (test 82); stage modes 1 and 2 apply only to them (read from
  the code; [stage-format.md](stage-format.md)). The engine skips them, so those stages lack their skies. How modes 1
  and 2 orient them is not yet read in detail. Check: read the placement code for modes 1 and 2, draw them, and
  compare NSP with a capture.

## Menus

- **The menus' tones.** The title, the main menu and the story list play `es_s_sys` tones (`FUN_00006c4c(DAT_00174fb8, 0, id)`,
  read). Tests 74–76 ran with `--background`, so none was heard, and none was compared with the game's. Check: the
  window run with sound and test 53's breakpoint on `FUN_00006c4c` on the game's title, main menu and story list.
- **The title's choices against the game.** Test 74 compared the engine's title with a capture of the game's
  "press START button" screen (the logo within about 1 level). The choices, the cursor bar's place on each choice
  and the bar's 200–210 exit were not compared with the game (no capture of them). Check: capture the game's title
  after START, with the cursor on each choice, and compare with the engine's.
- **Centred text placement, against the captures.** The main menu's descriptions, the story list's and the dialog's
  texts follow the code's rule since test 81 (`FUN_00021628`: rows left-aligned in a block n × (size + 2) high
  centred on the anchor, rows size + 2 + 8 · size / 24 apart, widths from the glyphs' advances), and so do the button
  bar's labels (each label's width its advances, the 2 pixels the gap to its icon). Not compared again with tests
  74–76's captures. Check: render the main menu, the story list and the dialog and compare with those captures.
- **The main menu against the game, beyond two captures.** Test 74 compared the idle main menu and the opened
  シングルモード with captures. Not compared: the intro (frames 0–11), the cursor bar on other items, the closing
  and leaving animations, and the description of each item. Check: capture the game's main menu on each item and
  during its transitions.
- **The story list beyond one capture.** Test 75 compared the idle list on the tutorial only, with a save that had
  two stories open. Not compared: the intro, moving (the animals and skylines going out and in), leaving, the other
  stories' cursor bar places and descriptions, the "new" marks and rank stamps. Check: capture the game's story list
  on each story and during a move, with a save that opens more stories.
- **The stories opened.** A new game opens stories 0 and 1, story 1 marked new (ID08353 entries 0–5, conditions 0,
  0, 78, 86, 94, 102); chapter n's first win of its battle 3 opens story n + 1 (read from the code). The engine keeps
  this in memory for the session (no saves); when the game clears a "new" mark is not yet known (the engine clears it
  when the story is played), and the rank stamps are not drawn. Check: open the story list in the test PPSSPP right
  after the tutorial, then after a chapter's last battle.
- **The tutorial from はじめから.** Sequence 24 has no scene or dialog of its own: it goes straight to the tutorial
  battle, then page 24's result (read from the code). The engine plays it as the story list's chapter 0 (test 79):
  its movie, then the match, then the list after a story battle. Check: play はじめから to the tutorial's end in the
  test PPSSPP.
- **The story's movies.** A story battle starts with its movie and ends with another, and a chapter's last battle
  with a third (55 movies in `exrom.cpk`, [menus.md](menus.md#story-movies)); movie 1 (row 11, 0, 0) plays after
  chapter 5's battle 3 and extra battle 3, and the word that picks the after-battle movie (`FUN_00041e80`) is the win
  (read from the code). The engine plays them (test 79). When they play, whether a retry plays the movie again and
  the order of the after-win movies and the list are not checked live. Test 79 compared the decoded frames with
  ffmpeg's (within 3 levels), not with the PSP's own picture. Check: log `FUN_0007a784`'s arguments through a story
  battle in the test PPSSPP.
- **The list after a story battle against the game.** The engine draws it (dialog kind 9) from the decoded anchors
  and the shared tables, over the battle's last frame with the "!" icon and the bar's ○ 決定 only; none of it was
  compared with a capture. Test 77 ran it after two won battles: 次へ, the main menu's confirm answered いいえ, and
  the story list's confirm answered はい. Not run: the list after a loss (再戦する, the same battle again), the main
  menu's はい, and ✕ (rows 0 and 1 open the list again on row 0, rows 2 and 3 act as ○; read from the code); these
  are covered by unit tests only. The game fades out before the next sequence (`FUN_00097270(0.2, 1)`), not done.
  Check: capture the game's list after a won and a lost story battle; lose a story battle in the engine and take
  再戦する.
- **The end of a chapter.** A win in a chapter's battle 3 or in the tutorial goes to the main menu whatever the row
  (`FUN_00047df8`; read, not run: test 77 played battles 0 and 1 only). The engine takes the same path, without the
  result pages. Check: win a chapter's last battle in the test PPSSPP.
- **The player's deck in chapters 1–5.** Sequence 21 takes side 0's deck from the save there (`FUN_0002ece0`); the
  engine, with no saves, gives the new game's deck for that character. Check: compare once saves are read.
- **The dialog box against the game.** Test 76 compared one frame of the story's dialog, on いいえ, with a capture.
  Not compared: its opening and closing, the cursor on はい, the main menu's quit dialog. The texts fade with their
  anchors (0 to 1 over frames 0–5, back over 110–119; read, and the engine since test 81), and the box closes once
  the dialog manager sees the answer (`FUN_00095320` → vt+0x1D4). The voice 0x3A at the end of the open table is not
  played (the navigator voices' files are not yet known). Check: capture the game's dialogs opening, on はい, and
  closing.
- **The button bar against the game.** The bar has no show or hide animation and is hidden while the main menu's
  movie runner is in state 5 (read). Compared with two captures only (test 75). Check: compare more pages' bars.

## Not yet known

Open research questions, one line each; the details are in each document's own section.

- The battle's end after a match's last round (state 0x14, test 66) and what plays between rounds: the engine's
  result screen is its own ([battle-flow.md](battle-flow.md#the-round), [engine.md](engine.md#not-done-yet)).
- The movie player (`DAT_00175328`, a CCSofdecManager at draw priority 11, `FUN_0000fbcc`; its draw `FUN_0000ff10`
  draws only while a movie plays, read): what `FUN_000100d0`, `FUN_0001025c` and `FUN_00010144` do, and how it keeps
  a movie in step with its separate `.adx` sound (the engine starts both together and shows frames by the clock)
  ([menus.md](menus.md#story-movies)).
- The main menu's "new" marks' tests (`FUN_000a676c`, `FUN_00091b44`); which file each navigator voice id plays
  (each navigator has a category table, 30–40; `FUN_000ca10c`) ([menus.md](menus.md#the-main-menu-page-2)).
- The dialog box's other kinds' anchors and the fifth word of its table rows ([menus.md](menus.md#the-dialog-box-page-22)).
- The result pages' layout and numbers (pages 0xF, 0x10, 24, 0x12) ([menus.md](menus.md#after-a-story-battle)).
- The stories' rank: the sum of the mapped scores / 4 (`FUN_000c4074`; progress `FUN_000c3f74`, `FUN_000c3f38`);
  the score mapping and when a "new" mark clears are not yet read ([menus.md](menus.md#the-story-list-page-13)).
- The game's menus past the story list, the story's order and saves (`SDGAME.BIN` is encrypted) ([release.md](release.md#scope),
  [battle-flow.md](battle-flow.md#not-yet-known)).
- Particles (`.ame`, the `PARTICLE_*` opcodes): not decoded ([formats.md](formats.md#file-types)).
- The 343 bytes after the EBOOT in PPSSPP's dump ([release.md](release.md#the-decrypted-eboot)).
- Sound: ambience, other modes' BGM, the tones' other words, the missing tones of test 52, where the −3 dB is
  applied, the options below 100 ([audio-format.md](audio-format.md#not-yet-known)); and a sound at about
  108–115 s of test 51's recording that fits no bank ([testing.md](testing.md), test 51).
- Battle rules: the event recorder, the deck editor, the system lines, the result screen's numbers, setup words
  4–6 ([battle-flow.md](battle-flow.md#not-yet-known)).
- Battle screen: the rock-paper-scissors widget, the text size's scale, when the banners hide, the bar-tip icon's
  and the gauges' anim timing ([battle-screen.md](battle-screen.md#not-yet-known)).
- The font: one size rule for the subtitle (size / 24) and the card text (13 / 20)
  ([font-format.md](font-format.md#drawing)).
- Cameras: the unnamed files, the second camera object, the random motion's last-shot flag
  ([camera-format.md](camera-format.md#not-yet-known)).
- Lighting: the shade-map pass's texture function, the wall about 7 % brighter at frames 71–120
  ([lighting.md](lighting.md#not-yet-known)).
- Models: material bits, texture flags ([model-format.md](model-format.md#not-yet-known)).
- Motions: the node mapping array, header words, the `.bsk` fields ([motion-format.md](motion-format.md#not-yet-known)).
- Sprites: the rows of ID08080 ([sprite-format.md](sprite-format.md#not-yet-known)).
- Talk lines: the other line fields ([talk-lines.md](talk-lines.md#not-yet-known)).
- What the engine does not do yet: [engine.md](engine.md#not-done-yet).
