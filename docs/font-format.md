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

- **Size**: a text of size n is drawn at s = n / 24 of the font's pixels (`FUN_00021628`; read from the code). The
  subtitle (size 20) fits a game frame at that scale, 0.83 (see [testing.md](testing.md), test 31). The card text
  (size 13) fits 0.65, 13 / 20 ([vertical text](#vertical-text)), so where its scale comes from is not yet known.
- **Centred texts** (anchors 2 / 2, `FUN_00021628`; read from the code): the menus' descriptions, the story list's
  and the dialog's texts. Rows are left-aligned in a block n · (size + 2) high for n rows, as wide as its widest
  row and centred on the anchor; row k's top is k · (size + 2 + 8s) below the block's. A row's width is the sum of
  its glyphs' advances × s. The button bar's labels take the same width, with no pad; the bar's + 2 is the gap to
  the icon ([menus.md](menus.md#the-button-bar)). The engine places them so since test 81 (`text_block` in
  `main.rs`); test 84 compared the main menu, story list and dialogs with game captures.
- **Outline**: the text drawn in black one screen pixel left, right, up and down of it, blended under the white
  text (read from the code). The engine draws it so since test 81 (`Hud::text`); not compared with a game frame.
- **Subtitle** ([battle-screen.md](battle-screen.md)): centred on x 240. The line box's bottom is at y 268, so the
  baseline is at 268 − 20 + 18.0 × 0.83 = 263. The text is white with the black outline above. The text is not
  typed out: it shows in pages of two rows, each page whole, its rows stacked up from the line box's bottom, 26
  pixels apart (fitted, test 33; the page timing is in [battle-screen.md](battle-screen.md#other-widgets-read)).
  The centred texts' rule would give 28.7 at size 20; whether the subtitle goes through `FUN_00021628` is not yet
  known.
  The engine skips characters the font lacks.
- **Vertical text** (the hand's card text; see below).

## Vertical text

A text object made with the vertical flag (`FUN_00022320`'s last argument; the hand's card texts pass 1) is set in
one column, top to bottom. The font has no vertical forms (U+FE10–FE19 are missing); the game turns and moves some
characters itself.

- **Cells** (`FUN_000e09d0`, the glyph placer's vertical branch): each character's cell is one em wide (21.3 font
  pixels: 12 pt at 128 dpi) and its vertical advance high. The bitmap's top is the cell's top; its left edge is the
  vertical x bearing from the column's centre line. The metrics are the second (vertical) value of the x adjust and
  advance pairs. For example, お advances 1255 / 64 = 19.6 pixels down, 前 21.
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

- **Size** (fitted): the card text is size 13 (`FUN_00021828`), but a game frame fits 0.65 of the font's pixels
  (13 / 20), not 13 / 24 as `FUN_00021628`'s rule gives (see [testing.md](testing.md), test 32). Where the card
  text's scale comes from is not yet known.

`Font::column` in `engine/src/pgf.rs` sets a column this way. A hand card's text is set in one column whatever its
line breaks: `FUN_00074740` sets the text object's +0x450, and in that mode `FUN_00022320` drops every line break
(and `<…>` tags when +0x3B4 is set), and from 14 characters keeps the first 13 and adds "…" (23 for horizontal
text) (read from the code, 2026-12-09). The engine drops line breaks and cuts at 13 + "…" (`hud::card_column`; `<…>`
tags are not stripped, and none is known in a card's text); not compared with a card that has a line break in a game
frame. The general vertical layout (`FUN_00024088`; read from the code) sets columns right to left, each the glyph
size T wide, T + gap + 8 · T / cell apart (gap 2 by default).

The table and glyph layout follows PPSSPP's PGF reader (`Core/Font/PGF.cpp`), checked against this file. The
engine's reader is written from that description.
