# The text font (`ESC_HGPMB.pgf`)

The game draws its text (subtitles, card text, menus) with one font: `PSP_GAME/USRDIR/rom/font/ESC_HGPMB.pgf`,
outside the CPK archives. It is a PSP **PGF** font, "HGPMinchoB", revision 2, 1,782 glyphs from U+0020 to U+FFE5,
at 4 bits per pixel. `FUN_0000162c` (module address, base 0x08804000) opens it through the PSP's font library
(`libfont.prx`). The engine reads it with `engine/src/pgf.rs`.

## Layout

All values are little-endian. Offsets are from the start of the file.

| Offset | Size | Field |
|---|---|---|
| 0x02 | u16 | header size (0x188) |
| 0x04 | 4 | `PGF0` |
| 0x08 | s32 | revision (2) |
| 0x10 / 0x14 | s32 | character map length (65,478), glyph pointer count (1,782) |
| 0x18 / 0x1C | s32 | bits per entry of the character map (11) and the glyph pointers (17) |
| 0x22 | u8 | bits per pixel (4) |
| 0x24 / 0x28 | s32 | size, horizontal and vertical, in 1/64 point (768 = 12 pt) |
| 0x2C / 0x30 | s32 | resolution in 1/64 dpi (8192 = 128 dpi) |
| 0x35 / 0x75 | 64 each | font name, style name |
| 0xB6 / 0xB8 | u16 | first and last character code (0x20, 0xFFE5) |
| 0xD4 | s32 | ascender, 1/64 pixel (1155 = 18.0) |
| 0xD8 | s32 | descender (−189) |
| 0x102–0x105 | u8 × 4 | lengths of the four metric tables (dimension, x adjust, y adjust, advance) |
| 0x16C / 0x170 | s32 | shadow map length (0) and bits per entry |

Then, in order:

1. The four metric tables: each entry is two s32, horizontal then vertical, in 1/64 pixel.
2. The shadow map (empty here).
3. The character map: one entry per code from the first code, each `bits per entry` wide, packed least
   significant bit first into 32-bit words. An entry is a glyph number; one at or past the glyph count means no
   glyph.
4. The glyph pointers, packed the same way: a glyph's offset into the glyph data in 32-bit words.
5. The glyph data.

Each packed table is padded to a whole number of 32-bit words.

## Glyphs

A glyph is a bit stream (least significant bit first) at its pointer × 32 bits:

| Bits | Field |
|---|---|
| 14 | size (not read by the engine) |
| 7, 7 | bitmap width, height |
| 7, 7 | left, top: the bitmap's place against the pen (top is above the baseline); signed: a value of 64 or more stands for the value − 128 |
| 6 | flags: & 3 is 1 for a bitmap in rows, 2 for one in columns; bits 4, 8, 0x10 and 0x20 mean the dimension, x adjust, y adjust and advance come from a table |
| 2, 2, 3, 9 | shadow flags and shadow id |
| 8 or 64 each | dimension, x adjust, y adjust, advance: an 8-bit table index if the flag is set, else two s32 |
| … | the bitmap |

The bitmap is width × height 4-bit values, run-length coded in nibbles: a nibble n under 8 repeats the next nibble
n + 1 times; n of 8 or more is followed by 16 − n literal nibbles.

For example, こ is 16 × 16 with an advance of 1013 / 64 = 15.8 pixels, and 大 is 21 × 20 with an advance of 21 pixels.

## Drawing

- **Size** (read from the code, 2026-12-10): each run of text (part or all of a row in a horizontal text, one character
  in a vertical one) is drawn by the font library into an image of its own (`FUN_000e01a8`, `FUN_000e0e78`, the texture
  `FUN_000e9394`: width at +0x10, height at +0x12). A text of size n draws that image at n / its height (horizontal) or
  n / its width (vertical) (`FUN_00023d88`, `FUN_0002d874`, `FUN_0002d998`, `FUN_0002da88`, `FUN_0002dc70`). The image's
  height is 2 + the font's largest glyph height, and a vertical image's width is the font's largest glyph width in 1/64
  pixel, shifted down by 6. The font library's font info (kept at +0x10 of the game's font slot, `FUN_0014BBA0`) gives
  both; from this file's header they are 22 (u16 at 0xFE) and 1339 (s32 at 0xF4). So:

  | Text | Scale |
  |---|---|
  | horizontal (menus, subtitle) | n / (22 + 2) = n / 24 |
  | vertical (the card text) | n / (1339 >> 6) = n / 20 |

  Both match game frames: the subtitle (size 20) at 0.83 (test 31), the card text (size 13) at 0.65 (test 32).
  Which header fields the font library puts in those two info fields is taken from the library's info layout,
  not read in the game's code; the live info confirms it: RAM 0x08A03E88 held 1339 in word +0 and 22 in halfword
  +0x52, the header's 0xF4 and 0xFE (test 86). The engine reads the scale from the font's header this way.
- **Centred texts** (anchors 2 / 2, `FUN_00021628`; read from the code): the menus' descriptions, the story list's and
  the dialog's texts. Rows are left-aligned in a block n · (size + 2) high for n rows, as wide as its widest row and
  centred on the anchor; row k's top is k · (size + 2 + 8s) below the block's. `FUN_00024088` steps a row by its height,
  the text's gap (2.0, set by `FUN_00022050`) and 8 × its scale, when the text's +0x6C is set and +0x70 clear, as they
  are by default (read from the code, 2026-12-10). A row's width is the sum of its glyphs' advances × s. The button
  bar's labels take the same width, with no pad; the bar's + 2 is the gap to the icon
  ([menus.md](menus.md#the-button-bar)). The engine places them so since test 81 (`text_block` in `main.rs`); test 84
  compared the main menu, story list and dialogs with game captures.

  Test 102 measured four texts in the game to a quarter of a pixel: the main menu's description, its button bar, the
  list after a battle and the doughnut count. The engine had drawn its rows about 2 pixels too high. The gap of 2 lies
  above each row, so the first row's line box starts 2 pixels below the block's top. The engine now follows this and
  puts each baseline on a whole pixel (`Hud::text`). All four texts then lie within 0.25 pixels of the game's in height
  and 0.75 pixels in x.
- **Outline**: the text drawn in black one screen pixel left, right, up and down of it, blended under the white
  text (read from the code). The engine draws it so since test 81 (`Hud::text`). Compared by eye at 6× zoom (test
  92: KYM line 211 over a bright window in the game against the engine's tutorial frame 140, TUB line 45), both draw
  a dark ring one pixel wide around white glyphs. The outline's darkness (pixel level) was not measured. The texts of
  the main menu, the story list, the dialogs and the button bar have no outline, in the game and in the engine
  ([menus.md](menus.md#the-menu-manager-and-its-pages)). The hand's card texts have none either (seen in the game's
  frames, test 102). Until test 102 the engine drew one there, which darkened the card under a fading text. The award
  lines on the result page 0xF do have one (`FUN_000a3558` sets its colour, black; read from the code).
- **Subtitle** ([battle-screen.md](battle-screen.md)): a block centred on x 240. The line box's bottom is at y 268, so
  the last row's baseline is at 268 − 20 + 18.0 × 0.83 = 263. The text is white with the black outline above. The text
  is not typed out: it shows in pages of two rows, each page whole (the page timing is in
  [battle-screen.md](battle-screen.md#other-widgets-read)). It is a text object of the same kind as the centred texts
  (`FUN_0006d5f8`: block anchor 2, bottom anchor 1, rows left-aligned by default; read from the code, 2026-12-10).
  `FUN_00021628` draws it and `FUN_00024088` lays out its rows 28.7 pixels apart at size 20, left-aligned in a block
  centred on x 240, with the last row's top 22 pixels above y 268 (read from the code, 2026-12-10). Game frames confirm
  this layout: two rows sit 29 pixels apart and share their left edge (test 92). Test 33's fit, 26 pixels apart and
  centred, was wrong. The subtitle does not appear until the font has rendered the page (`FUN_00021628` waits on
  `FUN_00021ee8` → `FUN_0002d804`, read from the code). `FUN_00021ee8` checks each run in the page's run list (text
  object +0x14 to +0x18 for page 0). `FUN_0002d804` follows the run's +0x10 to an object whose +0x14 holds a list, and
  reports the run ready once every entry of that list is non-zero. Each entry points to an object with a width at +0x10
  and a height at +0x12, which `FUN_0002d874` and `FUN_0002d998` read to size the run (read from the code, test 95).
  How long the font takes is under [The font's pace](#the-fonts-pace). A row can hold several runs: each row in the
  page's row list (text object +0x20 to +0x24 for page 0) gives how many runs it takes (`FUN_00023d88`). Test 92 had
  counted 8–14 frames, from captures about 6 frames apart. Since test 92, the engine uses this row layout. Since test 99
  it shows the subtitle from a frame fitted to the logged ones (`hud::subtitle_shows`, a shortcut). The engine skips
  characters the font lacks.
- **Where a row splits into runs** (`FUN_000229d8`; read from the code). A run ends at a line break and at each
  character `FUN_000226bc` picks, and that character is a run of its own. With the object's +0x74 at 0 (horizontal
  text) it picks these 52: `（）！：目・中当内口自囘日～｜＋－×÷＝＜＞￥＄％＃＆＊§Ω印円凹画回巨区向甲山旨申占叩同肉白匹冒由呂■`.
  With +0x74 at 1 (vertical text) it picks 41, listed under [Vertical text](#vertical-text). **Checked** (test 99): the
  rule gives the run counts logged for KYM lines 151 (2), 150 (4) and 152 (9). The engine counts runs the same way
  (`hud::subtitle_shows`).
- **Vertical text** (the hand's card text; see below).

## The font's pace

A text shows only once the font has drawn all of it. How long that takes is read from the code (test 101). The rule
below gives the frames that earlier tests had measured.

- A text is drawn as a set of **runs**. A row is one run, but it is cut at certain characters, such as （, ） and ！, and
  each of these is a run of its own (`FUN_000229d8`, [Drawing](#drawing)).
- All texts share one queue of runs, first in, first out (`FUN_0002d65c` → `FUN_000e01a8`; head at 0x200AEC, tail at
  0x200AF0).
- The main thread works on the queue once an update (`FUN_000dfaec` → `FUN_000e0e78` → `FUN_000e09d0`). It draws at most
  5 characters an update (the byte at 0x1FFE75; it was 5 in the running game).
- When a run comes to the front of the queue it is only set up, and that ends the update's work.
- The font keeps only the characters' measures (128 of them), not the drawn text. So the same text takes as long again
  when it is drawn again.

A text of m runs, with n₁ … nₘ characters, that finds the queue empty is ready after

k = 1 + (⌊n₁ / 5⌋ + 1) + … + (⌊nₘ₋₁ / 5⌋ + 1) + ⌈nₘ / 5⌉ updates.

The first 1 is the set-up of the first run. The + 1 in each bracket covers the set-up of the next run.

A battle's subtitle first shows on scene frame k − 1. A dialog first shows k + 1 updates after the press that opens it.

| Text | Characters in each run | By the rule | Measured |
|---|---|---:|---:|
| subtitle TUB 45 | 12 | frame 3 | 3 (test 99) |
| subtitle TUB 52 | 18 | frame 4 | 4 (test 99) |
| subtitle KYM 151 | 16, 1 | frame 5 | 5 (test 99) |
| subtitle KYM 150 | 22, 6, 1, 1 | frame 9 | 9 (test 99) |
| subtitle KYM 152 | 9, 1, 1, 1, 8, 1, 2, 23, 1 | frame 15 | 15 (test 99) |
| the main menu's quit dialog | 10, 8, 1, 19, 1, 2, 3 | 15 updates | 15 (test 93) |
| the story list's 続きから dialog | 7, 7 | 6 updates | 6 (test 93) |

One subtitle came on frame 20 (test 99, the first card of round 2), because the queue was not empty. A round's set-up
first queues the hand's 34 card texts: the deck's 30 cards and four "……" for empty slots
([battle-screen.md](battle-screen.md#hand-cards-id13711)). They alone take 130 updates. By the rule, the subtitle was
ready 134 updates after the round's set-up, as in the log.

The two lists that open after a story battle take 5 updates more than the rule gives. Why is not yet known
([menus.md](menus.md#the-dialog-box-page-22)).

The engine does not use the rule yet. It has two older fits. `hud::subtitle_shows` gives the same frames for the
subtitles in the table. `menu::dialog_shows` is 1 update short for the 続きから dialog.

## Vertical text

A text object made with the vertical flag (`FUN_00022320`'s last argument; the hand's card texts pass 1) is set in
one column, top to bottom. The font has no vertical forms (U+FE10–FE19 are missing); the game turns and moves some
characters itself.

- **Cells** (`FUN_000e09d0`, the glyph placer's vertical branch): each character's cell is one em wide (21.3 font
  pixels: 12 pt at 128 dpi) and its vertical advance high. The bitmap's top is the cell's top; its left edge is the
  vertical x bearing from the column's centre line. The metrics are the second (vertical) value of the x adjust and
  advance pairs. For example, お advances 1255 / 64 = 19.6 pixels down, 前 21.
- **Characters with a run of their own** (`FUN_000226bc` with +0x74 = 1; read from the code):
  `()、ー「」―…『』（）～ぁぃぅぇぉっゃゅょゎァィゥェォッャュョヮヶ一口天二八凡。`
- **Turned characters** (`FUN_000226bc`, `FUN_000229d8`): `( ) （ ） 「 」 『 』 … ― ー ～` turn 90° clockwise about
  their cell's centre. "…" thus becomes three dots down the column.
- **Shifts** (`FUN_00024088`), as shares of the cell's width (right) and height (down):

  | Characters | Right | Down |
  |---|---|---|
  | … ～ | −0.35 | 0 |
  | ― | −0.5 | 0 |
  | ー | −0.4 | 0 |
  | 」 | −0.2 | 0 |
  | 、 | 0.3 | 0.2 |
  | 。 | 0.3 | 0.1 |
  | ぁ | 0.05 | 0 |
  | ぃ | 0.05 | 0.1 |
  | ぉ | 0.05 | 0.05 |
  | ぇ ゃ ャ | 0.1 | 0.05 |
  | っ ェ ュ | 0.1 | 0.15 |
  | ぅ ゅ ょ ゎ ァ ィ ゥ ォ ッ ョ ヮ ヶ | 0.1 | 0.1 |
  | 一 | 0 | 0.4 |
  | 天 | 0 | 0.1 |
  | 口 | 0.02 | 0.1 |
  | 二 八 凡 | 0 | 0.05 |

  Some of these come from jump tables that the decompiler does not follow, at module addresses 0x14F890,
  0x14F8E0, 0x14F958, 0x14F9F0, 0x14FA48 and 0x14FA70 (base 0x08804000 at run time; EBOOT file offset =
  address + 0xC0).

- **Size**: the card text is size 13 (`FUN_00021828`, the hand's +0x12C = 13.0, `FUN_00074138`). A vertical
  character's image is 20 pixels wide, so it is drawn at 13 / 20 = 0.65 ([drawing](#drawing); read from the code,
  2026-12-10), which a game frame fits (test 32).

`Font::column` in `engine/src/pgf.rs` sets a column this way. Since test 102 `Hud::text` puts the left edge of the
column's cells and its top on whole pixels (measured on one card's text in the game). A hand card's text is set in one
column whatever its line breaks: `FUN_00074740` sets the text object's +0x450, and in that mode `FUN_00022320` drops
every line break (and `<…>` tags when +0x3B4 is set), and from 14 characters keeps the first 13 and adds "…" (23 for
horizontal text) (read from the code, 2026-12-09). The engine drops line breaks and cuts at 13 + "…"
(`hud::card_column`; `<…>` tags are not stripped, and none is known in a card's text). Live (test 92), the 15-character
card その手の期待はするだけ無駄だぞ showed its first 13 characters and "…". The card どうもしない　続けて kept its
full-width space as a gap (U+3000, glyph 107, read from the font file in test 92). A card with a line break and
under 14 characters has not been compared with a game frame. Of the 11 battle characters' card lines, only SNB
line 50 is such a card: 12 characters, in two rows of "………………" (read from the line files, test 96).
The general vertical layout (`FUN_00024088`; read from the code) sets columns right to left, each the glyph
size T wide, T + gap + 8 · T / cell apart (gap 2 by default).

The table and glyph layout follows PPSSPP's PGF reader (`Core/Font/PGF.cpp`), checked against this file. The
engine's reader is written from that description.
