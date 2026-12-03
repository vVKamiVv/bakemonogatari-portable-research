//! Sound: CRI ADX streams (voices, BGM, stage ambience), the sound-effect banks (`es_s_<bank>.phd` + `.pbd`,
//! PS-ADPCM samples), a mixer and a WAV writer (docs/audio-format.md).

/// Decoded audio: interleaved 16-bit samples.
pub struct Pcm {
    pub rate: u32,
    pub channels: usize,
    pub samples: Vec<i16>,
    /// sample frame playback jumps back to at the end (looping BGM)
    pub loop_start: Option<usize>,
}

fn be16(d: &[u8], o: usize) -> u16 {
    u16::from_be_bytes([d[o], d[o + 1]])
}
fn be32(d: &[u8], o: usize) -> u32 {
    u32::from_be_bytes([d[o], d[o + 1], d[o + 2], d[o + 3]])
}
fn le32(d: &[u8], o: usize) -> Option<u32> {
    Some(u32::from_le_bytes(d.get(o..o + 4)?.try_into().ok()?))
}

/// CRI ADX, encoding 3 (every file of the game): 18-byte frames per channel, a big-endian scale then 32 signed
/// 4-bit deltas (high nibble first), predicted from the last two samples with coefficients from the high-pass
/// frequency. A version-4 header with room for it holds the loop at +0x24: {flag, start sample, start byte, end
/// sample, end byte}; every looping BGM ends its loop at the last sample.
/// None when it is not one.
pub fn adx(d: &[u8]) -> Option<Pcm> {
    if d.len() < 0x14 || be16(d, 0) != 0x8000 || d[4] != 3 || d[5] < 3 || d[7] == 0 {
        return None;
    }
    let data = be16(d, 2) as usize + 4;
    let (block, channels) = (d[5] as usize, d[7] as usize);
    if data > d.len() {
        return None;
    }
    let per = (block - 2) * 2;
    // a truncated stream ends at its last whole frame
    let total = (be32(d, 12) as usize).min((d.len() - data) / (block * channels) * per);
    let (rate, highpass) = (be32(d, 8), be16(d, 16) as f64);
    let a = 2f64.sqrt() - (2.0 * std::f64::consts::PI * highpass / rate as f64).cos();
    let b = 2f64.sqrt() - 1.0;
    let c = (a - ((a + b) * (a - b)).sqrt()) / b;
    let (c1, c2) = ((c * 8192.0) as i32, (c * c * -4096.0) as i32);
    let mut out = vec![0i16; total * channels];
    let mut hist = vec![(0i32, 0i32); channels];
    for i in 0..total {
        let (frame, k) = (i / per, i % per);
        for (ch, h) in hist.iter_mut().enumerate() {
            let o = data + (frame * channels + ch) * block;
            let scale = be16(d, o) as i32;
            let byte = d[o + 2 + k / 2];
            let nib = if k % 2 == 0 { byte >> 4 } else { byte & 15 } as i32;
            let delta = if nib >= 8 { nib - 16 } else { nib };
            let s = (delta * scale + ((c1 * h.0 + c2 * h.1) >> 12)).clamp(-32768, 32767);
            *h = (s, h.0);
            out[i * channels + ch] = s as i16;
        }
    }
    let looped = d[0x12] == 4 && data >= 0x38 && be32(d, 0x24) == 1;
    Some(Pcm {
        rate,
        channels,
        samples: out,
        loop_start: looped.then(|| be32(d, 0x28) as usize),
    })
}

/// PS-ADPCM (VAG): 16-byte frames, byte 0 = filter << 4 | shift, byte 1 flags (bit 0: last frame), then 28
/// 4-bit samples, low nibble first.
pub fn vag(d: &[u8], rate: u32) -> Pcm {
    const F: [(i32, i32); 5] = [(0, 0), (60, 0), (115, -52), (98, -55), (122, -60)];
    let mut out = Vec::with_capacity(d.len() / 16 * 28);
    let (mut h1, mut h2) = (0i32, 0i32);
    for f in d.as_chunks::<16>().0 {
        let (shift, (k1, k2)) = ((f[0] & 15) as i32, F[(f[0] >> 4).min(4) as usize]);
        for k in 0..28 {
            let nib = (f[2 + k / 2] >> (4 * (k % 2))) & 15;
            let x = ((nib as i32) << 28 >> 16) >> shift;
            let s = (x + ((h1 * k1 + h2 * k2 + 32) >> 6)).clamp(-32768, 32767);
            (h2, h1) = (h1, s);
            out.push(s as i16);
        }
        if f[1] & 1 != 0 {
            break;
        }
    }
    Pcm {
        rate,
        channels: 1,
        samples: out,
        loop_start: None,
    }
}

/// A sound-effect bank (`.phd`): tone `t` (= the sound id of `SE_PLAY`) -> (offset, size, rate) of its sample in
/// the `.pbd`. `PPTN` at 0x40 holds 0x60-byte tones whose word 0 is the sample index in `PPVA` (16-byte
/// {offset, rate, size, -1} records from +0x20). shortcut: the tones' other words (volume, ADSR, key range) are
/// not used
pub fn tone(phd: &[u8], t: usize) -> Option<(usize, usize, u32)> {
    // +0x54 / PPVA+0x14: the last tone / sample index
    if usize::try_from(le32(phd, 0x54)? as i32).ok()? < t {
        return None;
    }
    let v = le32(phd, 0x60 + 0x60 * t)? as i32;
    let va = phd.windows(4).position(|w| w == b"PPVA")?;
    if !(0..=le32(phd, va + 0x14)? as i32).contains(&v) {
        return None;
    }
    let r = va + 0x20 + 16 * v as usize;
    let (off, rate, size) = (le32(phd, r)?, le32(phd, r + 4)?, le32(phd, r + 8)?);
    (off != u32::MAX).then_some((off as usize, size as usize, rate))
}

/// Mixes sounds started at the given times (seconds) into `secs` seconds of 44,100 Hz stereo, resampling linearly.
/// shortcut: every sound at full volume, centred (the game's per-sound volume and pan are not used)
pub fn mix(sounds: &[(f64, Pcm)], secs: f64) -> Vec<i16> {
    const RATE: f64 = 44100.0;
    let n = (secs * RATE) as usize;
    let mut acc = vec![0i32; n * 2];
    for (t, p) in sounds {
        let len = p.samples.len() / p.channels.max(1);
        // the loop's end is the stream's end (every BGM): the last sample is followed by the loop start
        let ls = p.loop_start.filter(|&ls| ls < len);
        let step = p.rate as f64 / RATE;
        let start = (t * RATE) as usize;
        for i in 0..n.saturating_sub(start) {
            let mut x = i as f64 * step;
            if let Some(ls) = ls
                && x >= len as f64
            {
                x = ls as f64 + (x - ls as f64) % (len - ls) as f64;
            }
            let j = x as usize;
            let next = match ls {
                Some(ls) if j + 1 == len => ls,
                _ => j + 1,
            };
            if next >= len {
                break;
            }
            for ch in 0..2 {
                let c = ch.min(p.channels - 1);
                let (a, b) = (
                    p.samples[j * p.channels + c] as f64,
                    p.samples[next * p.channels + c] as f64,
                );
                acc[(start + i) * 2 + ch] += (a + (b - a) * x.fract()) as i32;
            }
        }
    }
    acc.into_iter()
        .map(|s| s.clamp(-32768, 32767) as i16)
        .collect()
}

/// 16-bit PCM WAV file.
pub fn wav(rate: u32, channels: u16, samples: &[i16]) -> Vec<u8> {
    let bytes = (samples.len() * 2) as u32;
    let mut w = Vec::with_capacity(44 + bytes as usize);
    w.extend_from_slice(b"RIFF");
    w.extend_from_slice(&(36 + bytes).to_le_bytes());
    w.extend_from_slice(b"WAVEfmt ");
    w.extend_from_slice(&16u32.to_le_bytes());
    w.extend_from_slice(&1u16.to_le_bytes());
    w.extend_from_slice(&channels.to_le_bytes());
    w.extend_from_slice(&rate.to_le_bytes());
    w.extend_from_slice(&(rate * channels as u32 * 2).to_le_bytes());
    w.extend_from_slice(&(channels * 2).to_le_bytes());
    w.extend_from_slice(&16u16.to_le_bytes());
    w.extend_from_slice(b"data");
    w.extend_from_slice(&bytes.to_le_bytes());
    for s in samples {
        w.extend_from_slice(&s.to_le_bytes());
    }
    w
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn adx_first_frame_is_delta_times_scale() {
        // header: offset 0x20 (data at 0x24), type 3, block 18, 4 bits, mono, 22050 Hz, 4 samples, high-pass 500
        let mut d = vec![0x80, 0, 0, 0x20, 3, 18, 4, 1];
        d.extend_from_slice(&22050u32.to_be_bytes());
        d.extend_from_slice(&4u32.to_be_bytes());
        d.extend_from_slice(&500u16.to_be_bytes());
        d.resize(0x24, 0);
        d.extend_from_slice(&[0, 10, 0x1F, 0x70]); // scale 10, deltas 1, -1, 7, 0
        d.resize(0x24 + 18, 0);
        let p = adx(&d).unwrap();
        assert_eq!(p.samples[0], 10);
        // later samples add the prediction from the first
        assert!(p.samples[1] > -10 && p.samples[1] < 10);
    }

    #[test]
    fn mix_loops_from_the_last_sample_to_the_loop_start() {
        let p = Pcm {
            rate: 44100,
            channels: 1,
            samples: vec![0, 1, 2, 3],
            loop_start: Some(1),
        };
        let m = mix(&[(0.0, p)], 8.5 / 44100.0);
        let left: Vec<i16> = m.iter().step_by(2).copied().collect();
        assert_eq!(left, [0, 1, 2, 3, 1, 2, 3, 1]);
    }

    #[test]
    fn vag_stops_at_the_last_frame() {
        let mut d = vec![0u8; 32];
        d[0] = 0x0C; // filter 0, shift 12: a delta of 1 -> 1
        d[1] = 1; // last frame
        d[2] = 0x01; // first sample 1, second 0
        let p = vag(&d, 22050);
        assert_eq!(p.samples.len(), 28);
        assert_eq!(&p.samples[..2], &[1, 0]);
    }
}
