// SPDX-License-Identifier: MPL-2.0
//! Sound: CRI ADX streams (voices, BGM, stage ambience), the sound-effect banks (`es_s_<bank>.phd` + `.pbd`,
//! PS-ADPCM samples), a mixer and a WAV writer (docs/audio-format.md).

/// Decoded audio: interleaved 16-bit samples.
pub struct Pcm {
    pub rate: u32,
    pub channels: usize,
    pub samples: Vec<i16>,
    /// sample frame playback jumps back to at the end (looping BGM)
    pub loop_start: Option<usize>,
    /// the level the game plays it at, on each side (docs/audio-format.md#levels)
    pub gain: f64,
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

/// An ADX file's length in the scenes' frames (30 a second), by its header.
pub fn adx_frames(d: &[u8]) -> Option<f64> {
    let known = d.len() >= 0x14 && be16(d, 0) == 0x8000;
    known.then(|| be32(d, 12) as f64 / be32(d, 8) as f64 * 30.0)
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
        // measured in the game's output (test 48): a mono stream (the voices) plays centred at -3 dB a side, a
        // stereo one (the BGM) at full level
        gain: if channels == 1 {
            std::f64::consts::FRAC_1_SQRT_2
        } else {
            1.0
        },
    })
}

/// PS-ADPCM (VAG): 16-byte frames, byte 0 = filter << 4 | shift, byte 1 flags (bit 0: last frame), then 28
/// 4-bit samples, low nibble first. The prediction is rounded down: rounding to nearest, as before
/// test 103, gave samples that a real PSP doesn't (`docs/audio-format.md`, Samples).
pub fn vag(d: &[u8], rate: u32) -> Pcm {
    const F: [(i32, i32); 5] = [(0, 0), (60, 0), (115, -52), (98, -55), (122, -60)];
    let mut out = Vec::with_capacity(d.len() / 16 * 28);
    let (mut h1, mut h2) = (0i32, 0i32);
    for f in d.as_chunks::<16>().0 {
        let (shift, (k1, k2)) = ((f[0] & 15) as i32, F[(f[0] >> 4).min(4) as usize]);
        for k in 0..28 {
            let nib = (f[2 + k / 2] >> (4 * (k % 2))) & 15;
            let x = ((nib as i32) << 28 >> 16) >> shift;
            let s = (x + ((h1 * k1 + h2 * k2) >> 6)).clamp(-32768, 32767);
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
        gain: 1.0,
    }
}

/// A sound-effect bank (`.phd`): tone `t` (= the sound id of `SE_PLAY`) -> (offset, size, rate) of its sample in
/// the `.pbd`, and the level it plays at. `PPTN` at 0x40 holds 0x60-byte tones whose word 0 is the sample index in
/// `PPVA` (16-byte {offset, rate, size, -1} records from +0x20) and word 8 the volume: the game plays the tone at
/// word 8 / 8192 a side (tests 48–52: all 13 banks, word 8 = 1000 to 4000). Word 9, 64 in every tone, is
/// a centred pan.
/// shortcut: the other words (ADSR, key range) are not used
pub fn tone(phd: &[u8], t: usize) -> Option<(usize, usize, u32, f64)> {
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
    // the banks use 500-4000; a bad word stays within the PSP SAS voice volume's maximum, 0x1000
    let volume = le32(phd, 0x60 + 0x60 * t + 0x20)?.min(0x1000) as f64 / 8192.0;
    (off != u32::MAX).then_some((off as usize, size as usize, rate, volume))
}

/// One sound playing: its samples, the position in them (source sample frames) and a tag to stop it by (0: none).
pub struct Voice<P> {
    pub pcm: P,
    x: f64,
    tag: u32,
    /// fading out: seconds left of `FADE`
    fade: Option<f64>,
}

/// A battle's BGM fades out over 30 updates (FUN_00032e38), its level falling linearly (FUN_000112cc).
const FADE: f64 = 1.0;

impl<P: std::borrow::Borrow<Pcm>> Voice<P> {
    pub fn new(pcm: P) -> Voice<P> {
        Voice {
            pcm,
            x: 0.0,
            tag: 0,
            fade: None,
        }
    }

    /// The next stereo frame at `rate` Hz, resampled linearly and at the sound's gain, or None once it has ended.
    /// Centred, as every sound of the game is: its effects queue pan 0x40, every tone's pan word is 64, it never
    /// sets a stream's pan, and left and right measured equal (test 49)
    pub fn next(&mut self, rate: f64) -> Option<[f64; 2]> {
        let p = self.pcm.borrow();
        let len = p.samples.len() / p.channels.max(1);
        // the loop's end is the stream's end (every BGM): the last sample is followed by the loop start
        let ls = p.loop_start.filter(|&ls| ls < len);
        let mut x = self.x;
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
            return None;
        }
        self.x = x + p.rate as f64 / rate;
        let mut gain = p.gain;
        if let Some(left) = &mut self.fade {
            if *left <= 0.0 {
                return None;
            }
            gain *= *left / FADE;
            *left -= 1.0 / rate;
        }
        Some([0, 1].map(|ch| {
            let c = ch.min(p.channels - 1);
            let (a, b) = (
                p.samples[j * p.channels + c] as f64,
                p.samples[next * p.channels + c] as f64,
            );
            (a + (b - a) * x.fract()) * gain
        }))
    }
}

/// At most this many sounds play at once, port-only: one more ends the oldest. A damaged file could start sounds
/// without end, or ones that never end; a match has a handful.
const VOICES: usize = 64;

/// Mixes sounds started at the given times (seconds), each fading out from its second time if it has one, into
/// `secs` seconds of 44,100 Hz stereo. `load` gives a sound's samples as it starts; they go as it ends.
pub fn mix<K, P: std::borrow::Borrow<Pcm>>(
    sounds: &[(f64, Option<f64>, K)],
    secs: f64,
    load: impl Fn(&K) -> Option<P>,
) -> Vec<i16> {
    const RATE: f64 = 44100.0;
    let n = (secs * RATE) as usize;
    let mut order: Vec<_> = sounds.iter().collect();
    order.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut order = order.into_iter().peekable();
    let mut playing: Vec<(Voice<P>, Option<usize>)> = vec![];
    let mut out = Vec::with_capacity(n * 2);
    for i in 0..n {
        while let Some((_, fade, k)) = order.next_if(|s| (s.0 * RATE) as usize <= i) {
            if playing.len() == VOICES {
                playing.remove(0);
            }
            playing.extend(load(k).map(|p| (Voice::new(p), fade.map(|f| (f * RATE) as usize))));
        }
        let mut acc = [0i32; 2];
        playing.retain_mut(|(v, fade)| {
            if *fade == Some(i) {
                v.fade = Some(FADE);
            }
            let f = v.next(RATE);
            if let Some(f) = f {
                (acc[0], acc[1]) = (acc[0] + f[0] as i32, acc[1] + f[1] as i32);
            }
            f.is_some()
        });
        out.extend(acc.map(|s| s.clamp(-32768, 32767) as i16));
    }
    out
}

/// What the sound device was handed (--sound-tap): the stereo mix before the volume, so a silent test still
/// gets it, and how the device callbacks kept up.
#[derive(Default)]
pub struct Tap {
    pub rate: u32,
    pub samples: Vec<i16>,
    pub callbacks: usize,
    /// times the device had played everything handed to it before the next callback came: it played silence
    pub gaps: usize,
    /// the longest such silence, in seconds
    pub longest_gap: f64,
    /// the longest a callback took to mix, in seconds
    pub slowest: f64,
    /// samples louder than full scale, cut to it
    pub clipped: usize,
    /// first callback's time, and the silences counted so far (seconds)
    start: Option<(std::time::Instant, f64)>,
    frames: usize,
}

impl Tap {
    /// Counts a callback that started at `now`, before it adds its frames: past the frames handed over so far,
    /// beyond `SLACK`, the device ran dry.
    fn callback(&mut self, now: std::time::Instant) {
        // the device starts playing a little after the first callback, and its clock drifts from the PC's
        const SLACK: f64 = 0.02;
        self.callbacks += 1;
        let (t0, lost) = self.start.get_or_insert((now, 0.0));
        let short = (now - *t0).as_secs_f64() - *lost - self.frames as f64 / self.rate as f64;
        if short > SLACK {
            self.gaps += 1;
            self.longest_gap = self.longest_gap.max(short);
            *lost += short;
        }
    }

    /// Adds a mixed frame (16-bit scale, before clamping).
    fn frame(&mut self, acc: [f64; 2]) {
        self.frames += 1;
        for a in acc {
            self.clipped += (a.abs() > 32767.0) as usize;
            self.samples.push(a.clamp(-32768.0, 32767.0) as i16);
        }
    }
}

/// The sound device's output: the voices playing, mixed in its callback. `volume` 0 keeps it silent (tests).
pub struct Output {
    voices: std::sync::Arc<std::sync::Mutex<Vec<Voice<std::sync::Arc<Pcm>>>>>,
    tap: Option<std::sync::Arc<std::sync::Mutex<Tap>>>,
    _stream: cpal::Stream,
}

impl Output {
    /// The default output device, or None (with the reason printed) when there is none that takes f32 samples.
    /// `tap` keeps what it is handed (see [`Tap`]).
    pub fn new(volume: f32, tap: bool) -> Option<Output> {
        use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
        let fail = |e: &dyn std::fmt::Display| println!("no sound: {e}");
        let device = cpal::default_host().default_output_device();
        let Some(device) = device else {
            fail(&"no output device");
            return None;
        };
        let config = device.default_output_config().map_err(|e| fail(&e)).ok()?;
        if config.sample_format() != cpal::SampleFormat::F32 {
            fail(&format!("sample format {}", config.sample_format()));
            return None;
        }
        let (rate, channels) = (config.sample_rate() as f64, config.channels() as usize);
        let voices = std::sync::Arc::new(std::sync::Mutex::new(Vec::<Voice<std::sync::Arc<Pcm>>>::new()));
        let mixing = voices.clone();
        let tap = tap.then(|| {
            std::sync::Arc::new(std::sync::Mutex::new(Tap {
                rate: rate as u32,
                // shortcut: 10 minutes reserved so growing does not copy inside the callback (a slow callback it would count), record in chunks for longer runs
                samples: Vec::with_capacity(rate as usize * 2 * 600),
                ..Tap::default()
            }))
        });
        let tapping = tap.clone();
        let stream = device
            .build_output_stream::<f32, _, _>(
                config.config(),
                move |out, _| {
                    let now = std::time::Instant::now();
                    let mut vs = mixing.lock().unwrap();
                    let mut tap = tapping.as_ref().map(|t| t.lock().unwrap());
                    if let Some(t) = &mut tap {
                        t.callback(now);
                    }
                    for frame in out.chunks_mut(channels) {
                        let mut acc = [0.0; 2];
                        vs.retain_mut(|v| {
                            v.next(rate)
                                .map(|f| (acc[0] += f[0], acc[1] += f[1]))
                                .is_some()
                        });
                        if let Some(t) = &mut tap {
                            t.frame(acc);
                        }
                        // a mono device gets both sides
                        if channels == 1 {
                            acc[0] = (acc[0] + acc[1]) / 2.0;
                        }
                        for (k, o) in frame.iter_mut().enumerate() {
                            *o = acc
                                .get(k)
                                .map_or(0.0, |&a| (a / 32768.0).clamp(-1.0, 1.0) as f32 * volume);
                        }
                    }
                    if let Some(t) = &mut tap {
                        t.slowest = t.slowest.max(now.elapsed().as_secs_f64());
                    }
                },
                |e| println!("sound: {e}"),
                None,
            )
            .map_err(|e| fail(&e))
            .ok()?;
        stream.play().map_err(|e| fail(&e)).ok()?;
        println!("sound: {} Hz, {channels} channels", rate);
        Some(Output {
            voices,
            tap,
            _stream: stream,
        })
    }

    /// What the tap kept so far (empty without one).
    pub fn take_tap(&self) -> Tap {
        self.tap
            .as_ref()
            .map(|t| std::mem::take(&mut *t.lock().unwrap()))
            .unwrap_or_default()
    }

    /// Starts a sound now.
    pub fn play(&self, pcm: std::sync::Arc<Pcm>) {
        self.play_tagged(0, pcm);
    }

    /// Starts a sound now that `stop_tagged(tag)` can cut off.
    pub fn play_tagged(&self, tag: u32, pcm: std::sync::Arc<Pcm>) {
        let mut voices = self.voices.lock().unwrap();
        // the BGM and the other tagged sounds stay
        if voices.len() >= VOICES
            && let Some(oldest) = voices.iter().position(|v| v.tag == 0)
        {
            voices.remove(oldest);
        }
        voices.push(Voice {
            tag,
            ..Voice::new(pcm)
        });
    }

    /// Stops the sounds started with `tag`.
    pub fn stop_tagged(&self, tag: u32) {
        self.voices.lock().unwrap().retain(|v| v.tag != tag);
    }

    /// Fades the sounds started with `tag` out over `FADE`.
    pub fn fade_tagged(&self, tag: u32) {
        for v in self.voices.lock().unwrap().iter_mut().filter(|v| v.tag == tag) {
            v.fade.get_or_insert(FADE);
        }
    }

    /// Stops every sound playing, the BGM too.
    pub fn stop(&self) {
        self.voices.lock().unwrap().clear();
    }
}

/// 16-bit PCM WAV file.
pub fn wav(rate: u32, channels: u16, samples: &[i16]) -> Vec<u8> {
    // RIFF sizes are u32: a longer recording is cut to whole frames under 4 GiB
    let max = (u32::MAX as usize - 36) / 2 / channels as usize * channels as usize;
    let samples = &samples[..samples.len().min(max)];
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

    /// A looping sound plays on from its loop start after the last sample; a half-rate one is interpolated; the
    /// gain scales both sides.
    #[test]
    fn voice_loops_and_resamples() {
        let pcm = |rate, loop_start, gain| Pcm {
            rate,
            channels: 1,
            samples: vec![0, 100, 200, 300],
            loop_start,
            gain,
        };
        let mut v = Voice::new(pcm(44100, Some(1), 1.0));
        let left: Vec<f64> = (0..6).map(|_| v.next(44100.0).unwrap()[0]).collect();
        assert_eq!(left, [0.0, 100.0, 200.0, 300.0, 100.0, 200.0]);
        let mut v = Voice::new(pcm(22050, None, 1.0));
        let left: Vec<f64> = std::iter::from_fn(|| v.next(44100.0).map(|f| f[1])).collect();
        assert_eq!(left, [0.0, 50.0, 100.0, 150.0, 200.0, 250.0]);
        let mut v = Voice::new(pcm(44100, None, 0.5));
        v.next(44100.0);
        assert_eq!(v.next(44100.0), Some([50.0, 50.0]));
    }

    /// Sounds add up from their start, and a damaged file's thousands leave `VOICES` playing.
    #[test]
    fn mix_adds_a_limited_number_of_sounds() {
        let load = |&level: &i16| {
            let samples = vec![level; 10];
            Some(Pcm { rate: 44100, channels: 1, samples, loop_start: Some(0), gain: 1.0 })
        };
        let m = mix(&[(0.5, None, 5), (0.0, None, 100)], 1.0, load);
        assert_eq!((m.len(), m[0], m[44098], m[44100], m[88199]), (88200, 100, 100, 105, 105));
        assert_eq!(mix(&vec![(0.0, None, 1); 1000], 0.01, load)[0], VOICES as i16);
    }

    /// A callback that comes after the frames handed over have run out counts one gap, once; louder than full
    /// scale counts as clipped.
    #[test]
    fn tap_counts_gaps_and_clipping() {
        use std::time::{Duration, Instant};
        let mut t = Tap {
            rate: 1000,
            ..Tap::default()
        };
        let t0 = Instant::now();
        t.callback(t0);
        (0..100).for_each(|_| t.frame([0.0, 40000.0]));
        t.callback(t0 + Duration::from_millis(110)); // 100 frames last 0.1 s: within the slack
        (0..100).for_each(|_| t.frame([-40000.0, 1.0]));
        assert_eq!(t.gaps, 0);
        t.callback(t0 + Duration::from_millis(300)); // 0.1 s short
        (0..100).for_each(|_| t.frame([0.0, 0.0]));
        t.callback(t0 + Duration::from_millis(400)); // on time again after the gap
        assert_eq!((t.callbacks, t.gaps, t.clipped), (4, 1, 200));
        assert!((t.longest_gap - 0.1).abs() < 1e-6);
        assert_eq!(&t.samples[198..202], &[0, 32767, -32768, 1]);
    }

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
        // mono: -3 dB a side
        assert_eq!(p.gain, std::f64::consts::FRAC_1_SQRT_2);
    }

    #[test]
    fn mix_loops_from_the_last_sample_to_the_loop_start() {
        let p = Pcm {
            rate: 44100,
            channels: 1,
            samples: vec![0, 1, 2, 3],
            loop_start: Some(1),
            gain: 1.0,
        };
        let m = mix(&[(0.0, None, std::rc::Rc::new(p))], 8.5 / 44100.0, |p| Some(p.clone()));
        let left: Vec<i16> = m.iter().step_by(2).copied().collect();
        assert_eq!(left, [0, 1, 2, 3, 1, 2, 3, 1]);
    }

    /// A round's end: the looping BGM falls linearly to silence over 30 updates from the given time, and stays out.
    #[test]
    fn mix_fades_out_over_30_updates() {
        let p = Pcm {
            rate: 44100,
            channels: 1,
            samples: vec![1000; 10],
            loop_start: Some(0),
            gain: 1.0,
        };
        let m = mix(&[(0.0, Some(1.0), std::rc::Rc::new(p))], 3.0, |p| Some(p.clone()));
        for (secs, level) in [(0.9, 1000), (1.25, 750), (1.5, 500), (2.1, 0)] {
            assert!((m[(secs * 44100.0) as usize * 2] - level).abs() <= 1, "{secs} s");
        }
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

    #[test]
    fn vag_rounds_the_prediction_down() {
        for (last, next) in [(0x10, 0), (0xF0, -1)] {
            let mut d = vec![0u8; 32];
            (d[0], d[15]) = (0x0C, last); // Filter 0: the frame ends on 1 or -1.
            d[16] = 0x1C; // Filter 1 without deltas: 60 / 64 of the sample before.
            assert_eq!(vag(&d, 22050).samples[28], next);
        }
    }
}
