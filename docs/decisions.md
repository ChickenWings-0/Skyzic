# Decisions and risks

## Decided

| Decision | Why |
|---|---|
| Fedora with GNOME first, Windows later | It's the main desktop, and the easier of the two to change |
| Two modes only: Stage and Wave Bar | The desktop lyrics block and live wallpaper were dropped |
| The terminal show was added as a third | It's beatscope, a finished program, kept whole in `terminal/` so it can go on working by itself |
| All nine styles ship, and each song gets one automatically | Different songs suit different looks. Any style can be pinned |
| Velvet was replaced by Eclipse, and Pulse was rebuilt | Owner's choice: bolder looks, more motion, and no cloth |
| Riot, Overdrive, Encore, Helium and Darkroom were added in 0.4.0 | Owner's choice from eight drafts. They should feel like fan edits made for that song |
| Not sure which look fits? Afterglow | It suits anything. A wrong mood is worse than a plain one |
| Hindi, Punjabi and Urdu are shown in English letters by default | Owner's choice. Our own code does it, so nothing is sent anywhere and Windows gets it too |
| Sound analysis is our own code | One tested version for both systems, with no extra packages |
| Stage visuals use web technology | The same visuals can run on Fedora and Windows |
| Heavy work runs outside the GNOME extension | A crash can't freeze the desktop |
| Lyrics come from LRCLIB | Free, no key, and has word timing for some songs |
| Stage starts after 5 idle minutes, and at once when the button is pressed | Owner's choice. The minutes can be changed |
| Follow the player that started most recently | Simplest rule that matches what people expect |
| Stage opens on the main monitor | Owner's choice. Settings offer the second monitor or all of them |
| Windows picks where the waves go: behind the taskbar if it can be see-through, otherwise a strip | Windows 11 may keep its taskbar solid |
| Skyzic never puts code inside Explorer | It's how other tools clear the Windows 11 taskbar, and updates keep breaking it |
| Windows downloads are unsigned at first | A certificate usually costs money. The README and website explain the warning |
| The Microsoft Store is the main way to get it on Windows | It's free, and its downloads show no warning |
| License: GPL-3.0 | Anyone who builds on it has to keep it open |
| ChickenWings-0 is the only credited author | Owner's rule. Fonts keep their own license files, as their licenses require |

## Open questions

- [ ] Is "follow the player that started last" right in daily use, or is a favorite player needed?

## Risks

| Risk | Effect | Plan |
|---|---|---|
| Bluetooth delay is reported as 0 | Lyrics and waves run early | Nudge keys, saved per audio device |
| Stage is too heavy for slower graphics cards | Less smooth than it could be | It lowers its detail by itself, for each look. Built-in Radeon 780M graphics draw all nine at 1920x1080; weaker ones are untested |
| YouTube titles are messy, and other videos look like songs | Wrong lyrics | Try several readings of the title, compare length, show only confident matches |
| Auto BPM reads half or double speed | Waves feel wrong | x2 and ÷2 correction, saved per song |
| Browser sound may mix several tabs | Waves react to the wrong sound | Accept at first; note it in the settings |
| New GNOME versions break extensions | Wave Bar stops working | Test every GNOME release before listing it as supported |
| Windows updates break taskbar transparency | Taskbar waves stop working | Fall back to Skyzic's own strip, which needs no taskbar tricks |
| Lyrics are copyrighted | Legal trouble if published | Local cache only; never commit lyrics, and use made-up words in demos |
| LRCLIB sees which songs are looked up | Privacy | Say so in the settings, and offer a switch to turn lookups off |

## Similar projects

- **Dynamic Music Pill** shows synced lyrics in the GNOME top bar.
- **BetterLyrics** (GPL-3.0) covers fullscreen, taskbar and wallpaper lyrics on Windows.

Skyzic's difference is the fullscreen show on Linux, and turning the bar itself into the visual.
