"""Export an #AMO model (and its #AMT textures) to OBJ + MTL + PNG, in its bind pose.

  amo_export.py MODEL OUT_DIR [--amt TEXTURES] [--entry N]

MODEL is an .amo file, or an #AMB bundle of #AMO models with --entry N (rom/stage/<stage>.amb). TEXTURES is the
matching .amt (rom/chara/<chr>/<chr>.amt, rom/stage/<stage>.amt). Swappable parts (eyes, mouth, hands) are
exported in their default variant. Vertex colours are written as "v x y z r g b". Format: docs/model-format.md.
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


def model(d):
    """#AMO -> list of (node name, world 4x4, material, triangles) for the default variant of every node."""
    assert d[:4] == b"#AMO", "not an #AMO"
    nodes, node_tab, n_amg, amg_tab, n_slots, names = u32(d, 0x10, 6)
    names = [d[names + 32 * i:names + 32 * i + 32].split(b"\0")[0].decode() for i in range(nodes)]
    A = u32(d, amg_tab)  # AMG 0: the node tree with the default meshes
    assert d[A:A + 4] == b"#AMG"
    count, rec0 = u32(d, A + 0x10, 2)
    world, out = {}, []
    for r in range(count):
        R = A + rec0 + 0x50 * r
        q = struct.unpack_from("<4f", d, R)
        pos, scale = struct.unpack_from("<3f", d, R + 0x10), struct.unpack_from("<3f", d, R + 0x20)
        _, block, _, _, parent = u32(d, R + 0x30, 5)
        M = np.eye(4)
        M[:3, :3] = quat_matrix(*q) * scale
        M[:3, 3] = pos
        W = world[A + parent] @ M if parent else M
        world[R] = W
        node_id, mats = u32(d, A + block, 2)
        if mats:
            for info, tris in mesh(d, A + mats):
                out.append((names[r] if r < len(names) else str(node_id), W, info, tris))
    return out


def textures(d):
    """#AMT -> {texture id: RGBA image}. Indexed 4/8-bit (psm 4/5) with a 32-bit CLUT, or direct 8888 (psm 3)."""
    assert d[:4] == b"#AMT", "not an #AMT"
    count, table = u32(d, 0x10, 2)
    out = {}
    for o in u32(d, table, count) if count > 1 else [u32(d, table)]:
        tid, _, psm = u32(d, o, 3)
        w, h = struct.unpack_from("<2H", d, o + 0x10)
        pix, _, swizzled, _, clut = u32(d, o + 0x14, 5)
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
    a = ap.parse_args()
    d = open(a.model, "rb").read()
    name = os.path.splitext(os.path.basename(a.model))[0]
    if a.entry is not None:
        _, off, size, _, _ = list(entries(d))[a.entry]
        d, name = d[off:off + size], f"{name}_{a.entry}"
    texs = textures(open(a.amt, "rb").read()) if a.amt else {}
    print(f"{name}: {export(model(d), texs, a.out_dir, name)} triangles, {len(texs)} textures")


if __name__ == "__main__":
    main()
