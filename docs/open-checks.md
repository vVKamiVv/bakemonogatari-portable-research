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
- **The sequence tones and the wide window's mashes, live.** Test 53 logged the game's tones live: a timed press
  plays 5 / 6 on landing, 0x17 for the wide window's landing press and 8 for an early press, each on the update
  where it is decided, as the engine plays them. Not yet seen live: a sequence's 24 / 25 and 成功 / 失敗's 46 / 47,
  and the tone of each mash after the wide window's landing press. Check: test 53's logging during a live combo
  (test 37's set-up) and with ○ sent during the wide window after its landing press.
- **The hand's tones against the game.** Test 54 checked that the window plays them on its keys, as the code reads
  (`FUN_0003f5e8`, `FUN_0007484c`, `FUN_00078278`). Not compared with the game live: the card tones' strength rule
  (`FUN_0004d150` taken as the engine's int(strength × against% / 100)) and what △ plays. Check: test 53's logging
  with the cursor moved and cards of each matchup played.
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

- **A press's frame against the scene's frame.** Test 39 left a possible one-frame offset (t may equal the scene's
  frame + 1; the press scenes' lengths suggest it). Check: break on `FUN_00030efc` and read the scene player's frame
  in the same stop.
- **When the press rings hide.** `FUN_000721f0` hides all but the hit; when it runs is not yet known. The engine
  hides them when the press is decided ([battle-screen.md](battle-screen.md)).
- **When a combo's sequence starts within its line's scene.** The engine shows it from the scene's first frame.
