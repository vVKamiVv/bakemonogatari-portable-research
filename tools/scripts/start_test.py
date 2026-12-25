# SPDX-License-Identifier: MPL-2.0
"""Start the packaged program as a double-click does, without touching the user's desktop: no options, the
program's folder as the current folder, an environment rebuilt from the registry as Explorer's is (not this
shell's), a console of its own (without a window: see CreateProcessW), the window shown normally. Unlike a double-click, it runs on a desktop of its own
(CreateDesktop, STARTUPINFO lpDesktop), so neither its window nor its console can show on or take the user's
desktop; a thread left on the user's desktop stops the engine if the foreground window there changes to one of
its windows or a console or terminal. Done when the engine writes "first frame" to the KAMIMASHITA_STATUS file;
then Esc ends it.
usage: python tools/scripts/start_test.py EXE OUT   (EXE: the unzipped program, the game files beside it)"""
import atexit, ctypes, ctypes.wintypes as W, os, sys, threading, time, winreg
from PIL import Image

EXE, OUT = os.path.abspath(sys.argv[1]), sys.argv[2]
u32, g32 = ctypes.windll.user32, ctypes.windll.gdi32
ctypes.windll.shcore.SetProcessDpiAwareness(2)
LOG = open(f"{OUT}/log.txt", "w", encoding="utf-8")
T0 = time.time()


def log(*a):
    line = f"{time.time() - T0:8.2f} " + " ".join(map(str, a))
    print(line, flush=True)
    LOG.write(line + "\n"); LOG.flush()


def reg_env(root, path):
    out = {}
    try:
        with winreg.OpenKey(root, path) as k:
            for i in range(winreg.QueryInfoKey(k)[1]):
                name, value, _ = winreg.EnumValue(k, i)
                out[name] = str(value)
    except OSError:
        pass
    return out


# Explorer's environment: the machine's and the user's variables from the registry, plus the ones Windows sets
# for the session; Path is the machine's then the user's
SESSION = ["SystemRoot", "SystemDrive", "ALLUSERSPROFILE", "ProgramData", "ProgramFiles", "ProgramFiles(x86)",
           "ProgramW6432", "CommonProgramFiles", "CommonProgramFiles(x86)", "CommonProgramW6432", "COMPUTERNAME",
           "PUBLIC", "USERDOMAIN"]
shell = dict(os.environ)
shell_ci = {k.upper(): v for k, v in shell.items()}  # Python keeps Windows names in upper case
machine = reg_env(winreg.HKEY_LOCAL_MACHINE, r"SYSTEM\CurrentControlSet\Control\Session Manager\Environment")
user = reg_env(winreg.HKEY_CURRENT_USER, "Environment")
env = {k: shell_ci[k.upper()] for k in SESSION if k.upper() in shell_ci}
env.update(reg_env(winreg.HKEY_CURRENT_USER, "Volatile Environment"))
env.update(machine)
env.update(user)
env["Path"] = machine.get("Path", "") + ";" + user.get("Path", "")


def expand(v):
    # %VAR% inside values, from the rebuilt environment only
    for k, x in env.items():
        v = v.replace(f"%{k}%", x).replace(f"%{k.upper()}%", x)
    return v


for _ in range(3):
    env = {k: expand(v) for k, v in env.items()}
STATUS = os.path.abspath(f"{OUT}/status.txt")
if os.path.exists(STATUS):
    os.remove(STATUS)
env["KAMIMASHITA_STATUS"] = STATUS
upper = {k.upper() for k in env}
log("environment:", len(env), "variables; this shell's left out:", ", ".join(sorted(k for k in shell if k.upper() not in upper)))

k32 = ctypes.windll.kernel32
fg0 = u32.GetForegroundWindow()
u32.CreateDesktopW.restype = W.HANDLE
DESK = "kamimashita_start_test"
hdesk = u32.CreateDesktopW(DESK, None, None, 0, 0x10000000, None)  # GENERIC_ALL
assert hdesk, ctypes.WinError()


class SI(ctypes.Structure):
    _fields_ = [("cb", W.DWORD), ("lpReserved", W.LPWSTR), ("lpDesktop", W.LPWSTR), ("lpTitle", W.LPWSTR),
                ("x", W.DWORD), ("y", W.DWORD), ("w", W.DWORD), ("h", W.DWORD), ("cx", W.DWORD), ("cy", W.DWORD),
                ("fill", W.DWORD), ("flags", W.DWORD), ("show", W.WORD), ("r2", W.WORD), ("r3", ctypes.c_void_p),
                ("i", W.HANDLE), ("o", W.HANDLE), ("e", W.HANDLE)]


class PI(ctypes.Structure):
    _fields_ = [("hProcess", W.HANDLE), ("hThread", W.HANDLE), ("pid", W.DWORD), ("tid", W.DWORD)]


si, pi = SI(), PI()
si.cb, si.lpDesktop = ctypes.sizeof(SI), DESK
text = "".join(f"{k}={v}\0" for k, v in sorted(env.items(), key=lambda e: e[0].upper())) + "\0"
block = (ctypes.c_wchar * len(text))(*text)  # keeps the NULs between the variables
ok = k32.CreateProcessW(EXE, ctypes.create_unicode_buffer(f'"{EXE}"'), None, None, False,
                        0x08000000 | 0x400, block, os.path.dirname(EXE), ctypes.byref(si), ctypes.byref(pi))
assert ok, ctypes.WinError()  # CREATE_NO_WINDOW | CREATE_UNICODE_ENVIRONMENT: a console without a window, as a new console window would open in Windows Terminal on the user's desktop (which took focus in a first try)


class Proc:
    pid = pi.pid

    def poll(self):
        code = W.DWORD()
        k32.GetExitCodeProcess(W.HANDLE(pi.hProcess), ctypes.byref(code))
        return None if code.value == 259 else code.value  # STILL_ACTIVE

    def kill(self):
        k32.TerminateProcess(W.HANDLE(pi.hProcess), 1)


proc = Proc()
# an exception or Ctrl+C must not leave it running on a desktop nobody sees
atexit.register(lambda: proc.poll() is None and proc.kill())
log("engine pid", proc.pid, "folder", os.path.dirname(EXE), "desktop", DESK)
aborted = []


def watch():
    """On the user's desktop: stop the engine if it, or a console or terminal, becomes the foreground there."""
    while proc.poll() is None:
        fg = u32.GetForegroundWindow()
        if fg and fg != fg0:
            pid, cls, t = info(fg)
            if pid == proc.pid or cls in ("ConsoleWindowClass", "CASCADIA_HOSTING_WINDOW_CLASS"):
                proc.kill(); aborted.append((cls, t, pid)); log("ABORT: focus went to", cls, repr(t), "of pid", pid)
                return
        time.sleep(0.02)


EnumProc = ctypes.WINFUNCTYPE(W.BOOL, W.HWND, W.LPARAM)


def info(h):
    pid = W.DWORD(); u32.GetWindowThreadProcessId(h, ctypes.byref(pid))
    cls = ctypes.create_unicode_buffer(64); u32.GetClassNameW(h, cls, 64)
    t = ctypes.create_unicode_buffer(64); u32.GetWindowTextW(h, t, 64)
    return pid.value, cls.value, t.value


def windows():
    """(hwnd, class, title, visible) of the engine's top-level windows."""
    found = []

    def cb(h, _):
        pid, cls, t = info(h)
        if pid == proc.pid:
            found.append((h, cls, t, bool(u32.IsWindowVisible(h))))
        return True

    u32.EnumWindows(EnumProc(cb), 0)
    return found


def guard():
    if aborted:
        sys.exit(1)


threading.Thread(target=watch, daemon=True).start()
# this thread now works on the engine's desktop: its windows are found, captured and sent keys there
assert u32.SetThreadDesktop(W.HANDLE(hdesk)), ctypes.WinError()


hwnd = None
while hwnd is None and time.time() - T0 < 60 and proc.poll() is None:
    guard()
    hwnd = next((h for h, c, t, _ in windows() if t == "Kamimashita Engine"), None)
    time.sleep(0.02)
log("windows:", [(c, t, v) for _, c, t, v in windows()])
if hwnd is None:
    log("no window; exit code", proc.poll()); sys.exit(1)

status = ""
while "first frame" not in status and "error" not in status and time.time() - T0 < 120 and proc.poll() is None:
    guard()
    time.sleep(0.05)
    status = open(STATUS, encoding="utf-8").read() if os.path.exists(STATUS) else ""
log("status:", status.strip() or "(none)")
for _ in range(60):  # the first screen settles (the title movie since test 82)
    guard(); time.sleep(0.05)


class BIH(ctypes.Structure):
    _fields_ = [("size", W.DWORD), ("w", W.LONG), ("h", W.LONG), ("planes", W.WORD), ("bits", W.WORD),
                ("comp", W.DWORD), ("img", W.DWORD), ("x", W.LONG), ("y", W.LONG), ("used", W.DWORD),
                ("imp", W.DWORD)]


if proc.poll() is None and "first frame" in status and "error" not in status:
    h_ = W.HWND(hwnd)
    c = W.RECT(); u32.GetClientRect(h_, ctypes.byref(c))
    w, h = c.right, c.bottom
    hdc = u32.GetDC(h_); mdc = g32.CreateCompatibleDC(hdc); bmp = g32.CreateCompatibleBitmap(hdc, w, h)
    g32.SelectObject(mdc, bmp)
    ok = u32.PrintWindow(h_, mdc, 3)  # PW_CLIENTONLY | PW_RENDERFULLCONTENT
    buf = ctypes.create_string_buffer(w * h * 4)
    g32.GetDIBits(mdc, bmp, 0, h, buf, ctypes.byref(BIH(ctypes.sizeof(BIH), w, -h, 1, 32, 0, 0, 0, 0, 0, 0)), 0)
    Image.frombuffer("RGBA", (w, h), buf, "raw", "BGRA", 0, 1).convert("RGB").save(f"{OUT}/start_screen.png")
    g32.DeleteObject(bmp); g32.DeleteDC(mdc); u32.ReleaseDC(h_, hdc)
    log("shot", w, h, "printwindow", ok)
    vk = 0x1B  # Esc on the first screen ends the program
    lp = 1 | (u32.MapVirtualKeyW(vk, 0) << 16)
    u32.PostMessageW(h_, 0x100, vk, lp); time.sleep(0.06); u32.PostMessageW(h_, 0x101, vk, lp | (3 << 30))
    for _ in range(200):
        guard()
        if proc.poll() is not None:
            break
        time.sleep(0.05)
if proc.poll() is None:
    proc.kill(); log("still running after Esc: stopped")
log("exit code", proc.poll(), "aborted", aborted)
u32.CloseDesktop(W.HANDLE(hdesk))
ok = "first frame" in status and "error" not in status and proc.poll() == 0
log("PASS" if ok else "FAIL")
sys.exit(0 if ok else 1)
