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
  option handed −19 and −44 (0.1 dB) to the ADX library, as read. Test 101 recorded the output with
  the effect option at 80: the effects had 0.8 of their full level, as read. The engine has no options and plays at 100.
  Still open: the output with the BGM or the voice option lowered. Check: set one of them lower, record with
  `DumpAudio`, and fit.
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
threshold, side 0's interrupt timing, what sets battle +0xC, setup word 12, and a combo past 9
([battle-flow.md](battle-flow.md), [battle-screen.md](battle-screen.md)). Test 97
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
  - *The loser's line* came after 17 updates five times and after 18 updates four times (tests 96, 98 and 99). The
    engine always uses 17. By the code the game looks for a round's winner only on every second update, which would
    explain both numbers (test 101). This was checked against the three logged round ends whose round starts in the same
    log. Two of them fit. The third is 1 update off, and no update was found missing in its log.
  - *Voices that end just under a whole update.* The game finishes KYM's line 55 and TUB's line 55 1 update later than
    the engine. The formula ⌈start + length + 0.19⌉ gives all 18 voice ends that were logged in one run, these two
    included. It is a fit and was not tried on another run (test 101,
    [scene-opcodes.md](scene-opcodes.md#how-scenes-run)).

  Check, in the same order: log a CPU's special after a combo. Log the step of phase 4 (the word at +4 of
  `FUN_00048550`'s argument) on every update through a few round ends. Compare the 0.19 formula with the voiced lines of
  another run.
- **A scene with a movie, or with the listener's voice.** A scene waits for its movie's end
  ([scene-opcodes.md](scene-opcodes.md#how-scenes-run)). The rule ⌈start + length⌉ + 2 fits the one that was logged,
  TUB's line 67 (update 153). By the code, a scene whose `END` has a0 ≥ 0 also waits for the listener's voice (opcode
  0x44). Only CMN scenes 103 and 108 have both. The engine follows this since test 100. Check: log the finished flag
  through two more lines with movies (lines 78 and 107) and line 6 or 7 of any character (scenes CMN 103 and 108).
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
- **A deck that runs out, and card 517.** Test 92 filled side 0's deck with copies of one card in a free battle and left
  two things to explain:
  - *An empty card.* The front card showed "……", the text of an empty slot, and the turn played CMN scene 135. By the
    code nothing was wrong with the card. Each side can play its 30 cards once a round, and the round had probably used
    them up (inferred; [battle-flow.md](battle-flow.md#scene-slots), test 101).
  - *A stopped debugger.* With card 517 (KYM line 571) in the deck, the test PPSSPP stopped answering its debugger after
    about 70 s. The line's class is 0, so the deck editor never offers it, as with 13 other lines of KYM's
    ([battle-flow.md](battle-flow.md#decks)). Nothing else unusual was found in its data. The emulator has also stopped
    in the same way without that card (test 101). So the fault is probably the emulator's or the logger's (inferred).

  Check: play a round past 30 cards without changing the deck, and play card 517 with no logger running.
- **The titles for a character's own lines.** Six titles depend on talk-line field +0x7A (read from the code in test
  101, [talk-lines.md](talk-lines.md#titles-for-a-characters-own-lines)). None of them was seen live. Check: play three
  of HTG's marked lines as one combo, and look for the title ツンドラ in the notices after the battle.
- **A combo longer than 15 lines.** The result page names a round's longest combo only for 2 to 15 lines
  (貮連撃 … 拾伍連撃, [battle-flow.md](battle-flow.md#after-a-match-the-result-numbers)), and the rank's combo bonus
  covers 2 to 15 lines (10–15 → 500, [menus.md](menus.md#after-a-story-battle)). Test 88 played a 16-line combo,
  but its round's result page was not captured. Check: read the page after such a round.

## Battle screen

- **The banner on a combo starter dealt by the game.** Side 0's plain cards (test 94) and its combo lines (test 99) are
  settled with every update logged, and the engine follows both
  ([battle-screen.md](battle-screen.md#hand-cards-id13711)). Left over:
  - *The starter's banner.* In test 99 it was off, because the test had rewritten the deck but not the cards already
    dealt (read from the code, test 101). So a starter that the game dealt should have a plain card's banner, as the
    engine draws it. This was not seen live.
  - *After a missed sequence.* In test 99 side 0's 属性 row played once more over TUB's card. That is the game's own (read
    from the code, test 101). With a card that the game dealt, the type icon should play again too (inferred, not seen
    live). The engine plays neither of them again.
  - *A cut-in card of side 0's.* What the hand does during it was not seen. The engine draws no hand there.
  - *The decide in the engine's window* was seen for one pick only, and was not compared with a game frame (test 94).

  Check: play a combo from a starter that the game dealt, land it once and miss it once, play a cut-in card, and log
  every update.
- **The hand's short form of the decide.** After a pick the hand plays the decide (its state 5), which normally lasts 30
  updates. When the hand's chosen slot (widget +0x40) is 3, it lasts only 5. By the code this happens when △ starts a
  special or a counter, and when a round's end closes the hand (test 101,
  [battle-screen.md](battle-screen.md#hand-cards-id13711)). Only two other cases were logged: ✕ (test 101) and the
  time-out on an empty slot (test 96). Check: log the hand's state (widget +0xC) and +0x40 on every update while △
  starts a special, and at a round's end.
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
- **The battle's result pages.** After a match, the game shows page 0xF (time, awards, verdict stamp, and doughnuts).
  Depending on the battle, it then shows page 0x10, page 24 after the tutorial, and page 0x12, followed by the save
  (read from the code; [menus.md](menus.md#after-a-story-battle),
  [battle-flow.md](battle-flow.md#after-a-match-the-result-numbers)). The stamps (ID14141 anims 0x43–0x47: 可, 良, 優, 秀,
  不可) and the doughnuts (ID14139 anims 1–5: +0, +2, +3, +5, +10) were drawn from the files (test 91). Live, test 66 saw
  the loss stamp (recorded as 否; it is 不可) and test 88 saw 可. Test 93 captured page 0xF after a won story battle (可,
  thinking time 1:01) and after a lost one (不可), and page 0x10 after chapter 1's battle 3 (可 優 優 優). The engine shows
  none of these pages: it shows its own 勝利 / 敗北 over the last scene. Their timing cannot be compared until the engine
  has them. Check: draw page 0xF in the engine from ID14141 and ID14139 with the result numbers
  ([battle-flow.md](battle-flow.md#after-a-match-the-result-numbers)), then compare its frames with test 93's captures.

## Font

Test 92 settled the subtitle's row layout and page timing; the engine follows both
([font-format.md](font-format.md#drawing), [battle-screen.md](battle-screen.md); page timing is checked by unit test
`subtitle_pages`, not by comparing an engine frame of a page change). Still open:

- **The outline's level.** Test 92 compared the outline by eye at 6× zoom (KYM line 211 over a bright window in the
  game against the engine's tutorial frame 140, TUB line 45). Both draw a dark ring one pixel wide around white
  glyphs. The outline's darkness and blend were not measured, because no game capture shows the same text over the
  same background as an engine frame. Check: capture in the game a line the engine renders over a bright part of the
  same scene, and compare the ring's pixels.
- **The font's pace without pauses.** Test 101 read how fast the font draws a text
  ([font-format.md](font-format.md#the-fonts-pace)). That rule gives every subtitle frame that was logged with the game
  paused at each update. Without pauses, test 94 read the memory about 8 times a second and saw two lines ready 1–2
  frames sooner. By the code the pace counts updates, so pauses should not matter. Check: read more lines without
  pauses, timed by the scene's own frame counter.
- **Other card texts.** Live in test 92, a 15-character card showed its first 13 characters and "…", and a full-width
  space stayed a gap, matching how the engine sets them ([battle-screen.md](battle-screen.md#hand-cards-id13711)). The
  engine has drawn the texts' cross-fade during the hand's turn since test 95; its frame-by-frame check is listed under
  Battle screen above. Two things remain uncompared. First, a card with a line break and under 14 characters (the break
  is dropped, read from the code). Of the 11 battle characters' card lines, only SNB line 50 is such a card (read from
  the line files, test 96). SNB is side 1 in every story and other battle ([battle-flow.md](battle-flow.md#models)), so
  the check needs a free battle with SNB on side 0, with a deck of SNB's own cards
  ([testing.md](testing.md#headless-testing-no-window-no-sound-no-real-input)). Second, the window's card text against a
  game frame (the window draws it with the same `Hud::text` as `--out`, which test 32 compared). Check: deal such a card
  in the test PPSSPP, and capture the window's hand at a known frame.

## Scenes and sprites

Test 100 captured 46 scenes in the test PPSSPP, once per update, and compared them with the engine
([testing.md](testing.md#scenes-compared-in-test-100)). What it left open:

- **Triangles outside the GE's drawing range, on a PSP.** The GE is the PSP's graphics chip. It leaves out a triangle
  with a corner outside its drawing range of 4096 × 4096 pixels, and so does the engine
  ([stage-format.md](stage-format.md#layouts-stage_stageamb-40-entries)). This was seen in PPSSPP's software renderer
  only. The part of the rule at the near plane follows from how the GE works and was not seen in a picture. SGT presets
  7 and 10 change most with the rule. Apart from this rule, PPSSPP 1.20.4's software renderer leaves out very large
  triangles by an error of its own, which the engine does not copy
  ([testing.md](testing.md#headless-testing-no-window-no-sound-no-real-input)). Check: compare three pictures with a
  video of a real PSP: MYO scene 101's lower corners, a scene with one of those two presets, and the yellow flash of SNB
  scene 103 (frames 48–52).
- **The shape of KYM's hair shadow.** In KYM scene 60 the game's shadow patches on the face are a little larger and have
  coarser edges than the engine's. The PSP's 16-bit depth buffer is at most a part of the cause
  ([lighting.md](lighting.md#hair-shadows), test 100). The order in which two characters' shadows are drawn where they
  overlap was not compared either: the engine draws the speaker's first, the game the one created first. Check: compare
  the corners of the shadow's volumes and the depth range with a GE dump of the scene, and a picture with one
  character's hair in front of the other's.
- **Hiding the stage.** `STAGE_PARTS_VISIBLE` (0x1B) ran in test 100, but its effect was not compared. In TUB scene 101
  and CMN scene 117 a full-screen picture covers the stage while it is hidden
  ([scene-opcodes.md](scene-opcodes.md#checked-in-the-running-game)). In KAN scene 103 the command that hides it does
  not run. Check: leave the command out of the engine in the other 11 scenes that use it (CMN 118–120 and 125, KAN
  100–102, NAD 101–103, TUB 102). If a picture changes, compare that scene with the game.
- **Sounds that a scene plays.** Test 100 compared pictures only, as the test PPSSPP ran without sound. The engine plays
  `SE_PLAY` (0x0D), `VOICE_START` (0x0F) and the listener's reply `VOICE_START_TABLE` (0x44) as the code says. The
  length of a reply counts for the scene's end (read from the code), but no reply was timed. Check: record MYO scene 101
  or KRN scene 102 with its sound in both, and compare when each sound starts. Time the end of CMN scene 103 or 108,
  which every character's lines 6 and 7 use: of the 12 scenes with a reply, only these two wait for it (their `END` has
  a0 ≥ 0).
- **Stage details that differ from the game or are not proven** ([stage-format.md](stage-format.md)):
  - CTY's street starts from a global counter. In the game it runs from the match's loading on (confirmed to the update,
    test 100), in the engine from the scene player's start.
  - By the code, one texture offset can stay set after the transparent pass (`FUN_000d7c9c`) and shift a later material
    for one draw. This was not reproduced.
  - The code also has the parts' camera modes for characters (`FUN_00026f3c`, +0x270). What sets them is not yet known.
  - The stage's motions and scroll past a scene's `END` were not compared with the game.
  - Words 11–13 of a camera-attached part in mode 1 or 2 turn its place about the world's origin. This is inferred from
    the code ([stage-format.md](stage-format.md#layouts-stage_stageamb-40-entries)).

  Check: watch a sky past a scene's `END` in both, set a write watch on a character's +0x270, and capture a scene with
  ROU's part 5, BRD's part 9 or HOS's part 6 in view.
- **An effect on a bone.** By the code, an effect on a bone (`PARTICLE_ATTACH`, 0x2D) reads the bone's place from the
  frame before, as the bone cameras do. No capture tells this from the same frame's place
  ([particles.md](particles.md#tasks)). Check: capture a scene whose character moves when the effect starts, and compare
  the effect's place on its first frames.
- **A costume part at a scene's start.** The game resets one costume part of TUK, MEM and TUB when a scene starts
  (`FUN_00027dd4`, read). The engine does not ([engine.md](engine.md#not-done-yet)). What it changes on screen is not
  yet known. Check: find the part in the model, and compare a scene of TUK or MEM.
- **Other stages in しのビューアー** (the Shinobu viewer). By the code, the viewer may change from Shinobu's room, stage HAV,
  to another stage at 10, 30 and 50 minutes past the hour (test 101, [stage-format.md](stage-format.md#hav)). This was
  not seen live. The game crashed on HAV in test 100's battles. That this cannot happen in the viewer is inferred.
  Check: write 504,000 points into the save in RAM (+0x7080), and leave the viewer open past a few of those minutes.
- **The theater export.** The game sums talk-line field +0x7C, a line's length in frames, for the theater's video export
  (`FUN_00059bf4`, `FUN_0001a848`; read from the code, 2026-12-16, [talk-lines.md](talk-lines.md)). Check: create a
  theater in the game, choose 動画変換, and compare the shown file sizes and running time with the sum of +0x7C.
- **Other menu pages' sprites.** Every menu page captured in tests 84 and 89 matches its `.ama` sprites drawn with
  `ama_dump.py` (test 90, [sprite-format.md](sprite-format.md)). Not yet compared (no captures): the story animals, the
  other stories' skylines, the rank stamps, the main menu's opened columns, the title's flash, dialog kinds 8 and 9,
  and the other pages (character select, エクストラ, the net lobby). Check: capture them in the test PPSSPP.

## Menus

- **A plain save on a real PSP.** The test PPSSPP writes and loads a save without the PSP system's encryption (test 101,
  [save-format.md](save-format.md#files)). No real PSP was tried. Check: load such a file on a PSP.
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
- **The battle's end in the engine.** What the game shows (test 93, [menus.md](menus.md#after-a-story-battle)):
  - *A won story battle:* its after-movie with no press, Now Loading, page 0xF, a notice per character for the items
    opened, the autosave notice, and then the list over the result page.
  - *After 次へ or 再戦する:* black and the save notice. Then 再戦する gives a 0.5 s fade from white into the movie, and 次へ about
    2 white updates and "Now Loading".
  - *After a chapter's battle 3:* pages 0xF, 0x10 and 0x12, and the main menu.

  The engine shows its 勝利 / 敗北, waits for Z, draws the list over the battle's last frame and fades to black once. After
  a win in the tutorial or a chapter's battle 3 it shows no list and fades to the main menu, where the game goes after
  its result pages (seen after chapter 1's battle 3 in test 93; read from the code for the tutorial). Not checked:
  - *The path with no list* has unit tests (`decide_after_battle`) but was not run in the window: the script that played
    the tutorial lost it (test 93).
  - *The engine's list* was not compared with the game's. Test 77 ran it in the window after two won battles (次へ, the
    main menu's confirm answered いいえ, the story list's answered はい), and test 93 after a lost tutorial (再戦する played the
    tutorial's opening movie again). The main menu's はい and ✕ (rows 0 and 1 open the list again on row 0, rows 2 and 3
    ask as ○ does; read from the code) are covered by unit tests only.
  - *Which of the game's pages wait for ○* is not settled (test 93 pressed ○ every 3 s).

  Check: once the result pages are in the engine, compare them and the list with test 93's captures. Win the tutorial or
  a chapter's battle 3 in the window.
- **The player's deck in chapters 1–5.** Sequence 21 takes side 0's deck from the save there (`FUN_0002ece0`); the
  engine, with no saves, gives the new game's deck for that character. Check: compare once saves are read.
- **The dialog box against the game.** Tests 76 and 84 compared the story's dialog and the main menu's quit with
  captures (mean 3.1–4.4 levels; test 84 found an unidentified 8-pixel band at rows 104 / 144). Test 93 counted, in the
  game, the updates before a dialog shows (6–16, more for longer texts), its open (about 6 updates) and its close (gone
  13 updates after ✕; [menus.md](menus.md#the-dialog-box-page-22)). The open and close of the quit and story dialogs fit
  test 93's captures (test 99).
  - *The wait before a dialog shows.* The font's pace sets it ([font-format.md](font-format.md#the-fonts-pace)), but the
    two lists after a battle take 5 updates more than that rule gives; why is not yet known. The engine's wait
    (`menu::dialog_shows`) is an older fit. It is exact for the quit dialog and the story list's start dialog, 1 update
    short for kind 7, and about 4 short for the two lists.
  - *The voice 0x3A.* The engine plays it at the end of the open table since test 99, as the game's code does. It was
    not heard live.

  Check: log `FUN_000954c0` (opens the dialog) and `FUN_000e01a8` (queues its texts) as a list after a battle opens.
  Compare rows 104 and 144 against the engine's draws.
- **The button bar's text.** On the main menu and the story list, every icon and label of the engine's bar lies
  within 1 pixel of the game's (test 75 on two pages, and test 93), but the engine's labels' lit pixels are about 15
  levels darker (183–185 against 198–203, mean; test 93). Since test 99 the menus' texts have no outline, as in the game
  (zooms of test 93's captures); the labels' level was not measured again. The bar has no show or hide animation and is
  hidden while the main menu's movie runner is in state 5 (read). Check: measure the labels again with the engine as it
  is now.
- **The white fade before a battle's movie.** The call that makes it is read from the code (test 101,
  [menus.md](menus.md#after-a-story-battle)). Test 93's log shows its 15 updates after 再戦する. After 次へ the same log shows
  about 2 white updates and then "Now Loading", and ends before the movie. Two things were not seen: that the call shows
  nothing after 次へ, and what the way from the story list into a battle looks like (probably the same 2 white updates).
  Check: log the fade's level (+0x18 of the object at 0x174E00) from the story list into a battle.

## Not yet known

Open research questions; the details are in each document's own section. Test 101 answered most of what stood here. What
is left:

- The save ([save-format.md](save-format.md#not-yet-known)): what fields +0x04, +0x0C, +0x10 and +0x5DFA are for;
  whether the inferred use of +0x1C is right; and the layout of `SDEDIT.BIN`, a conversation made in 妄想, the mode for
  making a conversation. Check: set memory breakpoints on the fields through a new game, a battle and the menus. Save a
  conversation with `EncryptSave = False`, and compare the file with what was made.
- Battle: what some system lines were made for: 15–17 and 22 of every character, and 43 of all but KYM. No code plays
  them, so their purpose can only be inferred ([battle-flow.md](battle-flow.md#not-yet-known)). Check: not yet planned.
- Battle: why the loser's line comes 1 update later in some rounds. A likely reason is read from the code but not
  proven. Check: see "The waits between scenes" under [Battle rules](#battle-rules).
- Menus: why the two lists after a story battle open 5 updates later than the font's pace gives
  ([font-format.md](font-format.md#the-fonts-pace)). Check: see "The dialog box against the game" under [Menus](#menus).
- Menus: what page 0x17, a "PAUSE" screen, was for. No call that opens it was found in the code
  ([menus.md](menus.md#the-menu-manager-and-its-pages)). Check: not yet planned.
- Particles: what some fields of the effect files were for. Two searches of the code found no function that reads them
  ([particles.md](particles.md#not-yet-known)). Check: not yet planned.
- What the engine does not do yet: [engine.md](engine.md#not-done-yet).
