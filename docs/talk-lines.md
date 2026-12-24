# Talk lines: what a line plays

In a battle, the characters trade lines. Each line is a record in its speaker's **line file**. The record says
what the line plays: a scene, a voice, a lip-sync line and mouth row, and a movie. The scene files
(`SCENE_<CHR>.amb`) only hold the commands. They don't name the voice, the lip-sync line or the movie; those
come from the line.

Found from the EBOOT (the call chain below), checked against the patch tool's notes, and confirmed live in the
tutorial (PPSSPP, 2026-12-03).

## The files

**Line files**, one per character. The game loads them by raw file ID (`FUN_00049094`). They have no name in
the game's lists. `FUN_0004d050` maps the battle index to a slot of the talk database (`*(0x176DE8)`, slot g
at +0xC + g · 0x18, records at +8):

| Slot | Character | Line file | Lines | Text file |
|---|---|---|---|---|
| 0 | KYM | ID14294 (0x37D6) | 670 | ID14272 |
| 1 | HTG | ID14285 (0x37CD) | 545 | ID14269 |
| 2 | MYO | ID14300 (0x37DC) | 483 | ID14274 |
| 3 | NAD | ID14303 (0x37DF) | 459 | ID14275 |
| 4 | TUB | ID14310 (0x37E6) | 486 | ID14277 |
| 5 | KAN | ID14288 (0x37D0) | 499 | ID14270 |
| 6 | BLK | ID14281 (0x37C9) | 180 | ID14268 |
| 7 | KRN | ID14291 (0x37D3) | 217 | ID14271 |
| 8 | TUK | ID14313 (0x37E9) | 203 | ID14278 |
| 9 | MEM | ID14297 (0x37D9) | 458 | ID14273 |
| 10 | SNB | ID14306 (0x37E2) | 55 | ID14276 |

A line file is a u32 count, then 0x7E-byte records (`FUN_0004adb0`):

| Offset | Type | Meaning |
|---|---|---|
| 0x00 | u8 | class: 1 or 2 (2 is in no file) offered by the deck editor and card lists, 0 and 3 never offered (`FUN_0004b488`; read from the code, 2026-12-10; [battle-flow.md](battle-flow.md#decks)) |
| 0x01 | s8 | story order (−1 on system lines) |
| 0x02 | s16 | unlock: below 0 (1,054 lines) owned from a new game (`FUN_000c6bb4`), else the unlock id + 1 that gives it (`FUN_000c4fb4` → `FUN_000c6cdc`; read from the code, 2026-12-10; [battle-flow.md](battle-flow.md#decks)) |
| 0x04 | 4 × s8 | alphabetical order (the in-game line list; the English patch rewrites it) |
| 0x08 | s16 | text: 1-based index in the text file |
| 0x0A | s16 | subtitle page time (`FUN_00037264`, `FUN_000214b0`, read from the code; [battle-screen.md](battle-screen.md#other-widgets-read)). Each page except the last shows until the text object's page counter passes this value, or 12 when this value is 0 or less. Live, the counter stepped once per update (30 times a second), 2 ahead of the line's scene frame, and kept counting while the scene's frame counter stood on `END` (test 92). Most texts of one or two rows have −1 (counted in the files) |
| 0x0C, 0x10 | s16 | −1 in every line (counted in the files) |
| 0x0E | s16 | −1 except 6 lines (HTG 334, 432, 433; KAN 175, 448; MEM 147: 160–325); no reader of the line records reads it |
| 0x20 | s16 | the patch tool calls it the type (paper/rock/scissors); the battle's type matchup uses +0x12 instead ([battle-flow.md](battle-flow.md#the-rules)) |
| 0x6A, 0x6C | s16 | rows of `RANDOM_MOTION`'s default-category tables ID08180 (side 0) and ID08188 (side 1), −1 none; they become player +0x64 / +0x68 ([scene-opcodes.md](scene-opcodes.md#random_motion-0x39)). TUB line 8: (5, −1), read live |
| 0x6E | s16 | voice: index in the 4,020-entry voice list, registry category 0 (ID array at address 0x168358, EBOOT file offset 0x168418; [audio-format.md](audio-format.md#the-file-registrys-sound-categories)) |
| 0x70 | s16 | lip-sync line: index in the speaker's `rom/clipper` list, −1 none ([model-format.md](model-format.md#lip-sync)) |
| 0x72 | s16 | mouth row of the lip-sync table |
| 0x74 | s16 | scene id in the speaker's scene table, or −1 |
| 0x76 | s16 | common scene id, used when +0x74 < 0 |
| 0x78 | s16 | movie: registry category 28, −1 none |
| 0x7A | s16 | 0 or 1: 1 on 107 lines (HTG 9, MYO 14, KAN 65, BLK 13, MEM 6; counted in the files). `FUN_0004b52c` checks it in the class-3/4 combo handlers (`FUN_0003829c` and the three after it) and in the per-character rules of `FUN_0003a7e0`: for MYO (battle index 2) a counter at player +0xB0 rises; for MEM (7), with the bar at 1000 or more, `FUN_000c4c7c` runs. These paths add an id to a list at `DAT_0017dfd0` via `FUN_000c41d4` → `FUN_000c435c` (read from the code, 2026-12-16). The ids that these lines add are titles ([below](#titles-for-a-characters-own-lines)). `FUN_000c4c7c` increments save +0x6074 (capped at 999) and adds id 0x2D once it reaches 10. `FUN_0003a7e0` adds 0x1D (HTG) and 0x1F / 0x20 (MYO's counter). `FUN_0003b210` adds 0x22 (KAN) and 0x28 (BLK) when a round is won with such lines. The bar, gauge and scene player do not read +0x7A. KYM and TUB have no lines with +0x7A = 1 (counted in the files) |
| 0x7C | s16 | the line's length in frames. KYM's lines 0–5 equal their scenes' END frame + 1 (241, 125, 211, 241, 91, 91); every line of KYM (range 17–784) and TUB (range 17–499) has a positive value (read from the files, 2026-12-16). `FUN_00059bf4` sums +0x7C over the lines of a theater. The theater video export (`FUN_0001a848`) converts that sum into three file sizes in MB (`FUN_000ebaa4`, one per quality, × 1/1048576) and a running time (read from the code, 2026-12-16). The scene player does not cut a scene to +0x7C: in test 90, KYM scene 62 (END 185) injected in place of line 66 (+0x7C = 121) was still running at frame 135 (target 185) |

The fields used in battle (power, gauge cost, combo group and step) are in
[battle-flow.md](battle-flow.md#line-fields-used-in-battle); with the table above they cover the record
(the readers of the records, listed from the code, 2026-12-10). Records are read either from the file's start, or from a per-character
offset (`FUN_0004d0cc`: 45, 47 for KAN, 54 for KYM) when the caller passes a relative number.

**Text files**: u32 count, then `{u32 byte length, UTF-16LE text}`. Lines are paired with these as in the
patch tool's `game.py`.

**Scene tables** `rom/database/scene_table_<chr>.bin` (and `_cmn`): u32 count, then 72-byte rows, one per
scene id, 18 s32 each (`FUN_00066080`/`FUN_000660a4`, or `FUN_00066248`/`FUN_0006625c` for the common table at
db+0x124; read from the code): word 0 is the scene index, words 1–16 a stage's own scene (stage s at word s + 1,
used in place of word 0 when it is 1 or more), and word 17 the row of `scene_reaction_table_<chr>.bin` that gives
side 1's scene (`FUN_00066270`). Its table for a role is at `*(0x177B38) + role · 0x3C + 0xC4`. The engine takes
the stage's word (`formats::scene_table`).

**Reaction tables** `rom/database/scene_reaction_table_<chr>.bin`: u32 count, then one 0x330-byte row per reaction
row: 12 columns of 0x44 bytes, one per listener in the battle character order (KYM, HTG, MYO, NAD, TUB, KAN, BLK,
MEM, SNB, –, KRN, TUK), each 17 s32 like a scene table row: word 0 a scene, words 1–16 a stage's own (used when 1
or more); −1 = none. `_cmn` has one 0x44-byte column per row. `FUN_00066270` builds a row {scene, reaction} per role:
the reaction is the speaker's table (the common one for a common scene) at row word 17 and the listener's column.
Side 1, the listener, then runs that scene of its own `SCENE_<chr>.amb` (or `SCENE_CMN.amb` for a common one) on the
same frame counter; the scene's length and voice wait come from side 0's list (`FUN_00056648`, `FUN_0004df48`;
read from the code, 2026-12-09). Only two rows have entries in the 12 tables (read from the files): common row 7 →
CMN 108, which every character's line 22 (common scene 107) uses, and MYO's row 8 (scene 56, line 77) → a scene
55–71 by listener (KYM 62, HTG 71, NAD 61, TUB 60, KAN 60, BLK 56, the rest 55). MYO's scene 56 shows the listener
again on its frame 114, the same frame KYM's scene 62 turns the camera to the listener's face. The engine plays the
listener's scene since 2026-12-09 (`scene::Player::listener`). *Checked in-game* with HTG as the listener (test 100):
MYO's line 77 matches the game, the close-up of HTG's eye included (4.9 levels of 255 off in the median frame).

## From a line to a scene

1. `FUN_00031a94` reads the line's fields: own scene id (+0x74), or the common one (+0x76) as type 1; voice,
   lip-sync line, mouth row and movie.
2. `FUN_00055b10` → `FUN_000569d8` turns the scene id into side 0's scene index through the scene table (by the
   stage) and side 1's through the reaction table (word 17, `FUN_00066270`; read). For common scenes it swaps a few
   at random: 131 becomes 130 three times in ten. On stage 11 (CTY) the lookup instead picks CMN 119 or 128 by the
   chapter, and CMN 51 or 52 by setup word 12 (in 80 % of plays; else CMN 131) (read from the code, test 88;
   [battle-flow.md](battle-flow.md#battle-setups)).
3. `FUN_00056648` → `FUN_0004df48` start the scene. The scene request's fields go to player+0x50…0x6C: voice
   +0x54, lip-sync line +0x58, mouth row +0x5C, movie +0x60, and the line's +0x6A / +0x6C at +0x64 / +0x68
   (scene descriptor words 0xD / 0xE). `VOICE_START` (0x0F), `MOVIE_START` (0x3A) and `RANDOM_MOTION` (0x39)
   use them ([scene-opcodes.md](scene-opcodes.md)).

Most lines use common scenes: 4,107 of 4,255 lines. Common id 30 (scene CMN 131) alone is used by 3,094 lines.
143 lines use the speaker's own scenes. Common id 24 has 117 in word 0 and 118 in word 1, read earlier as side 1's
scene; by the layout above 118 is stage 0's (NSP) own scene.

## Titles for a character's own lines

Field +0x7A of a line's record marks the lines a character is known for, such as HTG's insults or MYO's 噛みました (a slip of
the tongue). They count towards some of the game's 称号 (titles), which the save keeps
([save-format.md](save-format.md#unlocks-and-items)). When a title's condition is met, the code adds the title's id to
the list at `DAT_0017dfd0`. That list holds the ids of everything newly earned, not only titles (read from the code,
test 101). These titles depend on +0x7A:

| Id | Title | Condition, by the game's own text |
|---|---|---|
| 0x1D | ツンドラ | a combo of 3 of HTG's insults |
| 0x1F, 0x20 | 失礼、噛み×３ました / 失礼、噛み×５ました | as MYO, 3 or 5 slips of the tongue in one round |
| 0x22 | レディとして当然の嗜みだ２ | win a battle as KAN with such lines only |
| 0x28 | 俺は猫だにゃ | win as BLK with cat talk only |
| 0x2D | 何かいいことでもあったのかい？ | 10 wins as MEM with a line that has that sentence |

After the battle, a notice names each new title (`FUN_00096c14` → `FUN_000c4fb4`, `FUN_000c80b8`). From then on the
title is listed in プレイレコード → 称号一覧 (page 0x14, `FUN_000b84fc`).

For 0x22 the game's text speaks of winning a battle. The code adds 0x22 and 0x28 already at the end of a won round
(`FUN_0003b210`). None of the six titles was seen live ([open-checks.md](open-checks.md#battle-rules)).

## Checked

- **Tutorial, live:** Hanekawa's scene 52 ran with player+0x54…0x60 = voice 2427, lip-sync line 4, row 0, movie
  3. That is TUB line 49: voice 2427 = `B_TUB_004.adx` (the same number as its lip-sync line `B_TUB_004.bip`),
  scene id 1 → `scene_table_tub` row 1 → scene 52, movie 3 = `w02_tub_mouth.pmf`. Its text,
  「何でもは知らないわよ　知ってることだけ」, is the subtitle on the game's screen.
- **Talk database in RAM:** all 11 slots equal their line files byte for byte.
- **Scene table in RAM:** Hanekawa's table (role 1) holds `{51, −1}, {52, −1}, {53, −1}, …`, matching the
  `{scene, reaction}` rows built by `FUN_00066270` for CLS (all −1: TUB's reaction table has no entries).
- Voices, from the files: 3,981 of the 4,255 lines have one, and 3,970 of those are in the speaker's own
  `rom/sound/voice/<chr>/` folder. The others are KYM lines 43–52 and TUB line 43 (`<CHR>_R_SPRO_001.adx` of
  HTG, MYO, KAN, NAD and BLK). SNB's 55 lines have no voice. Which file plays was not yet checked live
  ([audio-format.md](audio-format.md#how-the-game-plays-sound)).

## Not yet known

- How a battle picks the lines (decks, hands, the reply line): see [battle-flow.md](battle-flow.md).
- The theater video export's file sizes and running time are not yet checked live: create a theater in the game,
  choose 動画変換, and compare the shown numbers with the sum of +0x7C (`FUN_00059bf4`, `FUN_0001a848`).
