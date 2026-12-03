# Battle flow: decks, hands and the round

A battle is two characters trading talk lines ([talk-lines.md](talk-lines.md)). Each side has a **deck** of 30
lines and holds a **hand** of 3. On each turn the attacker plays a card from the hand, which plays that line's
scene. The defender answers with a fixed reply line. The attacker's **gauge** then fills, the hand is refilled
from the deck in order, and the turn passes.

Found from the EBOOT (addresses below are module addresses, base 0x08804000 at run time) and checked live on the
tutorial with `tools/scripts/battle_trace.py` (PPSSPP, 2026-12-03). `tools/scripts/battle_dump.py` prints the
setups and decks from the files.

## Battle setups

The EBOOT holds a fixed setup for every battle. `FUN_000170f8` copies the next one into the running setup
`*(0x176330)`:

- **Story:** 6 chapters × 4 battles at 0x14D308 + chapter · 0x4A0 + battle · 0x128. Chapter 0 holds only the
  tutorial (KYM vs TUB); its battles 1–3 are placeholders.
- **Others:** 4 more battles at 0x14EEC8 + n · 0x128 (KYM vs KRN, TUK, MEM, SNB).

A setup is 0x128 bytes of s32:

| Word | Meaning |
|---|---|
| 0 | mode (2 in every table entry) |
| 1 | the player's side (always 0) |
| 2, 3 | battle characters of side 0 and 1 (0 KYM, 1 HTG, 2 MYO, 3 NAD, 4 TUB, 5 KAN, 6 BLK, 7 MEM, 8 SNB, 10 KRN, 11 TUK) |
| 4, 5, 6 | given to the battle loader. The tutorial's (0, 4, 1) are its two models and its stage (1 = CLS). Later battles use other model numbers (12–34), probably costume variants. Not checked |
| 7 | chapter (−1 for the other battles) |
| 8 | number in the other table (−1 in story) |
| 9 | battle number in the chapter |
| 10 | tutorial (shows the lesson messages; `FUN_00036bbc`) |
| 14–43 (+0x38) | side 0's deck: 30 line numbers, filled when the battle is set up |
| 44–73 (+0xB0) | side 1's deck |
| 0x4D, 0x4E | used to pick the CPU's AI record (`FUN_0004cdf4`) |

## Decks

Deck card numbers count from the first deck line of the speaker's line file. Each line file starts with
**system lines**: 45 of them, 54 for KYM and 47 for KAN (`FUN_0004d0cc`). So card n is line n + 45 (or + 54 /
+ 47).

**Deck tables:** 11 files in the talk database. Each is a u32 count (30), then 30 rows of 20 s16, one row per deck
position and one column per battle. A value is the card number + 1, and 0 means empty.

| Talk db slot | File | Used for |
|---|---|---|
| 11–17 | ID14293, ID14284, ID14299, ID14302, ID14309, ID14287, ID14280 | story battles |
| 18–21 | ID14290, ID14312, ID14296, ID14305 | the other battles (column 0) |

The EBOOT's map at 0x176DEC gives, for chapter c and battle b, the table (0–6 → slot 11–17) and column:
`{file, column}` at index c · 4 + b (`FUN_0004c988`).

Who gets which deck (`FUN_000170f8`):

- **Opponent (side 1):** story battles use the map entry for (chapter, battle). The other battles use their
  table's column 0.
- **Player (side 0):** in chapter 0 (the tutorial), the entry for (chapter, battle + 1). Elsewhere, the player's
  own deck for that character from the save (`FUN_0002ece0`, the deck editor).

The 30 numbers are copied into the setup and then into each player (`FUN_0003c048`).

## Line fields used in battle

In addition to the fields in [talk-lines.md](talk-lines.md#the-files):

| Offset | Type | Meaning |
|---|---|---|
| 0x12 | s16 | shown when the line is played (`FUN_00037264` → UI) |
| 0x16 | s16 | power: what the line adds to the gauge (see below) |
| 0x1A | s16 | gauge cost for a line with +0x1F set (10000 = never) |
| 0x1C | u8 | combo group (0 = not part of a combo) |
| 0x1D | u8 | combo step |
| 0x1E | u8 | kind of special line (3, 4 change how it plays; `FUN_0003829c`) |
| 0x1F | u8 | gauge line: playable only with gauge ≥ cost (`FUN_0004b3b0`) |
| 0x20 | s16 | type: 0 paper, 1 rock, 2 scissors (from the patch tool) |

**Combos** (`FUN_00040494`): with at least 100 gauge, the next card is a deck line of the same combo group with
the smallest higher step that has not been played yet. Playing it costs 100 gauge (`FUN_0003d3fc`).

## The player object

Two per battle, at battle +0x10 (side 0) and +0x14 (side 1).

| Offset | Meaning |
|---|---|
| +0x00 | side |
| +0x04 | 0 = human, 1 = CPU |
| +0x08 | battle character |
| +0x10 | gauge, 0–1000 (`FUN_0003d490` clamps it) |
| +0x24 | state (5 = idle) |
| +0x30 | what the player chose: 1 normal card, 2, 3 = special (`FUN_0003c5dc`) |
| +0x3C | the deck: 30 × 0x18 bytes, `{line, …, played flags at +8, +0xC, +0x10}` |
| +0x30C | next deck position to draw from |
| +0x310 | the hand: 3 deck positions (−1 = empty) |
| +0x31C | chosen hand card (3 = none), +0x320 its deck position |
| +0x344 | the combo queue (up to 30 lines) |

The CPU chooses in `FUN_0003e3a4`. Its odds (in percent) come from an AI record in ID14282 (talk db slot 33: 136
records of 0x28 bytes). The record is chosen per character, or per story battle (`FUN_0004cdf4`, `FUN_0004d818`).
The fields used are +6, +0x10 and +0x12.

## Scene slots

The battle preloads its scenes into 39 slots of 0x1C bytes at `*(battle + 0x20)`.

- **Preload:** `FUN_00031a94` (slot, side, character, line, absolute?) sets up a slot: the line's scene, voice,
  lip-sync line and movie, as in [talk-lines.md](talk-lines.md#from-a-line-to-a-scene).
- **Play:** `FUN_00031edc` moves a slot into slot 0, the scene now playing. The old one goes to slot 1.

| Slot | Line | When |
|---|---|---|
| 0, 1 | | playing now, previous |
| 2–4 | side 0's hand cards | the attacker's card (`FUN_0003a0ec`) |
| 5–7 | side 1's hand cards | " |
| 8 | the next combo line | a combo |
| 9 | defender's reply: system line 44 (KYM 53) | after every card (state 6) |
| 10 | system line 1–3 (the attacker's +0x24 − 1) | `FUN_000368dc` |
| 14 | event lines (0x17 and others) | `FUN_00037eac`, by event |
| 15, 16 | system line 32 | the attacker played no card |
| 17, 18 | system line 8 | battle start (the first attacker's) |
| 23, 24 | system line 36 (TUB: 38) | `FUN_000368dc` |
| 25, 26 | system line 0 | " |
| 27, 28 | system line 4 | the attacker, state 10 |
| 29, 30 | system line 33 (TUB: 35) | the defender, state 10 |
| 31–34, 35–38 | system lines 39–42 of side 0 / side 1 | battle end (state 0xD) |

Slots in pairs are side 0, side 1. The line numbers are the ones preloaded for KYM and TUB in the tutorial.

## The round

The battle object (`*(*(0x1764B8) + 4)`) runs a state machine in `FUN_00037390`, with the state at +8. It also
holds +0x38 the attacker's side and +0x3C the defender's. One turn, as traced in the tutorial:

| State | What happens |
|---|---|
| 0x14 | start: the first attacker's slot 17/18 plays |
| 0, 1 | the attacker chooses (human: buttons; CPU: `FUN_0003e3a4`) |
| 2 | `FUN_0003829c` plays the chosen card's slot (2–7) and sets the next state from the player's +0x30 (3, 4, 5) |
| 3 | the hand is refilled: the played card leaves, the rest move up, the next deck card is drawn; slots 2–7 are preloaded again and slot 9 gets the defender's reply |
| 6 | the reply (slot 9) plays; the attacker's gauge rises |
| 7 | the reply is preloaded again; then the sides swap (state 0xF) and the next turn starts at 0 |

States 8–0xE play the system lines of the table above (special lines, the end of the battle); 0x10–0x13 are
tutorial steps. These are read from the code but did not run in the trace.

**Gauge:** in the tutorial each card added its power (+0x16) × 0.8, 1.0 or 1.2:

- TUB: 30 → +36, 120 → +96, 110 → +110, 90 → +108.
- KYM: 130 → +104, +156, +130.

The factor did not follow the cards' types. It is probably the timing rating of the button press that the
tutorial teaches (the trace pressed ○ every 2.5 s), but that is not checked.

## Checked

Tutorial, live (PPSSPP, 2026-12-03, `battle_trace.py --press circle`, about 6 minutes):

- **Decks:** the hands dealt were KYM [0, 96, 17] and TUB [0, 416, 4], the first three rows of the deck tables
  (ID14293 column 0 and ID14309 column 0). TUB's hand then followed the table's order: 416, 4, 6, 8, 10, 5.
- **Slots:** the preloads at the start were the system lines in the table above. Every turn played the
  attacker's hand slot, then slot 9 with the defender's reply (KYM line 53, TUB line 44).
- **The tutorial's combo lesson** repeated 12 times with the gauges set back to 500 / 132 (pressing ○ does not
  pass it).

## Not yet known

- The gauge factor (0.8 / 1.0 / 1.2), and what the type (paper / rock / scissors) changes.
- How the winner is decided, and states 8–0xE in practice (a full battle, not the tutorial).
- The CPU's AI record fields beyond the three odds, and the system lines' meanings (only their slots are known).
- Setup words 4–6 beyond the tutorial, and the save's deck layout.
