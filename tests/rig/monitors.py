import os, sys, time
sys.path.insert(0, os.path.dirname(__file__))
from rig import *

ready()
p = Player("spotify", SONG, bpm=95, app="Spotify")
until("the song is recognised", "ext.song?.title", want="Sodium")
main = shell("Main.layoutManager.primaryIndex")
spots = f"{WINDOWS}.map(w => w.get_monitor()).sort()"
for choice, want in (("primary", [main]), ("secondary", [1 - main]), ("all", [0, 1])):
    shell(f"ext.settings.set_string('stage-monitors', '{choice}')"); shell("(ext.toggleStage(), 1)")
    until(f"'{choice}' opens on the right monitor", spots, 7, want=want)
    until("filling it", f"{WINDOWS}.every(w => w.is_fullscreen())", 3)
    until("with the song", lambda: all((state(i) or {}).get("song") == "Sodium" for i in range(len(want))), 6)
    time.sleep(1.3)
    if choice == "all":
        p.say("seek 13"); time.sleep(1.2); screenshot("both-monitors")
        a, b = state(0), state(1); check("both monitors show the same line", a["line"] == b["line"] and abs(a["position"] - b["position"]) < 0.3, f"{a['line']} / {b['line']}")
    shell("(ext.toggleStage(), 1)"); until("closes everywhere", f"{WINDOWS}.length", 4, want=0)
    until("process ended", "ext.stage === null", 4)
# Hearing most of a song teaches Skyzic where it's loud, for next time.
p.say("song " + json.dumps(dict(title="Quiet Room", artist="Paper Lanterns", duration=12)))
shell("ext.settings.set_string('stage-monitors', 'primary')"); shell("(ext.toggleStage(), 1)"); time.sleep(11.5)
shell("(ext.toggleStage(), 1)"); until("closed", "ext.stage === null", 4)
learned = [json.load(open(os.path.join(d, f))) for d, _, fs in os.walk(f"{RIG}/home/.local/share/skyzic/songs") for f in fs]
check("the song's loudness is remembered", any(len(x.get("profile", {}).get("energy", [])) == 24 for x in learned), learned)
p.quit(); finish()
