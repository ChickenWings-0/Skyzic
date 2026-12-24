// Asks LRCLIB for a song's lyrics. The caller supplies get(url), which resolves to parsed JSON,
// or to null when the service has no answer (404), and throws when it can't be reached.

import { guesses } from './names.js';
import { pick, explain } from './match.js';

export const LRCLIB = 'https://lrclib.net/api';
// Goes up when choosing between versions gets better, so lyrics saved before that are chosen again.
export const RULES = 2;
const query = o => Object.entries(o).filter(([, v]) => v).map(([k, v]) => `${k}=${encodeURIComponent(v)}`).join('&');

// onMiss, if given, is told why nothing was found.
export async function lookup(song, get, api = LRCLIB, onMiss = null) {
    const list = guesses(song);
    const seen = new Map();
    const add = items => [items].flat().filter(Boolean).forEach(r => seen.set(r.id, r));
    let failed = null;
    for (const [i, g] of list.slice(0, 4).entries()) {
        try {
            if (i === 0 && !song.browser && g.artist && song.duration)
                add(await get(`${api}/get?${query({ artist_name: g.artist, track_name: g.title, album_name: song.album, duration: Math.round(song.duration) })}`));
            // Even a perfect match is compared with the others: it may be the one with the wrong timing.
            const first = pick(song, list, [...seen.values()]);
            try {
                add(await get(`${api}/search?${query({ track_name: g.title, artist_name: g.artist })}`));
            } catch (e) {
                if (!first)
                    throw e;
                // Good enough for now, and checked again next time.
                return { ...keep(first.found), unsure: true };
            }
            const best = pick(song, list, [...seen.values()]);
            if (best)
                return keep(best.found);
        } catch (e) {
            failed = e;
        }
    }
    // Cut off partway is not the same as "this song has no lyrics".
    // With many possible artists, ask by title alone and let the matching decide.
    if (list.byTitle && !failed) {
        try {
            add(await get(`${api}/search?${query({ track_name: list.byTitle })}`));
            const best = pick(song, list, [...seen.values()]);
            if (best)
                return keep(best.found);
        } catch (e) {
            failed = e;
        }
    }
    if (failed)
        throw failed;
    onMiss?.({ title: song.title, artist: song.artist, album: song.album, duration: song.duration, browser: !!song.browser, tried: list.slice(0, 4), ...explain(song, list, [...seen.values()]) });
    return null;
}

// Only the parts worth saving.
const keep = ({ syncedLyrics, lyricsfile, hasWordSync, instrumental }) => ({ syncedLyrics, lyricsfile, hasWordSync, instrumental });
