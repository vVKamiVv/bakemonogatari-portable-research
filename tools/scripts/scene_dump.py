# SPDX-License-Identifier: MPL-2.0
"""Print the scenes of SCENE_<chr>.amb files as readable command lists.

Scene = u32 count + count x 0x30-byte commands:
  s32 start (frame, -1 = immediately), u32 opcode, f32 args[10]
Opcode names come from OPCODES (see docs/scene-opcodes.md); trailing zero args are dropped.

Usage: python scene_dump.py SCENE_KYM.amb [more.amb ...] [--scene N]
"""
import os
import struct
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from amb_list import entries  # noqa: E402

OPCODES = {  # see docs/scene-opcodes.md for args and confidence
    0x01: "END", 0x02: "CHAR_SET_POS", 0x03: "CHAR_ROTATE", 0x04: "MOTION_PLAY",
    0x05: "CAMERA_SET", 0x06: "CAMERA_EYE", 0x07: "CAMERA_TARGET", 0x08: "CAMERA_FOV",
    0x09: "CAMERA_PITCH", 0x0A: "CAMERA_YAW", 0x0B: "CAMERA_ROLL",
    0x0D: "SE_PLAY", 0x0E: "SE_STOP", 0x0F: "VOICE_START", 0x10: "VOICE_STOP",
    0x11: "PARTICLE_PLAY", 0x14: "SPRITE_PLAY", 0x15: "SPRITE_PLAY_B", 0x16: "FACE_SET",
    0x17: "CHAR_SET_ROT", 0x1A: "CHAR_VISIBLE", 0x1B: "STAGE_PARTS_VISIBLE", 0x1D: "MOTION_PLAY_EX",
    0x1E: "CHAR_SET_POS_EX", 0x1F: "CHAR_SET_ROT_EX", 0x20: "CHAR_ROTATE_EX", 0x21: "CAMERA_EYE_REL",
    0x22: "CAMERA_EYE_BONE", 0x24: "CAMERA_TARGET_REL", 0x25: "CAMERA_TARGET_BONE", 0x27: "CAMERA_FOV2",
    0x28: "CAMERA_ANIM", 0x29: "CAMERA_PITCH_EX", 0x2A: "CAMERA_YAW_EX", 0x2B: "CAMERA_ROLL_EX",
    0x2C: "PARTICLE_PLAY_REL", 0x2D: "PARTICLE_ATTACH", 0x2E: "SCENE_PRESET", 0x30: "LOOK_AT",
    0x31: "CHAR_TINT", 0x32: "SET_FORMATION", 0x33: "SET_CLEAR_COLOR", 0x34: "LIPSYNC_ENABLE",
    0x35: "SPRITE_PLAY_RANDOM", 0x36: "SPRITE_SHOW", 0x37: "SPRITE_SHOW_B", 0x38: "AUTO_BLINK",
    0x39: "RANDOM_MOTION", 0x3A: "MOVIE_START", 0x3B: "STAGE_ROT_Y", 0x3C: "MOTION_PLAY_TABLE",
    0x3D: "FACE_SET_TABLE", 0x3E: "SPRITE_SHOW_CHAR", 0x3F: "SPRITE_SHOW_B_CHAR", 0x40: "SPRITE_SHOW_STAGE",
    0x41: "SPRITE_SHOW_B_STAGE", 0x42: "CAMERA_ANIM_CHAR", 0x43: "MOVIE_STOP", 0x44: "VOICE_START_TABLE",
    0x45: "VOICE_STOP_SIDE1",
}


def fmt(v):
    return str(int(v)) if v == int(v) else f"{v:g}"


def scenes(data):
    for i, off, size, _, _ in entries(data):
        count = struct.unpack_from("<I", data, off)[0]
        assert size == 4 + count * 0x30, f"scene {i}: size {size} != 4 + {count} * 0x30"
        cmds = []
        for c in range(count):
            cmd = off + 4 + c * 0x30
            start, op = struct.unpack_from("<iI", data, cmd)
            args = list(struct.unpack_from("<10f", data, cmd + 8))
            while args and args[-1] == 0:
                args.pop()
            cmds.append((start, op, args))
        yield i, cmds


def main(argv):
    only = int(argv[argv.index("--scene") + 1]) if "--scene" in argv else None
    for path in [a for a in argv if a.endswith(".amb")]:
        print(f"## {os.path.basename(path)}")
        for i, cmds in scenes(open(path, "rb").read()):
            if only is not None and i != only:
                continue
            print(f"scene {i}:")
            for start, op, args in cmds:
                name = OPCODES.get(op, f"OP_{op:02X}")
                print(f"  @{start:<4} {name}({', '.join(fmt(a) for a in args)})")


if __name__ == "__main__":
    main(sys.argv[1:])
