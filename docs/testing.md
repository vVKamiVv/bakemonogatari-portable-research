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
4. **Reset.** Empty `BakeData/replace_CPK/` and repack again to get back to an unmodified game.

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
- **`tools/scripts/scene_trace.py PORT OPCODE [SECONDS]`:** puts a breakpoint on that opcode's handler and logs
  every command the game runs with it (start frame and args) plus the camera FOV, then resumes.
- **Addresses at runtime:** the EBOOT module (`AMVIEWER4PSP`) loads at `0x08804000`, so runtime address =
  `0x08804000` + static address (for example, handler table `0x176F60` → `0x0897AF60`). The scene camera
  pointer is at static `0x175270`. Its FOV (float, degrees) is at `camera + 0x90`. Writing it with
  `memory.write` gives an A/B on the same frame.
- **Reaching a talk scene from a fresh memory stick:** press circle on the notices, `start` twice at the title,
  then New Game (はじめから) → new save data → "Back" → decline the install (いいえ) → `start` to skip the
  opening movie. The tutorial (会話劇指南) plays real scenes in the classroom with Hanekawa; about 50 circle
  presses into it, a `CAMERA_FOV2` runs.

## Test log

| # | Change | Expected if the docs are right | Result |
|---|---|---|---|
| 1 | Every `CAMERA_FOV2` (0x27) FOV → 10, all 12 scene files (197 commands) | Most talk scenes cut to a heavy zoom where they normally set the field of view | **Confirmed** (2026-12-02, headless). In the tutorial, the handler ran for a command with `start` 50, `a0` = 10.0, `a1` = `a2` = 0; the camera FOV went from 35.0 to 10.0. On the same frame, the picture showed Hanekawa filling the screen, and writing 35.0 back into `camera+0x90` showed the whole classroom with her small. So `a0` is the camera's field of view in degrees, applied at once when `a2` (dur) is 0. |
