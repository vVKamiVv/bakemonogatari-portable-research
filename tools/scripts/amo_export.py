# SPDX-License-Identifier: MPL-2.0
"""Export an #AMO model (and its #AMT textures) to OBJ + MTL + PNG, in its bind pose or posed by a motion.

  amo_export.py MODEL OUT_DIR [--amt TEXTURES] [--entry N] [--motion AMM [--frame F]]

MODEL is an .amo file, or an #AMB bundle of #AMO models with --entry N (rom/stage/<stage>.amb). TEXTURES is the
matching .amt (rom/chara/<chr>/<chr>.amt, rom/stage/<stage>.amt). AMM is a motion of the same character
(rom/chara/<chr>/MOTION/*.amm); F is a frame number (fractions interpolate). Swappable parts (eyes, mouth, hands)
are exported in their default variant. Vertex colours are written as "v x y z r g b".
Formats: docs/model-format.md, docs/motion-format.md.
"""
import argparse
import os
import struct
import sys

import numpy as np
from PIL import Image

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from amb_list import entries  # noqa: E402

# GE vertex type -> numpy layout (PSP order: texcoord, colour, normal, position; all 4-byte aligned here)
VTYPES = {
    0x1E3: [("uv", "<f4", 2), ("nrm", "<f4", 3), ("pos", "<f4", 3)],
    0x19F: [("uv", "<f4", 2), ("col", "u1", 4), ("pos", "<f4", 3)],
    0x19C: [("col", "u1", 4), ("pos", "<f4", 3)],
    0x1E0: [("nrm", "<f4", 3), ("pos", "<f4", 3)],
}


def u32(d, o, n=1):
    v = struct.unpack_from(f"<{n}I", d, o)
    return v if n > 1 else v[0]


def quat_matrix(x, y, z, w):
    return np.array([[1 - 2 * (y * y + z * z), 2 * (x * y - z * w), 2 * (x * z + y * w)],
                     [2 * (x * y + z * w), 1 - 2 * (x * x + z * z), 2 * (y * z - x * w)],
                     [2 * (x * z - y * w), 2 * (y * z + x * w), 1 - 2 * (x * x + y * y)]])


def mesh(d, L):
    """Material list at L -> [(material dict, [vertex arrays as triangles])]."""
    count, table = u32(d, L, 2)
    out = []
    for m in range(count):
        mat = L + u32(d, L + table + 4 * m)
        info = {"ambient": u32(d, mat + 0x18), "diffuse": u32(d, mat + 0x1C), "specular": u32(d, mat + 0x20),
                "flags": u32(d, mat + 0x28), "texture": struct.unpack_from("<i", d, mat + 0x2C)[0]}
        tris, c = [], mat + 0x40
        while True:
            nxt, vaddr, vtype, prim = u32(d, c, 4)
            n, kind = prim & 0xFFFF, (prim >> 16) & 7
            v = np.frombuffer(d, np.dtype(VTYPES[vtype & 0xFFFFFF]), n, L + vaddr)
            if kind == 3:  # triangles
                tris += [v[i:i + 3] for i in range(0, n - 2, 3)]
            elif kind == 4:  # triangle strip: every other triangle is flipped
                tris += [v[[i, i + 1, i + 2]] if i % 2 == 0 else v[[i + 1, i, i + 2]] for i in range(n - 2)]
            else:
                raise ValueError(f"prim type {kind}")
            if not nxt:
                break
            c = L + nxt
        out.append((info, tris))
    return out


def euler_quat(ax, ay, az):
    """Motion rotation (radians) -> quaternion x, y, z, w; R = Rz Ry Rx (FUN_000e5fd4)."""
    cx, sx, cy, sy, cz, sz = np.cos(ax / 2), np.sin(ax / 2), np.cos(ay / 2), np.sin(ay / 2), np.cos(az / 2), np.sin(az / 2)
    return np.array([sx * cy * cz - cx * sy * sz, cx * sy * cz + sx * cy * sz,
                     cx * cy * sz - sx * sy * cz, cx * cy * cz + sx * sy * sz])


def nlerp(a, b, t):
    b = -b if np.dot(a, b) < 0 else b
    q = (1 - t) * a + t * b
    return q / np.linalg.norm(q)


def motion(m, frame):
    """#AMM -> {node index: {0: quaternion, 1: translation, 2: scale}} at a frame (FUN_000e6260). docs/motion-format.md"""
    assert m[:4] == b"#AMM", "not an #AMM"
    nodes, (frames, table) = u32(m, 0x18), u32(m, 0x20, 2)
    out = {}
    for i in range(nodes):
        count, tracks = u32(m, table + 8 * i, 2)
        for t in range(count):
            kind, wide, keys, times, values = struct.unpack_from("<2H3I", m, tracks + 16 * t)
            keys &= 0xFFFF  # the game reads a u16; scale tracks have 1 in the high half
            tt = struct.unpack_from(f"<{keys}{'H' if wide else 'B'}", m, times)
            vv = [np.array(struct.unpack_from("<3h", m, values + 6 * k)) * np.pi / 32768 if kind == 0
                  else np.array(struct.unpack_from("<3f", m, values + 12 * k)) for k in range(keys)]
            k = max([j for j in range(keys) if tt[j] <= frame] or [0])
            f = min(max((frame - tt[k]) / (tt[k + 1] - tt[k]), 0), 1) if k + 1 < keys else 0
            k1 = min(k + 1, keys - 1)
            out.setdefault(i, {})[kind] = (nlerp(euler_quat(*vv[k]), euler_quat(*vv[k1]), f) if kind == 0
                                           else (1 - f) * vv[k] + f * vv[k1])
    return out


def model(d, pose=None):
    """#AMO -> list of (node name, world 4x4, material, triangles) for the default variant of every node.

    pose (from motion()) moves the nodes and CPU-skins the body: each skinned vertex belongs to one bone group of
    weight w, whose matrix uses nlerp(bind rotation, motion rotation, w) and bind position + w x motion offset."""
    assert d[:4] == b"#AMO", "not an #AMO"
    pose = pose or {}
    nodes, node_tab, n_amg, amg_tab, n_slots, names = u32(d, 0x10, 6)
    names = [d[names + 32 * i:names + 32 * i + 32].split(b"\0")[0].decode() for i in range(nodes)]
    A = u32(d, amg_tab)  # AMG 0: the node tree with the default meshes
    assert d[A:A + 4] == b"#AMG"
    count, rec0 = u32(d, A + 0x10, 2)
    d = bytearray(d)  # skinned vertices are written over the bind-pose ones
    world, meshes = {}, []

    def local(r, R, w):
        q0, pos, scale = (np.array(struct.unpack_from(f, d, R + o)) for f, o in (("<4f", 0), ("<3f", 0x10), ("<3f", 0x20)))
        p = pose.get(r, {})
        q = nlerp(q0, p[0], w) if 0 in p else q0
        M = np.eye(4)
        M[:3, :3] = quat_matrix(*q) * p.get(2, scale)
        M[:3, 3] = pos + w * p.get(1, 0)
        return M

    for r in range(count):
        R = A + rec0 + 0x50 * r
        _, block, _, _, parent = u32(d, R + 0x30, 5)
        P = world[A + parent] if parent else np.eye(4)
        world[R] = P @ local(r, R, 1.0)
        node_id, mats, _, skin = u32(d, A + block, 4)
        if skin and pose:
            for g in struct.unpack_from(f"<{u32(d, A + skin)}I", d, A + skin + 4):
                w, n = struct.unpack_from("<fI", d, A + g)
                M = P @ local(r, R, w)
                for e in struct.unpack_from(f"<{n}I", d, A + g + 12):
                    pos, nrm = M @ struct.unpack_from("<4f", d, A + e), M[:3, :3] @ struct.unpack_from("<3f", d, A + e + 16)
                    for dst in struct.unpack_from(f"<{u32(d, A + e + 0x1C)}I", d, A + e + 0x20):
                        struct.pack_into("<6f", d, A + dst, *nrm, *pos[:3])  # vertex normal, then position
        if mats:
            meshes.append((names[r] if r < len(names) else str(node_id), R, A + mats))
    return [(name, world[R], info, tris) for name, R, L in meshes for info, tris in mesh(bytes(d), L)]


def textures(d):
    """#AMT -> {texture id: RGBA image}. Indexed 4/8-bit (psm 4/5) with a 32-bit CLUT, or direct 8888 (psm 3)."""
    assert d[:4] == b"#AMT", "not an #AMT"
    count, table = u32(d, 0x10, 2)
    out = {}
    for o in u32(d, table, count) if count > 1 else [u32(d, table)]:
        tid, flags, psm = u32(d, o, 3)
        w, h = struct.unpack_from("<2H", d, o + 0x10)
        pix, _, _, _, clut = u32(d, o + 0x14, 5)
        swizzled = flags >> 31  # TEXMODE bit 0 (FUN_000e9544); +0x1C is 0 in the 3 direct-colour textures
        bpp = {3: 32, 4: 4, 5: 8}[psm]
        row = w * bpp // 8
        raw = np.frombuffer(d, np.uint8, row * h, pix)
        if swizzled:  # 16-byte x 8-row blocks
            raw = raw.reshape(h // 8, row // 16, 8, 16).transpose(0, 2, 1, 3).reshape(-1)
        if psm == 3:
            rgba = raw.reshape(h, w, 4)
        else:
            idx = np.stack([raw & 15, raw >> 4], 1).reshape(h, w) if psm == 4 else raw.reshape(h, w)
            rgba = np.frombuffer(d, np.uint8, (1 << bpp) * 4, clut).reshape(-1, 4)[idx]
        out[tid] = Image.fromarray(np.ascontiguousarray(rgba), "RGBA")
    return out


def export(parts, texs, out_dir, name):
    os.makedirs(out_dir, exist_ok=True)
    for tid, img in texs.items():
        img.save(os.path.join(out_dir, f"{name}_tex{tid}.png"))
    with open(os.path.join(out_dir, f"{name}.mtl"), "w") as mtl:
        for tid in sorted(texs):
            mtl.write(f"newmtl tex{tid}\nKd 1 1 1\nmap_Kd {name}_tex{tid}.png\nmap_d {name}_tex{tid}.png\n\n")
        mtl.write("newmtl notex\nKd 1 1 1\n")
    nv = 0
    with open(os.path.join(out_dir, f"{name}.obj"), "w") as obj:
        obj.write(f"mtllib {name}.mtl\n")
        for node, W, info, tris in parts:
            obj.write(f"o {node}_{nv}\nusemtl {'tex%d' % info['texture'] if info['texture'] in texs else 'notex'}\n")
            for t in tris:
                fields = t.dtype.names
                for v in t:
                    p = W[:3, :3] @ v["pos"] + W[:3, 3]
                    col = " %.3f %.3f %.3f" % tuple(v["col"][:3] / 255) if "col" in fields else ""
                    obj.write("v %.5f %.5f %.5f%s\n" % (*p, col))
                    if "uv" in fields:
                        obj.write("vt %.5f %.5f\n" % (v["uv"][0], 1 - v["uv"][1]))
                    if "nrm" in fields:
                        n = W[:3, :3] @ v["nrm"]
                        obj.write("vn %.4f %.4f %.4f\n" % tuple(n / (np.linalg.norm(n) or 1)))
                ids = [nv + 1, nv + 2, nv + 3]
                nv += 3
                fmt = "%d/%d/%d" if {"uv", "nrm"} <= set(fields) else "%d/%d" if "uv" in fields else "%d//%d" if "nrm" in fields else "%d"
                obj.write("f " + " ".join(fmt % ((i,) * fmt.count("%d")) for i in ids) + "\n")
    return nv // 3


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("model"); ap.add_argument("out_dir")
    ap.add_argument("--amt"); ap.add_argument("--entry", type=int)
    ap.add_argument("--motion"); ap.add_argument("--frame", type=float, default=0)
    a = ap.parse_args()
    d = open(a.model, "rb").read()
    name = os.path.splitext(os.path.basename(a.model))[0]
    if a.entry is not None:
        _, off, size, _, _ = list(entries(d))[a.entry]
        d, name = d[off:off + size], f"{name}_{a.entry}"
    texs = textures(open(a.amt, "rb").read()) if a.amt else {}
    pose = motion(open(a.motion, "rb").read(), a.frame) if a.motion else None
    print(f"{name}: {export(model(d, pose), texs, a.out_dir, name)} triangles, {len(texs)} textures")


if __name__ == "__main__":
    main()
