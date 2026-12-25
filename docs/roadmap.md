# Roadmap

**Current status:** the Fedora version is built and tested. The Windows version runs on Windows 11, with some checks left.

## Done

- [x] **Stage:** nine looks, picked for each song, with album colors and every key moment in [stage.md](stage.md)
- [x] **Wave Bar:** four patterns and every setting in [wave-bar.md](wave-bar.md)
- [x] **Lyrics:** lookup, matching, local cache, timing nudges, and Hindi, Punjabi and Urdu in English letters
- [x] **Lyric line in the top bar,** word by word
- [x] **Button, shortcuts and idle start,** on one or more monitors
- [x] **Settings window** and one-command install
- [x] **Automatic tests** in real, hidden GNOME sessions
- [x] **Windows app:** runs on Windows 11, hears only the music app, and has an installer

## Next

1. **Windows.** Finish the "still to check" list in [windows.md](windows.md), then publish the Store version. The steps are in [publishing.md](publishing.md).
2. **Live with it on Fedora.** Use it daily, and note anything that looks or feels off.
3. **Share the learning code.** `core/learn.js` was written for Windows; `linux/stage.js` still has its own copy.
4. **Publish** to extensions.gnome.org.

## Not checked yet

- The moving lyric line and the waves on a real high-refresh monitor.
- YouTube videos whose title doesn't name the singer. They often get no lyrics, because Skyzic won't guess.
- Riot, Overdrive, Encore, Helium and Darkroom on Fedora. They were made and tested on Windows.
- Slower graphics. All nine looks run on built-in Radeon 780M graphics, but older and Intel ones haven't been tried.
- Look picking for languages other than English, Hindi and Punjabi. Those songs mostly get Afterglow.
- Lyric timing by ear, against a real voice through real headphones.
- What's left on Windows, listed in [windows.md](windows.md#still-to-check).
