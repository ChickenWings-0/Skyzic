// Listens to raw sound and reports what the visuals need: bass, mids, highs, beat and tempo.
// Feed it mono samples in any chunk size; it produces one reading every 1/60 s of sound.

const SIZE = 2048;
export const RATE = 60;
const HISTORY = RATE * 10;

const BANDS = { bass: [32, 150], mid: [250, 2200], high: [4000, 12000] };

export class Analyzer {
    constructor(sampleRate = 48000) {
        this.sampleRate = sampleRate;
        this.hop = Math.round(sampleRate / RATE);
        this.ring = new Float32Array(SIZE);
        this.pos = 0;
        this.pending = 0;
        this.window = Float32Array.from({ length: SIZE }, (_, i) => 0.5 - 0.5 * Math.cos(2 * Math.PI * i / SIZE));
        this.re = new Float32Array(SIZE);
        this.im = new Float32Array(SIZE);
        this.cos = Float32Array.from({ length: SIZE / 2 }, (_, i) => Math.cos(2 * Math.PI * i / SIZE));
        this.sin = Float32Array.from({ length: SIZE / 2 }, (_, i) => Math.sin(2 * Math.PI * i / SIZE));
        const bits = Math.log2(SIZE);
        this.reverse = Uint16Array.from({ length: SIZE }, (_, i) => {
            let r = 0;
            for (let b = 0; b < bits; b++)
                r |= (i >> b & 1) << (bits - 1 - b);
            return r;
        });
        this.before = new Float32Array(SIZE / 2);
        this.peak = { bass: 1e-4, mid: 1e-4, high: 1e-4, level: 1e-4 };
        this.now = { bass: 0, mid: 0, high: 0, level: 0 };
        this.tempo = new Tempo();
        this.reading = { bass: 0, mid: 0, high: 0, level: 0, beat: 0, bpm: 0, phase: 0, loud: 0 };
    }

    push(samples, onReading) {
        for (let i = 0; i < samples.length; i++) {
            this.ring[this.pos] = samples[i];
            this.pos = (this.pos + 1) % SIZE;
            if (++this.pending === this.hop) {
                this.pending = 0;
                onReading?.(this.#read());
            }
        }
        return this.reading;
    }

    #read() {
        const { re, im } = this;
        let sum = 0;
        for (let i = 0; i < SIZE; i++) {
            const v = this.ring[(this.pos + i) % SIZE];
            const j = this.reverse[i];
            re[j] = v * this.window[i];
            im[j] = 0;
            if (i >= SIZE - this.hop * 2)
                sum += v * v;
        }
        for (let len = 2; len <= SIZE; len <<= 1) {
            const half = len >> 1, step = SIZE / len;
            for (let s = 0; s < SIZE; s += len) {
                for (let k = 0; k < half; k++) {
                    const c = this.cos[k * step], n = this.sin[k * step];
                    const a = s + k, b = a + half;
                    const xr = re[b] * c + im[b] * n, xi = im[b] * c - re[b] * n;
                    re[b] = re[a] - xr;
                    im[b] = im[a] - xi;
                    re[a] += xr;
                    im[a] += xi;
                }
            }
        }

        const hz = this.sampleRate / SIZE;
        const power = { bass: 0, mid: 0, high: 0 };
        let low = 0, rest = 0;
        for (let i = 1; i < SIZE / 2; i++) {
            const f = i * hz;
            if (f > 12000)
                break;
            const mag = Math.hypot(re[i], im[i]) / (SIZE / 4);
            const log = Math.log1p(mag * 900);
            const rise = log - this.before[i];
            if (rise > 0) {
                if (f < 180)
                    low += rise;
                else
                    rest += rise * (f < 3000 ? 1 : 0.5);
            }
            this.before[i] = log;
            for (const [name, [lo, hi]] of Object.entries(BANDS)) {
                if (f >= lo && f < hi)
                    power[name] += mag * mag;
            }
        }

        const rms = Math.sqrt(sum / (this.hop * 2));
        const silent = rms < 1e-4;
        const raw = { bass: Math.sqrt(power.bass), mid: Math.sqrt(power.mid), high: Math.sqrt(power.high), level: rms };
        for (const k of Object.keys(raw)) {
            // Follow the song's own loudness, so quiet masters move as much as loud ones.
            this.peak[k] = Math.max(raw[k], this.peak[k] * 0.9988, 2e-4);
            const v = silent ? 0 : Math.min(1, raw[k] / this.peak[k]);
            const now = this.now[k];
            this.now[k] = v > now ? now + (v - now) * 0.65 : now + (v - now) * (k === 'high' ? 0.20 : 0.11);
        }
        this.tempo.push(silent ? 0 : low, silent ? 0 : rest);
        Object.assign(this.reading, this.now, {
            beat: this.tempo.beat, bpm: this.tempo.bpm, phase: this.tempo.phase, loud: rms,
        });
        return this.reading;
    }
}

// Finds the tempo by checking which beat spacing best lines up with where the sound jumps.
export class Tempo {
    constructor() {
        this.env = new Float32Array(HISTORY);
        this.count = 0;
        this.mean = 0;
        this.restMean = 0;
        this.top = 0;
        this.beat = 0;
        this.bpm = 0;
        this.phase = 0;
        this.votes = [];
        this.lastHit = -1e9;
    }

    // low: how much the bass just jumped. rest: the same for everything above it.
    push(low, rest) {
        const thump = Math.max(0, low - this.mean * 1.35);
        const other = Math.max(0, rest - this.restMean * 1.35);
        this.mean += (low - this.mean) * 0.04;
        this.restMean += (rest - this.restMean) * 0.04;
        // The bass drum leads, and the rest keeps songs without one on the beat.
        this.env[this.count % HISTORY] = thump + 0.02 * other;
        this.count++;

        // A beat has to stand up to the biggest recent ones, so small taps don't count.
        this.top = Math.max(thump, this.top * 0.996);
        const strong = thump > this.top * 0.45 && thump > this.mean * 0.9 + 0.35 && this.count - this.lastHit > RATE * 0.22;
        if (strong) {
            this.lastHit = this.count;
            this.beat = 1;
        } else {
            this.beat *= 0.89;
        }
        if (this.bpm)
            this.phase = (this.phase + this.bpm / 60 / RATE) % 1;
        if (this.count >= RATE * 4 && this.count % (RATE / 2) === 0)
            this.#estimate();
    }

    #estimate() {
        const n = Math.min(this.count, HISTORY);
        const env = new Float32Array(n);
        let mean = 0;
        for (let i = 0; i < n; i++)
            mean += env[i] = this.env[(this.count - n + i) % HISTORY];
        mean /= n;
        if (mean < 1e-3)
            return;
        // Slight blur, so hits that fall between two readings still count.
        const e = env.map((v, i) => 0.25 * (env[i - 1] ?? 0) + 0.5 * v + 0.25 * (env[i + 1] ?? 0) - mean);
        const maxLag = Math.min(n - 1, Math.ceil(RATE * 60 / 55 * 4) + 2);
        const ac = new Float32Array(maxLag + 1);
        for (let lag = 0; lag <= maxLag; lag++) {
            let s = 0;
            for (let i = lag; i < n; i++)
                s += e[i] * e[i - lag];
            ac[lag] = s / (n - lag);
        }
        if (ac[0] <= 0)
            return;
        const at = x => {
            const i = Math.floor(x);
            return i + 1 > maxLag ? 0 : ac[i] + (ac[i + 1] - ac[i]) * (x - i);
        };
        let best = 0, bestScore = 0;
        for (let bpm = 60; bpm <= 190; bpm += 0.25) {
            const lag = RATE * 60 / bpm;
            const fit = at(lag) + 0.7 * at(lag * 2) + 0.5 * at(lag * 3) + 0.5 * at(lag * 4);
            // People tap along nearest to about 115.
            const prior = Math.exp(-0.5 * (Math.log2(bpm / 115) / 0.75) ** 2);
            if (fit * prior > bestScore) {
                bestScore = fit * prior;
                best = bpm;
            }
        }
        if (!best || bestScore < ac[0] * 0.10)
            return;
        this.votes.push(best);
        if (this.votes.length > 9)
            this.votes.shift();
        const sorted = [...this.votes].sort((a, b) => a - b);
        this.bpm = sorted[sorted.length >> 1];

        // Where in the beat are we right now?
        const lag = RATE * 60 / this.bpm;
        let top = -Infinity, offset = 0;
        for (let p = 0; p < 24; p++) {
            let s = 0;
            for (let x = n - 1 - p / 24 * lag; x > 0; x -= lag)
                s += e[Math.round(x)] ?? 0;
            if (s > top) {
                top = s;
                offset = p / 24;
            }
        }
        const drift = ((offset - this.phase + 1.5) % 1) - 0.5;
        this.phase = (this.phase + (Math.abs(drift) > 0.25 ? drift : drift * 0.35) + 1) % 1;
    }
}
