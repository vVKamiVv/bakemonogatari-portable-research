"""Log a running battle: which talk line goes into which scene slot, which slot plays, and the players' state.

Usage: battle_trace.py [--port 51171] [--seconds 120] [--press circle | --auto] [--every 2.5] [--no-tutorial] [--draws]

Breakpoints (module base 0x08804000):
  FUN_00031a94  preload: slot a1 gets talk line t0 of character a3 for side a2 (t1 = 1: absolute line number)
  FUN_00031edc  play: slot a1 moves to slot 0 (the scene now playing)
  FUN_0003d1c4  a player picks hand card a1 (3 = none)
  FUN_00040050  (--draws) a player's hand is refilled: logs the random state (0x17F3F0) and the undealt deck
                positions; the next event's "pos" shows the positions drawn
Each hit prints one JSON line with the battle state (*(*(0x1764B8) + 4): +8 state, +0x38 attacker,
+0x3C defender) and both players (+0x10 gauge, +0x30 phase, +0x30C next deck card, +0x310 hand).
With --press, presses that button every --every seconds over the same connection (one client only: see
docs/testing.md). Only the emulated PSP gets input; game memory is not changed.
"""
import argparse, base64, json, struct, time
from ppsspp_dbg import connect, call, next_event

BASE = 0x08804000
PRELOAD, PLAY, PICK, DRAW = BASE + 0x31A94, BASE + 0x31EDC, BASE + 0x3D1C4, BASE + 0x40050
RNG = BASE + 0x17F3F0  # FUN_000e9aec's shift register


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--port", default="51171")
    ap.add_argument("--seconds", type=float, default=120)
    ap.add_argument("--press")
    ap.add_argument("--every", type=float, default=2.5)
    ap.add_argument("--auto", action="store_true",
                    help="play the human side: the hand card whose type beats the opponent's last line, "
                         "triangle once the gauge is full, circle otherwise (messages)")
    ap.add_argument("--draws", action="store_true", help="also break on every hand refill")
    ap.add_argument("--no-tutorial", action="store_true",
                    help="clear the battle setup's tutorial flag (*(0x176330) + 0x28) so the tutorial plays as a "
                         "normal battle (writes game memory)")
    a = ap.parse_args()
    ws = connect(a.port)
    rd = lambda adr, n: base64.b64decode(call(ws, "memory.read", {"address": adr, "size": n})["base64"])
    i32 = lambda adr: struct.unpack("<i", rd(adr, 4))[0]
    reg = lambda r: call(ws, "cpu.getReg", {"name": r})["uintValue"]
    sreg = lambda r: struct.unpack("<i", struct.pack("<I", reg(r)))[0]
    SLOT = {0: 0, 1: 1, 2: 2, 3: 3, 4: 4, 5: 5, 6: 6, 7: 9, 8: 10, 10: 7, 11: 8}  # FUN_0004d050
    FIRST = {0: 54, 5: 47}  # FUN_0004d0cc, default 45

    def line_type(chr_, card):  # line +0x12, read from the talk database in RAM
        recs = i32(i32(BASE + 0x176DE8) + 0xC + SLOT[chr_] * 0x18 + 8)
        return struct.unpack("<h", rd(recs + (card + FIRST.get(chr_, 45)) * 0x7E + 0x12, 2))[0]

    def snapshot():
        g = i32(BASE + 0x1764B8)
        b = i32(g + 4) if g else 0
        if not b:
            return {}
        s = {"state": i32(b + 8), "att": i32(b + 0x38), "def": i32(b + 0x3C), "bar": i32(b + 0x44),
             "human": i32(b + 0x24), "round": i32(b + 0x28), "end": i32(b + 0x4DC)}
        for side in (0, 1):
            p = i32(b + 0x10 + 4 * side)
            if p:
                card = lambda pos: i32(p + 0x3C + pos * 0x18) if pos >= 0 else -1
                pos = list(struct.unpack("<3i", rd(p + 0x310, 12)))
                hand = [card(i) for i in pos]
                s[f"p{side}"] = {"ptr": hex(p), "chr": i32(p + 8), "gauge": i32(p + 0x10), "st24": i32(p + 0x24),
                                 "ctl": i32(p + 0x2C), "ph30": i32(p + 0x30), "next": i32(p + 0x30C),
                                 "hand": hand, "pos": pos, "last": card(i32(p + 0x324))}
        return s

    def auto_button(s):
        h = s.get("human", -1)
        me, op = s.get(f"p{h}"), s.get(f"p{h ^ 1}")
        if not me or not op:
            return "circle"
        if me["gauge"] >= 1000:
            return "triangle"
        if s["att"] != h or s["state"] not in (0, 1):
            return "circle"
        theirs = None if op["last"] < 0 else line_type(op["chr"], op["last"])

        def score(i):  # FUN_0004d718: type 0 beats 1, 1 beats 2, 2 beats 0; 0 = win, 1 = draw, 2 = loss
            if me["hand"][i] < 0:
                return 3
            mine = line_type(me["chr"], me["hand"][i])
            if theirs is None:
                return 0
            if theirs == 3 or mine == theirs:
                return 1
            return 0 if (mine, theirs) in ((0, 1), (1, 2), (2, 0)) else 2
        return ["circle", "triangle", "square"][min(range(3), key=score)]  # hand card 0, 1, 2 (FUN_0003e068)

    if a.no_tutorial:
        setup = i32(BASE + 0x176330)
        call(ws, "memory.write", {"address": setup + 0x28, "base64": base64.b64encode(bytes(4)).decode()})

    for b in call(ws, "cpu.breakpoint.list")["breakpoints"]:  # left over by a killed run
        call(ws, "cpu.breakpoint.remove", {"address": b["address"]})
    breaks = (PRELOAD, PLAY, PICK) + ((DRAW,) if a.draws else ())
    for adr in breaks:
        call(ws, "cpu.breakpoint.add", {"address": adr, "enabled": True})
    call(ws, "cpu.resume")
    end, next_press = time.time() + a.seconds, time.time()
    try:
        while time.time() < end:
            if (a.press or a.auto) and time.time() >= next_press:
                snap = snapshot()
                button = auto_button(snap) if a.auto else a.press
                print(json.dumps({"ev": "tick", "press": button, "t": round(time.time() % 10000, 1), **snap}), flush=True)
                # don't wait for the reply: it only comes after the frames run, never while stopped at a breakpoint
                ws.send(json.dumps({"event": "input.buttons.press", "button": button, "duration": 10}))
                next_press = time.time() + a.every
            try:
                msg = next_event(ws, 0.2)
            except Exception:
                continue
            pc = msg.get("pc")
            if msg.get("event") != "cpu.stepping" or pc not in breaks:
                continue
            if pc == PRELOAD:
                ev = {"ev": "preload", "slot": reg("a1"), "side": reg("a2"), "chr": reg("a3"),
                      "line": sreg("t0"), "abs": reg("t1")}
            elif pc == PLAY:
                slots, n = reg("a0"), reg("a1")
                r = struct.unpack("<7i", rd(slots + n * 0x1C, 0x1C))
                ev = {"ev": "play", "slot": n, "req": r[1], "line": r[5], "voice": r[6]}
            elif pc == DRAW:
                p = reg("a0")
                flags = struct.unpack("<180i", rd(p + 0x3C, 30 * 0x18))
                ev = {"ev": "draw", "player": hex(p), "rng": i32(RNG) & 0xFFFFFFFF, "random": i32(p + 0x5CC),
                      "free": [k for k in range(30) if not any(flags[6 * k + 2:6 * k + 6])]}
            else:
                ev = {"ev": "pick", "player": hex(reg("a0")), "card": sreg("a1")}
            ev["t"] = round(time.time() % 10000, 1)
            ev.update(snapshot())
            print(json.dumps(ev), flush=True)
            call(ws, "cpu.resume")
    finally:
        for adr in breaks:
            call(ws, "cpu.breakpoint.remove", {"address": adr})
        call(ws, "cpu.resume")


if __name__ == "__main__":
    main()
