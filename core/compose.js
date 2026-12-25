// Choreography: turns timed lyrics into a show. Pure functions, so the same song always
// gets the same staging and any moment can be redrawn exactly.
//
// All times are in seconds, sizes in screen heights (a 16:9 screen is 1.78 wide).

import { fold } from './names.js';
import { toLatin } from './latin.js';
import { seedOf } from './palette.js';

// Chinese, Japanese and Korean characters are about twice as wide as Latin letters.
const WIDE = /[\u1100-\u11ff\u3040-\u30ff\u3400-\u9fff\uac00-\ud7af\uf900-\ufaff]/u;
const widthOf = text => [...text].reduce((a, c) => a + (WIDE.test(c) ? 1.8 : 1), 0);

const clamp = (x, a = 0, b = 1) => Math.min(b, Math.max(a, x));
const ease = x => x * x * (3 - 2 * x);
const MIN_BETWEEN_DROPS = 18;

export const LIMITS = {
    afterglow: { quiet: 24, loud: 11, char: 0.050, widest: 1.94, end: 'burn' },
    chrome: { quiet: 13, loud: 9, char: 0.108, widest: 1.74, end: 'melt' },
    // Quiet lines sit low, so the ring has the sky to itself.
    eclipse: { quiet: 19, loud: 9, char: 0.082, widest: 1.22, tallest: 0.56, end: 'melt', y: -0.27, wander: 0.35 },
    pulse: { quiet: 24, loud: 11, char: 0.046, widest: 1.5, end: 'burn' },
    // A page for every few words, cut hard on the beat.
    riot: { quiet: 9, loud: 7, char: 0.2, widest: 1.3, end: 'melt', y: 0, wander: 0, shot: 3, lead: 0.05, faces: [0, 2, 0, 1, 0, 2, 0] },
    // The words are on a video wall. The camera cuts to another seat for every line.
    encore: { rows: 4, quiet: 16, loud: 15, char: 0.2, widest: 1.5, tallest: 0.62, end: 'melt', y: 0, wander: 0 },
    darkroom: { rows: 5, quiet: 13, loud: 13, char: 0.12, widest: 1.4, end: 'melt', y: 0, wander: 0 },
    helium: { quiet: 8, loud: 7, char: 0.2, widest: 1.5, end: 'melt', y: 0, wander: 0, shot: 3, lead: 0.12 },
    overdrive: { rows: 4, quiet: 15, loud: 10, char: 0.082, widest: 1.42, tallest: 0.43, end: 'melt', y: 0.12, wander: 0.2 },
};

// Lines that come back are the chorus. Returns [first, last] index pairs.
export function findChoruses(lines, title = '') {
    const text = lines.map(l => fold(l.text));
    const seen = new Map();
    text.forEach(t => seen.set(t, (seen.get(t) ?? 0) + 1));
    // The title may be in Hindi letters while the lines are in English ones.
    const names = [...new Set([fold(title), fold(toLatin(title))])].filter(Boolean);
    const back = lines.map((l, i) => l.chorus ?? seen.get(text[i]) >= 2);
    const runs = [];
    for (let i = 0; i < lines.length; i++) {
        if (!back[i])
            continue;
        let j = i;
        while (j + 1 < lines.length && back[j + 1] && lines[j + 1].start - lines[j].end < 6)
            j++;
        const named = names.some(name => text.slice(i, j + 1).some(t => t.includes(name)));
        const marked = lines.slice(i, j + 1).some(l => l.chorus);
        if (j > i || marked || (named && seen.get(text[i]) >= 3))
            runs.push([i, j]);
        i = j;
    }
    return runs;
}

// Break words into rows of similar length.
export function wrap(words, limit) {
    const len = w => widthOf(w.text);
    const total = words.reduce((a, w) => a + len(w) + 1, -1);
    const longest = Math.max(...words.map(len));
    const count = Math.min(words.length, Math.ceil(total / Math.max(limit, 1)));
    if (count <= 1)
        return [words];
    const fill = max => {
        const rows = [[]];
        let used = 0;
        for (const w of words) {
            if (rows.at(-1).length && used + 1 + len(w) > max) {
                rows.push([]);
                used = 0;
            }
            rows.at(-1).push(w);
            used += len(w) + (used ? 1 : 0);
        }
        return rows;
    };
    let lo = Math.max(Math.ceil(longest), Math.floor(total / count));
    while (fill(lo).length > count)
        lo++;
    return fill(lo);
}

// Very short lines sung back to back share the screen instead of flickering past.
function joinShort(lines) {
    const out = [];
    for (const l of lines) {
        const p = out.at(-1);
        const span = p ? l.start - p.start : 9;
        const size = p ? [...p.text].length + [...l.text].length : 99;
        if (p && span < 1.1 && size <= 34 && l.start - p.end < 0.25 && !!p.chorus === !!l.chorus) {
            p.text += ` ${l.text}`;
            p.words = [...p.words, ...l.words];
            p.end = l.end;
            p.exact &&= l.exact;
        } else {
            out.push({ ...l, words: [...l.words] });
        }
    }
    return out;
}

// Some looks show only a few words at a time. Cuts lines into short shots, none of them too quick to read.
const SHOT = 0.42;
function cutShots(lines, runs, most) {
    const shots = [], first = [];
    lines.forEach((l, i) => {
        first.push(shots.length);
        const groups = [[]];
        l.words.forEach((w, k) => {
            const g = groups.at(-1), next = l.words[k + 1];
            g.push(w);
            const long = g.reduce((a, x) => a + widthOf(x.text), 0) >= 11;
            const enough = (next?.start ?? w.end) - g[0].start >= SHOT;
            const left = next ? l.words.at(-1).end - next.start : 0;
            if (next && enough && left >= SHOT * 0.8 && (g.length >= most || long || w.end - w.start > 0.42))
                groups.push([]);
        });
        groups.forEach(g => shots.push({ ...l, words: g, text: g.map(w => w.text).join(' '), start: g[0].start, end: g.at(-1).end, from: i }));
    });
    first.push(shots.length);
    return [shots, runs.map(([a, b]) => [first[a], first[b + 1] - 1])];
}

// Eclipse moves between two places: far outside the black hole, and in the middle of it. Most of the
// song is spent inside. Returns { first, last, cut } for each visit, as line numbers.
const OUTSIDE = 7, INSIDE = 16;
export const DIVE = 2.2, RISE = 2.6;
export function planDives(lines, drops) {
    const visits = [], dropAt = new Set(drops.map(d => d.at));
    const start = l => l.words[0].start, end = l => l.words.at(-1).end;
    let visit = null, since = lines.length ? start(lines[0]) : 0;
    // The last line is left out: it falls into the hole, seen from outside.
    for (let i = 0; i < lines.length - 1; i++) {
        const at = start(lines[i]), cut = dropAt.has(at), soon = drops.find(d => d.at > at)?.at - at;
        if (visit) {
            const rest = at - end(lines[i - 1]);
            // Come out when it's been long enough, for a long break, or so a chorus can cut back in.
            if (!cut && (at - since >= INSIDE && !(soon < RISE) || rest > 12 || (at - since > 6 && soon >= RISE && soon < 7))) {
                visit = null;
                since = end(lines[i - 1]);
            }
        }
        if (!visit && (cut || (i > 0 && at - since >= OUTSIDE && !(soon < 7)))) {
            visit = { first: i, last: i, cut };
            visits.push(visit);
            since = at;
        }
        if (visit)
            visit.last = i;
    }
    return visits;
}

// The visits in seconds, with more of them during long breaks without words.
function withBreaks(visits, staged) {
    const dives = visits.map(v => ({ from: staged[v.first].from, to: staged[v.last].to, cut: v.cut }));
    if (!dives.length)
        return dives;
    staged.slice(1).forEach((next, i) => {
        const prev = staged[i], inside = l => dives.find(d => !d.empty && l.from >= d.from && l.from < d.to);
        const here = inside(prev), there = inside(next);
        if (here && here === there)
            return;
        // Be back outside in time for the next line, unless it's sung inside as well.
        const until = there && !there.cut ? next.from : next.from - RISE - 0.5;
        for (let from = prev.to + (here ? RISE + OUTSIDE : 4); until - from >= 6; from += INSIDE + RISE + OUTSIDE) {
            const left = until - from;
            dives.push({ from, to: left < INSIDE + RISE + OUTSIDE + 6 ? until : from + INSIDE, cut: false, empty: true });
            if (dives.at(-1).to === until)
                break;
        }
    });
    return dives;
}

export function compose(song, rawLines, style = 'afterglow', profile = null) {
    const limits = LIMITS[style] ?? LIMITS.afterglow;
    const seed = seedOf(`${fold(song.artist)}/${fold(song.title)}`);
    const random = i => {
        let x = Math.imul(seed ^ Math.imul(i + 1, 0x9E3779B1), 0x85EBCA6B);
        x = Math.imul(x ^ x >>> 13, 0xC2B2AE35);
        return ((x ^ x >>> 16) >>> 0) / 4294967296;
    };
    let lines = joinShort(rawLines ?? []);
    let runs = findChoruses(lines, song.title);
    if (limits.shot)
        [lines, runs] = cutShots(lines, runs, limits.shot);
    const inChorus = new Set();
    const flips = new Set();
    const drops = [];
    for (const [a, b] of runs) {
        for (let i = a; i <= b; i++)
            inChorus.add(i);
        const at = lines[a].words[0].start;
        if (drops.length && at - drops.at(-1).at < MIN_BETWEEN_DROPS)
            continue;
        const free = at - (a ? lines[a - 1].words.at(-1).end : 0);
        // The cut to black never eats a sung word.
        drops.push({ at, black: free > 0.35 ? Math.min(0.6, free - 0.1) : 0 });
        for (let i = a; i <= b && i < a + 2 && lines[i].start - at < 7; i++)
            flips.add(i);
    }

    const visits = style === 'eclipse' ? planDives(lines, drops) : [];
    for (const v of visits) {
        for (let i = v.first; i <= v.last; i++)
            flips.add(i);
    }

    const energy = t => {
        const e = profile?.energy;
        return e?.length ? e[clamp(Math.floor(t * 2), 0, e.length - 1)] ?? 0.5 : 0.5;
    };

    let side = random(-7) > 0.5 ? 1 : -1;
    const staged = lines.map((l, i) => {
        // The last line fills the screen before it burns away.
        const finale = i === lines.length - 1;
        const loud = inChorus.has(i) || finale;
        const chars = widthOf(l.text);
        const shout = /[!]/.test(l.text) || (l.text.length > 3 && l.text === l.text.toUpperCase() && l.text !== l.text.toLowerCase());
        const power = clamp((loud ? 0.86 : 0.42) + (chars <= 12 ? 0.12 : 0) + (shout ? 0.12 : 0) + (energy(l.start) - 0.5) * 0.5, 0.25, 1);
        const big = power >= 0.8;
        const rows = wrap(l.words, big ? Math.max(limits.loud, chars / 4) : Math.max(limits.quiet, chars / (limits.rows ?? 99)));
        const longest = Math.max(...rows.map(r => r.reduce((a, w) => a + widthOf(w.text) + 1, -1)));
        const width = big
            ? Math.min(limits.widest, Math.max(1.05, longest * limits.char * 3.6))
            // Inside the black hole they have to fit in its middle.
            : clamp(longest * limits.char * (0.72 + 0.62 * power), 0.24, visits.length && flips.has(i) ? 1.12 : 1.46);
        // Quiet lines wander from side to side; loud ones take the middle.
        side = -side;
        const room = Math.max(0, 0.80 - width / 2);
        const x = big || (visits.length && flips.has(i)) ? 0 : side * room * (0.25 + 0.6 * random(i)) * (limits.wander ?? 1);
        const y = visits.length && flips.has(i) ? 0 : big ? (flips.has(i) ? 0 : (limits.y ?? 0) * 0.8) : (limits.y ?? 0.03) + (random(i + 500) - 0.5) * 0.14 * (limits.wander ?? 1);

        const words = l.words.map((w, k) => ({
            text: w.text, at: w.start,
            len: Math.max(0.08, w.end - w.start),
            power: clamp(power + (k === l.words.length - 1 ? 0.06 : 0) + (w.end - w.start > 0.9 ? 0.12 : 0)),
        }));
        let n = 0;
        const last = words.at(-1);
        const held = l.exact && last.len > 1.3;
        return {
            text: l.text, rows: rows.map(r => r.map(() => words[n++])),
            face: limits.faces ? Math.max(...l.words.map(w => widthOf(w.text))) > 9 ? 2 : limits.faces[Math.floor(random(i + 4900) * limits.faces.length)] : 0,
            width, x, y, justify: big && rows.length > 1, flip: flips.has(i), loud, power,
            maxHeight: big ? limits.tallest ?? 0.86 : 0.52,
            dice: [random(i + 900), random(i + 1900), random(i + 2900), random((l.from ?? i) + 3900)],
            chorus: inChorus.has(i), last: finale,
            hold: held ? [last.at + 0.5, last.at + last.len] : null,
            sungTo: last.at + last.len, first: words[0].at,
        };
    });

    staged.forEach((l, i) => {
        const prev = staged[i - 1], next = staged[i + 1];
        const lead = limits.lead ?? 0.30;
        l.from = Math.max(l.first - lead, prev ? (prev.to ?? 0) : 0, 0);
        const linger = l.loud ? 1.3 : 0.9;
        l.to = Math.min(l.sungTo + linger, next ? Math.max(next.first - lead, l.sungTo) : Infinity);
        // Hold the lit wall between two flipped lines, so it doesn't blink.
        if (l.flip && next?.flip && (style !== 'eclipse' || next.first - l.sungTo < 4))
            l.to = Math.max(l.to, next.first - lead);
        l.fade = clamp((l.to - l.sungTo) * 0.7, 0.10, 0.45);
    });

    const last = staged.at(-1);
    if (last) {
        const start = last.sungTo + 0.25;
        last.to = start + 3.2;
        last[limits.end] = [start, start + 3];
        last.fade = 0;
        last.flip = false;
    }
    return {
        style, seed, title: song.title, artist: song.artist, duration: song.duration ?? 0,
        dives: withBreaks(visits, staged),
        lines: staged, drops: drops.filter(d => staged.some(l => l.flip && l.first === d.at)),
    };
}

// The film-style title. It only appears if there's room before the next sung line.
export function titleCard(show, at, { stay = false } = {}) {
    // With no lyrics the cover holds the middle of the screen, so the title goes underneath.
    const below = !show.lines.length;
    const next = show.lines.find(l => l.to > at + 0.8);
    const until = stay ? Infinity : Math.min(at + (below ? 6 : 4.4), next ? next.from - 0.15 : Infinity);
    if (until - at < 2.0 || !show.title)
        return null;
    const word = (text, delay, power) => ({ text, at: at + 1.0 + delay, len: 1.1, power });
    const words = show.title.split(/\s+/).slice(0, 14).map((t, i) => word(t, i * 0.09, 0.34));
    const rows = wrap(words, 26).slice(0, 3);
    const size = Math.max(...rows.map(r => r.reduce((a, w) => a + widthOf(w.text) + 1, -1)));
    const sizes = rows.map(() => 1);
    if (show.artist) {
        rows.push(show.artist.split(/\s+/).slice(0, 8).map(t => word(t, 0.45, 0.16)));
        sizes.push(0.5);
    }
    return {
        title: true, text: show.title, rows, sizes, tracking: 0.12,
        width: clamp(size * 0.047, 0.26, 1.25), x: 0, y: below ? -0.33 : LIMITS[show.style]?.y ?? 0, maxHeight: below ? 0.2 : 0.42,
        from: at + 0.7, to: until, fade: 0.55, first: at + 1.0, sungTo: until, power: 0.3,
    };
}

const span = (t, r) => r ? clamp((t - r[0]) / (r[1] - r[0])) : 0;

// Everything the shaders need at time t.
// levels: { bass, mid, high, level, beat } in 0..1.  opened: seconds since Stage appeared.
// drift: extra seconds the picture has kept moving while the song was paused.
export function sample(show, t, levels, { calm = false, opened = 99, title = null, drift = 0 } = {}) {
    let line = title && t >= title.from && t < title.to ? title : null;
    line ??= show.lines.find(l => t >= l.from && t < l.to) ?? null;

    let punch = 0, black = 0;
    for (const d of show.drops) {
        if (t >= d.at && t < d.at + 4)
            punch = Math.exp(-(t - d.at) * 3.2);
        else if (d.black && t >= d.at - d.black && t < d.at)
            black = clamp((t - (d.at - d.black)) / 0.07);
    }

    let breath = 0;
    if (!line) {
        const prev = show.lines.findLast(l => l.to <= t), next = show.lines.find(l => l.from > t);
        const a = Math.max(prev?.to ?? -9, title?.to ?? -9), b = next?.from ?? Infinity;
        if (b - a > 1.1) {
            const rise = Math.min(1.5, (b - a) * 0.45), fall = Math.min(0.9, (b - a) * 0.3);
            breath = ease(clamp((t - a) / rise)) * ease(clamp((b - t) / fall));
        }
    }
    // How far inside the black hole the camera is. It cuts in on a drop, glides in otherwise, and drifts back out.
    const swell = Math.max(0, ...(show.dives ?? []).map(d => t >= d.to ? ease(1 - clamp((t - d.to) / RISE)) : t >= d.from ? 1 : d.cut ? 0 : ease(clamp(1 - (d.from - t) / DIVE))));
    const out = line?.fade ? clamp((t - (line.to - line.fade)) / line.fade) : 0;
    const next = line?.flip ? show.lines[show.lines.indexOf(line) + 1] : null;
    return {
        line,
        words: line ? line.rows.flat() : [],
        uniforms: {
            uT: t + drift,
            uBeat: levels.beat * (calm ? 0.3 : 1),
            uBass: levels.bass, uMid: levels.mid, uHigh: levels.high, uLevel: levels.level,
            uFlip: line?.flip ? 1 : 0,
            uWall: line?.flip && !next?.flip ? 1 - out : 1,
            uSwell: swell,
            uPunch: calm ? 0 : punch,
            uBlack: calm ? black * 0.6 : black,
            uHold: ease(span(t, line?.hold)),
            uBurn: span(t, line?.burn),
            uMelt: span(t, line?.melt),
            uTitle: line?.title ? 1 : 0,
            uOut: out,
            uBreath: breath,
            uPour: clamp(opened / 2.0),
            uCalm: calm ? 1 : 0,
        },
    };
}
