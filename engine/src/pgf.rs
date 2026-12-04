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
/// baseline) and how far the pen moves, horizontally, in 1/64 pixel.
pub struct Glyph {
    pub w: usize,
    pub h: usize,
    pub left: i32,
    pub top: i32,
    pub advance: i32,
    pub pixels: Vec<u8>,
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
        let _x_adjust = metric(&mut p, 8, 1);
        let _y_adjust = metric(&mut p, 16, 2);
        let advance = metric(&mut p, 32, 3)[0];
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
            advance,
            pixels,
        })
    }

    /// A line of text in white with a black outline, at the font's own size: RGBA pixels, width, height, and the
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
        // the outline: each pixel's strongest cover within one pixel, drawn black under the white text
        let mut rgba = vec![0u8; w * h * 4];
        for y in 0..h {
            for x in 0..w {
                let mut edge = 0u8;
                for (dx, dy) in [(-1i32, 0i32), (1, 0), (0, -1), (0, 1), (0, 0)] {
                    let (nx, ny) = (x as i32 + dx, y as i32 + dy);
                    if nx >= 0 && ny >= 0 && (nx as usize) < w && (ny as usize) < h {
                        edge = edge.max(cover[ny as usize * w + nx as usize]);
                    }
                }
                let c = cover[y * w + x];
                rgba[(y * w + x) * 4..][..4].copy_from_slice(&[c, c, c, edge]);
            }
        }
        (rgba, w, h, base)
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
