# SPDX-License-Identifier: MPL-2.0
"""Print a stage's database files: parts, preset ranges, cameras, scene presets and the 40 layouts.

  stage_dump.py ROM_DIR [STAGE ...]      (STAGE = number 0-15 or name such as CLS; default: all)

Format: see docs/stage-format.md. Each stage s has five files in registry category 4 (s + 0x20 ... s + 0x60);
the file IDs below are read from that registry. Every .bin starts with a u32 count; the game keeps a pointer
just past it.
"""
import os
import struct
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from amb_list import entries  # noqa: E402

# stage number -> (name, stage_xxx.bin, stage_data_xxx.bin, stage_cam_xxx.bin, stage_xxx_scene.bin, STAGE_XXX.amb)
STAGES = [
    ("NSP", 8322, 8289, 8265, 8327, 8321), ("CLS", 8273, 8281, 8257, 8274, 8272),
    ("ROU", 8330, 8290, 8266, 8331, 8329), ("HAI", 8297, 8283, 8259, 8298, 8296),
    ("SGT", 8334, 8291, 8267, 8335, 8333), ("TKS", 8350, 8295, 8271, 8351, 8349),
    ("BRD", 8252, 8280, 8256, 8253, 8251), ("HOS", 8305, 8285, 8261, 8306, 8304),
    ("SRE", 8338, 8292, 8268, 8339, 8337), ("KRM", 8309, 8286, 8262, 8310, 8308),
    ("SRM", 8342, 8293, 8269, 8343, 8341), ("CTY", 8277, 8282, 8258, 8278, 8276),
    ("NSM", 8314, 8287, 8263, 8315, 8313), ("NSN", 8318, 8288, 8264, 8319, 8317),
    ("SRN", 8346, 8294, 8270, 8347, 8345), ("HAV", 8301, 8284, 8259, 8302, 8300),  # HAV uses HAI's camera list
]


def records(data, size, fmt):
    count = struct.unpack_from("<I", data)[0]
    assert len(data) == 4 + count * size, (len(data), count, size)
    return [struct.unpack_from(fmt, data, 4 + i * size) for i in range(count)]


def parts(data):
    """stage_xxx.bin: one 32-byte record per part (model)."""
    return records(data, 32, "<4i4f")


def presets(data):
    """stage_xxx_scene.bin: one 44-byte record per SCENE_PRESET index."""
    return records(data, 44, "<5i2f4i")


def layouts(data):
    """STAGE_XXX.amb: 40 entries, each u32 count + count x 68-byte part placements."""
    out = []
    for _, off, size, _, _ in entries(data):
        out.append(records(data[off:off + size], 68, "<5i9fi2f"))
    return out


def camera(ranges, v):
    """Preset word 0 -> (camera slot 0-3, shot index), as FUN_000685d4 does; -2 = reset, -1 = keep."""
    for slot in range(4):
        lo, hi = ranges[2 * slot], ranges[2 * slot + 1]
        if lo < v < hi:
            return slot, v - lo - 1
    return None


def fmt(v):
    return f"{v:g}" if isinstance(v, float) else str(v)


def dump(rom, s):
    name, f_parts, f_data, f_cam, f_scene, f_amb = STAGES[s]
    rd = lambda i, ext: open(os.path.join(rom, f"ID{i:05d}.{ext}"), "rb").read()
    data = struct.unpack_from("<10i", rd(f_data, "bin"), 4)
    cams = records(rd(f_cam, "bin"), 4, "<i")
    print(f"== stage {s} {name}: {data[0]} presets, camera ranges {data[1:9]}, cameras {[c[0] for c in cams]}")
    for i, p in enumerate(parts(rd(f_parts, "bin"))):
        print(f"  part {i:2}: textures {p[0]} model {p[1]} anim {p[2]} start {fmt(p[4])} loop {fmt(p[5])} {fmt(p[6])}-{fmt(p[7])}")
    for i, p in enumerate(presets(rd(f_scene, "bin"))):
        cam = "reset" if p[0] == -2 else "keep" if p[0] == -1 else camera(data[1:9], p[0])
        print(f"  preset {i:2}: camera {p[0]} {cam} layout {p[1]} clear {p[2:5]} fog {fmt(p[5])}-{fmt(p[6])} {p[7:10]}")
    for j, lay in enumerate(layouts(rd(f_amb, "amb"))):
        print(f"  layout {j}: {len(lay)} parts")
        for r in lay:
            print(f"    part {r[0]:2} show {r[1]} mode {r[2]} cam {r[3]} scale {' '.join(map(fmt, r[5:8]))} "
                  f"pos {' '.join(map(fmt, r[8:11]))} rot {' '.join(map(fmt, r[11:14]))}"
                  + (f" scroll {fmt(r[15])} {fmt(r[16])}" if r[14] else "") + (f" w4 {r[4]}" if r[4] else ""))


def main(argv):
    rom = argv[0]
    names = [n for n, *_ in STAGES]
    sel = [int(a) if a.isdigit() else names.index(a.upper()) for a in argv[1:]] or range(len(STAGES))
    for s in sel:
        dump(rom, s)


if __name__ == "__main__":
    main(sys.argv[1:])
