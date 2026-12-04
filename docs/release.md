# First playable release

What the first release of the Kamimashita Engine has to do, and what is still missing. It is a battle game only:
the story's other parts (menus, the story's order, saves) come later.

## Scope

1. **Your own game files, nothing else to install.** The engine reads the game straight from your ISO
   (`rom/rom.cpk` and the font) and from the decrypted EBOOT that PPSSPP dumps (`NPJH50605_EBOOT.BIN`, see
   below). No Python, no extraction step, and no game data or keys in the download.
2. **A start screen.** Pick one of the story battles with the keys and play it in the window, with sound.
3. **A match's end.** The winner is shown, the BGM stops, and the start screen comes back.
4. **A download.** A Windows build (one `.exe`) with a short read-me: where to put the two files, the keys.

## The decrypted EBOOT

The disc's `EBOOT.BIN` is encrypted (it starts with `~PSP`) and its `BOOT.BIN` is 2,144,825 zero bytes (both checked
2026-12-04 in the disc's files). PPSSPP writes the decrypted file when its setting `DumpFileTypes` includes 1 (EBOOT):
booting the game once writes `PSP/SYSTEM/DUMP/NPJH50605_EBOOT.BIN` in its memory stick folder. Checked 2026-12-04
with the test PPSSPP (v1.20.4; test 43): the dump is the same as the decrypted EBOOT the patch tool writes
(`EBOOT_dec.BIN`, 2,144,825 bytes) followed by 343 more bytes, which are not zero (what they hold is not yet known),
so the engine reads either.

## Status

| Part | State |
|---|---|
| Read the ISO and `rom.cpk` | done (`disc.rs`): all 14,314 files equal the patch tool's extraction byte for byte (test 43) |
| Name the files from the EBOOT (as `tools/scripts/name_map.py` does) | done (`names.rs`, about 1 s at start): the same 12,383 names as `names_rom.csv` (test 43) |
| Start screen | not started |
| Match end | not started |
| Windows build | not started |

Unchecked items, such as how the sound sounds, are listed in [open-checks.md](open-checks.md).
