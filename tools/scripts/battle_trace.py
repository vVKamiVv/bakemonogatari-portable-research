"""Log a running battle: which talk line goes into which scene slot, which slot plays, and the players' state.

Usage: battle_trace.py [--port 51171] [--seconds 120] [--press circle --every 2.5]

Breakpoints (module base 0x08804000):
  FUN_00031a94  preload: slot a1 gets talk line t0 of character a3 for side a2 (t1 = 1: absolute line number)
  FUN_00031edc  play: slot a1 moves to slot 0 (the scene now playing)
  FUN_0003d1c4  a player picks hand card a1 (3 = none)
Each hit prints one JSON line with the battle state (*(*(0x1764B8) + 4): +8 state, +0x38 attacker,
+0x3C defender) and both players (+0x10 gauge, +0x30 phase, +0x30C next deck card, +0x310 hand).
With --press, presses that button every --every seconds over the same connection (one client only: see
docs/testing.md). Only the emulated PSP gets input; game memory is not changed.
"""
import argparse, base64, json, struct, time
from ppsspp_dbg import connect, call, next_event

BASE = 0x08804000
PRELOAD, PLAY, PICK = BASE + 0x31A94, BASE + 0x31EDC, BASE + 0x3D1C4


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--port", default="51171")
    ap.add_argument("--seconds", type=float, default=120)
    ap.add_argument("--press")
    ap.add_argument("--every", type=float, default=2.5)
    a = ap.parse_args()
    ws = connect(a.port)
    rd = lambda adr, n: base64.b64decode(call(ws, "memory.read", {"address": adr, "size": n})["base64"])
    i32 = lambda adr: struct.unpack("<i", rd(adr, 4))[0]
    reg = lambda r: call(ws, "cpu.getReg", {"name": r})["uintValue"]
    sreg = lambda r: struct.unpack("<i", struct.pack("<I", reg(r)))[0]

    def snapshot():
        g = i32(BASE + 0x1764B8)
        b = i32(g + 4) if g else 0
        if not b:
            return {}
        s = {"state": i32(b + 8), "att": i32(b + 0x38), "def": i32(b + 0x3C)}
        for side in (0, 1):
            p = i32(b + 0x10 + 4 * side)
            if p:
                hand = [i32(p + 0x3C + i * 0x18) if i >= 0 else -1 for i in struct.unpack("<3i", rd(p + 0x310, 12))]
                s[f"p{side}"] = {"chr": i32(p + 8), "gauge": i32(p + 0x10), "st24": i32(p + 0x24),
                                 "ph30": i32(p + 0x30), "next": i32(p + 0x30C), "hand": hand}
        return s

    for b in call(ws, "cpu.breakpoint.list")["breakpoints"]:  # left over by a killed run
        call(ws, "cpu.breakpoint.remove", {"address": b["address"]})
    for adr in (PRELOAD, PLAY, PICK):
        call(ws, "cpu.breakpoint.add", {"address": adr, "enabled": True})
    call(ws, "cpu.resume")
    end, next_press = time.time() + a.seconds, time.time()
    try:
        while time.time() < end:
            if a.press and time.time() >= next_press:
                # don't wait for the reply: it only comes after the frames run, never while stopped at a breakpoint
                ws.send(json.dumps({"event": "input.buttons.press", "button": a.press, "duration": 10}))
                next_press = time.time() + a.every
            try:
                msg = next_event(ws, 0.2)
            except Exception:
                continue
            pc = msg.get("pc")
            if msg.get("event") != "cpu.stepping" or pc not in (PRELOAD, PLAY, PICK):
                continue
            if pc == PRELOAD:
                ev = {"ev": "preload", "slot": reg("a1"), "side": reg("a2"), "chr": reg("a3"),
                      "line": sreg("t0"), "abs": reg("t1")}
            elif pc == PLAY:
                slots, n = reg("a0"), reg("a1")
                r = struct.unpack("<7i", rd(slots + n * 0x1C, 0x1C))
                ev = {"ev": "play", "slot": n, "req": r[1], "line": r[5], "voice": r[6]}
            else:
                ev = {"ev": "pick", "player": hex(reg("a0")), "card": sreg("a1")}
            ev["t"] = round(time.time() % 10000, 1)
            ev.update(snapshot())
            print(json.dumps(ev), flush=True)
            call(ws, "cpu.resume")
    finally:
        for adr in (PRELOAD, PLAY, PICK):
            call(ws, "cpu.breakpoint.remove", {"address": adr})
        call(ws, "cpu.resume")


if __name__ == "__main__":
    main()
