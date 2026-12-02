"""Log every time the running game executes a given scene opcode (PPSSPP debugger).

  scene_trace.py PORT OPCODE [SECONDS]

Puts a breakpoint on the opcode's handler (read from the handler table in memory), and on each hit
prints the command's start frame and args, then resumes. Also prints the camera FOV.
"""
import base64, json, struct, sys, time
from ppsspp_dbg import call, connect
from scene_dump import OPCODES

TABLE = 0x176F60      # scene handler table (static address)
CAMERA_PTR = 0x175270  # pointer to the scene camera; FOV at +0x10 +0x80


def main(port, op, seconds="600"):
    op = int(op, 0)
    ws = connect(port)
    base = [m for m in call(ws, "hle.module.list")["modules"] if m["name"] == "AMVIEWER4PSP"][0]["address"]
    rd = lambda a, n: base64.b64decode(call(ws, "memory.read", {"address": a, "size": n})["base64"])
    handler = struct.unpack("<I", rd(base + TABLE + 4 * op, 4))[0]
    call(ws, "cpu.breakpoint.add", {"address": handler, "enabled": True})
    print(f"base {base:#x}, op {op:#x} {OPCODES.get(op)} handler {handler:#x}", flush=True)
    ws.settimeout(1)
    end = time.time() + float(seconds)
    try:
        while time.time() < end:
            try:
                msg = json.loads(ws.recv())
            except Exception:
                continue
            if msg.get("event") != "cpu.stepping" or msg.get("pc") != handler:
                continue
            cmd = call(ws, "cpu.getReg", {"name": "a2"})["uintValue"]
            start, opc, *args = struct.unpack("<iI10f", rd(cmd, 0x30))
            cam = struct.unpack("<I", rd(base + CAMERA_PTR, 4))[0]
            fov = struct.unpack("<f", rd(cam + 0x90, 4))[0]
            print(f"{time.strftime('%X')} cmd {cmd:#x} start {start} op {opc:#x} args {[round(a, 3) for a in args]} fov_before {fov}", flush=True)
            call(ws, "cpu.resume")
    finally:
        call(ws, "cpu.breakpoint.remove", {"address": handler})
        call(ws, "cpu.resume")


if __name__ == "__main__":
    main(*sys.argv[1:])
