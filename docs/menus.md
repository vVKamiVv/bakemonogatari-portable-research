# Menus

How the game moves between its screens and draws its menus. Found from the EBOOT (module addresses, base 0x08804000
at run time) in the decompiled code; marks as in [battle-screen.md](battle-screen.md): **checked** = compared with the
running game or a capture of it, **read** = read in the code only.

## Sequences

The game is a chain of sequences: one runs at a time. The sequence manager (`FUN_000118c0`, "CSEQ_Manager") holds
the current one; `FUN_00011a4c(manager, n, a, b)` asks for sequence n next (26 = none), and the manager builds it
from the factory table at 0x17537C (read). Each sequence names itself (the strings are in the EBOOT):

| n | Sequence | Constructor |
|---|---|---|
| 0 | SEQ BOOT | `FUN_00012f70` |
| 1 | CSEQUENCE AUTO SAVE | `FUN_00012478` |
| 2 | SEQ LOGO | `FUN_0001539c` |
| 3 | SEQ TITLE | `FUN_0001ebec` |
| 4 | SEQ MODE (the main menu) | `FUN_00015778` |
| 5 | SEQ BATTLE | `FUN_0001280c` |
| 6 | SEQ Chara Select | `FUN_00013438` |
| 7 | not yet known (no name string) | `FUN_00013d30` |
| 8 | SEQ Edit Chara Select | `FUN_00014908` |
| 9 | SEQ Word Edit | `FUN_00020440` |
| 10 | SEQ NET LOBBY | `FUN_00015da0` |
| 11 | SEQ SINGLE STORY | `FUN_00018a64` |
| 12 | SEQ STORY | `FUN_00018924` |
| 13 | SEQ EXTRA | `FUN_00018060` |
| 14 | SEQ THEATER REPLAY | `FUN_0001d6ec` |
| 15 | SEQ THEATER CREATE | `FUN_00019db4` |
| 16 | SEQ LIBRARY DIAGRAM | `FUN_00014ff8` |
| 17 | SEQ GALLERY MOVIE | `FUN_00014eb8` |
| 18, 19 | SEQ PLAY RECORD (two) | `FUN_00017434`, `FUN_00017774` |
| 20 | SEQ CUSTOM SOUND TRACK | `FUN_0001454c` |
| 21 | SEQ NEXT BATTLE | `FUN_00017040` |
| 22 | SEQ STORY EDIT DECK | `FUN_00019800` |
| 23 | SEQ SHINO VIEWER | `FUN_00017ab4` |
| 24 | SEQ FIRST TUTORIAL | `FUN_00014c68` |

The game's frame rate is a float at `DAT_001682f0` + 4, set to 30.0 (`FUN_00002f1c`). Times in seconds are multiplied by
it (`FUN_00005aec`; read). This matches the 30 scene frames a second seen live ([scene-opcodes.md](scene-opcodes.md)).

**The title left alone.** After about 60 s without a choice, the title goes to sequence 2, the logo (`FUN_0001ebec`,
`FUN_0001f928`, `FUN_0001f6ec`, `FUN_0001f778`; read from the code, 2026-12-10):

- The title's constructor sets a counter to the frame rate × 60 = 1,800. State 6, the title page waiting for a choice,
  takes one from it each update. Input does not reset it. So it fires on the 1,802nd update in state 6, about 60 s after
  the title page appears.
- State 12 waits until `FUN_0009566c`, called on the dialog manager, returns 0, as it does when no dialog is open. Then
  it calls the title page's vt+0x54, the method at +0x54 of the page's vtable. This is a page's general "leave" call.
  Here it only sets the page's +0x84 to 1, closed (0xA7720).
- State 13 fades to white over 0.2 s, closes the page and asks for sequence 2.

Test 93 saw this live, one capture per update. The count fell by 30 a second, from 1,710 to 1,320, while START and six ↓
presses were made, so input does not reset it. At 0 the title spent 6 updates in state 12, faded to white over 6
updates, and switched to the logo on the next update. The logo ran about 12.9 s ([below](#the-logo-page-0)). Then the
title loaded (about 1.5 s) and faded in from white over its movie. The movie ran 91.25 s, and the page showed when it
ended.

はじめから asks for sequence 24; つづきから loads the save first and then asks for sequence 24 too (`FUN_0001f928`,
`FUN_0001fa88`). Sequence 24's constructor (`FUN_00014c68`) goes straight on to sequence 4 when
the word at `DAT_00176320` + 8, the tutorial-done flag, is set (read). Sequence 24 has no scene or dialog of its own:
it goes straight to the tutorial battle, and after it page 24's result (read). The main menu maps its items to
sequences through the table at 0x175880 (`FUN_000159d0`; read); its cancel goes back to the title (3). The map is in
[the main menu's items](#the-main-menus-items). Sequence 17 (SEQ GALLERY MOVIE) does nothing but go back to the main
menu on ✕ (`FUN_00014f68`); the demo scenes are viewed inside the main menu page instead (read from the code,
2026-12-10).

The main menu (SEQ MODE) and the story list (sequence 11) fade to black over 0.2 s (6 updates) when they close and
fade in from black when they open. SEQ MODE fades in with `FUN_00015b64` and out with `FUN_000159d0`; sequence 11
fades in with `FUN_00018d6c` and out with `FUN_00018fa4` (read). The title's fades are white. Test 93 captured each
move between the menus in the test PPSSPP: a pausing breakpoint on the sequence manager's per-update call
(`FUN_000119a4`) stopped the game once per update, and both VRAM buffers were saved at each stop. Each step's
length, in updates, is in parentheses:

| Move | What showed |
|---|---|
| The title's つづきから → the main menu | the PSP system's Load dialog over the dimmed title; the title fading to white (6); sequence 24 for one update; black (about 34); a fade in from black (6) |
| The main menu's quit (はい) → the title | the items' leaving animation (8); a fade to black (6); black (about 17); white, then a fade in from white (6) over the title's movie |
| The main menu's ストーリーモード → the story list | the column's chosen animation (about 10); a fade to black (6); black (about 23); a fade in from black (6); the list's intro (about 30) |
| The story list's ✕ → the main menu | the list's leaving animation; a fade to black (6); black (about 35); a fade in from black (6); the main menu's intro |

The black holds (about 17–35 updates) are loading time, so they have no fixed length. Each lasts until the next sequence
starts its fade in, and the sequence waits for its page to load first:

- SEQ MODE (`FUN_00015b64`) starts the fade in (`FUN_0009724c(0.2, 1)`) only once the menu manager's vt+0x54 returns
  non-zero. Sequence 11 waits on the same call in its state 1 (`FUN_00018c64`), before its state 2 (`FUN_00018d6c`)
  fades in (read from the code).
- That call (0x94878) says whether the page has loaded. The menu manager keeps the page in a slot. The slot goes to
  state 1 when the load starts, and to state 2 when the page's vt+0x1C reports the end (`FUN_00097ae0`; read from the
  code, test 101).
- The main menu (`FUN_0009c210`) waits for its four file pairs, the wallpaper and its texts. The story list
  (`FUN_000a67c0`) waits for four file pairs and six texts.

The engine has no such hold: it shows 2 black frames, and the next screen starts to fade in (`App::faded` and `Fade` in
`engine/src/main.rs`).

## The menu manager and its pages

The menu manager ("menu_manager", `FUN_00094bb8`, `DAT_00179340`, vtable 0x194F38) opens numbered pages
(`FUN_00094d30` → `FUN_00097c50`, a switch from page number to constructor). A page derives from `FUN_00093d30`
(vtable at +0x7C). Each page's code names its sprite files by ID, as immediates (read; found by scanning the code
for `addiu` / `ori` from `$zero` with an immediate in the menu files' range, ID14019–14204):

| Page | Constructor | Files (`.ama`; each `.amt` is the next ID) |
|---|---|---|
| 1, the title | `FUN_000a720c` | ID14157 |
| 2, the main menu | `FUN_00098fd8` | ID14197, 14199, 14201, 14203 (loaded by `FUN_0009922c`) |
| 13, the story list | `FUN_000a5af8` | ID14147, 14149, 14151, 14145 (loaded by `FUN_000a5c5c`) |
| 22, the dialog box | `FUN_0008b31c` (base `FUN_0008a534`) | ID14057 (`FUN_0008a2ec`, held by `DAT_001788a0`) |

The page switch has 25 pages, 0 to 0x18 (it refuses 0x19 and up; read from the code, 2026-12-10). The sequences
open them through the menu manager's vt+0x24, and the dialog manager opens pages 22 and 24 (read):

| Page | Constructor | Opened by | Files found in its code |
|---|---|---|---|
| 0, the logo | `FUN_00092350` | sequence 2 | ID14125 |
| 3 | `FUN_00090348` | sequence 8 (カスタマイズ) | not yet known |
| 4 | `FUN_0007b04c` | sequence 6 (character select) | ID14061–14067 |
| 5 | `FUN_0007ed00` | sequence 7 | not yet known |
| 6, 9 | `FUN_0007f748`, `FUN_000bece0` | sequence 15 (妄想): 9 its menu, 6 its character select (live, test 101) | page 9: ID14021–14025, 14033 |
| 7 | `FUN_000a07cc` | sequence 10 (net lobby) | ID14127, 14129 |
| 8 | `FUN_000c181c` | sequence 14 (回想), sub-state 1 (0x1DA3C): its menu, 回想を見る, データ削除 and 動画ファイル変換 (live, test 101) | ID14027, 14029, 14031, 14033 |
| 0xA | `FUN_000bd610` | sequence 15, sub-state 4 (0x1B60C), once the characters and the place are chosen: the strip of 60 scene slots, 10 shown at a time (live, test 101) | ID14035, 14037 |
| 0xB | `FUN_000bfa60` | sequence 15, sub-state 4, together with page 0xA: the list of lines, BGM or the custom soundtrack for a scene slot | ID14153, 14155 |
| 0xC | `FUN_000a8570` | sequence 9 (the deck editor) | ID14153, 14155 |
| 0xE | `FUN_00090da4` | sequence 13 (エクストラ) | ID14085–14091 |
| 0xF, 0x10, 0x12 | see [After a story battle](#after-a-story-battle) | the battle's end | |
| 0x11 | `FUN_00084824` | sequence 20 (custom soundtrack) | not yet known |
| 0x13, 0x14 | `FUN_000b4e28`, `FUN_000b6af0` | sequences 18, 19 (プレイレコード) | page 0x13: ID14133, 14135 |
| 0x15 | `FUN_000b926c` | sequence 16 (相関図) | ID14115–14123 |

The files are the `addiu` / `ori` immediates in the code that follows each constructor, so a file in code shared between
pages may be listed under the wrong one (counted in the code). Earlier versions of this file put ID14087–14091 on page
3; they belong to page 0xE.

Page 0x17 (`FUN_000a25f8`) is not in the table. It darkens the screen to alpha 0xC0 and draws "PAUSE" over it, at x 240,
y 136 in size 16. No call that opens it was found in the code, so it is probably unused (test 101).

A page plays an animation of its files with `FUN_00093750(from, to, holder, anim, mode)` and steps them once an
update with `FUN_000934b0` (read):

| Mode | What the animation does |
|---|---|
| 1 | hidden |
| 2 | shown, held on frame `from`; with `from` −1, played from its start |
| 3 | frames `from` to `to`, looped |
| 4 | played once from `from` to `to` and held there; with −1, to the animation's end |

Mode 2 with `from` −1 on an animation already playing keeps it on the frame it is on. Mode 3 with −1 plays the
animation from frame 0, one frame an update, looping as its file says (`FUN_0002b568`). A sixth argument, when not
0, hides a mode 4 or 5 animation once it reaches `to` (`FUN_000934b0`); the 20-byte tables pass their fifth word
there (`FUN_00093958`), and that word is 0 in every such table (0x178934, 0x178970, 0x178BB4, 0x178C54, 0x178C90,
0x178ED4, 0x178FA4, 0x179008, 0x179F98); only some direct calls, such as character select's, pass 1 (read from the
code, 2026-12-10). A page's state waits until
all its played-once animations are done (`FUN_00093a8c`). One played to its end is done once past its length, the
root segment's longest non-looping sub-track (`FUN_00093b08`): the title's flash (12 frames) shows t = 1 to 12
(read). `FUN_0002b808` places an
animation at a point; `FUN_0002b88c` gives a node's position in another animation (both read).

**Input and steps.** The main menu (`FUN_00099598`) and the dialogs (`FUN_0008cff4`) step their animations and then
take input. The title (`FUN_000a74a4`) and the story list (`FUN_000a5ec8`) take input and then step. The story list's
leave table (`FUN_000a602c`) is started by the sequence after the page's update. In each case the table that a key
starts shows its first frame on the key's own update (read; it fits test 93).

**Texts.** The texts of the main menu, the story list, the dialogs and the button bar have no outline. Only
`FUN_000219bc` sets the outline's colour (text object +0x58), and none of its 12 callers belongs to these screens.
`FUN_0002dc70` skips the outline when that colour's alpha is 0 (read; test 93's captures show plain white text).

## The logo (page 0)

ID14125 holds six animations (read, 2026-12-20): 0 the white background, 1 the copyright notice, 2 BANDAI NAMCO Games,
3 BANPRESTO, 4 Dimps, 5 CRIWARE. The notice shows only at the game's first start (`DAT_001792E8`).

- Each logo fades in from white over 15 updates (0.5 s, `FUN_00092698`), stays 2 s (`FUN_00092ba0`) and fades out.
- The first two play navigator voices 0 and 1 once their count is under 30, and wait for the voice's end
  (`FUN_000927a0`, `FUN_000928b4`). The last two only count (`FUN_000929c8`, `FUN_00092a38`).
- START or ○ ends a fade in that is still running. At any other time it goes to the next logo at once; on the last
  logo it ends the 2 s wait (`FUN_00092e08`, `FUN_00092704`).
- Without voices the page takes 366 updates (by the code's counts). After it the title follows, with its movie.

The engine plays the page (`menu::Logo`, `LogoScreen` in `main.rs`) when its title is left alone; it does not show the
notice. With the voices its page took about 389 updates (13.0 s); the game's took about 12.9 s in test 93. The first
logo's fade in matches test 93's captures within 0.54 levels on every update. The other three logos and the presses
have not been compared with the game. Before the first logo the game showed 7 white frames and the engine shows 2;
the cause is not yet known.

## The title (page 1)

ID14157 holds five animations: 0 the white background, the logo and the copyright line; 1 "press START button"; 2
its flash; 3 the cursor bar; 4 the choices はじめから, つづきから and データインストール. The page (`FUN_000a720c`, vtable
0x1962A8; read) runs these states (+0x80, `FUN_000a7958`):

| State | Animations | Goes on |
|---|---|---|
| opening | 0 from its start; 1 frames 0–35 once (`FUN_000a76e8`) | when 1 is done |
| 0 | 1 frames 35–80, looped | START (`FUN_000a788c`): tone 7 |
| 1 | 1 hidden; 2 once to its end | when 2 is done |
| 2 | 2 hidden; 3 and 4 frames 0–15 once | when both are done |
| 3 | 3 frames 20–110 looped; 4 held on frame 110 + the cursor | ○ (`FUN_000a78dc`): tone 7 |
| 4 | 3 frames 200–210 once | the page closes |

In state 3, ↑ and ↓ move the cursor over the three choices and wrap (`FUN_000a77d8`, `FUN_000a7830`), with tone 0.
The cursor bar (anim 3) is drawn on node 7 + the cursor of anim 4 (`FUN_000a7b4c`). The cursor starts on つづきから
when a save is found (`FUN_000a7344`, +0x88; checked live, test 84). Tones are `FUN_00006c4c(DAT_00174fb8, 0, id)`:
bank 0, `es_s_sys`.
START is the button table's slot +0x1AC ([below](#the-main-menu-page-2)); on the title the ○ slot holds code 5 and
the ✕ slot is empty (read).

When the title has started, it also calls `FUN_0007a784(0, 0, 0)`, which plays `exrom.cpk` file 109, a movie,
and its sound, file 108 ([Story movies](#story-movies); read from the code and the archive's file pairs). The
call is in `FUN_0001ed94` (SEQ TITLE's state 0). The title's fades are white (fade colour 0, see
[the fade](#after-a-story-battle)); read from the code, 2026-12-10:

| State | Function | What it does |
|---|---|---|
| 0 | `FUN_0001ed94` | screen white at once, page 1 opened, the movie started |
| 1 | `FUN_0001ee24` | waits for the page and the movie to be ready |
| 2 | `FUN_0001ef48` | fades in from white over 0.2 s (6 updates) over the movie |
| 3 | `FUN_0001efb4` | the movie plays; at its end (`FUN_0007a984`) it stops, the page starts (vt+0x34) and state 6 follows; START goes to state 4 |
| 4 | `FUN_0001f084` | fades to white over 0.2 s with the movie still playing, then stops it |
| 5 | `FUN_0001f0fc` | once the movie has stopped, fades in from white over 0.2 s; then the page starts |
| 6 | `FUN_0001f928` | the title page's choices, and the 60 s idle count |

So START fades the movie out to white and the title page in from white; a movie that ends on its own cuts straight
to the page. Test 93 saw this live, one capture per update: the movie faded to white over 6 updates, the screen
showed 4 white frames, then the page faded in from white over 6.

The engine plays the movie before the title page, also when ✕ goes back from the main menu to the title. In the
engine the movie fades in from white over 6 updates as it starts, and Enter (START) does nothing until that fade is
over, as the game takes START only in state 3. Enter then fades the movie to white, holds the same 4 white frames and
brings the page in from white (`Fade` and `App::key` in `engine/src/main.rs`; [Story movies](#story-movies)). All 38
updates of this compared with test 93 fit the engine's same updates (test 99).

Left alone on the page, the engine's title fades to white and goes to [the logo](#the-logo-page-0) after 1,804 updates
without a choice: 1,802 for the count from 1,800 down to −1 (`FUN_0001f928`), and 2 until the page closes. This fits
test 93.

The title's voice is navigator voice 2, played when the page's opening is done (`FUN_000a7624`), by the navigator
the logo page picked ([Navigator voices](#navigator-voices)). The engine plays it too.

## The main menu (page 2)

The main menu sequence (4) opens page 2 (`FUN_00098fd8`, vtable 0x1952F8; read). It draws, in this order
(`FUN_0009c484`): ID14197 anim 0 (the blue background, frame 0); a wallpaper from the save (+0x11F0, files from
the table at 0x155E18; 12 = none); ID14201 anim 0 held on frame 0 (the header メインメニュー; its frames 1–7 are the
other screens' headers); ID14203 anim 0, the skyline, playing on its own; ID14199's animations; one description.

The skyline (ID14203 anim 0) starts on frame 0 each time the page loads (mode 3 with −1, `FUN_0009c210`; files loaded at
0x9922C; read). It is one 512 × 128 quad at (0, 124) on a 512 × 128 texture; its texture key's UV rect runs
linearly from u 1–512 on frame 0 to u 512–1024 on frame 2400, and the segment loops every 2401 frames (counted in
the file). So the picture moves left 511 texels in 2400 updates, 0.213 a frame or 6.4 pixels a second, and repeats
about every 80 s. The key's clamp word is 0, and the game's quad draw (`FUN_000f74a0`) clamps the texture only when
that word is not 0 (GE wrap 0x101), so the skyline's texture repeats (read from the code, 2026-12-10).

The wallpaper is save +0x11F0: 0–11 pick a file pair from the tables at 0x155E18 (`.ama`) and 0x155E48 (`.amt`), 12
is none, and a new game sets 12 (the save's defaults, `FUN_0002e944`). The `.ama` files are 0 ID14101, 1 ID14095,
2 ID14105, 3 ID14107, 4 ID14111, 5 ID14097, 6 ID14093, 7 ID14103, 8 and 9 ID14109, 10 ID14099, 11 ID14113; each
holds one still picture of two 128 × 256 quads. The page loads it with `FUN_0009b8c4` and plays its anim 0
(`FUN_0009b978`); it is drawn while +0x9C is 0 (read from the code, 2026-12-10). オプション's 壁紙 list changes it.

ID14199 holds 78 animations: 0 the item cursor bar, 1 the sub-item cursor bar, 2–9 the eight items (icon and
vertical label, right to left from x 390, 43 pixels apart), 10–16 the opened items' columns, 59–77 "new" marks.
The page sets them with 16-byte tables {anim, mode, from, to} (`FUN_0009fa94`; anims not in the table are
hidden):

| Table (rows) | Used for |
|---|---|
| 0x1544A0 (16) | the page's intro: anim 0, the items and their marks frames 0–11 once |
| 0x1545A0 (16) | choosing an item: anim 0 frames 20–80 looped, the items held on 20 |
| 0x1546A0 (16) | leaving the page: frames 110–119 once |
| 0x1547A0 (14) | opening シングルモード: anim 1 0–11, the item 215–218, the others 110–119, its column 10 (11 with エクストラ) 0–8 |
| 0x154880 (6) | choosing in シングルモード: anim 1 frames 20–110 looped, the column kept |
| 0x1549B0 (6) | a シングルモード sub-item chosen: 110–119 once |
| 0x1548E0 (13) | closing シングルモード: the item 225–235, the others 240–245, the column 210–220; the last 3 rows are "new" marks |

シアター, ライブラリー, プレイレコード and オプション have tables of the same kind (0x154A10 to 0x155110). While an
item is chosen it is held on frame 120 and the others on 20 (`FUN_0009b2cc`, `FUN_0009b4cc`); in a column, frame
120 + the sub-cursor. Anim 0 is drawn on the chosen item's root (`FUN_0009aa3c`), anim 1 on the column's node 53 +
the sub-cursor (`FUN_0009aae4`, table 0x179C68).

When a sub-item is chosen, the fade to black starts 12 updates later; on the story list it is 11. The page's closing
flag +0x90 is read one update later here (the getter at 0x996E8; test 93, 2 runs). The button bar opens when the page
starts, so it is not there during the fade in (`FUN_00096354`; test 93). The description is there from the fade in on,
and also while the page leaves (test 93). After the intro the game hides the item's description for 36 updates (test
93); the engine does not. The game shows a sub-item's description 6 updates after ○ (test 93), the engine 11.

A page's buttons are slots of its vtable, 8 bytes apart, through the button-to-slot table (read): +0x15C ↑, +0x164
→, +0x16C ↓, +0x174 ←, +0x17C △, +0x194 □, +0x19C L, +0x1A4 R, +0x1AC START, +0x1B4 ○, +0x1BC ✕. L is input code 14
and R 15 ([battle-flow.md](battle-flow.md#specials)).

Each update reads one pad sample (`FUN_000e7b78`, `FUN_000e7d20`, read). A press reaches the pages 2 updates after the
pad sample that holds it: `FUN_000c2ec4` queues the button for update + 2 via `FUN_000c3140` (read). Test 89 checked
this live on the main menu across 6 presses: ← appeared in the next update's pad sample (injected while paused at
`FUN_000e7d20`), and the move tone played 2 updates later. In one update, the main menu's handler (`FUN_00097800`)
runs two `if`/`else` chains: the first acts on at most one fresh press from `DAT_0023f09c`, and the second acts on
at most one arrow from `DAT_0023f0a4` (read). `DAT_0023f09c` holds the fresh
presses and `DAT_0023f0a4` the presses plus repeats: a held arrow repeats on frames 6, 9, 12… of the hold (checked
live, test 84); other buttons do not repeat, and a held button does nothing on the other frames (read). The menus run
at 30 Hz, one update every second vblank (read).

Input (`FUN_00097800`, events through `FUN_0009424c`): ← adds one to the cursor and → takes one, both wrapping (the
items run right to left). ○ opens シングルモード (sound 1), シアター, ライブラリー, プレイレコード or オプション, or
leaves for 通信対戦モード, カスタマイズ or しのビューアー (sound 4). In a column, ○ chooses (sound 4) and ✕ closes
it (sound 2). ✕ at the items (sound 2) asks タイトルに戻ります… (group 1 text 26, はい / いいえ), and はい goes back to
the title. Each move plays sound 0. The sounds are `es_s_sys`. The chosen item or sub-item gives a result id from the
table at 0x179990 (parent × 6 + cursor), and the sequence maps that id to a sequence through the table at 0x175880.

The description is one text of system text group 1 (ID14266: u32 count, then {u32 byte length, UTF-16LE}): for the
items 27, 29, 30, 31, 33, 35, 34, 36; for シングルモード's sub-items 37, 38 (39 with エクストラ). It is drawn at size 14
(`FUN_0009f474`) on ID14203's segment 1, at (240, 220). In a capture of the game (test 74) its rows are
left-aligned in a block centred on x 240, 21 pixels apart.

Also read but not in the engine: notices before input (`FUN_00096c84`) and the dialogs shown on the first visit to
シアター, ライブラリー and プレイレコード.

### The main menu's items

What each item and sub-item leads to, with its navigator voice id ([below](#navigator-voices)); result ids from
0x179990, sequences from 0x175880, the column choices from `FUN_0009d604` and `FUN_0009dac4` (read from the code,
2026-12-10):

| Item (voice) | Sub-item (voice) | Result → sequence |
|---|---|---|
| 0 シングルモード (0xC) | ストーリーモード (0xF) | 9 → 11, the story list |
| | フリー対戦モード (0x12) | 10 → 6, character select |
| | エクストラ (0x15; shown with save flag 6, column 11) | 11 → 13 |
| 1 通信対戦モード (0x18) | | 2 → 10, net lobby |
| 2 カスタマイズ (0x1B) | | 3 → 8, edit character select |
| 3 シアター (0x1E) | 回想 (0x21) | 12 → 14 |
| | 妄想 (0x24; shown with flag 0x1193, column 13; ○ clears its "new" flag) | 13 → 15 |
| 4 ライブラリー (0x27) | 相関図 (0x2D) | 14 → 16 |
| | デモシーン (0x2A) | a list inside the page (table 0x155630): 7 groups, 11 with flag 0x11EF, 12 with flag 0x11F4 (`FUN_0009ba14`); group k shown by flags 0x11DA (always), 0x11DB, 0x11DC, 0x11E0, 0x11E4, 0x11E8, 0x11EC, 0x11F0–0x11F4 (`FUN_0009bb40`); played by the page's viewer (`FUN_00098bd4`) |
| 5 プレイレコード (0x37) | the two rows | 16 → 18, 17 → 19 |
| 6 オプション (0x2E) | 音量, 表示, オートセーブ, データインストール, 案内役 / 壁紙 | lists inside the page (tables 0x155130, 0x155350, 0x155420, 0x1554C0, 0x155560), see [the save](#what-the-menus-read-from-the-save) |
| | カスタムサウンドトラック | 23 → 20 |
| 7 しのビューアー (0x31) | | 8 → 23 |

The main menu plays voice 3 when its intro ends (`FUN_00099338`), 0x32 when the navigator is changed in オプション
and 0x3D on the quit dialog's はい (`FUN_0009a08c`). プレイレコード's rows play no voice. The menus change the BGM at
once: `FUN_0009744c` → `FUN_00032b80` stops stream 0 without a fade before starting the new entry. A fade over N
updates of the stream (`FUN_00032ce8`, counted in `FUN_000112cc`: the volume falls linearly to 0, the stream stops,
then `FUN_00033fbc` starts the next track) is used by the battle: N = 30 at a battle's start (`FUN_00043398`), 15 in
`FUN_0003ceec` and `FUN_0003d088` (read from the code, 2026-12-10). The stream's update runs once a game update,
30 a second, so 30 = 1.0 s (test 87, [audio-format.md](audio-format.md#levels)).

### The "new" marks

The flags at save +0x6078 are the save's [items](save-format.md#unlocks-and-items). They are a bitfield: flag f is bit f
& 15 of word f >> 4, so 16 bits of each word are used (`FUN_0002eeac`). `FUN_000c6e78(f)` tests flag f, "the item is
owned". `FUN_000c6eec(f)` tests flag 0x1221 + f, "the item is new". Read from the code, 2026-12-10:

| Test | True when |
|---|---|
| `FUN_000a676c` | a story n (0–5) is open (flag n) and new (flag 0x1221 + n) |
| `FUN_00091b44` | an extra battle n (0–3) is open (flag 6 + n) and new (flag 0x1227 + n) |
| `FUN_0009bdfc` | 妄想 is open (flag 0x1193) and new (0x1221 + 0x1193) |
| `FUN_0009be4c` | any of the 12 demo groups (flags at 0x179E08) has its new flag |

`FUN_0009fa94` shows a mark (anims 59–77) only when `FUN_0009bfd4(anim)` is true; `FUN_0009bed8` maps the anim:
59–65 are the marks of items 0–6 (しのビューアー has none), 66–77 the column's rows (`FUN_000a05b8`). Item 0's mark
shows when a story or an extra is new, item 3's for 妄想, item 4's for a demo group; the other items have none. In
the columns: シングルモード's row 0 (a story new) and row 2 (an extra new), シアター's row 1 (妄想), ライブラリー's row
1 (a demo group new), and with ライブラリー's list open, each group's own mark (flags at 0x179F5C). The marks play as
the items do: frames 0–11 on the intro, held on 20, 110–119 on leaving; a column's marks 0–11, kept, 110–119. A new
game has ひたぎクラブ open and new, so シングルモード shows its mark from the start (test 84 saw the marks on
シングルモード and ライブラリー with its save).

### Navigator voices

`FUN_000ca10c(obj, id, navigator)` plays a navigator's voice (read from the code, 2026-12-10). Navigator 12 means
the save's (+0x11EC, 0 in a new game); if that is 12 too (おまかせ), a random number % 12. The navigator picks a sound
category (`FUN_000ca20c`), whose entries are the character's `system` voices
([audio-format.md](audio-format.md#the-file-registrys-sound-categories)):

| Navigator | 0 | 1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 | 9 | 10 | 11 |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| Category | 30 KYM | 31 HTG | 32 MYO | 34 NAD | 35 TUB | 33 KAN | 36 BLK | 39 MEM | 40 SNB | 30 (no case) | 37 KRN | 38 TUK |

The id gives the entry (`FUN_000ca348`). No voice plays when the category's entry at the id is 0. Ids that start a
group pick a random entry from the group, again until the entry is not 0 (`FUN_000ca8dc`): 0xC–0xD, 0xF–0x10,
0x12–0x13, 0x15–0x16, 0x18–0x19, 0x1B–0x1C, 0x1E–0x1F, 0x21–0x22, 0x24–0x25, 0x27–0x28, 0x2A–0x2B, 0x2E–0x2F,
0x32–0x35, 0x37–0x38, 0x3A–0x3B, 0x3D–0x3E, 0x47–0x4A, 0x4C–0x4E, 0x51–0x52, 0x54–0x55, 0x57–0x58. Id 3 plays entry 8
when save +0x18 % 100 is 0, else 3–6, and on 24 and 25 December 9–10 (none for navigator 8). Other ids are their own
entry. The voice plays on stream 2 of `DAT_00176540`, after stopping what played there (`FUN_00032e38`,
`FUN_000342fc`). A page plays it through vt+0x9C (`FUN_00094108`), which plays nothing while the page's +0x74 is set.
For navigator 0, id 0 is `S_KYM_O_000.adx`, 2 `S_KYM_O_002.adx`, 3–6 `S_KYM_000`–`003.adx`, 0xC–0xD `S_KYM_005.adx`
and `S_KYM_O_003.adx` (from the registry and the names).

| Id | When |
|---|---|
| 0, 1 | the logo page (page 0), on its two timers (`FUN_000927a0`, `FUN_000928b4`), by the title navigator `DAT_00179358`: random, never 9 and never the last one (`FUN_000975c8`) |
| 2 | the title page, its opening done (`FUN_000a7624`), the same navigator |
| 3 | the main menu's intro done |
| 0xC … 0x3D | the main menu, [above](#the-main-menus-items) |
| 0x3A | a yes/no dialog ready ([the dialog box](#the-dialog-box-page-22)) |
| 0x40, 0x41, 0x42, 0x43, 0x44 | page 0xF's verdict: rank 5, 4, 3, 2, a loss (`FUN_000a47f0`) |
| 0x45, 0x46 | notices before input (`FUN_00096c84`) |
| 0x66 + n | the story list's ○ on story n |
| 0x47 | the character select's ○ on a character, by that character's navigator (test 87) |

Ids 0x50, 0x51, 0x54, 0x57, 0x62 and 0x6C–0x6F are played by other pages, not yet matched to screens.

The engine plays the voices of the screens it has (`menu::voice_entries`, `menu::navigator`, `App::voice`): 0 and 1 on
the logo page, 2 on the title, 3 after the main menu's intro (entry 8 on every 100th visit), 0xC, 0xF and 0x12 on
シングルモード and its sub-items, 0x3A when a dialog has opened, 0x3D on the quit dialog's はい, 0x66 + n on a story, and
(since test 102) 0x40 to 0x44 with the verdict on the result page 0xF.
Voice 0x3A plays on the quit dialog and the confirms after a battle, not on the story's dialog. The main menu's
navigator is taken as 0, a new game's, and the visits are counted from the program's start (port-only: no saves yet).
Not played: the greetings of 24 and 25 December, and the voices of the items the engine refuses. The voices were
checked by their ids and files only, not by ear. Whether the game stops the navigator's voice as a match starts is not
yet known; the engine stops it.

Logged live in test 87 (`FUN_000ca10c` and the voice it plays, `FUN_000342fc(x, category, stream, entry)`; save
navigator 0, KYM): the title's opening played id 2 by the title navigator 2 (category 32, entry 2); the main menu's
intro id 3 (category 30, entries 5 and 4 on two visits, within 3–6); ○ on シングルモード 0xC (entries 13 and 12),
ストーリーモード 0xF (16), フリー対戦モード 0x12 (18), カスタマイズ 0x1B (27), オプション 0x2E (46) and
しのビューアー 0x31 (49); the story list's ○ on story 0 0x66 (102). The character select's ○ played 0x47 by the
chosen character: KYM (navigator 0, category 30, entry 71) and HTG (navigator 1, category 31, entry 73). Every
voice played on stream 2. The story's start dialog and カスタマイズ's first-visit notice played no voice.

## The button bar

Most menus show their buttons along the bottom, as in "○ 決定 ✕ 戻る" (read): the bar object `DAT_0017934c`
(`FUN_00096008`, "openavi_manager"). It loads sprite file ID14131 (`FUN_000984e8`): anim 0 the strip, then one icon
anim per button through the table at 0x154310 (button 0 ○ → anim 1, 1 ✕ → 2, 3 △ → 4, up to 11 → anim 14). Its 33
labels are system text group 0 (ID14267, the group's file ids are at 0x174F64) at the ids listed at 0x179718: label 0
決定 (17), 1 戻る (18), 3 暦語録選択 (20), 22 OK (16), and others; size 14 (`FUN_00021828(14.0)`), alignment 1.

A page sets its buttons with `FUN_00096354(bar, {button, label}…, n, 1)`: the main menu ○ 決定, ✕ 戻る
(`FUN_0009b05c`), the story list △ 暦語録選択, ○ 決定, ✕ 戻る (sequence 11, `FUN_00018d6c`). `FUN_000969cc` lays them
out from the last button to the first, leftwards from anim 12's point, (476, 270): the label's right edge at x, x
moves left by the label's width + 2, the button's icon is placed there (its right edge), and x moves left by the
icon's width + 6. The icons' widths come from their rects (`FUN_0002b928`): 16 for ○ ✕ □ △. The lookup that gives
anim 12's point (`FUN_0002b830`, index 13) counts from 1. Alignment 1 is taken as right and bottom: that matches two
captures (test 75) to about a pixel. A label's width is the sum of its glyphs' advances × size / 24, with no pad; the
+ 2 is the gap to the icon (read; [font-format.md](font-format.md#drawing)). The bar has no show or hide animation;
it is hidden while the main menu's movie runner is in state 5 (read).

## The dialog box (page 22)

Yes/no questions are page 22 of a second menu manager ("dialog_manager", `DAT_00179344`, `FUN_000950f4`), opened
with a template (`FUN_00095574`, or `FUN_000954c0` with the same fields as arguments, read): {kind, rows, cursor,
which cursor block, button bar, …, "!" icon, voice}. `FUN_000954c0` sets the last two words to 1 for every call
(`FUN_0008a7a0`; read). Each row is 6 words {group, text id, text pointer, ?, grey,
tone}. The story list's dialog (its rows at 0x175B78, the template built in `FUN_00019124`) and the main menu's quit
(`FUN_0009a8c8`) are both kind 4: the message (the story's "<name>を開始します。\nよろしいですか？", or group 1 text 26, タイトルに戻ります…),
はい (group 0 text 12) and いいえ (13); with those two rows the page sets +0x90, which turns いいえ into a cancel
(`FUN_0008a91c`).

| What | Where |
|---|---|
| File | ID14057 (`FUN_0008a2ec`): anim 0 the box, 1 the "!" icon, 5 the cursor bar; anims 8–38 are text anchors |
| Texts | rows 0–2 on anims 8, 9, 10, segments 13, 14, 15 (`FUN_0008e120`); size 16, alignment 2 (`FUN_0008d684`); a grey row is 0x808080; each text fades with its anchor node's alpha: 0 to 1 over frames 0–5 of the open table, back to 0 over 110–119 of the close table (read; test 81 printed it from ID14057) |
| Open | table 0x178970 (`FUN_0008ae14`): 29 rows of 20 bytes {anim, mode, from, to, hide at the end} (`FUN_00093958`; the last word is 0 in every row, [above](#the-menu-manager-and-its-pages)), frames 0–10, the anchors in mode 5 (played, not drawn); the "!" icon's row has mode 4 when the template's icon word is set, else 1. It starts when the texts are made: state 1 (`FUN_0008cff4`) waits on the text object at +0x68 (vt+0x6C), then starts the table, plays tone 3 and goes to state 2 (read; the tone checked live, test 84). Nothing of the page shows before that (the counts below this table) |
| Cursor | starts on row 2 (いいえ, the template's cursor 1); ↑/↓ wrap with tone 0 (`FUN_0008ab50`, `FUN_0008abcc`); the bar (anim 5) moves down to anim 9 + cursor's segment 14 + cursor (`FUN_0008d524`) |
| ○ | `FUN_0008ac50`: the row's tone (4 for the story's はい), else tone 1; いいえ (with +0x90) tone 2 |
| ✕ | `FUN_0008ad68`: cancelled, tone 2 |
| Close | table 0x178C90 (`FUN_0008af20`): frames 110–119 (`FUN_0008a7f4`), started by the dialog manager on its first update with an answer (`FUN_00095320` → vt+0x1D4) |
| Draw | `FUN_0008a6dc`: a 480 × 272 rectangle of 0xC0FFFFFF (the page behind whitened), the box, the texts, then the button bar |
| Button bar | ○ 決定 ✕ 戻る while it shows; the page's own buttons come back after (`FUN_0008b160`, `FUN_0008b2c8`) |
| The page behind | steps on the update of the key that opens the dialog, and stands still from the next one (test 93). The answer reaches the page on the update after the box has closed (`FUN_0009a08c`; measured for the quit) |

A dialog shows nothing for a while after its open call. Test 93 counted this, one capture per update. The captures
are 2 updates behind the game's state, so the table gives both the captures counted and the wait without that lag. The
characters counted are those of all the dialog's texts, the message and the rows, without line breaks:

| Dialog | Characters | Captures before it shows | Updates after the press's update |
|---|---:|---:|---:|
| The main menu's quit | 44 | 17 (in 3 of 3 runs) | 15 |
| The story list's start dialog (…を開始します。よろしいですか？) | 26 | 11 | 9 |
| Kind 7 (続きから始める / 最初から始める) | 14 | 8 | 6 |
| The list after a won story battle, opened over the result page | 32 | 17 | 15 |
| The list after a lost story battle, opened over the result page | 36 | 18 | 16 |

After the wait the box opened over about 6 updates. After ✕ on the quit dialog, the close began 5 updates after the
press (a press reaches the game's pages 2 updates after it is made, test 89), and the box was gone 13 updates after the
press.

The wait is state 1 of the page (the "Open" row above), which waits for the page's texts to be made. The font draws at
most 5 characters an update ([font-format.md](font-format.md#the-fonts-pace)). That rule gives the first three rows
exactly. The two lists take 5 updates more than it gives; why is not yet known.

The engine does not use the rule but an older fit (`menu::dialog_shows`). It shows nothing on the press's update and for
one update more for every 3 characters, rounded up. Then the box opens with tone 3. The fit is exact for the first two
rows and 1 update short for the third. For the two lists it is about 4 short.

The voice 0x3A plays at the end of the open table for a yes/no (+0x90) whose template's voice word is set
(`FUN_0008cff4`).
Every `FUN_000954c0` call sets it, so the main menu's quit and the battle end's confirms play it (read, not heard).
The story's template (`FUN_00019124`, opened through `FUN_00095574`) has the icon word 1 and the voice word 0, so
the story's dialog plays no voice (read from the code, 2026-12-10). The voice is navigator voice 0x3A–0x3B
([Navigator voices](#navigator-voices)); the engine plays it in the same places.

Kind 9 is a list of 4 rows with no message, used after a story battle ([below](#after-a-story-battle)). It plays the
same open and close tables (`FUN_0008ae14` and `FUN_0008af20` take one table for kinds 3–11). Its rows sit on anims
19–22, segments 24–27, and the cursor bar moves to anim 19 + cursor's segment 24 + cursor (`FUN_0008e120`,
`FUN_0008d524`). The battle end opens it with the cursor on row 0 and a button bar word of 0, so the bar shows only
○ 決定 (`FUN_0008b160`). ✕ closes it too (`FUN_0008ad68` refuses only kinds 0 and 2), and the battle end decides by
the row ([below](#after-a-story-battle)). Kind 8 is a list of 3 rows (anims 16–18, segments 21–23).

Every kind's rows, as (anim, segment), the message first; − is no message (`FUN_0008e120`). The cursor bar sits on
the first choice's anim and segment + the cursor (`FUN_0008d524`; only its y is used, `FUN_00093bfc`). Read from
the code, 2026-12-10:

| Kind | Message | Choices | Tables (open, close) |
|---|---|---|---|
| 0–2 | (0, 0) | none, no cursor | 0x178934, 0x178C54 (anim 25 played as the anchor) |
| 3 | (8, 13) | (12, 17), the cursor fixed there | 0x178970, 0x178C90 |
| 4 | (8, 13) | (9, 14), (10, 15) | same |
| 5 | two lines: (33, 40), (34, 41) | (9, 14), (10, 15) | same |
| 6 | (8, 13) | (11, 16) to (13, 18) | same |
| 7 | − | (14, 19), (15, 20) | same |
| 8 | − | (16, 21) to (18, 23) | same |
| 9 | − | (19, 24) to (22, 27) | same |
| 10 | − | (23, 28) to (27, 32) (table 0x1790FC) | same |
| 11 | − | (33, 40) to (38, 45), 6 rows (table 0x17912C) | same |
| 0xC | (28, 34) | (32, 38), the cursor fixed there | 0x178BB4, 0x178ED4 (box anim 2, icon anim 3) |
| 0xD | (28, 34) | (29, 35) to (32, 38) | same |

Kind 3 is a notice with one button: a failed autosave shows group 0 text 0x98 in it and turns autosave off
(`FUN_00001aa0`). Kind 7 is the story's 続きから始める / 最初から始める choice (`FUN_00019124`). Page 24
(`FUN_0008c0b4`, `FUN_0008c0f8`) uses its own tables, 0x178FA4 and 0x179008.

## The story list (page 13)

ストーリーモード leads to sequence 11 ("SEQ SINGLE STORY", `FUN_00018a64`). It opens page 13 (`FUN_00018bcc`; after
a battle, with the cursor on setup +0x1C, the story just played), shows the button bar, and waits for a result
(`FUN_00018e4c`, read):

- 0, a story chosen: the game asks first. With no progress on that story (`DAT_00176320` + 0x20 + 4n = 0) the dialog
  is "<name>を開始します。\nよろしいですか？" (group 0 text 103 + n, then group 1 text 255; はい / いいえ,
  `FUN_00019124`), else a choice of 続きから始める / 最初から始める (group 1 texts 256, 257). Yes sets setup +0x1C to the
  story and +0x24 to −1 (or to the saved battle − 1 to go on), and sequence 21 (next battle) follows (`FUN_000193d0`).
- 1, ✕: back to the main menu (sequence 4).
- 3, △ 暦語録選択: sequence 22 (story edit deck). It shows no page: it opens a dialog-manager choice of 暦's
  three decks (`FUN_00095b60`), headed by group 1 text 0x13C + `DAT_00175BC8` (ストーリーセレクトへ戻る,
  エクストラセレクトへ戻る, 次のストーリーへ進む, 再戦する: 0 from the story list, 1 from the extra list, 2 and 3 from
  the list after a battle), with the bar's △ 語録編集 only. A choice is written to save +0xC0 (`FUN_0002ebfc(save,
  0, deck)`, 暦's chosen deck) and the sequence goes on to 11, 13 or 21 by `DAT_00175BC8`; △ goes to sequence 9, the
  deck editor (`FUN_0001998c`, `FUN_00019c5c`; read from the code, 2026-12-10). The engine does not have it yet.

The page (`FUN_000a5af8`, vtable 0x1960B8, 6 items) has four widgets: ID14147 (anim 0 the green background, anims 1–5
each story's animal: crab, snail, gorilla, snake, cat), ID14149 (the ストーリー header), ID14151 (anim 0 the bottom
band, anims 1–6 each story's skyline) and ID14145 (anim 0 the cursor bar, anims 1–6 the titles, 7–12 the "new"
marks, 13–18 the rank stamps 良 可 秀 優). The stories are つばさチュートリアル, ひたぎクラブ, まよいマイマイ,
するがモンキー, なでこスネイク, つばさキャット (group 0 texts 103–108); story n is chapter n of the battles
(setup +0x1C is a setup's chapter word, [battle-flow.md](battle-flow.md#battle-setups)).

| Step | What plays |
|---|---|
| Loaded (`FUN_000a67c0`) | ID14147 anim 0 held, ID14149 anim 0 on frame 0, ID14151 anim 0 playing, ID14145 hidden |
| Start (`FUN_000a5fd8`) | table 0x156330 (19 rows: every anim played once, frames 0–11) on ID14145 |
| Open (`FUN_000a5d24`) | when ID14145's anims are done: table 0x156200 (cursor bar 20–80 looped, titles held) and the story's scenery coming in |
| Move (`FUN_000a6140`, `FUN_000a60c8`) | → takes one, ← adds one, both wrapping over the open stories, tone 0; the old story's animal 110–120 and skyline 110–115 go out, the new one's 0–10 and 0–11 come in (`FUN_000a6478`) |
| ○ (`FUN_000a6b60`) | tone 1 and the navigator's voice (0x66 + n) |
| ✕ (`FUN_000a6204`) | tone 2 |
| △ (`FUN_000a61b8`) | tone 4 |
| Leave (`FUN_000a602c`) | table 0x156460 (every anim played once, frames 110–119, but the rank stamps, which hide at once: mode 1) |

Tables on ID14145 go through `FUN_000a6ccc`: the titles show only for a story the save has opened (`FUN_000a6694` →
`FUN_000c6e78`), the "new" marks only for a new one (`FUN_000c6eec`), the rank stamps by the story's rank
(`DAT_00176320` + 0x38 + 4n: 2 → frame 79, 3 → 59, 4 → 39, 5 → 19, played in from 20 frames before on the intro;
others hidden). The cursor's title is held on frame 120, the others on 20, and the cursor bar sits on the cursor's
title's segment 5 + 3n (table 0x17A390, `FUN_000a6310`). The description is group 1 text 260 + n ("…です。"), size
20, centred on ID14151 anim 0's segment 1 (`FUN_000a67c0`). The page takes no input during its intro, and the
titles' hold (table 0x156200) applies on the frame after the intro ends (read). The cursor bar's glow and the "new"
mark loop every 61 updates (table 0x156200, frames 20–80). A story with a rank plays its stamp over 20 frames in the
intro, where the other animations take 12, so the intro is then 8 updates longer (`FUN_000a6ccc`; test 93).

**Which stories are open** (read): a new game opens stories 0 and 1 (ID08353 entries 0–5 hold the conditions 0, 0,
78, 86, 94, 102), with story 1 marked new; save +0x6078 bit n opens story n and 0x1221 + n marks it new. Chapter n's
first win of its battle 3 opens story n + 1. A story's rank (read from the code, 2026-12-09): `FUN_000c3f74(ch, b,
r)` stores battle b's rank r, clears the later ones and sets the progress to b + 1; when the chapter is 0 or the
progress passes 3 the best rank becomes the higher of it and `FUN_000c4074`. That gives 5 for chapter 0, battle 0's
rank while the progress is under 4, and otherwise the sum of 4 · (r − 1) for ranks 2–5 over the 4 battles / 4,
mapped ≤ 7 → 2, 8–11 → 3, 12–15 → 4, 16 → 5. `FUN_000c3f38` clears the 4 ranks and the progress (after page 24 and
page 0x10); the best rank stays. The "new" mark (0x1221 + n) clears only on はい in the start dialog of a story with
no progress (`FUN_00019474` → `FUN_000c6e98(n, 0)`); 続きから and 最初から leave it.

Seen live in test 93: a move (←) starts 4 updates after the press and settles in about 6–10 updates; the description
changes at once and the next story's animal fades in. つばさチュートリアル showed the rank stamp 秀 after the tutorial.
After chapter 1's battle 3 was won, ひたぎクラブ showed 良, and まよいマイマイ was open and marked new. The main menu
then showed "new" on シングルモード (and on ストーリーモード in its column) and on ライブラリー; the シングルモード mark
had gone once ひたぎクラブ was started. Choosing a story with progress showed a dialog of kind 7 (続きから始める /
最初から始める), and 続きから始める then asked セーブした箇所から続けて遊びます。よろしいですか？ with the cursor on はい.

## Story movies

`exrom.cpk`, the second archive the game binds (`AMFS0001`; `AMFS0000` is `rom.cpk`), holds 55 movies: one before
and one after each of the 21 story and 4 extra battles, three for a chapter's end (chapters 1–3 share one), the
title's and movie 1 (table below). Each is a `.pmf` (H.264 Main profile, 480 × 272, 30000/1001 frames a second, in
an MPEG program stream; read with ffprobe, which finds no audio stream in movie 21,
[formats.md](formats.md#file-types)) with its sound as an `.adx` (stereo, 44,100 Hz, ffprobe), the file one ID
below it, or above it for 102–107. `FUN_0007a784(a, b, c)` starts a pair: the movie from the table at 0x151FB0
through the movie player `DAT_00175328` (`FUN_0000ffb8` with binder 1), the sound from the table at 0x1521F0 on
stream 0 of `DAT_00176540` (`FUN_00032d18`); both tables are s32 [12][4][3], −1 for none (read from the EBOOT). A
battle's phase 2 waits for its end; START skips it (`FUN_0007a8cc`). All of this is read from the code; test 93 saw
chapter 1's movies play where the table below says ([After a story battle](#after-a-story-battle)).

| Caller | a, b, c | Movie (sound) |
|---|---|---|
| The title, once it has started | 0, 0, 0 | 109 (108) |
| A story battle, before its first round (`FUN_00045b28`) | chapter + 1, battle, 0 | tutorial 21 (20); chapter n, battle b: 25 + 16 (n − 1) + 4b, sound one less |
| After a won story battle (`FUN_00041e80`, in setup mode 2 when the word at its +0x10's pointer is 0: the win, battle +0x4DC's winner 0; read) | chapter + 1, battle, 1 | tutorial 19 (18); chapter n, battle b: 23 + 16 (n − 1) + 4b, sound one less |
| After a chapter's last battle (`FUN_00041a08`) | chapter + 1, 3, 2 | chapters 1–3: 102 (103); 4: 104 (105); 5: 106 (107) |
| An extra battle n (0–3), before / after | 7 + n, 0, 0 / 1 | 5 (4) / 3 (2); 9 / 7; 13 / 11; 17 / 15 |
| `FUN_00047554`, the battle end's state 0x17: after chapter 5's battle 3 or extra battle 3 | 11, 0, 0 | 1 (0) |
| `FUN_00098bd4`, the main menu's demo-scene viewer (page +0xD8; not sequence 17) | its own choice | any |

The battle's phases (`FUN_0004244c` builds them, `FUN_000457b4` picks the first; `FUN_00042390` keeps the first
phase asked for) decide what comes before the rounds: a story or extra battle (setup chapter or extra number not −1)
plays its movie (phase 2), a free battle its intro (phase 1, [battle-flow.md](battle-flow.md#the-intro)). Sequence 12
(SEQ STORY, `FUN_00018924`, 0x18 bytes) holds nothing of this: its update only asks for sequence 26 on ✕
(`FUN_000189d4`; read).

The movie player `DAT_00175328` is a CCSofdecManager registered at draw priority 11 (`FUN_0000fbcc`): over the stage
and the characters, under the HUD (13). Its draw, `FUN_0000ff10`, draws only while a movie plays (status 1 or 2).
`FUN_0000ffb8` binds `AMFS0000` (`rom.cpk`) for binder 0, `AMFS0001` (`exrom.cpk`) for binder 1; a talk line's movie
uses binder 0 ([scene-opcodes.md](scene-opcodes.md#sound)). All read from the code.

In the engine (`--menu`), the window plays a movie full screen with its `.adx` (`engine/src/movie.rs`, decoded
with OpenH264; `Playing` and `App::queue` in `engine/src/main.rs`), where the code above plays it. For chapter 1,
these are the places where the game played them in test 93:

- the title's (0, 0, 0) before the title page, also when ✕ goes back from the main menu to the title;
- a story battle's (chapter + 1, battle, 0) before its match: from the story list, from the title's はじめから (the
  tutorial, movie 21) and from the list after a battle (the next battle, or the same again on 再戦する);
- after a won story match, on Z: the battle's after-movie (chapter + 1, battle, 1), then column 2 of the same row
  (only battle 3's row has one: the chapter's end), then the [result pages](#after-a-story-battle). The game needs no Z:
  it plays the after-movie on its own, 2–4 s after 勝者 shows, and the result page after it (test 93). Movie 1 (row 11, 0,
  0) is not played.

Enter (START) skips a story movie at once. On the title's movie it fades to white and brings the page in from white,
as the game does ([above](#the-title-page-1)). A movie's sound takes the BGM's stream, which stops at once
(`FUN_0007a784`), and START stops it (`FUN_0007a8cc`); other sounds play on, in the game (read) and in the engine.

Movie 21's 1,152 decoded frames match ffmpeg's decode within 3 levels (test 79; ffmpeg needs `-fps_mode passthrough`,
or it repeats a frame). Test 93 compared the engine's `--movie` frames with the PSP's picture in five movies: (2, 0, 0),
(2, 0, 1), (2, 1, 0), (2, 3, 1) and (2, 3, 2). For each game capture, the closest engine frame of the same movie
differed by 1.1–1.5 levels (mean), and the closest frame of another movie by about 40 levels. Movie 102, (2, 3, 2),
was searched only every third frame and came within 1.5–3.6 levels. `--movie A,B,C --out DIR` writes the movie of row
a, b, c to PNG files and its sound to a WAV ([engine.md](engine.md)).

## After a story battle

The battle sequence (5, `FUN_0001280c`) ends in `FUN_00012bd0`, which asks for the sequence held in `DAT_001764b8` +
0xC. Before that, the battle's end shows a list (`FUN_00046dd0`; group 1 texts; read). In a story (setup mode 2) it
is a dialog of kind 9:

| Result | Rows |
|---|---|
| Won | 0xB0 次へ, 0xB1 語録選択して次へ, 0xB2 ストーリーセレクトへ戻る, 0xB3 メインメニューに戻る |
| Lost | 0xB4 再戦する, 0xB5 語録選択して再戦する, 0xB2, 0xB3 |
| Lost, an extra battle | 0xB4, 0xB5, 0xB6 エクストラ選択に戻る, 0xB3 |

Free battles (mode 0) and net battles (mode 1) show lists of 3 rows instead (kind 8: 0xA4–0xA6, 0xAA–0xAC). Rows 2
and 3 ask first, in a yes/no dialog (`FUN_00047ac4`): group 1 texts 0xB7 and 0xB8 in a story, 0xBA and 0xB9 in an
extra battle; はい's tone 4, the cursor on いいえ. いいえ opens the list again (state 0xF, `FUN_000471c0`). ✕ on the
list: on rows 0 and 1 it opens the list again with the cursor on row 0 (state 0x11, `FUN_000471c0`, then 0xF); on
rows 2 and 3 it asks as ○ does, as `FUN_00047ac4` reads only the row (read). Then `FUN_00047df8` picks the next
sequence:

- A win in chapter 0, in an extra battle or in a chapter's battle 3 (its last) goes to the main menu (4), whatever
  the row.
- Row 0: after a win, sequence 21 (next battle); after a loss, the same battle again (state 2).
- Row 1: sequence 22 (story edit deck), with `DAT_00175BC8` = 2 after a win, or 3 and setup +0x24 (the battle) − 1
  after a loss.
- Row 2: the story list (11), or the extra list (13) after an extra battle.
- Row 3: the main menu (4).

After a match the game shows its result pages (read from the code, 2026-12-09; table 0x1923D0). Page 0xF comes
first in every match, after "Now Loading" and a 0.2 s fade in. Then: a story loss, or a win in battles 0–2, the
list; a tutorial win page 24 over 0xF, then page 0x12; a chapter's battle-3 win page 0x10, then 0x12; an extra win
0x12 (chapter 5's and extra 3's after movie 1). The list's ending and page 0x12's ending meet in the same states
(read from the code, 2026-12-10):

| State | Function | What it does |
|---|---|---|
| 0x12 (after the list) or 0x16 (after page 0x12) | `FUN_000472d8`, `FUN_000474c8` | fade to black over 0.2 s; once black, close the top page (menu manager vt+0x2C) |
| 0x21 | `FUN_000479a0` | fade back in over 0.2 s |
| 0x22 | `FUN_00047a08` | save (`FUN_00097354`: the 0x7084-byte save, [below](#what-the-menus-read-from-the-save)) and wait for it |
| 0x23 | `FUN_00047a38` | fade to black over 0.2 s |
| 0x24 | `FUN_00047df8` | the next sequence |

Test 93 played ひたぎクラブ's four battles in the test PPSSPP. A script set the battle's bar (battle +0x44) to 990 or
−990 through the debugger to win or lose quickly, and captured what followed: one capture per update around the
lists, else one every 4 s. It pressed ○ every 3 s through the pages, so which pages wait for ○ is not settled here.
In order, what showed:

- A won battle 0–2: 勝者 壹 (side 0 won, [battle-screen.md](battle-screen.md)); 2–4 s later the after-movie (2, b, 1),
  b being the battle, with no press; Now Loading; page 0xF; one notice per character for the items opened
  (【阿良々木暦】のアイテムが新しく開放されました！ 【台詞(1個)】, then the same notice for 【戦場ヶ原ひたぎ】 with the
  count 22); the autosave notice (記録メディアにセーブしています。…), which closes by itself; then the list, over
  the result page.
- A lost battle: 勝者 敵 (the CPU won); Now Loading; page 0xF with 不可; no movie; ○, then the list over the result
  page.
- After 次へ or 再戦する: the list closes (8 updates); the fade to black (6 updates); black for about 24 updates; the save
  notice over black; black; then sequence 21 after 次へ, or the same battle again after 再戦する. The fade back in (state 0x21
  in the table above) shows nothing, because state 0x12 has closed the page. The dialog's whitening (0xC0FFFFFF) turns
  the black behind the save notice grey 192.
- After 再戦する, the picture then clears from white over 15 updates (0.5 s), and the battle's opening movie plays again.
  The fade is the call `FUN_00005c58(0.5, …, 0)` in the battle's phase 2, the movie
  ([battle-flow.md](battle-flow.md#between-rounds); `FUN_00045b28` step 1, 0x45BC0). In a free battle `FUN_00042ce0`
  makes the call. When the fade is over, the screen is set to black at once, and the movie starts with a cut. So the
  fade is not part of the movie (read from the code, test 101; test 93's log shows the 15 updates).
- After 次へ, the screen was full white for about 2 updates, and "Now Loading" followed (test 93's log, which ends before
  the movie). Sequence 5 starts anew there, and its first step sets the fade's level to 0 (`FUN_000129a4`). So the 0.5 s
  fade later starts from a clear screen and should show nothing (read from the code). The story list's はい takes the same
  path into a battle, so it should look the same (inferred).
- Battle 3 won: 勝者; the after-movie (2, 3, 1); the chapter's end (2, 3, 2), movie 102; Now Loading; page 0xF; Now
  Loading; page 0x10 (総合結果: the four battles' stamps 可 優 優 優 in columns A–D, and the story's 良); an item
  notice over it; page 0x12's three cards (KAREN DAZE, TSUKIHI DAYO, 次回 第貳話 まよいマイマイ); black; the main
  menu, with no list. The story's 良 is what the rank rule in [the story list](#the-story-list-page-13) gives: the
  stamps are ranks 2, 4, 4 and 4, so (4 · (2 − 1) + 3 · 4 · (4 − 1)) / 4 = 10, which maps to rank 3, 良.

The pages, as read from the code:

- **Page 0xF** (`FUN_000a2bac`; files ID14137, ID14141, ID14139 and the chapter's file): the player's choice time
  (battle +0x80, frames in state 1, added up over the rounds; shown / 30 s, at most 5999), the award bits and the
  rank. Each step waits 31 updates: the awards (group 1 texts 270+, 割り込みに成功！ …) play in one by one with tone
  0x23; the time counts up over 30 frames with tone 0x24 on each seconds change; then the verdict (rank 2–5 or a
  loss, each its anim, navigator voice (rank 5 0x40, 4 0x41, 3 0x42, 2 0x43, a loss 0x44, `FUN_000a47f0`; read
  2026-12-10) and tone 0x26–0x2A). The verdict shows a stamp from ID14141: anims 0x43–0x46 are 可, 良, 優 and 秀 for
  ranks 2–5, and anim 0x47 is 不可 for a loss (drawn from the file, test 91). Of the page's fixed files, only ID14141
  has animations past 0x42: it has 85, ID14137 has 4 and ID14139 has 6 (drawn from the files, test 91). Next come
  the doughnuts (ID14139 anims 1–5, `FUN_000a3320`): "+0" for a loss, and "+2", "+3", "+5" or "+10" for ranks 2–5. Each
  rises 27 pixels over frames 0–75, from y 257 to y 230 in the file's own coordinates (drawn from the file, test
  91). They are added to save +0x707C (read from the code). ○ ends the page with tone 1, or
  cuts a wait short (read from the code).
- **The rank** (`FUN_0002f3f8`): 5 in the tutorial, 1 for a loss; else time points (under 150 frames 1000, then 100
  less per 150 frames, 900 or more 0), plus bonuses for the award bits (50, 50, 300, 400, 1000, 500) and the top
  combo (2 → 100, +50 a step, 10–15 → 500); 1300 or more → 5, 700 → 4, 300 → 3, else 2. The award bits are set
  per round for its winner (`FUN_0002f24c`).
- **Page 0x10** (`FUN_000a3728`): the chapter's 4 battle ranks as stamps and the story rank's verdict, with
  `B_KYM_370.adx` on stream 0; sprites only.
- **Page 24** (`FUN_0008c310`, the dialog manager, kind 10, ID14179 over ID14057): the title card 会話劇指南 拾, then
  pages of group 2 texts 52–55; ○ next, ✕ back (tone 5).
- **Page 0x12** (`FUN_000a1f20`, ID14083): timed, 91 updates a step: anim 0 with `B_KRN_016`, anim 1 with
  `B_TUK_009`, then the chapter's or extra's card with its `S_KRTK_O_1001`+ voice; input does nothing.
- **The fade** (`FUN_00097270(0.2, 1)`, drawn by `FUN_00005c8c`): a black 480 × 272 quad, alpha trunc(255 · level), at
  draw priority 0x11; the level moves 1 / 6 an update, and the caller waits for it to reach 1. `FUN_00097270(s, c)`
  fades out and `FUN_0009724c(s, c)` fades in, over s seconds × 30 updates (`FUN_00005aec`); c picks the colour from
  0x14C970: 0 white, 1 black, 2 black at alpha 0xD8. The battle's end uses black, the title white (read from the
  code, 2026-12-10).
- **Draw priority** (`FUN_00006d2c`; a higher priority draws later): the menu manager's pages, the result pages
  0xF, 0x10 and 0x12 among them, at 1; the dialog manager (the list after a battle, page 24) and the button bar at
  0xF; the fade and "Now Loading" at 0x11. So the fade covers the pages, the list and the bar (read from the code,
  2026-12-10).

**In the engine** (since test 102, `engine/src/result.rs`, `After` in `engine/src/main.rs`). The window first shows its
own 勝利 / 敗北 and waits for Z (port-only), then plays any after-movie, then shows page 0xF. What follows depends on the
match:

- a lost battle, or a won battle 0–2: the list, over page 0xF;
- a chapter's battle 3, won: page 0x10, page 0x12 and then the main menu;
- the tutorial, won: page 0x12 and then the main menu, as the engine has no page 24.

On pages 0xF and 0x10, Z cuts a wait short, and ends the page once it is done. Page 0x12 is timed and takes no key. The
engine shows no "Now Loading" between the pages and no notices, and it does not save.

**Checked** (test 102). Against test 93's captures, all parts of page 0xF after a win, of page 0x10 and of page 0x12's
first card lie at the game's place, to the pixel. The page 0xF compared has no award lines, so those were not compared.

The timing of page 0xF was compared with a won match, captured on every update. The match was the tutorial's battle
played as a normal one, with a thinking time of 0:01, no awards and the stamp 優, as the rank rule gives:

- The fade in took 6 updates, as in the engine.
- The page's first step came 3 updates after the fade's last. The engine had no wait there. It now waits 3 updates on
  all three pages, because the game starts each by the same code (`FUN_000464e8`, `FUN_000469b4`, `FUN_000473b4`; read).
- Counted from that step, the seconds changed after 82 updates, the verdict came after 123 and the doughnuts after 143.
  The recorder logged 46 updates in battle state 1, the choice. The engine's page gives the same three numbers for a
  choice time of 46 or 47 updates (worked out from its rules).
- The doughnut count went from 19 to 24 as the "+5" appeared.
- The page then stayed open to the end of the capture, about 770 updates. ✕ and START were pressed over and over, and
  did nothing. ○ was not pressed.

The window's code then ran a won match of its own, on the fixed clock without a window (ひたぎクラブ's first battle), to page
0xF. The fade in took 6 updates, the first step came 3 updates after the fade's last, and the time counted up over 30
updates, as in the game.

A match's end also plays BGM entry 0x1A after a win or 0x1B after a loss (`FUN_00041534`;
[audio-format.md](audio-format.md#how-the-game-plays-sound)).

Sequence 21 ("SEQ NEXT BATTLE", update `FUN_000170f8`; read): in a story (setup +0x20 = −1) it adds 1 to the battle
(+0x24), copies that battle's setup from the EBOOT and the decks, then starts sequence 5
([battle-flow.md](battle-flow.md#battle-setups)). The story list's はい sets the battle to −1 first, so the story's
first battle is battle 0. An extra battle (+0x20 set) reads its setup from the other table.

## What the menus read from the save

The save is the 0x7084-byte block that `DAT_00176320` points to. [save-format.md](save-format.md) lists all its known
fields, with their values in a new game (`FUN_0002e944`). The menus read these:

- the tutorial-done flag (+0x8);
- the main menu's count (+0x18): navigator voice 3 plays entry 8 when it is a multiple of 100;
- each story's progress and best rank (+0x20, +0x38);
- the decks (+0xC0);
- the options (+0x11D0 to +0x11F8);
- the items and their ["new" marks](#the-new-marks) (+0x6078);
- the doughnuts (+0x707C);
- the play record (+0x128C), on プレイレコード's pages.

The engine does not read or write saves yet.

## In the engine

`engine/src/menu.rs` holds the page player (`menu::Play`, `menu::Anim`), the title page (`menu::Title`), the logo page
(`menu::Logo`), the main menu page (`menu::MainMenu`), the story list (`menu::StoryMenu`), the dialog (`menu::Dialog`:
yes/no, or the list of 4 rows) and the button bar's layout (`menu::bar_layout`); the window code in
`engine/src/main.rs` (`TitleScreen`, `LogoScreen`, `MainScreen`, `StoryScreen`, `After`, `dialog_draws`, `bar_draws`)
draws them. The result pages are in `engine/src/result.rs` (`result::Page`). The menus' texts have no outline, as in the
game; only the result page's award lines have one ([font-format.md](font-format.md#drawing)).

`--menu --out DIR --frames N` renders the same screens without a window, one PNG for each game update; `--keys` gives
the presses ([engine.md](engine.md)).

The window's start (`--menu`, or no option) opens the title first: Enter is START, ↑/↓ choose, Z is ○, Esc ends the
program. はじめから plays the tutorial's match (`--battle 0:0`; the game's sequence 24 goes straight to the tutorial
battle and then shows page 24's result, not there yet); つづきから and データインストール open the main menu (port-only:
the game loads the save first, and the engine has no saves). Left alone, the title goes to the logo page and then
starts again with its movie ([above](#the-title-page-1)). On the logo page Enter or Z goes to the next logo.

The main menu (`menu::MainMenu`) plays the game's tables from the EBOOT: ←/→ choose, Z is ○, V is ✕, Esc ends the
program. シングルモード opens its column. ストーリーモード opens the story list, and フリー対戦モード goes to the engine's start screen
(port-only: character select is not there yet). The other items are refused (`not in the engine yet` is printed). ✕ at
the items asks タイトルに戻ります… in the yes/no dialog, and はい goes back to the title.

The story list: ←/→ choose, Z is ○, V is ✕, X or C is △ (refused: 暦語録選択 is not there yet).
○ asks "…を開始します。よろしいですか？", and はい plays the story's first battle (`--battle n:0`; the game runs sequence 21 there).

Once a story's match is over, Z opens the result pages ([above](#after-a-story-battle)). Once page 0xF is done, Z opens
the list after a story battle over it (`After`, `menu::Dialog::list`): ↑/↓ choose, Z is ○, V is ✕ (on the first two rows
the list opens again on row 0, on the last two it asks as ○ does). 次へ plays the story's next battle (`--battle n:b+1`)
and 再戦する the same battle again. 語録選択して… does the same (port-only: the deck editor is not there yet). The last two rows
ask first, then open the story list on that story or the main menu. Esc during a story's match goes back to the story
list (port-only).

After a win in the tutorial or in a chapter's battle 3 (its last), the game shows no list: it shows its result pages,
then the main menu (`FUN_00047df8`, read from the code; seen after chapter 1's battle 3 in test 93). The engine shows no
list there either: its last result page fades to black over 6 updates and the main menu opens.

Before the next screen opens, the list fades to black over 6 updates, as `FUN_00097270(0.2, 1)` does. It then shows the
fully black frame for one update, as the game did in test 93. The fade with no list does the same. The engine does not
yet do the game's fade back in, save and second fade (states 0x21–0x23), nor the white before the next battle (0.5 s
after 再戦する, about 2 updates after 次へ).

Between the menus the window fades as the game does, without the game's "Now Loading" and its black holds (test 93,
[Sequences](#sequences); `Fade` and `App::faded` in `engine/src/main.rs`). The title, the main menu and the story list
fade out over 6 updates before the next screen opens: the title to white, the others to black. The main menu and the
story list fade in from black over 6 updates when they open, also after the list after a battle. The title's movie
fades in from white, and the page comes in from white after Enter on the movie ([above](#the-title-page-1)). A story
battle's movie and the engine's start screen do not fade in. While a screen fades out, the engine drops every key but
Esc (`App::key`). The dialog (`menu::Dialog`, `dialog_draws`): ↑/↓ choose, Z is ○, V is ✕; its texts fade with their
anchors. It shows nothing and takes no key for its first updates (`menu::dialog_shows`,
[above](#the-dialog-box-page-22); a unit test in `menu.rs` checks both), then opens with tone 3 (tests 84 and 93). The
stories open as in a new game, the tutorial and ひたぎクラブ, the second marked new, and a chapter's first win of its battle
3 opens the next, marked new (`menu::Progress`; shortcut: kept in memory for the session, as the engine has no saves).
The cursor skips the closed stories. The engine clears a story's new mark when the story is started from はい, as the game
does. It keeps each battle's rank for the session too, but the story list does not show the rank stamps yet. Every page
plays its `es_s_sys` tones, the same ids the game played in test 84, and BGM entry 1 plays on the main menu and the
story list. The main menu and the story list draw the button bar, its labels as wide as their advances; it opens as the
page starts. Centred texts (the descriptions, the dialog's) follow the code's rule (`text_block`,
[font-format.md](font-format.md#drawing)); test 84 compared them with captures. The main menu's skyline plays from frame
0 when the main menu opens and scrolls with its texture repeated: the engine repeats a sprite texture whose key has
clamp word 0 and clamps the others, as `FUN_000f74a0` does (checked on the skyline in the window, 2026-12-10). The
navigator's voices play as [above](#navigator-voices). The engine does not draw the main menu's "new" marks, a wallpaper
or the first-visit dialogs yet.

The engine steps the pages 30 times a second, as the game's menus run (read). The window queues every non-repeat key
press and release and delivers it at the start of a redraw once 2/30 s have passed (`App::keys`, `App::deliver`). This
matches the game's 2-update input delay in the menus and battle (`FUN_000c3140`, read; main menu live in test 89,
battle in tests 73 and 88). A movie takes START without this delay, in the game (`FUN_0001efb4`,
`FUN_00045b28`, read) and in the engine. Losing window focus drops all queued keys so no press is left without a
matching release. Once delivered, an Esc that closes the window stops the redraw immediately without handling later
queued keys or drawing another frame. A held arrow repeats in the menus on 30 Hz frames 6, 9, 12… after delivery,
timed by the wall clock, as the game's cursor stepped in test 84. Arrow repeat is disabled on the match's card choice
and the start screen; whether the game's card choice repeats is not yet known. The title's flash and the story list's
titles' hold follow the timing read above.

**Checked** frame by frame (test 99, 2026-12-20): the frames of `--menu --out` against test 93's captures, one for each
update. An update fits when the engine's same update is the nearest one, or tied with it. The difference is the mean
for each colour channel, of 255:

| Move | Updates that fit | Mean difference |
|---|---:|---:|
| The main menu's intro | 61 of 61 | 0.93–4.61 |
| The title's flash, menu and choice | 33 of 33 | 1.23–1.61 |
| The column opening, the choice, the main menu leaving | 46 of 46 | 0.00–4.59 |
| The story list's fade in and intro | 19 of 19 | 0.00–2.96 |
| A move on the story list | 24 of 24 | 2.74–3.02 |
| The story list leaving | 17 of 17 | 0.00–2.48 |
| The quit dialog opening and closing, the page leaving | 79 of 80 | 0.00–6.59 |
| The story's dialog opening and closing | 48 of 52 | 1.15–2.93 |

In the one quit update that does not fit, the game shows the cursor's move one update later than the engine; the pad
sample's timing is a likely cause, not proven. In the four of the story's dialog, the cursor bar's glow and the "new"
mark are at another point of their loop, which depends on how long the list was open.

Known differences: the descriptions' timing after the main menu's intro and after ○ ([above](#the-main-menu-page-2)).
Until test 102 the engine also drew the descriptions 1–2 pixels too high; [font-format.md](font-format.md#drawing) gives
the cause. Not compared: the page behind after the story dialog's いいえ, and what its はい does update by update.

Checked in a window (tests 74–76, 84 and 93), for what is drawn: test 74 matched the title's "press START button"
screen within about 1 level, the idle main menu within 2–3 and the opened シングルモード within 2–5. Test 75 matched the idle
story list on the tutorial within about 2 levels above the band, its description and skyline within a few pixels, and
both bars' labels and icons within about a pixel. Test 76 matched the story's dialog over the list within about 4
levels over the box and ran the flows (the quit dialog's いいえ, the story's ✕ and はい) as read. Test 84 compared
more screens, the tones and arrow repeat directly against the running game: the title with each choice within 1.0–1.2
levels (mean), all 8 main menu items within 4.4–7.1 (the differences are the game's "new" marks and scrolling skyline
in rows 160–240), the story list within 2.6, and the dialogs (the story dialog on いいえ and はい, and the main menu's
quit dialog) within 3.1–4.4 (each differing in an unidentified 8-pixel band at rows 104 or 144); the tones matched,
and a held arrow stepped on frames 0, 6, 9, 12…. Test 93 ran the window's title, main menu, quit dialog and story
list with posted keys and captured the window every 35–45 ms. Enter on the title's movie faded it to white in about
0.23 s, and the page came in from white over about 0.25 s. つづきから faded the title to white, and the main menu
came in from black, as in the game. The quit's はい reached full black on a captured frame before the title's movie
came in from white. The idle story list on ひたぎクラブ
matched a game capture within 2.9 levels (mean), with the engine's description 2 pixels higher than the game's. The
engine's main menu description rows sat 1 pixel higher than the game's and ended 4–5 pixels sooner. The button bars
of the main menu and the story list placed every icon and label within 1 pixel of the game's.

A script then played the tutorial from はじめから and lost it 0–2: the list after the loss opened, and 再戦する faded to black
and played the tutorial's opening movie again. Not compared: the other stories' captures.
