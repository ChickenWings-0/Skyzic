# Windows

The app runs on Windows 11 (26H2, x64). Several things still need a person or other hardware to check; they're listed below.

## Build and run

You need the [.NET 10 SDK](https://dotnet.microsoft.com/download), and [Rust](https://rustup.rs) for the terminal show. Windows 11 already includes the WebView2 runtime.

```powershell
git clone https://github.com/ChickenWings-0/Skyzic.git
cd Skyzic\windows\Skyzic
dotnet run
```

Without the terminal show built, Skyzic runs but doesn't offer it. To build it, run `cargo build --release` in the `terminal` folder first.

To make the downloads, run `windows\build.ps1`. It puts a portable zip in `dist`, and an installer too if [Inno Setup 6 or newer](https://jrsoftware.org/isinfo.php) is installed or its `ISCC.exe` is passed with `-InnoSetup`. Neither needs the .NET SDK to run. Both include `THIRD-PARTY-NOTICES.txt`; update it when a bundled package changes.

Skyzic then lives in the system tray. Click the icon or press `Ctrl+Alt+L` for the show, `Ctrl+Alt+K` for the waves, and `Ctrl+Alt+T` for the terminal show. (`Win+L` shortcuts are reserved by Windows.)

For each release, raise `Version` in `Skyzic.csproj` and tag the release with the same number, such as `v0.2.0`. Otherwise "Check for updates" won't notice it.

## What does what

| File | Job |
|---|---|
| `App.cs` | Tray icon, shortcuts, idle start, passing songs and sound along |
| `Media.cs` | What's playing, from Windows' media controls |
| `Sound.cs`, `AppSound.cs` | Listens to the music app, or to everything if it can't be singled out |
| `TerminalShow.cs` | Opens the terminal show, `terminal\beatscope.exe` |
| `StageWindow.cs` | The fullscreen show; loads `stage/index.html` |
| `BarWindow.cs` | The waves; loads `stage/bar.html` |
| `Guard.cs` | Gives the taskbar its normal background back if Skyzic crashes |
| `SettingsWindow.cs` | Settings |
| `Updates.cs` | The "Check for updates" button. It compares the app's version with the newest GitHub release, downloads the installer and checks its SHA-256. The installer waits for Skyzic to close, sets the old version aside, and starts Skyzic again. If it fails, the old version comes back |
| `Store.cs`, `Logic.cs` | Saved files, and logic that's tested on any system |
| `StorePackage.cs`, `store/` | The Microsoft Store version, and what it does differently |
| `installer/`, `build.ps1` | The installer, the portable zip and the Store package |

Lyrics, English letters for Hindi, Punjabi and Urdu, colors, choreography, sound analysis and all visuals are the same files Fedora uses.

Chats and calls (WhatsApp, Google Meet, Discord, Teams, Zoom, Telegram, Messenger, Slack, Skype) are ignored, both as apps and as browser tabs. Tabs are recognised by name, in `Logic.IsChat`.

## Where the waves go

| Setting | What happens |
|---|---|
| Pick what works here (default) | Behind the taskbar on Windows 10, or when TranslucentTB is running. Otherwise the strip |
| Behind a see-through taskbar | Always behind. If the taskbar is set to hide, the waves stay when it slides away. On Windows 11 the taskbar may stay solid and hide them |
| Its own strip | A strip above the taskbar, or at the bottom edge if the taskbar is set to hide |

Making the taskbar see-through uses an undocumented Windows feature. Tools like TranslucentTB do it on Windows 11 by putting code inside Explorer. Skyzic doesn't, because Windows updates keep breaking that.

## Checked on Windows 11

With a stand-in player on one 2560x1440, 144 Hz screen and an RTX 4070 laptop:

| Claim | Result |
|---|---|
| The show fills the screen, takes the keyboard, and closes again | Yes |
| Frame rate of Afterglow | 144 a second; the slowest frame took 8 ms |
| Frame rate of all nine previews | 144 a second; 99 of 100 frames took 10 ms or less |
| All nine looks on built-in Radeon 780M graphics at 1920x1080 | Yes, with a few late frames and a little less detail in Afterglow |
| Time from shortcut to song on screen | About 1.2 seconds |
| Lyrics are found, kept, and follow the player's position | Yes |
| A song without lyrics gets Pulse | Yes |
| Style previews play while another song is on | Yes |
| Only the music app is heard | Yes |
| Tempo | Exact on a 120 BPM test loop |
| A player that closes and reopens is followed again | Yes |
| Waves in their own strip | Yes |
| Hidden waves aren't drawn | Yes |
| Install, run and uninstall | Yes |
| The terminal show opens full screen in Windows Terminal, once, and closes again | Yes. Under a second, but the very first time took several |

## Still to check

- [ ] Lyrics are in time by ear with Spotify, YouTube and the Apple Music app
- [ ] Apple Music: are artist and album split correctly, and does it report its position?
- [ ] Keys `1` to `9`, `0`, `[` and `]` during the show
- [ ] Hindi, Punjabi and Urdu lyrics show in English letters, and the setting turns that off
- [ ] Without TranslucentTB: does the taskbar turn see-through, and is it normal again after quitting or a crash?
- [ ] With TranslucentTB: the taskbar slides in over the waves cleanly, and they hide during fullscreen films and games
- [ ] Clicks reach the taskbar through the waves
- [ ] The strip hides during fullscreen games and films, and comes back after
- [ ] "Check for updates" updates an installed copy and starts it again, and only offers a download in the portable version
- [ ] With "Stay open until I press Esc" on, only Esc closes the show, also after an idle start
- [ ] Idle start, that any key closes it, and that it stays away during games and films
- [ ] Bluetooth headphones
- [ ] The terminal show without Windows Terminal, and in the Microsoft Store version
- [ ] An update closes the terminal show first
- [ ] Two monitors with different scaling
- [ ] Windows 10, and ARM
- [ ] The Microsoft Store version on a real PC: it starts, hears music, saves settings, and starts with Windows

## Testing without taking over the screen

| Variable | What it does |
|---|---|
| `SKYZIC_HOME` | A folder to use instead of the real settings and lyrics |
| `SKYZIC_REPORT` | A file that keeps being rewritten with what the app is doing |
| `SKYZIC_OFFSCREEN=1` | Opens the show and settings outside the visible screen |

## Known differences from Fedora

- The terminal show opens on the main monitor, whatever "Show on" says, and shows Hindi in its own letters.
- On Windows 10, Skyzic hears everything the PC plays, not just the music app, so a call can move the waves. Windows 11 can single out one app.
- A browser counts as one app, so all of its tabs are heard together.
- The current lyric line can't be shown in the taskbar.
- The waves are on the main monitor's taskbar only.
