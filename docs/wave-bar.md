# Wave Bar: the music-reactive top bar

The solid background behind the date, time and corner icons becomes waves that follow the music. Icons, menus and clicks work exactly as before.

## Settings

| Setting | Options | Default |
|---|---|---|
| Pattern | Smooth wave, liquid, layered ribbons, bars | Smooth wave |
| Transparency | Solid to fully see-through | 35% |
| Wave height and brightness | Sliders | 100% and 90% |
| BPM | Auto, or a custom number | Auto |
| BPM correction | x2 or ÷2, by right-clicking the top bar icon; saved per song | Off |
| Color | Album art, system accent color, or a custom gradient | Album art |
| Reacts to | Bass, full mix, or tempo only | Full mix |
| Sensitivity | Slider | 100% |
| When paused | Settle to a flat line, or fade to the normal bar | Normal bar |
| Readability shade | Dark shade behind the clock and corners only | 35% |
| Current lyric line | Shown beside the clock, word by word | Off |
| Frame rate cap | 15 to 240 | 60 |

"Bars" is a choice for the Wave Bar only. Stage never uses equalizer bars.

## Behavior

- With no music playing, the bar looks normal.
- When a fullscreen app hides the bar, drawing stops.
- Turning Skyzic off, or a crash, must always leave the original bar in place.
- The clock and icons must stay readable over every pattern and color.

## The lyric line

- It sits beside the clock, and the clock never moves to make room.
- New lines slide in as old ones slide out. Each word lights up as it's sung.
- Lines too long for the space are split, and the parts follow each other.
- It uses the same timing correction as the show, saved for each speaker or headphone and each video.
- With reduced motion turned on, lines change without sliding.

## BPM: how Auto works

Music players don't report tempo, and Spotify closed its tempo data to new apps. Skyzic listens to the song and works it out. This takes a few seconds and can land on half or double the real speed, which is why the correction and per-song saving exist.

## Windows

- Where the taskbar can be see-through, the waves sit behind it. If it's set to hide, they stay at the edge when it slides away, over other windows but letting clicks through.
- Transparency relies on undocumented Windows features that updates have broken for similar tools.
- **Fallback:** Skyzic shows its own strip at the bottom edge. It looks best with the taskbar set to hide.
