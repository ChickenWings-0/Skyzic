"""The line being sung, beside the clock, and the settings window."""
import os, sys, time
sys.path.insert(0, os.path.dirname(__file__))
from rig import *

ready()
subprocess.run(["magick", "-size", "300x300", "gradient:#0b2a5b-#f0476a", f"{RIG}/cover.png"], check=True)
p = Player("spotify", dict(SONG, art=f"file://{RIG}/cover.png"), bpm=95, app="Spotify")
until("lyrics are found for the song", "ext.song?.lyrics")
until("waves appear", "ext.bar.actor.visible && ext.bar.actor.opacity === 255")
bar = [0, 0, 2560, shell("Main.panel.height")]
clock = lambda: shell("Main.panel.statusArea.dateMenu.get_transformed_position()[0]")
row = "ext.lyric.row"
opacities = lambda: shell(f"{row}.get_children().map(c => c.opacity)")
home = clock()
check("nothing is worked out while lyrics are off", shell("ext.lyric === null && ext.line === undefined"))
shell("ext.settings.set_boolean('wave-lyrics', true)"); p.say("seek 12.1")
until("the current line shows in the bar", "ext.lyric.visible && ext.lyric.text", want="burn it slow")
time.sleep(0.25); early = opacities()
check("words wait their turn", early[-1] < 160, early)
check("the clock hasn't moved", clock() == home, f"{home} then {clock()}")
screenshot("bar-lyric", bar)
time.sleep(1.9); late = opacities(); check("and light up once sung", min(late) == 255, late)
shell("(global.seen = [], global.watch = setInterval(() => { for (const c of ext.lyric.view.get_children()) if (c.visible) global.seen.push([c.get_children().map(l => l.text).join('').trim(), Math.round(c.y), c.opacity]); }, 16), 1)")
until("the next line takes over", "ext.lyric.text", 3, want="let the whole street know"); time.sleep(0.5)
seen = shell("(clearInterval(global.watch), global.seen)")
going = [s for s in seen if s[0].replace("\u00a0", " ") == "burn it slow" and 0 < s[2] < 255]
coming = [s for s in seen if s[0].replace("\u00a0", " ") == "let the whole street know" and 0 < s[2] < 255]
check("the old line slides up and fades", len(going) >= 4 and min(s[1] for s in going) < -4, going)
check("the new one rises in", len(coming) >= 4 and max(s[1] for s in coming) > 4, coming)
check("the clock still hasn't moved", clock() == home)
check("old lines are cleared away", shell("ext.lyric.view.get_n_children()") == 1, shell("ext.lyric.view.get_n_children()"))
p.say("seek 34.1"); until("a very long line arrives", "ext.lyric.rows.length >= 2", 4)
time.sleep(0.4); first = shell(f"{row}.get_children().map(l => l.text).join('')"); screenshot("bar-long", bar)
inside = f"(() => {{ const [x] = {row}.get_transformed_position(), r = Main.panel._rightBox.get_transformed_position()[0]; return x + {row}.width <= r && {row}.width <= ext.lyric.view.width; }})()"
check("it fits beside the clock", shell(inside))
until("and its second half follows", lambda: shell(f"{row}.get_children().map(l => l.text).join('')") != first, 4)
p.say("seek 20"); until("jumping in the song shows the right line", "ext.lyric.text", 3, want="nobody on the bridge")
p.say("song " + json.dumps(dict(SONG, title="Peeli Roshni", duration=40))); p.say("seek 1.2")
until("Hindi shows in English letters", "ext.lyric.text", 6, want="Sadak ki peeli roshni"); time.sleep(0.4); screenshot("bar-hindi", bar)
shell("ext.settings.set_boolean('lyrics-latin', false)"); until("or in its own, if that's turned off", "ext.lyric.text", 3, want="सड़क की पीली रोशनी")
shell("ext.settings.reset('lyrics-latin')"); p.say("seek 20.2"); until("Punjabi too", "ext.lyric.text", 4, want="Teri yaad ghumdi rehndi")
shell("(ext.toggleStage(), 1)"); until("and in the show", is_("line", "Teri yaad ghumdi rehndi"), 10); time.sleep(1.2); screenshot("stage-punjabi")
shell("(ext.toggleStage(), 1)"); until("which closes", "ext.stage === null", 6)
p.say("pause"); until("pausing clears the line", "!ext.lyric.visible", 3); time.sleep(0.5)
check("completely", shell("ext.lyric.view.get_n_children()") == 0); p.say("play")
shell("ext.settings.set_boolean('wave-lyrics', false)"); check("turning it off removes it", shell("ext.lyric === null && !Main.panel._centerBox.get_children().some(c => c.name === 'skyzicLyrics')"))

prefs = "global.get_window_actors().map(a => a.meta_window).filter(w => w.get_wm_class() === 'org.gnome.Shell.Extensions')"
shell("(ext.openPreferences(), 1)"); until("settings open", f"{prefs}.length", 10, want=1); time.sleep(1); check("without an error", settings_work())
other = start(["gjs", "-m", f"{RIG}/home/.local/share/gnome-shell/extensions/{UUID}/linux/stage.js", "--window", "--demo=pulse"]); until("another window opens", "global.get_window_actors().length >= 2", 8)
shell("(Main.activateWindow(global.get_window_actors().map(a => a.meta_window).find(w => w.get_wm_class() !== 'org.gnome.Shell.Extensions')), 1)"); until("and covers it", f"!{prefs}[0].has_focus()", 4)
shell("(ext.openPreferences(), 1)"); until("choosing Settings again brings the same window forward", f"{prefs}.length === 1 && {prefs}[0].has_focus()", 4)
other.stdin.write(b"leave\n"); other.stdin.flush(); shell(f"({prefs}[0].delete(global.get_current_time()), 1)"); until("and it closes", f"{prefs}.length", 4, want=0)
p.quit(); finish()
