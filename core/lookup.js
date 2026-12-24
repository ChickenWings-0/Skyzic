// Asks LRCLIB for a song's lyrics. The caller supplies get(url), which resolves to parsed JSON,
// or to null when the service has no answer (404), and throws when it can't be reached.

import { guesses } from './names.js';
import { pick } from './match.js';

export const LRCLIB = 'https://lrclib.net/api';
const query = o => Object.entries(o).filter(([, v]) => v).map(([k, v]) => `${k}=${encodeURIComponent(v)}`).join('&');

export async function lookup(song, get, api = LRCLIB) {
    const list = guesses(song);
    const seen = new Map();
    const add = items => [items].flat().filter(Boolean).forEach(r => seen.set(r.id, r));
    let failed = null;
    for (const [i, g] of list.slice(0, 4).entries()) {
        try {
            if (i === 0 && !song.browser && g.artist && song.duration)
                add(await get(`${api}/get?${query({ artist_name: g.artist, track_name: g.title, album_name: song.album, duration: Math.round(song.duration) })}`));
            const first = pick(song, list, [...seen.values()]);
            if (!first?.found.hasWordSync)
                add(await get(`${api}/search?${query({ track_name: g.title, artist_name: g.artist })}`));
            const best = pick(song, list, [...seen.values()]);
            if (best)
                return keep(best.found);
        } catch (e) {
            failed = e;
        }
    }
    if (failed && !seen.size)
        throw failed;
    return null;
}

// Only the parts worth saving.
const keep = ({ syncedLyrics, lyricsfile, hasWordSync, instrumental }) => ({ syncedLyrics, lyricsfile, hasWordSync, instrumental });
