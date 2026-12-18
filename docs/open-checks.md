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
- **Gaps in the window's sound under load.** Test 87's whole-match tap had 6 gaps (the longest 0.48 s, the slowest
  callback 494 ms) while a `cargo check` ran beside it; tests 46 and 87's menu run had none. Whether load alone
  causes them is not yet known. Check: tap a whole match with and without a build running beside it.
- **Volume.** The pan is settled: every sound plays centred, in the game and the engine (test 49). Test 48 measured the game's levels and the engine now plays them: stereo ADX at full level,
  mono ADX at −3 dB a side, every bank's tones at word 8 / 8192, the character banks included (tests 48–52;
  [audio-format.md](audio-format.md#levels)). The volume options are read from the code (2026-12-09): each
  0–100 in steps of 20, applied as option / 100 (the streams through `adxt_SetOutVol` in 0.1 dB, the tones on their
  channel 2); BGM covers the BGM, the ambience, the movies' sound and `B_KYM_370`, voice the talk and system voices,
  effects the `es_s_*` tones ([audio-format.md](audio-format.md#levels)). The exact formula from an option to a level
  is read too (2026-12-10, [audio-format.md](audio-format.md#levels)). Test 87 lowered the options in the test
  PPSSPP: the effect channel went to 26,214 and 19,660 at 80 and 60, and the BGM option handed −19 and −44 (0.1 dB)
  to the ADX library, as read. The engine has no options and plays at 100. Still open: the level in the output with
  an option lowered. Check: set an option lower, record with `DumpAudio`, and fit.
- **Which voice file a line plays.** The engine plays voice category 0 entry +0x6E of the line; 3,970 of the 3,981
  voiced lines name a file in the speaker's own folder (read from the line files). Read from the code
  (2026-12-09): the battle's voices are loaded before the match (`FUN_00033d28`) and play from memory, which is why no
  call to the stream opener `FUN_00010be4` was seen; voice entries 3749–3758 and 3998–4007 stream instead, from the same category 0 entry, so the file is the same
  either way (`FUN_000342fc`, read 2026-12-10). KYM's
  lines 43–52 and TUB's line 43 play `<CHR>_R_SPRO_001.adx`, 44.1 kHz stereo soundtracks of CMN scene 136
  ([talk-lines.md](talk-lines.md#checked), [audio-format.md](audio-format.md#how-the-game-plays-sound)). Not fitted
  to a recording. Check: fit those lines' files to a `DumpAudio` recording, as test 48 fitted 11 voice files.
- **The PS-ADPCM rounding.** The engine rounds a tone's prediction as (h1 · k1 + h2 · k2 + 32) >> 6; ffmpeg's
  decode differs from it by up to 60. Which rounding the PSP's SPU uses is not yet known
  ([audio-format.md](audio-format.md)). Check: not yet planned.
- **The BGM around movies and menus.** The main menu and most pages play BGM 1 (`bgm01_efx`, category 29 entry 1; `FUN_0009744c(0)` →
  `FUN_00033c28`), a match's end plays 0x1A after a win or 0x1B after a loss (`FUN_00041534`), and a movie's sound
  replaces the BGM stream (stream 0 of `DAT_00176540`); all read from the code, and the engine plays them so since
  test 80. Test 86's log saw a lost match's end play 0x1B in the game, and test 87's the menus' BGM 1 (also on
  coming back from a battle) with no BGM request at the title. Test 87 fitted the engine's taps: the main menu plays
  `bgm01_efx` and a lost match's end `bgm16_efx` (0x1B), each at gain 1.0000 and explaining 99.9–100 %. Not fitted:
  the title movie's sound, a story movie's, and a won match's end (0x1A). Check: fit those files to a tap of a
  story battle won in the window.
- **The navigator voices in the engine.** Test 87 logged them live at the title, the main menu, its items, the story
  list and the character select, as read ([menus.md](menus.md#navigator-voices)); the engine plays none, and no
  voice was heard against its file. Check: once the engine plays them, compare one with the game's.

## Start screen and match end

- **A double-click start, at the desktop.** `start_test.py` starts the unzipped program as a double-click does (no
  options, its own folder, Explorer's environment) on a desktop of its own and without a console window; test 82 ran
  it again on the build that opens on the title: the title movie's first frame after 2.1 s, Esc, exit code 0. Not
  covered: the console window a real double-click opens (on the test machine Windows hands it to Windows Terminal,
  test 47), and whether the program's window then takes focus. This needs a person at the desktop. Check:
  double-click the unzipped program with the two files beside it.

## Battle rules

Test 88 settled these checks: L and R, the race line after a won attack, a CPU's landed press, the cut-in
threshold, side 0's interrupt timing, what sets battle +0xC, setup word 12, the system lines with no reader, and a
combo past 9 ([battle-flow.md](battle-flow.md), [battle-screen.md](battle-screen.md)). Test 97 settled a CPU press
that misses and side 0's line after a lost attack ([battle-flow.md](battle-flow.md#specials)). Test 98 settled side
0's counter, its lines after a race as the defender (39, 40), and both answers to a missed press: side 0's △, and a
CPU's special with its AI odds patched in memory ([battle-flow.md](battle-flow.md#drawing-and-the-cpus-choice)).
Still open:

- **The free battle's events by number.** Test 88 logged a free battle's slot plays and ambience starts, and they
  fit the intro read from the code. Breakpoints on `FUN_00037eac`, `FUN_00031a94` and `FUN_00042390` did not fire
  in that run, so events 0–4 and the intro's steps are still known from the code only. The engine has no free
  battles. Check: break inside those functions rather than on their first instruction.
- **A CPU's answer at its own odds.** Test 98 saw TUB answer KYM's missed press with its special, but with the AI
  records patched in memory (special odds 100; [battle-flow.md](battle-flow.md#drawing-and-the-cpus-choice)). That
  the answer uses the same roll as on a card (AI +6, `FUN_0003e3a4`) is read from the code, and the engine rolls it
  the same way. Check: miss presses against a CPU with a full gauge, +0x28 clear and its record unpatched, count
  the answers, and compare their rate with the record's AI +6.
- **The CPU's interrupt frame.** `FUN_0003e3a4` decides when its 45-update countdown (+0x5B0) runs out. Test 88
  logged, by the scene counter the battle reads, the roll at frame 43 of the attacker's card, the choice at 45 and
  state 0xF at 46; why the roll comes 2 frames early is not yet known. Test 94 (run r3, every update logged) saw
  the same timing when TUB interrupted with her special (choice 4; 敵 発動 and the 超必殺技 prompts showed). State
  0xF came on KYM scene 61's frame 46, and the attacker swapped on 47. TUB's scene 111 showed frame 0 on the update
  after frame 49, so the cut card played 50 frames (0–49). The engine plays 52 (`battle::CUT`, from the code's
  2-frame sync and test 55, which put state 0xF on frame 48). Test 98 saw a CPU's answer cut line 4 the same way:
  state 0xF came on line 4's frame 46, and line 4 played 50 frames. The engine cuts line 4 at `CUT` too. Not yet
  known: whether a CPU cut-in card (choice 3) also starts 2 frames before `CUT`. Check: log +0x5B0 and the scene
  frame from the update that sets mode 4, and log every update through a CPU cut-in card.
- **Cards a free battle does not play.** In a free battle against HTG (test 92), side 0's deck was filled with
  card 461 (KYM line 515). Although line 515 appears in KYM's deck tables (read from ID14293 in test 92), the front
  card showed "……" (the text of an empty slot; read from the code,
  [battle-screen.md](battle-screen.md#hand-cards-id13711)) and played CMN scene 135 with no subtitle (test 92).
  When side 0's deck was filled with card 517 (KYM line 571), the test PPSSPP stopped answering its debugger about
  70 s later (test 92); line 571's first byte is 0, whereas the 11 other lines checked have 1 (read from the line
  file ID14294 in test 92). Why either happened is not yet known. A turn with no card plays the same scene, CMN 135
  (system line 32; read from the code and the line files), but it shows the subtitle "……" (seen in test 96,
  [battle-flow.md](battle-flow.md#scene-slots)). Check: read where the hand takes a deck entry's text
  (`FUN_00074740`) and what makes an entry count as empty.
- **A combo longer than 15 lines.** The result page names a round's longest combo only for 2 to 15 lines
  (貮連撃 … 拾伍連撃, [battle-flow.md](battle-flow.md#after-a-match-the-result-numbers)), and the rank's combo bonus
  covers 2 to 15 lines (10–15 → 500, [menus.md](menus.md#after-a-story-battle)). Test 88 played a 16-line combo,
  but its round's result page was not captured. Check: read the page after such a round.

## Battle screen

- **The banners on a combo.** Side 0's card plays are settled with every update logged (test 94). The hand's
  decide (its animation after a pick), its close, the fly-in on frame 27, 属性 on 37, and the icon's fade over
  88–91 match the engine frame by frame ([battle-screen.md](battle-screen.md#hand-cards-id13711)). In test 96 a
  card picked by the time-out from a hand dealt normally kept its own text through the decide, as the engine
  draws it. Test 96 also saw turns with no card: they show no banner ([battle-flow.md](battle-flow.md#scene-slots)).
  The engine's window decide was seen for one pick only, not compared with a game frame. Not yet seen live: side 0's
  combo next-line banner (event 5, `FUN_0007689c`; the engine times it as a card) and the hand on a combo starter.
  Check: log every update through a combo (deal a starter and its next lines as test 37 did).
- **A turn with no card, as the game reaches it.** Test 96 emptied hand slots at a turn's start, after the slots'
  scenes had been preloaded, so the scene that played was the old card's
  ([battle-flow.md](battle-flow.md#scene-slots)). From the code, a hand that runs out plays system line 32 (CMN scene
  135), as the engine does. When side 0 has no card left, the game still starts its turn as with cards: `FUN_0003c538`
  sends the hand event 0 (`FUN_00069b94`) and starts the time limit (`FUN_00069d68`) without checking any slot (read
  from the code). So the game's turn waits for ○ or the time-out, while the engine plays such a turn at once, unless a
  special can start. Five more things were not seen live. ○ on an empty slot: test 96 used the time-out, and the code
  takes both through the same slot event. □ on an empty slot: `FUN_0003f5e8` takes the empty slot's path before it
  looks at □ (read from the code), and the engine refuses it. The pick's tone 0: read from the code, and the engine's
  window plays it. The CPU's interrupt decision during side 0's turn with no card: in test 96's log the defender went
  to mode 4 (defending, [battle-flow.md](battle-flow.md#the-player-object)), but the engine draws none of the
  decision's random numbers there, so a seeded match drifts from the game after such a turn. The CPU's +0x328 on
  that turn: it becomes −1 (`FUN_0003d6b8`, read from the code at test 98's review). The engine's `Battle::seen`
  keeps side 0's last card instead, so when the CPU answers a later missed press, the engine can skip a cut-in roll
  that the game draws. Check: in the test PPSSPP, before a state 3, mark every deck entry of one side as dealt
  (entry +8), so that its hand runs out the game's own way. Log the turns that follow, and during side 0's turn
  with no card log the CPU's mode (+0x2C), its countdown (+0x5B0), its +0x328 and the calls of `FUN_0003e3a4`.
- **The flat colour around the round title.** In test 96's round 3 captures, the game drew one flat colour, RGB
  (90, 35, 0), on 1 update between 開始 and the round's start line, and on the 2 updates before the title
  ([battle-screen.md](battle-screen.md#other-widgets-read)). Which code draws it is not yet known. The engine draws
  neither: the title starts the round, and the start line follows 開始 at once. Test 98 saw the update of RGB
  (90, 35, 0) between 開始 and round 2's start line; the 2 updates before the title were not checked. In that round
  the HUD and a used-up mark came back on the start line's frame 2, where the engine shows them from frame 0
  ([battle-screen.md](battle-screen.md#gauges)). Check: with a breakpoint on each update as in test 96, find what
  the game draws on those updates, what starts slot 17/18 once the title is hidden (`FUN_00043398`), and what
  brings the HUD back on the start line's frame 2.
- **The hand's turn, arrows and time bar against game frames.** Test 95 logged the hand's turn (← / →) once per
  update, and read the turn, the arrows (anims 6 and 7), the time bar (anim 2) and the 150-update time limit from
  the code. The engine's window plays them as read ([battle-screen.md](battle-screen.md#hand-cards-id13711)). Its
  arrows lie within a pixel of the game's. Not compared frame by frame: the turn, because the engine's window was
  captured about every 1.4 frames, so its captures do not line up with the game's updates; and the bar at the same
  count of the time limit. The game's bar was green early in the count, then orange, and red near the end. The
  engine's window captures cover only about the first half of the count, where its bar was green. Also not known:
  how the game fades a card text's outline. The engine draws a card text in 5 passes (4 black outline passes and
  1 white) and fades each pass by the same opacity. So under a half-faded text the 4 black passes overlap and
  darken the card more than one pass would (read from `Hud::text` in `main.rs` in test 95's code review). Check:
  capture a turn and the bar at a few counts frame-exact in the window, and compare them with test 95's captures,
  including the fading texts over a light part of the card.
- **The bar-tip icon and the gauges' anims, against game frames.** The icon's states and their anims, and the
  gauges' anims at 250, 500 and 1000, are read from the code and drawn by the engine since 2026-12-09
  ([battle-screen.md](battle-screen.md#bar)); test 85's `--out` render shows them (the icon's anims, a full gauge's
  burst). These were not compared with a game frame. Of the used-up marks (anims 14 / 15), test 97 compared KYM's
  fade-in: 4 updates in the game, 4 frames in the engine ([battle-screen.md](battle-screen.md#gauges)), and test 98
  saw KYM's mark play again at round 2's start, 2 frames later than the engine's. Not compared: TUB's mark (anim
  15) frame by frame. A gauge written through the debugger (player +0x10) is not redrawn (test 97), because the
  gauge widget draws its own copy of the value (widget +0x20, set by `FUN_00073bb0`; read from the code). Check:
  screenshots of the icon after a push and of a gauge filled by play in the test PPSSPP, compared with `--out`.
- **Line 4, the used-up marks and the CPU's answer in the window.** The engine drew line 4 after a missed press,
  the used-up marks and their replay at a round's start with `--out` only (tests 97 and 98), and the CPU's answer to
  a missed press only through a test build whose side 0 missed every press (test 98). The window was not run after
  these changes. It takes the same scenes and meters (read from the code). Check: run `--battle 0:0 --window` with
  posted keys, start a special with C, and miss a press while the CPU's gauge is full and its +0x28 clear. Watch
  the mark, line 4 and the answer; then play into round 2.
- **The combo counter's play-in and side 1.** The digits' 20-frame play-in is not compared frame by frame, and side
  1's counter, drawn 300 pixels to the right, is checked by eye in the engine only (test 37). Check: screenshots
  during a CPU combo (seen live in test 66) compared with `--out`.
- **Name plates in other battles.** Test 38 saw the plates stay hidden in the tutorial only (the code path is the
  same). Check: test 38's polling with another CPU swapped in, as in test 68.
- **The race's frames.** Test 97 compared a race that the game ran to its end (no key pressed) with frames
  3377–3624 of `--battle 0:0 --seed 1 --out`, every 10 frames from the counter line's last frame. The look and the
  order matched: the backdrop, 一周セヨ and 釦ヲ押シテ, the ring, 開始 and the prompts. Counted from the counter
  line's first frame, the ring came in on frame 79 in the game and on frame 78 in the engine. Not compared: the
  other fades, the markers' moves, and the result (勝 / 負), each frame by frame. Check: the frames around 開始 and
  the result, one by one.
- **The prompt's hit and 成功 / 失敗 in the next scene.** The prompt widget belongs to the battle screen, so a landed
  press's hit (anims 19 / 20) and its flash, and a sequence's 成功 / 失敗, play on into the next scene (read from the
  code); the engine draws them so since test 81 (`hud::View::carried`). Not compared with a game frame (test 39
  could not see anim 19: the scene turns white there). Check: test 73's breakpoint on `FUN_00030efc` with screenshots
  on the frames after a landed narrow press, compared with `--out`.
- **The battle's result pages.** After a match, the game shows page 0xF (time, awards, verdict stamp, and coins).
  Depending on the battle, it then shows page 0x10, page 24 after the tutorial, and page 0x12, followed by the save
  (read from the code; [menus.md](menus.md#after-a-story-battle),
  [battle-flow.md](battle-flow.md#after-a-match-the-result-numbers)). The stamps (ID14141 anims 0x43–0x47: 可, 良, 優,
  秀, 不可) and the coins (ID14139 anims 1–5: +0, +2, +3, +5, +10) were drawn from the files (test 91). Live, test 66
  saw the loss stamp (recorded as 否; it is 不可) and test 88 saw 可. Test 93 captured page 0xF after a won story
  battle (可, thinking time 1:01) and after a lost one (不可), and page 0x10 after chapter 1's battle 3 (可 優 優 優).
  The engine shows none of these pages: it shows its own 勝利 / 敗北 over the last scene. Their timing cannot be
  compared until the engine has them. Check: draw page 0xF in the engine from ID14141 and ID14139 with the result
  numbers ([battle-flow.md](battle-flow.md#after-a-match-the-result-numbers)), then compare its frames with test
  93's captures.

## Font

Test 92 settled the subtitle's row layout and page timing; the engine follows both
([font-format.md](font-format.md#drawing), [battle-screen.md](battle-screen.md); page timing is checked by unit test
`subtitle_pages`, not by comparing an engine frame of a page change). Still open:

- **The outline's level.** Test 92 compared the outline by eye at 6× zoom (KYM line 211 over a bright window in the
  game against the engine's tutorial frame 140, TUB line 45). Both draw a dark ring one pixel wide around white
  glyphs. The outline's darkness and blend were not measured, because no game capture shows the same text over the
  same background as an engine frame. Check: capture in the game a line the engine renders over a bright part of the
  same scene, and compare the ring's pixels.
- **The subtitle's first frame.** The game shows a subtitle once the font has rendered its page (`FUN_00021628`
  waits on `FUN_00021ee8` → `FUN_0002d804`, read from the code). Each page's flag at +0x68 marks it as rendered:
  `FUN_000214b0` sets it once `FUN_00021ee8` reports every text run in the page's run list (+0x14 to +0x18) ready,
  and `FUN_00021628` draws nothing while that flag is clear (read from the code). With every update logged (test
  94, 6 lines), page 0's flag was set on the new scene's frame 4 when the page held one run, and on frame 5 when it
  held two or three. VRAM showed KYM line 151 first on frame 5. Memory polled without breakpoints (about 8 polls
  a second) saw the flag set on frame 2 of a line with one run and on frame 4 of one with three, 1–2 frames
  sooner than with the pauses. Test 92's 8–14 frames came from captures about 6 frames apart. The engine shows the
  subtitle from frame 5 (`hud::SUBTITLE_SHOWS`, a shortcut), so against a game running without pauses it may be
  1–3 frames late. `FUN_0002d804` follows the run's +0x10 to an object whose +0x14 holds a list, and reports the
  run ready once every entry of that list is non-zero. `FUN_0002d874` and `FUN_0002d998` read each entry as an
  object with a width and a height at +0x10 and +0x12 (read from the code, test 95). Not yet known: what fills that
  list, and at what pace, so whether the wait grows with the text's length; and whether the pauses delay the
  font's work. Check: in the test PPSSPP, set a memory write breakpoint on a new run's list, and poll more lines
  without pauses (one, two and three runs).
- **Other card texts.** Live in test 92, a 15-character card showed its first 13 characters and "…", and a
  full-width space stayed a gap, matching how the engine sets them
  ([battle-screen.md](battle-screen.md#hand-cards-id13711)). The engine has drawn the texts' cross-fade during the
  hand's turn since test 95; its frame-by-frame check is listed under Battle screen above. Two things remain
  uncompared. First, a card with a line break and under 14 characters (the break is dropped, read from the code).
  Of the 11 battle characters' card lines, only SNB line 50 is such a card (read from the line files, test 96).
  SNB is side 1 in every story and other battle ([battle-flow.md](battle-flow.md#models)), so the check needs a
  free battle with SNB on side 0. Second, the window's card text against a game frame (the window draws it with the
  same `Hud::text` as `--out`, which test 32 compared). Check: deal such a card in the test PPSSPP, and capture the
  window's hand at a known frame.

## Scenes and sprites

In test 90, game frames were captured in the test PPSSPP with `t90cap.py`. A pausing breakpoint on the scene executor
`FUN_0004f674` (player in `a0`, side in `a1`, frame in `a2`) filtered on the scene player and target frame, and read
both VRAM buffers at each stop. On entry to `FUN_0004f674`, the buffers hold the frames drawn before the current scene
frame. After about ten stops, each pause made the scene skip 7 to 49 frames, hitting the same frame numbers across
repeated runs, and some breakpoints never fired. Each capture therefore records the frame passed in `a2`, and one run
cannot capture every frame. In a free battle, `FUN_0004df48` can load a scene into a different scene object from the
one that plays it, up to about 20 s earlier (line 151, test 90).

- **KYM's 變態 cut-in, frame by frame.** In a free battle, captured game frames of KYM line 150 (KYM scene 71) matched
  `--line KYM:150` within 1–3 frames at frames 1–9, 16, 23 and 37 (test 90). The black face with 目 目 appeared at the
  same position, with a mean per-channel difference of 12.4–20.2 out of 255 (mostly the HUD). At frame 45, HTG
  countered (超必殺技返し), so later frames showed her counter instead of the cut-in. Frames 45–150 are not yet
  compared. Check: capture line 150 again with side 1's gauge set to 0.
- **The stage shown again after a movie.** `MOVIE_START` (opcode 0x3A) hides the stage's parts; the next scene's
  start, a preset change and opcode 0x1B show them again (read from the code; in the engine since test 81). This is not
  yet seen live: KYM line 107 (CMN 141, movie at frame 75) did not play during test 90's free battle. Check: watch a
  movie scene into the next scene in the test PPSSPP.
- **HAV's 11 presets.** `RANDOM_MOTION` sets its row's preset (71) without a modulo; HAV has only 11 presets, so the
  game reads past the file's end: preset 71 is 3,128 bytes into a 512-byte heap block (read from the code,
  2026-12-09), so what it holds depends on the heap and cannot be read from the code. The engine takes the preset
  modulo the count. What shows then is not yet known ([stage-format.md](stage-format.md#scene-presets-stage_stage_scenebin-44-bytes-each)).
  Check: play a HAV battle in the test PPSSPP until that row is picked. The test save's free battle offers only KYM
  and HTG; its stage list was seen showing 教室, 公園（朝） and 公園（昼）, and the rest of the list was not checked
  (test 90).
- **The opcodes not A/B-tested.** 04, 0D, 0F, 1B, 2D, 30, 32, 3D, 3F, 42 and 44 ran with the files' arguments, but
  their effects were not changed and compared ([scene-opcodes.md](scene-opcodes.md#not-yet-verified)). The bone
  cameras 22 (`CAMERA_EYE_BONE`) and 25 (`CAMERA_TARGET_BONE`) were also seen doing what their arguments say: in KYM
  scene 62 they fire at frame 114 and show KYM's eye in close-up at frame 135 (test 90); they are not A/B-tested
  either, and the engine does not run them yet. Check: change an argument in the test ISO and compare, as for the ✓
  opcodes.
- **Particles, live.** The `.ame` effects are decoded from the code (2026-12-10, [particles.md](particles.md)); the
  engine does not play them yet. Not yet known: on which scene frame an effect first updates and last draws, whether it
  updates once per game frame, how the colour lerp rounds, and whether anything reads flag 0x8000000, the u16 before
  the texture index or header 0x04 / 0x08 / 0x24. In test 90, KYM scene 62 injected in place of line 66 reached frame
  135 before skips stopped capture, and a later run missed its first breakpoint at frame 113. Check: set breakpoints on
  `FUN_000dc424` and `FUN_0005e7ac` during a scene with opcode 0x2C or 0x2D (KYM 62 uses 0x2D at frame 114 for the "?",
  fading around frames 167–172), and add read watches on those fields.
- **The orbit after a rolled shot.** The roll's sign is settled (test 90, [camera-format.md](camera-format.md)). After
  a shot, the orbit camera keeps the shot's last roll and FOV (`FUN_0000b744`, `FUN_00051d3c`, read from the code; the
  engine does the same). None of the 23 scenes with a non-zero rolled shot has a `CAMERA_EYE_REL` or
  `CAMERA_TARGET_REL` after its `CAMERA_ANIM` (counted in the files, test 90). Check: capture a game frame of an orbit
  command after a rolled shot, either in the scene after KYM scene 111 (whose shots hold +14° at frames 147–177 and
  −13.5° at frames 230–239) or with a patched orbit command.
- **Culling in the engine.** The game culls faces that wind clockwise on screen in materials with flag bit 1 set
  (`FUN_000d7628`, test 90, [stage-format.md](stage-format.md)). The engine draws every face. Check: once the engine
  culls clockwise faces, compare its renders of test 90's scenes against the game captures again.
- **Stage part animations.** Read from the code (2026-12-10, [stage-format.md](stage-format.md)): a part's motion
  loops from frame 0 (or a global counter), and +0x14 ≠ 0 plays tone +0x18 of `es_s_btl` on frame +0x1C; the
  engine does neither yet. Check: NSP part 26 in the test PPSSPP should play tone 34 on its frame 2.
- **The id list of +0x7A's lines, and the theater export.** Talk-line field +0x7A adds ids to a list (`FUN_000c435c`),
  and field +0x7C is summed for the theater video export (`FUN_00059bf4`, `FUN_0001a848`; read from the code,
  2026-12-16, [talk-lines.md](talk-lines.md)). Which screen shows the id list is not yet known. Check: create a theater
  in the game, choose 動画変換, and compare the shown file sizes and running time with the sum of +0x7C.
- **`FACE_SET`'s part 3.** Part 4 (the right hand) was confirmed live: in line 554 (KYM scene 58), `FACE_SET(4, 2)` at
  frame 73 shows the pointing hand at frame 96, matching the engine (mean per-channel difference 9.5 out of 255; test
  90). Part 3 (the left hand) is not yet confirmed live: in KYM scene 114 (`FACE_SET(3, 1)` at frame 36), the HUD's 紙
  icon covered the hand at frame 117 (test 90). Check: capture a frame of KYM scene 114 after frame 36 with the left
  hand in view.
- **Both characters at a scene's start.** The engine shows both characters at every scene's start and resets
  their faces, as a scene object that becomes active does (`FUN_0004edf0`: `FUN_000289cc` shows them,
  `FUN_0005c33c` resets the face parts; read); it leaves them where they stood, where the game also puts them back in
  their formation slots (`FUN_0005c33c`) and resets a costume part (`FUN_00027dd4`), and it keeps the camera's anchor
  and lock, which the game may clear. In KYM line 151, KYM's hair appears at the bottom of the ceiling shot in the game
  just as in the engine (frames 1–9, 16, 23 and 36, test 90). Line 63 (KYM's right hand reset to pattern 0, test 78) is
  not yet compared. Check: capture KYM's line 63 in the test PPSSPP.
- **The listener's scene, the meter and the skies, against the game.** Read from the code and drawn by the engine
  since 2026-12-09: the listener's scene from the reaction tables (12 lines have one: every character's line 22 and
  MYO's line 77; [talk-lines.md](talk-lines.md)), class B's mash meter (KRN's scene 102 and KYM's scene 113;
  [scene-opcodes.md](scene-opcodes.md)), and the camera-attached stage parts (skies, far backdrops) in 15 stages
  ([stage-format.md](stage-format.md)). Test 85 rendered NSP, CTY, HOS and NSN with their skies. None is compared
  with a game frame. Check: capture MYO's line 77, KRN's scene 102 while mashing, and an NSP line in the test PPSSPP.
- **Other menu pages' sprites.** Every menu page captured in tests 84 and 89 matches its `.ama` sprites drawn with
  `ama_dump.py` (test 90, [sprite-format.md](sprite-format.md)). Not yet compared (no captures): the story animals, the
  other stories' skylines, the rank stamps, the main menu's opened columns, the title's flash, dialog kinds 8 and 9,
  and the other pages (character select, エクストラ, the net lobby). Check: capture them in the test PPSSPP.

## Menus

- **The title's cursor with a save.** With a save on the memory stick the game's title opens its choices on
  つづきから (test 84); the engine has no saves and opens on はじめから. Check: once saves are read.
- **The logo in the engine.** About 60 s after the title page appears, if no choice is made, the title fades to
  white and goes to the logo (sequence 2); moving the cursor does not reset the count. The logo runs about 12.9 s,
  and then the title opens again (test 93, [menus.md](menus.md#sequences)). The engine has no logo page, and its
  title stays. Check: once the engine has the logo page (page 0), compare it with test 93's timings.
- **The menus' animations frame by frame.** Test 93 captured the game's main menu and story list once per update
  through their intros, the main menu's leaving (8 updates), the column's chosen animation (about 10) and a story
  list move (it starts 4 updates after the press and settles in 6–10). The engine's menus were captured only every
  35–45 ms in a window, so no engine frame of these animations was compared with the game's frame. Check: give the
  engine's menus a frame-exact output (as `--out` gives the battle), then compare with test 93's captures.
- **The story list and the main menu's description against the game.** Tests 75 and 84 compared the idle story
  list on the tutorial, and test 93 the idle list on ひたぎクラブ (2.9 levels, mean). In test 93 the engine's story
  list description sat 2 pixels higher than the game's, and its main menu description (size 14) 1 pixel higher,
  with rows ending 4–5 pixels sooner, so a little narrower; why is not yet known. The game draws a rank stamp per
  story (秀 on the tutorial, and 良 on ひたぎクラブ after chapter 1, test 93); the engine draws none, as it keeps no
  ranks. 続きから始める and 最初から始める leave a story's "new" mark (`FUN_00019474`; read from the code, not seen
  live). Not compared: the other stories' captures. Check: draw the stamps once the engine keeps ranks;
  check the descriptions' y and the size 14 text's width against the font code.
- **The tutorial from はじめから.** Sequence 24 has no scene or dialog of its own: it goes straight to the tutorial
  battle, then page 24's result (read from the code). The engine plays it as the story list's chapter 0 (test 79):
  its movie, then the match, then, after a win, the main menu with no list (since test 93). Test 93 could not check
  the game's path: its save had the tutorial done. Check: play はじめから to the tutorial's end in the test PPSSPP.
- **The other chapters' movies.** Test 93 saw chapter 1's movies play where the movie table says
  ([menus.md](menus.md#story-movies)): each battle's opening, a
  won battle's after-movie, (2, 3, 2) after battle 3, and the opening again on 再戦する. Not seen live: chapters 2–5,
  the extras and movie 1 (row 11, after chapter 5's battle 3 and extra battle 3). Check: play those in the test
  PPSSPP, or log `FUN_0007a784` there.
- **The battle's end in the engine.** In the game, a won story battle plays its after-movie with no press, then
  shows Now Loading, page 0xF, a notice per character for the items opened, the autosave notice, and then the list
  over the result page. After 次へ or 再戦する come black, the save notice and a 0.5 s fade from white into the next
  movie. After a chapter's battle 3 come pages 0xF, 0x10 and 0x12 and the main menu (test 93,
  [menus.md](menus.md#after-a-story-battle)). The engine shows its 勝利 / 敗北, waits for Z, draws the list over the
  battle's last frame and fades to black once. After a win in the tutorial or a chapter's battle 3 it shows no list
  and fades to the main menu, where the game goes after its result pages (seen after chapter 1's battle 3 in test 93;
  read from the code for the tutorial). That path has unit tests (`decide_after_battle`) but was not run in the
  window: the script that played the tutorial lost it (test 93). The engine's list was not compared with the game's.
  Test 77 ran it in the window after two won battles (次へ, the main menu's confirm answered いいえ, the story list's
  answered はい), and test 93 after a lost tutorial (再戦する played the tutorial's opening movie again). The main
  menu's はい and ✕ (rows 0 and 1 open the list again on row 0, rows 2 and 3 ask as ○ does; read from the code) are
  covered by unit tests only. Which of the game's pages wait for ○ is not settled (test 93 pressed ○ every 3 s), and
  the call behind the 0.5 s white fade is not yet known. Check: once the result pages are in the engine, compare them
  and the list with test 93's captures; win the tutorial or a chapter's battle 3 in the window; find the white fade's
  call from the battle's phase 2.
- **The player's deck in chapters 1–5.** Sequence 21 takes side 0's deck from the save there (`FUN_0002ece0`); the
  engine, with no saves, gives the new game's deck for that character. Check: compare once saves are read.
- **The dialog box against the game.** Tests 76 and 84 compared the story's dialog and the main menu's quit with
  captures (mean 3.1–4.4 levels; test 84 found an unidentified 8-pixel band at rows 104 / 144). Test 93 counted, in
  the game, the updates before a dialog shows (8–18, more for longer texts), its open (about 6 updates) and its close
  (gone 13 updates after ✕; [menus.md](menus.md#the-dialog-box-page-22)). What sets the font's pace is not yet
  known, so the engine's wait (`menu::dialog_shows`) is a fit: within 1 update of the counts for the quit dialog, the
  story list's start dialog and kind 7, but 4 updates short of the game's for the two lists after a battle, which
  open over the result page. The engine's open and close were not compared with test 93's counts (the engine has no
  frame-exact output for its menus). The engine does not play the voice 0x3A, which the game's code plays at the end
  of the open table for the quit dialog and the battle-end confirms (read 2026-12-10; not heard live). Check: read
  the font renderer's per-update work; compare rows 104 and 144 against the engine's draws.
- **The button bar's text.** On the main menu and the story list, every icon and label of the engine's bar lies
  within 1 pixel of the game's (test 75 on two pages, and test 93), but the engine's labels' lit pixels are about 15
  levels darker (183–185 against 198–203, mean; test 93). The bar has no show or hide animation and is hidden while
  the main menu's movie runner is in state 5 (read). Check: compare one label's pixels with the font's outline and
  colour.
- **The menus' other pages.** What opens pages 8, 0xA, 0xB and 0x17 is not yet known (2026-12-10,
  [menus.md](menus.md)). Check: a breakpoint on `FUN_00097c50` with those pages.

## Not yet known

Open research questions, one line each; the details are in each document's own section. Most of the questions this
list held were read from the code on 2026-12-10; what is left:

- The saves: how `SDGAME.BIN` is encrypted and laid out, so the story's progress, decks and ranks can be read
  ([release.md](release.md#scope), [battle-flow.md](battle-flow.md#not-yet-known), [menus.md](menus.md)).
- Sound: the missing tones of test 52, and a sound at about 108–115 s of test 51's recording that fits no bank
  ([audio-format.md](audio-format.md#not-yet-known), [testing.md](testing.md)).
- Lighting: in Hanekawa's (TUB's) scene 52, the classroom wall about 7 % brighter at scene frames 71–120, and the
  sunlit floor and wall brighter at frames 30 and 90 (test 95; [lighting.md](lighting.md#not-yet-known)).
- Stages: what HAV shows for preset 71 ([stage-format.md](stage-format.md#not-yet-known)).
- Battle: the system lines with no reader ([battle-flow.md](battle-flow.md#not-yet-known)).
- Battle: why some deck cards play as an empty slot in a free battle, and why card 517 stopped the test PPSSPP's
  debugger (test 92, [Battle rules](#battle-rules)).
- Battle screen and font: what sets the font's pace, which decides a subtitle's first frame (scene frame 4 or 5
  with every update logged, 2 or 4 polled without pauses, test 94; what fills the list `FUN_0002d804` checks for
  each run, test 95) and a dialog's (test 93: a dialog shows after 8–18 updates, more for longer texts); and which
  of side 0's choices other than a pick on an empty slot leave the hand's chosen slot (+0x40) at 3 (tests 94, 96)
  ([battle-screen.md](battle-screen.md#not-yet-known), [font-format.md](font-format.md),
  [menus.md](menus.md#the-dialog-box-page-22)).
- Talk lines: which screen shows the id list built from field +0x7A ([talk-lines.md](talk-lines.md#not-yet-known)).
- Particles: the first and last frames of an effect, the colour rounding, the unread fields
  ([particles.md](particles.md#not-yet-known)).
- Menus: pages 8, 0xA, 0xB and 0x17; the title page's vt+0x54; what the menu manager's vt+0x54 waits for before the
  main menu or the story list fades in ([menus.md](menus.md#sequences)); and which call makes the 0.5 s fade from white into a story
  battle's opening movie (test 93, [menus.md](menus.md#after-a-story-battle)).
- What the engine does not do yet: [engine.md](engine.md#not-done-yet).
