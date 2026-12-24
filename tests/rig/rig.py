"""Helpers for driving a real GNOME Shell from a test."""
import json, os, subprocess, sys, time
import gi
from gi.repository import Gio, GLib

RIG, REPO = os.environ["RIG"], os.environ["REPO"]
UUID = "skyzic@chickenwings-0.github.io"
bus = Gio.bus_get_sync(Gio.BusType.SESSION)
passed, failed = [], []

def shell(js):
    """Run JavaScript inside GNOME Shell and return its value."""
    code = f"(() => {{ const ext = Main.extensionManager.lookup('{UUID}')?.stateObj; return JSON.stringify({js}); }})()"
    ok, out = bus.call_sync("org.gnome.Shell", "/org/gnome/Shell", "org.gnome.Shell", "Eval", GLib.Variant("(s)", (code,)), None, 0, 5000, None).unpack()
    if not ok:
        raise RuntimeError(f"{out}  in: {js}")
    out = json.loads(out) if out else None
    return json.loads(out) if isinstance(out, str) else out

def until(what, js_or_fn, timeout=8, want=True):
    """Wait for something to become true, then record it as a passed check."""
    end = time.time() + timeout
    value = None
    while time.time() < end:
        try:
            value = js_or_fn() if callable(js_or_fn) else shell(js_or_fn)
        except Exception as e:
            value = f"error: {e}"
        if value == want or (want is True and value and not str(value).startswith("error")):
            check(what, True)
            return value
        time.sleep(0.1)
    check(what, False, f"last value: {value!r}")
    return value

def check(what, ok, detail=""):
    (passed if ok else failed).append(what)
    print(("  ok    " if ok else "  FAIL  ") + what + (f"  ({detail})" if detail and not ok else ""), flush=True)
    return ok

def start(cmd, **kw):
    return subprocess.Popen(cmd, stdin=subprocess.PIPE, stdout=subprocess.DEVNULL, stderr=open(f"{RIG}/children.log", "a"), **kw)

class Player:
    def __init__(self, bus_name, song, bpm=None, app=None):
        self.p = start(["gjs", "-m", f"{REPO}/tests/rig/player.js", bus_name, json.dumps(song)])
        self.sound = None
        if bpm:
            path = f"{RIG}/drums-{bpm}.raw"
            subprocess.run([sys.executable, f"{REPO}/tests/rig/drums.py", str(bpm), "80", path], check=True)
            self.sound = play(path, app or bus_name)
    def say(self, line):
        self.p.stdin.write((line + "\n").encode())
        self.p.stdin.flush()
    def quit(self):
        for p in (self.p, self.sound):
            if p:
                p.kill()

def play(path, app):
    return start(["paplay", "--raw", "--format=float32le", "--rate=48000", "--channels=1", f"--client-name={app}", f"--property=application.name={app}", path])

def state(view=0):
    """What Stage says it is doing, or None if it isn't running or the report is old."""
    path = f"{RIG}/stage.{view}"
    try:
        if time.time() - os.path.getmtime(path) > 1.5:
            return None
        return json.load(open(path))
    except (OSError, ValueError):
        return None

def is_(key, want):
    return lambda: (state() or {}).get(key) == want

def key(*codes):
    """Press keys together on a real virtual keyboard (Linux key codes)."""
    shell("(global.kbd ??= global.stage.context.get_backend().get_default_seat().create_virtual_device(1), 1)")
    for down in (1, 0):
        for c in codes if down else reversed(codes):
            shell(f"(global.kbd.notify_key(global.get_current_time() * 1000, {c}, {down}), 1)")
            time.sleep(0.02)

def nudge_mouse(steps=8, by=18):
    shell("(global.mouse ??= global.stage.context.get_backend().get_default_seat().create_virtual_device(0), 1)")
    for _ in range(steps):
        shell(f"(global.mouse.notify_relative_motion(global.get_current_time() * 1000, {by}, {by}), 1)")
        time.sleep(0.02)

SUPER, SHIFT, L, K, RIGHT_BRACKET, ONE, TWO, THREE, A, F12, V = 125, 42, 38, 37, 27, 2, 3, 4, 30, 88, 47
WINDOWS = "global.get_window_actors().map(a => a.meta_window).filter(w => w.title === 'Skyzic')"

def screenshot(name, area=None):
    path = f"{RIG}/shots/{name}.png"
    if area:
        bus.call_sync("org.gnome.Shell.Screenshot", "/org/gnome/Shell/Screenshot", "org.gnome.Shell.Screenshot", "ScreenshotArea", GLib.Variant("(iiiibs)", (*area, False, path)), None, 0, 8000, None)
    else:
        bus.call_sync("org.gnome.Shell.Screenshot", "/org/gnome/Shell/Screenshot", "org.gnome.Shell.Screenshot", "Screenshot", GLib.Variant("(bbs)", (False, False, path)), None, 0, 8000, None)
    return path

def cpu(pid, seconds=3):
    """Share of one processor core used, in percent."""
    tick = os.sysconf("SC_CLK_TCK")
    def used():
        with open(f"/proc/{pid}/stat") as f:
            parts = f.read().rsplit(")", 1)[1].split()
        return (int(parts[11]) + int(parts[12])) / tick
    a = used(); time.sleep(seconds)
    return (used() - a) / seconds * 100

def settings_work():
    """GNOME opens a window with an error in it when settings fail to load, so a window alone proves nothing."""
    return "Failed to open preferences" not in open(f"{RIG}/stderr.log", errors="replace").read()

def ready():
    until("GNOME Shell starts", lambda: shell("1") == 1, 20)
    until("the extension loads without errors", f"Main.extensionManager.lookup('{UUID}')?.state", 10, want=1)
    shell("(Main.overview.hide(), 1)")
    until("desktop is showing", "!Main.overview.visible", 5)
    # In a fresh session GNOME ignores the first shortcut it sees, its own included. Use that one up.
    key(SUPER, SHIFT, F12); time.sleep(0.6)

def finish():
    log = open(f"{RIG}/shell.log").read()
    # Tests bring windows forward without a real click, which GNOME remarks on. Real clicks don't cause it.
    log = "\n".join(l for l in log.splitlines() if "with a bad serial" not in l)
    bad = [l for l in log.splitlines() if ("skyzic" in l.lower() and any(w in l for w in ("Error", "error", "CRITICAL", "WARNING", "JS")))]
    # Settings run in their own process, which reports here. GNOME shows a window even when they fail to load.
    bad += [l for l in open(f"{RIG}/stderr.log", errors="replace").read().splitlines() if "JS ERROR" in l]
    check("nothing about Skyzic in the error log", not bad, " | ".join(bad[:4]))
    print(f"\n{len(passed)} passed, {len(failed)} failed")
    for f in failed:
        print("  failed:", f)
    sys.exit(1 if failed else 0)

SONG = dict(title="Sodium", artist="Paper Lanterns", album="Night Bus", duration=42)
