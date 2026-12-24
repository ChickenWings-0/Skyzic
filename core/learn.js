// Remembers where a song is loud and quiet, so the next time it plays the words are sized to match.

const PER_SECOND = 2, LONGEST = 1200;

export class Learner {
    constructor() {
        this.energy = [];
        this.beats = this.count = this.bpm = 0;
    }

    // A reading from the analyzer, and where in the song it was heard.
    add(position, { bass, level, beat, bpm }) {
        const slot = Math.floor(position * PER_SECOND);
        if (!(slot >= 0 && slot < LONGEST * PER_SECOND))
            return;
        this.energy[slot] = Math.max(this.energy[slot] ?? 0, 0.6 * level + 0.4 * bass);
        this.beats += beat;
        this.count++;
        this.bpm = bpm || this.bpm;
    }

    // Null until most of the song has been heard.
    profile(duration) {
        const { energy: heard } = this;
        if (!duration || heard.filter(v => v !== undefined).length < duration * PER_SECOND * 0.6)
            return null;
        const raw = Array.from({ length: Math.ceil(duration * PER_SECOND) }, (_, i) => heard[i] ?? null);
        const sorted = raw.filter(v => v !== null).sort((a, b) => a - b);
        const lo = sorted[Math.floor(sorted.length * 0.05)], hi = sorted[Math.floor(sorted.length * 0.95)];
        const energy = raw.map((_, i) => {
            const near = raw.slice(Math.max(0, i - 3), i + 4).filter(x => x !== null);
            const mean = near.length ? near.reduce((a, b) => a + b, 0) / near.length : (lo + hi) / 2;
            return +Math.min(1, Math.max(0, (mean - lo) / (hi - lo || 1))).toFixed(2);
        });
        return { energy, bpm: Math.round(this.bpm), punch: +(this.beats / this.count * 4).toFixed(2) };
    }
}
