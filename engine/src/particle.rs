// SPDX-License-Identifier: MPL-2.0
//! Particle effects: `.ame` files (docs/particles.md) simulated and turned into world-space triangles. The game
//! updates an effect in FUN_000dc424 and draws it in FUN_000d9908.
//! shortcut: what none of the 12 files uses is left out: drawable type 0x204, modifiers other than 0x301 and 0x305
//! or on an emitter, UV scroll, fixed flips, held UV frames, alpha test, untextured quads, spinning planes, evenly
//! spaced circle angles and the spin sign a dying particle passes on (FUN_000dc7c8). The game's pool of 1,024
//! particles is counted for each effect here, not for all of them together.
use crate::battle::Rng;
use crate::formats::{Vertex, f32_at, i32_at, u16_at, u32_at};
use glam::{Mat4, Quat, Vec3};
use std::rc::Rc;

/// The most particles at once: the game's pool.
const POOL: usize = 1024;

/// Seconds per update, for speeds and per-second rates (DAT_001ffd44); ages grow by 1 (DAT_001ffd48).
const DT: f32 = 1.0 / 60.0;

struct Emitter {
    age: f32,
    pos: Vec3,
    vel: Vec3,
    /// cone half-angle, surface width or circle tilt; surface depth or circle radius
    a: f32,
    b: f32,
    /// the slots it spawns into, and the slot it was spawned into itself
    slots: Vec<usize>,
    within: Option<usize>,
}

struct Particle {
    age: f32,
    pos: Vec3,
    vel: Vec3,
    /// size factor
    s: f32,
    /// sprite, plane: half width, half height; line: length, back and front half width
    size: [f32; 3],
    /// a line's back and front colour, the same for the others
    col: [[f32; 4]; 2],
    angle: f32,
    spin: f32,
    timer: f32,
    frame: usize,
    flip: [bool; 2],
}

/// An emitter, or what an emitter or a dying particle spawns into: particles, or nested emitters.
#[derive(Default)]
struct Slot {
    /// the node's file offset
    node: usize,
    emitter: Option<Emitter>,
    /// particles owed by the emitter's rate
    owed: f32,
    nested: usize,
    pending: Vec<Particle>,
    alive: Vec<Particle>,
    /// where its particles' deaths spawn
    child: Option<usize>,
    /// spawns no more, and goes when empty (0x4000); gone (0x8000)
    closed: bool,
    gone: bool,
}

pub struct Effect {
    file: Rc<Vec<u8>>,
    slots: Vec<Slot>,
    rng: Rng,
    pub scale: f32,
}

fn kind(d: &[u8], n: usize) -> u16 {
    u16_at(d, n + 2)
}
fn vec3(d: &[u8], o: usize) -> Vec3 {
    Vec3::new(f32_at(d, o), f32_at(d, o + 4), f32_at(d, o + 8))
}
fn quat(d: &[u8], o: usize) -> Quat {
    Quat::from_xyzw(
        f32_at(d, o),
        f32_at(d, o + 4),
        f32_at(d, o + 8),
        f32_at(d, o + 12),
    )
}
/// The nodes from offset `o` on, by their sibling links.
fn siblings(d: &[u8], o: u32) -> impl Iterator<Item = usize> {
    let next = |o: usize| (o != 0).then_some(o);
    std::iter::successors(next(o as usize), move |&n| {
        next(u32_at(d, n + 0x18) as usize)
    })
}
fn children(d: &[u8], n: usize) -> impl Iterator<Item = usize> {
    siblings(d, u32_at(d, n + 0x14))
}
/// A drawable's offsets that differ by type: what a plane's quaternion and axis shift, and the blend field that its
/// texture, UV and frame fields follow.
fn fields(d: &[u8], n: usize) -> (usize, usize) {
    match kind(d, n) {
        0x202 => (n, n + 0x78),
        0x203 => (n + 0x10, n + 0x80),
        _ => (n, n + 0x7C),
    }
}

impl Effect {
    /// FUN_000dc224. `file` is an `.ame`; one seed always plays the same way (the game's sequence is not known).
    pub fn new(file: Vec<u8>, seed: u32) -> Effect {
        assert_eq!(&file[..4], b"#AME", "not an #AME");
        let d = Rc::new(file);
        // each node once: a link back would never end (the 12 files are trees of 17 nodes at most)
        let (mut seen, mut todo) = (std::collections::HashSet::new(), vec![u32_at(&d, 0x0C) as usize]);
        while let Some(n) = todo.pop() {
            if n != 0 {
                assert!(seen.insert(n) && seen.len() <= POOL, "#AME: a node linked twice, or too many");
                todo.extend([0x14, 0x18].map(|o| u32_at(&d, n + o) as usize));
            }
        }
        let mut fx = Effect {
            file: d.clone(),
            slots: vec![],
            rng: Rng(seed),
            scale: 1.0,
        };
        for n in siblings(&d, u32_at(&d, 0x0C)) {
            if kind(&d, n) >> 8 == 1 {
                fx.emitter(n, [Vec3::ZERO; 4], None);
            } else {
                // a drawable at the top: one particle (FUN_000d9dbc)
                let s = fx.slot(n);
                fx.slots[s].closed = true;
                fx.spawn(s, [Vec3::ZERO; 4], None);
            }
        }
        fx
    }

    /// No emitter and no particle left (effect+0x64 < 0).
    pub fn over(&self) -> bool {
        self.slots.iter().all(|s| s.gone)
    }

    /// A random byte (FUN_000e9aec(8)).
    fn byte(&mut self) -> f32 {
        (self.rng.next() & 0xFF) as f32
    }

    /// The field at `o` plus a random part of the one after it.
    fn ranged(&mut self, d: &[u8], o: usize) -> f32 {
        f32_at(d, o) + self.byte() / 255.0 * f32_at(d, o + 4)
    }

    /// A slot for node `n`, after the one its particles' deaths fill (FUN_000d9e98).
    fn slot(&mut self, n: usize) -> usize {
        let d = self.file.clone();
        let child = (kind(&d, n) >> 8 == 2)
            .then(|| children(&d, n).find(|&c| kind(&d, c) >> 8 == 2))
            .flatten()
            .map(|c| self.slot(c));
        self.slots.push(Slot {
            node: n,
            child,
            ..Slot::default()
        });
        self.slots.len() - 1
    }

    /// A running emitter, then its slots (FUN_000d9c90). `at` = offset, added velocity, the spawner's position and
    /// velocity.
    fn emitter(&mut self, n: usize, [offs, add, pos, vel]: [Vec3; 4], within: Option<usize>) {
        let d = self.file.clone();
        let f = |o| f32_at(&d, n + o);
        let me = self.slots.len();
        self.slots.push(Slot {
            node: n,
            ..Slot::default()
        });
        let slots = children(&d, n)
            .filter(|&c| matches!(kind(&d, c) >> 8, 1 | 2))
            .map(|c| self.slot(c))
            .collect();
        self.slots[me].emitter = Some(Emitter {
            age: -f(0x48),
            pos: pos + offs + vec3(&d, n + 0x20),
            vel: f(0x40) * vel + add,
            a: f(0x64)
                * if kind(&d, n) == 0x102 {
                    self.scale
                } else {
                    1.0
                },
            b: f(0x6C) * self.scale,
            slots,
            within,
        });
    }

    /// Spawns into slot `s` (FUN_000d9fbc): `at` as for `emitter`, `dead` = the particle whose death spawns.
    fn spawn(&mut self, s: usize, at: [Vec3; 4], dead: Option<&Particle>) {
        let (d, n) = (self.file.clone(), self.slots[s].node);
        if kind(&d, n) >> 8 == 1 {
            self.slots[s].nested += 1;
            return self.emitter(n, at, Some(s));
        }
        let [offs, add, pos, vel] = at;
        let (b, t) = fields(&d, n);
        let flags = u32_at(&d, n + 4);
        let line = kind(&d, n) == 0x202;
        let turns = kind(&d, n) == 0x201;
        let s_ = if line { 1.0 } else { self.ranged(&d, b + 0x50) };
        let mut p = Particle {
            age: -f32_at(&d, b + 0x4C),
            pos: pos + offs + vec3(&d, n + 0x20),
            vel: f32_at(&d, b + 0x44) * vel + add,
            s: s_,
            size: [0.0; 3],
            col: [[0.0; 4]; 2],
            angle: if turns {
                self.ranged(&d, n + 0x68)
            } else {
                0.0
            },
            spin: if turns { f32_at(&d, n + 0x70) } else { 0.0 },
            timer: 0.0,
            frame: 0,
            flip: [false; 2],
        };
        if turns && flags & 4 != 0 && self.byte() < 128.0 {
            p.spin = -p.spin;
        }
        if flags & 0x80000 != 0 {
            p.frame = self.rng.next() as usize % u32_at(&d, t + 0x24) as usize;
        }
        for k in 0..2 {
            // a death's child keeps the flip (FUN_000dc7c8; a chain's links share their type and flips)
            p.flip[k] = flags >> (17 + k) & 1 != 0
                && dead.map_or_else(|| self.byte() < 128.0, |q| q.flip[k]);
        }
        // the sizes before the first update are not scaled by the effect
        shape(&d, n, &mut p, 0.0, 1.0);
        let slot = &mut self.slots[s];
        if p.age >= 0.0 {
            &mut slot.alive
        } else {
            &mut slot.pending
        }
        .push(p);
    }

    /// One update (FUN_000dc424), once a scene frame. Emitters that start on the way are updated too.
    pub fn update(&mut self) {
        let mut i = 0;
        while i < self.slots.len() {
            let s = &mut self.slots[i];
            if s.closed && s.nested + s.pending.len() + s.alive.len() == 0 {
                s.gone = true;
                if let Some(c) = s.child {
                    self.slots[c].closed = true;
                }
            }
            if !self.slots[i].gone {
                if let Some(e) = self.slots[i].emitter.take() {
                    self.emit(i, e);
                } else if kind(&self.file, self.slots[i].node) >> 8 == 2 {
                    self.particles(i);
                }
            }
            i += 1;
        }
    }

    /// FUN_000dcb54, FUN_000dceb0, FUN_000dd3bc, FUN_000dd920
    fn emit(&mut self, i: usize, mut e: Emitter) {
        let (d, n) = (self.file.clone(), self.slots[i].node);
        let f = |o| f32_at(&d, n + o);
        e.age += 1.0;
        if e.age > 0.0 {
            if f(0x44) != -1.0 && f(0x44) <= e.age {
                for &s in &e.slots {
                    self.slots[s].closed = true;
                }
                if let Some(s) = e.within {
                    self.slots[s].nested -= 1;
                }
                self.slots[i].gone = true;
                return;
            }
            e.pos += e.vel * DT;
            // without a rate a surface's sides and a circle's radius follow the effect's scale
            match kind(&d, n) {
                0x102 if f(0x68) == 0.0 && f(0x70) == 0.0 => {
                    (e.a, e.b) = (f(0x64) * self.scale, f(0x6C) * self.scale);
                }
                0x103 if f(0x70) == 0.0 => (e.a, e.b) = (e.a + f(0x68) * DT, f(0x6C) * self.scale),
                0x102 | 0x103 => (e.a, e.b) = (e.a + f(0x68) * DT, e.b + f(0x70) * DT),
                _ => e.a += f(0x68) * DT,
            }
            let held = |s: &Slot| s.nested + s.pending.len() + s.alive.len();
            let mut room = POOL.saturating_sub(self.slots.iter().map(held).sum());
            // shortcut: a nested emitter's slots stay in the list once it is gone, so the list has a limit of its own
            // (port-only); a real file reaches 362 at most
            for &s in &e.slots {
                self.slots[s].owed += f(0x60).min(POOL as f32);
                while self.slots[s].owed >= 1.0 {
                    let full = self.slots.len() >= 4 * POOL;
                    let slot = &mut self.slots[s];
                    slot.owed -= 1.0;
                    if room > 0 && !full && (held(slot) as f32) < f(0x5C) {
                        room -= 1;
                        let (offs, dir) = self.place(n, &e);
                        let add = dir * self.ranged(&d, n + 0x54);
                        self.spawn(s, [offs, add, e.pos, e.vel], None);
                    }
                }
            }
        }
        self.slots[i].emitter = Some(e);
    }

    /// Where an emitter spawns, from its position, and in which direction.
    fn place(&mut self, n: usize, e: &Emitter) -> (Vec3, Vec3) {
        let d = self.file.clone();
        let edge = u32_at(&d, n + 4) & 1 != 0;
        let (point, dir) = match kind(&d, n) {
            0x100 => {
                let mut r = || self.byte() / 256.0 - 0.5;
                (Vec3::ZERO, Vec3::new(r(), r(), r()).normalize_or(Vec3::Y))
            }
            0x101 => {
                let c = e.a.to_radians().cos();
                let y = self.byte() / 256.0 * (1.0 - c) + c;
                let (sin, cos) = (self.byte() * 0.5).sin_cos();
                let r = (1.0 - y * y).max(0.0).sqrt();
                (Vec3::ZERO, Vec3::new(r * cos, y, r * sin))
            }
            0x102 => {
                let mut x = (self.byte() / 255.0 - 0.5) * e.a;
                let mut z = (self.byte() / 255.0 - 0.5) * e.b;
                if edge {
                    let (side, r) = (if self.byte() < 128.0 { -0.5 } else { 0.5 }, self.byte());
                    *(if r < 128.0 { &mut z } else { &mut x }) =
                        side * if r < 128.0 { e.b } else { e.a };
                }
                (Vec3::new(x, 0.0, z), Vec3::Y)
            }
            _ => {
                let r = if edge { e.b } else { self.byte() / 255.0 * e.b };
                let turn = (self.rng.next() & 0xFFFF) as f32 / 65536.0;
                let (sin, cos) = (turn * std::f32::consts::TAU).sin_cos();
                let out = Vec3::new(sin, 0.0, cos);
                let tilt = e.a.to_radians();
                (out * r, Vec3::Y * tilt.cos() + out * tilt.sin())
            }
        };
        // only the directional emitter's distance is not scaled (FUN_000dceb0)
        let scale = if kind(&d, n) == 0x101 {
            1.0
        } else {
            self.scale
        };
        let dist = self.ranged(&d, n + 0x4C) * scale;
        let q = if kind(&d, n) == 0x100 {
            Quat::IDENTITY
        } else {
            quat(&d, n + 0x30)
        };
        (q * (point + dir * dist), q * dir)
    }

    /// A drawable slot's particles (FUN_000de0f4, FUN_000de7e0, FUN_000dee08, FUN_000df5b0), then its modifiers
    /// (FUN_000dbd80 .. FUN_000dc0fc).
    fn particles(&mut self, i: usize) {
        let (d, n) = (self.file.clone(), self.slots[i].node);
        let (b, t) = fields(&d, n);
        let slot = &mut self.slots[i];
        for p in &mut slot.pending {
            p.age += 1.0;
        }
        let (now, wait): (Vec<_>, Vec<_>) = slot.pending.drain(..).partition(|p| p.age > 0.0);
        slot.pending = wait;
        slot.alive.extend(now.into_iter().map(|p| Particle {
            age: p.age - 1.0,
            ..p
        }));
        let mut alive = std::mem::take(&mut slot.alive);
        let child = slot.child;
        let life = f32_at(&d, b + 0x48);
        let frames = u32_at(&d, n + 4) & 0x8000 != 0;
        alive.retain_mut(|p| {
            p.age += 1.0;
            p.pos += p.vel * DT;
            if life >= 0.0 && life <= p.age {
                if let Some(c) = child {
                    self.spawn(c, [Vec3::ZERO, Vec3::ZERO, p.pos, p.vel], Some(p));
                }
                return false;
            }
            p.angle += p.spin * DT;
            if frames {
                p.timer += 1.0;
                if p.timer >= f32_at(&d, t + 0x28 + 20 * p.frame) {
                    p.timer = 0.0;
                    p.frame = (p.frame + 1) % u32_at(&d, t + 0x24) as usize;
                }
            }
            shape(
                &d,
                n,
                p,
                if life < 0.0 { 0.0 } else { p.age / life },
                self.scale,
            );
            true
        });
        for m in children(&d, n) {
            let v = vec3(&d, m + 0x20) * f32_at(&d, m + 0x30) * DT;
            for p in &mut alive {
                match kind(&d, m) {
                    0x301 => p.pos += v,
                    0x305 => {
                        let mut r = || self.byte() / 255.0 - 0.5;
                        p.pos += v * Vec3::new(r(), r(), r());
                    }
                    _ => {}
                }
            }
        }
        self.slots[i].alive = alive;
    }

    /// Each slot's living particles as triangles: vertices, texture, material flags, GE blend function (FUN_000da75c,
    /// FUN_000daaf0, FUN_000daf7c, FUN_000db34c), the effect placed at `origin`. `view` is the camera's view matrix.
    pub fn draws(&self, view: Mat4, origin: Vec3) -> Vec<(Vec<Vertex>, i32, u32, u32)> {
        let d = &self.file;
        let [x, y, back] = [0, 1, 2].map(|k| view.row(k).truncate());
        let eye = view.inverse().w_axis.truncate();
        let mut out = vec![];
        for s in self.slots.iter().filter(|s| !s.alive.is_empty()) {
            let n = s.node;
            let (b, t) = fields(d, n);
            let mut verts = vec![];
            for p in &s.alive {
                let c = origin + p.pos + back * f32_at(d, b + 0x40);
                let [w, h, _] = p.size;
                // top left, top right, bottom left, bottom right
                let corners = match kind(d, n) {
                    0x202 => {
                        let dir = p.vel.normalize_or_zero();
                        let (q, side) =
                            (c + dir * p.size[0], dir.cross(c - eye).normalize_or_zero());
                        let [bk, fr] = [side * p.size[1], side * p.size[2]];
                        [q + fr, q - fr, c + bk, c - bk]
                    }
                    k => {
                        let (r, u) = if k == 0x203 {
                            let q = quat(d, n + 0x30);
                            (q * Vec3::X, q * Vec3::Y)
                        } else {
                            let (sin, cos) = (-p.angle).sin_cos();
                            (x * cos - y * sin, x * sin + y * cos)
                        };
                        let (r, u) = (r * w, u * h);
                        [c - r + u, c + r + u, c - r - u, c + r - u]
                    }
                };
                let flags = u32_at(d, n + 4);
                let uv = match flags {
                    _ if flags & 0x8000 != 0 => Some(t + 0x2C + 20 * p.frame),
                    _ if flags & 0x2000 != 0 => Some(t + 8),
                    _ => None,
                };
                let mut uv = uv.map_or([0.0, 0.0, 1.0, 1.0], |o| {
                    std::array::from_fn(|k| f32_at(d, o + 4 * k))
                });
                for k in 0..2 {
                    if p.flip[k] {
                        uv.swap(k, k + 2);
                    }
                }
                verts.extend([0, 1, 2, 2, 1, 3].map(|k| Vertex {
                    pos: corners[k].into(),
                    nrm: [0.0, 1.0, 0.0],
                    uv: [uv[2 * (k & 1)], uv[1 + 2 * (k >> 1)]],
                    col: p.col[(k < 2) as usize],
                }));
            }
            // every drawable blends, tests depth, writes none and has no fog (state bit 4 stays 0)
            let tex = i32_at(d, t + 4) >> 16;
            out.push((verts, tex, 1 << 31 | 1 << 5, u32_at(d, t)));
        }
        out
    }
}

/// The size and colour at `k` of a particle's life.
fn shape(d: &[u8], n: usize, p: &mut Particle, k: f32, scale: f32) {
    let (b, t) = fields(d, n);
    let line = kind(d, n) == 0x202;
    // start and end pairs: from the length on for a line, from the half width on for the others
    let first = if line { n + 0x50 } else { b + 0x58 };
    for (j, v) in p.size.iter_mut().take(if line { 3 } else { 2 }).enumerate() {
        let (from, to) = (f32_at(d, first + 8 * j), f32_at(d, first + 8 * j + 4));
        *v = (from + (to - from) * k) * p.s * scale;
    }
    for (j, col) in p.col.iter_mut().enumerate() {
        let o = if line { t - 16 + 8 * j } else { t - 8 };
        // bytes, rounded down (vf2iz, vi2uc)
        *col = std::array::from_fn(|c| {
            let (from, to) = (d[o + c] as f32, d[o + 4 + c] as f32);
            (from + (to - from) * k).trunc() / 255.0
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// (type, first child, next sibling, (offset, value) fields), links as node numbers
    type Node<'a> = (u16, u32, u32, &'a [(usize, f32)]);

    /// A file of nodes 0x100 apart.
    fn file(nodes: &[Node]) -> Vec<u8> {
        let mut d = vec![0u8; 0x40 + 0x100 * nodes.len()];
        d[..4].copy_from_slice(b"#AME");
        d[0x0C] = 0x40;
        let at = |n: u32| if n == 0 { 0 } else { 0x40 + 0x100 * (n - 1) };
        for (i, (kind, child, next, fields)) in nodes.iter().enumerate() {
            let o = 0x40 + 0x100 * i;
            d[o + 2..o + 4].copy_from_slice(&kind.to_le_bytes());
            d[o + 0x14..o + 0x18].copy_from_slice(&at(*child).to_le_bytes());
            d[o + 0x18..o + 0x1C].copy_from_slice(&at(*next).to_le_bytes());
            for (f, v) in *fields {
                d[o + f..o + f + 4].copy_from_slice(&v.to_le_bytes());
            }
        }
        d
    }

    #[test]
    #[should_panic(expected = "linked twice")]
    fn a_link_back_is_refused() {
        Effect::new(file(&[(0x102, 2, 1, &[]), (0x200, 0, 0, &[])]), 1);
    }

    #[test]
    fn a_huge_rate_fills_the_pool_only() {
        let emitter: &[(usize, f32)] = &[(0x44, -1.0), (0x5C, 1e9), (0x60, 1e9)];
        let mut fx = Effect::new(file(&[(0x102, 2, 0, emitter), (0x200, 0, 0, &[(0x48, 5.0)])]), 1);
        fx.update();
        assert_eq!(fx.slots.iter().map(|s| s.pending.len() + s.alive.len()).sum::<usize>(), POOL);
    }

    /// Emitters that an emitter spawns, each over at once: their slots do not pile up without end.
    #[test]
    fn nested_emitters_do_not_pile_up() {
        let outer: &[(usize, f32)] = &[(0x44, -1.0), (0x5C, 1e9), (0x60, 1e9)];
        let nested = file(&[(0x102, 2, 0, outer), (0x102, 3, 0, &[]), (0x200, 0, 0, &[(0x48, 5.0)])]);
        let mut fx = Effect::new(nested, 1);
        for _ in 0..50 {
            fx.update();
        }
        assert!((POOL..=4 * POOL + 2).contains(&fx.slots.len()), "{}", fx.slots.len());
    }

    #[test]
    fn particles_live_and_die() {
        // the "?" of resource 3: a sprite after 53 updates, its successors where it dies. In KYM scene 62 it starts on
        // frame 114, so it shows from 167
        let sprites = file(&[
            (0x200, 2, 0, &[(0x48, 5.0), (0x4C, 53.0)]),
            (0x200, 3, 0, &[(0x48, 20.0)]),
            (0x200, 0, 0, &[(0x48, 5.0)]),
        ]);
        let mut fx = Effect::new(sprites, 1);
        let shown: Vec<bool> = (0..90)
            .map(|_| {
                fx.update();
                !fx.draws(Mat4::IDENTITY, Vec3::ZERO).is_empty()
            })
            .collect();
        assert_eq!(shown.iter().position(|&s| s), Some(53));
        // 4 + 20 + 5 updates: a death's child shows from that update on
        assert_eq!(shown.iter().filter(|&&s| s).count(), 29);
        assert!(fx.over());

        // an emitter keeps at most 3 alive for 10 updates, then goes with its last particle
        let emitter = file(&[
            (0x101, 2, 0, &[(0x44, 10.0), (0x5C, 3.0), (0x60, 1.0)]),
            (0x200, 0, 0, &[(0x48, 4.0)]),
        ]);
        let mut fx = Effect::new(emitter, 1);
        let alive: Vec<usize> = (0..14)
            .map(|_| {
                fx.update();
                fx.slots[1].alive.len()
            })
            .collect();
        assert_eq!(alive[..4], [1, 2, 3, 2]);
        assert!(alive.iter().all(|&n| n <= 3) && alive[13] == 0 && fx.over());
    }
}
