# The save (`SDGAME.BIN`)

The game keeps the player's progress, options, decks and records in one block of 0x7084 bytes. It saves this block to
the memory stick as the file `SDGAME.BIN`. In RAM, the word at module address `0x176320` holds the block's address (a
module address counts from where the program is loaded,
[testing.md](testing.md#headless-testing-no-window-no-sound-no-real-input)). This document says how the file relates to
the block, when the game saves, and what the block holds.

How to read it:

- **Numbers.** Offsets such as +0x18 count from the block's start. All numbers are little-endian. A size such as "6 ×
  u32" means 6 values in a row.
- **How a fact is known.** Unless a line says otherwise, a fact is read from the game's code (test 101, 2026-12-23).
  **Live** means that it was also seen in the test PPSSPP, a separate copy of the emulator
  ([testing.md](testing.md#setup-once)). **Inferred** marks a likely conclusion that is not proven.
- **Names.** `FUN_…` is a function of the game, named by its module address. ID08353 and the like are files of
  `rom.cpk`, named by their number ([file-system.md](file-system.md)). The game's screens have numbers too:
  [sequences](menus.md#sequences), which open [pages](menus.md#the-menu-manager-and-its-pages).
- **Characters.** Where a field has 12 entries for the characters, they stand in this order: 0 KYM (Koyomi), 1 HTG
  (Hitagi), 2 MYO (Mayoi), 3 NAD (Nadeko), 4 TUB (Tsubasa Hanekawa), 5 KAN (Kanbaru), 6 BLK (Black Hanekawa), 7 MEM
  (Meme), 8 SNB (Shinobu), 9 not used, 10 KRN (Karen), 11 TUK (Tsukihi).
- **Parts of the game** go by their names on the screen: 妄想 (the player puts a conversation together), 回想 (saved
  replays), 相関図 (the character diagram), プレイレコード (the play record), しのビューアー (the Shinobu viewer) and エクストラ (the extra
  battles).

## Files

| Folder on the memory stick | File | What |
|---|---|---|
| `NPJH50605G0000` | `SDGAME.BIN` | the game save, this document |
| `NPJH50605R0000` | `SDREPLAY.BIN` | a replay, 0xA29C bytes ([battle-flow.md](battle-flow.md#replays)) |
| not yet known | `SDEDIT.BIN` | a conversation made in 妄想 (オリジナル会話劇), 0x890 bytes; its layout is not yet known |

**The file is the block, byte for byte** (live), once the PSP system's save encryption is taken off. The game adds no
encryption, header or checksum of its own. The system's encryption makes the file 16 bytes longer (28,820 instead of
28,804 bytes).

**A plain save.** PPSSPP can leave that encryption out. Set `EncryptSave = False` in the `[SystemParam]` section of
`ppsspp.ini`, start the game and let it save. Test 101 did this in the test PPSSPP:

- *Saving.* The plain file and the block in RAM differed only in the play clock, which had run on.
- *Loading.* The game also loads such a plain file, with つづきから (Continue). Afterwards the block in RAM was the same as
  the file, except for the clock and the main menu's count (+0x18), which went from 10 to 11. The file loaded in that
  test was not kept.
- *Encrypted saves.* An encrypted save still loads with `EncryptSave = False`.

So no keys are needed to read a save, or to write one for PPSSPP.

**A real PSP refuses a plain save.** To load, the game asks the PSP's system for an encrypted save. Its request has a
key, and 0 in `secureVersion`, the field that chooses the kind of encryption (read from the code). Others measured on
real PSPs how the system answers such requests (looked up in test 103). One source is saveprobe, a test program whose
log from a PSP with firmware 6.60 is in
[psprecomp's pull request 3](https://github.com/Sifayne/psprecomp/pull/3).

- **A plain save that the PSP wrote itself** is refused with error 0x80110309 (saveprobe, step 73). A save's
  `PARAM.SFO`, the file that describes it, lists the encrypted files, and here the data file is not in that list. The
  test used the system's automatic load (AUTOLOAD). The game uses the load with a list of saves (LISTLOAD, read from
  the code). That LISTLOAD gives the same answer is inferred.
- **A save with another kind of encryption than the request asks for** is refused as damaged, with error 0x80110306
  (saveprobe, steps 68–71, and [pspautotests,
  `savedata/secureversion`](https://github.com/hrydgard/pspautotests/blob/master/tests/utility/savedata/secureversion.expected)).
  The kind is in the first byte of `SAVEDATA_PARAMS`, a field of `PARAM.SFO`.

PPSSPP's plain save is neither of the two. Its `PARAM.SFO` does list the data file, but the first byte of
`SAVEDATA_PARAMS` is 0. In PPSSPP's encrypted save of this game that byte is 0x41 (both read from test 101's files). No
save in the tests looked at has 0 there. That a real PSP refuses such a save too, as damaged, is inferred
([open-checks.md](open-checks.md#menus)).

**From PPSSPP to a real PSP.** There are two possible ways. Neither was tried with this game.

- *An encrypted save.* PPSSPP writes one with `EncryptSave = True`. Whether a PSP loads it is not yet known. Users
  reported that a PSP refused PPSSPP's saves of some other games (PPSSPP's issues
  [5118](https://github.com/hrydgard/ppsspp/issues/5118) and [15747](https://github.com/hrydgard/ppsspp/issues/15747)).
- *A plain save with a plugin.* On custom firmware, [Savegame Deemer](https://gamebrew.org/wiki/Savegame_Deemer_PSP)
  loads plain copies from a folder of its own, `/PSP/SAVEPLAIN/`. In issue 15747 this worked with a plain PPSSPP save of
  one game, and the plugin did not work with another game.

## When the game saves

| When | Function |
|---|---|
| the title's はじめから (New Game), for the new save | `FUN_0001f1b4` |
| after a battle | `FUN_00047a08` → `FUN_00097354` |
| after the notices of what was unlocked | `FUN_00096c84` |
| when the options are left with a change (live), or a "new" mark was cleared in the main menu | the main menu asks for the save (`FUN_00097324`), and the menu manager makes it (0x94F28 → `FUN_00097354`) |
| on leaving the deck editor (SEQ Word Edit), 回想, 妄想, 相関図, プレイレコード, the custom soundtrack or しのビューアー | sequence 1 (AUTO SAVE), `FUN_0001252c` |

はじめから always opens the PSP system's save list (`FUN_0001f1b4` asks for mode 1). The other saves normally run without the
list (`FUN_00001cd0`). They open it only in these cases:

- the option オートセーブ (autosave, +0x11E4) is 0;
- the game has no save folder in memory;
- the memory stick is out, or (inferred) was changed.

つづきから loads the save (`FUN_0001f3bc`).

## Layout

The six stories are the tutorial and chapters 1 to 5. A battle's rank is 2 (可), 3 (良), 4 (優) or 5 (秀) for a win and 1
for a loss ([menus.md](menus.md#after-a-story-battle)). The last column is the value in a new game.

| Offset | Size | What | New game |
|---|---|---|---|
| +0x00 | u32 | the save's version, 8 (live). After loading, the game checks that this is 8 and that the size is 0x7084 bytes. If not, it reports the PSP's error for a broken save (0x80110306; `FUN_00005504` → `FUN_000051d8`) | 8 |
| +0x04, +0x0C, +0x10 | u32 | 0 in the test's save; use not yet known | 0 |
| +0x08 | u32 | the tutorial is done; sequence 24 (FIRST TUTORIAL) then goes straight to the main menu | 0 |
| +0x14 | u32 | set by the first free battle (its setup has mode 0, [battle-flow.md](battle-flow.md#battle-setups)), which also gives the unlock 0x46 | 0 |
| +0x18 | u32 | how often the main menu was opened (live); on each 100th time the navigator, the character who speaks in the menus, says another greeting | 0 |
| +0x1C | u32 | one bit for each first-time guide that was shown (`FUN_0002ef5c`, `FUN_0002ef6c`); inferred | 0 |
| +0x20 | 6 × u32 | each story's progress | 0 |
| +0x38 | 6 × u32 | each story's best rank | 0 |
| +0x50 | 6 × 4 × u32 | each story battle's rank | 0 |
| +0xB0 | 4 × u32 | each extra battle's best rank (live: 5 shows 秀 in エクストラ) | 0 |
| +0xC0 | 12 × 0x16C | each character's decks ([battle-flow.md](battle-flow.md#decks)) | the starting decks |
| +0x11D0, +0x11D4, +0x11D8 | u32 | sound effect, BGM and voice volume | 100 |
| +0x11DC, +0x11E0 | u32 | 字幕 (subtitles) and the gauges shown | 1 |
| +0x11E4 | u32 | オートセーブ (autosave) | 1 |
| +0x11E8 | u32 | データインストール (the data install) in use | 0 |
| +0x11EC | u32 | the navigator: a character's number, or 12 for おまかせ (a random one) | 0 |
| +0x11F0 | u32 | wallpaper (0–11, 12 none) | 12 |
| +0x11F4 | u32 | the custom soundtrack is on | 0 |
| +0x11F8 | 37 × s32 | the custom soundtrack; −1 = nothing chosen (inferred) | −1 |
| +0x128C | 0x4DEC | the [play record](#the-play-record) | 0, but the names and conditions of 22 titles are known (`FUN_000c37bc`) |
| +0x6078 | 1,024 × u32 | the [items](#unlocks-and-items) | those owned from the start (`FUN_000c6bb4`) |
| +0x7078 | u32 | doughnuts given in しのビューアー (live) | 0 |
| +0x707C | u32 | doughnuts held, up to 9999 (live) | 0 |
| +0x7080 | u32 | しのビューアー's points (live, [stage-format.md](stage-format.md#hav)) | 0 |

**Doughnuts.** The result page after a battle shows the number of doughnuts held beside a coin-like icon. A won battle
adds 2, 3, 5 or 10 for ranks 2 to 5. In しのビューアー the player gives them to Shinobu. Each one given takes 1 from +0x707C
and adds 1 to +0x7078 (live, with two given: 19 → 17 held and 0 → 2 given).

## The play record

This part holds counts of what the player did. The game shows most of it on the page 戦績 (page 0x13), and most of that
page's numbers matched these fields live. `FUN_00147d40` clears the part.

Offsets are from the start of the save. Unless the table gives a width, a count is a u16 and stops at 999. The clock and
the dates do not stop there.

| Offset | What |
|---|---|
| +0x128C, +0x128E, +0x1290 | play time: hours, minutes, seconds |
| +0x1292, +0x1294, +0x1295 | the last day played: year, month, day |
| +0x1296, +0x1298, +0x1299 | the first of the days played in a row: year, month, day (`FUN_000c4694`) |
| +0x129A | battles played with each character (12 counts) |
| +0x12B2 | wins against each character (12 counts) |
| +0x12CA | how often each line was used (12 characters × 800 counts) |
| +0x5DCA | wins by a [reversal](battle-flow.md#specials) (一発逆転) against each character (12 counts) |
| +0x5DE2, +0x5DE4 | wins and losses against the CPU |
| +0x5DE6, +0x5DE8 | wins and losses in net battles |
| +0x5DEA, +0x5DEC | combos, and the longest |
| +0x5DEE | [cut-in cards](battle-flow.md#drawing-and-the-cpus-choice) that the player played, except in the tutorial (`FUN_0003cc30` → `FUN_000c3a7c`) |
| +0x5DF0, +0x5DF2 | specials that landed, and specials countered |
| +0x5DF4 | perfect wins |
| +0x5DF6 | wins by a reversal, all together |
| +0x5DF8 | the most draws in a row in one rock-paper-scissors (`FUN_000702ac`) |
| +0x5DFA | u16, cleared for a new game; no function that uses it was found |
| +0x5DFC | the longest winning streak in rock-paper-scissors |
| +0x5DFE, +0x5E00 | the current winning and losing streaks in rock-paper-scissors (`FUN_000c3b90`) |
| +0x5E04 | 64 × u32: the [unlocks](#unlocks-and-items) |
| +0x5F04 | story battles won (6 stories × 4 counts) |
| +0x5F34 | extra battles won (4 counts) |
| +0x5F3C | 34 × u32: the costumes each character has worn |
| +0x5FC4 … +0x6077 | counters for single titles, in the next table |

Each of these counters serves one title. [Unlocks and items](#unlocks-and-items) explains the titles and their ids.

| Offset | Title | What it counts |
|---|---|---|
| +0x5FC4, 12 × u32 | 0x2F カスタマイズマスター | which characters' decks were edited (`FUN_000ad92c`, `FUN_000c4dec`) |
| +0x5FF4, 12 × u32 | 0x30 誇大妄想狂 | which characters were used (`FUN_0002eef4`); the title's own condition says that this means 妄想 |
| +0x6024, u32 | 0x2A | rounds won by a cut-in card as KYM (50 needed); the game's text says 割り込み, an [interrupt](battle-flow.md#drawing-and-the-cpus-choice), but a special does not count (`FUN_0003a7e0`) |
| +0x6028, 5 × u32 | 0x23 | the costumes in which NAD's special landed |
| +0x603C, 12 × u32 | 0x24 | the characters NAD beat by a cut-in card (as for 0x2A, a special does not count) |
| +0x606C, +0x6070, u32 each | 0x26 | TUB's two postcard combos |
| +0x6074, u32 | 0x2D 何かいいことでもあったのかい？ | MEM's wins with a line that has that sentence (10 needed) |

## Unlocks and items

An **unlock** is something the player has earned, such as a title or a certain win. An **item** is something the player
owns, such as a story, a costume or a line. An unlock can open items.

Both parts of the save hold one bit per id. Bit n is bit n & 15 of word n >> 4, so only the low half of each u32 is
used.

**Unlocks (+0x5E04).** There are 184 ids, and four bits belong to each:

| Bit | Set when |
|---|---|
| n | id n is unlocked |
| n + 184 | its name is known |
| n + 368 | its condition is known |
| n + 552 | it is new |

| Ids | What |
|---|---|
| 0–0x35, 0x37–0x44 | the 68 称号 (titles) |
| 0x36 | the present of 24 and 25 December |
| 0x46 | the first free battle (field +0x14) |
| the others from 0x47 to 0xAF | wins that open items: the first, second and third win of each story battle and each extra battle, and wins against the characters' decks |
| 0x45, 0xB0–0xB7 | not yet known: no code that sets them was found |

**Items (+0x6078).** There are 0x1221 ids. Bit n is set when item n is owned, and bit n + 0x1221 when it is new
([menus.md](menus.md#the-new-marks)):

| Items | What |
|---|---|
| 0–5 | stories |
| 6–9 | extra battles |
| 0xA–0x14 | characters |
| 0x15–0x34 | costumes |
| 0x35–0x43 | places: 0x35 + the stage's number (`FUN_000c78f0`) |
| 0x44–0x1191 | lines |
| 0x1192–0x1194 | modes (0x1193 is 妄想) |
| 0x1195–0x11A0 | guide voices |
| 0x11A1–0x11AC | wallpapers |
| 0x11AD–0x1220 | the library's entries, movies and others, not looked at one by one |

**What opens an item.** ID08353 has one u32 for each item. Its low half is the id of the unlock that opens the item,
plus 1. A 0 there means that the item is owned from the start (`FUN_000c6bb4`). Lines (0x44–0x1191) are different: their
low half is always 0 and is not used. The line's own record says what opens it (+0x02,
[talk-lines.md](talk-lines.md#the-files)).

Test 101 set every bit of "unlocked" and "owned" in RAM. The game then offered 妄想, every place, every character and
エクストラ (live).

**The titles.** Their names are in ID08373, their conditions in ID08374 and the notices' texts in ID08376. For an id
above 0x36, the text's row is one less than the id. The numbers that a title needs are in ID08192. Some of the titles:

| Id | Condition |
|---|---|
| 0x00 | win the tutorial |
| 0x0A–0x13 | win 10 times against one character, one title each |
| 0x14, 0x15, 0x16 | win by a special, by a special's counter, by a reversal |
| 0x17 | a combo of 5 |
| 0x1D, 0x1F, 0x20, 0x22, 0x28, 0x2D | play a character's own lines ([talk-lines.md](talk-lines.md#titles-for-a-characters-own-lines)) |
| 0x2E | give 500 doughnuts |
| 0x31–0x33 | play 3, 5 or 7 days in a row |
| 0x37, 0x38 | play for 5 or 10 hours |
| 0x44 | have every other title |

**From a battle to its notices:**

1. `FUN_000c50bc` and `FUN_000c5538` write the battle's result into the play record.
2. `FUN_000c4fb4` sets the bits of each unlock that was earned, and `FUN_000c6cdc` gives the items that it opens.
3. The notices after the battle show what was earned. `FUN_000c80b8` makes their texts, and `FUN_00096c84` shows them
   and then saves.
4. From then on a title is listed in プレイレコード → 称号一覧 (page 0x14).

The main menu shows such notices too (`FUN_00099338`), because しのビューアー, the deck editor, 妄想 and the clock also earn
titles.

Leaving or restarting a battle drops what was earned in it (`FUN_000c44a8`). Only the ids 0x31–0x33 and 0x36–0x38 stay:
the days in a row, the December present and the hours played. The play record is put back too, except the clock and the
dates (`FUN_000c4d20`).

## In the engine

The engine does not read or write saves yet. What needs them is listed in [engine.md](engine.md#not-done-yet).

## Not yet known

- What +0x04, +0x0C, +0x10 and +0x5DFA are for, and the layout of `SDEDIT.BIN`.
- Whether the inferred use of +0x1C is right.
- What each item from 0x11AD to 0x1220 is.
- Whether a real PSP loads an encrypted save that PPSSPP wrote ([Files](#files)).
