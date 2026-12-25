// The rest of the previews' music, for the looks that need more instruments than music.js has. It's made from plain
// waveforms in the same way: every word of the made-up song gets a note, and the drops land where the show's do.

import { demos } from '../core/demo.js';
import { compose } from '../core/compose.js';
import { band, hz } from './music.js';

function more(ctx, p) {
    const { gain, filter, osc, hiss, hit, music, drums, send, random } = p;
    const curve = k => Float32Array.from({ length: 1025 }, (_, i) => Math.tanh(k * (i / 512 - 1)) / Math.tanh(k));
    const drive = (k, to) => {
        const s = ctx.createWaveShaper();
        s.curve = curve(k);
        s.oversample = '2x';
        s.connect(to);
        return s;
    };
    const pan = (x, to) => {
        const s = ctx.createStereoPanner();
        s.pan.value = x;
        s.connect(to);
        return s;
    };
    return {
        ...p, drive, pan,
        // A deep drum that holds a note, pushed until it growls.
        boom(t, length, note, v = 1, grit = 3) {
            const out = gain(0.25 * v, drums), low = filter('lowpass', 1500, 0.5, out), d = drive(grit, low), g = gain(0, d), o = osc('sine', hz(note + 14), t, t + length + 0.05, g);
            o.frequency.setValueAtTime(hz(note + 14), t);
            o.frequency.exponentialRampToValueAtTime(hz(note), t + 0.055);
            g.gain.setValueAtTime(0.9, t);
            g.gain.setTargetAtTime(0.55, t + 0.05, 0.12);
            g.gain.setValueAtTime(0.55, t + length * 0.8);
            g.gain.linearRampToValueAtTime(0, t + length);
        },
        cowbell(t, note, v = 1, length = 0.32) {
            const g = gain(0, music), d = drive(2.5, g), f = filter('bandpass', hz(note) * 1.5, 0.9, d);
            osc('square', hz(note), t, t + length, f);
            osc('square', hz(note) * 1.504, t, t + length, f);
            g.connect(gain(0.25, send));
            g.gain.setValueAtTime(0.17 * v, t);
            g.gain.exponentialRampToValueAtTime(0.06 * v, t + 0.05);
            g.gain.exponentialRampToValueAtTime(0.0004, t + length);
        },
        clap(t, v = 1) {
            const g = gain(0, drums), f = filter('bandpass', 1500, 0.9, g);
            hiss(t, t + 0.3, f);
            g.connect(gain(0.5, send));
            for (const [o, k] of [[0, 0.7], [0.011, 0.75], [0.023, 1]]) {
                g.gain.setValueAtTime(0.9 * v * k, t + o);
                g.gain.exponentialRampToValueAtTime(0.09 * v, t + o + 0.009);
            }
            g.gain.setValueAtTime(0.75 * v, t + 0.034);
            g.gain.exponentialRampToValueAtTime(0.0004, t + 0.22);
        },
        // A power chord through a cheap amplifier turned all the way up.
        guitar(t, length, root, v = 1, muted = false) {
            const g = gain(0, music), cut = filter('highpass', 95, 0.7, g), cab = filter('lowpass', muted ? 1100 : 3900, 0.8, cut), body = filter('peaking', 750, 0.8, cab), d = drive(18, body), into = gain(0.22, d);
            body.gain.value = 5;
            for (const n of [0, 7, 12])
                for (const cents of [-7, 6])
                    osc('sawtooth', hz(root + n), t, t + length + 0.06, into, cents + random() * 3);
            g.gain.setValueAtTime(0, t);
            g.gain.linearRampToValueAtTime(0.16 * v, t + 0.004);
            g.gain.setTargetAtTime(muted ? 0.02 : 0.12 * v, t + 0.03, muted ? 0.05 : 0.3);
            g.gain.setTargetAtTime(0, t + length, 0.012);
        },
        // A wall of detuned saws.
        wall(t, length, notes, v = 1, bright = 5200) {
            const g = gain(0, music), f = filter('lowpass', bright, 0.5, g);
            g.connect(gain(0.4, send));
            notes.forEach((n, i) => [-14, -5, 4, 13].forEach((c, k) => osc('sawtooth', hz(n), t, t + length + 0.2, pan(((i + k) % 3 - 1) * 0.55, f), c)));
            g.gain.setValueAtTime(0, t);
            g.gain.linearRampToValueAtTime(0.042 * v, t + 0.008);
            g.gain.setTargetAtTime(0.026 * v, t + 0.03, 0.12);
            g.gain.setTargetAtTime(0, t + length, 0.03);
        },
        // An old upright with felt on the strings.
        piano(t, note, v = 1, length = 2.4) {
            const g = gain(0, music), f = filter('lowpass', 1500 + 14 * note, 0.4, g);
            g.connect(gain(0.7, send));
            [[1, 1], [2, 0.32], [3, 0.12], [4.02, 0.05]].forEach(([k, a]) => osc('sine', hz(note) * k, t, t + length, gain(a, f), k === 1 ? random() * 6 - 3 : 0));
            hit(g, t, 0.23 * v, length);
            const h = gain(0, music);
            hiss(t, t + 0.03, filter('bandpass', 900, 1, h));
            hit(h, t, 0.06 * v, 0.025);
        },
        chime(t, note, v = 1, length = 2.2, x = 0) {
            const g = gain(0, pan(x, music));
            g.connect(send);
            osc('sine', hz(note), t, t + length, g);
            osc('sine', hz(note) * 2.756, t, t + length * 0.4, gain(0.22, g));
            hit(g, t, 0.11 * v, length);
        },
        // Needle on an old record.
        crackle(from, until, v = 1) {
            for (let t = from; t < until; t += 0.02 + random() * 0.16) {
                const g = gain(0, pan(random() - 0.5, p.end));
                hiss(t, t + 0.006, filter('highpass', 2500, 0.5, g));
                hit(g, t, 0.05 * v * random() ** 2, 0.005);
            }
        },
        // Thousands of people.
        crowd(from, until, points) {
            const out = gain(0, p.end);
            for (const [f, q, a, x] of [[620, 0.7, 1, -0.5], [1150, 1.1, 0.8, 0.5], [2300, 0.9, 0.3, 0]])
                hiss(from, until, filter('bandpass', f, q, gain(a, pan(x, out))));
            out.gain.setValueAtTime(0, from);
            points.forEach(([t, v]) => out.gain.linearRampToValueAtTime(v * 0.26, t));
        },
        // Something fast going by.
        pass(t, v = 1) {
            const s = ctx.createStereoPanner(), g = gain(0, s), f = filter('bandpass', 3000, 0.8, g);
            s.connect(p.end);
            hiss(t - 0.45, t + 0.7, f);
            s.pan.setValueAtTime(-0.8, t - 0.45);
            s.pan.linearRampToValueAtTime(0.9, t + 0.5);
            f.frequency.setValueAtTime(900, t - 0.45);
            f.frequency.exponentialRampToValueAtTime(3400, t);
            f.frequency.exponentialRampToValueAtTime(260, t + 0.6);
            g.gain.setValueAtTime(0.0004, t - 0.45);
            g.gain.exponentialRampToValueAtTime(0.42 * v, t);
            g.gain.exponentialRampToValueAtTime(0.0004, t + 0.65);
        },
        // Short and bright, like a cork.
        pluck(t, notes, v = 1, length = 0.26, bright = 5200) {
            const g = gain(0, music), f = filter('lowpass', bright, 3, g);
            g.connect(gain(0.35, send));
            f.frequency.setValueAtTime(bright, t);
            f.frequency.exponentialRampToValueAtTime(520, t + length);
            notes.forEach((n, i) => [-6, 7].forEach(c => osc(i % 2 ? 'square' : 'sawtooth', hz(n), t, t + length + 0.05, pan((i % 3 - 1) * 0.5, f), c)));
            hit(g, t, 0.055 * v, length);
        },
        // Air rushing into a balloon, with the squeak of the foil.
        fill(t, v = 1, length = 0.24) {
            const g = gain(0, music), f = filter('bandpass', 900, 1.2, g);
            hiss(t - 0.03, t + length, f);
            f.frequency.setValueAtTime(700, t - 0.03);
            f.frequency.exponentialRampToValueAtTime(4200, t + length);
            g.gain.setValueAtTime(0.0004, t - 0.03);
            g.gain.exponentialRampToValueAtTime(0.13 * v, t + length * 0.7);
            g.gain.exponentialRampToValueAtTime(0.0004, t + length);
            const b = gain(0, music), o = osc('triangle', 420, t, t + length + 0.05, b);
            o.frequency.setValueAtTime(420, t);
            o.frequency.exponentialRampToValueAtTime(1500, t + length);
            hit(b, t, 0.035 * v, length);
        },
        popped(t, v = 1) {
            const g = gain(0, p.end), b = gain(0, p.end), o = osc('sine', 420, t, t + 0.12, b);
            hiss(t, t + 0.12, filter('highpass', 700, 0.4, g));
            g.connect(send);
            hit(g, t, 0.75 * v, 0.07);
            o.frequency.setValueAtTime(420, t);
            o.frequency.exponentialRampToValueAtTime(70, t + 0.07);
            hit(b, t, 0.6 * v, 0.10);
        },
        // One drop into a full tray.
        drip(t, v = 1, x = 0) {
            const f = 480 + random() * 420, g = gain(0, pan(x, p.end)), o = osc('sine', f, t, t + 0.2, g);
            g.connect(gain(1.2, send));
            o.frequency.setValueAtTime(f, t);
            o.frequency.exponentialRampToValueAtTime(f * 2.3, t + 0.09);
            hit(g, t, 0.085 * v, 0.16);
        },
        // The switch of a lamp, and the lamp while it's on.
        click(t, v = 1, on = 0) {
            for (const [o, k, f] of [[0, 0.55, 2100], [0.028, 1, 3100]]) {
                const g = gain(0, p.end), b = gain(0, p.end);
                g.connect(gain(0.6, send));
                hiss(t + o, t + o + 0.03, filter('bandpass', f, 1.4, g));
                hit(g, t + o, 0.42 * v * k, 0.016);
                osc('sine', f / 9, t + o, t + o + 0.05, b);
                hit(b, t + o, 0.16 * v * k, 0.03);
            }
            if (on) {
                const g = gain(0, p.end), f = filter('lowpass', 900, 0.7, g);
                osc('sawtooth', 100, t, t + on + 0.3, f);
                osc('sawtooth', 200, t, t + on + 0.3, f, 4);
                g.gain.setValueAtTime(0, t + 0.02);
                g.gain.linearRampToValueAtTime(0.012 * v, t + 0.10);
                g.gain.setTargetAtTime(0, t + on, 0.08);
            }
        },
        // A print lands on the pile: first the air, then the paper.
        slap(t, v = 1, x = 0) {
            const side = pan(x, p.end), a = gain(0, side), rush = filter('bandpass', 500, 0.8, a), g = gain(0, side), b = gain(0, p.end), o = osc('sine', 170, t, t + 0.12, b);
            hiss(t - 0.13, t + 0.02, rush);
            rush.frequency.setValueAtTime(420, t - 0.13);
            rush.frequency.exponentialRampToValueAtTime(1700, t);
            a.gain.setValueAtTime(0.0004, t - 0.13);
            a.gain.exponentialRampToValueAtTime(0.16 * v, t - 0.012);
            a.gain.exponentialRampToValueAtTime(0.0004, t + 0.012);
            g.connect(gain(0.35, send));
            hiss(t, t + 0.12, filter('bandpass', 1900, 0.6, g));
            hit(g, t, 0.55 * v, 0.055);
            o.frequency.setValueAtTime(170, t);
            o.frequency.exponentialRampToValueAtTime(75, t + 0.06);
            hit(b, t, 0.34 * v, 0.09);
        },
        // The camera rushes along the wire, and the paper it passes trembles.
        rush(t, v = 1, x = 1) {
            const s = ctx.createStereoPanner(), g = gain(0, s), f = filter('bandpass', 400, 0.9, g);
            s.connect(p.end);
            s.pan.setValueAtTime(-0.7 * x, t - 0.2);
            s.pan.linearRampToValueAtTime(0.5 * x, t + 0.1);
            hiss(t - 0.2, t + 0.2, f);
            f.frequency.setValueAtTime(320, t - 0.2);
            f.frequency.exponentialRampToValueAtTime(1500, t - 0.05);
            f.frequency.exponentialRampToValueAtTime(420, t + 0.2);
            g.gain.setValueAtTime(0.0004, t - 0.2);
            g.gain.exponentialRampToValueAtTime(0.26 * v, t - 0.05);
            g.gain.exponentialRampToValueAtTime(0.0004, t + 0.2);
            for (let i = 0; i < 6; i++) {
                const at = t + 0.02 + i * 0.041 + random() * 0.008, c = gain(0, pan(0.2 * x, p.end));
                hiss(at, at + 0.03, filter('bandpass', 1500 + 500 * random(), 0.9, c));
                hit(c, at, 0.085 * v * 0.72 ** i, 0.024);
            }
        },
        rim(t, v = 1) {
            const g = gain(0, drums);
            osc('triangle', 820, t, t + 0.05, g);
            hiss(t, t + 0.03, filter('bandpass', 3200, 1.5, g));
            g.connect(gain(0.8, send));
            hit(g, t, 0.24 * v, 0.035);
        },
        // An electric piano through a slow speaker that swings from left to right.
        rhodes(t, notes, v = 1, length = 3) {
            const s = ctx.createStereoPanner(), g = gain(0, s), low = filter('lowpass', 2100, 0.4, g), swing = gain(0.45, s.pan);
            s.connect(music);
            osc('sine', 4.4, t, t + length, swing);
            g.connect(gain(0.6, send));
            notes.forEach((n, i) => {
                const f = hz(n), at = t + i * 0.022, o = osc('sine', f, at, t + length, low), deep = gain(0, o.frequency), bite = gain(0, o.frequency);
                osc('sine', f, at, t + length, deep);
                hit(deep, at, f * 1.1 * v, length * 0.5);
                osc('sine', f * 14, at, at + 0.2, bite);
                hit(bite, at, f * 0.9 * v, 0.12);
            });
            g.gain.setValueAtTime(0, t);
            g.gain.linearRampToValueAtTime(0.075 * v, t + 0.012);
            g.gain.exponentialRampToValueAtTime(0.0006, t + length);
        },
        roll(from, until, beat) {
            let t = from, n = 0;
            while (t < until - 0.02) {
                const k = (t - from) / (until - from);
                p.snare(t, 0.22 + 0.55 * k);
                t += beat / (k < 0.4 ? 2 : k < 0.75 ? 4 : 8);
                n++;
            }
            return n;
        },
    };
}

// Each track gets the parts of its song as [start, end, kind], and a helper that calls back on every step of the grid.
const TRACKS = {
    overdrive(p, s) {
        const minor = [[30, 54, 57, 61, 64], [26, 54, 57, 62, 66], [33, 52, 57, 61, 64], [28, 52, 56, 59, 64]];
        const riff = [73, 0, 73, 76, 0, 73, 71, 0, 69, 0, 71, 73, 0, 71, 69, 66, 73, 0, 73, 76, 0, 78, 76, 0, 73, 0, 71, 69, 0, 66, 64, 66];
        s.sing([[73, 71], [69, 68], [69, 71, 73, 76], [78, 76, 73], [76, 73, 71, 73, 69], [78, 76, 73], [73]], 0.20);
        s.grid(4, ({ t, n, kind, bar, left, first }) => {
            const step = n % 16, c = minor[bar % 4];
            if (step === 0 || first)
                p.pad(t, left, c.slice(1), kind === 'loud' ? 1500 : 900, kind === 'loud' ? 0.6 : 0.95);
            if (kind === 'rest' && n % 4 === 0)
                p.cowbell(t, riff[(n >> 1) % 32] || 66, 0.4);
            if (kind === 'intro' ? n % 2 === 0 && t > 1.8 : true) {
                const note = riff[(n >> 1) % 32];
                if (n % 2 === 0 && note && kind !== 'rest')
                    p.cowbell(t, note, kind === 'loud' ? 1.15 : kind === 'intro' ? 0.35 : 0.55);
            }
            if (kind === 'intro' || kind === 'rest')
                return;
            if (kind === 'loud') {
                if (step % 4 === 0)
                    p.kick(t, 1);
                if ([0, 3, 6, 10, 14].includes(step))
                    p.boom(t, s.beat * (step === 0 ? 0.7 : 0.5), c[0] + (step === 14 ? 3 : 0), 1, 5);
                if (step === 4 || step === 12)
                    p.clap(t, 1);
                p.hat(t, step % 4 === 2 ? 0.9 : 0.35, step % 4 === 2 ? 0.08 : 0.03);
            } else {
                if (step === 0 || step === 10)
                    p.kick(t, 0.8), p.boom(t, s.beat * 1.4, c[0], 0.8, 3);
                if (step === 8)
                    p.clap(t, 0.6);
                if (step % 2 === 0)
                    p.hat(t, 0.4, 0.03);
            }
        });
        s.show.lines.slice(0, -1).forEach(l => p.pass(l.to - 0.02, l.loud ? 0.9 : 0.55));
    },
    riot(p, s) {
        const riff = [40, 40, 43, 40, 0, 45, 43, 40, 40, 40, 43, 40, 0, 46, 45, 43];
        s.grid(4, ({ t, n, kind, left, first }) => {
            const step = n % 16, r = riff[(n >> 1) % 16];
            if (kind === 'intro') {
                if (n % 2 === 0 && r && t > 0.6)
                    p.guitar(t, s.beat * 0.3, r, 0.75, true);
                if (step % 4 === 0 && t > 1.6)
                    p.hat(t, 0.8, 0.05);
                return;
            }
            if (kind === 'rest') {
                if (n % 2 === 0 && r)
                    p.bass(t, s.beat * 0.45, r - 12, 1.2, 1);
                if (step % 4 === 0)
                    p.hat(t, 1, 0.06), p.kick(t, 0.6);
                return;
            }
            const loud = kind === 'loud';
            if (n % 2 === 0 && r) {
                p.bass(t, s.beat * 0.45, r - 12, 1.1, 1);
                p.guitar(t, Math.min(s.beat * (loud ? 0.48 : 0.28), left), r, loud ? 1.15 : 0.75, !loud);
            }
            if (loud ? [0, 2, 6, 8, 10].includes(step) : [0, 6, 10].includes(step))
                p.kick(t, 1), p.boom(t, 0.14, 28, 0.5, 4);
            if (step === 4 || step === 12)
                p.snare(t, loud ? 1.15 : 0.9), loud && p.clap(t, 0.5);
            if (step % 2 === 0)
                p.hat(t, loud ? 1 : 0.55, loud ? 0.10 : 0.04);
        });
        // Every shot is a hit.
        s.show.lines.forEach((l, i) => {
            p.guitar(l.first, Math.min(0.5, l.to - l.first), [52, 55, 50, 57][i % 4], 0.8);
            p.boom(l.first, 0.32, 28, 0.9, 6);
        });
        s.sing([[64, 67, 64, 62], [64, 67, 64, 62], [64, 64, 67, 64, 62, 59], [71, 67, 67, 71], [71, 67, 67, 74], [71, 67, 71, 74, 71, 76], [71]], 0.13);
    },
    helium(p, s) {
        const verse = [[41, 57, 60, 64, 69], [43, 59, 62, 67, 71], [40, 55, 59, 64, 67], [45, 57, 60, 64, 72]], loudC = [[41, 60, 65, 69, 72], [43, 59, 62, 67, 74], [45, 60, 64, 69, 72], [40, 59, 64, 67, 71]];
        const top = [84, 0, 83, 84, 0, 79, 0, 76, 79, 0, 81, 0, 79, 76, 74, 0];
        s.sing([[72, 76], [72, 74, 76], [76, 74, 72, 74, 79], [76, 79, 84], [84, 83, 79, 81], [79, 81, 83, 84], [84]], 0.13);
        s.grid(4, ({ t, n, kind, bar, left, first }) => {
            const step = n % 16, loud = kind === 'loud', c = (loud ? loudC : verse)[bar % 4], high = c.slice(1);
            if (kind === 'intro' || kind === 'rest') {
                if ([0, 3, 6, 10, 12, 14].includes(step))
                    p.pluck(t, high, kind === 'intro' ? 0.7 + 0.12 * t : 0.8, 0.22, 1500 + (kind === 'intro' ? 700 * t : 900));
                if (step === 0 || first)
                    p.pad(t, left, high, 800, 0.6);
                if (step % 4 === 2)
                    p.hat(t, 0.4, 0.05);
                return;
            }
            if (step % 4 === 0)
                p.kick(t, loud ? 1.1 : 0.9);
            if ([0, 3, 6, 10, 12, 14].includes(step))
                p.pluck(t, loud ? [...high, high[0] + 24] : high, loud ? 1.35 : 1, loud ? 0.30 : 0.22, loud ? 6800 : 3200);
            if (step % 4 !== 0)
                p.bass(t, s.beat * 0.22, c[0] + (step % 4 === 2 ? 12 : 0) - (c[0] > 44 ? 12 : 0), loud ? 1.35 : 1.05, 0.7);
            if (step === 4 || step === 12)
                p.clap(t, loud ? 0.95 : 0.7);
            if (step % 4 === 2)
                p.hat(t, loud ? 1 : 0.7, 0.10);
            else
                p.hat(t, 0.25, 0.025);
            if (loud && step === 0)
                p.wall(t, Math.min(s.beat * 3.8, left), high, 0.55, 5200);
            if (loud && n % 2 === 0 && top[(n >> 1) % 16])
                p.chime(t, top[(n >> 1) % 16], 0.7, 0.5, Math.sin(n) * 0.5);
        });
        s.show.lines.forEach(l => l.rows.flat().forEach(w => p.fill(w.at - 0.06, l.chorus ? 1.1 : 0.85)));
        p.popped(23.84, 0.72);
        p.popped(24.62, 0.72);
        p.roll(s.chorus - 2.05, s.chorus - 0.72, s.beat);
    },
    darkroom(p, s) {
        const slow = [[38, 57, 60, 64, 65], [34, 57, 62, 65, 69], [43, 58, 62, 65, 69], [33, 55, 61, 64, 70]], full = [[34, 58, 62, 65, 69], [36, 55, 60, 64, 67], [38, 57, 62, 65, 72], [33, 57, 61, 67, 70]];
        p.crackle(0, s.end, 1.1);
        s.sing([[65, 69, 67, 64], [62, 64, 65], [65, 67, 69], [72, 74, 72, 69, 74], [74, 72, 77, 76, 74], [74, 69]], 0.15);
        s.grid(4, ({ t, n, kind, bar, left, first }) => {
            const step = n % 16, loud = kind === 'loud', half = n >> 3, c = (loud ? full : slow)[half % 4], late = n % 2 ? s.beat * 0.05 : 0;
            if (n % 8 === 0 || first) {
                p.rhodes(t, c.slice(1), kind === 'intro' ? 0.85 : loud ? 1.1 : 0.95, 3.2);
                if (kind !== 'intro')
                    p.bass(t, Math.min(s.beat * 1.7, left), c[0] < 36 ? c[0] : c[0], kind === 'rest' ? 0.7 : 1.25, 0.12);
                if (loud)
                    p.pad(t, Math.min(s.beat * 2, left), c.slice(1), 1700, 0.95);
            }
            if ([3, 7, 11, 14].includes(step) && kind !== 'loud')
                p.piano(t + late, c[1 + (step + bar) % 4] + 12, 0.30, 2.6);
            if (loud && [2, 6, 10, 13].includes(step))
                p.piano(t + late, c[1 + (step * 3 + bar) % 4] + 12, 0.42, 2.2);
            if (kind === 'intro' || kind === 'rest')
                return;
            if (step === 0 || step === 10 || (loud && step === 7))
                p.kick(t + late, loud ? 0.9 : 0.6);
            if (step === 4 || step === 12)
                loud ? p.snare(t + 0.012, 0.5) : p.rim(t + 0.012, 0.9);
            if (n % 2 === 0)
                p.hat(t, step % 4 === 2 ? 0.30 : 0.18, 0.035);
        });
        // What you see can be heard too: drops in the tray, prints that land on the table, the camera rushing from
        // print to print, and the switch of the enlarger. At the end the white light goes on.
        const [wire, tray, beam, pile, again, last] = s.show.lines.map(l => l.rows.flat());
        [...tray, ...last].forEach((w, k) => p.drip(w.at, 6, (k % 3 - 1) * 0.5));
        for (const t of [0.7, 1.4, 6.3, 24.2, 25.4])
            p.drip(t, 2.8, Math.sin(t * 3) * 0.6);
        [...wire, ...again].forEach((w, k) => p.rush(w.at - 0.02, k < wire.length ? 2.2 : 3.2, k % 2 ? -1 : 1));
        pile.forEach((w, k) => p.slap(w.at, 3.0, (k % 3 - 1) * 0.35));
        p.click(2.0, 1.1, 3.7);
        p.click(beam[0].at - 0.3, 1.8, 2.5);
        p.click(29.87, 3.2, 1.7);
    },
    encore(p, s) {
        const c = [[45, 57, 60, 64, 69], [41, 57, 60, 65, 69], [48, 55, 60, 64, 67], [43, 55, 59, 62, 67]];
        p.crowd(0, s.end, [[0.3, 0.35], [3.2, 0.22], [9.5, 0.25], [12.3, 0.75], [s.chorus + 0.5, 1], [s.chorus + 3, 0.5], [20.5, 0.6], [23, 0.35], [24.6, 0.8], [28, 0.7], [s.end, 0.2]]);
        s.sing([[69, 72, 71], [72, 69], [69, 71, 72], [76, 79], [76, 76, 74, 72, 76, 74, 72], [79, 76, 81], [76, 72]], 0.17);
        s.grid(4, ({ t, n, kind, bar, left, first }) => {
            const step = n % 16, loud = kind === 'loud', k = c[bar % 4];
            if (kind === 'intro' || kind === 'rest') {
                if (step === 0 || first)
                    p.pad(t, left, k.slice(1), 900, 1);
                if ([0, 3, 6, 10, 13].includes(step))
                    p.wall(t, s.beat * 0.16, k.slice(1), 0.5, 1300);
                return;
            }
            if (loud) {
                if (step % 4 === 0)
                    p.kick(t, 1.1);
                if ([0, 3, 6, 8, 11, 14].includes(step))
                    p.wall(t, s.beat * 0.55, [...k.slice(1), k[4] + 7, k[1] + 24], 1.5, 7200);
                if (step % 4 === 2)
                    p.bass(t, s.beat * 0.42, k[0] - (k[0] > 44 ? 12 : 0), 1.5, 0.9), p.hat(t, 1.1, 0.10);
                if (step === 4 || step === 12)
                    p.clap(t, 1.05), p.snare(t, 0.5);
                if (n % 2)
                    p.hat(t, 0.3, 0.03);
            } else {
                if (step === 0 || first)
                    p.pad(t, left, k.slice(1), 1100, 0.9);
                if ([0, 3, 6, 10, 13].includes(step))
                    p.wall(t, s.beat * 0.18, k.slice(1), 0.85, 1500 + 260 * Math.min(12, t - 3));
                if (step % 4 === 0)
                    p.kick(t, 0.85);
                if (step === 4 || step === 12)
                    p.clap(t, 0.6);
                if (step % 4 === 2)
                    p.bass(t, s.beat * 0.4, k[0] - (k[0] > 44 ? 12 : 0), 0.9, 0.4), p.hat(t, 0.6, 0.06);
            }
        });
        p.roll(s.chorus - 2.9, s.chorus - 0.72, s.beat);
    },
};

function write(style, ctx) {
    const song = demos[style], p = more(ctx, band(ctx)), beat = 60 / song.bpm, end = song.duration, chorus = song.lines.find(l => l.chorus).start, [[restFrom, second]] = song.breaks;
    const parts = [[0, 3, 'intro'], [3, chorus - 0.72, 'verse'], [chorus, restFrom, 'loud'], [restFrom, second - 0.05, 'rest'], [second, end - 1.6, 'loud']];
    const s = {
        beat, end, chorus, second, show: compose(song, song.lines, style),
        sing: (melody, v) => song.lines.forEach((l, i) => p.sing(l, melody[i], v * 2.2)),
        grid(per, call) {
            for (const [from, to, kind] of parts) {
                // The verse keeps the intro's grid. Each drop starts a new one.
                const zero = kind === 'verse' ? 0 : kind === 'rest' ? chorus : from;
                const start = Math.ceil((from - zero) / (beat / per) - 1e-6);
                // A part can start in the middle of a bar. Its chord sounds right away and lasts until the next one.
                for (let n = start; zero + n * beat / per < to - 0.02; n++) {
                    const t = zero + n * beat / per, bar = Math.floor(n / (per * 4));
                    call({ t, n, kind, bar, left: Math.min(to, zero + (bar + 1) * 4 * beat) - t, first: n === start });
                }
            }
        },
    };
    TRACKS[style](p, s);
    const force = style === 'darkroom' ? 0.35 : 1;
    for (const at of [chorus, second])
        p.crash(at, 1.1 * force);
    p.riser(chorus - 3.0, chorus - 0.72, force);
    p.riser(second - 1.7, second - 0.02, 0.8 * force);
    // The verse holds back, so the chorus has somewhere to go.
    const low = { helium: 0.70, darkroom: 0.74 }[style] ?? 1;
    p.end.gain.setValueAtTime(low, 0);
    p.end.gain.setValueAtTime(low, chorus - 0.02);
    p.end.gain.linearRampToValueAtTime(1, chorus);
    p.end.gain.setValueAtTime(1, restFrom);
    p.end.gain.linearRampToValueAtTime(low * 1.05, restFrom + 0.1);
    p.end.gain.setValueAtTime(low * 1.05, second - 0.02);
    p.end.gain.linearRampToValueAtTime(1, second);
    p.end.gain.setValueAtTime(1, end - 2.5);
    p.end.gain.linearRampToValueAtTime(0, end - 0.05);
}

/** The music for one of these previews, as an AudioBuffer exactly as long as its song. */
export function track(style) {
    const ctx = new OfflineAudioContext(2, Math.round(demos[style].duration * 44100), 44100);
    write(style, ctx);
    return ctx.startRendering();
}
