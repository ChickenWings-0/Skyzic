# Stage: the fullscreen lyric show

**The idea:** a pitch-black room where the lyrics are the only light. It should feel like a music video made for that one song.

## Key moments

- **The pour:** the top bar's waves spill down, flood the screen, then clear to the first line. Exiting pulls them back up into the bar.
- **The title card:** song and artist appear like a film opening, then vanish.
- **The voice:** each word ignites as it's sung and lights the haze around it. Held notes stretch and melt. Quiet lines sit small in the dark; loud ones run off the edges of the screen.
- **The drop:** just before the chorus, everything cuts to black. Then it slams back huge, with the colors flipped.
- **The breath:** between lines, the room fills with the cover's colors: curtains of light in Afterglow, drops of metal in Chrome, the black hole's burning ring in Eclipse, the singer on the big wall in Encore. In the other looks the cover itself appears: printed in coarse dots in Riot, on a billboard in Overdrive, as a foil balloon in Helium, and as a photo in Darkroom.
- **The end:** the last word fills the screen and gets its own way out. It burns away, melts in Chrome, falls into the black hole in Eclipse, tears in half in Riot, or pops in Helium. In Darkroom somebody turns the light on, and the photo is ruined. On a skip, the old song fades into the new one.

## Styles

Picked for each song, or pinned by the user.

| Style | Look | Suits | Typeface |
|---|---|---|---|
| **Afterglow** (default) | Hot glowing letters, haze, film grain, wet black floor | Most songs | League Gothic |
| **Chrome** | Liquid-metal letters that pool together from droplets | Rap, electronic | Dela Gothic One |
| **Eclipse** | A black hole wrapped in a wide ring of light. The camera keeps gliding into the middle of it, where the ring frames the words on pure black, and spends most of the song there. A chorus cuts straight in | Dreamy songs, R&B | Inter Tight |
| **Riot** | A photocopied zine. Every few words get a page of their own, slammed down on the beat in black, white and one color | Hard rap, punk, metal | Special Gothic, League Gothic, UnifrakturCook |
| **Overdrive** | A fast drive through a wet city at night. The words slam into place as neon above the road, and the shop signs carry them too | Trap, phonk, synthwave | Kanit |
| **Encore** | A packed concert, filmed from inside the crowd. The words are on a wall as big as a house, or spelled by thousands of little lights in the stands, and every line cuts to another camera | Dance, big sing-alongs | League Gothic |
| **Helium** | A room full of balloons, through a fisheye lens. Every word is blown up from shiny foil | Pop, party songs | Fredoka |
| **Darkroom** | Photos made by hand in red light. The words develop in a tray, hang from a wire or land on a pile of prints | Slow songs, heartbreak | Inter Tight |
| **Pulse** | The album cover as a record made of half a million points of light | Songs with no lyrics | League Gothic |

### How a song gets its look

- `core/pick.js` checks what the words are about (sad, party, driving, anger, crowds, space, showing off, love), how fast they come, how much they repeat, and how bright the cover is.
- If no look clearly fits, the song gets Afterglow. Songs without lyrics get Pulse.
- Once a song has been heard, its tempo and punch count too, so its look can change after the first play.
- The word lists are in English, Hindi and Punjabi, with a little Spanish. Songs in other languages mostly get Afterglow.
- To add a look, add it to `STYLES` in `core/pick.js` and give it a file in `stage/styles` and a demo song in `core/demo.js`. `npm test` says what else is missing.

## Pulse, shape by shape

![Pulse's shapes](images/pulse-shapes.jpg)

- **The start:** a galaxy swirls out of the dark and gathers into the record.
- **The record:** bass runs outwards through its grooves, which hold the last two seconds of sound.
- **The build:** the longer the music builds, or the quieter it gets, the looser the points become.
- **The drop:** they burst, fold like smoke, and settle into mountains, a ringed planet, a galaxy or a tunnel. The next drop brings the record back.
- Every move lands on a beat. If a song never drops, it still changes shape every 10 to 16 seconds.

## Hindi, Punjabi and Urdu in English letters

On by default, in the show and in the top bar.

| Written | Shown |
|---|---|
| क्यों नहीं कहते हो | kyun nahi kehte ho |
| पार्टी में डांस करेंगे सारी रात बेबी | party mein dance karenge saari raat baby |
| یہ رات پرانی ہے | yeh raat purani hai |
| ਤੈਨੂੰ ਵੇਖ ਕੇ ਚੰਨ ਵੀ ਸ਼ਰਮਾ ਜਾਂਦਾ | tenu vekh ke chann vi sharma jaanda |

- This changes the letters, not the language. Nothing is translated, and translations that came with the lyrics are left out.
- Spellings follow what people type. Common words come from a list in `core/latin-words.js`; the rest follow letter rules, so some may be a little off.
- Each word is converted on its own, so the timing stays exact.
- Urdu doesn't write most short vowels, so its less common words are more likely to be a little off.
- Song titles stay as they are, and so do Arabic and Persian lyrics.
- Marathi and Nepali use the same letters as Hindi, so they're converted too, with Hindi spellings.

## Design rules

- Two or three colors per song, taken from the album art. No rainbow and no equalizer bars.
- One big thing on screen at a time. No buttons or clutter during the show.
- Every typeface must be free to ship, with its license file next to it.
- Looks are never picked at random. The same words, cover and sound always give the same look.
- The first play learns where a song is loud and quiet. Later plays size the words to match.

## Safety and comfort

- No more than three flashes a second.
- When the system asks for reduced motion: no camera moves, no slam, and the cut to black becomes a dim.

## When the timing isn't perfect

- **Word timing available:** full word-by-word effects.
- **Line timing only:** word times are estimated from syllables, and held-note effects are left out.
- **No lyrics found:** Pulse. Never show lyrics from an uncertain match.
