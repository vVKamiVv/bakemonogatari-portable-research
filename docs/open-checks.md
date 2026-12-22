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
- **Volume.** The pan is settled: every sound plays centred, in the game and the engine (test 49). Test 48 measured the
  game's levels and the engine now plays them: stereo ADX at full level, mono ADX at −3 dB a side, every bank's tones at
  word 8 / 8192, the character banks included (tests 48–52; [audio-format.md](audio-format.md#levels)). The volume
  options are read from the code (2026-12-09): each 0–100 in steps of 20, applied as option / 100 (the streams through
  `adxt_SetOutVol` in 0.1 dB, the tones on their channel 2); BGM covers the BGM, the ambience, the movies' sound and
  `B_KYM_370`, voice the talk and system voices, effects the `es_s_*` tones ([audio-format.md](audio-format.md#levels)).
  The exact formula from an option to a level is read too (2026-12-10, [audio-format.md](audio-format.md#levels)). Test
  87 lowered the options in the test PPSSPP: the effect channel went to 26,214 and 19,660 at 80 and 60, and the BGM
  option handed −19 and −44 (0.1 dB) to the ADX library, as read. The engine has no options and plays at 100. Still
  open: the level in the output with an option lowered. Check: set an option lower, record with `DumpAudio`, and fit.
- **Which voice file a line plays.** The engine plays voice category 0 entry +0x6E of the line; 3,970 of the 3,981
  voiced lines name a file in the speaker's own folder (read from the line files). Read from the code
  (2026-12-09): the battle's voices are loaded before the match (`FUN_00033d28`) and play from memory, which is why no
  call to the stream opener `FUN_00010be4` was seen; voice entries 3749–3758 and 3998–4007 stream instead, from the same
  category 0 entry, so the file is the same either way (`FUN_000342fc`, read 2026-12-10). KYM's lines 43–52 and TUB's
  line 43 play `<CHR>_R_SPRO_001.adx`, 44.1 kHz stereo soundtracks of CMN scene 136
  ([talk-lines.md](talk-lines.md#checked), [audio-format.md](audio-format.md#how-the-game-plays-sound)). Not fitted to a
  recording. Check: fit those lines' files to a `DumpAudio` recording, as test 48 fitted 11 voice files.
- **The PS-ADPCM rounding.** The engine rounds a tone's prediction as (h1 · k1 + h2 · k2 + 32) >> 6; ffmpeg's
  decode differs from it by up to 60. Which rounding the PSP's SPU uses is not yet known
  ([audio-format.md](audio-format.md)). Check: not yet planned.
- **The BGM around movies and menus.** The main menu and most pages play BGM 1 (`bgm01_efx`, category 29 entry 1;
  `FUN_0009744c(0)` → `FUN_00033c28`), a match's end plays 0x1A after a win or 0x1B after a loss (`FUN_00041534`), and a
  movie's sound replaces the BGM stream (stream 0 of `DAT_00176540`); all read from the code, and the engine plays them
  so since test 80. Test 86's log saw a lost match's end play 0x1B in the game, and test 87's the menus' BGM 1 (also on
  coming back from a battle) with no BGM request at the title. Test 87 fitted the engine's taps: the main menu plays
  `bgm01_efx` and a lost match's end `bgm16_efx` (0x1B), each at gain 1.0000 and explaining 99.9–100 %. Not fitted: the
  title movie's sound, a story movie's, and a won match's end (0x1A). Check: fit those files to a tap of a story battle
  won in the window.
- **The navigator's voices in the engine.** The engine plays them since test 99, at the title, the logo page, the main
  menu, the story list and the dialogs ([menus.md](menus.md#navigator-voices)). They were checked by their number and
  file only, not by ear, and not line by line against test 87's log. Whether the start of a match stops a voice in the
  game is not yet known; the engine stops every sound there. Left out: the greetings of 24 and 25 December, the voices
  of refused items, the save's navigator and its visit count, and an `audio.wav` for `--menu --out`. Check: run
  `--menu --window`, compare the printed voices with test 87's log, and start a match while a voice plays.
- **When a round's BGM starts again.** The game starts the battle BGM in step 0xF of a round's set-up
  (`FUN_00043398`, read from the code). The engine starts it on the start line's frame 3. The game's own sound was not
  measured there, nor how long the stream takes to load. Check: record a round's change with `DumpAudio`, with every
  update logged.

## Start screen and match end

- **A double-click start, at the desktop.** `start_test.py` starts the unzipped program as a double-click does (no
  options, its own folder, Explorer's environment) on a desktop of its own and without a console window; test 82 ran
  it again on the build that opens on the title: the title movie's first frame after 2.1 s, Esc, exit code 0. Not
  covered: the console window a real double-click opens (on the test machine Windows hands it to Windows Terminal,
  test 47), and whether the program's window then takes focus. This needs a person at the desktop. Check:
  double-click the unzipped program with the two files beside it.
- **A window that never showed its first scene.** In test 99, one run of `--battle 0:0 --window` stopped before its
  first scene: nothing was printed after the sound's line, and Esc did nothing. It did not come back in 34 more
  starts. The test script hid and showed the window at that moment, so a lost first repaint is likely, but not proven.
  Check: if it comes back, look at the redraw requested when the window opens (`request_redraw` after `resumed`).

## Battle rules

Test 88 settled these checks: L and R, the race line after a won attack, a CPU's landed press, the cut-in
threshold, side 0's interrupt timing, what sets battle +0xC, setup word 12, and a combo past 9. It also saw no read of
the system lines without a known reader in a whole match; what they are for is still open
([Not yet known](#not-yet-known), [battle-flow.md](battle-flow.md), [battle-screen.md](battle-screen.md)). Test 97
settled a CPU press that misses and side 0's line after a lost attack ([battle-flow.md](battle-flow.md#specials)). Test
98 settled side 0's counter, its lines after a race as the defender (39, 40), and both answers to a missed press: side
0's △, and a CPU's special with its AI odds patched in memory
([battle-flow.md](battle-flow.md#drawing-and-the-cpus-choice)). Test 99 settled a CPU's answer at its own odds, and the
frames on which a CPU's cut-in card and its special cut a card
([battle-flow.md](battle-flow.md#drawing-and-the-cpus-choice)). It also settled the waits between most scenes and the
round's end with the replay offer ([battle-flow.md](battle-flow.md#the-round)). Still open:

- **The free battle's events by number.** Test 88 logged a free battle's slot plays and ambience starts, and they
  fit the intro read from the code. Breakpoints on `FUN_00037eac`, `FUN_00031a94` and `FUN_00042390` did not fire
  in that run, so events 0–4 and the intro's steps are still known from the code only. The engine has no free
  battles. Check: break inside those functions rather than on their first instruction.
- **The waits between scenes.** The engine follows the waits that tests 96–99 logged
  ([battle-flow.md](battle-flow.md#the-round)). These parts are not certain:
  - *A CPU's special in a new turn.* The engine waits 6 updates before it. In the logs, the full wait of 6 was seen only
    after a race (once for TUB, once for KYM). TUB's other specials cut a scene short or played in the tutorial.
  - *The loser's line* came after 17 updates five times and after 18 four times (tests 96, 98 and 99). The engine
    uses 17. The game asks for the line 1 update later in some rounds; why is not yet known.
  - *Two late lines.* KYM's line 55 and TUB's line 55 finished 1 update later than the rule for a voice's end gives
    ([scene-opcodes.md](scene-opcodes.md#how-scenes-run)). Why is not yet known.

  Check: log a CPU's special after a combo, and those two lines again.
- **A scene with a movie, or with the listener's voice.** A scene waits for its movie's end
  ([scene-opcodes.md](scene-opcodes.md#how-scenes-run)). The rule ⌈start + length⌉ + 2 fits the one that was logged,
  TUB's line 67 (update 153). By the code the scene also waits for the listener's voice (opcode 0x44, 12 lines). The
  engine neither plays nor counts that voice. Check: log the finished flag through two more lines with movies (lines
  78 and 107) and one line with a listener's voice.
- **A round's end and start in the engine** ([battle-flow.md](battle-flow.md#between-rounds)). The engine plays the
  loser's line, the round card and the clear colour since test 99. Not seen in the game yet, or not the same:
  - *The end without the replay offer.* The next round starts 91 updates after the loser's line does. This is read from
    the code only.
  - *A long loser's line* (KYM's line 14 lasts 158 frames, HTG's line 12 lasts 127). The engine ends the round 2 updates
    after the line is finished; by the code the game waits about 4 updates more. None was rendered or seen live.
  - *Other characters' lines.* Only KYM's and TUB's (CMN 143, and KYM's CMN 105) were seen live. KAB's 46 was
    rendered in the engine only.
  - *KAB's start line.* The game plays line 45 there (`FUN_0004c1ec`, read from the code). The engine plays line 8.
  - *One update of clear colour* before the loser's line (seen in tests 98 and 99). The engine does not draw it.
  - *The clear colour* comes from the last scene's preset. A few presets have another colour than the rest of their
    stage. No round that ended on one was compared.
  - *Not in the engine:* the reversal and its line, the winner's line, the match's end (phase 6) and the replay offer.

  Check: end a round live with nothing recorded, and capture a round's end in a match with KAB.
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

- **The banner on a combo starter dealt by the game.** Side 0's plain cards (test 94) and its combo lines (test 99)
  are settled with every update logged, and the engine follows both
  ([battle-screen.md](battle-screen.md#hand-cards-id13711)). In test 99 the starter's own banner was off: its type icon
  never faded and its 属性 row started near frame 28. The test had rewritten side 0's deck but not the cards already
  dealt, so the hand's icon did not match the line's type. After a missed sequence, side 0's 属性 row also played once
  more over TUB's card. The engine gives the starter a plain card's banner (the row on 37, the icon's fade on 88–91)
  and does not play the row again. Whether either belongs to the game or to the test is not yet known. The hand during
  a cut-in card of side 0's was not seen either, and the engine draws none there. The engine's window decide was seen
  for one pick only, not compared with a game frame (test 94). Check: play a combo from a starter that the game dealt,
  land it once and miss it once, play a cut-in card, and log every update.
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
- **Round 1's start.** From round 2 on, the clear colour, the title, 開始 and the battle screen's return are settled
  (tests 96, 98 and 99), and the engine follows them ([battle-screen.md](battle-screen.md#other-widgets-read)). The
  game runs the same code before round 1, so it may show the clear colour there too, and bring the battle screen back
  on the start line's frame 2. No capture shows it. The engine shows round 1's title at once, and the line and the
  battle screen together on update 60. Check: log and capture the first 70 updates of a match.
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
- **The bar-tip icon and the gauges' anims, against game frames.** The icon's states and their anims, and the gauges'
  anims at 250, 500 and 1000, are read from the code and drawn by the engine since 2026-12-09
  ([battle-screen.md](battle-screen.md#bar)); test 85's `--out` render shows them (the icon's anims, a full gauge's
  burst). These were not compared with a game frame. The engine also leaves out the shake that the game adds to the
  icon's place (the widget's +0x18 / +0x1C, read from the code). A gauge written through the debugger (player +0x10) is
  not redrawn (test 97), because the gauge widget draws its own copy of the value (widget +0x20, set by `FUN_00073bb0`;
  read from the code). Check: screenshots of the icon after a push and of a gauge filled by play in the test PPSSPP,
  compared with `--out`.
- **Line 4, the used-up marks and the CPU's answer in the window.** The engine showed line 4 after a missed press, the
  used-up marks and their replay at a round's start in `--out` only (tests 97 and 98), and the CPU's answer to a missed
  press only through a test build whose side 0 missed every press (test 98). In test 99 the window ran whole matches
  with posted keys, but these moments were not watched. Check: run `--battle 0:0 --window` with posted keys, start a
  special with C, and miss a press while the CPU's gauge is full and its +0x28 clear. Watch the mark, line 4 and the
  answer; then play into round 2.
- **A prompt's first update.** The game starts a timed press's or a sequence's prompt on the update before the scene's
  frame 0 (tests 55 and 99). The engine shows it from frame 0 on. The later frames agree. Check: draw the prompt one
  update earlier, and compare it with test 99's run d1.
- **The combo counter's play-in and side 1.** The digits' 20-frame play-in is not compared frame by frame, and side
  1's counter, drawn 300 pixels to the right, is checked by eye in the engine only (test 37). Check: screenshots
  during a CPU combo (seen live in test 66) compared with `--out`.
- **Name plates in other battles.** Test 38 saw the plates stay hidden in the tutorial only (the code path is the
  same). Check: test 38's polling with another CPU swapped in, as in test 68.
- **A lost race in the engine.** Test 99 settled the race's frames with every update logged, and the engine follows
  them ([battle-screen.md](battle-screen.md#other-widgets-read)). Its frames were compared for the start and for a race
  side 0 won. The loss (負, the prompts breaking) was logged in the game, but the engine's own side 0 wins its races.
  Check: lose a race in the window and compare its frames with the captures of test 98's run A.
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
- **The subtitle's first frame.** The game shows a subtitle once the font has rendered its page (`FUN_00021628` waits on
  `FUN_00021ee8` → `FUN_0002d804`, read from the code). Each page's flag at +0x68 marks it as rendered: `FUN_000214b0`
  sets it once `FUN_00021ee8` reports every text run in the page's run list (+0x14 to +0x18) ready, and `FUN_00021628`
  draws nothing while that flag is clear (read from the code). With every update logged (tests 94, 95 and 99), page 0's
  flag was set on frames 2 to 15 of the new scene, later for a longer text or one with more runs. The engine shows the
  subtitle from 0.23 frames a character and 0.55 a run (`hud::subtitle_shows`, a shortcut). That fit gives the logged
  frame for the six lines that were told apart ([battle-screen.md](battle-screen.md#other-widgets-read)). It misses one
  play: the first card of round 2 in test 99's run c1, a one-run line, showed on frame 20. Memory polled without
  breakpoints (about 8 polls a second, test 94) saw the flag set on frame 2 of a line with one run and on frame 4 of one
  with three, 1–2 frames sooner than with the pauses, so against a game running without pauses the engine may be a few
  frames late. `FUN_0002d804` follows the run's +0x10 to an object whose +0x14 holds a list, and reports the run ready
  once every entry of that list is non-zero. `FUN_0002d874` and `FUN_0002d998` read each entry as an object with a width
  and a height at +0x10 and +0x12 (read from the code, test 95). Not yet known: what fills that list, and at what pace;
  why a round's first card can take longer; and whether the pauses delay the font's work. Check: in the test PPSSPP, set
  a memory write breakpoint on a new run's list, and poll more lines without pauses (one, two and three runs).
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
- **What closed the brightness gap of the tutorial's stage.** With the engine of test 95 the game's stage was about 4
  levels brighter in TUB scene 52; with the engine of test 99 the brightness agrees within 0.5 % on frames 71–119
  ([lighting.md](lighting.md)). The alpha test altered the most pixels there, but the scene was not rendered with that
  change alone. Check: render the scene with the alpha test off, and compare the brightness.
- **The stage shown again after a movie.** `MOVIE_START` (opcode 0x3A) hides the stage's parts; the next scene's
  start, a preset change and opcode 0x1B show them again (read from the code; in the engine since test 81). This is not
  yet seen live: KYM line 107 (CMN 141, movie at frame 75) did not play during test 90's free battle. Check: watch a
  movie scene into the next scene in the test PPSSPP.
- **HAV's 11 presets.** `RANDOM_MOTION` sets its row's preset (71) without a modulo; HAV has only 11 presets, so the
  game reads past the file's end: preset 71 is 3,128 bytes into a 512-byte heap block (read from the code,
  2026-12-09), so what it holds depends on the heap and cannot be read from the code. The engine takes the preset
  modulo the count. What shows then is not yet known
  ([stage-format.md](stage-format.md#scene-presets-stage_stage_scenebin-44-bytes-each)). Check: play a HAV battle in the
  test PPSSPP until that row is picked. The test save's free battle offers only KYM and HTG; its stage list was seen
  showing 教室, 公園（朝） and 公園（昼）, and the rest of the list was not checked (test 90).
- **The opcodes not A/B-tested.** 04, 0D, 0F, 1B, 30, 32, 36, 37, 3D, 3F and 44 ran with the files' arguments, but
  their effects were not changed and compared ([scene-opcodes.md](scene-opcodes.md#not-yet-verified)). 22, 25, 2C, 2D,
  31, 40 and 42 were also seen doing what their arguments say; they are not A/B-tested either. Check: change an
  argument in the test ISO and compare, as for the ✓ opcodes.
- **Four opcodes the engine skips.** `LOOK_AT` (0x30, 151 uses; it moves the pupils by the eye material's texture
  offset, `FUN_00027f6c`), `VOICE_START_TABLE` (0x44, 12), `CHAR_TINT` (0x31, 5) and `CAMERA_YAW_EX` (0x2A, 3). All four
  are read from the code ([scene-opcodes.md](scene-opcodes.md#opcode-table)). Check: once the engine runs them, compare
  a close-up with `LOOK_AT`, KYM scene 60 (the tint) and NAD scene 50 (the yaw) with the game.
- **Two opcodes the engine runs from the code only.** `FACE_SET_TABLE` (0x3D; for example HTG scene 67, NAD scene 59,
  TUB scene 103) was not compared with the game. `CAMERA_ANIM_CHAR` (0x42) was compared for row 3 only (CMN 105); rows
  0–2 are used by CMN 100–104 and 108. Check: capture TUB scene 103 for the face, and a free battle's intro (CMN
  100–102) for the camera.
- **Particles, live.** The engine plays the `.ame` effects since test 99 ([particles.md](particles.md#in-the-engine)).
  KYM scene 62's "?" matches the game in place, look and time (frames 116–175), and KYM scene 54's streaks match in look
  and coverage. Still open:
  - *The other effects.* MYO 101, HTG 68, SNB 14, 100, 102 and 103, BLK 102 and KYM 103 were rendered and looked at, but
    not compared with the game.
  - *An effect that starts with its scene.* In 2 of 3 plays of KYM scene 54 the game shows streaks on frame 0 already,
    where the engine shows almost none. The game may give such an effect one more update. The engine places the commands
    of the setup pass by frame 0's pose (a shortcut).
  - *The mash scale* (MYO 101 only): the engine was run without presses, so only scale 1 was drawn.
  - *The last frame drawn.* By the code it is start + duration − 1; it was not timed in the game.
  - *An effect on a bone* (0x2D). By the code it reads the bone's place from the frame before. No capture tells this
    from the same frame's place.
  - *Role 1 and the window.* The mirroring of effects was not rendered, and the effects were looked at in `--out` only.
  - *Left out:* the game's one limit of 1,024 particles for all effects together, and the spin sign that a particle
    spawned at a death keeps.

  Check: capture MYO scene 101 on frames 55–138, once without a press and once each with 6, 12 and 18 presses. Read the
  particle pool in memory on KYM scene 54's frame 0. Log `FUN_000dc424` and `FUN_0005e7ac` in a scene with opcode 0x2C
  or 0x2D, and add read watches on the fields that no code was seen to read
  ([particles.md](particles.md#not-yet-known)).
- **Bone cameras (opcodes 22 and 25).** The engine runs them since test 99. KYM scene 62's frame 135 matches test 90's
  capture (mean difference 1.6 of 255). By the code, a command reads the bone's place from the frame before. That
  capture cannot confirm it, because KYM stands still there. The blend and the follow (MYO scene 106 only) were checked
  by a unit test and by eye, and the mirroring for role 1 was not rendered. Check: capture a scene whose character moves
  at the command: KYM 52 frame 40, HTG 67 frame 100, NAD 59 frame 170, TUB 54 frame 50 or MYO 54 frame 110; and MYO 106
  on frames 10–40.
- **A small camera shift after a random preset.** In test 99, KYM scene 61's background stood (0.3, 1.0) pixels beside
  the engine's. `CAMERA_EYE_REL` and `CAMERA_TARGET_REL` keep a trace of the camera before them, and scene 71, which
  plays before scene 61, takes a random stage preset. Only cameras 12 and 35 give this shift (computed;
  [camera-format.md](camera-format.md#the-view)). Which preset the game took was not seen. Check: log the preset that
  scene 71 sets, together with the camera of scene 61.
- **A hard edge in SNB's scene 103.** In the engine, the yellow light has a vertical edge at x 288 (of 480) on frames
  60–114, when the scene follows SNB scene 102 (`--battle other:3 --seed 4`). Rendered alone, the scene has no such
  edge. Whether the game shows it is not yet known. Check: capture SNB's special in the test PPSSPP.
- **A thin line at twice the game's size.** At 960 × 544, the BANPRESTO and Dimps logos have a thin grey line along
  their right and bottom edges: the engine's sprite sampling reads one texel past the picture. The line at y 124 on the
  main menu, at the skyline's top edge, looks like the same fault, but was not checked. Check: keep the sampling inside
  the sprite's rectangle, and compare both again at 480 × 272.
- **Stage parts, against the game.** The engine does these from the code since test 99
  ([stage-format.md](stage-format.md#layouts-stage_stageamb-40-entries)). Culling and the alpha test match the game's
  captures on 教室 (CLS). No capture shows the rest:
  - parts turned to the camera (modes 1 and 2). On CLS only presets 46, 66 and 75 have them;
  - the parts' motions, their tones and the texture scroll. NSP preset 69, SRM preset 38 and the sky of NSP preset 7
    have them;
  - the stage's yaw (MYO scene 58 only; an angle set at once, a1 ≤ 0, does nothing in the engine, and no scene has it);
  - the drawing order of transparent meshes, farthest first (BRD preset 12 and NSP preset 12 change with it);
  - the turn of an attached part's place about the world's origin (ROU part 5, BRD part 9, HOS part 6), which is
    inferred from the code.

  All 1,226 stage presets were rendered before and after the change. 923 changed, and about 50 of them, the largest
  changes, were looked at. Check: capture TUB scene 58 on CLS (preset 46), a match on NSP and one on SRM, and MYO scene
  58.
- **Stage details that differ from the game or are not proven.** CTY's backdrops start from a global counter. In the
  game it runs from the match's start, in the engine from the scene player's start. By the code, one texture offset can
  stay set after the transparent pass (`FUN_000d7c9c`) and shift a later material for one draw; this was not
  reproduced. The code also has the parts' camera modes for characters (`FUN_00026f3c`, +0x270); what sets them is not
  yet known. The stage's motions and scroll past a scene's `END` were not compared with the game. Check: watch a sky
  past a scene's `END` in both, and set a write watch on a character's +0x270.
- **Commands listed after a later one.** By the code (`FUN_0004f674`) they never run, and the engine leaves them out
  since test 99 ([scene-opcodes.md](scene-opcodes.md#how-scenes-run)). Two talk lines look different because of it:
  KAN's line 3 opens on the character's hand instead of an empty screen, and TUB's line 91 shows the bright classroom.
  Not compared with the game. Check: capture both lines.
- **The stage under a round's title.** The engine holds the round's first scene on frame 0 while the title shows, so
  moving stage parts stand still there. What the game's stage does then was not looked at. Check: watch a round's
  title on a stage with moving parts, such as NSP.
- **The eyes' place.** The engine draws an eye pattern at its own record's position since test 99. That matches the
  captures for KYM and TUB. The other characters were not compared. It takes the `_EYE` node as not turned or scaled by
  itself; no motion file has a track for that node (all 3,925 searched). Check: compare a close-up of HTG or MYO with an
  eye pattern of 1 or more.
- **The id list of +0x7A's lines, and the theater export.** Talk-line field +0x7A adds ids to a list (`FUN_000c435c`),
  and field +0x7C is summed for the theater video export (`FUN_00059bf4`, `FUN_0001a848`; read from the code,
  2026-12-16, [talk-lines.md](talk-lines.md)). Which screen shows the id list is not yet known. Check: create a theater
  in the game, choose 動画変換, and compare the shown file sizes and running time with the sum of +0x7C.
- **`FACE_SET`'s part 3.** Part 4 (the right hand) was confirmed live: in line 554 (KYM scene 58), `FACE_SET(4, 2)` at
  frame 73 shows the pointing hand at frame 96, matching the engine (mean per-channel difference 9.5 out of 255; test
  90). Part 3 (the left hand) is not yet confirmed live: in KYM scene 114 (`FACE_SET(3, 1)` at frame 36), the HUD's 紙
  icon covered the hand at frame 117 (test 90). Check: capture a frame of KYM scene 114 after frame 36 with the left
  hand in view.
- **Both characters at a scene's start.** The engine shows both characters at every scene's start and resets their
  faces, as a scene object that becomes active does (`FUN_0004edf0`: `FUN_000289cc` shows them, `FUN_0005c33c` resets
  the face parts; read); it leaves them where they stood, where the game also puts them back in their formation slots
  (`FUN_0005c33c`) and resets a costume part (`FUN_00027dd4`), and it keeps the camera's anchor and lock, which the game
  may clear. It also applies the current preset's layout again, not preset 0's (a shortcut). In KYM line 151, KYM's hair
  appears at the bottom of the ceiling shot in the game just as in the engine (frames 1–9, 16, 23 and 36, test 90). Line
  63 (KYM's right hand reset to pattern 0, test 78) is not yet compared. Check: capture KYM's line 63 in the test
  PPSSPP.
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
- **The logo page in the engine.** The engine has it since test 99 ([menus.md](menus.md#the-logo-page-0)). The title's
  fade to white and the first logo's fade in match test 93's captures on every update. The other three logos, how long
  each stays, and the skip on START or ○ are read from the code only. The game showed 7 white frames before the first
  logo, the engine shows 2; loading is a likely cause, not read. The copyright notice of the first start and the game's
  boot screens are left out. Check: capture the whole logo page once per update, and once more with ○ pressed on each
  logo.
- **The menus' animations, what is left.** Test 99 compared the engine's menus (`--menu --out`) with test 93's captures,
  update by update, and almost all fit ([menus.md](menus.md#in-the-engine)). Left over:
  - *The quit dialog's cursor.* On one update the game shows the move one update later than the engine. When the game
    samples the pad is a likely cause, not proven.
  - *The story list's glow and "new" mark.* They are loops of 61 updates. Where they stand depends on how long the list
    was open, so four updates of the story dialog do not fit.
  - *The story list's intro* is 8 updates longer in the captures because of a rank stamp. The engine has no ranks.
  - *The story dialog's はい and いいえ.* What the page behind does after the box closes is assumed to be as in the quit
    dialog.
  - *The main menu's closing flag* (+0x90). The game reads it one update after it is set, so the fade starts one update
    later than the story list's. This was measured in 2 runs; the flag is from the code, its order is not proven.
  - *Loading.* The game shows Now Loading between the screens. The engine shows 2 black frames.

  Check: repeat the quit capture a few times, and capture the story dialog's two answers once per update.
- **The story list and the main menu's description against the game.** Tests 75 and 84 compared the idle story list on
  the tutorial, and test 93 the idle list on ひたぎクラブ (2.9 levels, mean). In test 93 the engine's story list description
  sat 2 pixels higher than the game's, and its main menu description (size 14) 1 pixel higher, with rows ending 4–5
  pixels sooner, so a little narrower; why is not yet known. Test 99 found the same heights again. The description's
  timing differs too: the game hides it for 36 updates after the main menu's intro, the engine does not. A sub-item's
  description shows 6 updates after ○ in the game and 11 in the engine. The game draws a rank stamp per story (秀 on the
  tutorial, and 良 on ひたぎクラブ after chapter 1, test 93); the engine draws none, as it keeps no ranks. 続きから始める and
  最初から始める leave a story's "new" mark (`FUN_00019474`; read from the code, not seen live). Not compared: the other
  stories' captures. Check: draw the stamps once the engine keeps ranks; check the descriptions' y and the size 14
  text's width against the font code.
- **The tutorial from はじめから.** Sequence 24 has no scene or dialog of its own: it goes straight to the tutorial
  battle, then page 24's result (read from the code). The engine plays it as the story list's chapter 0 (test 79):
  its movie, then the match, then, after a win, the main menu with no list (since test 93). Test 93 could not check
  the game's path: its save had the tutorial done. Check: play はじめから to the tutorial's end in the test PPSSPP.
- **The other chapters' movies.** Test 93 saw chapter 1's movies play where the movie table says
  ([menus.md](menus.md#story-movies)): each battle's opening, a won battle's after-movie, (2, 3, 2) after battle 3, and
  the opening again on 再戦する. Not seen live: chapters 2–5, the extras and movie 1 (row 11, after chapter 5's battle 3 and
  extra battle 3). Check: play those in the test PPSSPP, or log `FUN_0007a784` there.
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
  known, so the engine's wait (`menu::dialog_shows`) is a fit: 1 + the characters / 3, rounded up. It is exact for the
  quit dialog and the story list's start dialog, 1 update short for kind 7, and about 4 short for the two lists after a
  battle, which open over the result page. The open and close of the quit and story dialogs fit test 93's captures (test
  99). The engine plays the voice 0x3A at the end of the open table since test 99, as the game's code does; it was not
  heard live. Check: read the font renderer's per-update work; compare rows 104 and 144 against the engine's draws.
- **The button bar's text.** On the main menu and the story list, every icon and label of the engine's bar lies
  within 1 pixel of the game's (test 75 on two pages, and test 93), but the engine's labels' lit pixels are about 15
  levels darker (183–185 against 198–203, mean; test 93). Since test 99 the menus' texts have no outline, as in the game
  (zooms of test 93's captures); the labels' level was not measured again. The bar has no show or hide animation and is
  hidden while the main menu's movie runner is in state 5 (read). Check: measure the labels again with the engine as it
  is now.
- **The menus' other pages.** What opens pages 8, 0xA, 0xB and 0x17 is not yet known (2026-12-10,
  [menus.md](menus.md)). Check: a breakpoint on `FUN_00097c50` with those pages.

## Not yet known

Open research questions, one line each; the details are in each document's own section. Most of the questions this
list held were read from the code on 2026-12-10; what is left:

- The saves: how `SDGAME.BIN` is encrypted and laid out, so the story's progress, decks and ranks can be read
  ([release.md](release.md#scope), [battle-flow.md](battle-flow.md#not-yet-known), [menus.md](menus.md)).
- Sound: the missing tones of test 52, and a sound at about 108–115 s of test 51's recording that fits no bank
  ([audio-format.md](audio-format.md#not-yet-known), [testing.md](testing.md)).
- Stages: what HAV shows for preset 71 ([stage-format.md](stage-format.md#not-yet-known)).
- Battle: what the system lines that no match reads are for: 15–17 and 22 of every character, and 43 of all but KYM
  (test 88, [battle-flow.md](battle-flow.md#not-yet-known)).
- Battle: why side 1 skips state 1 in the turn after its own reply, why the loser's line comes 1 update later in some
  rounds than in others, and why two voiced lines finished 1 update late ([battle-flow.md](battle-flow.md#the-round)).
- Battle: why some deck cards play as an empty slot in a free battle, and why card 517 stopped the test PPSSPP's
  debugger (test 92, [Battle rules](#battle-rules)).
- Battle screen and font: what sets the font's pace, which decides a subtitle's first frame (scene frames 2 to 15,
  once 20, with every update logged, tests 94, 95 and 99; 2 or 4 polled without pauses, test 94; what fills the list
  `FUN_0002d804` checks for each run, test 95) and a dialog's (test 93: a dialog shows after 8–18 updates, more for
  longer texts); and which of side 0's choices other than a pick on an empty slot leave the hand's chosen slot (+0x40)
  at 3 (tests 94, 96) ([battle-screen.md](battle-screen.md#not-yet-known), [font-format.md](font-format.md),
  [menus.md](menus.md#the-dialog-box-page-22)).
- Talk lines: which screen shows the id list built from field +0x7A ([talk-lines.md](talk-lines.md#not-yet-known)).
- Particles: whether an effect that starts with its scene gets one more update, the last frame drawn, the unread fields
  ([particles.md](particles.md#not-yet-known)).
- Menus: pages 8, 0xA, 0xB and 0x17; the title page's vt+0x54; what the menu manager's vt+0x54 waits for before the
  main menu or the story list fades in ([menus.md](menus.md#sequences)); and which call makes the 0.5 s fade from white
  into a story battle's opening movie (test 93, [menus.md](menus.md#after-a-story-battle)).
- What the engine does not do yet: [engine.md](engine.md#not-done-yet).
