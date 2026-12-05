# Checks still to do

Things the engine does that have not been checked yet, or not fully. Each item names the test that left it open
([testing.md](testing.md)) and how it could be checked. An item leaves this list once a test settles it.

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
- **The card tones' strength rule against the game.** Test 54 checked that the window plays the hand's tones on its
  keys, and test 55 that △ plays none, as in the game. Not compared live: the card tones' strength rule
  (`FUN_0004d150` taken as the engine's int(strength × against% / 100)). Check: test 53's logging with cards of each
  matchup played.
- **成功 / 失敗 near a scene's end.** Both show and sound 15 frames after a combo's buttons are decided. When that
  falls past the scene's end (a sequence decided less than 15 frames before it, or missed at the end), the engine
  drops them with the scene; whether the game carries them into the next scene is not yet known. Check: in the
  test PPSSPP, enter a combo's last button in its scene's last frames and watch the next scene.
- **Volume.** The pan is settled: every sound plays centred, in the game and the engine (test 49). Test 48 measured the game's levels and the engine now plays them: stereo ADX at full level,
  mono ADX at −3 dB a side, every bank's tones at word 8 / 8192, the character banks included (tests 48–52;
  [audio-format.md](audio-format.md#levels)). Still open: the volume options, all three taken at their default,
  100. Check: set an option lower, record, and fit.

## Start screen and match end

- **The sounds stopping on leaving a match.** Test 44 ran at volume 0, so the BGM and voices stopping when Z or
  Esc goes back to the start screen were not heard. Check: play to a match's end at full volume, press Z, listen.
- **Leaving a match during a press scene.** Test 45 left matches during their first scenes and started new ones;
  leaving while a timed press or a combo's buttons wait is not yet tried.
- **A double-click start.** Test 47 started the unzipped program as a double-click does (no options, its own
  folder, Explorer's environment) on a desktop of its own and without a console window: it showed the start screen
  and Esc ended it with exit code 0. Not covered: the console window a real double-click opens (on the test machine
  Windows hands it to Windows Terminal, test 47), and whether the program's window then takes focus. Check:
  double-click the unzipped program with the two files beside it.

## Battle screen

- **A cut-in that starts a combo.** A CPU cut-in card that can start a combo would start it (`FUN_0003f5e8`); the
  engine plays it alone. Tests 55 and 57 saw a special's cut and a single cut-in card only. Check: a match logged
  until a CPU cut-in plays a combo starter.
- **One special per battle, live.** The code allows a side one special or counter per battle (player +0x28, cleared
  only before the first round; [battle-flow.md](battle-flow.md#specials)), and the engine follows it (test 59). Not
  yet seen live. Check: a match where a side's gauge fills again in a later round after its special.
- **The decks at a new round.** The set-up that shows a round's title (`FUN_000350d8` → `FUN_0003c048`) copies the
  decks from the setup again and clears the hands, the played flags and the draw position, so if it ran between
  rounds a story CPU would open each round with its deck's first card. The code reads as if it runs every round:
  `FUN_00043398` calls it in step 3 and then starts the round title with battle +0x2C, the rounds played
  (`FUN_000694a4` → `FUN_000710c0`). In the live rounds test (2026-12-03) TUB's first card of round 3 was not deck card 0
  ([battle-flow.md](battle-flow.md#checked)); whether a CPU combo start (a random combo starter, odds +0x14,
  `FUN_000407b4`) explains that is not yet known. The engine keeps the hands across rounds. Not yet resolved. Check:
  read the decks and hands in RAM at the start of rounds 2 and 3 of a normally played match.
- **The gauge formula's other terms.** The code also reads a gauge percent, the bonus rules, a ×1.5 case and a drain
  of the defender by line +0x18 ([battle-flow.md](battle-flow.md#the-rules)); the engine has none. The gauge percent
  is 100 in every line file and the drain is 0 but on KYM's line 214 (−30), so what is left to check is that line,
  the bonus rules and when the ×1.5 case applies. Check: log the gauges when KYM plays line 214.
