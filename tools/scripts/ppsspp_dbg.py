# SPDX-License-Identifier: MPL-2.0
"""Tiny client for PPSSPP's WebSocket debugger (ws://127.0.0.1:<port>/debugger).

Usage:
  ppsspp_dbg.py PORT EVENT [JSON_PARAMS]       send one event, print the reply
  ppsspp_dbg.py PORT shot OUT.png              save a screenshot of the game screen
  ppsspp_dbg.py PORT press BUTTON [N]          press a PSP button N times (cross, circle, start, up, ...)

Nothing touches the real mouse or keyboard: input goes straight into the emulated PSP.
"""
import base64, json, sys, time
import websocket


def connect(port):
    ws = websocket.create_connection(f"ws://127.0.0.1:{port}/debugger", timeout=30)
    ws.pending = []  # breakpoint hits that arrived while waiting for a reply
    call(ws, "version", {"name": "bake-research", "version": "1"})
    return ws


def call(ws, event, params=None):
    ticket = str(time.time_ns())
    ws.send(json.dumps({"event": event, "ticket": ticket, **(params or {})}))
    while True:
        msg = json.loads(ws.recv())
        # some replies (cpu.stepping, cpu.resume) are broadcasts without our ticket
        if msg.get("ticket") == ticket or msg.get("event") == event:
            return msg
        if msg.get("event") == "error":
            return msg
        if msg.get("event") == "cpu.stepping":  # a new breakpoint hit: keep it for next_event()
            ws.pending.append(msg)


def next_event(ws, timeout=1):
    """Next broadcast event, including breakpoint hits that call() set aside; raises on timeout."""
    if ws.pending:
        return ws.pending.pop(0)
    ws.settimeout(timeout)
    try:
        return json.loads(ws.recv())
    finally:
        ws.settimeout(30)


def shot(ws, path):
    # gpu.buffer.screenshot fails while only the CPU is stepping (1.20.4), so read VRAM instead.
    # shortcut: needs SoftwareRenderer = True and the game's two 512x272 RGBA8888 buffers at
    # VRAM +0 / +0x88000; both are saved side by side (one of them is the frame on screen).
    from PIL import Image
    r = call(ws, "memory.read", {"address": 0x04000000, "size": 0x110000})
    if "base64" not in r:
        sys.exit(json.dumps(r))
    vram = base64.b64decode(r["base64"])
    out = Image.new("RGB", (960, 272))
    for i in range(2):
        fb = vram[i * 0x88000:(i + 1) * 0x88000]
        out.paste(Image.frombuffer("RGBA", (512, 272), fb, "raw", "RGBA", 0, 1).crop((0, 0, 480, 272)), (480 * i, 0))
    out.save(path)


def main(port, event, *rest):
    ws = connect(port)
    if event == "shot":
        shot(ws, rest[0])
        print(rest[0])
    elif event == "press":
        for _ in range(int(rest[1]) if len(rest) > 1 else 1):
            print(json.dumps(call(ws, "input.buttons.press", {"button": rest[0], "duration": 10})))
            time.sleep(0.6)
    else:
        print(json.dumps(call(ws, event, json.loads(rest[0]) if rest else None)))


if __name__ == "__main__":
    main(*sys.argv[1:])
