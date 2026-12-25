// Original music for the website's previews, made from plain waveforms. Nothing here is a recording,
// and it's part of Skyzic like the rest of the code. It follows the made-up songs in core/demo.js: a lead
// plays one note for every word, and the big moments land where the show's do. tools/media.mjs saves it as files.

import { demos, demoAnchors } from '../core/demo.js';

export const hz = note => 440 * 2 ** ((note - 69) / 12);

// Chords are notes from low to high; each lasts one bar. The melody has one row for each line of the song.
const SCORES = {
    afterglow: {
        verse: [[45, 60, 64, 67, 71], [41, 60, 64, 69, 72], [48, 59, 64, 67, 72], [43, 59, 62, 67, 69]],
        chorus: [[41, 60, 64, 67, 72], [43, 59, 62, 67, 74], [45, 60, 64, 67, 72], [40, 59, 64, 67, 71]],
        melody: [[76, 72], [69, 72, 74, 76], [72, 74, 72, 69], [79, 76, 74], [76, 79, 81, 79, 76], [72]],
        tone: 1500, voice: 0.17,
    },
    chrome: {
        verse: [[41, 60, 65, 68], [41, 60, 65, 68], [37, 61, 65, 68], [39, 58, 63, 67]],
        chorus: [[41, 60, 65, 68, 72], [37, 61, 65, 68, 72], [44, 60, 63, 68, 72], [39, 58, 63, 67, 70]],
        melody: [[65, 68], [70, 68], [65, 63, 65, 68], [72, 70, 68], [72, 75, 72], [68]],
        tone: 1100, voice: 0.12,
    },
    eclipse: {
        verse: [[38, 57, 62, 65, 69], [34, 58, 62, 65, 69], [41, 57, 60, 65, 72], [36, 55, 60, 64, 67]],
        chorus: [[34, 58, 62, 65, 74], [36, 55, 60, 64, 72], [38, 57, 62, 65, 77], [41, 57, 60, 65, 72]],
        melody: [[69, 67, 65], [65, 69, 67, 64], [62, 65], [74, 72, 69], [77, 74, 72, 69], [74]],
        tone: 1000, voice: 0.15,
    },
    pulse: {
        verse: [[45, 57, 60, 64, 67], [41, 57, 60, 65, 69], [48, 55, 60, 64, 67], [43, 55, 59, 62, 67]],
        chorus: [[41, 57, 60, 65, 69], [43, 55, 59, 62, 67], [45, 57, 60, 64, 72], [40, 55, 59, 64, 67]],
        melody: [], tone: 2100, voice: 0,
    },
};

/** The instruments, and what's needed to build more. */
export function band(ctx) {
    const out = ctx.createDynamicsCompressor();
    Object.entries({ threshold: -14, knee: 10, ratio: 4, attack: 0.004, release: 0.18 }).forEach(([k, v]) => {
        out[k].value = v;
    });
    const end = ctx.createGain();
    out.connect(end).connect(ctx.destination);
    // Everything but the drums dips a little on every kick.
    const music = ctx.createGain(), drums = ctx.createGain(), send = ctx.createGain(), room = ctx.createConvolver();
    music.connect(out);
    drums.connect(out);

    const rate = ctx.sampleRate, noise = ctx.createBuffer(1, rate * 2, rate), hall = ctx.createBuffer(2, rate * 2.6, rate);
    let x = 7;
    const random = () => (x = x * 48271 % 2147483647) / 2147483647;
    const n = noise.getChannelData(0);
    for (let i = 0; i < n.length; i++)
        n[i] = random() * 2 - 1;
    for (let c = 0; c < 2; c++) {
        const h = hall.getChannelData(c);
        for (let i = 0, low = 0; i < h.length; i++) {
            const t = i / rate;
            low += (random() * 2 - 1 - low) * (0.55 - 0.16 * t);
            h[i] = low * Math.exp(-t * 2.4) * Math.min(1, t * 60);
        }
    }
    room.buffer = hall;
    const wet = ctx.createGain();
    wet.gain.value = 0.55;
    send.connect(room).connect(wet).connect(music);

    const gain = (value, to) => {
        const g = ctx.createGain();
        g.gain.value = value;
        g.connect(to);
        return g;
    };
    const filter = (type, freq, q, to) => {
        const f = ctx.createBiquadFilter();
        Object.assign(f, { type });
        f.frequency.value = freq;
        f.Q.value = q;
        f.connect(to);
        return f;
    };
    const osc = (type, freq, from, until, to, detune = 0) => {
        const o = ctx.createOscillator();
        o.type = type;
        o.frequency.value = freq;
        o.detune.value = detune;
        o.connect(to);
        o.start(from);
        o.stop(until);
        return o;
    };
    const hiss = (from, until, to) => {
        const s = ctx.createBufferSource();
        s.buffer = noise;
        s.loop = true;
        s.connect(to);
        s.start(from, random());
        s.stop(until);
    };
    const hit = (g, t, peak, length) => {
        g.gain.setValueAtTime(peak, t);
        g.gain.exponentialRampToValueAtTime(0.0004, t + length);
    };

    return {
        end, music, drums, send, gain, filter, osc, hiss, hit, random,
        kick(t, v = 1) {
            const g = gain(0, drums), o = osc('sine', 160, t, t + 0.5, g);
            o.frequency.setValueAtTime(160, t);
            o.frequency.exponentialRampToValueAtTime(46, t + 0.11);
            hit(g, t, 0.5 * v, 0.3);
            const c = gain(0, drums);
            hiss(t, t + 0.02, filter('lowpass', 3000, 0.5, c));
            hit(c, t, 0.4 * v, 0.018);
            music.gain.setValueAtTime(1 - 0.5 * v, t);
            music.gain.linearRampToValueAtTime(1, t + 0.24);
        },
        snare(t, v = 1) {
            const g = gain(0, drums);
            hiss(t, t + 0.3, filter('bandpass', 2100, 0.6, g));
            g.connect(send);
            hit(g, t, 0.75 * v, 0.2);
            const b = gain(0, drums);
            osc('triangle', 188, t, t + 0.16, b);
            hit(b, t, 0.28 * v, 0.12);
        },
        hat(t, v = 1, length = 0.05) {
            const g = gain(0, drums);
            hiss(t, t + length + 0.02, filter('highpass', 7800, 0.7, g));
            hit(g, t, 0.34 * v, length);
        },
        crash(t, v = 1) {
            const g = gain(0, music);
            hiss(t, t + 2.2, filter('highpass', 4200, 0.5, g));
            hit(g, t, 0.3 * v, 2);
        },
        riser(from, until, v = 1) {
            const g = gain(0, music), f = filter('bandpass', 400, 1.4, g);
            hiss(from, until, f);
            f.frequency.setValueAtTime(400, from);
            f.frequency.exponentialRampToValueAtTime(6500, until);
            g.gain.setValueAtTime(0.0004, from);
            g.gain.exponentialRampToValueAtTime(0.16 * v, until - 0.02);
            g.gain.linearRampToValueAtTime(0, until);
        },
        bass(t, length, note, v = 1, grit = 0) {
            const g = gain(0, music), f = filter('lowpass', 420 + 900 * grit, 1, g);
            osc('sine', hz(note), t, t + length + 0.1, g);
            osc('sawtooth', hz(note), t, t + length + 0.1, f);
            g.gain.setValueAtTime(0, t);
            g.gain.linearRampToValueAtTime(0.15 * v, t + 0.015);
            g.gain.setValueAtTime(0.15 * v, t + length * 0.6);
            g.gain.linearRampToValueAtTime(0, t + length);
        },
        pad(t, length, notes, tone, v = 1) {
            const g = gain(0, music), f = filter('lowpass', tone, 0.6, g);
            g.connect(send);
            f.frequency.setValueAtTime(tone * 0.6, t);
            f.frequency.linearRampToValueAtTime(tone, t + length * 0.6);
            for (const note of notes)
                for (const detune of [-8, 7])
                    osc('sawtooth', hz(note), t, t + length + 0.5, f, detune);
            const peak = 0.075 * v, soft = Math.min(0.35, length * 0.3);
            g.gain.setValueAtTime(0, t);
            g.gain.linearRampToValueAtTime(peak, t + soft);
            g.gain.setValueAtTime(peak, t + Math.max(soft, length - 0.1));
            g.gain.linearRampToValueAtTime(0, t + length + 0.4);
        },
        // A small electric piano, or metal when "metal" is up.
        key(t, note, v = 1, length = 1.4, metal = 0) {
            const g = gain(0, music), f = hz(note), o = osc('sine', f, t, t + length, g);
            const deep = gain(0, o.frequency);
            osc('sine', f * (metal ? 3.53 : 1), t, t + length, deep);
            hit(deep, t, f * (metal ? 3.2 : 1.4), length * (metal ? 0.3 : 0.5));
            g.connect(send);
            hit(g, t, 0.2 * v, length);
        },
        // The lead. One breath for each line, gliding from word to word.
        sing(line, notes, v) {
            const from = line.start, until = line.end + 0.25, out = gain(0, music), mix = filter('lowpass', 4200, 0.4, out);
            out.connect(send);
            const shapes = [[620, 3, 1], [1250, 4, 0.55], [2500, 5, 0.18]].map(([freq, q, loud]) => filter('bandpass', freq, q, gain(loud, mix)));
            const body = gain(0.5, mix), wobble = gain(0, ctx.destination);
            wobble.disconnect();
            osc('sine', 5.3, from, until, wobble);
            wobble.gain.setValueAtTime(0, from);
            const tones = [osc('sawtooth', hz(notes[0]), from, until, shapes[0], -5), osc('sawtooth', hz(notes[0]), from, until, shapes[0], 6), osc('triangle', hz(notes[0]), from, until, body)];
            tones.slice(0, 2).forEach(o => shapes.slice(1).forEach(s => o.connect(s)));
            tones.forEach(o => wobble.connect(o.detune));
            line.words.forEach((w, i) => {
                const note = hz(notes[Math.min(i, notes.length - 1)]), long = w.end - w.start;
                tones.forEach(o => o.frequency.setTargetAtTime(note, w.start, 0.018));
                out.gain.setTargetAtTime(v, w.start, 0.02);
                out.gain.setTargetAtTime(v * 0.75, w.start + 0.12, 0.2);
                wobble.gain.setTargetAtTime(long > 0.7 ? 16 : 3, w.start + 0.25, 0.2);
                // Different words, different vowels.
                shapes[0].frequency.setTargetAtTime([620, 480, 720, 540][i % 4], w.start, 0.03);
                shapes[1].frequency.setTargetAtTime([1250, 1700, 1100, 950][i % 4], w.start, 0.03);
                out.gain.setTargetAtTime(v * 0.05, Math.max(w.start + 0.1, w.end - 0.05), 0.03);
            });
            out.gain.setTargetAtTime(0, line.end, 0.05);
        },
    };
}

function write(style, ctx) {
    const song = demos[style], score = SCORES[style], play = band(ctx), beat = 60 / song.bpm, end = song.duration;
    const anchors = demoAnchors(song), chorus = song.lines.find(l => l.chorus)?.start ?? 0;
    const quietBefore = t => song.breaks?.some(([a, b]) => t >= a - 0.01 && t < b - 0.01) || (chorus && t >= chorus - 0.72 && t < chorus - 0.01);

    song.lines.forEach((l, i) => play.sing(l, score.melody[i], score.voice * 2.2));
    anchors.forEach((from, part) => {
        const until = anchors[part + 1] ?? end, big = part > 0 || !song.lines.length, chords = part % 2 || !song.lines.length && part ? score.chorus : score.verse;
        if (part) {
            play.crash(from);
            play.riser(Math.max(from - (song.breaks ? 1.7 : 2.6), 0), from - (chorus ? 0.72 : 0), 0.9);
        }
        for (let n = 0; from + n * beat < until - 0.05; n++) {
            const t = from + n * beat, bar = n >> 2, step = n % 4, chord = chords[bar % chords.length], left = until - t;
            const quiet = quietBefore(t), early = part === 0 && t < 3, last = t > end - 3.2;
            const stop = chorus && t < chorus ? chorus - 0.72 : until;
            if (t >= stop - 0.02)
                continue;
            if (step === 0) {
                play.pad(t, Math.min(beat * 4, stop - t), chord.slice(1), score.tone * (big ? 1.5 : early ? 0.5 : 0.85), quiet ? 0.8 : early ? 0.75 : 1);
                if (style === 'eclipse' && big)
                    play.pad(t, Math.min(beat * 4, stop - t), [chord[1] - 12, chord[3] + 12], 900, 0.8);
            }
            if (last)
                continue;
            if (style === 'afterglow') {
                if (step === 0 || (step === 2 && big))
                    chord.slice(1).forEach((note, i) => play.key(t + i * 0.012, note, big ? 0.75 : 0.6));
                if (!early && step % 2 === 0)
                    play.bass(t, Math.min(beat * 1.8, left), chord[0], 0.9, big ? 0.6 : 0.2);
                if (!early && (step === 0 || (big && step === 2)))
                    play.kick(t, big ? 1 : 0.7);
                if (big && step === 2)
                    play.kick(t + beat * 0.5, 0.6);
                if (!early && step % 2)
                    play.snare(t, big ? 0.9 : 0.45);
                if (!early)
                    [0, 0.5].forEach(o => play.hat(t + beat * (o ? 0.56 : 0), o ? 0.55 : 0.8));
                if (big)
                    play.key(t + beat * 0.5, chord[1 + (n * 2 + 1) % 4] + 12, 0.5, 0.8);
            } else if (style === 'chrome') {
                const deep = chord[0] - 5 > 33 ? chord[0] - 12 : chord[0];
                if (!early && step === 0) {
                    play.bass(t, Math.min(beat * 2.6, stop - t), deep + (deep < 30 ? 12 : 0), 1.1, 0.9);
                    play.kick(t, 1);
                }
                if (big && step === 3)
                    play.kick(t + beat * 0.5, 0.85), play.bass(t + beat * 0.5, beat * 0.5, deep + (deep < 30 ? 12 : 0), 0.9, 0.9);
                if (!early && step === 2)
                    play.snare(t, big ? 1 : 0.6);
                const rolls = big && step === 3 && bar % 2 ? 6 : 2;
                if (!early)
                    for (let i = 0; i < rolls; i++)
                        play.hat(t + beat * i / rolls, i % 2 ? 0.5 : 0.85, 0.035);
                [0, 0.5].forEach((o, i) => (big || (n + i) % 3 === 0) && play.key(t + beat * o, chord[1 + (n * 2 + i) * 3 % (chord.length - 1)] + 12, big ? 0.5 : 0.4, 0.5, 1));
            } else if (style === 'eclipse') {
                if (step === 0) {
                    play.bass(t, Math.min(beat * 3.8, stop - t), chord[0], big ? 1 : early ? 0.35 : 0.7, 0.25);
                    if (!early)
                        play.kick(t, big ? 1 : 0.65);
                }
                if (big && step === 2)
                    play.snare(t, 0.7), play.kick(t + beat * 0.75, 0.6);
                if (big)
                    [0, 0.5].forEach(o => play.hat(t + beat * o, 0.4, 0.09));
                [0, 0.5].forEach((o, i) => play.key(t + beat * o, chord[1 + (n * 2 + i) % 4] + 12, big ? 0.5 : 0.36, 1.8));
            } else {
                for (let i = 0; i < 4; i++)
                    play.key(t + beat * i / 4, chord[1 + [0, 2, 1, 3][i]] + (n % 2 ? 12 : 0), (quiet || early ? 0.35 : 0.55) * (i % 2 ? 0.7 : 1), 0.45);
                if (quiet || early)
                    continue;
                play.kick(t, 1);
                play.hat(t + beat * 0.5, 1, 0.09);
                play.hat(t + beat * 0.25, 0.4);
                play.hat(t + beat * 0.75, 0.4);
                [0.5, 0.75].forEach(o => play.bass(t + beat * o, beat * 0.22, chord[0], 1, 0.7));
                if (step % 2)
                    play.snare(t, 0.7);
            }
        }
    });
    // Ends softly, because it starts over.
    play.end.gain.setValueAtTime(1, end - 2.5);
    play.end.gain.linearRampToValueAtTime(0, end - 0.05);
}

/** The music for a preview, as an AudioBuffer exactly as long as its song. */
export function music(style) {
    const ctx = new OfflineAudioContext(2, Math.round(demos[style].duration * 44100), 44100);
    write(style, ctx);
    return ctx.startRendering();
}
