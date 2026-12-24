// LRCLIB often has many versions of one song, and now and then one was timed to a different recording:
// the same words, but all of them 20 seconds early. The other versions give it away.

import { fold } from './names.js';
import { lengthScore } from './match.js';

// When each line is first sung. Short lines like "Yeah" say too little.
function starts(found) {
    const out = new Map();
    for (const [, m, s, text] of (found.syncedLyrics ?? '').matchAll(/^\s*\[(\d+):([\d.]+)\][ \t]*(.*)$/gm)) {
        const line = fold(text);
        if (line.length > 9 && !out.has(line))
            out.set(line, m * 60 + Number(s));
    }
    return out;
}

// How far b runs behind a, in seconds, or null if they share too few lines to tell.
function gap(a, b) {
    const apart = [...a].filter(([line]) => b.has(line)).map(([line, at]) => b.get(line) - at).sort((x, y) => x - y);
    return apart.length < 5 ? null : apart[apart.length >> 1];
}

/** The results whose timing most other versions contradict. */
export function mistimed(song, results) {
    // Versions of another length may well be other recordings, so they don't get a say.
    const known = results.filter(r => r.syncedLyrics && lengthScore(song.duration, r.duration) > 0).map(r => [r, starts(r)]);
    const out = new Set();
    for (const [r, own] of known) {
        const gaps = known.filter(([other]) => other !== r).map(([, theirs]) => gap(own, theirs)).filter(g => g !== null);
        if (gaps.length >= 2 && gaps.filter(g => Math.abs(g) > 2).length > gaps.length * 0.6)
            out.add(r);
    }
    return out;
}
