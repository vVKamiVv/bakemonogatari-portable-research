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
3. **Play.** Run the test PPSSPP with `bake_patched.iso` and get to a talk scene.
4. **Reset.** Empty `BakeData/replace_CPK/` and repack again to get back to an unmodified game.

## Test log

| # | Change | Expected if the docs are right | Result |
|---|---|---|---|
| 1 | Every `CAMERA_FOV2` (0x27) FOV → 10, all 12 scene files (197 commands) | Most talk scenes cut to a heavy zoom where they normally set the field of view | pending |
