# First playable release

What the first release of the Kamimashita Engine has to do, and what is still missing. It is a battle game only:
saves, the story's talk parts and the menus past the story list come later.

## Scope

1. **The player's own game files, nothing else to install.** The engine reads the game straight from the ISO
   (`rom/rom.cpk` and the font) and from the decrypted EBOOT that PPSSPP dumps (`NPJH50605_EBOOT.BIN`, see
   below). No Python, no extraction step, and no game data or keys in the download.
2. **A start screen.** Pick one of the story battles with the keys and play it in the window, with sound.
3. **A match's end.** The winner is shown; Z goes back to the start screen, where the match's sounds stop.
4. **A download.** A Windows build (one `.exe`) with a short read-me: where to put the two files, the keys.

## The decrypted EBOOT

The disc's `EBOOT.BIN` is encrypted (it starts with `~PSP`) and its `BOOT.BIN` is 2,144,825 zero bytes (both checked
2026-12-04 in the disc's files). PPSSPP writes the decrypted file when its setting `DumpFileTypes` includes 1 (EBOOT):
booting the game once writes `PSP/SYSTEM/DUMP/NPJH50605_EBOOT.BIN` in its memory stick folder. Checked 2026-12-04
with the test PPSSPP (v1.20.4; test 43): the dump is the same as the decrypted EBOOT the patch tool writes
(`EBOOT_dec.BIN`, 2,144,825 bytes) followed by 343 more bytes, which are not zero. They lie past the ELF's last segment (which ends at byte 2,144,808,
so even the patch tool's file holds 17 bytes past it), so the program never loads them; they start
FF EE DD CC BB AA 99 and the rest look random (7.39 bits per byte; read from both files, 2026-12-10). The engine
reads either file.

## Status

| Part | State |
|---|---|
| Read the ISO and `rom.cpk` | done (`disc.rs`): all 14,314 files equal the patch tool's extraction byte for byte (test 43) |
| Name the files from the EBOOT (as `tools/scripts/name_map.py` does) | done (`names.rs`, about 1 s at start): the same 12,383 names as `names_rom.csv` (test 43) |
| Start screen | done (`--menu`, or no option): the battles over the chosen one's stage; the engine's own screen (test 44). Since test 74 the game's title and main menu come before it, since test 75 also the story list, whose stories play their first battle, asked first in the game's dialog since test 76, and go on battle after battle through the game's list after a story battle since test 77 ([menus.md](menus.md)) |
| Match end | done: 勝利 or 敗北 and the rounds won, then Z stops the match's sounds (test 80) and goes back to the start screen. After a story's match Z opens the game's result pages instead (test 102), and then its list of what next (test 77); Esc leaves a match (test 44) |
| Windows build | `python tools/scripts/package.py` builds `dist/kamimashita-engine-<version>-windows.zip`: the program, the player's read-me (`engine/README.txt`), the license and OpenH264's notice (`engine/LICENSE-OpenH264.txt`, which its BSD-2-Clause license asks for in a binary; test 45, before the notice was added) and `THIRD-PARTY.txt`, the other Rust crates built into the program with their licences and the licence and notice files each ships, written by `tools/scripts/notices.py` from `cargo metadata` (five crates ship none and are listed by their licence's name only: dasp_sample, openh264, openh264-sys2, profiling, spirv). Started as a double-click does, it showed the start screen and Esc ended it (test 47); opening on the title, it drew the title movie's first frame after 2.1 s and Esc ended it with exit code 0 (test 82) |

Unchecked items, such as how the sound sounds, are listed in [open-checks.md](open-checks.md).
