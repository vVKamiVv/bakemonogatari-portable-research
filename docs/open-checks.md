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

- **A cut-in combo's later lines.** Test 66 saw KYM's line 200 start a combo as a cut-in (choice 3, +0x330 set, one
  line queued), but its sequence was not pressed. Check: the same set-up with the sequence's buttons pressed, to see
  the next lines play and whether the last one gets a reply.
- **The reply after a missed combo sequence.** The code reads as if the last line's push decides it, but test 66 saw
  none twice ([battle-flow.md](battle-flow.md#combos)); the engine gives none. Check: a breakpoint on
  `FUN_0003c850` while a combo ends on a missed sequence.
- **The race's frames.** Test 65 saw the race's prompts, winner and result live, but the hidden emulator ran below
  full speed, so the start (120 frames in the code) and the 240-frame limit were not measured; the engine uses the
  code's numbers. Check: count frames with a breakpoint on the race widget's update (`FUN_00031438`).
