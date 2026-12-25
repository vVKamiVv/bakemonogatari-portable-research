# SPDX-License-Identifier: MPL-2.0
"""Log (and optionally change or swap) scene commands as the running game executes them (PPSSPP debugger).

  scene_trace.py PORT OPS [--seconds S] [--log FILE.jsonl] [--set OP[@START]:ARG=VALUE ...]
                 [--inject TYPE:INDEX[:SLOT] ...] [--shot DIR --delay SEC] [--press BUTTON:SECONDS]

OPS is "all" or a comma list such as 0x27,0x1f. Puts a breakpoint on each opcode's handler (read from the
handler table in memory) and on each hit prints the command's side, start frame and args, then resumes.
--set changes an argument in the command (in memory) before the handler reads it, e.g. --set 0x1f:2=180, or
--set 0x1f@50:2=180 for only the command starting at frame 50. The original value is written back when the
scene's END runs.
--inject (repeatable) makes the next scene the game starts play another scene, one per --inject in order: it breaks on the scene start
FUN_0004df48(player, desc) and rewrites desc[0] = TYPE (1 = common scene file, 0 = character scene file),
desc[1] = side-0 scene INDEX, desc[3] = SLOT (which of the two battle characters' files). The preload pass runs
later from the swapped list, so motions and effects load normally; the voice stays the original one.
--shot saves a screenshot DIR/<n>_<op>.png about --delay seconds after each hit.
Everything (screenshots, --press) runs over one debugger connection: other clients connecting or leaving while
the CPU sits on a breakpoint can let it run on, and their cleanup can remove these breakpoints.
"""
import argparse, base64, json, os, struct, time
from ppsspp_dbg import call, connect, next_event, shot
from scene_dump import OPCODES

TABLE = 0x176F60        # scene handler table (static address)
CAMERA_PTR = 0x175270   # pointer to the scene camera; FOV at +0x10 +0x80
SCENE_START = 0x4DF48   # FUN_0004df48(player, desc)


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("port"); ap.add_argument("ops")
    ap.add_argument("--seconds", type=float, default=600)
    ap.add_argument("--log")
    ap.add_argument("--set", action="append", default=[])
    ap.add_argument("--inject", action="append", default=[])
    ap.add_argument("--shot"); ap.add_argument("--delay", type=float, default=0.5)
    ap.add_argument("--verbose", action="store_true", help="print every breakpoint stop")
    ap.add_argument("--press", help="BUTTON:SECONDS, press a button every SECONDS (e.g. circle:6)")
    a = ap.parse_args()
    sets = {}
    for s in a.set:
        op, rest = s.split(":"); arg, val = rest.split("=")
        op, _, at = op.partition("@")
        sets.setdefault(int(op, 0), []).append((int(arg), float(val), int(at) if at else None))
    injects = [[int(x) for x in i.split(":")] + [0] for i in a.inject]  # queue, one per scene start

    ws = connect(a.port)
    while True:  # after a reset, wait for the game module to load
        mods = [m for m in call(ws, "hle.module.list").get("modules", []) if m["name"] == "AMVIEWER4PSP"]
        if mods:
            base = mods[0]["address"]; break
        time.sleep(1)
    time.sleep(3)

    def rd(adr, n):
        r = call(ws, "memory.read", {"address": adr, "size": n})
        if "base64" not in r:
            raise ValueError(f"cannot read {adr:#x}")
        return base64.b64decode(r["base64"])

    wr = lambda adr, data: call(ws, "memory.write", {"address": adr, "base64": base64.b64encode(data).decode()})
    table = struct.unpack("<70I", rd(base + TABLE, 70 * 4))
    ops = range(70) if a.ops == "all" else [int(o, 0) for o in a.ops.split(",")]
    handlers = {table[o] for o in ops if table[o]}
    breaks = handlers | ({base + SCENE_START} if injects else set())
    for b in call(ws, "cpu.breakpoint.list")["breakpoints"]:  # left over by a killed run
        call(ws, "cpu.breakpoint.remove", {"address": b["address"]})
    for h in breaks:
        call(ws, "cpu.breakpoint.add", {"address": h, "enabled": True})
    print(f"base {base:#x}, {len(handlers)} handlers", flush=True)
    log = open(a.log, "a") if a.log else None
    end, n, restore = time.time() + a.seconds, 0, []
    press_btn, press_every = (a.press.split(":")[0], float(a.press.split(":")[1])) if a.press else (None, 0)
    next_press = time.time() + 2
    try:
        while time.time() < end:
            if press_btn and time.time() >= next_press:
                call(ws, "input.buttons.press", {"button": press_btn, "duration": 10})
                next_press = time.time() + press_every
            try:
                msg = next_event(ws)
            except Exception:
                continue
            if a.verbose and msg.get("event") in ("cpu.stepping", "cpu.resume"):
                print("STOP" if msg["event"] == "cpu.stepping" else "RUN", hex(msg.get("pc", 0)), flush=True)
            if msg.get("event") != "cpu.stepping" or msg.get("pc") not in breaks:
                continue
            try:
                if msg["pc"] == base + SCENE_START:
                    if injects:
                        inject = injects.pop(0)
                        desc = call(ws, "cpu.getReg", {"name": "a1"})["uintValue"]
                        old = struct.unpack("<5i", rd(desc, 20))
                        new = (inject[0], inject[1], -1, inject[2], old[4])
                        wr(desc, struct.pack("<5i", *new))
                        print(json.dumps({"t": time.strftime("%X"), "inject": [old, new]}), flush=True)
                    continue
                side = call(ws, "cpu.getReg", {"name": "a1"})["uintValue"]
                cmd = call(ws, "cpu.getReg", {"name": "a2"})["uintValue"]
                start, op, *args = struct.unpack("<iI10f", rd(cmd, 0x30))
                if op not in ops:
                    continue
                if op == 1:  # END: undo this scene's changes, so the next play of it is original again
                    for adr, old in restore:
                        wr(adr, old)
                    restore.clear()
                todo = [(arg, val) for arg, val, at in sets.get(op, []) if at is None or at == start]
                for arg, val in todo:
                    if all(adr != cmd + 8 + 4 * arg for adr, _ in restore):  # replayed before END: keep the true original
                        restore.append((cmd + 8 + 4 * arg, rd(cmd + 8 + 4 * arg, 4)))
                    wr(cmd + 8 + 4 * arg, struct.pack("<f", val))
                cam = struct.unpack("<I", rd(base + CAMERA_PTR, 4))[0]
                fov = struct.unpack("<f", rd(cam + 0x90, 4))[0] if cam else None
            except ValueError as e:  # handler called from elsewhere with a non-command argument
                print(json.dumps({"skip": str(e)}), flush=True)
                continue
            finally:
                call(ws, "cpu.resume")
            n += 1
            rec = {"n": n, "t": time.strftime("%X"), "cmd": cmd, "side": side, "start": start, "op": op,
                   "name": OPCODES.get(op), "args": [round(x, 3) for x in args], "set": todo, "fov": fov}
            print(json.dumps(rec), flush=True)
            if log:
                log.write(json.dumps(rec) + "\n"); log.flush()
            if a.shot:
                time.sleep(a.delay)
                shot(ws, os.path.join(a.shot, f"{n:04d}_{op:02x}.png"))  # same connection: see docstring
    finally:
        for adr, old in restore:
            wr(adr, old)
        for h in breaks:
            call(ws, "cpu.breakpoint.remove", {"address": h})
        call(ws, "cpu.resume")


if __name__ == "__main__":
    main()
