# First playable release

What the first release of the Kamimashita Engine has to do, and what is still missing. It is a battle game only:
saves, the story's talk parts and the menus past the story list come later.

## Scope

1. **The player's own game files, nothing else to install.** The only file the player brings is the ISO, a copy of the
   whole game disc in one file. The engine reads the game straight from it and decrypts the EBOOT, the game's program
   file, itself ([below](#the-eboot)). No Python, no extraction step, and no game data in the download.
2. **A start screen.** Pick one of the story battles with the keys and play it in the window, with sound.
3. **A match's end.** The winner is shown; Z goes back to the start screen, where the match's sounds stop.
4. **A download.** A Windows build (one `.exe`) with a short read-me: where to put the ISO, the keys.

## The EBOOT

The EBOOT is the game's program file, `PSP_GAME/SYSDIR/EBOOT.BIN` on the disc. The engine reads the game's tables from
it, such as the file registry ([file-system.md](file-system.md#the-file-registry-eboot)). On the disc it is encrypted
(it starts with `~PSP`). The disc's `BOOT.BIN` cannot replace it: it is 2,144,825 zero bytes (both checked 2026-12-04 in
the disc's files).

**Decryption.** The engine reads `EBOOT.BIN` from the ISO and decrypts it in memory (`src/eboot.rs`), with the same
method as the launcher of the [Persona 1 port](https://github.com/vVKamiVv/persona-psp-recomp). The file is a container:
a header, then the encrypted program, which is an ELF (a standard format for program files). The header's tag, D91613F0,
says which of the PSP's keys the file needs. The engine holds two of the PSP's system keys and the seed (a fixed
starting value) that belongs to the tag. It holds no key or data of the game: the file's own key is in the container.

**What is checked.** The engine refuses a file with another tag. It checks the header's checksum (SHA-1) and that the
result starts as an ELF. It does not check the rest of the encrypted ELF
([open-checks.md](open-checks.md#the-players-iso)).

**Compared with PPSSPP.** The PSP emulator PPSSPP can write its own decrypted copy of the EBOOT, called the dump here.
The engine's result is the same as the dump, byte for byte up to the ELF's end (2,144,825 bytes; test 104). The dump is
only needed for such a comparison or for research. PPSSPP writes it when its setting `DumpFileTypes` includes 1 (EBOOT):
booting the game once writes `PSP/SYSTEM/DUMP/NPJH50605_EBOOT.BIN` in its memory stick folder.

The dump is longer than the ELF. It is the same as the decrypted EBOOT the patch tool writes (`EBOOT_dec.BIN`, 2,144,825
bytes), followed by 343 more bytes, which are not zero (checked 2026-12-04 with the test PPSSPP, v1.20.4; test 43). They
lie past the ELF's last segment, so they are never loaded. That segment ends at byte 2,144,808, so even the patch
tool's file holds 17 bytes past it. The 343 bytes start FF EE DD CC BB AA 99 and the rest look random (7.39 bits per
byte; read from both files, 2026-12-10).

**Another EBOOT.** The option `--eboot FILE` uses a file in place of the ISO's EBOOT. It accepts PPSSPP's dump, the
patch tool's file and the disc's encrypted `EBOOT.BIN`. Checked 2026-12-25: 90 updates of `--menu --out` give the same
frames with the encrypted file, with PPSSPP's dump and with the ISO alone.

## Status

| Part | State |
|---|---|
| Read the ISO and `rom.cpk` | done (`disc.rs`): all 14,314 files equal the patch tool's extraction byte for byte (test 43) |
| Decrypt the ISO's EBOOT | done (`eboot.rs`): the same ELF as in PPSSPP's dump (test 104) |
| Name the files from the EBOOT (as `tools/scripts/name_map.py` does) | done (`names.rs`, about 1 s at start): the same 12,383 names as `names_rom.csv` (test 43) |
| Start screen | done (`--menu`, or no option): the battles over the chosen one's stage; the engine's own screen (test 44). Since test 74 the game's title and main menu come before it, since test 75 also the story list, whose stories play their first battle, asked first in the game's dialog since test 76, and go on battle after battle through the game's list after a story battle since test 77 ([menus.md](menus.md)) |
| Match end | done: 勝利 or 敗北 and the rounds won, then Z stops the match's sounds (test 80) and goes back to the start screen. After a story's match Z opens the game's result pages instead (test 102), and then its list of what next (test 77); Esc leaves a match (test 44) |
| Windows build | `python tools/scripts/package.py` builds `dist/kamimashita-engine-<version>-windows.zip`: the program, the player's read-me (`engine/README.txt`), the license and OpenH264's notice (`engine/LICENSE-OpenH264.txt`, which its BSD-2-Clause license asks for in a binary; test 45, before the notice was added) and `THIRD-PARTY.txt`, the other Rust crates built into the program with their licences and the licence and notice files each ships, written by `tools/scripts/notices.py` from `cargo metadata` (five crates ship none and are listed by their licence's name only: dasp_sample, openh264, openh264-sys2, profiling, spirv). The script builds the program in a folder of its own, `engine/target/package`, so that it does not replace the normal build's program. The Rust compiler writes source paths into a program, and such a path can hold the name of the user's folder on the PC that builds it. The script therefore replaces the paths of Cargo's folder and of the repository with fixed words. It then searches the program and stops if it still holds the path of the user's folder or of the repository (read in the script; a search of the program in test 104's zip found neither, 2026-12-25). Started with only the ISO beside it, the program drew its first frame, and Esc ended it with exit code 0 (test 104). Earlier builds: started as a double-click does, it showed the start screen and Esc ended it (test 47); opening on the title, it drew the title movie's first frame after 2.1 s and Esc ended it with exit code 0 (test 82) |

Unchecked items, such as how the sound sounds, are listed in [open-checks.md](open-checks.md).
