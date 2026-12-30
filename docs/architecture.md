# Architecture

## The parts on Fedora

```
 Spotify / browser
   |            |
   | song info  | sound
   v            v
 +---------------------------+        +------------------+
 | Helper app                | -----> | GNOME extension  |
 | player tracking, lyrics,  | levels | Wave Bar, button,|
 | audio analysis, Stage     | <----- | idle timer       |
 +---------------------------+  open  +------------------+
        |
        v
   LRCLIB (lyrics)
```

- **GNOME extension:** draws the waves and owns the button, shortcut and idle timer. It stays small because it runs inside the desktop itself.
- **Helper app:** does everything heavy: player tracking, lyrics, audio analysis and the Stage window. It's a separate process, so a crash can't freeze the desktop.
- **Stage visuals:** a web page drawn with WebGL2, so Windows can reuse them. On Fedora it runs in a WebKitGTK window.

The extension starts the helper and Stage as separate programs. Stage does its own player tracking and listening, so it also works without the extension.

## Folders

| Folder | Contents |
|---|---|
| `core/` | Shared logic with nothing system-specific: names, matching, lyrics, Hindi, Punjabi and Urdu letters, choreography, picking a look, colors, sound analysis, song learning, wave shader |
| `stage/` | Shared pages: Stage (`index.html`) and Wave Bar (`bar.html`), styles, fonts and pictures |
| `linux/` | Player tracking, sound capture, lyrics cache, the Stage window and the helper |
| `extension/` | GNOME extension and its settings |
| `windows/` | Windows app (C#) |
| `terminal/` | The terminal show, beatscope (Rust). A program of its own that shares no code with the rest |
| `tests/` | Core tests, and `rig/` for tests in a real GNOME session |
| `tools/` | Tools for drawing exact frames, and for making the website, its music and the demo songs' covers |

## Song info

Players publish the song, its length and its position through MPRIS, the Linux media interface. The Windows equivalent is the system media transport controls.

## Lyrics

- **Source:** LRCLIB, which is free and needs no key.
- **Line timing:** `syncedLyrics`, in LRC format.
- **Word timing:** when `hasWordSync` is true, `lyricsfile` gives start and end times per word in milliseconds.
- **Matching:** clean the title, then compare artist, title and length. Below a confidence threshold, show nothing.
- **Video titles:** YouTube titles carry labels, film names and several singers. `core/names.js` tries a few cleaned-up readings of a title. If none matches confidently, no lyrics are shown.
- **Hindi, Punjabi and Urdu:** `core/latin.js` rewrites each word (`core/latin-urdu.js` handles Urdu's letters) in English letters without going online. It works on a copy, so the original lyrics stay in the cache.
- **Translations:** some LRCLIB lyrics have an English translation under every line. `core/translated.js` picks a version without one if it can, and otherwise leaves the translation out.
- **Wrong timing:** `core/agree.js` compares the versions of a song and avoids one that most others contradict. Raise `RULES` in `core/lookup.js` when choosing gets better, so saved lyrics are looked up again.
- **Storage:** a local cache on the user's computer only. A lookup that gets cut off is tried again; it isn't saved as "no lyrics".

## Sound

- PipeWire gives each app its own stream, so Skyzic listens to the music player only. Windows 11 can do the same.
- The stream is marked as a monitor. Without that, Bluetooth headphones could switch to call mode.
- `core/analyzer.js` turns sound into bass, mids, highs, beat and tempo 60 times a second. Windows uses the same code.
- The helper sends the extension a few numbers per frame, never raw audio. No audio is saved or uploaded.
- When music pauses or the bar is hidden, listening and drawing stop completely.

## Wave Bar drawing

- GNOME sets the bar's black background with one style rule on `#panel`. The extension overrides it.
- GNOME caches the bar as one image. Waves drawn inside it would force a full redraw every frame, so they go in a separate layer behind it.
- `Shell.GLSLEffect` no longer exists in GNOME 51. Use `Clutter.ShaderEffect` with a static snippet.

## Stage drawing

Each frame has four steps:

1. **Emit:** draw what gives off light.
2. **Glow:** blur that light at several widths.
3. **Room:** light the haze, floor or space with it.
4. **Grade:** entrance, exposure, grain.

**Eclipse** follows light rays as they bend around the black hole, in up to 120 steps for each pixel. **Pulse** draws about 518,000 points on the graphics card, and `core/build.js` decides when it bursts.

The newer looks draw a real scene first, and the words are part of it:

| Look | How it works |
|---|---|
| Riot | Every page is laid out ahead of time. The ink, the dots and the paper are drawn over it |
| Overdrive | `city.js` builds one street per song, and `signs.js` fills it with the song's own words |
| Encore | `crowd.js` animates 2,000 people. They were modeled in 3D once, by `tools/art/people.js`, and are stored as cut-outs that can be lit from any side |
| Helium | `puff.js` blows up each letter the way air would, and `balloons.js` packs hundreds of balloons that press against each other |
| Darkroom | `paper.js` simulates sheets of paper, `liquid.js` the waves in the tray, and `things.js` holds the objects around them |

`lens.js` adds the soft focus of a real camera to Helium and Darkroom.

A worker prepares each line's letters ahead of time, so new lines never cause a stutter. If frames take too long, Stage lowers the detail of that look by itself. If a graphics card can't draw a look at all, another one takes over and the reason is written to the log.

WebKitGTK normally holds pages near 60 frames a second. `linux/web.js` turns that off, so fast monitors can go higher.

Letters are stored as distance fields, which lets them melt, burn and stretch cleanly. Every frame depends only on the time, so any moment can be reproduced for a screenshot.

## The terminal show

`terminal/` is beatscope, a whole program with its own player tracking, lyrics, sound analysis and nine styles. Skyzic for Windows ships the finished program and opens it; `TerminalShow.cs` is all the glue there is.

- **Settings:** Skyzic passes the style, calm mode and "Look up lyrics online" along as options when it starts it.
- **Is it open?** On Windows the program holds a mutex called `Skyzic.Terminal`. Skyzic checks it so only one show is open at a time and the screen stays awake, and the installer checks it before replacing files. Skyzic closes it through an event, `Skyzic.Terminal.Close`.
- **Saved files:** its lyrics, word times and headphone delays are in `%LOCALAPPDATA%\beatscope`, apart from Skyzic's.

## Testing

```bash
npm test                                            # core logic, in seconds
tests/rig/run.sh tests/rig/stage.py                 # Stage in a real GNOME session
tests/rig/run.sh tests/rig/wavebar.py               # Wave Bar
tests/rig/run.sh tests/rig/barlyrics.py             # the lyric line, and English letters
tests/rig/run.sh tests/rig/videos.py                # YouTube titles, several players, privacy
tests/rig/run.sh tests/rig/idle.py                  # idle start and the settings window
MONITORS="2560x1440@60 1920x1080@60" tests/rig/run.sh tests/rig/monitors.py
dotnet run --project windows/Skyzic.Tests           # Windows logic, on any system
(cd terminal && cargo test)                         # the terminal show, a few minutes the first time
```

The rig runs a hidden GNOME Shell with its own home folder, settings and sound server, a fake player, and a fake lyrics service with made-up words. It can't touch your desktop, speakers or headphones. It needs ImageMagick (`magick`) for its test cover.

`tools/shoot.js` and `tools/shoot-bar.js` save exact moments as images. Run them through `tools/isolated.sh`. `tools/look.sh` plays the styles on your own screen and reports how smoothly they ran.

## What has been checked

On Fedora 45 with GNOME 51.2 on Wayland:

| Claim | Result |
|---|---|
| Spotify and browsers are followed, latest first | Yes |
| Only the music app is heard | Yes |
| Bluetooth headphones stay in music mode | Yes |
| Tempo | Within 2 BPM on test loops; real songs may need x2 or ÷2 |
| Lyrics match the player's position | Within 100 ms |
| Hindi, Punjabi, Japanese and Arabic letters display properly | Yes, with made-up lines |
| Ordinary videos get no lyrics | Yes, in the cases tested |
| Time from shortcut to show | Under 1 second |
| Cost of drawing a Stage frame at 2560x1440 | 1 to 3 ms on a fast graphics card |
| Afterglow, Chrome, Eclipse and Pulse on a real 240 Hz screen at 2560x1440 | About 240 frames a second; the slowest frame took 5 to 10 ms |
| Hindi and Punjabi in English letters | All 209 words in a private check list came out as expected |
| Urdu in English letters | Read through on 10 real songs. No Urdu letters were left over |
| The clock stays put while lyric lines change | Yes |
| Wave Bar processor use | About 5% of one core, GNOME and helper together |
| The bar, clock and menus work as before | Yes |
| Turning it off, locking the screen or a crash restores the normal bar | Yes |

Windows has [its own list](windows.md#checked-on-windows-11). What hasn't been checked is listed in the [roadmap](roadmap.md#not-checked-yet).
