"""A stand-in for the lyrics service. All words here are made up."""
import json, sys, time, urllib.parse
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer

LINES = [(3, "window down"), (6, "your name in sodium"), (9, "say it like heat"), (12, "burn it slow"), (15, "let the whole street know"),
         (19, "nobody on the bridge"), (22, "nobody at the wheel"), (26, "burn it slow"), (29, "let the whole street know"), (34, "slower and slower until the last train leaves the platform and nobody is left to say goodbye")]
LRC = "\n".join(f"[00:{t:02d}.00]{w}" for t, w in LINES)

def words_file():
    out = ['version: "1.0"', "lines:"]
    for t, text in LINES:
        ws = text.split()
        out += [f'- text: "{text}"', f"  start_ms: {t*1000}", f"  end_ms: {t*1000+2000}", "  words:"]
        for i, w in enumerate(ws):
            out += [f'  - text: "{w} "', f"    start_ms: {t*1000+i*2000//len(ws)}", f"    end_ms: {t*1000+(i+1)*2000//len(ws)}"]
    return "\n".join(out) + "\n"

HINDI = "[00:01.00]सड़क की पीली रोशनी\n[00:20.00]ਤੇਰੀ ਯਾਦ ਘੁੰਮਦੀ ਰਹਿੰਦੀ"
SONGS = [
    dict(id=4, trackName="Peeli Roshni", artistName="Paper Lanterns", albumName="", duration=40.0, instrumental=False, hasWordSync=False, syncedLyrics=HINDI, lyricsfile=None, plainLyrics=""),
    dict(id=1, trackName="Sodium", artistName="Paper Lanterns", albumName="Night Bus", duration=42.0, instrumental=False, hasWordSync=True, syncedLyrics=LRC, lyricsfile=words_file(), plainLyrics=""),
    dict(id=2, trackName="Sodium", artistName="Someone Else", albumName="", duration=300.0, instrumental=False, hasWordSync=False, syncedLyrics="[00:01.00]wrong song", lyricsfile=None, plainLyrics=""),
    dict(id=3, trackName="Quiet Room", artistName="Paper Lanterns", albumName="", duration=40.0, instrumental=True, hasWordSync=False, syncedLyrics=None, lyricsfile=None, plainLyrics=""),
]

class Handler(BaseHTTPRequestHandler):
    def do_GET(self):
        url = urllib.parse.urlparse(self.path)
        q = {k: v[0].lower() for k, v in urllib.parse.parse_qs(url.query).items()}
        with open(sys.argv[2], "a") as log:
            log.write(json.dumps({"path": url.path, "query": q, "agent": self.headers.get("User-Agent")}) + "\n")
        hits = [s for s in SONGS if q.get("track_name", "?") in s["trackName"].lower()]
        if url.path.endswith("/get"):
            hits = [s for s in hits if s["artistName"].lower() == q.get("artist_name") and abs(s["duration"] - float(q.get("duration", 0))) <= 2]
            body, code = (hits[0], 200) if hits else ({"code": 404}, 404)
        else:
            body, code = hits, 200
        data = json.dumps(body).encode()
        self.send_response(code)
        self.send_header("Content-Type", "application/json")
        self.send_header("Content-Length", str(len(data)))
        self.end_headers()
        self.wfile.write(data)
    def log_message(self, *a): pass

ThreadingHTTPServer(("127.0.0.1", int(sys.argv[1])), Handler).serve_forever()
