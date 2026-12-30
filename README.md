# Skyzic

Press a button while music is playing, and your screen becomes the song.

**[Website and downloads](https://chickenwings-0.github.io/Skyzic/)**

| | | |
|---|---|---|
| ![Riot](docs/images/riot.jpg) | ![Overdrive](docs/images/overdrive.jpg) | ![Encore](docs/images/encore.jpg) |
| ![Afterglow](docs/images/afterglow.jpg) | ![Chrome](docs/images/chrome.jpg) | ![Eclipse](docs/images/eclipse.jpg) |
| ![Helium](docs/images/helium.jpg) | ![Darkroom](docs/images/darkroom.jpg) | ![Pulse](docs/images/pulse.jpg) |

- **Stage** is a fullscreen lyric show, timed to the vocal and colored by the album cover. It has nine looks, and picks one that suits the song. It starts when you press the button, or by itself after 5 idle minutes of music.
- **Wave Bar** turns the black background of the GNOME top bar into waves that move with the music.
- **[Terminal show](#the-terminal-show)** plays the song in a terminal window on Windows, as moving pictures made of text. It has nine styles of its own.

![Wave Bar patterns](docs/images/wave-bar.png)

Wave Bar can also show the current lyric line beside the clock, lighting up word by word. Turn that on in the settings.

![A lyric line in the top bar](docs/images/bar-lyrics.png)

Works with Spotify, YouTube, Apple Music on the web, and any other player that shows up in your system's media controls.

## Install on Windows

You need Windows 11, 64-bit. Windows 10 should work, but it hasn't been tested.

1. Download **SkyzicSetup** from the [newest release](https://github.com/ChickenWings-0/Skyzic/releases/latest), and open it.
2. If Windows says "Windows protected your PC", choose **More info**, then **Run anyway**. It shows this for new apps that aren't signed yet. Leave Windows Security turned on.
3. Play some music and press `Ctrl+Alt+L` for Stage, or `Ctrl+Alt+T` for the terminal show.

There's also a portable zip that doesn't need installing.

To update, right-click the Skyzic icon near the clock and choose **Check for updates**. If there's a newer version, Skyzic downloads it, installs it and starts again. The portable version is updated by hand.

## Install on Fedora

You need GNOME 51.

```bash
git clone https://github.com/ChickenWings-0/Skyzic.git
cd Skyzic
./install.sh
```

Then log out and back in. To remove it: `./install.sh --uninstall`

## Use it

| Press | What happens |
|---|---|
| `Super+Shift+L`, or click the top bar icon | Start or close the show |
| `Super+Shift+K` | Turn Wave Bar on or off |
| Right-click the icon | Menu, tempo correction and settings |

During the show:

| Key | What it does |
|---|---|
| `1` to `9` | Afterglow, Chrome, Eclipse, Riot, Overdrive, Encore, Helium, Darkroom, Pulse |
| `0` | Back to the look picked for the song |
| `[` `]` | Lyrics earlier or later. Remembered for each speaker or headphone, and for each video |
| `Esc`, any other key, or the mouse | Close |

Want it to stay open while you use the mouse or keyboard? Turn on **Stay open until I press Esc** in the settings.

**Using Bluetooth headphones?** They play sound slightly late, so tap `]` a few times until the words land on the voice. You only do this once.

## The terminal show

![The terminal show](docs/images/terminal.jpg)

The song as moving pictures, made only of text characters. It moves with the drums and the bass, lights up each word as it's sung, and picks one of nine styles by the song's genre:

| | | |
|---|---|---|
| ![Relic](docs/images/terminal/relic.webp) **Relic**: sad, indie, folk | ![Riot](docs/images/terminal/riot.webp) **Riot**: rock, punk, metal | ![Ember](docs/images/terminal/ember.webp) **Ember**: love songs |
| ![Cypher](docs/images/terminal/cypher.webp) **Cypher**: hip-hop, rap | ![Neon](docs/images/terminal/neon.webp) **Neon**: pop, synthwave | ![Drift](docs/images/terminal/drift.webp) **Drift**: lo-fi, jazz, R&B |
| ![Carnival](docs/images/terminal/carnival.webp) **Carnival**: Latin, Punjabi, dance | ![Aria](docs/images/terminal/aria.webp) **Aria**: classical, sufi | ![Pulse](docs/images/terminal/pulse.webp) **Pulse**: EDM, techno |

On Windows, press `Ctrl+Alt+T`, or right-click the Skyzic icon and choose **Start the terminal show**. Press the shortcut again to close the show, or `Ctrl+Alt+L` to switch to Stage. It fills the screen in Windows Terminal, or opens in a normal console window if you don't have that.

| Key | What it does |
|---|---|
| `1` to `9` | Relic, Riot, Ember, Cypher, Neon, Drift, Carnival, Aria, Pulse |
| `A` | Back to the style picked for the song |
| `[` `]` | Lyrics earlier or later |
| `Esc` or `Q` | Close |

It listens for the singer on your computer to find out when each word is sung, so the second time you play a song the words fit better. With Bluetooth headphones, choose **Measure** once in the settings, under **Terminal**.

On Fedora you can build it and run it by hand. It's a program of its own, called beatscope: see [terminal/README.md](terminal/README.md).

## Privacy

To find lyrics, Skyzic sends the song's title, artist, album and length to [lrclib.net](https://lrclib.net). The terminal show also looks up the genre, by sending the same details to iTunes and MusicBrainz. You can turn all of this off in the settings. On Windows, pressing **Check for updates** asks GitHub for the newest version, then downloads and installs it if there is one. Skyzic never checks on its own. Sound is analyzed on your computer and is never saved or sent.

## Good to know

- Stage is not a lock screen, and it never changes your lock settings.
- Skyzic picks a look by what the words are about, how fast they come, and the album cover. You can also set one look for every song in the settings.
- Songs without synced lyrics get Pulse: the album cover becomes a record made of light, which bursts into new shapes when the music drops.
- Hindi, Punjabi and Urdu lyrics are shown in English letters, like "kyun nahi kehte ho". This happens on your computer, so some spellings may be a little off. You can turn it off in the settings. The terminal show keeps their own letters.
- There's a calm mode with less motion and no flashes. In calm mode the terminal show starts with Relic, its calmest style. Calm mode also follows your system's reduced motion setting.
- Lyrics belong to their owners. Skyzic doesn't include any; it looks them up and keeps them on your computer only.

## Windows

The Windows app is new, so [tell us](https://github.com/ChickenWings-0/Skyzic/issues) if something looks wrong. To build it yourself, see [docs/windows.md](docs/windows.md).

| Press | What happens |
|---|---|
| `Ctrl+Alt+L`, or click the tray icon | Start or close the show |
| `Ctrl+Alt+K` | Turn the waves on or off |
| `Ctrl+Alt+T` | Start or close the terminal show |
| Right-click the tray icon | Menu, tempo correction, settings and updates |

The waves sit behind the taskbar where Windows lets it turn see-through, and in their own strip where it doesn't.

## More

Planning and design notes are in [docs](docs/README.md). To run the tests, see [docs/architecture.md](docs/architecture.md#testing).

## License

[GPL-3.0](LICENSE), by ChickenWings-0. The fonts in `stage/fonts` are under the SIL Open Font License; their license files are next to them. The terminal show is by [bhavya porwal](https://github.com/Bhavya2007-18); what it's made from is listed in [its README](terminal/README.md#credits).
