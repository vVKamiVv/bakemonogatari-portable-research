// SPDX-License-Identifier: MPL-2.0
//! Readers for the game's files. Formats: docs/model-format.md, motion-format.md, camera-format.md,
//! stage-format.md. Python reference decoders: tools/scripts/amo_export.py, amc_dump.py, stage_dump.py.
use glam::{Mat3, Mat4, Quat, Vec3};
use std::collections::HashMap;

pub fn u16_at(d: &[u8], o: usize) -> u16 {
    u16::from_le_bytes([d[o], d[o + 1]])
}
pub fn u32_at(d: &[u8], o: usize) -> u32 {
    u32::from_le_bytes(d[o..o + 4].try_into().unwrap())
}
pub fn i32_at(d: &[u8], o: usize) -> i32 {
    u32_at(d, o) as i32
}
pub fn f32_at(d: &[u8], o: usize) -> f32 {
    f32::from_bits(u32_at(d, o))
}
fn vec3_at(d: &[u8], o: usize) -> Vec3 {
    Vec3::new(f32_at(d, o), f32_at(d, o + 4), f32_at(d, o + 8))
}

/// Counts `n` more records of a file against `left`, which starts at the file's size. Records that share their data
/// would grow a damaged file into gigabytes; no real file comes near its size (all checked, test 99).
fn count(left: &mut usize, n: usize) {
    *left = left.checked_sub(n).expect("a damaged file: its records share their data");
}

/// `#AMB` container -> its entries.
pub fn amb_entries(d: &[u8]) -> Vec<&[u8]> {
    assert_eq!(&d[..4], b"#AMB", "not an #AMB");
    let (entries, table) = (u32_at(d, 0x10) as usize, u32_at(d, 0x14) as usize);
    let mut left = d.len();
    (0..entries)
        .map(|i| {
            let (off, size) = (
                u32_at(d, table + 16 * i) as usize,
                u32_at(d, table + 16 * i + 4) as usize,
            );
            count(&mut left, size);
            &d[off..off + size]
        })
        .collect()
}

/// The EBOOT's file registry: category -> list of file IDs (FUN_00005fec). Static address 0x174E14, file
/// offset = static + 0xC0 in the decrypted ELF.
/// The decrypted EBOOT; its file registry (category, index) -> file ID.
pub struct Registry(pub Vec<u8>);
impl Registry {
    pub fn new(eboot: Vec<u8>) -> Self {
        Registry(eboot)
    }
    pub fn get(&self, cat: usize, idx: usize) -> u32 {
        let list = u32_at(&self.0, 0x174E14 + 4 * cat + 0xC0) as usize;
        u32_at(&self.0, list + 4 * idx + 0xC0)
    }
    /// The movie (an `exrom.cpk` ID) and its sound FUN_0007a784(a, b, c) plays: s32 tables [12][4][3] at 0x151FB0
    /// (movies) and 0x1521F0 (sounds), -1 for none (docs/menus.md#story-movies).
    pub fn movie(&self, a: usize, b: usize, c: usize) -> Option<(u32, Option<u32>)> {
        if a >= 12 || b >= 4 || c >= 3 {
            return None;
        }
        let at = |t: usize| u32_at(&self.0, t + 4 * (a * 12 + b * 3 + c) + 0xC0) as i32;
        let (m, s) = (at(0x151FB0), at(0x1521F0));
        (m >= 0).then_some((m as u32, (s >= 0).then_some(s as u32)))
    }
}

// ---------------------------------------------------------------- models

#[repr(C)]
#[derive(Clone, Copy, Default, bytemuck::Pod, bytemuck::Zeroable)]
pub struct Vertex {
    pub pos: [f32; 3],
    pub nrm: [f32; 3],
    pub uv: [f32; 2],
    pub col: [f32; 4],
}

pub struct Draw {
    pub node: usize,
    /// the mesh's middle in its node's space (material +0x00), which the transparent pass sorts by
    pub centre: Vec3,
    pub texture: i32,
    pub flags: u32,
    /// material ambient colour RGBA (material + 0x18, GE 0x55/0x58), used when lighting is on
    pub ambient: [f32; 4],
    /// GE blend function (material + 0x34, command 0xDF) when flag bit 5 blends: 0x32 alpha, 0xA2 additive
    pub blend: u32,
    pub verts: Vec<Vertex>,
    /// AMG-relative offset of each vertex's normal field (what skin entries point at), if it has one.
    pub src: Vec<Option<u32>>,
}

pub struct SkinEntry {
    pub pos: Vec3,
    pub nrm: Vec3,
    pub dests: Vec<u32>,
}

pub struct Node {
    pub parent: Option<usize>,
    pub rot: Quat,
    pub pos: Vec3,
    pub scale: Vec3,
    /// (weight, entries) groups: each skinned vertex is in exactly one group of one bone.
    pub skin: Vec<(f32, Vec<SkinEntry>)>,
}

pub struct Model {
    pub nodes: Vec<Node>,
    pub draws: Vec<Draw>,
    /// (node, slot) -> the meshes of a swappable part's variant (slot list entries outside AMG 0); rigid, drawn
    /// with the node's matrix
    pub variants: HashMap<(usize, i32), Vec<Draw>>,
    /// the attach slots: the first node whose name ends with each `PARTS` suffix (FUN_000292fc)
    pub parts: [Option<usize>; 31],
    /// each node's name, which a motion's nodes are matched by (`Motion::sample`)
    pub names: Vec<Vec<u8>>,
}

/// The attach slots' node name suffixes (0x1761C8). FACE_SET and the motions' face keys switch the first 5; the
/// bone cameras and PARTICLE_ATTACH name any.
const PARTS: [&str; 31] = [
    "_EYE", "_FACE", "_THIN", "_LHAND", "_RHAND", "_WAIST", "_LLEGROT", "_LLEG2", "_LFOOT1", "_RLEGROT",
    "_RLEG2", "_RFOOT1", "_STMC", "_CHEST", "_NECK", "_HEAD", "_LCHN", "_LARMROT", "_LARM2", "_LHANDROT",
    "_RCHIN", "_RARMROT", "_RARM2", "_RHANDROT", "_BODY", "_HAIRF01", "_HAIRF02", "_HAIRF03", "_HAIRF04",
    "_HAIRF05", "_HAIR",
];

/// One node's motion values at a frame (absent = bind value).
#[derive(Default, Clone, Copy)]
pub struct NodePose {
    pub rot: Option<Quat>,
    pub trans: Option<Vec3>,
    pub scale: Option<Vec3>,
}

impl Model {
    /// `#AMO` -> node tree (AMG 0) and the default meshes.
    pub fn parse(d: &[u8]) -> Model {
        assert_eq!(&d[..4], b"#AMO", "not an #AMO");
        let a = u32_at(d, u32_at(d, 0x1C) as usize) as usize; // AMG 0
        assert_eq!(&d[a..a + 4], b"#AMG");
        let (records, rec0) = (u32_at(d, a + 0x10) as usize, u32_at(d, a + 0x14) as usize);
        let (mut nodes, mut draws) = (Vec::new(), Vec::new());
        let mut left = d.len();
        for r in 0..records {
            let rec = a + rec0 + 0x50 * r;
            let rot = Quat::from_xyzw(
                f32_at(d, rec),
                f32_at(d, rec + 4),
                f32_at(d, rec + 8),
                f32_at(d, rec + 12),
            );
            let (block, parent) = (
                u32_at(d, rec + 0x34) as usize,
                u32_at(d, rec + 0x40) as usize,
            );
            let (mats, skin) = (
                u32_at(d, a + block + 4) as usize,
                u32_at(d, a + block + 12) as usize,
            );
            let mut groups = Vec::new();
            if skin != 0 {
                for gi in 0..u32_at(d, a + skin) as usize {
                    count(&mut left, 1);
                    let g = a + u32_at(d, a + skin + 4 + 4 * gi) as usize;
                    let (w, n) = (f32_at(d, g), u32_at(d, g + 4) as usize);
                    let entries = (0..n)
                        .map(|ei| {
                            let e = a + u32_at(d, g + 12 + 4 * ei) as usize;
                            let k = u32_at(d, e + 0x1C) as usize;
                            count(&mut left, k.max(1));
                            SkinEntry {
                                pos: vec3_at(d, e),
                                nrm: vec3_at(d, e + 16),
                                dests: (0..k).map(|i| u32_at(d, e + 0x20 + 4 * i)).collect(),
                            }
                        })
                        .collect();
                    groups.push((w, entries));
                }
            }
            nodes.push(Node {
                parent: (parent != 0).then(|| (parent - rec0) / 0x50),
                rot,
                pos: vec3_at(d, rec + 0x10),
                scale: vec3_at(d, rec + 0x20),
                skin: groups,
            });
            if mats != 0 {
                draws.extend(mesh(d, a, a + mats, r, &mut left));
            }
        }
        // node table {id, slot list, ...} x 0x20; slot list = slots x {u32 AMG, u32 record id, u32 record, 0}
        let (ntab, amgs, slots, names) = (
            u32_at(d, 0x14) as usize,
            u32_at(d, 0x1C) as usize,
            u32_at(d, 0x20) as usize,
            u32_at(d, 0x24) as usize,
        );
        let mut variants = HashMap::new();
        for (n, node) in nodes.iter().enumerate().take(u32_at(d, 0x10) as usize) {
            let list = u32_at(d, ntab + 0x20 * n + 4) as usize;
            count(&mut left, slots);
            for s in 0..slots {
                let (amg, rec) = (
                    u32_at(d, list + 16 * s),
                    u32_at(d, list + 16 * s + 8) as usize,
                );
                if amg == 0 {
                    continue;
                }
                let a = u32_at(d, amgs + 4 * amg as usize) as usize;
                let mats = u32_at(d, a + u32_at(d, rec + 0x34) as usize + 4) as usize;
                let mut v = if mats != 0 {
                    mesh(d, a, a + mats, n, &mut left)
                } else {
                    Vec::new()
                };
                // a slot's mesh stands at its own record's position, not the node's (FUN_000e760c): the eyes' differ
                // in height. shortcut: right while the node is not turned or scaled, as no `_EYE` is
                let shift = vec3_at(d, rec + 0x10) - node.pos;
                for draw in &mut v {
                    draw.src.iter_mut().for_each(|s| *s = None); // offsets are relative to another AMG
                    draw.verts.iter_mut().for_each(|v| v.pos = (Vec3::from(v.pos) + shift).into());
                }
                variants.insert((n, s as i32), v);
            }
        }
        let node_names: Vec<Vec<u8>> = (0..nodes.len()).map(|n| name_at(d, names + 32 * n)).collect();
        let parts = PARTS.map(|suffix| (0..nodes.len()).find(|&n| node_names[n].ends_with(suffix.as_bytes())));
        Model {
            nodes,
            draws,
            variants,
            parts,
            names: node_names,
        }
    }

    /// World matrices of all nodes and the skinned (position, normal) of every skinned vertex, keyed by the
    /// AMG offset of its normal field. `pose[i]` = motion values of node i (docs/motion-format.md).
    pub fn pose(&self, pose: &[NodePose]) -> (Vec<Mat4>, HashMap<u32, (Vec3, Vec3)>) {
        let mut world: Vec<Mat4> = Vec::with_capacity(self.nodes.len());
        let mut skinned = HashMap::new();
        for (i, n) in self.nodes.iter().enumerate() {
            let p = pose.get(i).copied().unwrap_or_default();
            let local = |w: f32| {
                let rot = p.rot.map_or(n.rot, |q| nlerp(n.rot, q, w));
                Mat4::from_scale_rotation_translation(
                    p.scale.unwrap_or(n.scale),
                    rot,
                    n.pos + w * p.trans.unwrap_or(Vec3::ZERO),
                )
            };
            let parent = n.parent.map_or(Mat4::IDENTITY, |j| world[j]);
            world.push(parent * local(1.0));
            for (w, entries) in &n.skin {
                let m = parent * local(*w);
                let m3 = Mat3::from_mat4(m);
                for e in entries {
                    let (pos, nrm) = (m.transform_point3(e.pos), m3 * e.nrm);
                    for &dst in &e.dests {
                        skinned.insert(dst, (pos, nrm));
                    }
                }
            }
        }
        (world, skinned)
    }
}

/// Cross-fade step (FUN_000e5134 with weight < 1): every node moves from `prev` (the last shown pose) towards
/// `next` by w, lerping rotation, translation and scale. Absent values are the bind values. Like the game, the
/// rotation is not normalized here (`pose` normalizes it); normalizing each step drifts from the game by up to
/// 0.2 units.
pub fn blend_pose(nodes: &[Node], prev: &[NodePose], next: &[NodePose], w: f32) -> Vec<NodePose> {
    let full = |n: &Node, p: Option<&NodePose>| {
        let p = p.copied().unwrap_or_default();
        (
            p.rot.unwrap_or(n.rot),
            p.trans.unwrap_or(Vec3::ZERO),
            p.scale.unwrap_or(n.scale),
        )
    };
    nodes
        .iter()
        .enumerate()
        .map(|(i, n)| {
            let (ra, ta, sa) = full(n, prev.get(i));
            let (rb, tb, sb) = full(n, next.get(i));
            let rb = if ra.dot(rb) < 0.0 { -rb } else { rb };
            NodePose {
                rot: Some(ra * (1.0 - w) + rb * w),
                trans: Some(ta.lerp(tb, w)),
                scale: Some(sa.lerp(sb, w)),
            }
        })
        .collect()
}

fn nlerp(a: Quat, b: Quat, t: f32) -> Quat {
    let b = if a.dot(b) < 0.0 { -b } else { b };
    (a * (1.0 - t) + b * t).normalize()
}

/// Material list at `l` (absolute) -> draws with vertices expanded to triangle lists; `left` as for `count`.
fn mesh(d: &[u8], amg: usize, l: usize, node: usize, left: &mut usize) -> Vec<Draw> {
    let (materials, table) = (u32_at(d, l) as usize, u32_at(d, l + 4) as usize);
    let mut out = Vec::new();
    for m in 0..materials {
        let mat = l + u32_at(d, l + table + 4 * m) as usize;
        let mut draw = Draw {
            node,
            centre: vec3_at(d, mat),
            texture: i32_at(d, mat + 0x2C),
            flags: u32_at(d, mat + 0x28),
            ambient: std::array::from_fn(|k| d[mat + 0x18 + k] as f32 / 255.0),
            blend: u32_at(d, mat + 0x34),
            verts: Vec::new(),
            src: Vec::new(),
        };
        let mut c = mat + 0x40;
        loop {
            let (next, vaddr, vtype, prim) = (
                u32_at(d, c),
                u32_at(d, c + 4) as usize,
                u32_at(d, c + 8) & 0xFF_FFFF,
                u32_at(d, c + 12),
            );
            let (n, kind) = ((prim & 0xFFFF) as usize, (prim >> 16) & 7);
            count(left, n.max(1));
            // (stride, uv, colour, normal, position) byte offsets; PSP order texcoord, colour, normal, position
            let (stride, uv, col, nrm, pos) = match vtype {
                0x1E3 => (32, Some(0), None, Some(8), 20),
                0x19F => (24, Some(0), Some(8), None, 12),
                0x19C => (16, None, Some(0), None, 4),
                0x1E0 => (24, None, None, Some(0), 12),
                _ => panic!("vertex type {vtype:#x}"),
            };
            let base = l + vaddr;
            let read = |i: usize| {
                let v = base + i * stride;
                let rgba = col.map_or([1.0; 4], |o| {
                    std::array::from_fn(|k| d[v + o + k] as f32 / 255.0)
                });
                (
                    Vertex {
                        pos: vec3_at(d, v + pos).into(),
                        nrm: nrm.map_or([0.0, 1.0, 0.0], |o| vec3_at(d, v + o).into()),
                        uv: uv.map_or([0.0; 2], |o| [f32_at(d, v + o), f32_at(d, v + o + 4)]),
                        col: rgba,
                    },
                    nrm.map(|o| (v + o - amg) as u32),
                )
            };
            let tris: Vec<[usize; 3]> = match kind {
                3 => (0..n / 3).map(|t| [3 * t, 3 * t + 1, 3 * t + 2]).collect(),
                4 => (0..n.saturating_sub(2))
                    .map(|i| {
                        if i % 2 == 0 {
                            [i, i + 1, i + 2]
                        } else {
                            [i + 1, i, i + 2]
                        }
                    })
                    .collect(),
                _ => panic!("prim type {kind}"),
            };
            for t in tris {
                for i in t {
                    let (v, s) = read(i);
                    draw.verts.push(v);
                    draw.src.push(s);
                }
            }
            if next == 0 {
                break;
            }
            c = l + next as usize;
        }
        out.push(draw);
    }
    out
}

/// `#AMT` -> texture id -> (width, height, RGBA8).
pub fn textures(d: &[u8]) -> HashMap<i32, (u32, u32, Vec<u8>)> {
    assert_eq!(&d[..4], b"#AMT", "not an #AMT");
    let (entries, table) = (u32_at(d, 0x10) as usize, u32_at(d, 0x14) as usize);
    let mut left = d.len();
    let mut out = HashMap::new();
    for i in 0..entries {
        let o = u32_at(d, table + 4 * i) as usize;
        let (id, psm) = (i32_at(d, o), u32_at(d, o + 8));
        let (w, h) = (u16_at(d, o + 0x10) as usize, u16_at(d, o + 0x12) as usize);
        // swizzled: flags bit 31, TEXMODE bit 0 (FUN_000e9544); +0x1C is 0 in the 3 direct-colour textures
        let (pix, swizzled, clut) = (
            u32_at(d, o + 0x14) as usize,
            u32_at(d, o + 4) >> 31,
            u32_at(d, o + 0x24) as usize,
        );
        let bpp = match psm {
            3 => 32,
            4 => 4,
            5 => 8,
            _ => panic!("pixel format {psm}"),
        };
        let row = w * bpp / 8;
        count(&mut left, row * h);
        let raw = &d[pix..pix + row * h];
        // swizzled: 16-byte x 8-row blocks
        let byte = |x: usize, y: usize| {
            if swizzled != 0 {
                let (bx, by) = (x / 16, y / 8);
                raw[((by * (row / 16) + bx) * 8 + y % 8) * 16 + x % 16]
            } else {
                raw[y * row + x]
            }
        };
        let mut rgba = vec![0u8; w * h * 4];
        for y in 0..h {
            for x in 0..w {
                let px = &mut rgba[(y * w + x) * 4..][..4];
                match psm {
                    3 => {
                        px.copy_from_slice(&std::array::from_fn::<u8, 4, _>(|k| byte(x * 4 + k, y)))
                    }
                    _ => {
                        let idx = if psm == 4 {
                            (byte(x / 2, y) >> (4 * (x % 2))) & 15
                        } else {
                            byte(x, y)
                        } as usize;
                        px.copy_from_slice(&d[clut + 4 * idx..clut + 4 * idx + 4]);
                    }
                }
            }
        }
        out.insert(id, (w as u32, h as u32, rgba));
    }
    out
}

// ---------------------------------------------------------------- motions and cameras

/// A track: (kind, key times, key values as up to 3 floats). Shared by `#AMM` and `#AMC`.
type Track = (u16, Vec<u32>, Vec<[f32; 3]>);

/// The track at `t`; `left` as for `count`.
fn track(d: &[u8], t: usize, left: &mut usize) -> Track {
    let (kind, width, keys) = (u16_at(d, t), u16_at(d, t + 2), u16_at(d, t + 4) as usize);
    count(left, keys.max(1));
    let (times, values) = (u32_at(d, t + 8) as usize, u32_at(d, t + 12) as usize);
    let tt = (0..keys)
        .map(|k| match width {
            0 => d[times + k] as u32,
            1 => u16_at(d, times + 2 * k) as u32,
            _ => u32_at(d, times + 4 * k),
        })
        .collect();
    let vv = (0..keys)
        .map(|k| match kind {
            0 => std::array::from_fn(|i| {
                u16_at(d, values + 6 * k + 2 * i) as i16 as f32 * std::f32::consts::PI / 32768.0
            }),
            1..=4 => vec3_at(d, values + 12 * k).into(),
            _ => [f32_at(d, values + 4 * k), 0.0, 0.0],
        })
        .collect();
    (kind, tt, vv)
}

/// Key k at or before `frame` and the fraction towards key k+1.
fn find(tt: &[u32], frame: f32) -> (usize, usize, f32) {
    let k = tt
        .iter()
        .rposition(|&t| t as f32 <= frame.floor())
        .unwrap_or(0);
    if k + 1 >= tt.len() || frame <= tt[k] as f32 {
        return (k, k, 0.0);
    }
    (
        k,
        k + 1,
        ((frame - tt[k] as f32) / (tt[k + 1] - tt[k]) as f32).min(1.0),
    )
}

/// Motion rotation (radians) -> quaternion, R = Rz Ry Rx (FUN_000e5fd4).
pub fn euler_quat(a: [f32; 3]) -> Quat {
    let (sx, cx) = (a[0] / 2.0).sin_cos();
    let (sy, cy) = (a[1] / 2.0).sin_cos();
    let (sz, cz) = (a[2] / 2.0).sin_cos();
    Quat::from_xyzw(
        sx * cy * cz - cx * sy * sz,
        cx * sy * cz + sx * cy * sz,
        cx * cy * sz - sx * sy * cz,
        cx * cy * cz + sx * sy * sz,
    )
}

pub struct Motion {
    pub frames: u32,
    nodes: Vec<Vec<Track>>,
    /// node names (header 0x1C, 32 bytes each)
    names: Vec<Vec<u8>>,
}

/// A 32-byte name field up to its first NUL (empty when the field lies past the file's end).
fn name_at(d: &[u8], o: usize) -> Vec<u8> {
    let Some(b) = d.get(o..o.saturating_add(32)) else {
        return Vec::new();
    };
    b[..b.iter().position(|&c| c == 0).unwrap_or(32)].to_vec()
}

/// FUN_000e56fc: two node names match when they agree from their ends back to a '_' that both reach together (or
/// one name ends where the other has its '_'), so only the part after the last '_' counts (`XKYM_C00_EYE`
/// matches `KYM_EYE`); two empty names match. A read before a name's start is taken as 0 (the game reads the
/// byte before it, padding in the name tables).
pub fn names_match(a: &[u8], b: &[u8]) -> bool {
    let at = |s: &[u8], i: isize| if i >= 0 { s[i as usize] } else { 0 };
    let (mut i, mut j) = (a.len() as isize - 1, b.len() as isize - 1);
    if i >= 0 && j >= 0 {
        let (mut ca, mut cb) = (a[i as usize], b[j as usize]);
        loop {
            i -= 1;
            if ca != cb {
                return false;
            }
            ca = at(a, i);
            j -= 1;
            if ca == b'_' && j < 0 {
                return true;
            }
            cb = at(b, j);
            if (cb == b'_' && i < 0) || (ca == b'_' && cb == b'_') {
                return true;
            }
            if i < 0 || j < 0 {
                break;
            }
        }
    }
    i == j
}

impl Motion {
    pub fn parse(d: &[u8]) -> Motion {
        assert_eq!(&d[..4], b"#AMM", "not an #AMM");
        let (n, frames, table) = (
            u32_at(d, 0x18) as usize,
            u32_at(d, 0x20),
            u32_at(d, 0x24) as usize,
        );
        let mut left = d.len();
        let nodes = (0..n)
            .map(|i| {
                let (tracks, list) = (
                    u32_at(d, table + 8 * i) as usize,
                    u32_at(d, table + 8 * i + 4) as usize,
                );
                (0..tracks).map(|t| track(d, list + 16 * t, &mut left)).collect()
            })
            .collect();
        let names = (0..n).map(|i| name_at(d, u32_at(d, 0x1C) as usize + 32 * i)).collect();
        Motion { frames, nodes, names }
    }

    /// Each model node's values at a frame (FUN_000e6260): rotations nlerp, translation and scale lerp. A model
    /// node takes the first motion node whose name matches (FUN_000e4f28, `names_match`), else its bind values.
    pub fn sample(&self, model_names: &[Vec<u8>], frame: f32) -> Vec<NodePose> {
        model_names
            .iter()
            .map(|name| self.names.iter().position(|m| names_match(name, m)))
            .map(|k| {
                let Some(tracks) = k.and_then(|k| self.nodes.get(k)) else {
                    return NodePose::default();
                };
                let mut p = NodePose::default();
                for (kind, tt, vv) in tracks {
                    let (a, b, f) = find(tt, frame);
                    let lerp = Vec3::from(vv[a]).lerp(Vec3::from(vv[b]), f);
                    match kind {
                        0 => p.rot = Some(nlerp(euler_quat(vv[a]), euler_quat(vv[b]), f)),
                        1 => p.trans = Some(lerp),
                        _ => p.scale = Some(lerp),
                    }
                }
                p
            })
            .collect()
    }
}

#[derive(Clone, Copy, Debug)]
pub struct CameraState {
    pub eye: Vec3,
    pub target: Vec3,
    pub roll: f32,
    /// radians
    pub fov: f32,
}

impl CameraState {
    /// The camera as the game stores it (FUN_0000b744, FUN_0000bc08): the eye's distance, pitch and yaw from the target,
    /// both angles cut to whole 65536ths of a turn (FUN_0000b9cc, FUN_0000ba78). So each write moves the eye a little.
    pub fn stored(self) -> CameraState {
        let d = self.eye - self.target;
        // the game's own steps, to degrees and back: rounding decides which way an angle that is already whole goes
        use std::f32::consts::{PI, TAU};
        let cut = |a: f32| {
            let steps = (a * 360.0 / TAU * TAU / 360.0 * 32768.0 / PI) as i32;
            (steps as f32 * PI / 32768.0).sin_cos()
        };
        let (pitch, yaw) = (cut(d.y.atan2(d.x.hypot(d.z))), cut(d.x.atan2(d.z)));
        let v = Vec3::new(yaw.0 * pitch.1, pitch.0, yaw.1 * pitch.1);
        CameraState { eye: self.target + v * d.length(), ..self }
    }
}

pub struct CameraFile {
    shots: Vec<(u32, Vec<Track>)>,
}

impl CameraFile {
    pub fn parse(d: &[u8]) -> CameraFile {
        assert_eq!(&d[..4], b"#AMC", "not an #AMC");
        let (n, table) = (u32_at(d, 0x10) as usize, u32_at(d, 0x14) as usize);
        let mut left = d.len();
        let shots = (0..n)
            .map(|s| {
                let (frames, tracks, off) = (
                    u16_at(d, table + 8 * s) as u32,
                    u16_at(d, table + 8 * s + 2) as usize,
                    u32_at(d, table + 8 * s + 4) as usize,
                );
                (
                    frames,
                    (0..tracks).map(|t| track(d, off + 16 * t, &mut left)).collect(),
                )
            })
            .collect();
        CameraFile { shots }
    }

    pub fn frames(&self, shot: usize) -> u32 {
        self.shots[shot].0
    }

    /// A shot's camera at a frame (FUN_000d5e2c): linear keys; past the end the last key holds, FOV clamped.
    pub fn sample(&self, shot: usize, frame: f32) -> CameraState {
        let (frames, tracks) = &self.shots[shot];
        let mut c = CameraState {
            eye: Vec3::ZERO,
            target: Vec3::ZERO,
            roll: 0.0,
            fov: 0.6109,
        };
        for (kind, tt, vv) in tracks {
            let end = frame >= *frames as f32 - 1.0;
            let v = if end {
                Vec3::from(*vv.last().unwrap())
            } else {
                let (a, b, f) = find(tt, frame);
                Vec3::from(vv[a]).lerp(Vec3::from(vv[b]), f)
            };
            match kind {
                3 => c.eye = v,
                4 => c.target = v,
                5 => c.roll = v.x,
                6 => {
                    c.fov = if end {
                        v.x.clamp(0.08726647, 3.0543263)
                    } else {
                        v.x
                    }
                }
                _ => {}
            }
        }
        c
    }
}

// ---------------------------------------------------------------- character motion tables

/// `motion_no_<chr>.bin`: u32 count, then {u32 motion number, u32 flag} per scene motion index.
pub fn motion_numbers(d: &[u8]) -> Vec<u32> {
    records(d, 8).map(|o| u32_at(d, o)).collect()
}

/// A face key of a motion (`.bsk` event type 6): motion frame, face part (0 left hand, 1 right hand, 2 upper
/// face + eyes, 3 mouth), pattern.
pub type FaceKey = (u16, usize, i32);

/// `<CHR>.bsk` (registry category 8, battle index): motion number -> index in the character's motion list
/// (registry category 0x29 + battle index) and the motion's face keys. 0x10 count, 0x14 pointer table; each
/// 0x30-byte record's first u16 is the index (FUN_00028a2c), +0x28/+0x2C its event lists {s16 type, s16 count,
/// u32 entries}, 0x14-byte entries {u16 frame, u16, s32 part, s32 value, ...} (FUN_0002abec).
pub fn bsk_motions(d: &[u8]) -> Vec<Option<(u16, Vec<FaceKey>)>> {
    assert_eq!(&d[..4], b"#BSK", "not a #BSK");
    let (n, table) = (u32_at(d, 0x10) as usize, u32_at(d, 0x14) as usize);
    let mut left = d.len();
    (0..n)
        .map(|i| match u32_at(d, table + 4 * i) as usize {
            0 => None,
            p => {
                let (events, lists) = (u32_at(d, p + 0x28) as usize, u32_at(d, p + 0x2C) as usize);
                count(&mut left, events);
                let keys = (0..events)
                    .map(|l| lists + 8 * l)
                    .filter(|&l| u16_at(d, l) == 6)
                    .flat_map(|l| {
                        let e = u32_at(d, l + 4) as usize;
                        (0..u16_at(d, l + 2) as usize).map(move |k| e + 0x14 * k)
                    })
                    .inspect(|_| count(&mut left, 1))
                    .map(|e| (u16_at(d, e), i32_at(d, e + 4) as usize, i32_at(d, e + 8)))
                    .filter(|k| k.1 < 4)
                    .collect();
                Some((u16_at(d, p), keys))
            }
        })
        .collect()
}

/// One talk line: a 0x7E-byte record of a character's line file (u32 count, then records; FUN_0004adb0).
#[derive(Default)]
pub struct TalkLine {
    /// +0x08: 1-based index into the character's text file
    pub text: i16,
    /// +0x0A: frames each of the subtitle's first two pages shows (FUN_00037264; -1 on texts of one page)
    pub page: i16,
    /// +0x6E voice (index in the voice list), +0x70 lip-sync line, +0x72 mouth row
    pub voice: i16,
    pub lip: i16,
    pub row: i16,
    /// +0x74 the character's scene id, or < 0 and +0x76 a common scene id
    pub scene: i16,
    pub common: i16,
    /// +0x78 movie (registry category 28), -1 none
    pub movie: i16,
    /// +0x6A / +0x6C: the rows of RANDOM_MOTION's default-category tables for side 0 / side 1 (scene player
    /// +0x64 / +0x68)
    pub random_rows: [i16; 2],
    /// battle (docs/battle-flow.md#the-rules): +0x12 type, +0x14 strength (bar), +0x16 power (gauge)
    pub kind: i16,
    pub strength: i16,
    pub power: i16,
    /// +0x18: taken from the defender's gauge × the type factor (FUN_0003af30); −30 on KYM's line 214, else 0
    pub drain: i16,
    /// strength in percent against each battle character (FUN_0004d150; index 9 is unused: 100)
    pub against: [i16; 12],
    /// a combo line's extra percent against each battle character (the against column + 4)
    pub combo_pct: [i16; 12],
    /// combos (docs/battle-flow.md#combos): +0x1A gauge needed to start, +0x1C combo id (0 = none), +0x1D step,
    /// +0x1E button class
    pub cost: i16,
    pub combo: u8,
    pub step: i8,
    pub class: u8,
    /// interrupts (docs/battle-flow.md#drawing-and-the-cpus-choice): +0x1F a cut-in card (playable as one with gauge
    /// ≥ +0x1A), +0x20 can't be cut into, +0x22 a cut-in's strength percent
    pub cut_in: u8,
    pub uncut: i16,
    pub cut_pct: i16,
    /// bonus rule (docs/battle-flow.md#bonus-rules): +0x24 the rule, +0x25 its condition on the opponent, +0x26 its
    /// argument (rules 1–3: a column + 1 of the rule table)
    pub bonus: i8,
    pub cond: i8,
    pub bonus_arg: i16,
    /// the record's index in its line file
    pub index: u16,
}

/// line record offset of the strength percentage against each battle character
const AGAINST: [usize; 12] = [
    0x28, 0x2E, 0x34, 0x40, 0x46, 0x3A, 0x4C, 0x5E, 0x64, 0, 0x52, 0x58,
];

pub fn talk_lines(d: &[u8]) -> Vec<TalkLine> {
    let s = |r: usize, o: usize| u16_at(d, r + o) as i16;
    (0..u32_at(d, 0) as usize)
        .map(|i| (i, 4 + 0x7E * i))
        .map(|(i, r)| TalkLine {
            text: s(r, 0x08),
            page: s(r, 0x0A),
            voice: s(r, 0x6E),
            lip: s(r, 0x70),
            row: s(r, 0x72),
            scene: s(r, 0x74),
            common: s(r, 0x76),
            movie: s(r, 0x78),
            random_rows: [s(r, 0x6A), s(r, 0x6C)],
            kind: s(r, 0x12),
            strength: s(r, 0x14),
            power: s(r, 0x16),
            drain: s(r, 0x18),
            against: AGAINST.map(|o| if o == 0 { 100 } else { s(r, o) }),
            combo_pct: AGAINST.map(|o| if o == 0 { 100 } else { s(r, o + 4) }),
            cost: s(r, 0x1A),
            combo: d[r + 0x1C],
            step: d[r + 0x1D] as i8,
            class: d[r + 0x1E],
            cut_in: d[r + 0x1F],
            uncut: s(r, 0x20),
            cut_pct: s(r, 0x22),
            bonus: d[r + 0x24] as i8,
            cond: d[r + 0x25] as i8,
            bonus_arg: s(r, 0x26),
            index: i as u16,
        })
        .collect()
}

/// `scene_table_<chr>.bin`: u32 count, then 72-byte rows by scene id: word 0 the scene index, words 1-16 a
/// stage's own scene (stage s at word s + 1, used when 1 or more), word 17 the row of the reaction table that gives
/// side 1's scene (FUN_00066270). The scene for `stage` in each row.
pub fn scene_table(d: &[u8], stage: usize) -> Vec<i32> {
    (0..u32_at(d, 0) as usize)
        .map(|i| 4 + 72 * i)
        .map(|r| {
            let own = if stage < 16 { i32_at(d, r + 4 * (stage + 1)) } else { 0 };
            if own >= 1 { own } else { i32_at(d, r) }
        })
        .collect()
}

/// Text file: u32 count, then {u32 byte length, UTF-16LE text}.
pub fn strings(d: &[u8]) -> Vec<String> {
    let mut o = 4;
    (0..u32_at(d, 0))
        .map(|_| {
            let n = u32_at(d, o) as usize;
            let u: Vec<u16> = (0..n / 2).map(|k| u16_at(d, o + 4 + 2 * k)).collect();
            o += 4 + n;
            String::from_utf16_lossy(&u)
                .trim_end_matches('\0')
                .to_string()
        })
        .collect()
}

/// Lip-sync line `rom/clipper/<chr>/*.bip`: u32 count, then one 12-byte entry per frame {u16 frame, u16, s16 level,
/// s8 vowel 0-5, ...} (FUN_00061b30) -> (level, vowel). Level -96 = silence.
pub fn bip(d: &[u8]) -> Vec<(i16, i8)> {
    (0..u32_at(d, 0) as usize)
        .map(|i| 4 + 12 * i)
        .map(|e| (u16_at(d, e + 4) as i16, d[e + 6] as i8))
        .collect()
}

/// `rom/database/model_clipper_<chr>.bin` (char+0x208): the mouth pattern for a lip-sync level and vowel
/// (FUN_00063d40). After a u32, three level thresholds at +8, +0xC, +0x10, then rows of 4 patterns from +0x14,
/// 6 per mouth row (one per vowel); a level above threshold i picks column i + 1.
pub struct MouthTable {
    thresholds: [i32; 3],
    rows: Vec<[i32; 4]>,
}

impl MouthTable {
    pub fn parse(d: &[u8]) -> MouthTable {
        MouthTable {
            thresholds: std::array::from_fn(|i| i32_at(d, 8 + 4 * i)),
            rows: (0x14..d.len().saturating_sub(15))
                .step_by(16)
                .map(|o| std::array::from_fn(|i| i32_at(d, o + 4 * i)))
                .collect(),
        }
    }
    pub fn pattern(&self, row: i32, level: i16, vowel: i8) -> Option<i32> {
        let r = self
            .rows
            .get(usize::try_from(row * 6 + vowel as i32).ok()?)?;
        Some(
            r[self
                .thresholds
                .iter()
                .filter(|&&t| level as i32 > t)
                .count()],
        )
    }
}

/// Database table: u32 count, then rows of `cols` i32. ID08072 = CAMERA_ANIM's {slot, shot} (2 columns),
/// ID08076 = MOTION_PLAY_TABLE's motion indices, one column per battle character (12).
pub fn int_table(d: &[u8], cols: usize) -> Vec<Vec<i32>> {
    records(d, 4 * cols)
        .map(|o| (0..cols).map(|k| i32_at(d, o + 4 * k)).collect())
        .collect()
}

/// A character's hair shadow (docs/lighting.md#hair-shadows): shadow volumes on its bones, and a ball round the head
/// that darkens what lies in them.
pub struct HairShadow {
    /// `<CHR>_SVA.amb` in registry category 0x17
    pub file: usize,
    /// (attach slot, entry of the file)
    pub volumes: Vec<(usize, usize)>,
    pub radius: f32,
    pub color: [f32; 4],
}

/// Model `n`'s part of ID08071: rows of 10 words, a header {-1, file, x, y, z, radius, r, g, b, a}, then the volumes
/// {slot, entry, x, y, z, ...} up to a row {-1, -1}. The parts are in the order of the model numbers, but for the
/// first two (FUN_0002950c). The offsets x, y, z are 0 in every row.
pub fn hair_shadow(d: &[u8], n: usize) -> Option<HairShadow> {
    let rows = int_table(d, 10);
    let mut parts = rows.split(|r| r[0] == -1 && r[1] == -1);
    let (head, volumes) = parts.nth([1, 0].get(n).copied().unwrap_or(n))?.split_first()?;
    Some(HairShadow {
        file: head[1] as usize,
        volumes: volumes.iter().map(|r| (r[0] as usize, r[1] as usize)).collect(),
        radius: f32::from_bits(head[5] as u32),
        color: std::array::from_fn(|k| head[6 + k] as f32 / 255.0),
    })
}

// ---------------------------------------------------------------- stages

/// One part placement of a layout (STAGE_<STAGE>.amb entry), 68 bytes.
pub struct Placement {
    pub part: usize,
    pub shown: bool,
    pub cam_attached: bool,
    /// word 2: 0, or how the part turns to the camera, and follows it if attached (`placement_matrix`)
    pub mode: i32,
    pub scale: Vec3,
    pub pos: Vec3,
    pub rot_deg: Vec3,
    /// words 15 and 16 when word 14 is set: the texture offset a drawn frame adds (FUN_0002cb64)
    pub scroll: [f32; 2],
}

/// A stage part (32-byte record).
pub struct StagePart {
    /// entry in the stage's model bundle
    pub model: usize,
    /// its motion's file (registry category 4), looping from `start`
    pub anim: Option<usize>,
    /// 0 in every file but CTY's: -1 = where the scene manager's update counter stands (FUN_0002c888)
    pub start: f32,
    /// (tone of `es_s_btl`, motion frame) it plays each time round (FUN_000262d8)
    pub tone: Option<(i32, u32)>,
}

impl StagePart {
    /// The frame of its motion (`frames` long) `t` updates after its layout was applied on update `at`: the update
    /// that applies the layout also moves the motion on, to frame 1 (FUN_0002c438).
    pub fn frame(&self, frames: u32, at: u32, t: u32) -> u32 {
        // the remainder is by the timer's end - 1, frames - 2 (FUN_0002c888)
        let start = if self.start == -1.0 { at % frames.saturating_sub(2).max(1) } else { 0 };
        (start + t) % frames.max(1)
    }
}

pub struct Preset {
    pub camera: i32,
    pub layout: usize,
    pub clear: [u8; 3],
    pub fog: (f32, f32),
    pub fog_color: [u8; 3],
}

pub struct Stage {
    pub parts: Vec<StagePart>,
    pub layouts: Vec<Vec<Placement>>,
    pub presets: Vec<Preset>,
    /// camera ranges lo/hi for the 4 camera files
    pub ranges: [i32; 8],
    /// registry category 0x18 indices of the 4 camera files
    pub cams: Vec<u32>,
}

fn records(d: &[u8], size: usize) -> impl Iterator<Item = usize> + '_ {
    let n = u32_at(d, 0) as usize;
    assert_eq!(d.len(), 4 + n * size, "record size");
    (0..n).map(move |i| 4 + i * size)
}

impl Stage {
    /// Files: registry category 4, stage s + 0x20 parts, + 0x30 data, + 0x40 cameras, + 0x50 presets,
    /// + 0x60 layouts.
    pub fn parse(parts: &[u8], data: &[u8], cams: &[u8], presets: &[u8], layouts: &[u8]) -> Stage {
        Stage {
            parts: records(parts, 32)
                .map(|o| StagePart {
                    model: i32_at(parts, o + 4) as usize,
                    anim: usize::try_from(i32_at(parts, o + 8)).ok(),
                    start: f32_at(parts, o + 16),
                    tone: (f32_at(parts, o + 20) != 0.0)
                        .then(|| (f32_at(parts, o + 24) as i32, f32_at(parts, o + 28) as u32)),
                })
                .collect(),
            layouts: amb_entries(layouts)
                .into_iter()
                .map(|l| {
                    let mut placed: Vec<Placement> = records(l, 68)
                        .map(|o| Placement {
                            part: i32_at(l, o) as usize,
                            shown: i32_at(l, o + 4) != 0,
                            cam_attached: i32_at(l, o + 12) != 0,
                            mode: i32_at(l, o + 8),
                            scale: vec3_at(l, o + 20),
                            pos: vec3_at(l, o + 32),
                            rot_deg: vec3_at(l, o + 44),
                            scroll: match i32_at(l, o + 56) {
                                0 => [0.0; 2],
                                _ => [f32_at(l, o + 60), f32_at(l, o + 64)],
                            },
                        })
                        .collect();
                    // shown is kept per part, so a part's last placement decides for all (FUN_0002c888; NSN layouts
                    // 18 and 20 place one shown and hidden)
                    let last: HashMap<_, _> = placed.iter().map(|p| (p.part, p.shown)).collect();
                    placed.iter_mut().for_each(|p| p.shown = last[&p.part]);
                    placed
                })
                .collect(),
            presets: records(presets, 44)
                .map(|o| Preset {
                    camera: i32_at(presets, o),
                    layout: i32_at(presets, o + 4) as usize,
                    clear: std::array::from_fn(|k| i32_at(presets, o + 8 + 4 * k) as u8),
                    fog: (f32_at(presets, o + 20), f32_at(presets, o + 24)),
                    fog_color: std::array::from_fn(|k| i32_at(presets, o + 28 + 4 * k) as u8),
                })
                .collect(),
            ranges: std::array::from_fn(|k| i32_at(data, 8 + 4 * k)),
            cams: records(cams, 4).map(|o| u32_at(cams, o)).collect(),
        }
    }

    /// Preset camera number -> (camera file 0-3, number within its range), as FUN_000685d4.
    pub fn camera_shot(&self, c: i32) -> Option<(usize, usize)> {
        (0..4).find_map(|k| {
            let (lo, hi) = (self.ranges[2 * k], self.ranges[2 * k + 1]);
            (lo < c && c < hi).then(|| (k, (c - lo - 1) as usize))
        })
    }
}

/// A layout placement's transform, T(P) * turn * S (FUN_0002cb64, FUN_000269f0). P is the placement's position; for a
/// camera-attached part in mode 1 or 2 its offsets go along the camera's forward, up and right axes, up and right
/// turned by the camera's roll about world Z (FUN_0000bc08), mode 2 takes the height from the file, and P is turned
/// about the world origin by the placement's rotation. Mode 0 turns the part by its rotation, a world part's Ry with
/// the stage's yaw added (stage +0x5A08). Modes 1 and 2 leave the rotation out: 1 turns the part to face the camera,
/// 2 only about the vertical (FUN_000276f0 with 7 and 2).
/// shortcut: the M · v convention of FUN_0013f504 (vtfm4) is inferred, not run-checked
pub fn placement_matrix(p: &Placement, cam: &CameraState, yaw: f32) -> Mat4 {
    let f = (cam.target - cam.eye).normalize_or_zero();
    let right = f.cross(Vec3::Y).normalize_or(Vec3::X);
    let up = right.cross(f);
    let mut at = p.pos;
    if p.cam_attached && p.mode != 0 {
        let (s, c) = cam.roll.sin_cos();
        let roll = |v: Vec3| Vec3::new(c * v.x - s * v.y, s * v.x + c * v.y, v.z);
        at = cam.eye + p.pos.z * f + p.pos.y * roll(up) + p.pos.x * roll(right);
        if p.mode == 2 {
            at.y = p.pos.y;
        }
        at = placement_rotation(p.rot_deg).transform_vector3(at);
    }
    // the axes of the view, which the roll turns by -roll about the forward axis (FUN_000d5d14)
    let view = Mat3::from_axis_angle(f, -cam.roll) * Mat3::from_cols(right, up, -f);
    let turn = match p.mode {
        0 if p.cam_attached => placement_rotation(p.rot_deg),
        0 => placement_rotation(p.rot_deg + yaw * Vec3::Y),
        1 => Mat4::from_mat3(view),
        // both axes lose their height and keep the length that is left
        _ => {
            let flat = Vec3::new(1.0, 0.0, 1.0);
            Mat4::from_mat3(Mat3::from_cols(view.x_axis * flat, Vec3::Y, view.z_axis * flat))
        }
    };
    Mat4::from_translation(at) * turn * Mat4::from_scale(p.scale)
}

/// A placement's rotation, Rz · Ry · Rx (`FUN_000e4c48`, X turns first; both kinds of stage part, FUN_0002cb64).
fn placement_rotation(rot_deg: Vec3) -> Mat4 {
    let r = rot_deg * (std::f32::consts::PI / 180.0);
    Mat4::from_rotation_z(r.z) * Mat4::from_rotation_y(r.y) * Mat4::from_rotation_x(r.x)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stored_camera_creeps() {
        // logged live after a random shot (test 95, KYM scene 61, frames 72-77): the target follows the face, and each
        // write moves the eye. From an eye that stood still the angles would be 8.0603 and -70.5458
        let targets = [
            [5.0322, 14.0681, -0.1361],
            [5.0353, 14.0678, -0.1398],
            [5.0406, 14.0672, -0.1474],
            [5.0472, 14.066, -0.1593],
            [5.0539, 14.0643, -0.1752],
        ];
        let eye = Vec3::new(-8.906639, 11.965024, 4.7379475);
        let mut c = CameraState { eye, target: Vec3::ZERO, roll: 0.0, fov: 1.0 };
        for t in targets {
            c = CameraState { target: t.into(), ..c }.stored();
        }
        let d = c.eye - Vec3::new(5.0576, 14.0623, -0.1945);
        assert!((-d.y.atan2(d.x.hypot(d.z)).to_degrees() - 8.0456).abs() < 0.001);
        assert!((d.x.atan2(d.z).to_degrees() + 70.5325).abs() < 0.001);
    }

    #[test]
    fn hair_shadow_parts() {
        let row = |r: [i32; 10]| r.map(i32::to_le_bytes).concat();
        let head = |file| row([-1, file, 0, 0, 0, 1.5f32.to_bits() as i32, 51, 0, 255, 42]);
        let end = row([-1, -1, 0, 0, 0, 0, 0, 0, 0, 0]);
        let volume = |slot, entry| row([slot, entry, 0, 0, 0, 0, 0, 0, 0, 0]);
        let d = [
            7u32.to_le_bytes().to_vec(),
            [head(0), volume(25, 0), end.clone()].concat(),
            [head(1), volume(15, 0), volume(0, 1), end].concat(),
        ]
        .concat();
        // the first two models are the other way round
        let s = hair_shadow(&d, 0).unwrap();
        assert_eq!((s.file, s.volumes, s.radius), (1, vec![(15, 0), (0, 1)], 1.5));
        assert_eq!(s.color, [0.2, 0.0, 1.0, 42.0 / 255.0]);
        assert_eq!(hair_shadow(&d, 1).unwrap().volumes, [(25, 0)]);
        assert!(hair_shadow(&d, 2).is_none()); // no such part
    }

    #[test]
    fn node_names() {
        // FUN_000e56fc: only the part after the last '_' must agree, and both must reach their '_' together
        assert!(names_match(b"XKYM_C00_EYE", b"KYM_EYE"));
        assert!(names_match(b"HTG_HAIRB01", b"HTG_HAIRB01"));
        assert!(names_match(b"", b""));
        assert!(!names_match(b"KYM_RARM2", b"KYM_LARM2"));
        assert!(!names_match(b"HTG_HAIRB", b"HTG_HAIRB01"));
        assert!(!names_match(b"KYM_WAIST", b""));
        // one name ending where the other has its '_', either way round
        assert!(names_match(b"EYE", b"KYM_EYE"));
        assert!(names_match(b"KYM_EYE", b"EYE"));
        assert!(names_match(b"A", b"A"));
        assert!(!names_match(b"KYM_", b"XKYM_"));
    }

    #[test]
    fn camera_attached_placement() {
        // the camera at (0, 5, 0) looking down -Z: forward (0, 0, -1), right +X, up +Y
        let cam = CameraState {
            eye: Vec3::new(0.0, 5.0, 0.0),
            target: Vec3::new(0.0, 5.0, -10.0),
            roll: 0.0,
            fov: 1.0,
        };
        let p = |mode| Placement {
            part: 0,
            shown: true,
            cam_attached: true,
            mode,
            scale: Vec3::ONE,
            pos: Vec3::new(1.0, 2.0, 3.0),
            rot_deg: Vec3::ZERO,
            scroll: [0.0; 2],
        };
        let at = |mode| placement_matrix(&p(mode), &cam, 0.0).w_axis.truncate();
        // mode 0 stays in the world; mode 1 is eye + 3 forward + 2 up + 1 right; mode 2 takes word 9 as its height
        assert_eq!(at(0), Vec3::new(1.0, 2.0, 3.0));
        assert!(at(1).abs_diff_eq(Vec3::new(1.0, 7.0, -3.0), 1e-5));
        assert!(at(2).abs_diff_eq(Vec3::new(1.0, 2.0, -3.0), 1e-5));
        // a camera with no direction still gives a finite matrix
        let still = CameraState { target: cam.eye, ..cam };
        assert!(placement_matrix(&p(1), &still, 0.0).is_finite());
        // looking up along +X: mode 1 turns the part's front (+Z) and top (+Y) to the camera, mode 2 keeps it upright
        let cam = CameraState { target: Vec3::new(3.0, 9.0, 0.0), ..cam };
        let axes = |mode| placement_matrix(&p(mode), &cam, 0.0);
        assert!(axes(1).z_axis.truncate().abs_diff_eq(Vec3::new(-0.6, -0.8, 0.0), 1e-5));
        assert!(axes(1).y_axis.truncate().abs_diff_eq(Vec3::new(-0.8, 0.6, 0.0), 1e-5));
        assert!(axes(2).z_axis.truncate().abs_diff_eq(Vec3::new(-0.6, 0.0, 0.0), 1e-5));
        assert_eq!(axes(2).y_axis.truncate(), Vec3::Y);
        // the rotation is Rz · Ry · Rx: x then y then z
        let v = placement_rotation(Vec3::new(90.0, 90.0, 0.0)).transform_vector3(Vec3::Y);
        assert!(v.abs_diff_eq(Vec3::X, 1e-5), "{v}");
    }

    #[test]
    fn stage_part_frames() {
        let part = |start| StagePart {
            model: 0,
            anim: Some(0),
            start,
            tone: None,
        };
        // NSP's swing: frame 1 on the layout's own update, its tone's frame 2 on the next, and again 90 later
        let swing = part(0.0);
        assert_eq!([1, 2, 89, 90, 92].map(|t| swing.frame(90, 500, t)), [1, 2, 89, 0, 2]);
        // CTY's backdrops start where the counter stands, modulo frames - 2
        assert_eq!(part(-1.0).frame(2700, 2700, 1), 3);
        // no motion is this short; it must not divide by zero
        assert_eq!([0, 1, 2].map(|frames| part(-1.0).frame(frames, 5, 1)), [0, 0, 1]);
    }

    #[test]
    fn euler_quarter_turns() {
        let q = euler_quat([0.0, std::f32::consts::FRAC_PI_2, 0.0]);
        assert!((q * Vec3::X - Vec3::NEG_Z).length() < 1e-5);
        let q = euler_quat([std::f32::consts::FRAC_PI_2, 0.0, 0.0]);
        assert!((q * Vec3::Y - Vec3::Z).length() < 1e-5);
    }

    #[test]
    fn direct_colour_texture_swizzled_by_flags() {
        // one 8x8 32-bit texture: flags bit 31 set, +0x1C = 0, as in the three direct-colour textures
        let mut d = vec![0u8; 0x60 + 8 * 8 * 4];
        d[..4].copy_from_slice(b"#AMT");
        let mut put = |o: usize, v: u32| d[o..o + 4].copy_from_slice(&v.to_le_bytes());
        put(0x10, 1);
        put(0x14, 0x18);
        put(0x18, 0x20);
        put(0x20, 7);
        put(0x24, 0x8000_0000);
        put(0x28, 3);
        put(0x30, 8 | 8 << 16);
        put(0x34, 0x60);
        // swizzled, pixel (4, 0) is bytes 16-19 of row 0: block 1, at 8 rows x 16 bytes
        d[0x60 + 128..0x60 + 132].copy_from_slice(&[1, 2, 3, 4]);
        let t = textures(&d);
        assert_eq!(&t[&7].2[16..20], &[1, 2, 3, 4]); // pixel (4, 0)
    }

    #[test]
    fn find_keys() {
        assert_eq!(find(&[0, 10, 20], 15.0), (1, 2, 0.5));
        assert_eq!(find(&[0, 10, 20], 25.0), (2, 2, 0.0));
        assert_eq!(find(&[0, 10], 0.0), (0, 0, 0.0));
    }
}

#[cfg(test)]
mod lip_tests {
    use super::*;

    #[test]
    fn mouth_table_matches_game() {
        // the start of model_clipper_tub.bin; live (TUB scene 52) B_TUB_004 entry 6 (level -15, vowel 1) showed
        // mouth 10 and entry 42 (level -21, vowel 3) mouth 12
        let ints = [
            19, -20, -17, -10, -8, 0, 0, 0, 0, 10, 10, 10, 10, 11, 11, 11, 11, 12, 12, 12, 12,
        ];
        let d: Vec<u8> = ints.iter().flat_map(|i: &i32| i.to_le_bytes()).collect();
        let t = MouthTable::parse(&d);
        assert_eq!(t.pattern(0, -15, 1), Some(10));
        assert_eq!(t.pattern(0, -21, 3), Some(12));
        assert_eq!(t.pattern(0, -96, 0), Some(0));
        assert_eq!(t.pattern(0, 0, 5), None); // past the table
    }

    #[test]
    fn talk_line_and_text() {
        // TUB line 49 (ID14310): text 5, voice 2427, lip-sync 4, row 0, scene id 1, no common scene, movie 3
        let mut d = vec![0u8; 4 + 0x7E];
        d[0] = 1;
        for (o, v) in [
            (0x08, 5i16),
            (0x6E, 2427),
            (0x70, 4),
            (0x72, 0),
            (0x74, 1),
            (0x76, -1),
            (0x78, 3),
        ] {
            d[4 + o..6 + o].copy_from_slice(&v.to_le_bytes());
        }
        let l = &talk_lines(&d)[0];
        assert_eq!(
            (l.text, l.voice, l.lip, l.row, l.scene, l.common, l.movie),
            (5, 2427, 4, 0, 1, -1, 3)
        );
        // text file: count, then {byte length, UTF-16LE with a trailing NUL}
        let mut t = vec![1, 0, 0, 0, 6, 0, 0, 0];
        t.extend("何で\0".encode_utf16().flat_map(u16::to_le_bytes));
        assert_eq!(strings(&t), ["何で"]);
    }
}
