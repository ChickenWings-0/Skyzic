# Windows

The app is written, compiles without warnings, and its Windows-independent logic is tested. **It has not been run on Windows yet.** Start here when continuing on a Windows PC.

## Build and run

You need the [.NET 10 SDK](https://dotnet.microsoft.com/download). Windows 11 already includes the WebView2 runtime.

```powershell
git clone https://github.com/ChickenWings-0/Skyzic.git
cd Skyzic\windows\Skyzic
dotnet run
```

To make a copy that runs without the SDK:

```powershell
dotnet publish -c Release -r win-x64 --self-contained true -o ..\..\dist
```

Skyzic then lives in the system tray. Click the icon or press `Ctrl+Alt+L` for the show, and `Ctrl+Alt+K` for the waves. (`Win+L` shortcuts are reserved by Windows.)

## What does what

| File | Job |
|---|---|
| `App.cs` | Tray icon, shortcuts, idle start, passing songs and sound along |
| `Media.cs` | What's playing, from Windows' media controls |
| `Sound.cs` | Listens to what the speakers play |
| `StageWindow.cs` | The fullscreen show; loads `stage/index.html` |
| `BarWindow.cs` | The waves; loads `stage/bar.html` |
| `SettingsWindow.cs` | Settings |
| `Store.cs`, `Logic.cs` | Saved files, and logic that's tested on any system |

Lyrics, English letters for Hindi and Punjabi, colors, choreography, sound analysis and all visuals are the same files Fedora uses.

## Check these first

- [ ] The show opens, fills the screen, takes the keyboard, and closes on any key
- [ ] Keys `1`, `2` and `3` switch between Afterglow, Chrome and Eclipse, and a song without lyrics gets Pulse
- [ ] The show runs at the monitor's full rate
- [ ] Hindi and Punjabi lyrics show in English letters, and the setting turns that off
- [ ] Lyrics are in time with Spotify, YouTube and the Apple Music app
- [ ] Apple Music: are artist and album split correctly, and does it report its position?
- [ ] Waves behind the taskbar: does it turn see-through on this Windows version?
- [ ] If not: hide the taskbar in Windows settings, choose "Its own strip", and check it reserves its space
- [ ] Clicks still reach the taskbar, and the taskbar is normal again after quitting
- [ ] Two monitors with different scaling
- [ ] Idle start, and that it stays away during games and films

## Known differences from Fedora

- Skyzic hears everything the PC plays, not just the music app, so a call can move the waves. Windows can capture a single app; that's the next improvement.
- The current lyric line can't be shown in the taskbar.
- Making the taskbar see-through uses an undocumented Windows feature. It works on Windows 10, but newer Windows 11 versions may ignore it. The strip is the fallback.
