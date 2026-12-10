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

The game's frame rate is a float at `DAT_001682f0` + 4, set to 30.0 (`FUN_00002f1c`); times in seconds are
multiplied by it (`FUN_00005aec`; read). This matches the 30 scene frames a second seen live
([scene-opcodes.md](scene-opcodes.md)). The title goes to sequence 2 (the logo) when it is left alone: its
constructor sets the idle time to that rate × 60, so 60 seconds, and counts it down once an update (`FUN_0001ebec`,
`FUN_0001f928`; read). はじめから asks for sequence 24; つづきから loads the save first and then asks for sequence 24
too (`FUN_0001f928`, `FUN_0001fa88`). Sequence 24's constructor (`FUN_00014c68`) goes straight on to sequence 4 when
the word at `DAT_00176320` + 8, the tutorial-done flag, is set (read). Sequence 24 has no scene or dialog of its own:
it goes straight to the tutorial battle, and after it page 24's result (read). The main menu maps its items to
sequences through the table at 0x175880 (`FUN_000159d0`; read); its cancel goes back to the title (3).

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

The other pages' files: ID14125 (page 0), ID14087–14091 (page 3, エクストラ), ID14061–14067 (page 4), and more
pages up to 0x1D, not yet matched one by one.

A page plays an animation of its files with `FUN_00093750(from, to, holder, anim, mode)` and steps them once an
update with `FUN_000934b0` (read):

| Mode | What the animation does |
|---|---|
| 1 | hidden |
| 2 | shown, held on frame `from`; with `from` −1, played from its start |
| 3 | frames `from` to `to`, looped |
| 4 | played once from `from` to `to` and held there; with −1, to the animation's end |

Mode 2 with `from` −1 on an animation already playing keeps it on the frame it is on. A page's state waits until
all its played-once animations are done (`FUN_00093a8c`). One played to its end is done once past its length, the
root segment's longest non-looping sub-track (`FUN_00093b08`): the title's flash (12 frames) shows t = 1 to 12
(read). `FUN_0002b808` places an
animation at a point; `FUN_0002b88c` gives a node's position in another animation (both read).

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
when a save is found (`FUN_000a7344`, +0x88; checked live, test 84). Tones are `FUN_00006c4c(DAT_00174fb8, 0, id)`: bank 0, `es_s_sys`.
START is the button table's slot +0x1AC ([below](#the-main-menu-page-2)); on the title the ○ slot holds code 5 and
the ✕ slot is empty (read).

When the title has started, it also calls `FUN_0007a784(0, 0, 0)`, which plays `exrom.cpk` file 109, a movie,
and its sound, file 108 ([Story movies](#story-movies); read from the code and the archive's file pairs). The
call is in `FUN_0001ed94` (SEQ TITLE's state 0); state 3, `FUN_0001efb4`, then waits for the movie's end
(`FUN_0007a984`) or START, which fades it out over 0.2 s, and at the end goes to state 6 (read). The engine plays the
movie before the title page, also when ✕ goes back from the main menu to the title; Enter (START) skips it at once,
without the fade ([Story movies](#story-movies)). What the game shows and when it plays it are not checked live.

## The main menu (page 2)

The main menu sequence (4) opens page 2 (`FUN_00098fd8`, vtable 0x1952F8; read). It draws, in this order
(`FUN_0009c484`): ID14197 anim 0 (the blue background, frame 0); a wallpaper from the save (+0x11F0, files from
the table at 0x155E18; 12 = none); ID14201 anim 0 held on frame 0 (the header メインメニュー; its frames 1–7 are the
other screens' headers); ID14203 anim 0, the skyline, playing on its own; ID14199's animations; one description.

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
| 0x1548E0 (10) | closing シングルモード: the item 225–235, the others 240–245, the column 210–220 |

シアター, ライブラリー, プレイレコード and オプション have tables of the same kind (0x154A10 to 0x155110). While an
item is chosen it is held on frame 120 and the others on 20 (`FUN_0009b2cc`, `FUN_0009b4cc`); in a column, frame
120 + the sub-cursor. Anim 0 is drawn on the chosen item's root (`FUN_0009aa3c`), anim 1 on the column's node 53 +
the sub-cursor (`FUN_0009aae4`, table 0x179C68).

A page's buttons are slots of its vtable, 8 bytes apart, through the button-to-slot table (read): +0x15C ↑, +0x164
→, +0x16C ↓, +0x174 ←, +0x17C △, +0x194 □, +0x19C L, +0x1A4 R, +0x1AC START, +0x1B4 ○, +0x1BC ✕. L is input code 14
and R 15 ([battle-flow.md](battle-flow.md#specials)).

Input reaches the pages' handlers 2 frames after the press, one press a frame (read). `DAT_0023f09c` holds the fresh
presses and `DAT_0023f0a4` the presses plus repeats: a held arrow repeats on frames 6, 9, 12… of the hold (checked
live, test 84); other buttons do not repeat, and a held button does nothing on the other frames (read). The menus run at 30 Hz, one update
every second vblank (read).

Input (`FUN_00097800`, events through `FUN_0009424c`): ← adds one to the cursor and → takes one, both wrapping (the
items run right to left). ○ opens シングルモード (sound 1), シアター, ライブラリー, プレイレコード or オプション, or
leaves for 通信対戦モード, カスタマイズ or しのびューアー (sound 4). In a column, ○ chooses (sound 4) and ✕ closes
it (sound 2). ✕ at the items (sound 2) asks タイトルに戻ります… (group 1 text 26, はい / いいえ), and はい goes back to
the title. Each move plays sound 0. The sounds are `es_s_sys`. The chosen item or sub-item gives a result id from the
table at 0x179990 (parent × 6 + cursor), and the sequence maps that id to a sequence through the table at 0x175880.

The description is one text of system text group 1 (ID14266: u32 count, then {u32 byte length, UTF-16LE}): for the
items 27, 29, 30, 31, 33, 35, 34, 36; for シングルモード's sub-items 37, 38 (39 with エクストラ). It is drawn at size 14
(`FUN_0009f474`) on ID14203's segment 1, at (240, 220). In a capture of the game (test 74) its rows are
left-aligned in a block centred on x 240, 21 pixels apart.

Also read but not in the engine: the navigator's voice on each item (`FUN_000ca10c`, ids 3, 0xC, 0x18, 0x1B, 0x1E,
0x27, 0x37, 0x2E, 0x31, 0x3D, and more for the sub-items; which file each plays is not yet known), the "new" marks (`FUN_0009bfd4`, from the save's flags), notices before input (`FUN_00096c84`), and
the dialogs shown on the first visit to シアター, ライブラリー and プレイレコード.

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
tone}. The story list's template (0x175B78) and the main menu's quit (`FUN_0009a8c8`) are both kind 4: the message
(the story's "<name>を開始します。\nよろしいですか？", or group 1 text 26, タイトルに戻ります…), はい (group 0 text 12)
and いいえ (13); with those two rows the page sets +0x90, which turns いいえ into a cancel (`FUN_0008a91c`).

| What | Where |
|---|---|
| File | ID14057 (`FUN_0008a2ec`): anim 0 the box, 1 the "!" icon, 5 the cursor bar; anims 8–38 are text anchors |
| Texts | rows 0–2 on anims 8, 9, 10, segments 13, 14, 15 (`FUN_0008e120`); size 16, alignment 2 (`FUN_0008d684`); a grey row is 0x808080; each text fades with its anchor node's alpha: 0 to 1 over frames 0–5 of the open table, back to 0 over 110–119 of the close table (read; test 81 printed it from ID14057) |
| Open | table 0x178970 (`FUN_0008ae14`): 29 rows of 20 bytes {anim, mode, from, to, ?} (`FUN_00093958`), frames 0–10, the anchors in mode 5 (played, not drawn); the "!" icon's row has mode 4 when the template's icon word is set, else 1. When the message is ready (state 1 → 2, `FUN_0008cff4`), tone 3 plays (checked live, test 84: about 0.5 s after opening) |
| Cursor | starts on row 2 (いいえ, the template's cursor 1); ↑/↓ wrap with tone 0 (`FUN_0008ab50`, `FUN_0008abcc`); the bar (anim 5) moves down to anim 9 + cursor's segment 14 + cursor (`FUN_0008d524`) |
| ○ | `FUN_0008ac50`: the row's tone (4 for the story's はい), else tone 1; いいえ (with +0x90) tone 2 |
| ✕ | `FUN_0008ad68`: cancelled, tone 2 |
| Close | table 0x178C90 (`FUN_0008af20`): frames 110–119 (`FUN_0008a7f4`), started by the dialog manager on its first update with an answer (`FUN_00095320` → vt+0x1D4) |
| Draw | `FUN_0008a6dc`: a 480 × 272 rectangle of 0xC0FFFFFF (the page behind whitened), the box, the texts, then the button bar |
| Button bar | ○ 決定 ✕ 戻る while it shows; the page's own buttons come back after (`FUN_0008b160`, `FUN_0008b2c8`) |

The voice 0x3A plays at the end of the open table for a yes/no (+0x90) whose template's voice word is set
(`FUN_0008cff4`).
Every `FUN_000954c0` call sets it, so the main menu's quit and the battle end's confirms play it (read, not heard);
for the story's template (0x175B78, opened through `FUN_00095574`) the word is not yet read. Not in the engine.

Kind 9 is a list of 4 rows with no message, used after a story battle ([below](#after-a-story-battle)). It plays the
same open and close tables (`FUN_0008ae14` and `FUN_0008af20` take one table for kinds 3–11). Its rows sit on anims
19–22, segments 24–27, and the cursor bar moves to anim 19 + cursor's segment 24 + cursor (`FUN_0008e120`,
`FUN_0008d524`). The battle end opens it with the cursor on row 0 and a button bar word of 0, so the bar shows only
○ 決定 (`FUN_0008b160`). ✕ closes it too (`FUN_0008ad68` refuses only kinds 0 and 2), and the battle end decides by
the row ([below](#after-a-story-battle)). Kind 8 is a list of 3 rows (anims 16–18, segments 21–23). The other 11 kinds (+0x80: other row counts
and layouts, a list of 7) are not yet read.

## The story list (page 13)

ストーリーモード leads to sequence 11 ("SEQ SINGLE STORY", `FUN_00018a64`). It opens page 13 (`FUN_00018bcc`; after
a battle, with the cursor on setup +0x1C, the story just played), shows the button bar, and waits for a result
(`FUN_00018e4c`, read):

- 0, a story chosen: the game asks first. With no progress on that story (`DAT_00176320` + 0x20 + 4n = 0) the dialog
  is "<name>を開始します。\nよろしいですか？" (group 0 text 103 + n, then group 1 text 255; はい / いいえ,
  `FUN_00019124`), else a choice of 続きから始める / 最初から始める (group 1 texts 256, 257). Yes sets setup +0x1C to the
  story and +0x24 to −1 (or to the saved battle − 1 to go on), and sequence 21 (next battle) follows (`FUN_000193d0`).
- 1, ✕: back to the main menu (sequence 4).
- 3, △ 暦語録選択: sequence 22 (story edit deck).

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
| Leave (`FUN_000a602c`) | table 0x156460 (every anim played once, frames 110–119) |

Tables on ID14145 go through `FUN_000a6ccc`: the titles show only for a story the save has opened (`FUN_000a6694` →
`FUN_000c6e78`), the "new" marks only for a new one (`FUN_000c6eec`), the rank stamps by the story's rank
(`DAT_00176320` + 0x38 + 4n: 2 → frame 79, 3 → 59, 4 → 39, 5 → 19, played in from 20 frames before on the intro;
others hidden). The cursor's title is held on frame 120, the others on 20, and the cursor bar sits on the cursor's
title's segment 5 + 3n (table 0x17A390, `FUN_000a6310`). The description is group 1 text 260 + n ("…です。"), size
20, centred on ID14151 anim 0's segment 1 (`FUN_000a67c0`). The page takes no input during its intro, and the
titles' hold (table 0x156200) applies on the frame after the intro ends (read).

**Which stories are open** (read): a new game opens stories 0 and 1 (ID08353 entries 0–5 hold the conditions 0, 0,
78, 86, 94, 102), with story 1 marked new; save +0x6078 bit n opens story n and 0x1221 + n marks it new. Chapter n's
first win of its battle 3 opens story n + 1. A story's rank (read from the code, 2026-12-09): `FUN_000c3f74(ch, b,
r)` stores battle b's rank r, clears the later ones and sets the progress to b + 1; when the chapter is 0 or the
progress passes 3 the best rank becomes the higher of it and `FUN_000c4074`. That gives 5 for chapter 0, battle 0's
rank while the progress is under 4, and otherwise the sum of 4 · (r − 1) for ranks 2–5 over the 4 battles / 4,
mapped ≤ 7 → 2, 8–11 → 3, 12–15 → 4, 16 → 5. `FUN_000c3f38` clears the 4 ranks and the progress (after page 24 and
page 0x10); the best rank stays. The "new" mark (0x1221 + n) clears only on はい in the start dialog of a story with
no progress (`FUN_00019474` → `FUN_000c6e98(n, 0)`); 続きから and 最初から leave it.

## Story movies

`exrom.cpk`, the second archive the game binds (`AMFS0001`; `AMFS0000` is `rom.cpk`), holds 55 movies: one before
and one after each of the 21 story and 4 extra battles, three for a chapter's end (chapters 1–3 share one), the
title's and movie 1 (table below). Each is a `.pmf` (H.264 Main profile, 480 × 272, 30000/1001 frames a second, in
an MPEG program stream; read with ffprobe, which finds no audio stream in movie 21, [formats.md](formats.md#file-types)) with
its sound as an `.adx` (stereo, 44,100 Hz, ffprobe), the file one ID
below it, or above it for 102–107. `FUN_0007a784(a, b, c)` starts a pair: the movie from the table at 0x151FB0
through the movie player `DAT_00175328` (`FUN_0000ffb8` with binder 1), the sound from the table at 0x1521F0 on
stream 0 of `DAT_00176540` (`FUN_00032d18`); both tables are s32 [12][4][3], −1 for none (read from the EBOOT). A
battle's phase 2 waits for its end; START skips it (`FUN_0007a8cc`). All read from the code; none checked live.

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
with OpenH264; `Playing` and `App::queue` in `engine/src/main.rs`), where the code above plays it; the placements are
read from the code, not checked live:

- the title's (0, 0, 0) before the title page, also when ✕ goes back from the main menu to the title;
- a story battle's (chapter + 1, battle, 0) before its match: from the story list, from the title's はじめから (the
  tutorial, movie 21) and from the list after a battle (the next battle, or the same again on 再戦する);
- after a won story match, on Z: the battle's after-movie (chapter + 1, battle, 1), then column 2 of the same row
  (only battle 3's row has one: the chapter's end), then the list after the battle. Movie 1 (row 11, 0, 0) is not
  played.

Enter (START) skips the movie playing, at once (the game fades the title's out over 0.2 s, not done). A movie's sound
takes the BGM's stream, which stops at once (`FUN_0007a784`), and START stops it (`FUN_0007a8cc`); other sounds play
on, in the game (read) and in the engine. Movie 21's
1,152 decoded frames match ffmpeg's decode within 3 levels (test 79; ffmpeg needs `-fps_mode passthrough`, or it
repeats a frame); the engine's picture is not compared with the PSP's. `--movie A,B,C --out DIR` writes the movie of
row a, b, c to PNG files and its sound to a WAV ([engine.md](engine.md)).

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
0x12 (chapter 5's and extra 3's after movie 1). After 0x12 the game fades out and in, saves (`FUN_00097354`), fades
out and goes on (`FUN_00047df8`). The engine shows its own 勝利 / 敗北 instead.

- **Page 0xF** (`FUN_000a2bac`; files ID14137, ID14141, ID14139 and the chapter's file): the player's choice time
  (battle +0x80, frames in state 1, added up over the rounds; shown / 30 s, at most 5999), the award bits and the
  rank. Each step waits 31 updates: the awards (group 1 texts 270+, 割り込みに成功！ …) play in one by one with tone
  0x23; the time counts up over 30 frames with tone 0x24 on each seconds change; then the verdict (rank 2–5 or a
  loss, each its anim, navigator voice and tone 0x26–0x2A); then the stamp (ID14139, frames 0–75: 否 for a loss,
  else the rank, adding 2 / 3 / 5 / 10 to save +0x707C). ○ ends it with tone 1, or cuts a wait short.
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
  draw priority 0x11; the level moves 1 / 6 an update, and the caller waits for it to reach 1.

A match's end also plays BGM entry 0x1A after a win or 0x1B after a loss (`FUN_00041534`;
[audio-format.md](audio-format.md#how-the-game-plays-sound)).

Sequence 21 ("SEQ NEXT BATTLE", update `FUN_000170f8`; read): in a story (setup +0x20 = −1) it adds 1 to the battle
(+0x24), copies that battle's setup from the EBOOT and the decks, then starts sequence 5
([battle-flow.md](battle-flow.md#battle-setups)). The story list's はい sets the battle to −1 first, so the story's
first battle is battle 0. An extra battle (+0x20 set) reads its setup from the other table.

## In the engine

`engine/src/menu.rs` holds the page player (`menu::Play`, `menu::Anim`), the title page (`menu::Title`), the main
menu page (`menu::MainMenu`), the story list (`menu::StoryMenu`), the dialog (`menu::Dialog`: yes/no, or the list of
4 rows) and the button bar's layout (`menu::bar_layout`); the window code in `engine/src/main.rs` (`TitleScreen`,
`MainScreen`, `StoryScreen`, `After`, `dialog_draws`, `bar_draws`) draws them. The
window's start (`--menu`, or no option) opens the title first: Enter is START, ↑/↓ choose, Z is ○, Esc ends the
program. はじめから plays the tutorial's match (`--battle 0:0`; the game's sequence 24 goes straight to the tutorial
battle and then shows page 24's result, not there yet); つづきから and データインストール open the main menu (port-only: the game loads the
save first, and the engine has no saves). The title never goes to the logo when left alone. The main menu
(`menu::MainMenu`) plays the game's tables from the EBOOT: ←/→ choose, Z is ○, V is ✕, Esc ends the program.
シングルモード opens its column; ストーリーモード opens the story list, and フリー対戦モード goes to the engine's
start screen (port-only: character select is not there yet). The other items are refused (`not in the engine yet` is
printed). ✕ at the items asks タイトルに戻ります… in the yes/no dialog, and はい goes back to the title. The story
list: ←/→ choose, Z is ○, V is ✕, X is △ (refused: 暦語録選択 is not there yet). ○ asks "…を開始します。
よろしいですか？", and はい plays the story's first battle (`--battle n:0`; the game runs sequence 21 there). Once a
story's match is over, Z opens the list after a story battle over its last frame (`After`, `menu::Dialog::list`,
[above](#after-a-story-battle)): ↑/↓ choose, Z is ○, V is ✕ (on the first two rows the list opens again on row 0,
on the last two it asks as ○ does). 次へ plays the story's next battle (`--battle n:b+1`) and 再戦する the same battle again; 語録選択して… does the
same (port-only: the deck editor is not there yet). The last two rows ask first, then open the story list on that
story or the main menu. A win in the tutorial or in a chapter's last battle goes to the main menu. Esc during a
story's match goes back to the story list (port-only). The engine's 勝利 / 敗北 stands in for the game's result
screens. The list fades to black over 6 updates before the next sequence, as `FUN_00097270(0.2, 1)` does; the
game's fade back in, save and second fade are skipped (no saves). The dialog (`menu::Dialog`,
`dialog_draws`): ↑/↓ choose, Z is ○, V is ✕; its texts fade with their anchors, and it plays tone 3 when it finishes
opening (test 84). The stories open as in a new game,
the tutorial and ひたぎクラブ, the second marked new, and a chapter's first win of its battle 3 opens the next, marked
new (`menu::Progress`; shortcut: kept in memory for the session, as the engine has no saves). The cursor skips the
closed stories. The engine clears a story's new mark when the story is started from はい, as the game does; no
story has a rank stamp. Every page plays its `es_s_sys` tones, the same ids the game played in test 84, and the main
menu and the story list play BGM entry 1. The main menu and the story list draw the button
bar, its labels as wide as their advances. Centred texts (the descriptions, the dialog's) follow the code's rule
(`text_block`, [font-format.md](font-format.md#drawing)); test 84 compared them with captures. The main
menu's "new" marks and scrolling skyline, the wallpaper, the first-visit dialogs, the navigator's voices and the
dialog's voice 0x3A are not drawn or played.

The engine steps the pages 30 times a second, as the game's menus run. A held arrow repeats on frames 6, 9, 12…
after its press, timed by the clock, as the game's cursor stepped in test 84 (not in the match's card choice:
whether the game's repeats is not yet known).
The engine acts on a key when it comes, without the game's 2-frame delay. The title's flash and the story list's
titles' hold follow the timing read above.

Checked in a window (tests 74–76 and 84), for what is drawn: test 74 matched the title's "press START button" screen
within about 1 level, the idle main menu within 2–3 and the opened シングルモード within 2–5. Test 75 matched the idle
story list on the tutorial within about 2 levels above the band, its description and skyline within a few pixels, and
both bars' labels and icons within about a pixel. Test 76 matched the story's dialog over the list within about 4
levels over the box and ran the flows (the quit dialog's いいえ, the story's ✕ and はい) as read. Test 84 compared
more screens, the tones and arrow repeat directly against the running game: the title with each choice within 1.0–1.2
levels (mean), all 8 main menu items within 4.4–7.1 (the differences are the game's "new" marks and scrolling skyline
in rows 160–240), the story list within 2.6, and the dialogs (the story dialog on いいえ and はい, and the main menu's
quit dialog) within 3.1–4.4 (each differing in an unidentified 8-pixel band at rows 104 or 144); the tones matched,
and a held arrow stepped on frames 0, 6, 9, 12…. Not compared: the animations in motion (opening, closing, moving,
leaving) and the other stories' captures.
