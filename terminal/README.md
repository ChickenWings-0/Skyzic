# beatscope, Skyzic's terminal show

By [bhavya porwal](https://github.com/Bhavya2007-18). In Skyzic it opens from the tray icon or
the settings, see [the main README](../README.md#the-terminal-show). It also works by itself, in
any terminal on Windows, macOS and Linux.

beatscope is a music visualizer that runs in a terminal and follows whatever your computer
is playing. Start it, play something in Spotify, a YouTube tab, VLC or any other app, and it

- **finds the track** and fetches its time-synced lyrics,
- **listens to the singer** and lights up each word as it is sung,
- **picks a style** to suit the genre, out of nine animated worlds,
- **moves with the actual sound**: kick, snare, bass and drops drive the picture.

Everything on screen is made of text characters.

## Build and run

With [Rust](https://rustup.rs) 1.88 or newer, in this folder:

```sh
cargo run --release        # try it
cargo install --path .     # or put the `beatscope` command on your PATH
```

Then:

```sh
beatscope              # follow your music
beatscope --demo       # see it with nothing playing
beatscope --doctor     # check that detection and capture work
beatscope --calibrate  # once for each pair of wireless headphones
```

macOS and Linux need one more small tool to see your tracks or sound, see
[Setup by system](#setup-by-system).

Use a terminal with TrueColor: Windows Terminal, iTerm2, Kitty, WezTerm, Alacritty, GNOME
Terminal or macOS 26 Terminal. A bigger window or a smaller font gives more detail. Lyrics in
large type need roughly 120 columns.

## Keys

| Key | Action |
| --- | --- |
| `1` - `9` | Style preset: Relic, Riot, Ember, Cypher, Neon, Drift, Carnival, Aria, Pulse |
| `a` | Let each song pick its own style (the default) |
| `0` | Genre scenes, chosen to suit the track |
| `g` / `Tab` | Next genre scene, ending at Auto |
| `[` / `]` | Lyrics 50 ms earlier / later. Remembered for each track |
| `,` / `.` | Sound is heard 10 ms sooner / later. Moves lyrics and beats. Remembered for each device |
| `l` | Lyrics on / off |
| `h` | Status bar on / off |
| `i` | Look the track up again, or identify it by sound |
| `q` / `Esc` | Quit |

Some lyrics have a time for every word, others only for every line. In the second case
beatscope looks for word times in other versions of the song and takes them over. If there
are none, they are estimated from the pace of the song, and styles 4 to 9 write each line quickly
as it begins.

For slowed and sped-up edits, lyric times are rescaled from the original by comparing song
lengths.

## Sync

Two things put words and beats out of step with what you hear, and beatscope handles both.

**The lyrics fit another recording.** A video has an intro, the player reports its position
late, or the words have no times. So beatscope listens for the singer. A small speech model
runs on your computer, about a tenth of one processor core, and nothing is sent anywhere. It
first finds out by how much the lyrics are off, usually within half a minute of singing but
sometimes later. Then it notes when each word is really sung. The status bar shows
`syncing by ear`, and `synced by ear` once most words are known.

- **The first time you play a song**, words still to come can only be estimated, because
  nobody has heard them yet. They are typically about 0.2 s off once the singer is found.
- **From the second time on**, the words that were heard have their own times. In 21 test
  songs they were typically 0.09 s off, and 0.04 to 0.06 s where the singing is clear.
- Very dense mixes and strongly altered voices can stay out of reach. The lyrics then keep
  the times from the database, and `[` and `]` move them.

**The sound arrives late.** Wireless headphones play 0.1 to 0.3 s after the computer sends
the sound, and the system does not say so. The screen waits 0.2 s for devices that are known
to be wireless. Run `beatscope --calibrate` once with your headphones on: tap along to twelve
clicks, then use the arrow keys until flash and click come together. `,` and `.` change the
same value while music plays.

## Options

| Option | Meaning |
| --- | --- |
| `--style <n>` | `auto`, a style preset, or `0` for the genre scenes (default `auto`) |
| `--scene <name>` | Start with a genre scene: `edm`, `hiphop`, `lofi`, `rock`, `synthwave` or `classical` |
| `--fps <n>` | Frame rate cap, 10 to 144 (default 60) |
| `--font block\|slant` | Lettering for the active lyric line |
| `--color auto\|truecolor\|256` | Colour depth |
| `--offline` | No lyrics or genre lookups |
| `--demo` | Built-in demo song, no sound |
| `--calibrate` | Measure how late your headphones play |
| `--doctor` | Check sessions, audio capture and network, then exit |

| Environment variable | Meaning |
| --- | --- |
| `AUDD_API_TOKEN` | Lets `i` identify unknown audio through [AudD](https://audd.io) |
| `LASTFM_API_KEY` | Adds Last.fm tags to the genre lookup |

## Setup by system

### Windows 10 (1809+) and 11

No permissions and no extra software. Tracks come from the System Media Transport
Controls and sound from WASAPI loopback on the default output device.

VLC 3, mpv, MPC-HC and Winamp do not report to Windows, so beatscope reads their
window title instead. It sees the name but not the position, so lyrics are timed from
when the track first appears and pauses are inferred from silence. Start beatscope
before the song, and nudge with `[` and `]` if needed.

### Linux

Tracks come from MPRIS over D-Bus, which most players and browsers support. VLC
needs its "D-Bus control interface" enabled; mpv needs the `mpv-mpris` plugin.

Sound is recorded from the default sink's monitor with `parec` or `pw-record`:

```sh
sudo apt install pulseaudio-utils    # Debian, Ubuntu
sudo dnf install pulseaudio-utils    # Fedora
sudo pacman -S libpulse              # Arch
```

Building needs a C compiler (`build-essential` or your distribution's equivalent).

### macOS

Install [media-control](https://github.com/ungive/media-control) so tracks can be
read. It is the only option that works for every app on macOS 15.4 and later:

```sh
brew install media-control
```

Without it, beatscope tries `nowplaying-cli`, then AppleScript for Spotify, Music
and VLC. AppleScript asks for permission under Privacy & Security > Automation.

Sound uses a Core Audio process tap on macOS 14.6 or later. macOS asks for permission
the first time; if the visuals stay still, allow your terminal under Privacy &
Security > Screen & System Audio Recording and restart it. On older versions,
install [BlackHole](https://github.com/ExistentialAudio/BlackHole) and send your output
through a Multi-Output Device that includes it.

## Styles

A style takes over the whole screen, typography included. By default each song picks
its own, from its genre:

| Key | Style | Songs |
| --- | --- | --- |
| `1` | Relic | Sad, indie, folk, acoustic, and slow pop and rock |
| `2` | Riot | Rock, punk, metal |
| `3` | Ember | Love songs, known by their title or genre |
| `4` | Cypher | Hip-hop, rap, trap, drill |
| `5` | Neon | Pop, synthwave, disco, funk, K-pop |
| `6` | Drift | Lo-fi, jazz, chill, R&B, soul, blues, ambient |
| `7` | Carnival | Latin, reggae, Afrobeats, Punjabi, bhangra, Bollywood dance numbers |
| `8` | Aria | Classical, sufi, ghazal, qawwali, devotional, soundtracks |
| `9` | Pulse | EDM, house, techno, phonk, drum and bass, dubstep |

For pop, rock and Bollywood the tempo decides too, which takes about seven seconds to
settle. Pressing a number key keeps that style until you press `a`.

**1, Relic.** A monochrome collage: carved figures cut out over torn posters and
ink, annotated like a museum plate. The camera travels to a new composition as the
lyrics move on, and at drops. Each annotation shows live data:

| On screen | Shows |
| --- | --- |
| Large typewriter lines | The lyrics, typed as they are sung. Every letter grows thorned vines, leaves and roses that lean with the kick, and a sung line withers and drops its petals |
| Ring of numerals | Steps round on every kick; its hand goes round once per song |
| Ruler on the right edge | Spectrum, bass at the bottom |
| Plumb line | Waveform |
| Dated axis | The song, marked where the singing returns |
| Numerals in a break | Seconds until the next line |

**2, Riot.** A screen-printed punk gig poster in the middle of a rave: black, paper
white and one loud ink that changes with every cut. The cuts go round five scenes: an
artist on stage over a cheering crowd, a giant guitar under high voltage, a street punk
in front of a brick wall, a wall of loudspeakers, and a record deck.

| On screen | Shows |
| --- | --- |
| Shock pulses | Every kick sends out a ring that bends the picture as it passes |
| Poster type | The lyrics, dripping ink. Each line is dealt a random scenario: slammed on letter by letter, or word by word from the right, the left, above, below, far behind or in a spin, in shuffled combinations. A sung line shatters, a different way each time |
| Spikes on the type, the mohawk, the light wall, the record's grooves | Spectrum |
| Speaker cones | Bass in the big ones, other bands in the small ones |
| Guitar strings | Swing with their part of the spectrum |
| Lightning | Snare and drops |
| Bars at the bottom | The song, drawn from the loudness heard so far |

The picture flashes to a negative at most once every four seconds, on a drop, and
large areas of light pulse less than three times a second. It is still a busy, fast-moving
style; if you are sensitive to flashing light, use style 1.

**3, Ember.** Love songs. A girl and a boy in 32 small drawn scenes, coloured in gradients
that run from pink to red: by a river, on swings, on bicycles, under one umbrella, in a
rowing boat, on a big wheel, by a campfire, on a scooter, in a balloon, on a beach, in the
snow, in a library, with a guitar, among sunflowers, by a lighthouse, on a carousel and
more. They come in a new random order every time, at sunset, dusk or morning, and none
returns before all have been shown. The picture changes on the beat, and the music
decides how:

| The music | The picture |
| --- | --- |
| Fast, strong beats | A flashback: a new memory on every beat, with a long one now and then |
| Medium beats | A new scene every four beats, melting, sweeping or opening like a heart |
| Small or slow beats | The scene stays, and flowers grow from anywhere until they fill the window. After a while they wither and the next scene is behind them |

| On screen | Shows |
| --- | --- |
| Golden type | The lyrics, typed as they are sung. Each letter lands white hot and cools to gold, and grows vines, leaves and roses. A sung line burns out and drops its petals |
| Embers in the air | More of them as voices and high notes get stronger |
| Bulbs, windows and fairy lights | Spectrum |
| Sun, moon, lanterns and waves | Swell slowly with the bass |
| Thread with a heart | The song |

Pictures never change more than three times a second and always fade into each other. In
fast songs that is still a lot of movement; if you are sensitive to it, use style 1.

**Styles 4 to 9 are films.** Each is one world of twelve places, and works the same way:

- **The camera travels.** It follows the street, climbs from floor to floor, walks beside the
  leading figure, or goes through something: a train door, a loudspeaker, a church window. Old
  and new place are both in the picture on the way, so it never looks like a slide show.
- **The lyrics stand in the scene.** Each line gets a free place around the people and objects,
  never the one just used: in one block, word by word around the figure, or small and calm.
- **The song directs.** Lyric times are known in advance, so a move ends on the first word of
  a line. Loud and fast parts get quick moves, quiet ones slow journeys. A chorus returns to
  its own scene. Without lyrics, moves land on the beat.
- **It is different every time.** Places, sides, colours, props and clothes are dealt anew.

Fast lines come in short phrases, so the letters stay large; so do long lines in small windows.
Words to come wait in grey and light up as they are sung.

**4, Cypher.** One city at night, from the subway to the roofs: platform, train, graffiti
tunnel, dance circle, lowrider, corner shop in the rain, court, a wall being painted, recording
booth, turntables, stage and rooftop. The lyrics are fat graffiti, sprayed on as they are rapped
and rolled over with grey paint. Warm lamps for boom bap, cold fog or purple haze for slow trap
and drill.

**5, Neon.** A strip in the eighties, driven at night: coast road, drive-in cinema, diner, motel
pool, video set, arcade, the inside of a game, dance floor, roller rink, karaoke bar, a giant
cassette and the skyline. The lyrics are lit like signs, with a tube of light round each letter.

**6, Drift.** One quiet neighbourhood through an evening: a window with a cat, the laundromat, a
tram stop in the rain, a record shop, a record and a coffee, a jazz club, a rooftop garden, a car,
a train on a viaduct and a seat in it, a library, the river. The lyrics are written with a pen and
run like ink in water. It never moves fast.

**7, Carnival.** A street party from noon to night: samba parade, sound system on the beach,
salsa in the street, brass band, food stalls, lanterns over water, drums, giant masks, a fair, a
party bus, fire dancers and the last fireworks. The words jump in, hop on the beat and burst
into confetti.

**8, Aria.** A concert house and what its music dreams: orchestra, grand piano, harp, ballet, a
cathedral, planets, a statue, a violin close up, the foyer, a lake with swans, an organ whose
pipes show the music, and the hall seen from the stage. The lyrics are gold leaf. Held notes leave a trail
of light, and a sung line rises as gold dust. Music without a beat moves it by loudness alone.

**9, Pulse.** A rave from the queue to sunrise: the door, the crowd, a portal, robot arms, a night
road, servers, an LED wall, a ball of particles, a tower of speakers, a wire landscape, a lit
floor and the morning after. One pair of laser colours at a time, and red for phonk. The words
arrive in slices that lock together. While the drums are held back everything tightens, and the
drop opens it.

Songs reported at half or double tempo are brought into the style's own range first. In
styles 4 to 9 the picture changes no more than three times a second and large lights pulse less
often than that. Drift and Aria never whip the camera and never flash.

Every style sets Hindi lyrics (Devanagari) in large type too, with joined headlines,
conjuncts and vowel signs in place. In styles 4 to 9 Hindi and Punjabi are set larger than
Latin, in the open letters of Mukta, whiter and with a stronger dark edge. Other non-Latin
scripts use the terminal's own font.

Styles draw with quarter-block characters, two shades per cell, for finer detail than
the half blocks used by the scenes. Styles 4 to 9 run on `film.rs`: `director.rs` plans the
moves, `place.rs` finds room for the words, `actor.rs` and `props.rs` draw people and things.
Each style is one file that implements `Film`: a map of places drawn in layers, and its letters.

## Genre scenes

Press `0` or `g` for these.

| Genre | Visuals |
| --- | --- |
| EDM, techno, phonk | Neon tunnel. Kicks add speed and send out rings of light |
| Hip-hop, trap, R&B | Bass ring with shockwaves and sparks on 808 hits |
| Lo-fi, jazz, ambient | Aurora over water with light rain |
| Rock, metal | Flames, a jagged waveform, lightning and shake on the snare |
| Synthwave, pop | Striped sun over a neon grid driven by the bass |
| Classical, acoustic, folk | Braille ribbons over ripples that bloom on crescendos |

The genre comes from the player's own tag, telling words in the title, Last.fm (with
a key), iTunes, then MusicBrainz. If none of them knows the track, beatscope guesses
from tempo, bass weight, brightness and drum density. The status bar then says
"by ear". That guess is rough; press `g` to choose for yourself.

## What leaves your computer

- Track title, artist, album and duration go to LRCLIB, iTunes, MusicBrainz and (with
  a key) Last.fm to find lyrics and genre. `--offline` turns this off.
- Audio is analysed in memory and never saved. The one exception is pressing `i` with
  `AUDD_API_TOKEN` set, which sends about 5 seconds to AudD.
- Results are cached in your user cache folder (`--doctor` prints the path).

## Troubleshooting

| Problem | Try |
| --- | --- |
| Stuck on "Listening for music..." | `--doctor` lists what the system reports |
| Track shows but visuals stay still | The sound is going to a device other than the default output |
| "finding lyrics" for a while | LRCLIB can be slow; failed lookups repeat by themselves |
| Wrong lyrics or genre | `i` to look up again, `g` to choose a scene |
| Lyrics early or late | `[` and `]` |
| Low frame rate | Use a GPU-accelerated terminal, a smaller window, or `--fps 30` |
| Blocky or wrong colours | The terminal lacks TrueColor; use `--color 256` |

## How it fits together

```
media_detector  ─► clock ─────────────┐
      │                               ├─► app ─► scenes ─► renderer ─► terminal
      └─► metadata_cleaner ─► lyrics ─┤            ▲
                           └► genre ──┘            │
audio_loopback ─► beat_detector ───────────────────┘
```

| Module | Job |
| --- | --- |
| `media_detector/` | One backend per system, plus the rule for which app to follow |
| `metadata_cleaner` | Turns video titles into an artist, a title and search queries |
| `listen/` | Hears the singer and gives every word its time |
| `delay`, `calibrate` | How late each sound device is heard |
| `clock` | Smooth position between the player's infrequent updates |
| `audio_loopback` | System audio capture that follows device changes |
| `beat_detector` | FFT, per-band onsets and impulses, tempo, tone features |
| `lyrics`, `genre`, `identify` | Online lookups |
| `net` | HTTP client and the per-track cache |
| `scenes/` | One file per genre visual, and the crossfades |
| `styles/` | Style presets, their fine canvases and large type |
| `renderer`, `figlet` | Half-block and Braille canvas, bloom, large type |
| `ui/` | Lyrics overlay and status bar |

`cargo test` runs the test suite. `cargo run --release --example snapshot -- 1 150 42 12`
prints a rendered demo frame as JSON for checking visuals without a terminal. Set `SONG` to
an LRC file to render a style with other lyrics.

## Credits

The bundled FIGlet fonts are Compact (made for this project) plus ANSI Shadow and Slant (by
Glenn Chappell), taken
from the [figlet.js](https://github.com/patorjk/figlet.js) collection.

The figures in Relic are cut from photographs of sculptures in the
[Cleveland Museum of Art](https://www.clevelandart.org/open-access), released under CC0:
*Heroic Head of Pierre de Wissant* by Auguste Rodin (1917.722), *Altarpiece with Relics:
Angel* by Joseph Matthias Götz (1964.357.h), *Kneeling Angel* by Ignaz Günther (1966.18),
*Angel* (1948.475) and *Victory with Cornucopia* (1984.25). Its type is Courier Prime and
Old Standard, both under the SIL Open Font License; the licences are in `assets/fonts`.

In Riot, the far crowd is a silhouette from the photograph
[160308--avantasia](https://commons.wikimedia.org/wiki/File:160308--avantasia.jpg) and the
guitar is from [Stratojv](https://commons.wikimedia.org/wiki/File:Stratojv.jpg), both CC0 on
Wikimedia Commons. The punk, the front row and everything else were drawn for this project.
Its type is Anton, under the SIL Open Font License.

The scenes and flowers of style 3 are drawn by the program itself.

The microphone in
Cypher is cut from [LATE NIGHT](https://commons.wikimedia.org/wiki/File:LATE_NIGHT_(Unsplash).jpg)
by Matt Botsford and the cassette from
[Cassette Shell with Tape](https://commons.wikimedia.org/wiki/File:Cassette_Shell_with_Tape.jpg)
by DiscoA340, both CC0 on Wikimedia Commons. Everything else in styles 4 to 9 is drawn by the
program itself.

The model that hears the words is
[LyricsAlignment-Multilingual](https://github.com/jhuang448/LyricsAlignment-Multilingual) by
Jiawen Huang (MIT). English words are read with the
[CMU Pronouncing Dictionary](http://www.speech.cs.cmu.edu/cgi-bin/cmudict), © Carnegie Mellon
University. Both licences are in `assets/listen`.

Hindi in styles 1 to 3 is set in Vesper Libre and Khand. Styles 4 to 9 use Bowlby One,
Righteous, Kalam, Lilita One, Vesper Libre and Russo One, with Mukta for Hindi and Mukta Mahee
for Punjabi. All are under the SIL Open Font License.

The licences of the Rust packages inside the program are in `packaging/THIRD-PARTY.txt`.
