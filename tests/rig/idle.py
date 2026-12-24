import os, sys, time
sys.path.insert(0, os.path.dirname(__file__))
from rig import *

ready()
p = Player("spotify", SONG, bpm=95, app="Spotify")
until("the song is recognised", "ext.song?.title", want="Sodium")
subprocess.run(["gnome-extensions", "prefs", UUID], capture_output=True)
until("the settings window opens", "global.get_window_actors().map(a => a.meta_window.title)", 8)
time.sleep(1.5); check("with the settings in it, not an error", settings_work()); screenshot("settings")
shell("(global.get_window_actors().forEach(a => a.meta_window.delete(global.display.get_current_time_roundtrip())), 1)")
key(A)
shell("ext.settings.set_int('stage-idle-minutes', 1)")
time.sleep(50); check("not too early", shell(f"{WINDOWS}.length") == 0)
until("after a full idle minute the show starts by itself", f"{WINDOWS}.length", 16, want=1)
until("with the song", lambda: (state() or {}).get("song") == "Sodium", 6); time.sleep(1.5)
nudge_mouse(); until("moving the mouse ends it", f"{WINDOWS}.length", 4, want=0)
p.quit(); finish()
