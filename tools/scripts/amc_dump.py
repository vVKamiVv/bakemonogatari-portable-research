# SPDX-License-Identifier: MPL-2.0
"""Print the shots of an #AMC camera file, or one shot's camera at a frame.

  amc_dump.py CAMERA.amc                list shots (length, keys per track)
  amc_dump.py CAMERA.amc SHOT FRAME     eye, target, roll (rad), FOV (rad) at FRAME (fractions interpolate)

Format: docs/camera-format.md. Sampling follows the game's FUN_000d5e2c.
"""
import struct
import sys

KINDS = {3: "eye", 4: "target", 5: "roll", 6: "fov"}


def tracks(d, shot):
    """-> (length in frames, [(kind, key times, key values)])."""
    count, table = struct.unpack_from("<2I", d, 0x10)
    assert d[:4] == b"#AMC" and 0 <= shot < count, "not an #AMC or no such shot"
    frames, n, off = struct.unpack_from("<2HI", d, table + 8 * shot)
    out = []
    for t in range(n):
        kind, width, keys, times, values = struct.unpack_from("<2H3I", d, off + 16 * t)
        keys &= 0xFFFF  # the sampler reads a u16
        size = 3 if kind in (3, 4) else 1
        tt = struct.unpack_from(f"<{keys}{'BHI'[width]}", d, times)
        vv = [struct.unpack_from(f"<{size}f", d, values + 4 * size * k) for k in range(keys)]
        out.append((kind, tt, vv))
    return frames, out


def sample(d, shot, frame):
    """-> {"eye": (x, y, z), "target": ..., "roll": (r,), "fov": (f,)} at a frame of a shot."""
    frames, trs = tracks(d, shot)
    cam = {}
    for kind, tt, vv in trs:
        if frame >= frames - 1:  # past the end: the last key holds; the FOV is clamped to 5..175 degrees
            v = vv[-1]
            if kind == 6:
                v = (min(max(v[0], 0.08726647), 3.0543263),)
        else:
            k = max([j for j in range(len(tt)) if tt[j] <= int(frame)] or [0])
            v = vv[k]
            if k + 1 < len(tt) and frame != tt[k]:
                f = (frame - tt[k]) / (tt[k + 1] - tt[k])
                v = tuple(a + (b - a) * f for a, b in zip(v, vv[k + 1]))
        cam[KINDS[kind]] = v
    return cam


def main(argv):
    d = open(argv[0], "rb").read()
    if len(argv) > 2:
        for k, v in sample(d, int(argv[1]), float(argv[2])).items():
            print(f"{k:6} " + " ".join(f"{x:.4f}" for x in v))
        return
    for s in range(struct.unpack_from("<I", d, 0x10)[0]):
        frames, trs = tracks(d, s)
        print(f"shot {s:3}: {frames:4} frames, keys " + " ".join(f"{KINDS[k]} {len(tt)}" for k, tt, _ in trs))


if __name__ == "__main__":
    main(sys.argv[1:])
