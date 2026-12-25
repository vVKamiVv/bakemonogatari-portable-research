# Battle flow: decks, hands and the round

A battle is two characters trading talk lines ([talk-lines.md](talk-lines.md)). Each side has a **deck** of 30
lines and holds a **hand** of 3. On each turn the attacker plays a card from the hand, which plays that line's
scene. After a push of 300 or more the defender answers with a fixed reply line. The attacker's **gauge** then
fills, the hand is refilled from the deck, and the turn passes.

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
| 0 | mode (2 in every used entry; chapter 0's battles 1–3 are all 0) |
| 1 | the player's side (always 0) |
| 2, 3 | battle characters of side 0 and 1 (0 KYM, 1 HTG, 2 MYO, 3 NAD, 4 TUB, 5 KAN, 6 BLK, 7 MEM, 8 SNB, 10 KRN, 11 TUK) |
| 4, 5 | side 0's and side 1's model (see [Models](#models)). Test 68 wrote HTG (1, model 1) and NAD (3, model 3) into the tutorial's words 3 and 5 in RAM before the battle, with word 10 cleared: the battle loaded their models, lines and scenes in the tutorial's classroom and played as usual |
| 6 | the stage, through the table at 0x1503AC, which maps 0–15 to themselves (`FUN_0002fe78`; read from the EBOOT, 2026-12-10). The tutorial's 1 is CLS |
| 7 | chapter (−1 for the other battles) |
| 8 | number in the other table (−1 in story) |
| 9 | battle number in the chapter |
| 10 | tutorial (shows the lesson messages; `FUN_00036bbc`) |
| 12 (+0x30) | 1 in chapter 3's four battles, 0 elsewhere; passed with the stage to the scene lookup `FUN_000569d8`. On stage 11 (CTY), common scene 51 or 52 becomes 52 when word 12 is 1 and 51 when it is 0, in 80 % of plays; in the other 20 % it becomes CMN 131. Of chapter 3's four setups only battle 0 (KYM against MYO) is on stage 11, so only that battle changes. CMN 119 or 128 on stage 11 goes by the chapter (chapter 2 → 119, chapter 3 → 128); only in another chapter does word 12 pick (0 → 119, 1 → 128) (read from the code, test 88) |
| 14–43 (+0x38) | side 0's deck: 30 line numbers, filled when the battle is set up |
| 44–73 (+0xB0) | side 1's deck |
| 0x4A–0x4C (+0x128) | each round's winner (2 = not played; `FUN_0002f174`, reset by `FUN_0002f0f4`) |
| 0x4D, 0x4E (+0x134, +0x138) | rounds won by side 0 and side 1; they pick the CPU's AI record (`FUN_0004cdb0`) |
| +0x16C, +0x174 | per side: updates in state 0 and updates in state 1, the choice, added up over the rounds (`FUN_0002f1b8`; see [After a match](#after-a-match-the-result-numbers)) |
| +0x17C | per side: a round won by the reversal (+0x4E0 = 10); `FUN_0002f1f0` then gives that side the match at once |
| +0x184 | per side: the award bits of the rounds it won (`FUN_0002f24c`) |
| +0x18C | the reversal is possible (set by `FUN_0003b880` when the lines played match a pattern, `FUN_0004da68`) |
| +0x190 | the rank (`FUN_0002f3f8`) |

All read from the code (2026-12-10).

### Models

Words 4 and 5 are model numbers. A model number indexes ID08163 (u32 count 37, then 0x38-byte records: word 0 the
model file and word 1 its `.amt` in registry category 2, read by `FUN_0002a344`; word 2 the battle character whose
motions it uses; words 3 and 4 `motion_no_<chr>.bin` and `<CHR>.bsk` in registry category 8, read by `FUN_00056ba8`;
read from the code, 2026-12-10). Registry category 2 at 0x174190:

| Model | 0–11 | 12 | 13 | 14 | 15 | 16 | 17 | 18 | 19 | 20 | 21 | 22 | 23 | 24 |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| File | the battle characters by number: KYM, HTG, MYO, NAD, TUB, KAN, BLK, MEM, SNB, 9 (none in the setups), KRN, TUK | HTS | HTU | HTR | HTW | KYS | KYH | KYL | MYT | SNV | KAM | KAJ | KAS | KAT |

| Model | 25 | 26 | 27 | 28 | 29 | 30 | 31 | 32 | 33 | 34 | 35 | 36 |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| File | KAR | NAS | NAG | TUH | KAB | TUP | NAH | HTM | HTB | HTO | NAT | KAK |

The 28 setups (read from the EBOOT, 2026-12-10; models as side 0 / side 1, then the stage):

| Setup | Models | Stage | Setup | Models | Stage |
|---|---|---|---|---|---|
| 0:0 | KYM / TUB | CLS | 4:0 | KYL / KAS | SRE |
| 1:0 | KYM / HTG | ROU | 4:1 | KYL / KAJ | KRM |
| 1:1 | KYM / HTG | HAI | 4:2 | KYL / NAD | KRM |
| 1:2 | KYM / HTU | TKS | 4:3 | KYL / NAG | SRN |
| 1:3 | KYM / HTW | HAI | 5:0 | KYS / NAS | SGT |
| 2:0 | KYH / HTS | NSP | 5:1 | KYH / HTO | HOS |
| 2:1 | KYH / MYO | CTY | 5:2 | KYS / TUP | NSM |
| 2:2 | KYH / TUB | NSP | 5:3 | KYS / BLK | BRD |
| 2:3 | KYH / MYO | NSP | other 0 | KYH / KRN | KRM |
| 3:0 | KYM / MYO | CTY | other 1 | KYH / TUK | KRM |
| 3:1 | KYH / HTR | TKS | other 2 | KYM / MEM | HAI |
| 3:2 | KYM / KAN | SRM | other 3 | KYM / SNB | HAI |
| 3:3 | KYM / KAB | HAI | | | |

Chapter 0's battles 1–3 are all zero. The engine loads each side's model by its battle character, not by these
words; it does not use the costume models yet.

## Decks

Deck card numbers count from the first deck line of the speaker's line file. Each line file starts with
**system lines**: 45 of them, 54 for KYM and 47 for KAN (`FUN_0004d0cc`). So card n is line n + 45 (or + 54 /
+ 47).

**Deck tables:** 11 files in the talk database. Each is a u32 count (30), then 30 rows of 20 s16, one row per deck
position and one column per battle. A value is the card number + 1, and 0 means empty.

| Talk db slot | File | Used for |
|---|---|---|
| 11–17 | ID14293, ID14284, ID14299, ID14302, ID14309, ID14287, ID14280 | story battles; KYM, HTG, MYO, NAD, TUB, KAN, BLK |
| 18–21 | ID14290, ID14312, ID14296, ID14305 | the other battles (column 0); KRN, TUK, MEM, SNB |

Each table belongs to one character (the second list), whose own decks it also holds.

The EBOOT's map at 0x176DEC gives, for chapter c and battle b, the table (0–6 → slot 11–17) and column:
`{file, column}` at index c · 4 + b (`FUN_0004c988`).

Who gets which deck (`FUN_000170f8`):

- **Opponent (side 1):** story battles use the map entry for (chapter, battle). The other battles use their
  table's column 0.
- **Player (side 0):** in chapter 0 (the tutorial), the entry for (chapter, battle + 1). Elsewhere, the player's
  own deck for that character from the save (`FUN_0002ece0`, the deck editor).

The 30 numbers are copied into the setup and then into each player (`FUN_0003c048`).

**The save's decks:** the save data in RAM (`*(0x176320)`) holds one record of 0x16C bytes per battle
character at +0xC0 + character × 0x16C: the current deck number (0–2), then three decks of 30 s32 cards
(`FUN_0002ec48`, `FUN_0002ed18`). A battle deals the current deck. A new game (`FUN_0002e944`) sets the current
deck to 0 and fills deck n with column table[character × 18 + n] of the character's deck table. The table is 12 ×
18 s32 at 0x150B80. Its columns 3–16 are preset decks offered with the player's three (`FUN_000139ac`,
`FUN_0004c5d4`). The save file holds the same records ([save-format.md](save-format.md)).

**The deck editor** (page 0xC, `FUN_000a8570`; its load at 0xA8B68) lists card n of the character when the card is owned
and the line's class allows it. `FUN_000c78b4` tests the card's [item](save-format.md#unlocks-and-items) in the save.
The class is the line's byte +0x00, and it must be 1 or 2 (`FUN_0004b488`). The random deck builder (`FUN_00013b3c`) and
the theater's line lists (`FUN_000c0ebc`) use the same rule (read from the code, 2026-12-10). A line's s16 at +0x02 is
its unlock: below 0, owned from a new game (`FUN_000c6bb4`); otherwise owned once unlock +0x02 − 1 is given
(`FUN_000c4fb4` → `FUN_000c6cdc`). Class counts (counted in the files, 2026-12-10; class 2 is in no file):

| | KYM | HTG | MYO | NAD | TUB | KAN | BLK | MEM | SNB | KRN | TUK |
|---|---|---|---|---|---|---|---|---|---|---|---|
| class 1 | 599 | 475 | 427 | 391 | 412 | 433 | 130 | 397 | 10 | 167 | 154 |
| class 0 | 14 | 22 | 8 | 20 | 26 | 12 | 2 | 13 | 0 | 2 | 1 |
| class 3 | 3 | 3 | 3 | 3 | 3 | 7 | 3 | 3 | 0 | 3 | 3 |

(Deck cards only; every system line is class 1.) The engine has no deck editor yet.

## Line fields used in battle

In addition to the fields in [talk-lines.md](talk-lines.md#the-files):

| Offset | Type | Meaning |
|---|---|---|
| 0x00 | u8 | class: 1 or 2 (2 is in no file) a card the deck editor and the other card lists can offer, 0 and 3 never offered (`FUN_0004b488`; read from the code, 2026-12-10; see [Decks](#decks)) |
| 0x02 | s16 | unlock: below 0 owned from a new game, else the unlock id + 1 that gives it (`FUN_000c6bb4`, `FUN_000c6cdc`) |
| 0x12 | s16 | **type** for the rock-paper-scissors matchup: 0, 1, 2 (3 = always a draw); also shown when played |
| 0x14 | s16 | strength: how far the line pushes the bar |
| 0x16 | s16 | power: what the line adds to the gauge |
| 0x18 | s16 | taken from the defender's gauge (`FUN_0003af30`, see [the gauge](#the-rules)); 0 in every line file but KYM's line 214 (−30, so it adds 30 × the type factor; test 62) |
| 0x1A | s16 | gauge a combo's first line or a line with +0x1F set needs (10000 = never); a threshold, not paid |
| 0x1C | u8 | combo group (0 = not part of a combo) |
| 0x1D | u8 | combo step |
| 0x1E | u8 | a combo's button class (see [Combos](#combos)); 3 and 4 also change how the line plays (`FUN_0003829c`) |
| 0x1F | u8 | a cut-in card: playable as a cut-in only with gauge ≥ cost (`FUN_0004b3b0`; read from the code) |
| 0x20 | s16 | the patch tool calls it the type (paper / rock / scissors), but the matchup uses +0x12. The cut-in code only checks whether it is 0: a cut-in is possible only when the attacker's line has 0 here |
| 0x22 | s16 | a cut-in card's strength bonus, in percent (`FUN_0004d150` with its last argument 1; read from the code, seen live in test 57: TUB's line 52, +0x22 = 120) |
| 0x24, 0x25, 0x26 | u8, u8, s16 | bonus rule, its condition and its argument (see [Bonus rules](#bonus-rules)) |
| 0x28 … 0x68 | s16 × 3 per opponent | strength in percent against each opponent (see below); +4 the combo percent (see [Combos](#combos)); +2 a gauge percent (read from the code). Both are 100 in all 46,805 entries of the 11 line files, system lines included (counted in the files, 2026-12-10) |

Combos chain deck lines of one combo group: see [Combos](#combos).

## The rules

Read from the code and checked on a whole battle (see Checked).

**Types** (`FUN_0004b5dc`, `FUN_0004d718`): the attacker's line type (+0x12) is matched against the type of the
defender's last line (player +0x324). 0 beats 1, 1 beats 2 and 2 beats 0. A win gives factor 1.2, a loss 0.8 and
a draw (the same type, or the defender's type is 3) 1.0. If the defender has played nothing yet, the attacker wins.

**The bar** (battle +0x44, −1000 to 1000): side 0 pushes it up and side 1 down. A card moves it by

    int((strength × opponent% / 100) × factor)

- strength is +0x14 (× +0x22 / 100 for a cut-in card);
- opponent% is the s16 in the attacker's line record for the defender's character: KYM +0x28, HTG +0x2E,
  MYO +0x34, NAD +0x40, TUB +0x46, KAN +0x3A, BLK +0x4C, MEM +0x5E, SNB +0x64, KRN +0x52, TUK +0x58; a combo
  line (choice 2) is also multiplied by the s16 four bytes later / 100 (see [Combos](#combos));
- a [bonus rule](#bonus-rules) can multiply it (×2, ×3 or ×10, or ×1.2, ×1.5 or ×2 per earlier play) or set it to 4000,
  which wins outright.

The bar moves over 30 frames (`FUN_00037114`). In the tutorial it stops at ±999.

**The gauge** (player +0x10, 0–1000): every card adds its power (+0x16) × the same factor. The code also reads
the gauge percent (the against column + 2) and the bonus rule (`FUN_0003ea38`). At the card scene's end
(`FUN_0003af30`) the defender's gauge also loses line +0x18, after the bonus rule (`FUN_0003ed70`), × the
same factor; each gauge stays within 0–1000 (`FUN_0003d490`). Bonus rules 13–15 set the gain to 2000 and rules
16–18 the loss to −2000, which fills the defender's gauge. The code has a ×1.5 factor for a matchup result of
3, which `FUN_0004d718` never returns, so it never applies. In the line files of all 11 characters the gauge
percent is 100 everywhere and +0x18 is 0 but on KYM's line 214 (−30, a card with no bonus rule), so only that line
and the bonus rules change a gauge (read from the files, 2026-12-04). Line 214 gives the defender 30 × factor: test
62 saw it live, and the engine plays it. It is in none of KYM's deck table columns, and its class is 0, so the
deck editor never offers it ([Decks](#decks)): no deck in normal play holds it (read from the code and the files,
2026-12-10).

**Specials:** with a full gauge (1000), △ starts the player's special (choice 4), unless the player has already
started one or countered (player +0x28, `FUN_0003d564`). See [Specials](#specials) for the timed presses, counters
and pushes.

## Specials

A special is a chain of steps (player +0x24 = 0 … 4, then 5 = over). `FUN_000368dc` plays each step's scene and
advances the step (`FUN_0003cdc0`); the battle runs states 9–0xB meanwhile (`FUN_00035e7c`, `FUN_000394d4`).

1. Step 0: the start line plays (`FUN_0004b6a4`: system line 36 for side 0, 37 for a side 1 played by hand, 38 for
   a CPU) and the gauge empties.
2. Presses 1–3: during each of the next three scenes (system lines 0, 1 and 2) the attacker
   gets one **timed press** (`FUN_000307c8`, `FUN_00030efc`). When the scene ends, or earlier once a key has decided
   the press (see below), a landed press pushes the bar
   (`FUN_0003a7e0`): 667 toward the opponent after presses 1 and 2, stopping at ±999, and 2000 after press 3, which
   wins. Each push adds 125 to the defender's gauge (`FUN_0003d490`). A missed press ends the special, and the
   attacker's system line 4 (the 失敗 scene) plays in state 0xB. The defender can cut that line short with a
   special of its own ([A CPU answering a missed special press](#drawing-and-the-cpus-choice)).
3. After press 3, system line 3 plays and the special is over. The turn passes either way.

The press scenes fit their presses: KYM's lines 0–2 run 241, 125 and 211 frames, for presses due on frame 240, 124
and 139 + 70 (the engine's `--out`).

A press decided by a key ends its scene early. `FUN_00030efc` sets the widget's state 3 when a key lands the press
in a narrow window or misses it; its next update marks the widget done (+0xB0), and `FUN_000394d4` then starts the
next scene (the next press, the miss's line or a counter line) without waiting for the scene's end. A landed wide
window goes to state 2 (mash) and stays there, and a press with no key stays in state 1, so both wait for the
scene's end. Seen live in test 73: KYM's presses 1 and 2, landed on frames 237 and 121, ended their scenes on
frames 238 and 122 (the next scene 2 frames after the press), and a wrong ✕ in press 3's wide window, decided on
frame 144, started TUB's counter line about 65 frames before the 211-frame scene's end. A ○ sent at the same point
landed, the widget stayed in state 2, and TUB's counter line waited for the scene's end. A CPU's press is decided
on its frame by its odds (read from the code). A landed CPU press ends its scene early in the same way (test 88).
TUB's special landed its presses due on frames 100, 223 and 327 at scene frames 99, 222 and 326, and each next
scene started without waiting for the scene's end. The third scene (TUB's line 2, which ends on frame 339) gave
way at frame 328, 2 frames after the landing, as side 0's scenes do. A CPU press that misses gets no key, so its
widget stays undecided and its scene plays to its end (read from the code). Test 97 saw this live, with the
tutorial flags cleared (setup +0x28 and player +0x34): TUB missed press 1 of its special, its scene played to its
last frame (100), state 0xB came 3 updates later, and TUB's line 4 played.

**The timed press** comes from ID14307 (talk db slot 34): u32 count 11, then per character (talk db order: KYM,
HTG, MYO, KAN, NAD, TUB, BLK, KRN, TUK, MEM, SNB) three `{button, frame, width}` triples of s32, one per press. t
counts frames from the start of the press (+0x54), one ahead of the scene's frame: t = the scene's frame + 1
(test 55). The engine's `Press::frame` is the table's frame − 1, on the scene's clock:

| button | Press | Lands when |
|---|---|---|
| 0–6 | △, ○, ✕, □, L, R, L + R (input codes 8, 9, 10, 11, 14, 15, 16) | frame − width < t < frame + 2 |
| 7–13 | the same buttons, the wide window | frame − 39 < t < frame + width |

The right button outside the window, or a wrong button inside it, misses (+0x5C = 2); a wrong button outside it does
nothing. A press not made stays undecided (+0x5C = 0) and does not land. In the wide window (shown as 連打, "mash")
the first right press lands; each further right press only plays the hit again (`FUN_00030efc` state 2; test 87
logged 0x17 for the landing press and for each of six presses after it, from `FUN_00072088`). It also
calls `FUN_000561e0`, which counts the mashes on the event recorder (`*(0x1771F8)`) and records every third one
(`FUN_00056354`, `FUN_0005bf34`) while recorder +0xB518 is set; the recorder is the replay's ([Replays](#replays)). For
example, KYM's presses are ○ at frames 240 and 124 (width 8), then ○ in the wide window at 139 (width 70). The input
codes come from the hand-card buttons (`FUN_0003d6c4`: 8 = △, `FUN_0003d6f0`: 9 = ○, `FUN_0003d71c`: 10 = ✕,
`FUN_0003d748`: 11 = □). The pages' button-to-slot table gives L code 14 (slot +0x19C) and R code 15 (+0x1A4) (read from
the code; [menus.md](menus.md#the-main-menu-page-2)). Live in test 88, L, R and L + R were pressed during KYM's press 1,
which wants ○. `FUN_00030efc` received press buttons 4, 5 and 6, which `FUN_000c2f94` decodes from input codes 0xE, 0xF
and 0x10, and each of the three missed the press.

**Counters:** if the defender's gauge is full (`FUN_0003d58c`), the defender gets a press of its own with each of
the attacker's (`FUN_0003039c`, `FUN_00030628`: input code 8, △). If it lands (+0x6C = 1), both gauges empty and
both sides race through 12 button prompts (choice 5; `FUN_00036064`, `FUN_00030a6c`, `FUN_00031438`; read from
the code, seen live in test 65):

- Each side's row is 12 of one random face button (random & 3). In the defender's row two prompts, at random places,
  are another random button.
- A human advances on the right button (tone 0x17, but not on the 12th: `FUN_00031438` returns first); a wrong face
  button plays 0x19 and does not advance; L and R are not read (all seen live in test 72). A CPU advances with
  its AI odds +4 on every frame: test 69 saw TUB make 3 presses in 240 frames at odds 1 and 10 at odds 5.
- The race widget (HUD +0x3C, mode 4 at +0x10; its +0x14 counts down one per frame) starts with anim 0x33 and a
  30-frame wait (`FUN_00072370`), then shows 0x36 and 0x37 for 30 frames, 0x38 for 60, and 0x39 to its end
  (`FUN_0007319c`): 153 frames in all, 0x39 taking 33 (test 69). Then the 12 prompts show and anim 0x3A runs frames
  0–240 (stage +0xC = 1); the battle takes presses from then (in test 69 the same frame or 2 later). The race stops at
  frame 240 or when a side makes its 12th press (`FUN_00072418`); test 69 timed 240 frames on the widget's clock.
- The result shows for 45 frames before the battle goes on (`FUN_000724b8`, given 1 for the winner and 0 for the
  loser by `FUN_00039854`; only the player's side shows it, `FUN_00030428`): 0x34 with tone 0xA for a win, 0x35 with
  tone 0xB and the prompts on frames 50–80 (壊) for a loss.
- The winner (`FUN_00039854`, `FUN_000361d8`): the attacker if it finished first or on the same frame; else the
  defender if it finished; else whoever made more presses, a tie going to the attacker.
- The scenes: the defender's counter line (slot 29 / 30) plays first, once the press's scene has ended or the
  attacker's press is decided (`FUN_000394d4`, see the timed press above). Test 72 saw it after press 1's scene
  (241 frames), the press missed with no key or landed on the scene's last frames. Test 73 saw it start while press
  3's scene was still playing, after a wrong key decided the press. State 0xC waits for the line's end, then starts
  both race widgets (state 0xD) over that scene. After the race the local side's line for the outcome plays
  (slots 31–38) and state 0xE waits for its end (`FUN_00036a44`, `FUN_00036064`, `FUN_00036abc`, `FUN_00036b3c`;
  read from the code, drawn by the engine in test 71). After a race the attacker won, its special went on to
  press 2 (test 72). The caller runs `FUN_00036b3c` when the attacker won the race and `FUN_00036abc` when the
  defender won. Live in test 88, side 0 attacked and won three races; each ran `FUN_00036b3c` and played slot 33,
  KYM's line 41. Test 97 logged every update of two races in the tutorial, with its flags cleared and no key
  pressed. Each race held state 0xD for 438 updates, the sum of the engine's `battle::RACE_INTRO` (153), `RACE`
  (240) and `RACE_RESULT` (45). KYM won the first race and lost the second. After the won race, line 41 (阻止成功
  on cyan, frames 0–60) played, and press 2 started 3 updates after its last frame. After the lost race, side 0's
  line 42 (阻止失敗 on pink, frames 0–60) played in state 0xE. State 0xF came 3 updates after its last frame, and
  TUB's special started 2 updates after that (state 8, then state 9 on the next update).
- Side 0 as the defender, live in test 98 (every update logged). In three of TUB's specials in the tutorial, once
  the special had started, the test cleared the tutorial flags, gave KYM a full gauge with +0x28 clear, and pressed
  △ at frame 95 of TUB's press 1 scene (the press was due at 100). KYM's counter landed each time. State 0xC came
  2 updates after the press scene's last frame, KYM's line 33 (frames 0–16) played from the next update, and state
  0xD came 3 updates after the line's last frame. In races 1 and 3 no key was pressed, and KYM lost: state 0xD held
  for 438 updates, then line 40 (超必殺技返シ 失敗 on pink, frames 0–60) played. TUB's countered press 1 counted as
  landed (bar −667), and its press 2 started (state 0xA) 3 updates after line 40's last frame. In race 2 the test
  pressed the face buttons in turn, one every 3 updates from the race's update 150, and KYM won: state 0xD held for
  325 updates. Line 39 (超必殺技返シ 成功 on cyan, frames 0–60) played, state 0xF came 3 updates after its last
  frame, and KYM's special started 2 updates after that (state 8, then state 9).
- Both gauges empty and the defender's +0x28 is set. If the attacker wins, the press counts as landed
  (`FUN_0003a7e0` with 1). If the defender wins, the attacker's special ends, the defender's starts
  (`FUN_0003c970`, state 0xF) and the bar stops at ±999 short of the attacker's end.

**The CPU** (`FUN_00030efc`, `FUN_00030628`, `FUN_00031438`) lands a timed press with odds +8 / +0xA / +0xC of its
AI record, rolled at the window's frame. It counters with odds +2 and makes each race press with odds +4 per
frame. In the tutorial the CPU always lands its presses; with the tutorial flags cleared, TUB missed one in
test 97. A CPU only starts specials and counters against KYM (player +0x5AC, `FUN_0003c048`), and never when
setup word 5 is 29 (player +0x5A8, `FUN_0003d1ac`; battle 3:3). Outside the tutorial it starts one only as an
interrupt during the other side's card (see [Interrupts](#drawing-and-the-cpus-choice)); its own card choice
(`FUN_000407b4`) starts one only in the tutorial, with a full gauge (read from the code). A special also needs
player +0x28 clear: it is set when the side starts a special or counters (`FUN_0003cdc0`, `FUN_0003ceac`; not in
the tutorial), so a side has one special or counter
per battle. The players are made once, at the battle's start (`FUN_00034854`), and the set-up that shows a round's title
(`FUN_00043398` step 3: `FUN_000350d8` → `FUN_00034b70` → `FUN_0003c048` → `FUN_0003c18c`) clears +0x28 only while
battle +0x2C (the rounds played, [The round](#the-round)) is 0.
That set-up runs at every round's start (test 60), so +0x28 lasts the battle (read from the code; seen live in
test 65: both sides' +0x28 were still set in round 2, and with both gauges full for 150 s neither side started a
special).

The CPU's AI record (`FUN_0004cdf4` → `FUN_0004d818`):

- Every used setup has mode 2 (chapter 0's battles 1–3 are empty), so story and other battles both come here.
  `FUN_0004cdf4` tests mode 2 twice, so the other battles' own groups (records 0x74–0x87, read by `FUN_0004cf7c`)
  are never used. Records 0–10, one per battle character (`FUN_0004ced0`), are for a mode other than 2, which no
  used setup has.
- Five records from 0x10 + (chapter − 1) × 0x14 + battle × 5, from 0xB in chapter 0, and from 0 otherwise (the
  other battles, chapter −1).
- `FUN_0004cdb0` turns the rounds won (setup +0x134 + side × 4) into the ids looked for: 5 when both sides have won
  a round, 4 when only the CPU has, 3 when only its opponent has; then 6. The first of the five records with the
  first of those ids is used.
- The story groups hold only ids 1, 2 and 6, so a story CPU always gets its id-6 record. The other battles get
  record 0 (KYM's character record: counter 50, race 10, special 50, presses 80 / 80 / 80, combo 40, sequences
  80 / 70 / 60).

The story id-6 records have counter 50, special 50 and presses 80 / 80 / 80. The race odds are 1 in chapter 0, 12
in chapter 1, and 5 to 20 later (chapter 2: 12, 8, 10, 8; 3: 8, 12, 15, 15; 4: 15, 15, 5, 5; 5: 5, 12, 10, 20; read
from ID14282, 2026-12-05).

**Winning** (`FUN_0003b210`, at the end of every turn): the round ends when the bar is at ±1000 (a battle is
[best of three rounds](#the-round)). Plus means side 0 wins, minus side 1. Battle +0x4DC becomes the winner (it starts
at 3 = none) and +0x4E0 records how the battle was won (8 by a finished special, 9 by choice 5, 7 otherwise). If both
players have run out of cards, the bar is set to ±1000 by its sign (a tie goes to side 0). The ending plays the event
line in slot 14 (TUB: line 18).

**The reversal** (`FUN_0003b210`, read from the code, 2026-12-10): when KYM loses a round while setup +0x18C is set
and the winner already has a round, one random number % 10 = 0 makes KYM the winner instead, with +0x4E0 = 10.
Setup +0x18C is set by `FUN_0003b880` when the lines played match a pattern (`FUN_0004da68`). Such a round plays
KYM's event 7 line ([System lines](#system-lines)) in place of the loser's line and decides the whole match
(`FUN_0002f1f0` reads setup +0x17C). The engine does not do this yet.

## Combos

A combo (choice 2) plays its first line from the hand, then further lines straight from the deck.

**Starting** (`FUN_0004b2ac`): a hand line with +0x1C set, +0x1D = 1 and the gauge at its cost (+0x1A) or more.
The cost is not paid. A next line must also exist (below).

- The player presses □ (`FUN_0003f0b8` sends the cursor's slot and event 0x16; `FUN_0003f5e8`). On a card that
  can't start a combo, □ plays a cut-in card (+0x1F set, mode 4) or does nothing.
- A cut-in card (choice 3) that can start a combo starts one: `FUN_0003f5e8`'s □ path sets +0x330 when a next line
  exists, the card stays a cut-in (+0x30 = 3) and `FUN_0003cc30` queues the combo, so the cut-in's line is the
  combo's first (read from the code). Only KYM's line 200 and MEM's line 53 are both cut-in cards and combo starters,
  and neither is in a deck a CPU is dealt in a story or other battle (read from the deck tables). Seen live for side
  0 in test 66: □ on KYM's line 200 during TUB's card gave choice 3 with +0x330 = 1 and one line queued (+0x434 = 1),
  took 100 gauge, pushed 660 (220 × 300 %) and gained 50; the sequence was not pressed, so the combo ended there.
  Test 67 pressed it: the cut-in combo went on as an ordinary one. Each landed sequence took 100 gauge as it ended,
  the cut-in's gain of 50 showed as line 201 started (state 4, choice 2), and lines 201 and 202 pushed 152
  (190 × 0.8) and 228 (190 × 1.2) against TUB's line 45 (type 2), gaining nothing. The last push was under 300, so
  no reply followed (`FUN_0003a7e0`); line 200's 660 raised the reply counter but, with a line queued, played none.
- A CPU rolls its AI record's odds +0x14 at every card choice (`FUN_000407b4`, one random number). If the roll passes
  and a hand card can start a combo, a second random number picks among those cards.

**The next line** (`FUN_00040494`, called from `FUN_0003e22c`): it needs a gauge of 100. The search runs over deck
positions from +0x30C whose entries have +8, +0xC and +0x10 all 0 and whose line has a combo group. Lines already
queued in this combo (player +0x438, count +0x434) are skipped. It takes the same group's smallest higher step (the
first position on a tie). If there is none, it takes the first line of any group with a step above 1. The found
entry gets +0xC = 1 at once. The draw (`FUN_00040050`) skips entries with +8, +0xC, +0x10 or +0x14 set, so that line
is never dealt.

**Each line** (`FUN_00038634`, `FUN_0003a7e0`): the push is int(int(strength × against% / 100) × combo% / 100)
(`FUN_0004d150`; combo% is the against column + 4, 100 in every line file, so this step never changes a push),
then the bonus rule (`FUN_0003e610`, below), then × the type
factor against the defender's last line. The defender plays nothing, so every line of the combo is matched
against the same defender line. No gauge is gained (`FUN_0003af30` is skipped for choice 2). The attacker's +0x324
follows each line.

**The button sequence** (`FUN_000301f8`), when a next line was found: 2 buttons for +0x1E up to 2, 3 for 3, 4 for 4,
5 for 5 or above. Each button is one random number & 3: △ ○ ✕ □ (input codes 8–11). `FUN_00030c88` checks it:

- The player must press the buttons in order; a wrong button misses.
- A CPU rolls once, with AI odds +0x16, +0x18 or +0x1A for +0x434 = 0, 1, or 2 and more lines queued. The first
  sequence runs with +0x434 = 1. A CPU's landed sequence takes its 100 gauge as the sequence starts (test 66).

A landed sequence takes 100 gauge and plays the next line. A missed one ends the combo.

**The reply after a combo** (`FUN_00038b1c`): the defender's reply is decided only when no next line is queued, so a
middle line never gets one. After a missed sequence the line just played decides it (`FUN_0003a7e0`: a push of 300
or more raises the reply counter at battle +0xA8 + defender × 4 and the reply follows). Test 66 saw this twice: TUB's
combo pushed 302 on its second line and missed its sequence, and KYM's cut-in combo pushed 660; both went on to state
7, the reply playing (states 6 and 7 are read from `FUN_00035d58` and `FUN_000367fc`).

**CPU combos, live** (test 66, TUB's group 18: lines 413–416): the pushes were 360 and 302 (KYM had played nothing,
so × 1.2 each), and 360, 252 and 220 against KYM's line 453 (type 0: × 1.2, 1.0 and 0.8). The second ended the
round at −1000.

KYM's tutorial combo (group 3): cards 96 (line 150: step 1, cost 500, type 0, strength 220), 97 (line 151: step 2,
type 1, 220) and 98 (line 152: step 3, type 2, 190). 96 and 97 carry rule 3. Against TUB both percents (+0x46,
+0x4A) are 100 on all three.

## Bonus rules

A line's bonus rule (+0x24), with its condition (+0x25) and argument (+0x26), changes the push (`FUN_0003e610`, in
every choice), the gauge gain (`FUN_0003ea38`) and the defender's loss (+0x18, `FUN_0003ed70`). Read from the code;
rules 3, 4 and 16 seen live in test 63, rules 2, 10 and 13 in test 66, and rules 1, 5, 6, 14, 15 and 18 in test 68
(with HTG and NAD as the CPU). Rules 7–9, 11, 12 and 17 are in no line file (read from the 11 files, 2026-12-05).
Test 68 also showed rule 1 doubling the gain as well as the push, rule 6 on KYM's line 489, whose condition is HTG
(2), and rule 16 with condition 14. Rule 2's push confirmed the order: int(int(276 × 3) × 0.8) = 662, where the type
factor first would give 660.

**The condition** (`FUN_00040e14`) is on the opponent's character, by its code (KYM 1, HTG 2, MYO 3, KAN 4,
NAD 5, TUB 6, BLK 7, KRN 8, TUK 9, MEM 10, SNB 11):

| +0x25 | The opponent is |
|---|---|
| 1–11 | the character with that code |
| 12 | anyone |
| 13 | KYM or MEM |
| 14 | anyone but KYM and MEM |
| 15 | MYO, NAD, SNB, KRN or TUK |
| 16 | KYM, HTG, TUB, KAN, BLK or MEM |
| 17 | MYO, BLK or SNB |

**The history** (player +0x4B0 count, +0x52C cards, +0x4B4 deck positions; newest first, at most 30): a line is
added as its scene starts (`FUN_0003a0ec` → `FUN_0003c98c` for a card, `FUN_0003ca84` for a combo line,
`FUN_0003cc30` for a cut-in). It counts as run to its end when its deck entry's +0x14 is set (`FUN_0003cf94`), as
its scene ends: a card's in state 3 (`FUN_00038634`), a combo line's in state 4 (`FUN_00038b1c`), a cut-in's in
`FUN_00039024`. A cut card never gets there. The history and +0x328 are emptied at each round's start (`FUN_0003c18c`).
In the tutorial (player +0x34 = 1) no line is marked, so rules 4–6 and 10–18 never apply there (test 63).

A line's count is this play plus each earlier entry of the same card that ran to its end.

| Rule | Effect |
|---|---|
| 1, 2, 3 | ×2, ×3, ×10 when the rule table has, in column +0x26 − 1 of any row, the opponent's code and the opponent's last card + 1 (player +0x328 holds the opponent's last card, −1 before it has played, set as each line plays, `FUN_0003d6b8`; seen in test 68). The table (`FUN_0004cc5c`) is the file two IDs below the character's line file: u32 count, then rows of 10 × (s16 code, s16 card + 1) |
| 4, 5, 6 | × 1.2, 1.5, 2 for each earlier entry of the same card that ran to its end, truncated after each step |
| 9 | push 4000 when a chain of rule 7 and 8 lines linked by +0x26 ends in a rule 7 line. No line file uses rules 7–9 |
| 10, 11, 12 | push 4000 when the count is over 8, 6, 4 |
| 13, 14, 15 | gain 2000 when the count is a multiple of 7, 5, 3 |
| 16, 17, 18 | loss −2000 (the defender's gauge fills) when the count is a multiple of 5, 4, 3 |

## Drawing and the CPU's choice

Decks are never shuffled. They are copied in table order (`FUN_0003c048`); what varies is how cards are drawn.

**Random numbers** (`FUN_000e9aec(32)`): a 32-bit shift register at `0x17F3F0`, stepped 32 times per call:
x = (x << 1) | ((x >> 31) xor bit 4 of x). The call returns x − 1.

**Drawing** (`FUN_00040050`, after every card): each empty hand slot, in order, gets a new deck position. The played
card's slot is refilled in place; the other cards stay where they are.

- Random draw (player +0x5CC = 1, set for every player by `FUN_0003c048`): the undealt positions are listed in
  order and the slot gets list[random % count]. The position is marked dealt (deck entry +8).
- In order (+0x5CC = 0): the next undealt position from +0x30C. `FUN_0003d184` sets this for the CPU in a setup
  with mode 2 (every used one, story and other battles), but only while no round has been played: from round 2
  the CPU draws at random too (read from the code; seen live in test 60, its +0x30C stayed 0 in round 2).
- Tutorial (setup +0x28 set): both players get +0x34 = 1, and the player's hand is always deck positions 0–2.

**The CPU's card** (`FUN_000407b4`) uses the AI record from `FUN_0004cdf4` (`FUN_0004d818`; see
[Specials](#specials)):

1. Combos: one random number against odds +0x14 at every choice, then a random hand card that can start a combo
   (see [Combos](#combos)).
2. With player +0x5A4 (set by `FUN_0003d184` in story and other battles, every round): the hand card with the
   lowest deck position, so in the first round, drawn in order, the deck plays in table order.
3. Otherwise (no used setup): with odds +0x1C, only cards that win the type matchup (`FUN_0004b5dc`) count,
   unless none does. Then with odds +0x1E the strongest (+0x14), or with odds +0x1E + +0x20 the one with the most power
   (+0x16), or else any of them. Ties are broken at random.

**Interrupts** (read from the code; a special's cut at 60 % seen in test 55, a cut-in in test 57): `FUN_0003e3a4` runs
only for the defender, in mode 4, which the attacker's card start sets (`FUN_0003c654`). It decides once, 45 frames into
the attacker's card or first combo line, and acts 2 frames later. Live in test 88, by the scene counter the battle
reads, the roll came at frame 43, choice 3 was stored at frame 45 and state 0xF followed at frame 46. The 2-frame gap
fits the code; why the roll comes at frame 43, not 45, is not yet known. The special: a CPU playing against KYM (player
+0x5AC) starts it with odds +6 when its gauge is full (`FUN_0003d564`). Otherwise, with odds +0x10 (+0x12 against a
combo), it picks a card that passes `FUN_0004b3b0` (line +0x1F set, the cost +0x1A ≤ gauge). The cost is only a
threshold. A played cut-in always takes 100 gauge (`FUN_0003cc30` calls `FUN_0003d490` with −100; tests 66 and 88, where
KYM's gauge went 750 → 650). Live in test 88, TUB's deck was all card 7 (+0x1A = 750) and its AI record's odds +0x10
were 50. At gauge 800 every hand card passed, and each roll under 50 cut in; at gauge 730 every card failed, and no
cut-in came. That is choice 3, a cut-in: in states 3 and 4 (`FUN_00038634`, `FUN_00038b1c`), when the attacker's last
line has +0x20 = 0 or there is none, the defender's choice 3 shows 割込 (prompt anim 49) with sound effect 0x1A
(`FUN_00071fdc`), ends the attacker's combo and goes to state 0xF; otherwise the choice drops to 1. One 0x1A played in
test 53's match. The interrupted card gets no gauge and no reply, and its push stops at 60 % (the bar's 30-frame move is
cut at frame 18). During a combo (+0x330 set) the defender's special (choice 4) waits for the combo's end, while a
cut-in (choice 3) cuts it at once (`FUN_00038b1c`). A special that cuts a card stops the bar at ±999. State 0xF swaps
the sides, the interrupter's special or cut-in card plays, and the interrupted side attacks next. In the tutorial traces
(test 55) TUB's special cut KYM's card 7 (line 61: 170 × 100 % × 1.2 = 204), and the bar moved +122, 60 % of it (−980 →
−858, and −940 → −818 in a second run). The engine follows this for a CPU defender (`battle::interrupt`, `Battle::cut`,
`Battle::cut_in`; test 56): a cut-in card cuts the scene after 52 frames (`battle::CUT`) and a special after 50
(`battle::SPECIAL_CUT`). A cut-in shows 割込 (anim 49 and tone 0x1A) from the scene's frame 46, as the game did live
(test 85; [battle-screen.md](battle-screen.md#other-widgets-read)). A special decided during a combo plays after the
combo and its reply; a cut-in cuts the combo's first line.

**A CPU's cut-in card, live** (test 99, run b2, every update logged). TUB cut KYM's card with a cut-in card three
times, always on the same frames of the cut card:

| Frame of the cut card | What happens |
|---|---|
| 44 | the countdown (+0x5B0) reaches 0 |
| 46 | choice 3 and state 0xF; 割込 shows its frame 1 |
| 47 | state 0 |
| 48–50 | state 2 |
| 51, its last | state 5; TUB's gauge goes from 800 to 700 |
| where 52 would be | the cut-in card's scene shows frame 0 |

So the cut card plays 52 frames. A special cuts it after 50 frames (tests 94 and 98), because its state 8 leads to
frame 0 in 2 updates, while a card's state 2 takes 4.

The engine was compared with these captures on rows 100–170 of the screen. On frames 0–23 of the cut-in card's scene
(TUB's scene 53), while 割込 still shows, it differs by 1.2–4.0 of 255. On frames 32–64, with 割込 gone, it differs by
2.3–2.4 right of the hand (x 60 and up; measured again with the engine of 2026-12-21).

**Mode 4** (`FUN_0003c654`, read from the code, 2026-12-10) is set on the defender when the attacker's card starts
(`FUN_0003829c`), when a combo goes on to its next line (`FUN_00038634`) and when the attacker misses a special
press (`FUN_000394d4`). It sets +0x2C = 4, +0x5B0 = 45 (the CPU's countdown, `FUN_0003e1f8`) and +0x5B4 = 3, and
clears +0x5B8 … +0x5C8. For a human it also marks each hand card on the screen by `FUN_0004b2ac` and
`FUN_0004b3b0` (the cut-in test; `FUN_00069d2c`) and shows whether the attacker's last line allows a cut-in
(`FUN_0004b44c`, `FUN_00069ccc`). For a human it also opens the hand (`FUN_00069b94`), without starting its time
limit ([battle-screen.md](battle-screen.md#hand-cards-id13711)). In test 95 (every update logged), side 0's hand
stood open and idle (state 0xC) while TUB's card played; its time limit's run flag (+0x50) was clear and its count
(+0x54) stayed at 150. `FUN_0003c4a8` ends the mode.

**Side 0 interrupting** (read from the code, 2026-12-10). A human defender has no countdown: on every update in mode
4 (`FUN_0003c2c8`):

- △ with a full gauge and +0x28 clear (`FUN_0003dac4`) posts event 0xD; `FUN_0003e190` takes it and sets choice 4
  (`FUN_0003c970`). This check does not look at the hand widget (read from the code, test 95).
- The buttons below are read only while the hand widget is ready: `FUN_00069dc8` set (the hand in state 0xC or
  0xD, [battle-screen.md](battle-screen.md#hand-cards-id13711)) and `FUN_00069dbc` clear (`FUN_0003f0b8`).
- □ on the cursor's card posts the slot's event and 0x16 (`FUN_0003f0b8`). `FUN_0003f5e8` sets choice 3
  (`FUN_0003c964`) when the card passes `FUN_0004b3b0` and the attacker's last card (+0x328) has +0x20 = 0
  (`FUN_0004b44c`). A cut-in card that also starts a combo with a next line sets +0x330 as well.
- ○ on a card only picks it (choice 1). States 3 and 4 ignore that choice, but the pick stays: it is side 0's card in
  its next turn ([The round](#the-round); live in test 101).

The attacker's state then acts as for a CPU's choice: in states 3 and 4 a choice 4 cuts the card at once (after
the combo when one runs) and a choice 3 cuts it when the attacker's line has +0x20 = 0, else drops to 1. State 0xF
clears the bar's move (+0x4C … +0x60), so the push stops where the move is. The move waits while +0x60 counts down, then
runs 30 updates: bar (+0x44) = start (+0x4C) + push (+0x54) × ((30 − left) × 100 / 30) / 100, left being +0x5C,
clamped to ±1000 (`FUN_00037114`). The press goes through the same event queue as the CPU's and, like the CPU's,
acts 2 frames later (test 88):

- △ in mode 4 posted event 0xD on the key's frame (ten presses, each
  sent at scene frame 20, 21 or 23). Choice 4 was stored 2 frames later (`FUN_0003c970`),
  state 0xF followed on the next frame, and side 0's special started (slot 23).
- □ on a KYM cut-in card, with the gauge at 750, stored choice 3 2 frames after the key (`FUN_0003c964`). State 0xF
  followed, and the cut-in card played (slot 2).
- △ during TUB's reply (state 7, at the reply's scene frame 0) stored choice 4 2 frames later, but the reply
  played on. At the reply's frame 45 (`FUN_00035d58`) the battle went to state 0xF and side 0's special started.

**A CPU answering a missed special press** (read from the code, 2026-12-10). After a missed press `FUN_000394d4`
plays the attacker's system line 4 (slots 27/28, `FUN_000369cc`), goes to state 0xB and puts the defender in mode 4.
After 45 updates a CPU defender decides once (`FUN_0003e3a4`), as above. In state 0xB (`FUN_00035fa8`) a choice 4
goes to state 0xF at once, cutting line 4, and the CPU's special plays next; a choice 3 drops to 1, so only a special
can answer. Without one, state 0xF follows once line 4 has ended (`FUN_00031fc0`, `FUN_000358cc`).

Test 97 saw this live, with every update logged. KYM missed press 2 of a special. On the update of state 0xB,
TUB went to mode 4 with +0x5B0 = 45. TUB could not start a special: its gauge was 125, and its counter had set its
+0x28. 45 updates later its count reached 0, and it did not answer. Line 4 (CMN 112, 失敗, frames 0–90) played to
its end, and state 0xF came 3 updates after its last frame. When TUB missed a press instead, side 0 was the
defender, and side 0's hand opened while line 4 played. The hand's state went to 0 on the update of state 0xB and
to 0xC 5 updates later (mode 4's set-up, `FUN_0003c654`, calls `FUN_00069b94`). The hand's time limit did not
run: its +0x50 stayed 0 and its +0x54 150.

Test 98 saw both answers live, with every update logged. For that run the CPU's AI records (ID14282) were patched
in memory to press odds 0, counter odds 0 and special odds 100, so that TUB would miss its presses, never counter,
and start a special whenever it could.

- Side 0's △: TUB missed press 1 of a special. State 0xB came 3 updates after the press scene's last frame, and
  line 4 showed frame 0 on the next update. On the update of state 0xB the test gave KYM a full gauge with +0x28
  clear, and it sent △ on line 4's frame 19. State 0xF came 4 updates later, on line 4's frame 23, and KYM's
  special start line showed frame 0 after line 4's frame 26.
- A CPU's special: KYM then missed press 1 of the special that its △ had started. On the update of state 0xB the
  test gave TUB a full gauge with +0x28 clear. On that update TUB went to mode 4 with +0x5B0 = 45, and the count
  reached 0 on line 4's frame 44. State 0xF came on frame 46, and TUB's special start line showed frame 0 after
  frame 49. So line 4 played 50 frames (0–49), as the card cut by TUB's special did in test 94
  ([open-checks.md](open-checks.md#battle-rules)).

Test 99 (run a2) logged TUB's answers at her own special odds, 50 (AI +6, read from the file). Only her counter and
press odds were patched, to 0. The test gave her a full gauge with +0x28 clear at each miss. In 11 missed presses,
each roll came where line 4 shows frame 44, as +0x5B0 reaches 0. She answered 6 times, on rolls of 45, 37, 45, 0, 23
and 37. She did not answer 5 times. There the special's roll was 89, 72, 69, 51 and 63, and a second roll followed
for the cut-in (78, 50, 52, 60 and 75). So a missed press is answered as a card is: with the special when
random % 100 is below the record's +6.

The engine plays the CPU's answer since test 98. After side 0 misses a press, a CPU defender decides once, as on
a card (`battle::interrupt`): with a full gauge and +0x28 clear, it starts its special at the odds in its AI
record's +6. Only a special acts: a cut-in it picks is dropped, as the game's choice 3 drops to 1 in state 0xB. A
CPU that does not start its special still draws the cut-in roll, as the game's CPU does, so the roll uses up random
numbers. As on a card, the CPU draws that roll only when side 0's last card in the round (the CPU's +0x328,
`Battle::seen`) has +0x20 = 0, or when side 0 has played no card yet in the round (read from the code). The
special cuts line 4 after 50 frames (`battle::SPECIAL_CUT`), as in the game, and plays next. The engine's own
side 0 lands every press, so only a player in the window can miss one. To check the answer, a local build whose
side 0 missed every press (not committed) rendered `--battle 0:0 --seed 7 --out` in test 98. TUB answered KYM's missed
press 1, line 4 showed over frames 3707–3758, and TUB's start line (line 38) followed. The cut was 52 frames then; it
was not rendered again with 50.

Without an answer, line 4 plays to its end, and then the turn passes. After a lost race the engine plays no line
4, as the game does, because the defender's special follows. Three shortcuts remain:

- Side 0 never answers a CPU's missed press, because the engine's side 0 never interrupts.
- Side 0's hand stays closed during line 4, where the game's opens (test 97).
- The cut-in roll takes the card odds (AI +0x10), where the game picks the odds by the CPU's +0x32C, the last
  line's combo flag (read from the code). This changes only later random draws, because the cut-in is dropped
  either way.

After side 0's turn with no card, the game sets the CPU's +0x328 to −1 (`FUN_0003d6b8`; read from the code, logged in
test 102). Since test 102 the engine clears `Battle::seen` on such a turn too.

## The player object

Two per battle, at battle +0x10 (side 0) and +0x14 (side 1).

| Offset | Meaning |
|---|---|
| +0x00 | side |
| +0x04 | 0 = human, 1 = CPU |
| +0x08 | battle character |
| +0x10 | gauge, 0–1000 (`FUN_0003d490` clamps it) |
| +0x24 | step of a running special (0–4; 5 = none) |
| +0x28 | a special was started or a counter made (`FUN_0003d564` then refuses a special) |
| +0x2C | mode: 2 choosing a card, 3 a combo's button sequence, 4 defending: a special or cut-in possible, 6 a counter |
| +0x30 | what the player chose: 1 a normal card, 2 a combo, 3 a cut-in card (`FUN_0003c964`), 4 a special started with a full gauge (`FUN_0003c970`), 5 a counter's race (`FUN_0003c908`) |
| +0x3C | the deck: 30 entries of 0x18 bytes, `{line, …}` with four flags: +8 dealt, +0xC queued in a combo, +0x10 played, +0x14 run to its end |
| +0x30C | next deck position to draw from (in-order draw) |
| +0x310 | the hand: 3 deck positions (−1 = empty) |
| +0x31C | chosen hand card (3 = none), +0x320 its deck position |
| +0x324 | deck position of the last line played (the one the opponent's next card is matched against) |
| +0x328 | the opponent's last card (bonus rules 1–3) |
| +0x330 | 1 while a combo runs; +0x338 the next line, +0x33C its deck position |
| +0x344 | the combo queue (up to 30 lines) |
| +0x434 | lines queued in this combo, +0x438 those lines |
| +0x34 | 1 = tutorial (setup +0x28, copied when the players are made, `FUN_00034854`): fixed hand, and no deck entry marked as played or run to its end |
| +0x4B0 | the history's count; +0x4B4 its deck positions, +0x52C its cards ([Bonus rules](#bonus-rules)) |
| +0x5A4 | CPU plays its oldest card (mode 2) |
| +0x5CC | 1 = random draw, 0 = in order |

The CPU's odds (in percent) come from an AI record in ID14282 (talk db slot 33: 136 records of 0x28 bytes); see
[the CPU's card](#drawing-and-the-cpus-choice).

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
| 9 | defender's reply: system line 53 for KYM, 44 for every other character, KAN included (`FUN_0004bd6c`) | after a push of 300 or more (state 6) |
| 10 | system line 1–3 (the attacker's +0x24 − 1) | `FUN_000368dc` |
| 14 | event lines (0x17 and others; a free battle's intro and round start, events 0–4; the loser's line, event 5; the winner's, event 6) | `FUN_00037eac`, by event |
| 15, 16 | system line 32 | the attacker played no card |
| 17, 18 | system line 8 | battle start (the first attacker's) |
| 23, 24 | system line 36 (TUB: 38) | `FUN_000368dc` |
| 25, 26 | system line 0 | " |
| 27, 28 | system line 4 | the attacker's missed special press (state 0xA → 0xB) |
| 29, 30 | system line 33 (side 0), 34 (side 1 by hand), 35 (a CPU; `FUN_0004b85c`) | the defender's landed counter (`FUN_00036a44`); state 0xC waits for its end |
| 31–34, 35–38 | system lines 39–42 of side 0 / side 1 (`FUN_0004b9bc`–`FUN_0004ba40`) | after the counter's race, state 0xE: the local side's line, 41 / 42 when it attacked and won / lost, 39 / 40 when it defended and won / lost (`FUN_00036b3c`, `FUN_00036abc`; test 65 saw slots 31–38 loaded; first taken for the battle's end) |

Slots in pairs are side 0, side 1. The line numbers are the ones preloaded for KYM and TUB in the tutorial.

**A hand slot becomes empty when the deck runs out** (read from the code, test 101). `FUN_00040050`, which
[deals the cards](#drawing-and-the-cpus-choice), takes a deck entry only when its four flags are clear
([the player object](#the-player-object), +0x3C). Two of the flags, "played" (the entry's +0x10) and "run to its end"
(+0x14), are cleared only by the round's set-up (`FUN_0003c3a8`). So each side can play each of its 30 cards once a
round. This probably explains the empty cards of test 92 (inferred). That test rewrote the deck's cards but not their
flags, and it kept resetting the bar, so its round could go past 30 cards.

**A turn with no card** (read from the code; seen live in test 96, below). ○ or the time-out on an empty slot of side
0's hand still picks that slot. `FUN_0003f5e8` sets the player's chosen hand card (+0x31C) to the slot, its deck
position (+0x320) to −1 and the choice (+0x30) to 1, a normal card. The pick plays tone 0, where a card plays its own
tone. It does not call `FUN_00069c34`, which sets the hand's chosen slot (widget +0x40), so the hand plays anim 0 frames
20–24 instead of the decide and skips the fly-in ([battle-screen.md](battle-screen.md#hand-cards-id13711)). A CPU with
an empty hand picks one of its empty slots (at random in story and other battles, `FUN_000407b4`). The turn then runs
states 2, 3 and 0xF, as a card with no reply does. Its subtitle is "……", entry 7 of system text group 1 (ID14266;
`FUN_0003706c` and `FUN_000370c0` with line −1). `FUN_0003c98c` sets the side's last line played (+0x324) to −1, so the
next card played against that side wins its matchup. `FUN_00075f50` hides side 1's held type icon on such a turn
([battle-screen.md](battle-screen.md#hand-cards-id13711)).

Live in test 96 (every update logged), two of side 0's turns (the time-out on an emptied front slot) and three of side
1's turns (an emptied hand) each played such a turn. No banner showed, the bar did not move, the defender went to mode 4
(defending, [the player object](#the-player-object)) as for a card, and state 3 refilled the emptied slots. ○ on an
empty slot was not tried until test 102 (below). In the last run (h1), side 1 played a card first. On its next turn,
with its hand emptied, its held type icon (紙) was gone from the update the battle entered state 3, one update before the
turn's scene showed its frame 0 ([battle-screen.md](battle-screen.md#hand-cards-id13711)). The test emptied the slots at
the turn's start, after state 3 had already preloaded slots 2–7 with the old cards, so the scene that played was the old
card's. When the game reaches such a turn itself, the slot it plays holds line −1, and `FUN_00031a94` loads line −1 as
system line 32 (read from the code). Every character's line 32 uses common scene 34 (CMN 135), as its line 8, the
round's start line, does (read from the line files). Test 92 saw CMN 135 play for a deck card that the hand showed as
empty. The engine plays system line 32 (`battle::NO_CARD_LINE`).

Test 102 emptied side 0's slots the game's own way. It marked every card of side 0's deck as dealt, so a played card was
not replaced (every update logged):

- The turn starts as with cards, and waits. ○ and □ on the empty slot both gave the turn with no card, with CMN 135.
- On the update a card would start on, the CPU goes to mode 4 with its countdown (+0x5B0) at 45, and its +0x328 becomes
  −1.
- The CPU can cut such a turn. With a full gauge its special did so once: state 0xF came on the scene's frame 46, and
  the special's start line followed after frame 49, as on a card.

The engine does the same since test 102: side 0's turn waits for a choice, and the CPU decides once whether to
interrupt.

### System lines

What picks each system line (read from the code, 2026-12-10: the getters `FUN_0004b6a4`–`FUN_0004c550` and their
callers `FUN_00037608`, `FUN_00037a84`, `FUN_00037eac` by event, `FUN_000369cc`). "1 of 3" is one random number % 3.

| Line | Slot | When |
|---|---|---|
| 0 | 25/26 | a special's press 1 scene |
| 1, 2 | 10 | press 2 and 3 scenes (line 0 + step − 1) |
| 3 | 10 | the special's end, after press 3 |
| 4 | 27/28 | the attacker missed a special press (state 0xB) |
| 5 | 14 | free battle intro, event 0 |
| 6, 7 | 14 | free battle round start, events 3 (side 0) and 4 (side 1) |
| 8 | 17/18 | a round's start, each side's (`FUN_00037608`; KAN with model 29: 45) |
| 9–11, 1 of 3 | 14 | the match's winner, event 6 (KAN with model 29: 45) |
| 12–14, 1 of 3 | 14 | the round's loser when the winner now has 2 rounds, event 5 (KAN with model 29: 46) |
| 18–20, 1 of 3 | 14 | the round's loser in other rounds, event 5 |
| 23–25, 1 of 3 | 14 | free battle intro, a human side 0, event 1 |
| 26–28, 1 of 3 | 14 | free battle intro, a human side 1, event 2 |
| 29–31, 1 of 3 | 14 | free battle intro, a CPU side, events 1 and 2 |
| 32 | 15/16 | no card; also the line of any slot loaded with −1 (`FUN_00031a94`); battle character 9 gets 21 |
| 33, 34, 35 | 29/30 | a landed counter: side 0 / side 1 by hand / a CPU |
| 36, 37, 38 | 23/24 | a special's start, same split |
| 39, 40, 41, 42 | 31–38 | after a race, one per outcome (`FUN_0004b9bc`, `FUN_0004b9e8`, `FUN_0004ba14`, `FUN_0004ba40`) |
| 44 (KYM 53) | 9 | the defender's reply |
| KYM 43–52 | 14 | KYM's reversal win, event 7, by opponent: HTG 43, MYO 44, KAN 45, NAD 46, TUB 47, BLK 48, KRN 49, TUK 50, MEM 51, SNB 52 |

KAN's 45 and 46 are its two extra lines; KYM's nine extra lines are 45–53 of the reversal set and the reply. No
reader was found for lines 15–17 and 22, for line 21 but as character 9's line 32, nor for line 43 of the other
characters. Live in test 88, memory read watches on KYM's lines 15–17 and 22 and TUB's lines 15–17, 22 and 43 saw
no read from the tutorial's first round to its match end. As a control, the same watches on KYM's lines 4 and 53
and TUB's lines 4 and 44 caught the preload (`FUN_00031a94`).

In a match the engine plays:

- lines 0–4, 8, 32 (a turn with no card), 35, 36, 38, 41 and 42, and the reply (`battle::reply_line`);
- the loser's line at every round's end (`battle::lost_line`): 18–20, or 12–14 when the match is lost; always 46 for
  KAB (KAN with model 29).

It does not play these yet:

- the winner's line (9–11, KAB's 45) and the reversal's lines;
- KAB's own start line, 45: the engine starts every round with line 8;
- lines 33, 34, 37, 39 and 40. They belong to a counter by side 0 or to a side 1 played by hand, and the engine has
  neither (`battle::counter_line`, `special_line`, `race_line`). In the game, side 0's lines 33, 39 and 40 played
  live in test 98 ([Specials](#specials)).

`kamimashita_engine --battle … --out DIR` renders slots 17/18, each card's slot, slot 9, each combo line (slot 8),
each special's lines in turn (the start line, the press scenes, then line 3, or line 4 after a missed press, cut
when a CPU answers with its special), and after a CPU's counter slot 30 and slot 33 or 34 ([engine.md](engine.md)).
`kamimashita_engine --battle … --window` plays the same scenes in a window and asks for side 0's choice on its
turn: ←/→ move the cursor over the hand, Z plays the cursor's card (○), X starts a combo with it (□) and C a special
(△). During side 0's press scenes and combo lines it takes the presses and button sequences from the keys (Z ○, X □,
C △, V ✕, A L, S R, A and S together L + R) and judges them by the rules above. The battle screen, side 0's hand and
its button prompts are drawn over the scenes ([battle-screen.md](battle-screen.md)); the hand's details are also
printed. A whole match was played this way in [testing.md](testing.md) test 40.

## Before the first round

The battle sequence builds its phases (`FUN_0004244c`). Its first phase picks what comes before the rounds
(`FUN_000457b4`); `FUN_00042390` keeps the first phase asked for (all read; test 87
saw a free battle from フリー対戦モード run its intro, `FUN_00042ce0`; test 88 saw the tutorial ask for phase 2,
then phase 1, with `FUN_00042390` keeping phase 2, and play its movie until START skipped it):

- A story or extra battle (setup chapter or extra number not −1) runs phase 2 (`FUN_00045b28`): it sets up both
  players and their hands, plays the battle's movie ([menus.md](menus.md#story-movies)), which START skips, and goes
  on to the rounds (phase 3, `FUN_00043398`). Its round's set-up goes from step 4 straight to step 0xC.
- A free battle (both −1) runs phase 1, the intro, below.

### The intro

A free battle's intro (`FUN_00042ce0`) plays three talk lines in slot 14, each once the one before has ended
(`FUN_00037eac` events 0–2):

1. Side 0's line 5: common scene 24, the one row with a scene for each side (CMN 117 on side 0, 118 on side 1).
2. Side 0's line 23–25 (common scene 0, CMN 100), picked with one random number (`FUN_0004bea0`), or 29–31
   (CMN 102) when side 0 is a CPU (`FUN_0004c030`).
3. Side 1's line 29–31 (CMN 102) for a CPU, or 26–28 (common scene 1, CMN 101) for a human (`FUN_0004bfd8`).

Step 5 starts line 5 (`FUN_00035940` plays slot 14), loads the next line into slot 14 and starts the stage's ambience on
stream 0 (category 29, 31 + stage; `FUN_00032be0`). The intro's end (step 0xB) fades stream 0 over 30 frames
(`FUN_00032e38`). The players and their hands are set up in step 4, just before line 5 (`FUN_00034b70` →
`FUN_0003c048`), and dealt again by round 1's set-up.

A free battle's round set-up then loads side 0's line 6 (event 3, step 5). It starts line 6, with the ambience again,
while it loads side 1's line 7 (event 4, step 6). It plays line 7 (step 7) and fades the ambience over 60 frames in step
9 (`FUN_00043398`). These lines' voices are system voices (KYM 3908–3910, TUB 3953–3955).

All of this is read from the code. The engine plays none of it, as it has no free battles. Three tests looked at parts
of it:

- **Test 78** drew the intro's scenes in a trial run of `--battle`. They look as read: both characters in CMN 117, then
  each speaker alone with a name card, 壹 吸血鬼 and 敵 猫.
- **Test 87** played a free battle in the test PPSSPP from フリー対戦モード (KYM against HTG in the classroom). `FUN_00032be0`
  ran from the intro and again from the round set-up with stage 1. The intro played voice entries 3910 (stream 2) and
  3917 (stream 3).
- **Test 88** logged the same match's slot plays, which fit the intro and the round set-up above. In the intro, slot 14
  played three times in state 0x14 (`FUN_00035940`), and the ambience started with the first (from `FUN_00042ce0`). In
  the round set-up, slot 14 played twice more and the ambience started again (from `FUN_00043398`). Then side 1's slot
  18 opened the round, as HTG attacked first. Breakpoints on `FUN_00037eac`, `FUN_00031a94` and `FUN_00042390` did not
  fire in this run, so the event numbers (0–4) are known from the code only.

**CMN 117's camera.** CMN 117 shows four stage pictures, then both characters from frame 60. Its preset is 79
([stage-format.md](stage-format.md#scene-presets-stage_stage_scenebin-44-bytes-each)). On 14 stages preset 79 sets a
camera of its own (read from the files). On CTY and HAV it keeps the camera, and no scene has set one yet. So the shot
has the camera that a match starts with: at (0, 0, 20), looking at the origin, with a field of view of 45°
(`FUN_0000bbd0`). It shows both characters' legs. *Checked in-game* (test 100, on CTY): the logged camera has these
values. With them the engine's picture differs from the game's by 3.6 levels of 255 from frame 60 on.

## The round

The battle object (`*(*(0x1764B8) + 4)`) runs a state machine in `FUN_00037390`, with the state at +8. It also
holds +0x38 the attacker's side and +0x3C the defender's. One turn, as traced in the tutorial:

| State | What happens |
|---|---|
| 0x14 | idle: the round's first turn starts from here (the first attacker's slot 17/18 plays), and state 0xF moves here once a round's winner is set (`FUN_00039b7c`); phase 4 (`FUN_00048550`) then hands over to [the round's end](#between-rounds) (read from the code, 2026-12-10) |
| 0, 1 | the attacker chooses (human: buttons; CPU: `FUN_000407b4`; read from the code) |
| 2 | `FUN_0003829c` plays the chosen card's slot (2–7) and sets the next state from the player's +0x30 (3, 4, 5) |
| 3 | the hand is refilled: the played card's slot gets a new card ([drawing](#drawing-and-the-cpus-choice)); slots 2–7 are preloaded again and slot 9 gets the defender's reply |
| 6 | waits for the card scene's end, then starts the reply (slot 9, `FUN_000367fc`). A reply follows only a card or a combo's last line whose push was 300 or more while the bar is not at an end (`FUN_0003a7e0`, `FUN_00038b1c`; tests 55, 66, 67). With no reply the state goes straight to 0xF. The attacker's gauge rises as state 6 or 0xF starts, 2 updates after the card's scene is finished (tests 57 and 99). This comes before the win check, so it also rises after a card that wins the round (`FUN_0003af30` runs before `FUN_0003b210`; read from the code) |
| 7 | the reply plays; then it is preloaded again, the sides swap (state 0xF) and the next turn starts at 0 |

**Rounds:** a battle is best of three rounds.

- At a round's end `FUN_0002f174` writes the winner to setup +0x128 + round × 4 (2 = not played) and adds 1 to the
  winner's rounds won (setup +0x134 + side × 4). `FUN_0002f0f4` clears both at the start of a battle. The battle's
  +0x2C counts the rounds (`FUN_000354d8`).
- The next round starts with the bar and both gauges at 0. Its set-up (`FUN_00043398` step 3 → `FUN_000350d8` →
  `FUN_0003c048`) copies both decks from the setup again, empties the hands, clears the last lines played (+0x324)
  and deals new hands, at random for both sides ([drawing](#drawing-and-the-cpus-choice)). Seen live in test 60:
  the set-up ran at round 2's start and both hands changed completely.
- The loser's line (slot 14, `FUN_00037eac` with 5) is 18 + random % 3 while the winner has fewer than 2 rounds
  (`FUN_0004c4dc`), and 12 + random % 3 at 2 (`FUN_0004c364`). KAN with model 29 (KAB) always says 46.
- After every round the game offers to save a replay ([Between rounds](#between-rounds)).

**Who attacks first** (`FUN_000353a4`): side 1, in every round of a story or other battle. Only a setup with both
the chapter and the other number at −1 (none in the tables) takes the first attacker from a choice on screen
(`FUN_000696fc`).

**The CPU's wait** (read from the code; seen live in test 96). At each turn's start (state 0, `FUN_00035b24` →
`FUN_0003c538`), a CPU's countdown (player +0x5B0) is set to 45, but only while player +0x5C4 is clear. The
countdown falls by 1 each update (`FUN_0003e1f8`), and the CPU's choice (`FUN_0003f0b8`) waits until it reaches 0.
+0x5C4 is cleared at the round's set-up (`FUN_0003c18c`) and when the other side starts a card (`FUN_0003c654`).
The CPU's interrupt decision sets it, 45 frames into that card (`FUN_0003e3a4`). So a CPU waits 45 updates before
its first choice of a round. After a card of the other side that ran 45 frames, +0x5C4 is set and the CPU does not
wait again. Live in rounds 2 and 3 of the tutorial, state 1 lasted 47 updates on the round's first turn (the
CPU's) and 3 updates on the CPU's later turns. The 47 fit the code if the countdown first goes down in state 0,
the update that sets it: 44 of its 45 steps then fall in state 1, and a choice without a wait takes 3 more, as
on the CPU's later turns. The countdown was not logged, so this split is not checked. The round's start line
played its frames 0–52, and TUB's first card started on the next update. The engine cuts the start line there
(`ROUND_START_CUT` in `main.rs`).

**When the next scene starts.** The battle waits until the scene is
[finished](scene-opcodes.md#how-scenes-run) (`FUN_000319e8` sets the slot's flag, +0xC), then takes a fixed number
of updates to start the next one. Meanwhile the old scene goes on: its frame counter runs to its `END` and stops there
(test 99, run f2), while its motions, camera and sprites keep moving (test 99, runs d1 and e1). The table counts from
the update the scene is finished to the next scene's frame 0. Tests 96–99 logged this on every update:

| Next scene | Updates | States |
|---|---|---|
| the same turn's next line | 3 | 4 (a combo's next line); 9 → 0xA (press 1); 0xA (the next press); 0xE → 0xA (the next press, after a race); 0xA → 0xC (a counter line); 0xA → 0xB (line 4) |
| the reply | 4 | 3 or 5 → 6 → 7 |
| the next turn's card or combo | 11 | 0xF → 0 → 1 → 2 → 3 or 4 |
| the next turn's card or combo, when its side has already chosen: side 1 after its own reply (3 of 3 times) | 8 | 0xF → 0 → 2 → 3 or 4 |
| side 0's special in its own turn, with △ sent as early as ○ was (3 of 3 times, run h1) | 9 | 0xF → 0 → 1 → 8 → 9 |
| a special decided before the turn: any CPU's, or side 0's after a race (seen twice, both after a race) | 6 | 0xF → 0 → 8 → 9 |
| the loser's line at a round's end (tests 96, 98 and 99) | 17 (5 times) or 18 (4 times) | 0xF → 0x14, then [phase 5](#between-rounds) |

The updates of the next turn's states, counted from the one the scene is finished on:

| Update | State |
|---|---|
| +2 | 6 (a reply follows) or 0xF |
| +3 | 0 |
| +4 | 1: side 0's hand opens |
| +7 | 2: the card is chosen |
| +10 | 3 (a card) or 4 (a combo) |
| +11 | the next scene's frame 0 |

- In those logs the logger sent ○ on the update state 0 starts, 1 update before the hand opens. A player who takes
  longer adds to the wait. From the choice (state 2) to frame 0 it is always 4 updates.
- A special starts 2 updates after state 8 (38 of 38 times). △ leads to state 8 in 4 updates (23 of 23 times), as □
  leads to state 2 (4 of 4 times). With △ sent on the update state 0 starts, frame 0 came 6 updates after state 0
  (3 of 3 times, run h1).
- A special decided before the turn skips state 1, for either side: state 8 comes 1 update after state 0, and frame 0
  2 updates later (12 of 12 times in tests 97–99). 2 of the 12 came after a race. The other 10 cut a card or line 4,
  so frame 0 came 4 updates after state 0xF, with no scene finished before it. A CPU's special always starts this way
  outside the tutorial (read from the code). In the tutorial TUB's special went through state 1 (test 98).
- The scenes of the cards are loaded ahead, but the loser's line is loaded only after the round. Test 99's run i2 logged
  the table of scenes (32 entries of 0x54 bytes from +0x108 of the object at 0x1771F8) through two round ends. Counted
  from the update the last scene is finished, the line was asked for on update 5 in one and on 6 in the other. In both
  it was loaded 10 updates later and started 2 updates after that, so on 17 and on 18.

  There is a likely reason for the difference of 1 update, but it is not proven (read from the code, test 101). The game
  looks for a winner only on every second update. `FUN_00048550`, the play phase ([Between rounds](#between-rounds)),
  sets its step to 5 on one update. On the next it looks for a winner (`FUN_00035afc`), and with none it starts the same
  phase again. A winner set between two tests is thus seen 1 update later. Three round ends could be checked, as the
  start of their round is in the same log. Two of them fit. The third, of a round 4,304 updates long, is 1 update off.
  One update that the logger missed would explain that, but none was found missing while a scene played or in the short
  states ([open-checks.md](open-checks.md#battle-rules)).
- State 1 is skipped when the side has already chosen. State 0 (`FUN_00035b24`) looks at the choice (+0x30). For a card,
  a combo or a cut-in (1–3) it goes straight to state 2, and for a special (4, or 5 after a counter's race) straight to
  state 8 (`FUN_00035c94`, read from the code). There are two ways to choose a card early:
  - *After a reply.* When a card or a combo gets a reply, states 3 to 5 call `FUN_0003c850`. It changes the replier's
    mode from 4, defending, to 2, choosing a card. A CPU whose countdown is over then picks its next card while its
    reply plays. That is why side 1 skips state 1 after its own reply.
  - *The player's early press.* Side 0's hand is open while side 1's card plays. ○ then picks side 0's next card at
    once, and ✕ makes side 0's next turn a turn with no card ([Scene slots](#scene-slots)).

  Live in test 101: all 11 turns with such a choice went from state 0 to state 2 after 1 update, and to state 3 after 3
  more. The 9 turns without one went through state 1, which took 3 updates.
- These waits come only after a scene that is finished. An interrupt, or a press decided by a key, ends the scene
  early, and the next one follows without them ([Interrupts](#drawing-and-the-cpus-choice), [Specials](#specials)).
- A race starts (state 0xD) 2 updates after the counter line is finished (7 of 7 times, tests 97 and 98). The line for
  its outcome starts 1 update after state 0xE, which ends the race (5 of 5 times, tests 97 and 98).

What changes on the screen during the wait (test 99, runs c1, d1, e1 and g2; every change of scene that was looked at
agrees):

| Update | What changes |
|---|---|
| +2 | the attacker's gauge takes the card's gain; a combo that is over [starts to leave](battle-screen.md#other-widgets-read) |
| +3 | the subtitle goes, when a new turn follows |
| 4 before frame 0 | side 0's chosen card starts its decide (anim 2) |
| 1 before frame 0 | the next card's type icon, 属性 and 相性 start, and the same side's old icon goes; a combo's count shows; a special's cost leaves the gauge; the subtitle goes, when the same turn's next line or a reply follows (7 of 7 changes) |

Before a CPU's cut-in card the battle screen is already hidden, so nothing of the card shows early (run b2). Side 0's
own icon and 属性 row can play on into side 1's next scene
([battle-screen.md](battle-screen.md#hand-cards-id13711)).

The engine waits the same number of updates and changes the same things (`battle::gap`, `battle::SETTLE`, `TURN`,
`HAND`, `CHOICE`, `SPECIAL`, `hud::lead_in`), in `--battle … --out` and in the window. It uses 17 before the loser's
line. In the window the player's own time comes on top: a card's line starts 4 frames after the choice, a special's 2.
The window was checked against `--out` with a test build that ran the window's code on a fixed clock. None of the first
6,000 updates differed in five matches (`0:0` seeds 4, 24 and 59, `3:3` seed 4, `2:0` seed 11; 2026-12-21). The
comparison covers the scene's state (frame, camera, motions) and the battle screen's sprites, not the pixels. The same
sounds start on the same update or 1 later in the window; the BGM's start was not compared.

A rendered match (`--battle 0:0 --seed 4`) has 12 lines that also stand in run f2's log. 10 of them finish on the same
update as in the game. KYM's line 55 and TUB's line 55 finish 1 update later in the game. Their voices end just before
an update, and the game notices the end only 1 update later ([scene-opcodes.md](scene-opcodes.md#how-scenes-run)).

States 8–0xB run a special (slots 23–30 and 10; seen in the whole-battle trace), 0xC–0xE a counter: 0xC as it
lands, 0xD the race (set by `FUN_00036064`), 0xE its result (test 65). 0x10–0x13 are the tutorial's lesson steps.

**Gauge:** each card adds its power (+0x16) × the type factor, as in [the rules](#the-rules).

### Between rounds

The battle sequence (`FUN_0004244c`) runs phases: 0 set-up (`FUN_00045114`), 1 intro (`FUN_00042ce0`), 2 movie
(`FUN_00045b28`), 3 round set-up (`FUN_00043398`), 4 play (`FUN_00048550`), 5 round end (`FUN_00044614`), 6 match
end (`FUN_000413ac`) and 7 the result pages (`FUN_000461b0`). Phase 3's step 0xF clears the replay record
([Replays](#replays)), starts the battle BGM (category 9, by the opponent's character) with a 30-frame fade out of
stream 0 (fade in 0), and goes to phase 4.

Phase 5, after every round (read from the code, 2026-12-10; its states through the jump table at 0x150A88; the timer
counts down once per update):

| State | What happens |
|---|---|
| 0 | network sync (only a network battle waits) |
| 1 | slot 14 is loaded with event 5, the loser's line (18–20, 12–14 or 46, [The round](#the-round)), or event 7 after the reversal |
| 2 | once loaded the line plays, stream 0 fades out over 30 frames (also recorded for the replay) and the timer is set to 90 |
| 3 | at timer 40 the battle screen hides (`FUN_000698c0`) and the round card shows (`FUN_0006a094`: the round, the winner, whether the winner is a CPU), both on the line's frame 49. It waits for the line's end and timer 0; after the reversal the card shows again with another 90 |
| 4 | the replay offer: a yes/no dialog with group 0 text 0xAD リプレイを保存しますか？ (はい text 0xC, いいえ 0xD). Skipped in the tutorial (setup +0x28 set and chapter 0) and when nothing was recorded |
| 5, 6 | はい saves the replay (save kind 1, 0xA29C bytes; `FUN_00005250`, `FUN_000018f8`) and waits for the save |
| 7 | whether the match is decided (`FUN_0002f1f0`); states 8–0xA and 0xC are a network battle's |
| 0xB | stream 0 fades over 30 frames, the round card hides (`FUN_0006a0b0`), the round count goes up (`FUN_000354d8`), then phase 3 (the next round) or phase 6 |

The offer comes after every round, the last one too, and no setting turns it off.

Live, every update logged. The numbers are each run's own update count. Both rounds ended with the replay offer:

| What happens | Test 98, run A | Test 99, run c1 |
|---|---|---|
| the winning card's scene is finished | 2037 | 1127 |
| the scene is empty for one update: the stage's clear colour under the battle screen | 2053 | 1144 |
| the loser's line (CMN 143), frame 0 | 2054 (KYM's) | 1145 (TUB's) |
| the round card replaces the battle screen, on the line's frame 49 | 2103 | 1194 |
| the timer reaches 0 and the offer comes | 2143 | not noted |
| the round count goes up and the scene is empty again (state 0xB) | 2210 | 1300 |
| the next round's title starts | 2212 | 1302 |
| the next start line, frame 0 | 2273 | 1363 |

Test 96 also saw the match's last loser's line (KYM's, CMN 105). The card's three texts are in
[battle-screen.md](battle-screen.md#other-widgets-read). The clear colour around the next title is there too.

Without the offer (nothing recorded, or the tutorial), the clear colour follows 91 updates after the line's frame 0:
49 of them with the battle screen, 42 with the card. This is read from the code only: every capture has the offer.

**In the engine**, `--battle … --out` and the window play the round's end:

- The loser's line starts 17 updates after the last scene is finished. The BGM fades out over 30 updates from the
  line's frame 0, and starts again on the next start line's frame 3.
- The round card replaces the battle screen on the line's frame 49. The line's scene goes on until update 91, then the
  next round starts.
- The line's number is drawn from a copy of the battle's random state, so it does not change a seeded match's
  choices.

The engine has no replays, so it makes no replay offer. It also has no reversal, and it does not draw the one update of
clear colour before the loser's line. After a loser's line longer than 91 updates, the engine ends the round 2 updates
after the line is finished; by the code the game waits about 4 updates more
([open-checks.md](open-checks.md#battle-rules)).

### After a match

Phase 6 (read from the code, 2026-12-10; its states are the vtable at 0x192100 from entry 7):

1. Slot 14 is loaded with event 6, the winner's line (lines 9–11).
2. It plays, with BGM category 7 for a win by the player and 8 for a loss (`FUN_00032b80`), and the timer is set to
   90. The tutorial shows its lesson 9 (states 2 and 3).
3. State 4 waits for the line's end and the timer.
4. State 5 hides the battle screen, stops the replay record and fades out over 0.2 s.
5. State 6 plays the after-movie (`FUN_00041e80`, states 7–9, see [menus.md](menus.md#story-movies)), then state 10 (a
   chapter's end movie) or 0xE.
6. State 0xE adds up the save's battle statistics (`FUN_000c50bc`), works out the rank (`FUN_0002f3f8`) and goes to
   phase 7, the result pages ([menus.md](menus.md#after-a-story-battle)).

The engine plays the last round's loser's line and round card, then the match-end BGM (entries 0x1A and 0x1B). The
window then writes the result and the rounds won over the last scene, with the battle screen hidden, and waits for Z
(port-only). A lost match's 敗北 shows as 敗, as the game's font has no 北 (looked up in the font). Since test 102 the
result pages follow after a story battle ([menus.md](menus.md#after-a-story-battle)). The engine does not play the
winner's line yet.

### After a match: the result numbers

What the result pages show (read from the code, 2026-12-10):

- **思考時間 (thinking time):** battle +0x80[attacker] counts the updates in state 1, the choice (`FUN_00035c94`;
  +0x78 counts those in state 0). At each round's end `FUN_0002f1b8` adds both sides' counts into setup +0x16C and
  +0x174. The page shows setup +0x174 of the player's side ÷ 30 as seconds, at most 5999 (`FUN_000463d4` gathers
  the page's numbers, `FUN_000a2f7c` shows them). The rank's time points use the same +0x174.
- **The award lines:** at each round's end `FUN_0002f24c` ORs that round's bits into setup +0x184 of the round's
  winner. Bit n shows group 1 (ID14266) text 270 + n:

| Bit | Text | When |
|---|---|---|
| 0 | 割り込みに成功！ | the side played a cut-in that round (battle +0x88, set in `FUN_0003829c`) |
| 1 | じゃんけんに勝利！ | the side won the free battle's janken for the first attack (battle +0x90, `FUN_000353a4`); never in story battles |
| 2 | 超必殺技で勝利！ | the round was won by a finished special (+0x4E0 = 8) |
| 3 | 超必殺技返しで勝利！ | won by a counter's race (+0x4E0 = 9) |
| 4 | 一発逆転で勝利！ | won by [the reversal](#specials) (+0x4E0 = 10) |
| 5 | パーフェクト勝利達成！ | +0x90 and +0x68 both set: the janken won and no type matchup lost (+0x68 is cleared in `FUN_0003a2bc` and `FUN_0003a7e0`) |
| 6–19 | 貮連撃 … 拾伍連撃 (276–289) | the round's longest combo, 2 to 15 lines (+0x98, the most of `FUN_0003d480`); the page shows only the longest |

- **The verdict** (`FUN_000a47f0`; anim, voice, tone): rank 2 0x43, 0x43, 0x26; rank 3 0x44, 0x42, 0x27; rank 4
  0x45, 0x41, 0x28; rank 5 0x46, 0x40, 0x2A; a loss 0x47, 0x44, 0x29. These animations are in ID14141 and draw
  the verdict stamps: 0x43 可 (red), 0x44 良 (orange), 0x45 優 (silver), 0x46 秀 (gold) and 0x47 不可 (blue) (drawn
  from the file, test 91). Of the page's fixed files, only ID14141 has animations past 0x42: it has 85, ID14137 has
  4 and ID14139 has 6 (drawn from the files, test 91). The 可 stamp seen on a rank 2 win (test 88) and the loss
  stamp seen in test 66 are these animations (test 91).
- **The doughnuts won** (`FUN_000a3320`, ID14139). Doughnuts are a reward. The player gives them to Shinobu in しのビューアー,
  the Shinobu viewer ([save-format.md](save-format.md#layout), [stage-format.md](stage-format.md#hav); live in test
  101). Anim 1 plays for a loss, and anims 2–5 play for ranks 2–5 (read from the code). Each animation draws a small
  "+0", "+2", "+3", "+5" or "+10". Over frames 0–75 it fades in and out and rises 27 pixels, from y 257 to y 230 in the
  file's own coordinates (drawn from the file, test 91). Ranks 2–5 add 2, 3, 5 and 10 to save +0x707C, up to 9999 (read
  from the code).
- **The doughnut count** on page 0xF, for example ×0000, is that save +0x707C (`FUN_000a4db4`). In test 88 it rose from
  ×0000 to ×0002 on a rank 2 win with the 可 stamp.

The engine works these numbers out since test 102 (`engine/src/result.rs`, unit test `ranks`). Of the award bits it can
set only bit 2 and bits 6–19, because its side 0 cannot do the things behind bits 0, 1 and 3–5. It counts the thinking
time from the hand's opening to the choice, at most 150 updates a turn. It keeps the doughnuts and the ranks in memory
only (`menu::Progress`), because it has no saves.

### Replays

The event recorder (`*(0x1771F8)`, 0xB524 bytes, `FUN_00055538`) holds the replay (read from the code, 2026-12-10). Its
block at +0x127C, 0xA29C bytes, is what a replay save holds. `FUN_000051d8` checks a save's size by its kind: 0x7084
bytes for kind 0, the game save; 0xA29C for kind 1, the replay; and 0x890 for kind 2
([the files](save-format.md#files)). The block holds:

- a header: setup words 0–6, 12 and 7–10 (`FUN_00056280` → `FUN_0005bdf0`, which clears the block first);
- up to 100 scene plays of 0x58 bytes (`FUN_00055d8c`; count at +0x2294);
- up to 0x400 events of 0x20 bytes from +0x2298 (`FUN_0005bf34`; count at +0xA298): kind 1 a BGM start (sub 9 the
  battle BGM in phase 3, sub 10 a special's BGM in `FUN_0003cdc0`), kind 2 a BGM fade (0, 30) in phase 5, kind 0
  the mash count of a special press every third mash (`FUN_000561e0`). Recording runs while +0xB518 is set
  (`FUN_00056344`).

The record restarts at every round's start, so a saved replay holds the round just played. The replay theater
(SEQ_THEATER_REPLAY, the player `FUN_0005ac30` "Cscene_replay_player") loads a saved block back (`FUN_0005b794`) and
plays its events (`FUN_0005b15c`, `FUN_0005b378`, `FUN_0005b3d8`). The engine has no replays.

## Checked

Tutorial, live (PPSSPP, 2026-12-03, `battle_trace.py --press circle`, about 6 minutes):

- **Decks:** the hands dealt were KYM [0, 96, 17] and TUB [0, 416, 4], the first three rows of the deck tables
  (ID14293 column 0 and ID14309 column 0). TUB's hand then followed the table's order: 416, 4, 6, 8, 10, 5.
- **Slots:** the preloads at the start were the system lines in the table above. Every turn played the
  attacker's hand slot; slot 9 with the defender's reply (KYM line 53, TUB line 44) followed only the pushes of
  300 or more (test 55).
- **The tutorial's lesson 3** repeated 12 times with the gauges set back to 500 / 132. It wants the player to win
  a type matchup, and pressing ○ only played KYM's type-0 card against TUB's type 2. The other cards in KYM's
  tutorial hand can't beat type 2 either.
- **Gauge:** all 8 gains in the tutorial (36, 96, 110, 108 for TUB; 104, 156, 130, 104 for KYM) equal power ×
  the type factor.

A whole battle (PPSSPP, 2026-12-03): the tutorial match with its tutorial flag cleared in RAM, the human side
played by `battle_trace.py --auto --no-tutorial`. Battle +0x28 (`FUN_00039b7c` counts the turns of side +0x34, here
side 0) reached 14 and TUB won:

- **Bar:** all 20 normal exchanges moved the bar exactly as the formula predicts (for example TUB's first card:
  230 × 120 % × 1.2 = −331, then KYM's card 7: 170 × 100 % × 1.2 = +204).
- **Specials:** KYM's (the autoplay pressed ○ every 1.5 s) missed press 1 and did not move the bar. TUB's landed
  press 1, which pushed the bar from −858 to −999 (667, stopped at −999), then missed press 2. The second run
  (`--draws`) went the same way: −818 to −999, and KYM's gauge rose from 150 to 275 (+125).

A timed press, live (PPSSPP, 2026-12-03, the same match; a breakpoint on `FUN_00030efc` read the press's frame
counter and sent ○ at chosen frames):

- KYM's press 1 (○, frame 240, width 8): ○ sent at t = 236 registered about two frames later and landed (+0x5C = 1).
  The bar moved from −657 to +10 (667) and TUB's gauge from 846 to 971 (+125).
- Press 2 (○, frame 124): ○ sent at t = 104, 20 frames early, missed (+0x5C = 2), and the special ended.
- **The end:** TUB's next normal card took the bar to −1000. +0x4DC became 1 (side 1 won) and slot 14 played
  TUB's line 18.

Draws, live (PPSSPP, 2026-12-03, the same match again with `battle_trace.py --auto --no-tutorial --draws`):

- All 14 of KYM's refills (random draw) gave exactly the positions the engine's random draw computes from the
  logged random state and undealt list.
- TUB (in-order draw) played 0, 416, 4, 6, 8, 10, 5, 3, 7, 8, 9, 10, 11, 12: its deck table in order.

The save's decks, live (PPSSPP, 2026-12-03, a save with only the tutorial played): all 33 decks (11 characters ×
3) in RAM equal the new-game decks computed from the table at 0x150B80, and every current deck number is 0.

Counters and races, live (PPSSPP, 2026-12-05, test 65): the tutorial match with setup +0x28 and both players' +0x34
cleared; at KYM's choices both gauges were set to 1000 and both +0x28 cleared, then △:

- Each time (4 specials over two runs) TUB's counter press landed on KYM's press 1. The states went 9 (start line),
  0xA (press 1), 0xC (counter), 0xD (race), 0xE (result). Both gauges were 0 from 0xD; the attacker's +0x28 was set
  as its special started, the defender's as its counter landed.
- The prompts: KYM's rows were 12 × □, 12 × △ and 12 × ○; TUB's 12 × △ with two □, 12 × ○ with two ✕, and 12 × ✕
  with two ○. The same game start gave the same rows in a second run.
- KYM pressing each prompt won 12–1 and 12–0 (KYM's widget +0xAC = 1, TUB's 2). Each counted as press 1 landing:
  the bar moved +667 and TUB's gauge +125.
- KYM pressing nothing lost 0–1, after the race's time ran out. TUB's special started at once with its gauge at 0;
  its presses took the bar from 34 to −633 and stopped at −999, KYM's gauge rising 125 each, and KYM attacked next.
- The hidden emulator ran below full speed (a bar move of 30 frames took about 1.2 s), so the race's frames were not
  measured here: the time-out came 12.4 s into the race, the start about 9 s after the counter. Test 69 counted
  them on the race widget's own clock (see [Specials](#specials)).

A combo, live (PPSSPP, 2026-12-03, the same match; during TUB's turn cards 96, 97 and 98 were written into KYM's
RAM deck at positions 1, 28 and 29, card 96 into every hand slot and the gauge set to 600; then □, and each
sequence button as it was shown):

- □ started the combo: choice 2, next line 97, +0x434 = 1. The sequences were ✕□ and △✕ (2 buttons each, class 0).
- The bar went −970 → −706 → −486 → −334: 220 × 1.2, 220 × 1.0 and 190 × 0.8 against TUB's last line (type 1).
  Rule 3 did not fire. Both percent columns are 100 here, as in every line file (see [Line
  fields](#line-fields-used-in-battle)).
- KYM's gauge went 600 → 500 → 400 (−100 per landed sequence, nothing gained). TUB's stayed at 1000.
- Line 98 found no next line, so no sequence followed. The hand slot refilled when the combo ended.

Rounds, live (PPSSPP, 2026-12-03, the same match; round 1 forced to KYM with the bar set to +990 before KYM's card,
round 2 forced to TUB with −990 before TUB's card):

- After round 1: setup +0x128 = [0, 2, 2], +0x134 / +0x138 = 1 / 0. The result screen showed 壹試合目 (01) 勝利.
- After round 2: [0, 1, 2], 1 / 1. Battle +0x2C went 0 → 1 → 2.
- Each new round started with the bar and both gauges at 0, and TUB attacking.
- TUB's first card of round 3 pushed −302 and gave 108 gauge, not deck card 0's −331 and 132: a random new hand
  (test 60), not a deck that carried over.
- Round 3 was not played to its end here; test 66 played a whole match (below).

Bonus rules, live (PPSSPP, 2026-12-05, test 63): the tutorial match with setup +0x28 and both players' +0x34
cleared in RAM, KYM playing ○. KYM's whole deck was rewritten in three phases:

- Card 107 (line 161, rule 4, condition 12): the pushes were 220, cut, 264, 252, 303, 544 and 544, and the gains
  130, 156, 149, 179 and 321. Each is the base × 1.2 per earlier play that ran to its end (truncated each step) ×
  the type factor; the cut play did not count.
- Card 12 (line 66, rule 16, condition 14): TUB's gauge went 978 → 1000 on KYM's sixth play, the fifth that counted
  (the third was cut).
- Card 96 (line 150, rule 3, column 2) after TUB's card 250, which KYM's table lists there under TUB's code 6: the
  push took the bar from −302 to 1000 (×10). The history count was back to 0 at round 2's start.

A first run cleared only setup +0x28, after the players were made: +0x34 stayed 1, no play counted as run to its
end, and the rule 4 and 16 lines played at their base values.

A whole match, live (PPSSPP, 2026-12-05, test 66; decks rewritten per round): TUB won round 1, KYM round 2 and
TUB round 3 (line 413 pushed the bar from 204 to −1000, which only rule 10's 4000 explains). Setup +0x128 became
[1, 0, 1], the rounds won 1 / 2, battle +0x2C 3, +0x4DC 1 and +0x4E0 7, and the battle went to state 0x14 (idle,
while phases 5 and 6 run: [Between rounds](#between-rounds)). The result screen then showed
結果發表, the loss stamp (recorded as 否 in test 66; drawn from the file in test 91, it is ID14141 anim 0x47, 不可), 思考時間 0:19,
割り込みに成功！, the battle's name and a doughnut count ×0000.

The engine's rules (`engine/src/battle.rs`) replay these 20 cards to the same bar and gauges in a unit test.
`kamimashita_engine --battle 0:0` deals the tutorial's decks and gives the traced hands and gauge gains.

## Not yet known

- What lines 15–17 and 22 of every character, and line 43 of all but KYM, were made for. No path in the code plays them,
  in a match or outside one: the theater's line picker leaves system lines out (read from the code, test 101). So they
  look like leftovers. A match's load does read their lip-sync entry (+0x70), as it does for every system line
  (`FUN_00061c24`). Test 88 watched KYM's and TUB's copies during a whole match and saw no read. Their scenes and texts
  suggest what they were for (inferred):
  - 15–17 are near copies of lines 9–11, which the match's winner says. They have the same voice, lip sync and scene,
    but another type for all but KAN. So they were probably for the winner of a round that is not the last.
  - 22 is probably an earlier version of side 1's round start (CMN 107 and 108).
  - 43 is probably each character's win by the reversal (CMN 136), a win that only KYM's battle uses. Of these lines,
    only TUB's has a voice (3749).
- Why the loser's line comes 1 update later in some rounds. A likely reason is read from the code but not proven
  ([above](#the-round)).
