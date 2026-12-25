# SPDX-License-Identifier: MPL-2.0
"""List the animations of an #AMA sprite file, or render one animation frame to a PNG.

  ama_dump.py FILE.ama                       node tree, segment lengths, textures used per animation
  ama_dump.py FILE.ama ANIM FRAME OUT.png    ANIM at FRAME (fractions interpolate) on a 480x272 transparent
                                             canvas, textures from FILE.amt (rom/sprite/scene/<CHR>/)

Layout (offsets file-relative; the game relocates them to pointers, FUN_000f572c):
  header  0x10 animation count, 0x14 table of root nodes, 0x18 segment count, 0x1C/0x20/0x24 segment, A, B lists
  node    0x04 first child, 0x08 next sibling, 0x0C previous node in file, 0x10 segment, 0x14 index
  segment 0x00 flags, 0x04 track A, 0x08 track B, 0x0C child transform C, 0x10 events, 0x14 index,
          0x18 next segment (always itself = segment loops), 0x1C length, 0x20 f32 rect x0 y0 x1 y1 (all 0 = no quad)
  track   0x00 loop bits per sub-track, 0x04 + 4*i s16 key count, s16 length; A/B: sub i times/values at 0x10 + 8*i,
          C: at 0x18 + 8*i. Key time = s16 frame, s16 interpolation (0 step, 1 linear, 2 Catmull-Rom);
          value = 32 bytes. A0 scale x, y, rotation (deg); A1 position x, y, z; B0 s32 texture (-1 none), u32 clamp,
          f32 UV rect u0 v0 u1 v1 at +0x10 (texels); B1 f32 RGBA multiply, u8 RGBA flash at +0x10 (RGB mixed in by A),
          s32 blend at +0x14 (1 alpha, 2 additive); C0 position scale x, y, rect scale x, y, rotation; C1 position;
          C2 like B1. C flags 0x08/0x10/0x20 take scale/position/colour from the segment's own A0/A1/B1 instead.
Sampling, transforms and drawing follow the game's FUN_000f5c28, FUN_000f7c34, FUN_000f6ba0 and FUN_000f74a0.
"""
import math
import os
import struct
import sys

import numpy as np
from PIL import Image

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from amo_export import textures  # noqa: E402

DEFAULTS = {"scale": (1, 1, 0), "pos": (0, 0, 0, 1), "tex": (-1, 0, 0, 0, 0, 0, 0, 0),
            "col": (1, 1, 1, 1, (0, 0, 0, 0), 1), "cscale": (1, 1, 1, 1, 0)}


def u32(d, o, n=1):
    v = struct.unpack_from(f"<{n}I", d, o)
    return v if n > 1 else v[0]


def value(b, kind):
    if kind == "tex":
        return struct.unpack_from("<iI2f4f", b)
    if kind == "col":
        return struct.unpack_from("<4f", b) + (tuple(b[16:20]), struct.unpack_from("<i", b, 20)[0])
    return struct.unpack_from("<8f", b)


def keys(d, rec, sub, kind):
    """Sub-track `sub` of a track record -> (times, values, length, loops) or None."""
    if not rec:
        return None
    n, length = struct.unpack_from("<2h", d, rec + 4 + 4 * sub)
    times, vals = u32(d, rec + (0x18 if kind in ("cscale", "cpos", "ccol") else 0x10) + 8 * sub, 2)
    if not times or n <= 0:
        return None
    kind = {"cscale": "f", "cpos": "f", "ccol": "col", "scale": "f", "pos": "f"}.get(kind, kind)
    return ([struct.unpack_from("<2h", d, times + 4 * i) for i in range(n)],
            [value(d[vals + 32 * i:vals + 32 * i + 32], kind) for i in range(n)], length, u32(d, rec) >> sub & 1)


def mix(a, b, f, kind):
    L = lambda x, y: x + (y - x) * f  # noqa: E731
    if kind == "tex":
        return a[:4] + tuple(map(L, a[4:], b[4:]))
    if kind in ("col", "ccol"):
        return tuple(map(L, a[:4], b[:4])) + (tuple(min(255, int(L(x, y))) for x, y in zip(a[4], b[4])), a[5])
    return tuple(map(L, a, b))


def spline(f, p0, p1, p2, p3):
    f2, f3 = f * f, f * f * f
    w = ((f + f3) * -0.5 + f2, f3 * 1.5 - f2 * 2.5 + 1, f3 * -1.5 + f2 * 2 + f * 0.5, (f3 - f2) * 0.5)
    return tuple(sum(wi * p[k] for wi, p in zip(w, (p0, p1, p2, p3))) for k in range(3)) + (1.0,)


def sample(trk, t, kind):
    """FUN_000f3588 and siblings: clamp or loop the time, find the key, step / lerp / spline to the next."""
    if trk is None:
        return DEFAULTS[{"cpos": "pos", "ccol": "col"}.get(kind, kind)]
    T, V, length, loop = trk
    t = int(t) % length + t % 1 if loop and length > 0 else min(t, length)  # FUN_000f530c
    n = len(T)
    i = n - 1 if t == length else max([k for k in range(n) if T[k][0] <= int(t)] or [0])
    t0, interp = T[i]
    if interp not in (1, 2) or t - t0 < 1e-5:
        return V[i]
    if i == n - 1:
        if not loop:
            return V[i]
        if length - t < 1e-5:
            return V[0]
        j, span = 0, length - t0
    elif T[i + 1][0] - t < 1e-5:
        return V[i + 1]
    else:
        j, span = i + 1, T[i + 1][0] - t0
    f = (t - t0) / span
    if interp == 1:
        return mix(V[i], V[j], f, kind)
    p0 = V[i - 1] if i or loop else V[i]  # i == 0 and looping -> last key
    p3 = V[1 % n] if j == 0 else V[j + 1] if j + 1 < n else V[0] if loop else V[j]
    return spline(f, p0, V[i], V[j], p3)


def rot(deg, x, y):
    s, c = math.sin(math.radians(deg)), math.cos(math.radians(deg))
    return c * x - s * y, s * x + c * y


def evaluate(d, node, t, st, quads):
    """FUN_000f5c28: own quad with the parent's state, then C changes the state for the children."""
    seg = u32(d, node + 0x10)
    if seg:
        length, nxt = u32(d, seg + 0x1C), u32(d, seg + 0x18)
        while nxt and 0 < length <= t:  # a segment chain; every file chains a segment to itself = loop
            t, seg = t - length, nxt
            length, nxt = u32(d, seg + 0x1C), u32(d, seg + 0x18)
        A, B, C = u32(d, seg + 4, 3)
        a0, a1 = sample(keys(d, A, 0, "scale"), t, "scale"), sample(keys(d, A, 1, "pos"), t, "pos")
        b0, b1 = sample(keys(d, B, 0, "tex"), t, "tex"), sample(keys(d, B, 1, "col"), t, "col")
        rect = struct.unpack_from("<4f", d, seg + 0x20)
        if any(rect):
            sx, sy = st["rs"][0] * a0[0], st["rs"][1] * a0[1]
            lx, ly = rot(st["rot"], a1[0], a1[1])
            quads.append(dict(pos=(st["pos"][0] + st["ps"][0] * lx, st["pos"][1] + st["ps"][1] * ly),
                              rect=(rect[0] * sx, rect[1] * sy, rect[2] * sx, rect[3] * sy), rot=a0[2] + st["rot"],
                              tex=b0[0], uv=b0[4:], col=[c * m for c, m in zip(b1[:4], st["col"])],
                              flash=[min(255, x + y) for x, y in zip(b1[4], st["add"])], blend=b1[5]))
        if C:
            fl, st = u32(d, C), {k: list(v) if isinstance(v, list) else v for k, v in st.items()}
            cs, cp, cc = (keys(d, C, i, k) for i, k in enumerate(("cscale", "cpos", "ccol")))
            p = a1 if fl & 0x10 else sample(cp, t, "cpos") if cp else None
            if p:
                lx, ly = rot(st["rot"], p[0], p[1])
                st["pos"] = [st["pos"][0] + st["ps"][0] * lx, st["pos"][1] + st["ps"][1] * ly]
            c = b1 if fl & 0x20 else sample(cc, t, "ccol") if cc else None
            if c:
                st["col"] = [x * y for x, y in zip(st["col"], c[:4])]
                st["add"] = [min(255, x + y) for x, y in zip(st["add"], c[4])]
            if fl & 8:
                st["rs"], st["rot"] = [st["rs"][0] * a0[0], st["rs"][1] * a0[1]], st["rot"] + a0[2]
            elif cs:
                s = sample(cs, t, "cscale")
                st["ps"], st["rs"] = [st["ps"][0] * s[0], st["ps"][1] * s[1]], [st["rs"][0] * s[2], st["rs"][1] * s[3]]
                st["rot"] += s[4]
    tree(d, u32(d, node + 4), t, st, quads)


def tree(d, node, t, st, quads):
    """Draw order of FUN_000f2e3c (unsorted): node, its children, then its next siblings."""
    while node:
        evaluate(d, node, t, st, quads)  # also walks the children
        node = u32(d, node + 8)


def draw(canvas, q, texs):
    """FUN_000f74a0 / FUN_000f78e8: rotated rect quad, colour = texture x material, fog = flash, blend."""
    x0, y0, x1, y1 = q["rect"]
    if x0 == x1 or y0 == y1:
        return
    corners = [rot(q["rot"], x, y) for x in (x0, x1) for y in (y0, y1)]
    xs = [q["pos"][0] + c[0] for c in corners]
    ys = [q["pos"][1] + c[1] for c in corners]
    bx0, bx1 = max(0, int(min(xs))), min(480, int(math.ceil(max(xs))))
    by0, by1 = max(0, int(min(ys))), min(272, int(math.ceil(max(ys))))
    if bx0 >= bx1 or by0 >= by1:
        return
    py, px = np.mgrid[by0:by1, bx0:bx1] + 0.5
    lx, ly = rot(-q["rot"], px - q["pos"][0], py - q["pos"][1])
    s, t = (lx - x0) / (x1 - x0), (ly - y0) / (y1 - y0)
    mask = (s >= 0) & (s < 1) & (t >= 0) & (t < 1)
    col = np.clip(q["col"], 0, 1)
    if q["tex"] >= 0:
        img = texs[q["tex"]]
        u0, v0, u1, v1 = q["uv"]
        u, v = u0 + s * (u1 - u0) - 0.5, v0 + t * (v1 - v0) - 0.5  # bilinear, clamped to the texture
        iu, iv = np.floor(u), np.floor(v)
        fu, fv = (u - iu)[..., None], (v - iv)[..., None]
        px_ = lambda a, b: img[np.clip(iv + b, 0, img.shape[0] - 1).astype(int), np.clip(iu + a, 0, img.shape[1] - 1).astype(int)]  # noqa: E731,E501
        rgba = (px_(0, 0) * (1 - fu) + px_(1, 0) * fu) * (1 - fv) + (px_(0, 1) * (1 - fu) + px_(1, 1) * fu) * fv
        rgba = rgba * col
    else:
        rgba = np.broadcast_to(col, px.shape + (4,)).copy()
    fa = q["flash"][3] / 255
    rgba[..., :3] = rgba[..., :3] * (1 - fa) + np.array(q["flash"][:3]) / 255 * fa
    a = rgba[..., 3:] * mask[..., None]
    dst = canvas[by0:by1, bx0:bx1]  # premultiplied
    if q["blend"] == 2:  # 0xA2: src * alpha + dst
        dst[..., :3] += rgba[..., :3] * a
        dst[..., 3:] = np.minimum(1, dst[..., 3:] + a * rgba[..., :3].max(-1, keepdims=True))
    else:  # 1 = 0x32 alpha blend (0 = alpha test and 3 = subtract do not occur in the files)
        dst[...] = np.concatenate([rgba[..., :3] * a, a], -1) + dst * (1 - a)


def render(d, anim, frame, texs):
    st = {"pos": [0, 0], "ps": [1, 1], "rs": [1, 1], "rot": 0.0, "col": [1, 1, 1, 1], "add": [0, 0, 0, 0]}
    quads = []
    tree(d, u32(d, u32(d, 0x14) + 4 * anim), frame, st, quads)
    canvas = np.zeros((272, 480, 4))
    for q in quads:
        draw(canvas, q, texs)
    rgb = np.where(canvas[..., 3:] > 0, canvas[..., :3] / np.maximum(canvas[..., 3:], 1e-6), 0)
    out = np.concatenate([np.clip(rgb, 0, 1), np.clip(canvas[..., 3:], 0, 1)], -1)
    return Image.fromarray((out * 255 + 0.5).astype(np.uint8), "RGBA")


def listing(d):
    count, table = u32(d, 0x10, 2)
    for a in range(count):
        print(f"anim {a}")
        stack = [(u32(d, table + 4 * a), 1)]
        while stack:
            node, depth = stack.pop()
            seg, line = u32(d, node + 0x10), f"{'  ' * depth}node {u32(d, node + 0x14)}"
            if seg:
                A, B, C = u32(d, seg + 4, 3)
                tr = []
                for name, rec, sub, kind in (("scale", A, 0, "scale"), ("pos", A, 1, "pos"), ("tex", B, 0, "tex"),
                                             ("col", B, 1, "col")):
                    k = keys(d, rec, sub, kind)
                    if k:
                        tr.append(f"{name} {len(k[0])}k/{k[2]}{'L' if k[3] else ''}")
                texids = sorted({v[0] for v in keys(d, B, 0, "tex")[1]}) if keys(d, B, 0, "tex") else []
                loop = " loop" if u32(d, seg + 0x18) == seg else " ->next" if u32(d, seg + 0x18) else ""
                rect = struct.unpack_from("<4f", d, seg + 0x20)
                line += (f"  seg len {u32(d, seg + 0x1C)}{loop} rect {'%g %g %g %g' % rect if any(rect) else '-'}"
                         f"  {', '.join(tr)}  tex {texids}" + (f"  C flags {u32(d, C):#x}" if C else ""))
            print(line)
            for nxt, dep in ((u32(d, node + 8), depth), (u32(d, node + 4), depth + 1)):
                if nxt:
                    stack.append((nxt, dep))


def main():
    d = open(sys.argv[1], "rb").read()
    assert d[:4] == b"#AMA", "not an #AMA"
    if len(sys.argv) == 2:
        return listing(d)
    texs = [np.asarray(im, np.float64) / 255 for im in textures(open(sys.argv[1][:-1] + "t", "rb").read()).values()]
    render(d, int(sys.argv[2]), float(sys.argv[3]), texs).save(sys.argv[4])


if __name__ == "__main__":
    main()
