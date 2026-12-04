# Testing changes in PPSSPP

To check what a scene command really does: change it, rebuild the game, and watch it in PPSSPP.

## Setup (once)

- **Translation tool:** [AGTTeam/BakeTranslation](https://github.com/AGTTeam/BakeTranslation) with your ISO extracted
  (`python tool.py extract --iso --cpk`), as in the [README](../README.md).
- **Test PPSSPP:** a separate portable PPSSPP copy (exe + `assets/` + an empty `memstick/`), so tests never touch your
  normal saves or settings. Its `memstick/PSP/SYSTEM/ppsspp.ini` enables the remote debugger for local connections only:

  ```ini
  [General]
  RemoteDebuggerOnStartup = True
  RemoteDebuggerLocal = True
  ```

  When its web server starts, PPSSPP registers the PC's local IP address and port with `report.ppsspp.org`. The
  test copy's exe has that host name (one string, also used by crash reporting) replaced with `report.invalid`,
  padded with zero bytes, so the address goes nowhere. The original exe is kept as `PPSSPPWindows64.exe.orig`.
  Checked 2026-12-03: the patched copy boots the game, the debugger answers, and its only socket is the listening
  debugger port. The ini also has `CheckForNewVersion = False` and achievements off.

## The loop

1. **Patch.** Write modified scene files into `BakeData/replace_CPK/` under their ID names. The 12 scene files are
   IDs 8193–8201, 8214, 8227 and 8228 (`SCENE_BLK`, `CMN`, `HTG`, `KAN`, `KRN`, `KYM`, `MEM`, `MYO`, `NAD`, `SNB`,
   `TUB`, `TUK`):

   ```
   python tools/scripts/scene_patch.py BakeData/extract_CPK/rom/ID08196.amb BakeData/replace_CPK/ID08196.amb --op 0x27 --arg 0 --value 10
   ```

   `scene_patch.py` changes one argument of every matching command (optionally only `--scene N`, `--cmd K`) and
   keeps the file size, so the container stays valid.
2. **Rebuild.** From the BakeTranslation folder, run `python tool.py repack --cpk`. It rebuilds `rom.cpk` with the
   files from `replace_CPK/` and writes `BakeData/bake_patched.iso` (about 15 seconds). Only the CPK step runs, so the
   ISO stays Japanese (the English patch is not applied). The final "xdelta not found" error only affects the
   optional `.xdelta` patch file; the ISO is already written by then.

   Verified for test 1: unpacking the rebuilt `rom.cpk` gave all 14,314 files, every one identical to the
   original except the 11 scene files that actually changed. In the ISO, `EBOOT.BIN` and `exrom.cpk` are
   byte-identical to the original disc.
3. **Play.** Run the test PPSSPP with `bake_patched.iso` and get to a talk scene (by hand, or headless below).
4. **Reset.** Empty `BakeData/replace_CPK/` and repack again to get back to an unmodified game. Check that
   `bake_patched.iso` is newer than the emptied folder: once it was not repacked, and a later check ran with
   test 1's FOV patch still in place.

## Headless testing (no window, no sound, no real input)

The test PPSSPP can run without showing anything on the desktop and be driven only through its
WebSocket debugger (`ws://127.0.0.1:<port>/debugger`, port 51171 here; check with `netstat` if it changes).

- **Settings** in the test copy's `ppsspp.ini`: `[Sound] Enable = False`; `[Graphics] GraphicsBackend = 2
  (DIRECT3D11)` and `SoftwareRenderer = True`. Vulkan fails to start in a minimized window, and with the
  hardware renderer the debugger's `gpu.buffer.screenshot` fails while only the CPU is paused ("Could not
  download output", v1.20.4). The software renderer draws straight into emulated VRAM, so screenshots are just a
  memory read.
- **Launch hidden:** start `PPSSPPWindows64.exe <iso>` with `STARTUPINFO.wShowWindow = 0` (`SW_HIDE`), for
  example Python `subprocess.Popen(..., startupinfo=si)`. The window never appears or takes focus.
- **Don't kill PPSSPP during graphics start-up.** It writes `FailedGraphicsBackends.txt` while starting
  graphics and deletes it once they work. Killing it in between makes the next start show a visible "crashed
  while starting" dialog and switch backends. Killing it after the game is running is harmless.
- **`tools/scripts/ppsspp_dbg.py PORT ...`:** `shot OUT.png` saves the game's two framebuffers side by side
  (VRAM +0 and +0x88000, 512×272 RGBA8888; one of them is on screen). `press BUTTON [N]` presses a PSP button
  (`circle` = confirm in this game, `cross` = back, `start`, `up`/`down`/...). Any other name sends that debugger
  event with optional JSON parameters, for example `hle.module.list` or `memory.read`.
- **`tools/scripts/scene_trace.py PORT OPS ...`:** puts a breakpoint on each opcode's handler (`all` or a list
  such as `0x27,0x1f`) and logs every command the game runs (side, start frame, args, camera FOV), then
  resumes. Options:
  - `--log FILE.jsonl`, `--shot DIR --delay SEC` (screenshot after each command), `--press circle:6` (press a
    button every 6 s to keep the game moving), `--seconds S`, `--verbose`.
  - `--set OP[@START]:ARG=VALUE` changes one argument of a command in memory just before its handler reads
    it, so no ISO rebuild is needed. For example, `--set 0x1f@-1:2=0` turns a character that starts with its
    back to the camera around. The original value is written back when the scene's `END` runs.
  - `--inject TYPE:INDEX[:SLOT]` (repeatable, one per scene start) makes the game play another scene: it
    breaks on the scene start `FUN_0004df48(player, desc)` and rewrites the descriptor (`desc[0]` 1 = common
    file CMN, 0 = a character file; `desc[1]` = scene index; `desc[3]` = which of the two battle characters'
    files, in the tutorial 0 = KYM/Araragi, 1 = TUB/Hanekawa). Motions and effects then load normally. It
    does not always take effect on the next scene, so queue each scene twice.
- **`tools/scripts/scene_state.py PORT [N INTERVAL]`:** prints the scene player (frame, END frame, END.a0,
  movie index) and each character's motion state (frame, mode, loop count, blend counter).
- **Debugger pitfalls (PPSSPP 1.20.4):**
  - Do everything that needs breakpoints over one connection. Another client connecting or leaving can let a
    stopped CPU run on, and a second tracer's cleanup removes breakpoints at the same addresses. So the
    tracer takes screenshots and presses buttons itself.
  - With many breakpoints, a stop that comes right after another one is sometimes not reported (for example
    the sprite handlers right after `SCENE_PRESET`). Hook only the opcodes you are testing.
  - `TaskStop`/killing a tracer skips its cleanup. The next tracer clears all breakpoints when it starts.
  - After `game.reset`, breakpoints added later were never hit (not even on the scene executor), while
    breakpoints that were already set before the reset kept working, also after being removed and added
    again. So set every address you will need (handlers, scene start) before resetting.
- **Loading other characters into the tutorial battle:** the battle loader `FUN_00056ba8(state)` runs every
  frame while a battle loads. Its state struct holds the character indices: +0x0C/+0x10 the two models,
  +0x14/+0x18 the two scene files, +0x1C the stage. Breaking there during the load (after `game.reset`) and
  writing another index makes the tutorial battle load that character's model, motions and scene file, and
  the tutorial then plays on with them. The tutorial loads 0 (KYM, Araragi) and 4 (TUB, Hanekawa).
  Character index → scene file (registry category 7, index + 1): 0 KYM, 1 HTG, 2 MYO, 3 NAD, 4 TUB, 5 KAN,
  6 BLK, 7 MEM, 8 SNB, 9 HTG, 10 KRN, 11 TUK. 2 (Mayoi) and 3 (Nadeko) were checked in-game.
- **Injecting into a burst of scene starts:** some moments start several scenes in a row and use up the whole
  `--inject` queue at once, so only the last one plays. Fill the queue with the same scene (e.g. 8 × the
  scene under test).
- **Addresses at runtime:** the EBOOT module (`AMVIEWER4PSP`) loads at `0x08804000`, so runtime address =
  `0x08804000` + static address (for example, handler table `0x176F60` → `0x0897AF60`). The scene camera
  pointer is at static `0x175270`. Its FOV (float, degrees) is at `camera + 0x90`. Writing it with
  `memory.write` gives an A/B on the same frame.
- **Reaching a talk scene from a fresh memory stick:** press circle on the notices, `start` twice at the title,
  then New Game (はじめから) → new save data → "Back" → decline the install (いいえ) → `start` to skip the
  opening movie. The tutorial (会話劇指南) plays real scenes in the classroom with Hanekawa; about 50 circle
  presses into it, a `CAMERA_FOV2` runs. Presses need about 10 frames (`duration` 10) to register.
- **Replaying the same scenes:** "Continue" (つづきから) on that save restarts the tutorial, and it plays the
  same scenes in the same order every time (CMN 0, 130, 116, 131, then TUB 52 about 20 presses in), so a
  baseline run and a run with `--set` can be compared screenshot by screenshot. `game.reset` and a script that
  recognises each menu screen from a reference screenshot get there in about 2.5 minutes.

## Testing the engine's window

`kamimashita_engine --battle … --background` is `--window` with the window opened without focus and left of every
monitor (winit's `with_active(false)` and a position). A test script starts it with its output piped and finds the
window by the process id. It then plays by the printed lines: the hand on side 0's turn, `press ○ (Z) on frame
240` when a press scene's clock starts, `buttons ✕ (V) ✕ (V)` for a sequence, and `landed` / `missed`. Keys are
posted to the window as `WM_KEYDOWN` / `WM_KEYUP` (`PostMessage`, scan code in the lParam), so the real keyboard is
never used. Screenshots come from `PrintWindow(hwnd, dc, PW_CLIENTONLY | PW_RENDERFULLCONTENT)`. Check that the
foreground window never becomes the engine's, and stop the engine if it does. Right after it appears, give the
window `WS_EX_NOACTIVATE | WS_EX_TOOLWINDOW` and clear `WS_EX_APPWINDOW` (`SetWindowLongPtr`, then hide and show it
without activation): otherwise Windows can still hand it the focus when another window closes, and Alt+Tab lists
it. Starting the window hidden with `STARTUPINFO` (as for PPSSPP) does not work: the window shows and takes focus.

## Test log

What is still unchecked is listed in [open-checks.md](open-checks.md).

| # | Change | Expected if the docs are right | Result |
|---|---|---|---|
| 1 | Every `CAMERA_FOV2` (0x27) FOV → 10, all 12 scene files (197 commands) | Most talk scenes cut to a heavy zoom where they normally set the field of view | **Confirmed** (2026-12-02, headless). In the tutorial, the handler ran for a command with `start` 50, `a0` = 10.0, `a1` = `a2` = 0; the camera FOV went from 35.0 to 10.0. On the same frame, the picture showed Hanekawa filling the screen, and writing 35.0 back into `camera+0x90` showed the whole classroom with her small. So `a0` is the camera's field of view in degrees, applied at once when `a2` (dur) is 0. |
| 2 | Trace every command on the unmodified game (tutorial) | Commands run in file order at their `start` frame, with the file's args | **Confirmed.** Every traced run matched one scene exactly (CMN 0, 116, 130, 131, TUB 52), from the first command to `END`; 17 opcodes seen. |
| 3 | TUB 52 live: `1F@-1` a2 180→0; `1A@50` a1 1→0; `16@170` a1 13→0 | She faces the camera; Araragi disappears; her eyes open | **Confirmed**, all three (baseline vs changed screenshots of the same moment). |
| 4 | TUB 52 live: `28@0` a0 58→57; `21@50/51` a2 45→90; `24@170` a1 14→0 | Other camera path; camera further away; camera aims lower | **Confirmed**: the frame-0 shot became the legs shot, Araragi appeared full-body and small, the last shot showed the floor. |
| 5 | TUB 52 live: `1D@0` a2 0→30 (blend), a3 1→0 (mode) | 30-frame cross-fade; play once and hold | **Confirmed** from motion state: the blend counter ran 1→29 over 30 frames; mode 0 motions played to the last frame (50/50) and held it, mode 1 loops (loop count kept rising). |
| 6 | Scene length (`scene_state.py` during the tutorial) | Frame stops at `END.start`; END.a0 used only with a voice | **Confirmed**: END frames 45/90/120/200 were never passed; `end_a0` = file value for scenes with a voice (0, −1), −1 for the voiceless CMN 116. |
| 7 | `MOVIE_START` (0x3A, was STREAM_START) in TUB 52 | Something plays | **A movie**: at frame 120 the 3D scene is replaced by a 2D lips close-up; player movie index 3 = registry category 28 entry 3 = `movie/TUB/w02_tub_mouth.pmf`. |
| 8 | TUB 52 live: `1E@50` a1 23→13; `3C@50` a1 7→44; `2E@170` a0 51→49; `32@-1` a0 1→2 | Araragi moves; other pose; other lighting; actors swap | **Confirmed** for the first three. Formation: only a small shift, because the scene re-places both actors right after. |
| 9 | `--inject` CMN 100, 108, 117, KYM 71, TUB 1, TUB 60 | The injected scenes' commands run | **Confirmed** for 04, 0D, 1B, 22, 25, 2D, 30, 3D, 42 (file args). 31, 3F, 40, 44 not caught. |
| 10 | KYM 71: change its `SPRITE_SHOW` (0x36, class A) into 0x37 (class B); frame-45 0x37 → NOP | B plays the sprite, A holds the start frame | **Consistent**: as class A only a blank start frame showed; as class B the blob sprite appeared and moved. Not a clean A/B, because the tutorial cuts the scene short. |
| 11 | `--inject` CMN 100, 108, 117, KYM 60 again, hooking only 31, 3F, 40, 44 | They run | **Confirmed** with the file args: 3F in CMN 100 (start 34), 40 in CMN 117 (four stage pictures, 15 frames each), 31 in KYM 60 (Araragi becomes a black silhouette), 44 in CMN 108 (`[13, 0, −1, 0, −1]`). |
| 12 | Tutorial battle with Mayoi (loader swap 4 → 2), `--inject` MYO 101 | 2C runs | **Confirmed**: `PARTICLE_PLAY_REL` at frame 55 with the file args; a pink fight cloud with stars appeared. |
| 13 | MYO 58: `3B@0` a0 0.25 vs 1.57, screenshot at about frame 115 | The stage turns more | **Confirmed**: the overhead shot of both actors on the floor turned much further. From the code, a0 is degrees per frame for a1 frames. |
| 14 | MYO 108: `20@30` a1 −90 vs 0 | The actor tips over | **Confirmed**: with −90 Mayoi falls backwards out of the shot over 60 frames (seen half-way); with 0 she stays standing. |
| 15 | Tutorial battle with Nadeko (swap 4 → 3), NAD 50: `2A@32` a0 15 vs 90 | The camera turns further | **Confirmed**: with 15 Nadeko's face stays in the shot; with 90 the camera ends up on the wall or behind the actors. |
| 16 | Stage database in RAM vs files (CLS, tutorial); live layout 1: scale y of all placements → 0.4 | RAM = files; the room squashes | **Confirmed**: parts, presets and all 40 layouts equal the files byte for byte; the classroom was pressed to the bottom of the screen with the clear colour (90, 35, 0) above, and came back when the values were restored. See [stage-format.md](stage-format.md). |
| 17 | TUB 52 live (2026-12-03): `1D@70` a2 0→30 written into the command in RAM at scene frame 2; Hanekawa's model read from RAM at frames 71–110 | Her mesh follows the engine's cross-fade | **Confirmed**: blend counter 2/29 at frame 71, 29 from 99; all 4,049 skinned vertices equal the engine to 6e-6 at 71, 72, 75, 80, 85, 90, 99. The screenshot holds two buffers: the one without the UI is the frame being drawn, sometimes unfinished. |
| 18 | TUB 52 (2026-12-03): the voice task and Hanekawa's `_THIN` slot read at every scene frame 28–140 (pausing on each frame) | The mouth follows `B_TUB_004.bip` through `model_clipper_tub.bin` | **Confirmed** at 92 of the 93 frames where she is drawn; frame 70 showed the previous entry's mouth (probably read before that frame's lip update). Task in RAM: line id 4, row 0, counter 6 at frame 35, 42 at frame 71. |
| 19 | Talk database and scene tables in RAM (tutorial, RAM dump at scene frame 35) | They equal the line files and `scene_table_*.bin` | **Confirmed**: all 11 line slots equal their files byte for byte; Hanekawa's scene table holds the rows' first two words; player+0x54…0x60 = TUB line 49's voice, lip-sync line, row and movie. |
| 20 | Tutorial battle traced for 6 minutes (2026-12-03): `battle_trace.py --press circle` breaks on the slot preload, play and card pick | Hands come from the deck tables in order; each turn plays the card's slot, then the defender's reply | **Confirmed**: hands KYM [0, 96, 17], TUB [0, 416, 4] = the deck tables' first rows; TUB's hand then followed the table (416, 4, 6, 8, 10, 5); every turn played slot 2–7 then slot 9 (KYM line 53, TUB line 44); gauge gains = power × 0.8 / 1.0 / 1.2. The combo lesson repeats while only ○ is pressed. See [battle-flow.md](battle-flow.md). |
| 21 | The tutorial match as a normal battle (2026-12-03): `battle_trace.py --auto --no-tutorial --every 1.5` clears the setup's tutorial flag and presses ○ for KYM (the card under the cursor) | The bar moves by int(strength × opponent% / 100 × type factor); the battle ends at ±1000 | **Confirmed**: 20 of 20 normal exchanges exact; TUB's special pushed the bar to −999, its next card to −1000; end flag 1 (side 1 won) after battle +0x28 (side 0's turns) reached 14. Also seen: outside the tutorial KYM's hand does not follow the deck order (random draws, entry 22). See [battle-flow.md](battle-flow.md#the-rules). |
| 22 | The same match with `battle_trace.py --auto --no-tutorial --draws` (2026-12-03): breaks on every hand refill (`FUN_00040050`) and logs the random state and the undealt positions | The player draws list[random % count] with the shift-register random numbers; the story CPU draws in order and plays its oldest card | **Confirmed**: all 14 of KYM's random refills matched the positions computed from the log; TUB played its deck table in order (14 cards). See [battle-flow.md](battle-flow.md#drawing-and-the-cpus-choice). |
| 23 | The save's decks in RAM (2026-12-03, at the tutorial on the test save): read `*(0x176320)` + 0xC0 + character × 0x16C | One record per character: current deck number, then 3 decks of 30 cards, filled at a new game from the table at 0x150B80 | **Confirmed**: all 33 decks equal the new-game decks computed from the files; every current deck number is 0. See [battle-flow.md](battle-flow.md#decks). |
| 24 | The special's timed press (2026-12-03, the tutorial match as a normal battle): a breakpoint on `FUN_00030efc` reads KYM's press (button, frame, width, frame counter) and sends ○ inside press 1's window and 20 frames before press 2's | The right button inside frame − width < t < frame + 2 lands and pushes 667; outside it misses and ends the special | **Confirmed**: press 1 (○ at frame 240, width 8) landed: bar −657 → +10, TUB's gauge 846 → 971; press 2 (frame 124, ○ at t = 104) missed and the special ended. See [battle-flow.md](battle-flow.md#specials). |
| 25 | A combo, live (2026-12-03, the tutorial match as a normal battle): during TUB's turn cards 96, 97, 98 (combo group 3) written into KYM's RAM deck, card 96 into every hand slot, gauge 600; then □ and each sequence button as shown | □ starts choice 2; each line pushes int(int(strength × against% / 100) × combo% / 100) × the type factor against the defender's last line; a landed sequence costs 100 gauge and plays the next line | **Confirmed**: bar −970 → −706 → −486 → −334 (264, 220, 152 = 220 × 1.2, 220 × 1.0, 190 × 0.8 against TUB's type 1; both percents are 100 on these lines, so the combo% step is not yet tested); gauge 600 → 500 → 400, nothing gained; sequences ✕□ and △✕ (2 buttons, class 0); no sequence after line 98 (no next line). See [battle-flow.md](battle-flow.md#combos). |
| 26 | Rounds, live (2026-12-03, the tutorial match as a normal battle): round 1 forced to KYM (bar +990 before KYM's card), round 2 to TUB (−990 before TUB's card); the setup's +0x128 and +0x134 / +0x138 and the battle's +0x2C logged | A battle is best of three; `FUN_0002f174` records each round's winner and counts the rounds won; each round restarts the bar and gauges with side 1 attacking | **Confirmed**: +0x128 [0, 2, 2] then [0, 1, 2]; rounds won 1 / 0 then 1 / 1; +0x2C 0 → 1 → 2; round 3 started with the bar and gauges at 0 and TUB attacking; TUB's first card of round 3 was not deck card 0. Round 3 was not played to its end. See [battle-flow.md](battle-flow.md#the-round). |
| 27 | `RANDOM_MOTION` live (2026-12-03, the tutorial match as a normal battle): a breakpoint on `FUN_000533a4` | The default category is ID08180's row at player +0x64 for side 0's character; the row is +0x38 modulo the category's row count; the row's shots are `CHR_RND.amc` shots anchored to the character | **Confirmed**: 14 calls; the category (from the line's rows through ID08180) and the row (+0x38 modulo the count) matched all 14. Rows with cameras 151–153 started `CHR_RND.amc` shots 0–2 with lock 1 and anchor translation (−5, 0, 0) (Araragi, side 0 slot); rows with cameras 155–157 (2-frame shots) were already cleared 0.3 s later. The eye at camera +0x90 equalled the shot's unanchored sample in 3 of 3. TUB line 8 has (+0x6A, +0x6C) = (5, −1), read on the round's first line. The engine's face point for KYM, (−4.87, 15.06, −0.30), lies among the game's eased targets (x −4.39 to −5.28, y 14.07 to 15.0, z −0.35 to 0.85). See [scene-opcodes.md](scene-opcodes.md#random_motion-0x39). |
| 28 | Sound, live (2026-12-03, the tutorial start): breakpoints on `FUN_00033198` (BGM), `FUN_00010be4` (stream start) and `FUN_0004e670` (`SE_PLAY`'s battle side) | The battle's BGM is registry category 29 entry 8 (`bgm08_efx`, chapter 0); `SE_PLAY` ids fit their banks | **Confirmed**: `FUN_00033198` index 8, `FUN_00010be4` category 29 index 8. `SE_PLAY` bank argument 0 with ids 22, 23 (KYM's bank), 1 with ids 0–9 (TUB's), 2 with id 4 (common). Other streams: category 31 (`S_HTG_O_000`–`002`, title), 35 and 30 (system voices: 30 index 85 = `S_KYM_047`, 35 index 80 = `S_TUB_O_052`), 0 (voice list index 4013). No stream start was seen during battle lines; no ambience in the tutorial start. See [audio-format.md](audio-format.md). |
| 29 | Sprites (2026-12-03), no change to the game: KYM scene 71's sprite (resource 30 = `KYM/w12_hentai` through ID08246) rendered with `ama_dump.py` (animation 0) and with the engine's `--scene KYM:71`, compared with a game frame captured earlier from that scene | The decoded `.ama` draws the game's picture; class A (0x36) holds the start frame, class B (0x37) plays it | **Consistent**: `ama_dump.py` draws the black face with 目 目, the hair strand, the letterbox bars and the grey background at the same place as the game (the game's HUD and subtitles are separate). The engine holds the sprite frozen for frames 0–44 (0x36, 45 frames) and plays it from frame 45 (0x37), up to the pink 變 ("hen.") card, as in test 10. Not yet compared frame by frame. See [sprite-format.md](sprite-format.md). |
| 30 | Battle screen (2026-12-04), no change to the game: the tutorial battle captured live in the hidden test PPSSPP (screenshots every 1.3 s while pressing ○, 144 shots; battle state, side 0's mode, bar and gauge read each time), compared with mock-ups rendered from the HUD files with `ama_dump.py` and with the engine's `--battle 0:0 --out` | The HUD's `.ama` files, at the animations and frames the widgets set, draw the game's bar, gauges, labels and hand | **Consistent**: the bar strip (ID13707 anims 0 + 1, frame 100 for bar 0) matches. The gauge labels 壹 (ID13713 anim 10 frame 0) and 敵 (anim 11 frame 2) land exactly where the game draws them. Gauge 104 shows the same small orange arc, gauge 500 the same green half ring (ring 1 + ring 2 at frame 1). The hand (ID13711 anim 0 frames 10–19, cursor anim 1, type icon anim 10 = 石) matches the game's idle hand at the left of the screen; the game also writes the card text vertically on it (not drawn by the engine). **Confirmed**: the type icons are anims 10 石, 16 鋏, 22 紙, consistent with the matchup rule (type 0 beats type 1); the matchup banner (石 紙, 属性 ✕, 相性 ○) appears after a card. Not compared frame by frame; the bar-tip icon's state anims are not yet checked. See [battle-screen.md](battle-screen.md). |
| 31 | Subtitle font (2026-12-04), no change to the game: the subtitle こんなの、大体見ればわかるでしょ (TUB line 461) in test 30's shot 76, compared with the same line decoded from `ESC_HGPMB.pgf` (a Python prototype, then the engine's `--battle 0:0 --out`, frame 460) | The game draws its subtitles with the PGF font, at size / 24 of the font's pixels | **Confirmed** (font and glyphs): the same typeface (Mincho) and the same glyph shapes. **Consistent** (scale, one frame): a scale fit over 0.70–1.00 against the game's white pixels gave 0.83 (= 20 / 24) at x 117, y 249; the text spans x 120–361 in the game. The engine's line lands within about a pixel. Not compared: the outline's width. (The game does not type the text out; see test 33.) See [font-format.md](font-format.md). |
| 32 | Card text (2026-12-04), no change to the game: the front card's text お前は何でも知ってるな…… in test 30's shot 76, compared with the engine's `--battle 0:0 --out` frame 0 with the hand and that text put in by a local patch (not committed) | The game sets the card text with the vertical rules read from `FUN_000e09d0`, `FUN_000226bc`, `FUN_000229d8` and `FUN_00024088`, centred 100 pixels above node 3 of ID13711 anim 0 | **Consistent** (layout, one frame): the "……" turns into dots down the column and the small っ moves right and down, as in the game. A fit of scale and place against the game's white pixels (scale 0.50–0.75) gave 0.645–0.65, top y 55, centre x 26.75–27; at 0.65 the engine's column spans y 55–222 as the game's, and sits about 1 pixel right of it. Not compared: the outline's width, other cards' texts while the hand turns, texts longer than the card. See [font-format.md](font-format.md#vertical-text). |
| 33 | Two-row subtitle (2026-12-04), no change to the game: the subtitle 規律正しく折り目正しく、 / 恐ろしく真面目で教師受けも良いという、 in test 30's shot 6, compared with the engine's `--battle 0:0 --out` frame 0 with that text put in by a local patch (not committed) | A page's rows stack up from the line box's bottom, 26 pixels apart (`LINE_PITCH` 31.2 font pixels at the subtitle's scale) | **Consistent** (one frame): the game's rows span y 222–236 and 248–262, the engine's 224–237 and 249–263. The game's rows sit about 3 pixels further left and are about 3 % wider. Not compared: texts of three or more rows, the page timing (read from the code, see [battle-screen.md](battle-screen.md)). |
| 34 | Round title (2026-12-04), no change to the game: test 30's shot 42, compared with the engine's `--battle 0:0 --out` at the round's start line | Outside a free battle the round's start shows ID13709 anim round + 1 and the letterbox anim 5, at frame 0 | **Confirmed** (one frame): both show the olive 壹試合目 card with the letterbox. Not compared: the 開始 card (anim 4) that follows, the free battle's × intro, rounds 2 and 3. |
| 35 | Bar easing (2026-12-04), no change to the game: the tutorial battle run in the hidden test PPSSPP, reading the battle's bar (+0x44), its wait (+0x60) and move timer (+0x5C), and the bar widget's shown value, start, target and blend (HUD +0x38 → +0x10..+0x20) as fast as the debugger allows | At a card the bar waits 30 frames, then moves linearly over 30 frames; the widget blends a fifth more of the way each frame | **Confirmed**: the wait counts 30 → 0, then the timer 30 → 0; the bar is start + change × ((30 − timer) × 100 / 30) / 100 (0 → −302: −9, −30, −48 …; −302 → 50: −292, −281 …). Each moving frame the widget starts again from what it shows with blend 0.2; after the move it reaches the target in 4 more frames (−9 → 50: 2, 14, 26, 38, 50). The engine's `hud::Shown` gives the same 34 values on the −302 → 50 move (test `meters_ease_as_live`). Not checked: the gauges' ±10 steps (only their stored values were read). |
| 36 | Matchup banner place (2026-12-04), no change to the game: test 30's shot 76 (TUB's 紙 card against KYM), compared with the engine's `--battle 0:0 --out` frame 160 (the first card's scene, side 1's banner held on its last frames; rendered with the local combo patch of test 37, which does not move the banner) | Side 1's banner parts (ID13711 anims 26, 54, 55, 58, 59) sit where the `.ama` file puts them, with no offset | **Confirmed** (one frame): the 紙 icon spans x 250–289, y 30–57 in both; 属性 and 相性 with their ○ rows span y 64–93 in the game, 65–92 in the engine, same x. Not compared: side 0's banner, the parts' fades over time. |
| 37 | Combo counter (2026-12-04): the tutorial battle in the hidden test PPSSPP with its tutorial flag cleared and KYM given a combo starter (card 96, 600 gauge) and two next lines (97, 98) through the debugger, as in test 25's set-up; the button sequences pressed as shown; a screenshot every 0.3 s while KYM's combo flag (+0x330) was set. Compared with the engine's sprites from ID13707 and, for side 1, `--battle 0:0 --out` with a local patch (not committed) giving the first card's banner side 1 and a count of 3 | The count is player +0x434 + 1 from the starter's own scene; its pieces come from ID13707 as `FUN_0006f574` sets them, 300 pixels right for side 1; the border glow is anim 2 | **Confirmed** (side 0): 壹連, 貳連 and 參連 on the starter's and the two next lines' scenes, each with its small digit, and the glow around the screen. The engine's 參 (anim 18), 連 (anim 4) and small 3 (anim 14 frame 2) drawn over the game's held 參連 match to the pixel. Side 1's counter is drawn 300 pixels right (by eye, engine only). The pieces and frames are pinned by the unit test `combo_counter_pieces`. Not compared: the digits' 20-frame play-in frame by frame, side 1 in the game (CPU combos are rare). |
| 38 | Name plates (2026-12-04), no change to the game: the tutorial battle in the hidden test PPSSPP, polling the plate widget (HUD +0x24: +0 shown, +4 hidden, +0xC state, +0x10 timer) and saving a screenshot every 10 frames of its timer | The plates play at the round's start (`FUN_0006dd3c`) but stay hidden (`FUN_000698c0`) | **Confirmed**: the widget went to state 2 with its timer at 89 and counted to 0 about 3 s later, as `FUN_0006dd3c` sets it; its +0 was 0 (and +4 0) the whole time, after 1 before the round's start. No shot in either screen buffer shows a name at y 122–138. Not checked in a battle other than the tutorial (the code path is the same). |
| 39 | Button prompts (2026-12-04), no change to the game but the tutorial flag: the tutorial match as a normal battle in the hidden test PPSSPP; once KYM's gauge filled, △; a breakpoint on `FUN_00030efc` read each press (frame, button, t) and took screenshots at chosen t; ○ was sent 3 frames before each press was due, and three more times in the wide window. Compared with `--battle 0:0 --seed 1 --out` at the same scene frames. Also compared: test 37's screenshots of the live combo with the engine's sequence prompt | A timed press shows its button 39 frames before it is due and its closing rings at 22 (ID13659 anims 4, 11, 14, 15); the wide window shows the red 連打 ring (21); a sequence's slots, icons, bursts and 成功 sit where the engine draws them | **Consistent**: KYM's presses (○ due on 240 and 124, then ○ in the wide window due on 139) all landed, and the special won (bar 1000). No button at t = 200; the small pop-in at t = 202 and the closed-in ring by t = 236 look as the engine draws them at the same scene frames, in the same place; the 連打 ring at t = 125 matches. After the landing press the button shows once more, then hides; the scene turns white there, so the additive hit (anim 19) cannot be seen. The sequence: the first slot's burst, the second slot beside it, 成功 and the two small 成功 marks sit where the engine draws them. Not settled: a one-frame offset between t and the scene's frame (the two framebuffers in each shot are a frame apart, and the breakpoint reads t before the update adds 1); the press scenes' lengths (241 and 125 frames for presses due on 240 and 124) suggest t = scene frame + 1. See [battle-screen.md](battle-screen.md). |
| 40 | The engine's window (2026-12-04): `kamimashita_engine --battle 0:0 --seed 1 --background` driven by a script (see "Testing the engine's window"): it chose as `battle::Auto` does (a special, else a combo, else the best type factor), pressed each timed press 3 frames before it was due (mashing three more times in the wide window), entered each combo's buttons, and on the second special pressed 20 frames early; a screenshot at each prompt | The window plays the same match as `--out` while side 0 lands everything, takes the presses and sequences from the keys and draws their prompts | **Confirmed**: the match ran to its end (KYM 2–1). Up to the second special every card, bar and gauge equals `--battle 0:0 --seed 1 --out`; the first special landed 3 of 3 (bar 1000), the combo's ✕✕ landed, and the early press missed and ended the special. The screenshots show the hand with the front card's text, the button with its closing ring, the 連打 ring with 打 on each mash, the sequence's two ✕ icons, their bursts and 成功. A wrong sequence button was not reached in play (no second combo; the unit test `prompts` covers it). Starting the window hidden through `STARTUPINFO` does not work (it showed and took focus), and twice the window became the foreground window with no key sent (most likely through Alt+Tab or another window closing); the script now also gives it `WS_EX_NOACTIVATE | WS_EX_TOOLWINDOW` without `WS_EX_APPWINDOW`, and stops the engine if it ever has focus. |
| 41 | Sound in the window (2026-12-04): test 40's run again, the window now playing its sounds through `audio::Output` (`cpal`, the default device; `--background` sets volume 0). Also: `--battle 0:0 --seed 1 --out --frames 5960` before and after `audio::mix` moved onto `audio::Voice` | The window plays the scenes' voices and sound effects and the BGM without changing the match; the WAV is unchanged | **Confirmed**: the device opened (44,100 Hz, 2 channels), the match was card for card the same as test 40's and ran to its end in 405 s, with no error; the WAV of 17,522,400 samples is identical byte for byte. The output was at volume 0, so how it sounds is not yet tested. |
| 42 | Prompt tones (2026-12-04): `--battle 0:0 --seed 1 --out --frames 5960` compared with test 41's WAV; test 40's window run again with a local print of each tone the window played (not committed) | The prompt plays the `es_s_btl` tones `FUN_00072088`, `FUN_00071e50` and `FUN_000727ec` name: a press's hit 4 + its number, 23 in the wide window, a key miss 8; a sequence's buttons 24, a wrong one 25, then 成功 46 or 失敗 47 15 frames later | **Confirmed** (engine): the WAV gained 6 sounds (44 → 50) and differs from test 41's only from frames 2976, 3101 and 3241 (the first special's presses on scene frames 240, 124 and 139) and 5892 (the combo line's buttons at +30 and +40, 成功 at +55); its length is unchanged. In the window: press 1 played 5, press 2 played 6, the wide press 23 on the landing press and each of 3 mashes, the combo's ✕ ✕ 24 and 24 and then 46 15 frames after, and the second special's early press 8; the match was the same as test 40's (KYM 2–1). The output was at volume 0. Not compared with the game's own sound. |
