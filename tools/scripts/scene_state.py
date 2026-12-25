# SPDX-License-Identifier: MPL-2.0
"""Print the running scene player's state and both characters' motion state (PPSSPP debugger).

  scene_state.py PORT [N [INTERVAL]]     read N times, INTERVAL seconds apart

Addresses are static (runtime = module base + static). Player = *(mgr + *(mgr+0xB3C)*0x54 + 0x108),
mgr = *0x1771F8; character = *(player + side*0x1C + 0x78); motion controller = *(character + 0x24).
"""
import base64, struct, sys, time
from ppsspp_dbg import call, connect

MGR = 0x1771F8


def show(base, rd, u32):
    mgr = u32(base + MGR)
    player = u32(mgr + u32(mgr + 0xB3C) * 0x54 + 0x108)
    p = rd(player, 0x80)
    i = lambda o: struct.unpack_from("<i", p, o)[0]
    out = [f"{time.strftime('%X')} player {player:#x} playing {i(8)} frame {i(0x10)} end_frame {i(0x14)} "
           f"elapsed {i(0x18)} since_voice {i(0x20)} end_a0 {i(0x24)} movie {i(0x60)}"]
    for side in (0, 1):
        ch = u32(player + side * 0x1C + 0x78)
        if not ch:
            continue
        mc = u32(ch + 0x24)
        anim, cur, end, speed = struct.unpack("<i3f", rd(mc + 0xD4, 16))
        mode, loops = struct.unpack("<i", rd(mc + 0xE8, 4))[0], struct.unpack("<i", rd(mc + 0xF0, 4))[0]
        bcur, bend = struct.unpack("<2f", rd(mc + 0x250, 8))
        out.append(f"  side{side} anim {anim} frame {cur:.1f}/{end:.0f} mode {mode} loops {loops} blend {bcur:.0f}/{bend:.0f}")
    print("\n".join(out), flush=True)


def main(port, n="1", interval="0.5"):
    ws = connect(port)
    base = [m for m in call(ws, "hle.module.list")["modules"] if m["name"] == "AMVIEWER4PSP"][0]["address"]
    rd = lambda a, k: base64.b64decode(call(ws, "memory.read", {"address": a, "size": k})["base64"])
    u32 = lambda a: struct.unpack("<I", rd(a, 4))[0]
    for _ in range(int(n)):
        try:
            show(base, rd, u32)
        except KeyError:  # a pointer is not valid (scene changing)
            print("(no scene)", flush=True)
        time.sleep(float(interval))


if __name__ == "__main__":
    main(*sys.argv[1:])
