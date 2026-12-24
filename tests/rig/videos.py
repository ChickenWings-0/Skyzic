import os, sys, time
sys.path.insert(0, os.path.dirname(__file__))
from rig import *

ready()
v = Player("brave.instance42", dict(title="Paper Lanterns - Sodium (Official Video) [4K]", artist="PaperLanternsVEVO", duration=44), bpm=95, app="Brave")
until("a music video is recognised", "ext.song?.browser")
until("its lyrics are found despite the messy title", "ext.song.lyrics")
until("its sound is heard", "ext.bar.motion.now.bass > 0.3", 10)
shell("(ext.idled(), 1)"); until("idle start works for music videos", f"{WINDOWS}.length", 6, want=1)
until("with the right lyrics", lambda: (state() or {}).get("lines", 0) >= 9)
time.sleep(1.6); key(RIGHT_BRACKET); until("timing is saved for this video, not the speaker", lambda: state()["delay"]["song"] == 0.05 and state()["delay"]["device"] == 0, 3)
nudge_mouse(1, 2); time.sleep(0.9); check("a bumped desk doesn't close it", shell(f"{WINDOWS}.length") == 1)
nudge_mouse(); until("moving the mouse closes it", f"{WINDOWS}.length", 4, want=0)
v.quit(); until("closing the browser clears the song", "ext.song === null", 5)

v = Player("brave.instance43", dict(title="I Tried Fixing My Bike in 10 Minutes", artist="Garage Person", duration=640))
until("an ordinary video is noticed", "ext.song?.title.startsWith('I Tried')")
until("and gets no lyrics", "ext.song.lyrics", want=False)
shell("(ext.idled(), 1)"); time.sleep(1.5); check("idle start leaves ordinary videos alone", shell(f"{WINDOWS}.length") == 0 and shell("ext.stage === null"))

s = Player("spotify", SONG, bpm=120, app="Spotify")
until("the player that started last is followed", "ext.song?.title", want="Sodium")
until("and the other player's sound is ignored", "ext.bar.bpm && Math.abs(ext.bar.bpm - 120) <= 2", 14)
s.say("pause"); until("when it pauses, the one still playing takes over", "ext.song?.title.startsWith('I Tried')", 4)

log = [json.loads(l) for l in open(f"{RIG}/lyrics-requests.log")]
fields = {k for r in log for k in r["query"]}
check("only title, artist, album and length are ever sent", fields <= {"track_name", "artist_name", "album_name", "duration"}, fields)
count = len(log); shell("ext.settings.set_boolean('lyrics-online', false)"); time.sleep(0.3)
s.say("song " + json.dumps(dict(title="Something Brand New", artist="Nobody", duration=100))); s.say("play")
until("a new song with lookups off", "ext.song?.title", want="Something Brand New"); time.sleep(1.2)
check("sends nothing at all", len(open(f"{RIG}/lyrics-requests.log").readlines()) == count)
v.quit(); s.quit(); time.sleep(0.5)
shell("(ext.toggleStage(), 1)"); until("with nothing playing, it says so instead of failing", is_("song", "Play something"), 6)
time.sleep(3.2); screenshot("stage-nothing"); key(A); until("and still closes", f"{WINDOWS}.length", 4, want=0)
finish()
