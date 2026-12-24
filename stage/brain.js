// On Windows the Wave Bar's page also does what linux/helper.js does on Fedora:
// it finds lyrics and colors for each song, and turns sound into levels.
// Files are kept by the host, reached with 'load' and 'save' messages.

import { Analyzer } from '../core/analyzer.js';
import { lookup, RULES } from '../core/lookup.js';
import { readLyrics } from '../core/lyrics.js';
import { fold } from '../core/names.js';
import { paletteFromPixels, paletteFromSeed, seedOf } from '../core/palette.js';

const WEEK = 7 * 86400e3;

export function decodeSound(base64) {
    const text = atob(base64);
    const out = new Float32Array(text.length >> 1);
    for (let i = 0; i < out.length; i++) {
        const v = text.charCodeAt(i * 2) | text.charCodeAt(i * 2 + 1) << 8;
        out[i] = (v > 32767 ? v - 65536 : v) / 32768;
    }
    return out;
}

// Turns chunks of sound into readings, remaking the analyzer if the device's rate changes.
export class Ear {
    hear(base64, rate, onReading) {
        if (this.rate !== rate) {
            this.rate = rate;
            this.analyzer = new Analyzer(rate);
        }
        this.analyzer.push(decodeSound(base64), onReading);
    }
}

const waiting = new Map();
export const loaded = (key, value) => {
    waiting.get(key)?.(value);
    waiting.delete(key);
};
const load = (tell, key) => new Promise(resolve => {
    waiting.set(key, resolve);
    tell({ type: 'load', key });
});

async function get(url, again = true) {
    const answer = await fetch(url, { credentials: 'omit', referrerPolicy: 'no-referrer', signal: AbortSignal.timeout(15000) });
    // Asked to slow down? Wait as long as the server says, then try once more.
    if (answer.status === 429 && again) {
        const seconds = Math.min(20, Math.max(2, Number(answer.headers.get('Retry-After')) || 5));
        await new Promise(done => setTimeout(done, seconds * 1000));
        return get(url, false);
    }
    if (answer.status === 404)
        return null;
    if (!answer.ok)
        throw new Error(`Server answered ${answer.status}`);
    return answer.json();
}

export async function findLyrics(song, tell, online) {
    const key = `lyrics:${fold(song.artist)}|${fold(song.title)}|${Math.round((song.duration ?? 0) / 3)}`;
    const saved = await load(tell, key);
    if (saved && (saved.found ? saved.rules === RULES : Date.now() - saved.at < WEEK))
        return readLyrics(saved.found);
    if (!online)
        return readLyrics(saved?.found);
    try {
        const found = await lookup(song, url => get(url)) ?? saved?.found ?? null;
        tell({ type: 'save', key, value: { at: Date.now(), rules: found?.unsure ? 0 : RULES, found } });
        return readLyrics(found);
    } catch {
        // Offline is a normal state; the song is asked about again next time.
        return readLyrics(saved?.found);
    }
}

export async function findPalette(song) {
    if (song.art) {
        try {
            const image = await createImageBitmap(await (await fetch(song.art)).blob(), { resizeWidth: 48, resizeHeight: 48 });
            const ctx = new OffscreenCanvas(48, 48).getContext('2d');
            ctx.drawImage(image, 0, 0);
            const palette = paletteFromPixels(ctx.getImageData(0, 0, 48, 48).data, 4);
            if (palette)
                return palette;
        } catch {
            // Not a picture we can read.
        }
    }
    return paletteFromSeed(seedOf(`${song.artist}/${song.title}`));
}
