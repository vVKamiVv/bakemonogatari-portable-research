// SPDX-License-Identifier: MPL-2.0
//! Scene sprites: `#AMA` animations sampled into screen quads (docs/sprite-format.md). Python reference:
//! tools/scripts/ama_dump.py. The game's sampler and drawing: FUN_000f5c28, FUN_000f3588, FUN_000f6ba0,
//! FUN_000f7c34, FUN_000f74a0.
use crate::formats::{f32_at, i32_at, u32_at};

/// One quad on the 480x272 screen (y down).
pub struct Quad {
    /// corners (x0,y0), (x0,y1), (x1,y0), (x1,y1) of the rect, rotated and placed
    pub corners: [[f32; 2]; 4],
    /// u0, v0, u1, v1 in texels
    pub uv: [f32; 4],
    /// texture in the `.amt`, -1 = an untextured coloured quad
    pub tex: i32,
    pub col: [f32; 4],
    /// GE fog colour and factor (0-1): the drawn colour becomes lerp(colour, rgb, a)
    pub flash: [f32; 4],
    /// blend 2 (GE 0xA2: src x alpha + dst); otherwise 1 (0x32, alpha blending)
    pub additive: bool,
    /// the key's clamp word: non-zero clamps the texture at its edges (GE wrap 0x101), 0 repeats it (FUN_000f74a0)
    pub clamp: bool,
}

/// A key value, decoded by track kind.
#[derive(Clone, Copy)]
struct Val {
    f: [f32; 8],
    /// texture (B0) or blend mode (B1, C2)
    i: i32,
    flash: [f32; 4],
}

#[derive(Clone, Copy, PartialEq)]
enum Kind {
    Float,
    Tex,
    Col,
}

const fn floats(f: [f32; 8]) -> Val {
    Val {
        f,
        i: 0,
        flash: [0.0; 4],
    }
}
const SCALE: Val = floats([1.0, 1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]);
const POS: Val = floats([0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0]);
const CSCALE: Val = floats([1.0, 1.0, 1.0, 1.0, 0.0, 0.0, 0.0, 0.0]);
const TEX: Val = Val {
    f: [0.0; 8],
    i: -1,
    flash: [0.0; 4],
};
const COL: Val = Val {
    f: [1.0, 1.0, 1.0, 1.0, 0.0, 0.0, 0.0, 0.0],
    i: 1,
    flash: [0.0; 4],
};

struct Track {
    /// (frame, interpolation: 0 step, 1 linear, 2 Catmull-Rom)
    times: Vec<(i16, i16)>,
    vals: Vec<Val>,
    length: i32,
    looped: bool,
}

#[derive(Clone)]
struct State {
    pos: [f32; 2],
    /// position scale, rect scale
    ps: [f32; 2],
    rs: [f32; 2],
    rot: f32,
    col: [f32; 4],
    add: [f32; 4],
}

/// What a walk of an animation's tree collects: its quads, and each node's position by its first segment's id.
#[derive(Default)]
struct Walk {
    quads: Vec<Quad>,
    /// each node's first segment's id, position and alpha
    nodes: Vec<(u32, [f32; 2], f32)>,
    /// nodes and segments followed so far, at most `STEPS`
    steps: usize,
}

/// A walk stops after this many nodes and segments, port-only: a damaged file's links can lead back. The game's files
/// need at most 90 nodes, 5 levels deep, and 8 segments in their first 400 frames (test 99). shortcut: ID14081.ama,
/// which the engine does not use, links six segments in a ring and would stand still after about 2 hours: take the
/// time modulo the ring's length if it is ever used
const STEPS: usize = 512;

pub struct Ama(pub Vec<u8>);

fn rot(deg: f32, x: f32, y: f32) -> [f32; 2] {
    let (s, c) = deg.to_radians().sin_cos();
    [c * x - s * y, s * x + c * y]
}

fn lerp(a: f32, b: f32, f: f32) -> f32 {
    a + (b - a) * f
}

impl Ama {
    pub fn anims(&self) -> usize {
        u32_at(&self.0, 0x10) as usize
    }

    fn u(&self, o: usize) -> usize {
        u32_at(&self.0, o) as usize
    }

    fn val(&self, o: usize, kind: Kind) -> Val {
        let d = &self.0;
        let mut v = floats(std::array::from_fn(|k| f32_at(d, o + 4 * k)));
        match kind {
            Kind::Float => {}
            Kind::Tex => {
                v.i = i32_at(d, o);
                v.f[..4].fill(0.0); // texture, clamp flag and two unknown words: only the UV rect interpolates
                // the clamp flag, held from key to key as the texture is (mix keeps the first key's flash)
                v.flash[0] = (u32_at(d, o + 4) != 0) as u8 as f32;
            }
            Kind::Col => {
                v.flash = std::array::from_fn(|k| d[o + 0x10 + k] as f32);
                v.i = i32_at(d, o + 0x14);
            }
        }
        v
    }

    /// Sub-track `sub` of a track record; C (child transform) records keep theirs 8 bytes later.
    fn track(&self, rec: usize, sub: usize, c: bool, kind: Kind) -> Option<Track> {
        if rec == 0 {
            return None;
        }
        let d = &self.0;
        let n = i16::from_le_bytes([d[rec + 4 + 4 * sub], d[rec + 5 + 4 * sub]]);
        let length = i16::from_le_bytes([d[rec + 6 + 4 * sub], d[rec + 7 + 4 * sub]]) as i32;
        let base = rec + if c { 0x18 } else { 0x10 } + 8 * sub;
        let (times, vals) = (self.u(base), self.u(base + 4));
        if times == 0 || n <= 0 {
            return None;
        }
        let pair = |o: usize| {
            (
                i16::from_le_bytes([d[o], d[o + 1]]),
                i16::from_le_bytes([d[o + 2], d[o + 3]]),
            )
        };
        Some(Track {
            times: (0..n as usize).map(|i| pair(times + 4 * i)).collect(),
            vals: (0..n as usize)
                .map(|i| self.val(vals + 32 * i, kind))
                .collect(),
            length,
            looped: u32_at(d, rec) >> sub & 1 != 0,
        })
    }

    /// One animation at time t (frames; fractions interpolate), in the game's draw order.
    pub fn quads(&self, anim: usize, t: f32) -> Vec<Quad> {
        self.walk(anim, t).quads
    }

    /// The position at time t of the node whose first segment has id `id` (+0x14): where a HUD widget places a
    /// text (FUN_0006b9a0, FUN_0002b9a4). None if the animation has no such node.
    pub fn node_pos(&self, anim: usize, t: f32, id: u32) -> Option<[f32; 2]> {
        let nodes = self.walk(anim, t).nodes;
        nodes.into_iter().find(|n| n.0 == id).map(|n| n.1)
    }

    /// That node's alpha at time t (its colour track's, times its parents'): a dialog's texts fade with their
    /// anchor (FUN_0008e120). None if the animation has no such node.
    pub fn node_alpha(&self, anim: usize, t: f32, id: u32) -> Option<f32> {
        let nodes = self.walk(anim, t).nodes;
        nodes.into_iter().find(|n| n.0 == id).map(|n| n.2)
    }

    fn walk(&self, anim: usize, t: f32) -> Walk {
        let mut out = Walk::default();
        if anim < self.anims() {
            let root = self.u(self.u(0x14) + 4 * anim);
            let st = State {
                pos: [0.0; 2],
                ps: [1.0; 2],
                rs: [1.0; 2],
                rot: 0.0,
                col: [1.0; 4],
                add: [0.0; 4],
            };
            self.tree(root, t, &st, &mut out);
        }
        out
    }

    /// The animation's length in frames: its root node's first segment's (+0x1C), 0 without a root. A page's
    /// played-once animation with no to frame ends there. shortcut: the game asks the animation itself
    /// (`FUN_0002bdf0` → `FUN_000f2f78` == 0xFF), not yet read; a root with a chain of segments is measured by its
    /// first one
    pub fn len(&self, anim: usize) -> f32 {
        let root = if anim < self.anims() {
            self.u(self.u(0x14) + 4 * anim)
        } else {
            0
        };
        let seg = if root == 0 { 0 } else { self.u(root + 0x10) };
        if seg == 0 {
            0.0
        } else {
            self.u(seg + 0x1C) as f32
        }
    }

    /// The root node's position at time t (its first segment's A1): where a HUD widget places other animations
    /// (FUN_0006b9a0). shortcut: a root with a chain of segments is sampled in its first one
    pub fn root_pos(&self, anim: usize, t: f32) -> [f32; 2] {
        let root = if anim < self.anims() {
            self.u(self.u(0x14) + 4 * anim)
        } else {
            0
        };
        // no root node: as `quads`, nothing to read (offset 0 + 0x10 would be the header's animation count)
        let seg = if root == 0 { 0 } else { self.u(root + 0x10) };
        if seg == 0 {
            return [0.0; 2];
        }
        let p = sample(
            self.track(self.u(seg + 4), 1, false, Kind::Float),
            t,
            POS,
            Kind::Float,
        );
        [p.f[0], p.f[1]]
    }

    /// FUN_000f2e3c, unsorted: a node, its children, then its next siblings (later ones on top).
    fn tree(&self, mut node: usize, t: f32, st: &State, out: &mut Walk) {
        while node != 0 && out.steps < STEPS {
            out.steps += 1;
            self.node(node, t, st, out);
            node = self.u(node + 8);
        }
    }

    /// FUN_000f5c28: the node's own quad with the parent's state, then its child transform C changes the state for
    /// its children.
    fn node(&self, node: usize, mut t: f32, st: &State, out: &mut Walk) {
        let mut seg = self.u(node + 0x10);
        let mut kids = st.clone();
        if seg != 0 {
            // FUN_0002b9a4 matches the node's first segment's id, not the one playing
            let id = self.u(seg + 0x14) as u32;
            // the segment chain: a segment linked to itself loops, one without a next one is the last
            let (mut len, mut next) = (self.u(seg + 0x1C) as f32, self.u(seg + 0x18));
            while next != 0 && len > 0.0 && len <= t && out.steps < STEPS {
                if next == seg {
                    t %= len;
                    break;
                }
                out.steps += 1;
                (t, seg) = (t - len, next);
                (len, next) = (self.u(seg + 0x1C) as f32, self.u(seg + 0x18));
            }
            let (a, b, c) = (self.u(seg + 4), self.u(seg + 8), self.u(seg + 0xC));
            let a0 = sample(self.track(a, 0, false, Kind::Float), t, SCALE, Kind::Float);
            let a1 = sample(self.track(a, 1, false, Kind::Float), t, POS, Kind::Float);
            let b0 = sample(self.track(b, 0, false, Kind::Tex), t, TEX, Kind::Tex);
            let b1 = sample(self.track(b, 1, false, Kind::Col), t, COL, Kind::Col);
            let r: [f32; 4] = std::array::from_fn(|k| f32_at(&self.0, seg + 0x20 + 4 * k));
            let l = rot(st.rot, a1.f[0], a1.f[1]);
            let pos = [st.pos[0] + st.ps[0] * l[0], st.pos[1] + st.ps[1] * l[1]];
            out.nodes
                .push((id, pos, (b1.f[3] * st.col[3]).clamp(0.0, 1.0)));
            if r.iter().any(|&x| x != 0.0) {
                let (sx, sy) = (st.rs[0] * a0.f[0], st.rs[1] * a0.f[1]);
                let angle = a0.f[2] + st.rot;
                let corner = |x: f32, y: f32| {
                    let c = rot(angle, x, y);
                    [pos[0] + c[0], pos[1] + c[1]]
                };
                let (x0, y0, x1, y1) = (r[0] * sx, r[1] * sy, r[2] * sx, r[3] * sy);
                out.quads.push(Quad {
                    corners: [
                        corner(x0, y0),
                        corner(x0, y1),
                        corner(x1, y0),
                        corner(x1, y1),
                    ],
                    uv: [b0.f[4], b0.f[5], b0.f[6], b0.f[7]],
                    tex: b0.i,
                    col: std::array::from_fn(|k| (b1.f[k] * st.col[k]).clamp(0.0, 1.0)),
                    flash: std::array::from_fn(|k| (b1.flash[k] + st.add[k]).min(255.0) / 255.0),
                    additive: b1.i == 2,
                    clamp: b0.flash[0] != 0.0,
                });
            }
            if c != 0 {
                let fl = u32_at(&self.0, c);
                let p = if fl & 0x10 != 0 {
                    Some(a1)
                } else {
                    self.track(c, 1, true, Kind::Float)
                        .map(|tr| sample(Some(tr), t, POS, Kind::Float))
                };
                if let Some(p) = p {
                    let l = rot(kids.rot, p.f[0], p.f[1]);
                    kids.pos = [
                        kids.pos[0] + kids.ps[0] * l[0],
                        kids.pos[1] + kids.ps[1] * l[1],
                    ];
                }
                let col = if fl & 0x20 != 0 {
                    Some(b1)
                } else {
                    self.track(c, 2, true, Kind::Col)
                        .map(|tr| sample(Some(tr), t, COL, Kind::Col))
                };
                if let Some(cv) = col {
                    for k in 0..4 {
                        kids.col[k] *= cv.f[k];
                        kids.add[k] = (kids.add[k] + cv.flash[k]).min(255.0);
                    }
                }
                if fl & 8 != 0 {
                    kids.rs = [kids.rs[0] * a0.f[0], kids.rs[1] * a0.f[1]];
                    kids.rot += a0.f[2];
                } else if let Some(tr) = self.track(c, 0, true, Kind::Float) {
                    let s = sample(Some(tr), t, CSCALE, Kind::Float);
                    kids.ps = [kids.ps[0] * s.f[0], kids.ps[1] * s.f[1]];
                    kids.rs = [kids.rs[0] * s.f[2], kids.rs[1] * s.f[3]];
                    kids.rot += s.f[4];
                }
            }
        }
        self.tree(self.u(node + 4), t, &kids, out);
    }
}

fn mix(a: &Val, b: &Val, f: f32, kind: Kind) -> Val {
    Val {
        f: std::array::from_fn(|k| lerp(a.f[k], b.f[k], f)),
        i: a.i,
        // the flash bytes are converted back to integers
        flash: if kind == Kind::Col {
            std::array::from_fn(|k| lerp(a.flash[k], b.flash[k], f).trunc().min(255.0))
        } else {
            a.flash
        },
    }
}

/// Catmull-Rom on x, y, z (FUN_000f5594; only position tracks use it).
fn spline(f: f32, p: [&Val; 4]) -> Val {
    let (f2, f3) = (f * f, f * f * f);
    let w = [
        (f + f3) * -0.5 + f2,
        f3 * 1.5 - f2 * 2.5 + 1.0,
        f3 * -1.5 + f2 * 2.0 + f * 0.5,
        (f3 - f2) * 0.5,
    ];
    let mut v = POS;
    for k in 0..3 {
        v.f[k] = (0..4).map(|i| w[i] * p[i].f[k]).sum();
    }
    v
}

/// FUN_000f3588 and its siblings: loop (FUN_000f530c) or clamp the time, find the key (FUN_000f5340), then step,
/// lerp or spline towards the next key; a looping track's last key goes back to key 0 over the rest of its length.
fn sample(tr: Option<Track>, t: f32, default: Val, kind: Kind) -> Val {
    let Some(tr) = tr else { return default };
    let (n, len) = (tr.times.len(), tr.length as f32);
    let t = if tr.looped && tr.length > 0 {
        (t.trunc() as i32 % tr.length) as f32 + t.fract()
    } else {
        t.min(len)
    };
    let i = if t == len {
        n - 1
    } else {
        (0..n)
            .rev()
            .find(|&k| tr.times[k].0 as i32 <= t.trunc() as i32)
            .unwrap_or(0)
    };
    let (t0, interp) = (tr.times[i].0 as f32, tr.times[i].1);
    if !(interp == 1 || interp == 2) || t - t0 < 1e-5 {
        return tr.vals[i];
    }
    let (j, span) = if i == n - 1 {
        if !tr.looped {
            return tr.vals[i];
        }
        if len - t < 1e-5 {
            return tr.vals[0];
        }
        (0, len - t0)
    } else if tr.times[i + 1].0 as f32 - t < 1e-5 {
        return tr.vals[i + 1];
    } else {
        (i + 1, tr.times[i + 1].0 as f32 - t0)
    };
    let f = (t - t0) / span;
    if interp == 1 {
        return mix(&tr.vals[i], &tr.vals[j], f, kind);
    }
    let p0 = if i > 0 {
        i - 1
    } else if tr.looped {
        n - 1
    } else {
        i
    };
    let p3 = if j == 0 {
        1 % n
    } else if j + 1 < n {
        j + 1
    } else if tr.looped {
        0
    } else {
        j
    };
    spline(f, [&tr.vals[p0], &tr.vals[i], &tr.vals[j], &tr.vals[p3]])
}

#[cfg(test)]
mod tests {
    use super::*;

    fn track(times: &[(i16, i16)], xs: &[f32], length: i32, looped: bool) -> Track {
        Track {
            times: times.to_vec(),
            vals: xs
                .iter()
                .map(|&x| floats([x, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]))
                .collect(),
            length,
            looped,
        }
    }

    /// A damaged file whose node is its own child or sibling, or whose segments follow each other in a ring, ends.
    #[test]
    fn links_that_lead_back_end() {
        // the header: 1 animation, its table at 0x18 -> the node at 0x20; its segments at 0x40 and 0x80
        let file = |words: &[(usize, u32)]| {
            let mut d = vec![0u8; 0xC0];
            for (at, w) in [&[(0x10, 1), (0x14, 0x18), (0x18, 0x20)], words].concat() {
                d[at..at + 4].copy_from_slice(&w.to_le_bytes());
            }
            Ama(d)
        };
        for link in [0x24, 0x28] {
            assert_eq!(file(&[(link, 0x20)]).walk(0, 0.0).steps, STEPS);
        }
        let ring = [(0x30, 0x40), (0x58, 0x80), (0x5C, 1), (0x98, 0x40), (0x9C, 1)];
        assert_eq!(file(&ring).walk(0, 1e9).steps, STEPS);
        assert_eq!(file(&ring).walk(0, 5.0).steps, 6);
    }

    #[test]
    fn linear_keys_hold_or_wrap_at_the_end() {
        let x = |tr, t| sample(Some(tr), t, POS, Kind::Float).f[0];
        // keys 0 -> 10 at frames 0 and 10, length 20
        assert_eq!(
            x(track(&[(0, 1), (10, 1)], &[0.0, 10.0], 20, false), 5.0),
            5.0
        );
        // not looping: the last key holds
        assert_eq!(
            x(track(&[(0, 1), (10, 1)], &[0.0, 10.0], 20, false), 15.0),
            10.0
        );
        // looping: from the last key back to key 0 over the rest of the length
        assert_eq!(
            x(track(&[(0, 1), (10, 1)], &[0.0, 10.0], 20, true), 15.0),
            5.0
        );
        assert_eq!(
            x(track(&[(0, 1), (10, 1)], &[0.0, 10.0], 20, true), 25.0),
            5.0
        );
        // step keys do not interpolate
        assert_eq!(
            x(track(&[(0, 0), (10, 0)], &[0.0, 10.0], 20, false), 9.5),
            0.0
        );
    }
}
