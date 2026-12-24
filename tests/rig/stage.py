import os, sys, time
sys.path.insert(0, os.path.dirname(__file__))
from rig import *

ready()
subprocess.run(["magick", "-size", "640x640", "gradient:#0b2a5b-#f0476a", "(", "-size", "640x640", "radial-gradient:#ffd27a-none", "-geometry", "+120-80", ")", "-composite", f"{RIG}/cover.png"], check=True)
p = Player("spotify", dict(SONG, art=f"file://{RIG}/cover.png"), bpm=95, app="Spotify")
until("the song is recognised", "ext.song?.title", want="Sodium")
t0 = time.time(); key(SUPER, SHIFT, L)
until("the shortcut opens Stage", f"{WINDOWS}.length", want=1)
until("it fills the screen, in front, with focus", f"{WINDOWS}[0].is_fullscreen() && {WINDOWS}[0].has_focus()")
until("the song reaches Stage", is_("song", "Sodium"))
print(f"        button to show: {time.time() - t0:.1f} s")
until("every lyric line is there", lambda: (state() or {}).get("lines", 0) >= 9)
check("the chorus drop is found", state()["drops"] >= 1)
until("sound drives the picture", lambda: state()["levels"]["bass"] > 0.3)
until("letters are prepared ahead of time", lambda: state()["ready"] >= 2)

def drift():
    s = state(); return abs(s["position"] - s["clock"]["position"])
p.say("seek 12.5"); until("a jump is followed", is_("line", "burn it slow"), 3)
time.sleep(0.6); check("lyrics are within 100 ms of the player", drift() < 0.1, f"{drift() * 1000:.0f} ms")
screenshot("stage-chorus")
p.say("seek 6.8"); until("jumping back works", is_("line", "your name in sodium"), 3); time.sleep(0.7); screenshot("stage-verse")
p.say("pause"); time.sleep(0.6); a = state()["position"]; time.sleep(0.6)
check("pausing freezes the show", abs(state()["position"] - a) < 0.03, f"{a} -> {state()['position']}")
check("but the room keeps moving", len({subprocess.run(["md5sum", screenshot(f"paused-{i}")], capture_output=True, text=True).stdout.split()[0] for i in range(2)}) == 2)
p.say("play"); time.sleep(0.6); check("playing carries on", state()["position"] > a + 0.2)

key(TWO); until("2 switches to Chrome", is_("style", "chrome"), 3); p.say("seek 12.6"); time.sleep(1.4); screenshot("stage-chrome")
key(THREE); until("3 switches to Eclipse", is_("style", "eclipse"), 3); p.say("seek 12.6"); time.sleep(1.6); screenshot("stage-eclipse")
check("still open after those keys", shell(f"{WINDOWS}.length") == 1)
key(RIGHT_BRACKET); key(RIGHT_BRACKET)
until("] moves the lyrics later", lambda: abs(state()["delay"]["device"] - 0.1) < 0.001, 3)
check("and it's remembered for this speaker", json.load(open(f"{RIG}/home/.local/share/skyzic/outputs.json")).get("test-speaker") == 0.1)

p.say("song " + json.dumps(dict(title="Quiet Room", artist="Paper Lanterns", duration=40, art=f"file://{RIG}/cover.png")))
until("the next song appears", is_("song", "Quiet Room"), 5)
check("a song without lyrics uses Pulse", state()["style"] == "pulse")
time.sleep(2.6); screenshot("stage-pulse")
g = state()["gaps"]; print("        frame times (ms):", g)
check("motion is smooth", g["median"] < 18 and g["p99"] < 34, g)

key(A); until("any other key closes it", f"{WINDOWS}.length", 4, want=0)
until("and its process ends", "ext.stage === null", 4)
shell("(ext.press(), 1)"); until("the icon opens it too", f"{WINDOWS}.length", 6, want=1)
until("ready again", is_("song", "Quiet Room"), 6); time.sleep(1.4)
key(SUPER, SHIFT, L); until("the shortcut also closes it", f"{WINDOWS}.length", 4, want=0)

saved = lambda: [json.load(open(os.path.join(d, f))) for d, _, fs in os.walk(f"{RIG}/home/.cache/skyzic/lyrics") for f in fs]
check("lyrics are kept on this computer", any((s.get("found") or {}).get("syncedLyrics") for s in saved()))

# Locking the screen turns extensions off, and unlocking turns them on again.
shell("(Main.screenShield.lock(false), 1)"); until("the screen locks", "Main.screenShield.locked", 6)
time.sleep(1); check("nothing of Skyzic runs behind the lock screen", subprocess.run(["pgrep", "-f", f"{RIG}.*(helper|stage).js"], capture_output=True).returncode != 0)
shell("(Main.screenShield.deactivate(false), 1)"); until("it unlocks", "!Main.screenShield.locked", 6)
until("and Skyzic is back", "ext.song?.title", want="Quiet Room"); time.sleep(1)
check("with one helper, not two", len(subprocess.run(["pgrep", "-f", f"{RIG}.*helper.js"], capture_output=True, text=True).stdout.split()) == 1)
key(SUPER, V); until("with a menu open", "Main.panel.statusArea.dateMenu.menu.isOpen", 3); time.sleep(0.3)
key(SUPER, SHIFT, L); until("the shortcut still works after a lock, even then", f"{WINDOWS}.length", 6, want=1)
until("in front", f"{WINDOWS}[0].has_focus()", 4); time.sleep(1.5); key(A); until("and closes", f"{WINDOWS}.length", 4, want=0)
p.quit(); finish()
