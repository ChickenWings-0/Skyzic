import os, sys, time
sys.path.insert(0, os.path.dirname(__file__))
from rig import *

ready()
normal = shell("Main.panel.get_theme_node().get_background_color().alpha")
check("the bar starts out normal", normal == 255, normal)
subprocess.run(["magick", "-size", "300x300", "gradient:#0b2a5b-#f0476a", f"{RIG}/cover.png"], check=True)
p = Player("spotify", dict(SONG, art=f"file://{RIG}/cover.png"), bpm=95, app="Spotify")
until("the song is recognised", "ext.song?.title", want="Sodium")
until("waves appear", "ext.bar.actor.visible && ext.bar.actor.opacity === 255")
until("the black background steps aside", "Main.panel.get_theme_node().get_background_color().alpha", want=0)
until("sound reaches the waves", "ext.bar.motion.now.bass > 0.3")
until("lyrics are found for the song", "ext.song.lyrics")
until("colors come from the cover", "ext.bar.palette && !ext.bar.palette.mono && ext.bar.settled")
until("tempo is close to 95", "Math.abs(ext.bar.bpm - 95) <= 2", 14)

inputs = json.loads(subprocess.run(["pactl", "-f", "json", "list", "source-outputs"], capture_output=True, text=True).stdout)
props = inputs[0]["properties"] if inputs else {}
check("listening is marked as a monitor, so Bluetooth stays in music mode", props.get("stream.monitor") == "true", props)

bar = [0, 0, 2560, shell("Main.panel.height")]
for pattern in ("smooth", "liquid", "ribbons", "bars"):
    shell(f"ext.settings.set_string('wave-pattern', '{pattern}')")
    time.sleep(0.5)
    screenshot(f"bar-{pattern}", bar)
shell("ext.settings.set_string('wave-pattern', 'smooth')")
shell("ext.settings.set_string('wave-color', 'custom')"); shell("ext.settings.set_int('wave-transparency', 100)"); time.sleep(1.2); screenshot("bar-custom-clear", bar)
shell("ext.settings.reset('wave-color')"); shell("ext.settings.reset('wave-transparency')")
time.sleep(1); screenshot("desktop")

# The bar must still work: click the clock, then the system menu, with a real pointer.
shell("(global.t = global.stage.context.get_backend().get_default_seat().create_virtual_device(0), 1)"); time.sleep(0.8)
# A new pointer's first move only half counts, so let it settle away from the corners.
for x, y in ((900, 700), (1300, 800), (1280, 720)):
    shell(f"(global.t.notify_absolute_motion(global.get_current_time() * 1000, {x}, {y}), 1)"); time.sleep(0.15)
shell("(Main.overview.hide(), 1)"); until("the desktop is in view", "!Main.overview.visible", 4)
def click(js_actor, button=1):
    x, y = shell(f"(() => {{ const a = {js_actor}; const [x, y] = a.get_transformed_position(); return [x + a.width / 2, y + a.height / 2]; }})()")
    shell(f"(global.t.notify_absolute_motion(global.get_current_time() * 1000, {x}, {y}), 1)"); time.sleep(0.15)
    shell(f"(global.t.notify_button(global.get_current_time() * 1000, {button}, 1), 1)"); time.sleep(0.06)
    shell(f"(global.t.notify_button(global.get_current_time() * 1000, {button}, 0), 1)"); time.sleep(0.1)
click("Main.panel.statusArea.dateMenu"); until("the clock still opens", "Main.panel.statusArea.dateMenu.menu.isOpen", 3)
click("Main.panel.statusArea.dateMenu"); until("and closes", "!Main.panel.statusArea.dateMenu.menu.isOpen", 3)
click("Main.panel.statusArea.quickSettings"); until("the corner menu still opens", "Main.panel.statusArea.quickSettings.menu.isOpen", 3)
click("Main.panel.statusArea.quickSettings"); time.sleep(0.4)
click("ext.indicator", 3); until("right-click opens Skyzic's menu", "ext.indicator.menu.isOpen", 3)
time.sleep(0.4); screenshot("menu", [1500, 0, 1060, 520])
shell("(ext.indicator.menu.close(), 1)")

shell_pid = shell("new Gio.Credentials().get_unix_pid()")
def frames():
    a = shell("ext.bar.frames"); time.sleep(2); return (shell("ext.bar.frames") - a) / 2
rate = frames(); check("about 60 frames a second", 50 <= rate <= 64, f"{rate:.0f}")
busy = cpu(shell_pid); print(f"        shell CPU with waves: {busy:.1f}% of one core")
helper = int(shell("Number(ext.helper.get_identifier())")); hc = cpu(helper, 2); print(f"        helper CPU: {hc:.1f}% of one core")
check("low processor use", busy < 25 and hc < 12, f"{busy:.1f} {hc:.1f}")

shell("ext.settings.set_string('wave-bpm-mode', 'custom')"); shell("ext.settings.set_int('wave-bpm', 60)")
check("custom BPM is used", shell("ext.bar.bpm") == 60)
shell("ext.settings.set_string('wave-bpm-mode', 'auto')")
before = shell("ext.bar.bpm"); shell("(ext.scaleTempo(2), 1)")
check("x2 doubles the tempo", abs(shell("ext.bar.bpm") - before * 2) <= 2)
saved = lambda: any("bpmScale\":2" in open(os.path.join(d, f)).read() for d, _, fs in os.walk(f"{RIG}/home/.local/share/skyzic") for f in fs)
until("and it's remembered for the song", saved, 3)

p.say("pause")
until("pausing brings the normal bar back", "Main.panel.get_theme_node().get_background_color().alpha === 255 && !ext.bar.actor.visible", 6)
until("nothing is drawn while paused", "ext.bar.timer === 0", 4)
until("and it stops listening", lambda: "[]" == subprocess.run(["pactl", "-f", "json", "list", "source-outputs"], capture_output=True, text=True).stdout.strip(), 5)
p.say("play"); until("playing brings the waves back", "ext.bar.actor.visible && ext.bar.actor.opacity === 255", 5)

helper_pid = shell("ext.helper.get_identifier()"); os.kill(int(helper_pid), 9)
until("a crashed helper is replaced", f"ext.helper && ext.helper.get_identifier() !== '{helper_pid}' && ext.song?.title === 'Sodium'", 9)
shell("(ext.toggleWave(), 1)"); until("turning Wave Bar off restores the bar", "Main.panel.get_theme_node().get_background_color().alpha === 255 && !ext.bar.actor.visible", 5)
shell("(ext.toggleWave(), 1)")
subprocess.run(["gnome-extensions", "disable", UUID]); time.sleep(0.8)
check("turning the extension off leaves nothing behind", shell("Main.panel.get_theme_node().get_background_color().alpha === 255 && !Main.layoutManager.uiGroup.get_children().some(c => c.name === 'skyzicWaves') && !Main.panel.statusArea['skyzic@chickenwings-0.github.io']"))
check("and no helper keeps running", subprocess.run(["pgrep", "-f", f"{RIG}.*helper.js"], capture_output=True).returncode != 0)
subprocess.run(["gnome-extensions", "enable", UUID]); until("it can be turned on again", "ext.song?.title", want="Sodium")
p.quit(); finish()
