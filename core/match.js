// Decides whether a lyrics result really is the song that's playing.

import { fold, mainArtist } from './names.js';
import { mistimed } from './agree.js';
import { translations } from './translated.js';
import { isUrdu } from './latin-urdu.js';

function bigrams(s) {
    const t = s.replace(/ /g, '');
    const out = new Map();
    if (t.length < 2)
        return new Map([[t, 1]]);
    for (let i = 0; i < t.length - 1; i++) {
        const g = t.slice(i, i + 2);
        out.set(g, (out.get(g) ?? 0) + 1);
    }
    return out;
}

export function similarity(a, b) {
    a = fold(a);
    b = fold(b);
    if (!a || !b)
        return 0;
    if (a === b)
        return 1;
    const x = bigrams(a), y = bigrams(b);
    let shared = 0, total = 0;
    for (const [g, n] of x) {
        shared += Math.min(n, y.get(g) ?? 0);
        total += n;
    }
    for (const n of y.values())
        total += n;
    return 2 * shared / total;
}

function artistSimilarity(a, b) {
    const main = Math.max(similarity(a, b), similarity(mainArtist(a), mainArtist(b)));
    const fa = ` ${fold(a)} `, fb = ` ${fold(b)} `;
    // "Artist" against "Artist, Someone Else"
    if (fa.trim().length > 2 && fb.trim().length > 2 && (fa.includes(fb) || fb.includes(fa)))
        return Math.max(main, 0.92);
    return main;
}

export function lengthScore(a, b) {
    if (!a || !b)
        return 0.6;
    const d = Math.abs(a - b);
    if (d <= 2)
        return 1;
    if (d <= 5)
        return 0.9;
    if (d <= 9)
        return 0.6;
    return 0;
}

export function parts(guess, duration, found) {
    return {
        title: similarity(guess.title, found.trackName),
        artist: artistSimilarity(guess.artist, found.artistName),
        length: lengthScore(duration, found.duration),
    };
}

export function score(guess, duration, found) {
    const { title, artist, length } = parts(guess, duration, found);
    if (title < 0.72 || artist < 0.6 || length === 0)
        return 0;
    return 0.45 * title + 0.35 * artist + 0.2 * length;
}

export const NEEDED = { app: 0.78, browser: 0.86 };

// Best trustworthy result, or null. Word timing wins between near-equal matches.
export function pick(song, guessList, results) {
    const needed = song.browser ? NEEDED.browser : NEEDED.app;
    const avoid = translations(results), wrong = mistimed(song, results);
    let best = null;
    for (const found of results) {
        if (!found.syncedLyrics && !found.instrumental)
            continue;
        for (const guess of guessList) {
            const s = score(guess, song.duration, found);
            if (s < needed)
                continue;
            const rank = s + (found.hasWordSync && found.lyricsfile ? 0.04 : 0) - (found.instrumental ? 0.05 : 0)
                // Urdu leaves out vowels, so a version someone already typed in other letters reads better.
                - (avoid.has(found) ? 0.08 : isUrdu(found.syncedLyrics ?? '') ? 0.05 : 0)
                - (wrong.has(found) ? 0.2 : 0);
            if (!best || rank > best.rank)
                best = { found, score: s, rank, guess };
        }
    }
    return best;
}

// Why nothing was good enough: the closest result and how it compared. For the saved record of misses.
export function explain(song, guessList, results) {
    let closest = null;
    for (const found of results) {
        for (const guess of guessList) {
            const p = parts(guess, song.duration, found);
            const sum = p.title + p.artist + p.length;
            if (!closest || sum > closest.sum)
                closest = { sum, title: found.trackName, artist: found.artistName, duration: found.duration, timed: !!found.syncedLyrics, ...Object.fromEntries(Object.entries(p).map(([k, v]) => [`${k}Match`, +v.toFixed(2)])) };
        }
    }
    const reason = !closest ? 'no results' : !closest.timed && closest.sum > 2.4 ? 'found, but without timing' : 'no close match';
    if (closest)
        delete closest.sum;
    return { reason, results: results.length, closest };
}
