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

- **Cut-ins, live.** The engine plays a CPU defender's interrupts as the code reads them (test 56). Test 55's
  traces fit the code for a special: the cut card's push stopped at 60 %. Not yet seen live: a cut-in (割込), its
  card's push with +0x22, its gauge cost and the cut card's share. Check: a non-tutorial match logged until a CPU
  cut-in plays.
- **One special per battle or per round.** Player +0x28 stops a second special; it is cleared at the battle's start,
  and whether the players are built again each round is not yet known. The engine allows one per round. Check: a
  match where a side's gauge fills again after its special, in a later round.
- **The gauge without a reply.** After a push under 300 no reply plays (test 55); when the attacker's gauge then
  rises is not yet known (the engine raises it with the next scene). Check: read the gauges each frame after a
  small push.
- **The gauge formula's other terms.** The code also reads a gauge percent, the bonus rules, a ×1.5 case and a drain
  of the defender by line +0x18 ([battle-flow.md](battle-flow.md#the-rules)); none showed in the traced battle and
  the engine has none. Check: log the gauges against each card's line in a non-tutorial match.
