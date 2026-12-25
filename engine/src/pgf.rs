// SPDX-License-Identifier: MPL-2.0
//! PSP PGF fonts (docs/font-format.md): the game's text font `rom/font/ESC_HGPMB.pgf`. A header, metric tables,
//! a bit-packed character map and glyph pointers, then each glyph's metrics and its 4-bit bitmap, run-length coded.

use crate::formats::i32_at;

/// Reads `n` bits (up to 32) at bit `pos`, least significant first.
fn bits(d: &[u8], pos: usize, n: u32) -> u32 {
    let mut b = [0u8; 8];
    let start = (pos / 8).min(d.len());
    let end = (start + 8).min(d.len());
    b[..end - start].copy_from_slice(&d[start..end]);
    ((u64::from_le_bytes(b) >> (pos % 8)) & ((1u64 << n) - 1)) as u32
}

pub struct Font {
    d: Vec<u8>,
    first: u32,
    map_len: usize,
    map_bpe: u32,
    ptr_len: usize,
    ptr_bpe: u32,
    map: usize,
    ptrs: usize,
    glyphs: usize,
    /// metric tables (dimension, x adjust, y adjust, advance): pairs (horizontal, vertical) in 1/64 pixel
    tables: [Vec<[i32; 2]>; 4],
    /// the ascender, 1/64 pixel
    pub ascender: i32,
}

/// One glyph: its bitmap (w × h coverage, 0..=15), where it sits against the pen (left, top above the
/// baseline) and how far the pen moves, horizontally, in 1/64 pixel. In vertical text the bitmap's left edge is
/// `vx` (1/64 pixel) from the column's centre and the pen moves down `advance_v`.
pub struct Glyph {
    pub w: usize,
    pub h: usize,
    pub left: i32,
    pub top: i32,
    pub advance: i32,
    pub vx: i32,
    pub advance_v: i32,
    pub pixels: Vec<u8>,
}

/// How the game sets a character in vertical text (FUN_000229d8 turns it, FUN_00024088 moves it): whether it turns
/// 90° clockwise about its cell's centre, and its shift right and down as shares of the cell's width and height.
fn vertical_form(c: char) -> (bool, f32, f32) {
    match c {
        '…' | '～' => (true, -0.35, 0.0),
        '―' => (true, -0.5, 0.0),
        'ー' => (true, -0.4, 0.0),
        '」' => (true, -0.2, 0.0),
        '(' | ')' | '（' | '）' | '「' | '『' | '』' => (true, 0.0, 0.0),
        '、' => (false, 0.3, 0.2),
        '。' => (false, 0.3, 0.1),
        'ぁ' => (false, 0.05, 0.0),
        'ぃ' => (false, 0.05, 0.1),
        'ぉ' => (false, 0.05, 0.05),
        'ぇ' | 'ゃ' | 'ャ' => (false, 0.1, 0.05),
        'っ' | 'ェ' | 'ュ' => (false, 0.1, 0.15),
        'ぅ' | 'ゅ' | 'ょ' | 'ゎ' | 'ァ' | 'ィ' | 'ゥ' | 'ォ' | 'ッ' | 'ョ' | 'ヮ' | 'ヶ' => {
            (false, 0.1, 0.1)
        }
        '一' => (false, 0.0, 0.4),
        '天' => (false, 0.0, 0.1),
        '口' => (false, 0.02, 0.1),
        '二' | '八' | '凡' => (false, 0.0, 0.05),
        _ => (false, 0.0, 0.0),
    }
}

/// White text, its cover as alpha, as RGBA (the outline is drawn on screen: `Hud::text`).
fn white(cover: &[u8]) -> Vec<u8> {
    cover.iter().flat_map(|&c| [255, 255, 255, c]).collect()
}

impl Font {
    pub fn parse(d: Vec<u8>) -> Font {
        assert_eq!(&d[4..8], b"PGF0", "not a PGF font");
        let header = u16::from_le_bytes([d[2], d[3]]) as usize;
        assert_eq!(i32_at(&d, 8), 2, "only PGF revision 2 is read");
        let field = |o: usize| i32_at(&d, o) as usize;
        let (map_len, ptr_len) = (field(0x10), field(0x14));
        let (map_bpe, ptr_bpe) = (field(0x18) as u32, field(0x1C) as u32);
        let first = u16::from_le_bytes([d[0xB6], d[0xB7]]) as u32;
        let (shadow_len, shadow_bpe) = (field(0x16C), field(0x170));
        // the four metric tables follow the header: u8 lengths at 0x102..0x105
        let mut o = header;
        let tables = std::array::from_fn(|k| {
            let n = d[0x102 + k] as usize;
            let t = (0..n)
                .map(|i| [i32_at(&d, o + 8 * i), i32_at(&d, o + 8 * i + 4)])
                .collect();
            o += 8 * n;
            t
        });
        // bit tables are padded to whole 32-bit words
        let words = |n: usize, bpe: usize| (n * bpe).div_ceil(32) * 4;
        o += words(shadow_len, shadow_bpe);
        let map = o;
        o += words(map_len, map_bpe as usize);
        let ptrs = o;
        o += words(ptr_len, ptr_bpe as usize);
        assert!(o <= d.len(), "PGF tables past the file's end");
        Font {
            ascender: i32_at(&d, 0xD4),
            first,
            map_len,
            map_bpe,
            ptr_len,
            ptr_bpe,
            map,
            ptrs,
            glyphs: o,
            tables,
            d,
        }
    }

    pub fn glyph(&self, c: char) -> Option<Glyph> {
        let i = (c as u32).checked_sub(self.first)? as usize;
        if i >= self.map_len {
            return None;
        }
        let g = bits(&self.d[self.map..], i * self.map_bpe as usize, self.map_bpe) as usize;
        if g >= self.ptr_len {
            return None;
        }
        let d = &self.d[self.glyphs..];
        // glyph pointers count 32-bit words; skip the glyph's 14-bit size
        let ptr = bits(
            &self.d[self.ptrs..],
            g * self.ptr_bpe as usize,
            self.ptr_bpe,
        ) as usize;
        let mut p = ptr * 32 + 14;
        let take = |p: &mut usize, n: u32| {
            let v = bits(d, *p, n);
            *p += n as usize;
            v
        };
        let signed7 = |v: u32| if v >= 64 { v as i32 - 128 } else { v as i32 };
        let (w, h) = (take(&mut p, 7) as usize, take(&mut p, 7) as usize);
        let (left, top) = (signed7(take(&mut p, 7)), signed7(take(&mut p, 7)));
        let flags = take(&mut p, 6);
        // shadow flags and shadow id
        take(&mut p, 2 + 2 + 3 + 9);
        // each metric is an 8-bit table index when its flag is set, else two 32-bit values
        let metric = |p: &mut usize, flag: u32, k: usize| {
            if flags & flag != 0 {
                let i = take(p, 8) as usize;
                self.tables[k].get(i).copied().unwrap_or_default()
            } else {
                [take(p, 32) as i32, take(p, 32) as i32]
            }
        };
        let _dimension = metric(&mut p, 4, 0);
        // pairs (horizontal, vertical)
        let x_adjust = metric(&mut p, 8, 1);
        let _y_adjust = metric(&mut p, 16, 2);
        let advance = metric(&mut p, 32, 3);
        // nibble run-length: n < 8 repeats the next nibble n + 1 times; n ≥ 8 gives 16 − n literal nibbles
        let mut px = Vec::with_capacity(w * h);
        while px.len() < w * h && p + 8 < d.len() * 8 {
            let n = take(&mut p, 4);
            if n < 8 {
                let v = take(&mut p, 4) as u8;
                px.extend(std::iter::repeat_n(v, n as usize + 1));
            } else {
                for _ in 0..16 - n {
                    px.push(take(&mut p, 4) as u8);
                }
            }
        }
        px.resize(w * h, 0);
        // flags & 3: 1 = rows, 2 = columns
        let pixels = if flags & 3 == 2 {
            (0..w * h).map(|k| px[(k % w) * h + k / w]).collect()
        } else {
            px
        };
        Some(Glyph {
            w,
            h,
            left,
            top,
            advance: advance[0],
            vx: x_adjust[1],
            advance_v: advance[1],
            pixels,
        })
    }

    /// What a text's draw scale divides its size by (FUN_0002d874 and its siblings: size / the text image's
    /// height, or a column's width): a line's image is 2 + the font's maximum glyph height high (header 0xFE,
    /// pad FUN_000e0358), 24 for this font; a column's is the maximum glyph width >> 6 wide (header 0xF4), 20.
    pub fn scale_box(&self, vertical: bool) -> f32 {
        if vertical {
            ((i32_at(&self.d, 0xF4) >> 6) as f32).max(1.0)
        } else {
            u16::from_le_bytes([self.d[0xFE], self.d[0xFF]]) as f32 + 2.0
        }
    }

    /// The pen's advance over a line of text, in the font's pixels (characters the font lacks are skipped).
    pub fn advance(&self, text: &str) -> f32 {
        text.chars()
            .filter_map(|c| self.glyph(c))
            .map(|g| g.advance as f32 / 64.0)
            .sum()
    }

    /// A line of text in white, at the font's own size: RGBA pixels, width, height, and the
    /// baseline's row. Characters the font lacks are skipped.
    pub fn line(&self, text: &str) -> (Vec<u8>, usize, usize, usize) {
        let glyphs: Vec<Glyph> = text.chars().filter_map(|c| self.glyph(c)).collect();
        let pad = 2;
        let base = (self.ascender as usize).div_ceil(64) + pad;
        let (mut pen, mut right, mut bottom) = (pad as i32 * 64, 0, base);
        let mut placed = vec![];
        for g in &glyphs {
            let x = pen / 64 + g.left;
            let y = base as i32 - g.top;
            placed.push((x, y));
            right = right.max(x + g.w as i32);
            bottom = bottom.max((y + g.h as i32).max(0) as usize);
            pen += g.advance;
        }
        let (w, h) = ((right.max(0) as usize + pad).max(1), bottom + pad);
        let mut cover = vec![0u8; w * h];
        for (g, &(x, y)) in glyphs.iter().zip(&placed) {
            for (k, &v) in g.pixels.iter().enumerate() {
                let (px, py) = (x + (k % g.w) as i32, y + (k / g.w) as i32);
                if px >= 0 && py >= 0 && (px as usize) < w && (py as usize) < h {
                    let c = &mut cover[py as usize * w + px as usize];
                    *c = (*c).max(v * 17);
                }
            }
        }
        let rgba = white(&cover);
        (rgba, w, h, base)
    }

    /// Vertical text, top to bottom, as the game sets it (FUN_000e09d0, FUN_00024088): each character in a cell one
    /// em wide and its vertical advance high, its bitmap at the cell's top and `vx` from the centre line, then
    /// turned and moved by `vertical_form`. White: RGBA pixels, width, height, and where the
    /// centre line's top is in it. Characters the font lacks are skipped.
    pub fn column(&self, text: &str) -> (Vec<u8>, usize, usize, [usize; 2]) {
        // 1/64 point at 1/64 dpi: 12 pt at 128 dpi is 21.3 pixels
        let em = i32_at(&self.d, 0x24) as f32 / 64.0 * i32_at(&self.d, 0x2C) as f32 / 64.0 / 72.0;
        // (x, y, cover), the centre line at x 0, the first cell's top at y 0
        let mut dots = vec![];
        let mut pen = 0.0;
        for c in text.chars() {
            let Some(g) = self.glyph(c) else { continue };
            let ch = g.advance_v as f32 / 64.0;
            let (turn, sx, sy) = vertical_form(c);
            let cy = pen + ch / 2.0;
            for (k, &v) in g.pixels.iter().enumerate() {
                let x = g.vx as f32 / 64.0 + (k % g.w) as f32 + 0.5;
                let y = pen + (k / g.w) as f32 + 0.5;
                // clockwise on screen (y down): right turns to down
                let (x, y) = if turn { (cy - y, cy + x) } else { (x, y) };
                dots.push((x + sx * em, y + sy * ch, v * 17));
            }
            pen += ch;
        }
        let pad = 2;
        let lo = |f: fn(&(f32, f32, u8)) -> f32| {
            dots.iter().map(f).fold(0.0f32, f32::min).floor() as i32 - pad
        };
        let hi = |f: fn(&(f32, f32, u8)) -> f32| {
            dots.iter().map(f).fold(0.0f32, f32::max).ceil() as i32 + pad
        };
        let (x0, y0) = (lo(|d| d.0), lo(|d| d.1));
        let (w, h) = ((hi(|d| d.0) - x0) as usize, (hi(|d| d.1) - y0) as usize);
        let mut cover = vec![0u8; w * h];
        for &(x, y, v) in &dots {
            let (px, py) = (
                (x.floor() as i32 - x0) as usize,
                (y.floor() as i32 - y0) as usize,
            );
            let c = &mut cover[py * w + px];
            *c = (*c).max(v);
        }
        (white(&cover), w, h, [-x0 as usize, -y0 as usize])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Bit fields straddle bytes and words, least significant bit first.
    #[test]
    fn bit_fields() {
        let d = [0b1011_0100, 0b0000_0011, 0xFF, 0x01];
        assert_eq!(bits(&d, 2, 3), 0b101);
        assert_eq!(bits(&d, 6, 4), 0b1110);
        assert_eq!(bits(&d, 16, 9), 0x1FF);
        assert_eq!(bits(&d, 30, 8), 0);
    }
}
