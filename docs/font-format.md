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

- **Size** (fitted to a game frame; not yet found in the code): the game draws text at size / 24 of the font's
  pixels. The subtitle (size 20) fits a game frame at a scale of 0.83 (see [testing.md](testing.md), test 31).
- **Subtitle** ([battle-screen.md](battle-screen.md)): centred on x 240. The line box's bottom is at y 268, so the
  baseline is at 268 − 20 + 18.0 × 0.83 = 263. The text is white with a black outline. The engine draws the
  outline one font pixel wide; its exact width in the game is not yet known. The game types the text out one
  character at a time; the engine shows it whole from the scene's start. The engine skips characters the font lacks.
- **Vertical text** (the hand's card text) is not yet drawn. The font has no vertical forms (U+FE10–FE19 are
  missing), so how the game sets "……" and other punctuation upright is not yet known.

The table and glyph layout follows PPSSPP's PGF reader (`Core/Font/PGF.cpp`), checked against this file. The
engine's reader is written from that description.
