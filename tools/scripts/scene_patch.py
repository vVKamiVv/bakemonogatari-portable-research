# SPDX-License-Identifier: MPL-2.0
"""Change one argument of matching scene commands, in place (same file size).

Usage: python scene_patch.py <in.amb> <out.amb> --op 0x27 --arg 0 --value 90 [--scene N] [--cmd K]
  --op     opcode to match (required)
  --arg    argument index 0-9 to set (args are f32; ints are stored as floats too)
  --value  new value
  --scene  only this scene index; --cmd only this command index within the scene
"""
import argparse
import os
import struct
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from amb_list import entries  # noqa: E402


def patch(data, op, arg, value, scene=None, cmd=None):
    out = bytearray(data)
    changed = 0
    for i, off, size, _, _ in entries(data):
        if scene is not None and i != scene:
            continue
        count = struct.unpack_from("<I", data, off)[0]
        assert size == 4 + count * 0x30, f"scene {i} is not a command list"
        for c in range(count):
            base = off + 4 + c * 0x30
            if struct.unpack_from("<I", data, base + 4)[0] == op and (cmd is None or c == cmd):
                struct.pack_into("<f", out, base + 8 + 4 * arg, value)
                changed += 1
    return bytes(out), changed


def main():
    p = argparse.ArgumentParser()
    p.add_argument("src")
    p.add_argument("dst")
    p.add_argument("--op", type=lambda s: int(s, 0), required=True)
    p.add_argument("--arg", type=int, required=True, choices=range(10))
    p.add_argument("--value", type=float, required=True)
    p.add_argument("--scene", type=int)
    p.add_argument("--cmd", type=int)
    a = p.parse_args()
    data = open(a.src, "rb").read()
    out, changed = patch(data, a.op, a.arg, a.value, a.scene, a.cmd)
    assert len(out) == len(data)
    open(a.dst, "wb").write(out)
    print(f"{os.path.basename(a.src)}: changed {changed} command(s)")


if __name__ == "__main__":
    main()
