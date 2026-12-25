// SPDX-License-Identifier: MPL-2.0
//! The story's movies: `.pmf` files in `exrom.cpk`. A PSMF file is a header ("PSMF", the stream's offset and size as
//! big-endian u32 at +8 and +0xC), then an MPEG-2 program stream whose one video stream (0xE0) is H.264; its sound is
//! the `.adx` beside it (docs/menus.md#story-movies). Decoded with OpenH264.

use std::collections::VecDeque;

/// The movies' frame rate, 30000/1001 (ffprobe).
pub const FPS: f64 = 30000.0 / 1001.0;

/// The H.264 stream (Annex B) of a `.pmf`: the payloads of its 0xE0 packets in order. None when it is no PSMF.
pub fn video(pmf: &[u8]) -> Option<Vec<u8>> {
    let be = |at: usize| Some(u32::from_be_bytes(pmf.get(at..at + 4)?.try_into().ok()?) as usize);
    if pmf.get(..4)? != b"PSMF" {
        return None;
    }
    let (mut i, end) = (be(8)?, (be(8)? + be(0xC)?).min(pmf.len()));
    let mut out = vec![];
    while i + 4 <= end {
        if pmf[i..i + 3] != [0, 0, 1] {
            // padding between packs
            i += 1;
            continue;
        }
        match pmf[i + 3] {
            // the pack header: 14 bytes and its stuffing (the low 3 bits of its last byte)
            0xBA => i += 14 + (*pmf.get(i + 13)? & 7) as usize,
            0xB9 => break,
            id => {
                let len = u16::from_be_bytes(pmf.get(i + 4..i + 6)?.try_into().ok()?) as usize;
                let body = pmf.get(i + 6..i + 6 + len)?;
                if id == 0xE0 {
                    // the MPEG-2 PES header: two flag bytes, then the length of its optional fields
                    out.extend_from_slice(body.get(3 + *body.get(2)? as usize..)?);
                }
                i += 6 + len;
            }
        }
    }
    Some(out)
}

/// A `.pmf`'s length in the scenes' frames (30 a second): its header's end time (+0x5C) less its start time (+0x56),
/// both big-endian u32 at 90 kHz.
pub fn length(pmf: &[u8]) -> Option<f64> {
    let be = |at: usize| Some(u32::from_be_bytes(pmf.get(at..at + 4)?.try_into().ok()?) as f64);
    Some((be(0x5C)? - be(0x56)?) / 3000.0)
}

/// A movie being decoded, one frame at a time.
pub struct Movie {
    es: Vec<u8>,
    /// the NAL units' (start, end) in `es`, and the next to decode
    nals: Vec<(usize, usize)>,
    next: usize,
    dec: openh264::decoder::Decoder,
    /// decoded frames not yet taken: width, height, RGBA
    ready: VecDeque<(u32, u32, Vec<u8>)>,
    /// the last frame taken's size
    pub width: u32,
    pub height: u32,
    /// frames taken so far, and whether the movie has ended
    taken: u32,
    pub ended: bool,
}

impl Movie {
    pub fn new(pmf: &[u8]) -> Option<Movie> {
        let es = video(pmf)?;
        let base = es.as_ptr() as usize;
        let nals = openh264::nal_units(&es)
            .map(|n| {
                (
                    n.as_ptr() as usize - base,
                    n.as_ptr() as usize - base + n.len(),
                )
            })
            .collect();
        Some(Movie {
            es,
            nals,
            next: 0,
            dec: openh264::decoder::Decoder::new().ok()?,
            ready: VecDeque::new(),
            width: 0,
            height: 0,
            taken: 0,
            ended: false,
        })
    }

    fn keep(ready: &mut VecDeque<(u32, u32, Vec<u8>)>, yuv: &openh264::decoder::DecodedYUV) {
        use openh264::formats::YUVSource;
        let (w, h) = yuv.dimensions();
        let mut rgba = vec![0; w * h * 4];
        yuv.write_rgba8(&mut rgba);
        ready.push_back((w as u32, h as u32, rgba));
    }

    /// The next frame (RGBA, `width` × `height`), or None at the movie's end. A NAL unit the decoder refuses is
    /// skipped, as OpenH264's own examples do.
    pub fn frame(&mut self) -> Option<Vec<u8>> {
        while self.ready.is_empty() && self.next <= self.nals.len() {
            if let Some(&(s, e)) = self.nals.get(self.next) {
                if let Ok(Some(yuv)) = self.dec.decode(&self.es[s..e]) {
                    Self::keep(&mut self.ready, &yuv);
                }
            } else if let Ok(rest) = self.dec.flush_remaining() {
                for yuv in &rest {
                    Self::keep(&mut self.ready, yuv);
                }
            }
            self.next += 1;
        }
        let (w, h, rgba) = self.ready.pop_front()?;
        (self.width, self.height) = (w, h);
        Some(rgba)
    }

    /// Decodes up to frame `n` (from 0): the last frame decoded on the way, None when it is already shown. `ended`
    /// is set once there is no frame `n`.
    pub fn up_to(&mut self, n: u32) -> Option<Vec<u8>> {
        let mut last = None;
        while !self.ended && self.taken <= n {
            match self.frame() {
                Some(f) => (last, self.taken) = (Some(f), self.taken + 1),
                None => self.ended = true,
            }
        }
        last
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A PSMF holding a pack header with 2 bytes of stuffing, a padding stream, and two video packets whose PES
    /// headers carry 5 and 0 bytes of optional fields.
    #[test]
    fn demux() {
        let mut f = b"PSMF0015".to_vec();
        f.extend(0x10u32.to_be_bytes());
        let mut ps = vec![0, 0, 1, 0xBA];
        ps.extend([0x44, 0, 4, 0, 4, 1, 1, 0x89, 0xC3, 0xFA]);
        ps.extend([0xFF, 0xFF]);
        ps.extend([0, 0, 1, 0xBE, 0, 2, 0xFF, 0xFF]);
        ps.extend([0, 0, 1, 0xE0, 0, 11, 0x81, 0x80, 5, 1, 2, 3, 4, 5, 0, 0, 1]);
        ps.extend([0, 0, 1, 0xE0, 0, 5, 0x81, 0, 0, 0x67, 0x42]);
        ps.extend([0, 0, 1, 0xB9]);
        f.extend((ps.len() as u32).to_be_bytes());
        f.extend(ps);
        assert_eq!(video(&f), Some(vec![0, 0, 1, 0x67, 0x42]));
        assert_eq!(video(b"RIFF0000"), None);
    }
}
