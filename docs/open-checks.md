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
  [audio-format.md](audio-format.md#levels)). The volume options are read from the code (2026-12-09): each
  0–100 in steps of 20, applied as option / 100 (the streams through `adxt_SetOutVol` in 0.1 dB, the tones on their
  channel 2); BGM covers the BGM, the ambience, the movies' sound and `B_KYM_370`, voice the talk and system voices,
  effects the `es_s_*` tones ([audio-format.md](audio-format.md#levels)). The exact formula from an option to a level
  is read too (2026-12-10, [audio-format.md](audio-format.md#levels)). The engine has no options and plays at
  100. Still open: a level measured with an option lowered. Check: set an option lower, record, and fit.
- **Which voice file a line plays.** The engine plays voice category 0 entry +0x6E of the line; 3,970 of the 3,981
  voiced lines name a file in the speaker's own folder (read from the line files). Read from the code
  (2026-12-09): the battle's voices are loaded before the match (`FUN_00033d28`) and play from memory, which is why no
  call to the stream opener `FUN_00010be4` was seen; voice entries 3749–3758 and 3998–4007 stream instead, from the same category 0 entry, so the file is the same
  either way (`FUN_000342fc`, read 2026-12-10). KYM's
  lines 43–52 and TUB's line 43 play `<CHR>_R_SPRO_001.adx`, 44.1 kHz stereo soundtracks of CMN scene 136
  ([talk-lines.md](talk-lines.md#checked), [audio-format.md](audio-format.md#how-the-game-plays-sound)). Not fitted
  to a recording. Check: fit those lines' files to a `DumpAudio` recording, as test 48 fitted 11 voice files.
- **The cursor's tone, live.** The window plays tone 0 on each cursor move (`FUN_00078278`, read from the code;
  found in the window's tap in test 54). Test 53's live match sent no cursor keys. Check: test 53's breakpoint on
  `FUN_00006c4c` with ← and → sent at side 0's choice.
- **The PS-ADPCM rounding.** The engine rounds a tone's prediction as (h1 · k1 + h2 · k2 + 32) >> 6; ffmpeg's
  decode differs from it by up to 60. Which rounding the PSP's SPU uses is not yet known
  ([audio-format.md](audio-format.md)). Check: not yet planned.
- **The BGM around movies and menus.** The menus play BGM 1 (`bgm01_efx`, category 29 entry 1; `FUN_0009744c(0)` →
  `FUN_00033c28`), a match's end plays 0x1A after a win or 0x1B after a loss (`FUN_00041534`), and a movie's sound
  replaces the BGM stream (stream 0 of `DAT_00176540`); all read from the code, and the engine plays them so since
  test 80. Test 86's log saw a lost match's end play 0x1B in the game; the engine's tap was not fitted to it. Check:
  fit the BGM files to a tap of the title, the main menu and a match's end.
- **Stage ambience, live.** Only a free battle's intro and round set-up start it (`FUN_00032be0`, category 29 entry
  0x1F + stage; read from the code, 2026-12-10), and no setup in the EBOOT is a free battle. Check: log
  `FUN_00032be0` and `FUN_00033198` in a free battle's intro in the test PPSSPP.
- **The BGM fade's rate.** A BGM change fades the old stream over 30 (15 at a special's end) calls of the stream's
  update (`FUN_000112cc`; read from the code, 2026-12-10); whether that update runs once per game update or per
  vblank is not yet known. Check: count `FUN_000112cc`'s calls over a second.
- **CRI's vsync callback.** A movie's frame n shows once the decoder's vsync count reaches about 2n (`FUN_00116acc`),
  which gives 29.97 pictures a second if `FUN_00118268` runs once per display vsync (read from the code, 2026-12-10;
  [audio-format.md](audio-format.md)). Check: count its calls against vsyncs while a movie plays.
- **The navigator voices, live.** Which id plays when and which file each id picks are read from the code
  (`FUN_000ca10c`, 2026-12-10; [menus.md](menus.md)); the engine plays none. Check: log `FUN_000ca10c` and
  `FUN_000342fc` at the title, the main menu and the story list, and hear one against its file.
- **The Shinobu viewer's tone 5.** Sequence 23 plays `es_s_snb` tones; tone 5's path (`FUN_00062c08`) is not fully
  traced (2026-12-10). Check: a breakpoint on `FUN_0006306c` in sequence 23 at the clock's minutes 10, 30 and 50.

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
- **Input two frames late.** The game hands input to the pages two frames after it comes (read from the code); the
  engine acts on a key when it comes. Test 84 counted a held arrow's steps (frames 0, 6, 9, 12…), not the delay.
  Check: a key posted at a known frame in the test PPSSPP, and the frame the cursor moves.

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
- **Side 0's interrupt, live.** Side 0's △ (a special) and □ (a cut-in) in mode 4, and a CPU's special answering
  side 0's missed special press, are read from the code (2026-12-10,
  [battle-flow.md](battle-flow.md#drawing-and-the-cpus-choice)); the engine does neither yet. Not yet known: whether side 0's press acts 2
  frames late as the CPU's does, and what a choice made during the reply (states 6 and 7) does in state 0xF. Check:
  press △ and □ at known frames in mode 4 and during a reply, and trace the states.
- **What starts a combo line's branch.** A sequence's prompt starts in the same update as its combo line
  (`FUN_0003829c`), once the battle's +0xC is 1; which store sets it is not yet known (read 2026-12-10). Check: a
  breakpoint on that store, logging the scene counter.
- **Setup word 12.** It is 1 only in chapter 3's setups and goes to the scene lookup `FUN_000569d8`; what it changes
  is not yet known. Check: clear it in RAM before a chapter 3 battle and compare the scenes.
- **System lines with no reader.** Lines 15–17 and 22, and line 43 of every character but KYM, are read by nothing
  found in the code (2026-12-10, [battle-flow.md](battle-flow.md)). Check: a read watch on those lines through a full
  match.
- **Whether a combo can reach 10 plays.** The combo counter's glitch past 19 and the "拾" digit are read from the code
  ([battle-screen.md](battle-screen.md)); no live combo has gone past 3. Check: not yet planned.

## Battle screen

- **Side 0's matchup banner, against a game frame.** Read from the code (2026-12-09), side 0's banner starts on its
  card scene's frame 6, and the engine draws it so; test 36 compared only side 1's banner with a game frame, and test
  85's breakpoint on `FUN_00077b08` did not fire ([battle-screen.md](battle-screen.md#hand-cards-id13711)). Check:
  screenshots of side 0's card scene in the test PPSSPP compared with `--battle 0:0 --out` at the same scene frames.
- **The banners' frames.** The banner parts' fades over time are not compared (test 36). The type icons are held
  across scenes until side 0's next choice ends, side 1's next card or the round's start (read from the code,
  2026-12-10, [battle-screen.md](battle-screen.md)); the engine does not hold them yet. Check: screenshots every few frames through a card scene, as test 37 took them.
- **The bar-tip icon and the gauges' anims, against game frames.** The icon's states and their anims, and the
  gauges' anims at 250, 500 and 1000, are read from the code and drawn by the engine since 2026-12-09
  ([battle-screen.md](battle-screen.md#bar)); test 85's `--out` render shows them (the icon's anims, a full gauge's
  burst). Not compared with a game frame. Check: screenshots of the icon after a push and with a full gauge in the
  test PPSSPP, compared with `--out`.
- **The round title's other cards.** Tests 34 and 85 compared the 壹試合目 and 貳試合目 cards (mean difference
  0.39 levels for 貳); the 開始 card (anim 4) that follows and round 3's are not compared. 開始 stays shown until
  `FUN_00043398` case 4 finds the title done (`FUN_000694c0`; read from the code, 2026-12-10); the engine ends it at
  frame 60. The free battle's × intro cannot be reached: none of the 28 setups is a
  free battle. Check: screenshots of 開始 (anim 4) and at round 3's start compared with `--out`.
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
- **The battle's result pages.** After a match the game shows page 0xF (time, awards, rank), then by the battle
  page 0x10 (a chapter's result), page 24 after the tutorial, and 0x12 (the clear card, with voices), then the save;
  the pages' states, files, tones and the rank's formula are read from the code (2026-12-09,
  [menus.md](menus.md#after-a-story-battle)), and since 2026-12-10 also the thinking time, the award lines and the
  coin count at save +0x707C ([battle-flow.md](battle-flow.md#after-a-match-the-result-numbers)). Between rounds, test 85 saw the round's
  result card (壹試合目 勝利 with 敵) and then the PSP's own save dialog offering リプレイデータ (replay data); the
  replay is offered after every round, except in the tutorial or when nothing was recorded (read from the code,
  2026-12-10). The engine shows its own 勝利 / 敗北 instead of all of these. Which stamp (良 可 秀 優) each of ID14139's
  anims 2–5 draws is not yet known. Check: capture the pages in the test PPSSPP after a won story battle, and draw
  ID14139's anims 2–5.
- **Rock-paper-scissors, live.** The widget (ID13705) is read from the code (2026-12-10,
  [battle-screen.md](battle-screen.md)); only a free battle loads it, and no setup in the EBOOT is one. Check: start
  a free battle in the test PPSSPP and capture the widget.

## Font

- **The outline, against a capture.** The engine draws the outline as the game's code does since test 81: the text
  in black one screen pixel left, right, up and down, blended under the white text (read from the code). Not
  compared with test 30's shots. Check: compare the outline's pixels in test 30's shots at the scale fitted in test 31.
- **Subtitle pages, against the game.** Texts of more than two rows show in pages of two rows, each for line +0x0A
  frames and one more, the last page until the subtitle is hidden (`FUN_0006d92c`, `FUN_000214b0`; read from the code
  three times, the engine does the same). Test 33 compared one two-row page; texts of three or more rows and the
  page timing are not compared. Check: screenshots through a line with a longer text (+0x0A 60–270) in the test
  PPSSPP, timing the page change.
- **The subtitle's row layout.** Test 33 fitted rows 26 pixels apart and centred; the code (`FUN_00024088`, read
  2026-12-10) gives 28.7 pixels at size 20, rows left-aligned in a centred block ([font-format.md](font-format.md)).
  The engine follows test 33. Check: in test 30's shot 6, whether the two rows share a left edge or a centre, or
  read the items' positions live at 0x00024B28.
- **Other card texts.** Test 32 compared one front card's text. Other cards' texts while the hand turns, cards with a
  line break or 14+ characters (`hud::card_column`, [font-format.md](font-format.md#vertical-text)), and the window's
  card text (seen in test 40's screenshots) are not compared with a game frame. Check: screenshots as in test 30 with
  the cursor moved, compared with the window's.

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
  game reads past the file's end: preset 71 is 3,128 bytes into a 512-byte heap block (read from the code,
  2026-12-09), so what it holds depends on the heap and cannot be read from the code. The engine takes the preset
  modulo the count. What shows then is not yet known ([stage-format.md](stage-format.md#scene-presets-stage_stage_scenebin-44-bytes-each)). Check:
  play a HAV battle in the test PPSSPP until that row is picked.
- **The opcodes not A/B-tested.** 04, 0D, 0F, 1B, 22, 25, 2D, 30, 32, 3D, 3F, 42 and 44 ran with the files'
  arguments, but their effects were not changed and compared ([scene-opcodes.md](scene-opcodes.md#not-yet-verified)).
  Check: change an argument in the test ISO and compare, as for the ✓ opcodes.
- **Particles, live.** The `.ame` effects are decoded from the code (2026-12-10, [particles.md](particles.md)); the
  engine does not play them yet. Not yet known: on which scene frame an effect first updates and last draws, whether it
  updates once per game frame, how the colour lerp rounds, and whether anything reads flag 0x8000000, the u16 before
  the texture index or header 0x04 / 0x08 / 0x24. Check: breakpoints on `FUN_000dc424` and `FUN_0005e7ac` during a
  scene with opcode 0x2C or 0x2D (KYM 62 uses 0x2D at frame 114 for the "?", fading around frames 167–172), and read watches on those fields.
- **Camera roll and the orbit after a rolled shot.** The GE view turns by Rz(−roll) after the camera's rotation
  (read from the code, 2026-12-10); its sign on screen depends on the VFPU's convention. After a shot the orbit keeps
  the shot's roll and FOV, as the engine now does ([camera-format.md](camera-format.md)). Check: a game frame of a
  rolled shot and of an orbit command after it, against the engine at +roll and −roll.
- **Culling.** Material bit 1 turns culling on (GE 0x1D) with direction 0x9B = 0 for every ordinary draw (read from
  the code, 2026-12-10); which winding that culls on screen is not yet known, and the engine draws every face. Check:
  a game frame of a part whose material has bit 1 set, against the engine with each winding culled.
- **The three direct-colour textures.** Their flags set the swizzle bit, but the engine reads them as linear
  (`SNB.amt` entry 2, `KYM/w25_pants.amt` entry 2, `KRM.amt` entry 5; [model-format.md](model-format.md)). Check: a
  game frame showing one of them, against both decodings.
- **Stage part animations.** Read from the code (2026-12-10, [stage-format.md](stage-format.md)): a part's motion
  loops from frame 0 (or a global counter), and +0x14 ≠ 0 plays tone +0x18 of `es_s_btl` on frame +0x1C; the
  engine does neither yet. Check: NSP part 26 in the test PPSSPP should play tone 34 on its frame 2.
- **Line fields +0x7A and +0x7C.** +0x7A is a flag read by the class 3 / 4 combo handlers and MYO's and MEM's
  special rules, and +0x7C is summed into the deck's total (read from the code, 2026-12-10,
  [talk-lines.md](talk-lines.md)); +0x7A's effect and +0x7C's screen are not yet known. Check: break on `FUN_000c4c7c`,
  and read the deck screen's total.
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
- **The listener's scene, the meter and the skies, against the game.** Read from the code and drawn by the engine
  since 2026-12-09: the listener's scene from the reaction tables (12 lines have one: every character's line 22 and
  MYO's line 77; [talk-lines.md](talk-lines.md)), class B's mash meter (KRN's scene 102 and KYM's scene 113;
  [scene-opcodes.md](scene-opcodes.md)), and the camera-attached stage parts (skies, far backdrops) in 15 stages
  ([stage-format.md](stage-format.md)). Test 85 rendered NSP, CTY, HOS and NSN with their skies. None is compared
  with a game frame. Check: capture MYO's line 77, KRN's scene 102 while mashing, and an NSP line in the test PPSSPP.

## Menus

- **The title's cursor with a save.** With a save on the memory stick the game's title opens its choices on
  つづきから (test 84); the engine has no saves and opens on はじめから. Check: once saves are read.
- **The main menu's moving parts.** The game's main menu shows "new" marks on ライブラリー and シングルモード and
  scrolls its skyline (test 84: the only differences, rows 160–240, mean 4.4–7.1 levels on the 8 items). The
  skyline's anim and the marks' tests are read from the code (2026-12-10, [menus.md](menus.md)); the engine scrolls
  the skyline since 2026-12-10 (a key's clamp word 0 repeats its texture; test 86's window run showed the buildings
  continuing where the old build smeared the texture's edge) and draws no "new" marks. Not compared: the intro
  (frames 0–11) and the closing and leaving animations. Check: capture the game's main menu during its transitions.
- **The story list beyond one capture.** Tests 75 and 84 compared the idle list on the tutorial only, with a save
  that had two stories open. Not compared: the intro, moving (the animals and skylines going out and in), leaving, the other
  stories' cursor bar places and descriptions, the "new" marks and rank stamps. Check: capture the game's story list
  on each story and during a move, with a save that opens more stories.
- **The stories opened.** A new game opens stories 0 and 1, story 1 marked new (ID08353 entries 0–5, conditions 0,
  0, 78, 86, 94, 102); chapter n's first win of its battle 3 opens story n + 1 (read from the code). The engine keeps
  this in memory for the session (no saves); the game clears a "new" mark only on はい in the start dialog of a story
  with no progress (`FUN_00019474`; read 2026-12-09), as the engine does, and the rank stamps are not drawn. Check: open the story list in the test PPSSPP right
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
  are covered by unit tests only. The engine fades to black over 6 updates before the next sequence, as the game's
  `FUN_00097270(0.2, 1)` does (read 2026-12-09); the game then fades back in, saves and fades out again (states
  0x21–0x23, read 2026-12-10), which the engine skips (no saves); what shows under that fade-in is not yet known. Check: capture the game's list after a won and a lost story battle; lose a story battle in the engine and take
  再戦する.
- **The end of a chapter.** A win in a chapter's battle 3 or in the tutorial goes to the main menu whatever the row
  (`FUN_00047df8`; read, not run: test 77 played battles 0 and 1 only). The engine takes the same path, without the
  result pages. Check: win a chapter's last battle in the test PPSSPP.
- **The player's deck in chapters 1–5.** Sequence 21 takes side 0's deck from the save there (`FUN_0002ece0`); the
  engine, with no saves, gives the new game's deck for that character. Check: compare once saves are read.
- **The dialog box against the game.** Tests 76 and 84 compared the story's dialog on いいえ and はい and the main
  menu's quit dialog with captures (mean 3.1–4.4 levels; test 84 found an unidentified 8-pixel band at rows 104 / 144).
  Not compared: its opening and closing. The texts fade with their
  anchors (0 to 1 over frames 0–5, back over 110–119; read, and the engine since test 81), and the box closes once
  the dialog manager sees the answer (`FUN_00095320` → vt+0x1D4). The voice 0x3A at the end of the open table is not
  played (the story's dialog has voice word 0 and plays none; the quit dialog and the battle-end confirms do; read
  2026-12-10). Check: capture the game's dialogs opening and closing, and
  compare rows 104 and 144 against the engine's draws.
- **The button bar against the game.** The bar has no show or hide animation and is hidden while the main menu's
  movie runner is in state 5 (read). Compared with two captures only (test 75). Check: compare more pages' bars.
- **The title's fades and idle.** The title movie starts under a 0.2 s fade from white, START fades it to white and
  the page fades in from white, and after about 60 s left alone (1,802 updates in title state 6) the title calls its
  vt+0x54 and fades to white into sequence 2 (read from the code, 2026-12-10, [menus.md](menus.md)); the engine does
  none of these. Check: capture the title's START and its minute mark in the test PPSSPP.
- **The menus' other pages.** What opens pages 8, 0xA, 0xB and 0x17 is not yet known (2026-12-10,
  [menus.md](menus.md)). Check: a breakpoint on `FUN_00097c50` with those pages.

## Not yet known

Open research questions, one line each; the details are in each document's own section. Most of the questions this
list held were read from the code on 2026-12-10; what is left:

- The saves: how `SDGAME.BIN` is encrypted and laid out, so the story's progress, decks and ranks can be read
  ([release.md](release.md#scope), [battle-flow.md](battle-flow.md#not-yet-known), [menus.md](menus.md)).
- Sound: the missing tones of test 52, and a sound at about 108–115 s of test 51's recording that fits no bank
  ([audio-format.md](audio-format.md#not-yet-known), [testing.md](testing.md)).
- Lighting: the classroom wall about 7 % brighter at scene frames 71–120 ([lighting.md](lighting.md#not-yet-known)).
- Cameras: the roll's sign on screen ([camera-format.md](camera-format.md#not-yet-known)).
- Stages and models: the cull winding, the three direct-colour textures, what HAV shows for preset 71
  ([stage-format.md](stage-format.md#not-yet-known), [model-format.md](model-format.md#not-yet-known)).
- Battle: setup word 12, the system lines with no reader, side 0's interrupt timing, the rank stamps' glyphs
  ([battle-flow.md](battle-flow.md#not-yet-known)).
- Battle screen and font: the subtitle's row layout, what sets the battle's +0xC
  ([battle-screen.md](battle-screen.md#not-yet-known), [font-format.md](font-format.md)).
- Talk lines: +0x7A's effect and +0x7C's screen ([talk-lines.md](talk-lines.md#not-yet-known)).
- Particles: the first and last frames of an effect, the colour rounding, the unread fields
  ([particles.md](particles.md#not-yet-known)).
- Menus: pages 8, 0xA, 0xB and 0x17, the title's vt+0x54 ([menus.md](menus.md)).
- What the engine does not do yet: [engine.md](engine.md#not-done-yet).
