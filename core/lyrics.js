// Reads synced lyrics into one shape:
//   [{ start, end, text, words: [{ text, start, end }], exact }]   times in seconds
// exact is true when word times came from the source rather than being estimated.

import { withoutTranslation } from './translated.js';

const STAMP = /\[(\d{1,3}):(\d{1,2}(?:[.:]\d{1,3})?)\]/g;
const WORD = /<(\d{1,3}):(\d{1,2}(?:[.:]\d{1,3})?)>/g;
const CJK = /[\u3040-\u30ff\u3400-\u9fff\uf900-\ufaff]/u;

const seconds = (m, s) => Number(m) * 60 + Number(s.replace(':', '.'));

export function parseLrc(text) {
    const lines = [];
    let shift = 0;
    for (const raw of (text ?? '').split(/\r?\n/)) {
        const offset = raw.match(/^\s*\[offset:\s*([+-]?\d+)\s*\]/i);
        if (offset) {
            shift = Number(offset[1]) / 1000;
            continue;
        }
        const stamps = [...raw.matchAll(STAMP)].map(m => seconds(m[1], m[2]));
        if (!stamps.length)
            continue;
        const body = raw.replace(STAMP, '').trim();
        const marks = [...body.matchAll(WORD)];
        const plain = body.replace(WORD, ' ').replace(/\s+/g, ' ').trim();
        for (const at of stamps) {
            const line = { start: at - shift, end: null, text: plain, words: null, exact: false };
            if (marks.length && stamps.length === 1) {
                const words = marks.map((m, i) => ({
                    text: body.slice(m.index + m[0].length, marks[i + 1]?.index ?? body.length).trim(),
                    start: seconds(m[1], m[2]) - shift,
                    end: marks[i + 1] ? seconds(marks[i + 1][1], marks[i + 1][2]) - shift : null,
                })).filter(w => w.text);
                if (words.length) {
                    line.words = words;
                    line.exact = true;
                }
            }
            lines.push(line);
        }
    }
    return finish(lines);
}

function scalar(v) {
    v = v.trim();
    if (v.startsWith('"')) {
        try {
            return JSON.parse(v);
        } catch {
            return v.slice(1, -1);
        }
    }
    if (v.startsWith("'"))
        return v.slice(1, -1).replace(/''/g, "'");
    return v;
}

// LRCLIB's word-timed format. It's YAML, but always this one shape, so a full parser isn't needed.
export function parseLyricsFile(text) {
    const lines = [];
    let inLines = false, line = null, item = null;
    for (const raw of (text ?? '').split(/\r?\n/)) {
        if (/^\S/.test(raw) && !raw.startsWith('- ')) {
            inLines = /^lines:/.test(raw);
            continue;
        }
        if (!inLines)
            continue;
        const m = raw.match(/^(\s*)(- )?(\w+):\s?(.*)$/);
        if (!m)
            continue;
        const [, indent, dash, key, value] = m;
        if (dash && indent.length < 2) {
            line = { text: '', start: 0, end: null, words: [] };
            item = line;
            lines.push(line);
        } else if (dash) {
            item = { text: '', start: 0, end: null };
            line?.words.push(item);
        } else if (key !== 'words' && indent.length <= 2) {
            item = line;
        }
        if (!item)
            continue;
        if (key === 'text')
            item.text = String(scalar(value)).trim();
        else if (key === 'start_ms')
            item.start = Number(value) / 1000;
        else if (key === 'end_ms')
            item.end = Number(value) / 1000;
    }
    for (const l of lines) {
        l.words = l.words.filter(w => w.text);
        l.exact = l.words.length > 0;
        if (!l.exact)
            l.words = null;
    }
    return finish(lines);
}

export function splitWords(text) {
    const out = [];
    for (const part of text.split(/\s+/).filter(Boolean)) {
        // Scripts written without spaces are cut into short pieces.
        if (CJK.test(part) && [...part].length > 4) {
            const chars = [...part];
            for (let i = 0; i < chars.length; i += 3)
                out.push(chars.slice(i, i + 3).join(''));
        } else {
            out.push(part);
        }
    }
    return out;
}

export function syllables(word) {
    if (CJK.test(word))
        return [...word].length;
    const w = word.normalize('NFKD').toLowerCase().replace(/[^\p{L}]/gu, '');
    if (!/[a-z]/.test(w))
        return Math.max(1, Math.round([...w].length / 2.5));
    const groups = w.replace(/(?:[^laeiouy]es|[^laeiouy]e)$/, '').match(/[aeiouy]+/g);
    return Math.max(1, groups?.length ?? 1);
}

// Guess word times from the line's length, giving longer words more room.
export function estimateWords(line) {
    const texts = splitWords(line.text);
    const weights = texts.map(t => 0.35 + syllables(t));
    const total = weights.reduce((a, b) => a + b, 0);
    const room = Math.max(0.3, line.end - line.start);
    const sung = Math.min(room * 0.94, total * 0.42);
    let at = line.start;
    return texts.map((text, i) => {
        const len = sung * weights[i] / total;
        const w = { text, start: at, end: at + len };
        at += len;
        return w;
    });
}

function finish(lines) {
    lines.sort((a, b) => a.start - b.start);
    lines = withoutTranslation(lines);
    lines.forEach((l, i) => {
        const next = lines[i + 1]?.start ?? l.start + 6;
        const natural = l.words?.at(-1)?.end ?? l.end;
        l.end = Math.max(l.start + 0.2, Math.min(next, natural ?? next, l.start + 12));
        l.words?.forEach((w, k) => {
            w.end = Math.max(w.start + 0.05, w.end ?? l.words[k + 1]?.start ?? l.end);
        });
    });
    // Empty lines mark where singing stops, and have done their job by now.
    const kept = lines.filter(l => l.text && !/^[♪♫\s.]+$/u.test(l.text));
    for (const l of kept)
        l.words ??= estimateWords(l);
    return kept;
}

export function readLyrics(found) {
    if (!found || found.instrumental)
        return [];
    if (found.hasWordSync && found.lyricsfile) {
        const lines = parseLyricsFile(found.lyricsfile);
        if (lines.length)
            return lines;
    }
    return parseLrc(found.syncedLyrics);
}
