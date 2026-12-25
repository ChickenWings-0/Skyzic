# Publishing

## A new version on GitHub

1. Raise `Version` in `windows/Skyzic/Skyzic.csproj`, and the same number in `package.json` and `extension/metadata.json`. Run the tests.
2. Run `windows\build.ps1`.
3. Make a GitHub release whose tag is the same number, such as `v0.2.0`. Attach `SkyzicSetup-…-x64.exe` and `Skyzic-…-x64-portable.zip` without renaming them. The website and "Check for updates" find them by name.

## The website

It lives in `site/`, uses the app's own visuals, and always offers the newest GitHub release.

- See it on your computer: `node tools/site.mjs --serve`
- Make its music, clips and stills again, after changing a style or a demo song: `node tools/media.mjs all riot` (needs Edge or Chrome, and ffmpeg)
- Draw the demo songs' covers again: `python tools/art/covers.py`
- Put it online at <https://chickenwings-0.github.io/Skyzic/>: `tools/publish-site.sh`

## The Microsoft Store

The first time:

1. Open [Apps and games](https://partner.microsoft.com/dashboard/apps-and-games/overview) in Partner Center. Choose **New product**, then **MSIX or PWA app**. Type Skyzic, choose **Check availability**, then **Reserve product name**. The name is held for three months.
2. Open **Product management > Product identity**. Copy `Package/Identity/Name`, `Package/Identity/Publisher` and `Package/Properties/PublisherDisplayName` into `windows/store/identity.json`, exactly as shown.
3. Run `windows\build.ps1 -Store`, install the package on a test PC, and check it.
4. Upload `dist\Skyzic-…-x64.msix` and fill in the forms.
5. Once it's live, put its address in `STORE` at the top of `site/site.js`.

The package doesn't need a certificate; the Store signs it. Its version starts one higher, because the Store doesn't allow 0: `0.1.0` becomes `1.1.0.0`.

The Store version differs from the download in three ways:

- The Store updates it.
- "Start with Windows" uses the Store's own mechanism, and can also be turned off in Task Manager.
- It never makes the taskbar see-through itself, because Store policy 10.2.8 rules out undocumented ways of changing Windows. The waves use their own strip, or go behind the taskbar if TranslucentTB is running.

### Text for the forms

**Privacy policy:** `https://chickenwings-0.github.io/Skyzic/privacy.html`

**Why it needs `runFullTrust`:** Skyzic is an existing Win32 (WPF) desktop app packaged as MSIX. It needs full trust to capture the sound of the music app with WASAPI loopback, so the visuals can follow the music; to register global shortcuts; to show a tray icon; and to place its wave strip along the screen edge with the AppBar API. It doesn't need an administrator, install drivers or services, or change system settings.

**Notes for testers:** Play a song in any app with Windows media controls, such as Spotify or YouTube in a browser. Press Ctrl+Alt+L to start the show, and Esc to close it. No account is needed. Without music, open Settings from the tray icon and use the Preview buttons.

**Description:** Press a button while music is playing, and your screen becomes the song. Skyzic shows the lyrics fullscreen, timed to the voice and colored by the album cover. It has nine looks, from neon city streets to a packed concert, and picks one that suits the song. Its waves move along the bottom of your screen with the music. It works with Spotify, YouTube, Apple Music and most players that show up in Windows' media controls. Skyzic doesn't play music itself. Lyrics are looked up online and aren't available for every song. Free and open source.
