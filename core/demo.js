// Made-up songs for previews and tests. None of these words come from a real song.

const line = (start, words, extra = {}) => {
    let at = start;
    const timed = words.map(([text, len, wait = 0]) => {
        const w = { text, start: at, end: at + len };
        at += len + wait;
        return w;
    });
    return { text: timed.map(w => w.text).join(' '), start, end: at, words: timed, exact: true, ...extra };
};

export const demos = {
    afterglow: {
        title: 'Sodium', artist: 'Skyzic Demo', duration: 31, bpm: 84,
        lines: [
            line(5.2, [['window', 0.45], ['down', 0.6, 0.2]]),
            line(7.1, [['your', 0.25], ['name', 0.4], ['in', 0.2], ['sodium', 0.9, 0.3]]),
            line(9.6, [['say', 0.3], ['it', 0.25], ['like', 0.35], ['heat', 1.0, 0.8]]),
            line(12.9, [['burn', 1.1, 0.2], ['it', 0.3], ['slow', 2.0, 0.2]], { chorus: true }),
            line(16.9, [['let', 0.3], ['the', 0.2], ['whole', 0.4], ['street', 0.5], ['know', 1.0, 0.3]], { chorus: true }),
            line(23.4, [['slower', 2.9]]),
        ],
    },
    chrome: {
        title: 'Heavy Water', artist: 'Skyzic Demo', duration: 29, bpm: 140,
        lines: [
            line(5.0, [['pour', 0.4], ['me', 0.5, 0.3]]),
            line(6.6, [['heavy', 0.5], ['water', 0.8, 0.3]]),
            line(8.6, [['no', 0.25], ['hands', 0.5], ['no', 0.25], ['brakes', 0.7, 0.7]]),
            line(11.4, [['run', 0.9, 0.2], ['it', 0.3], ['molten', 1.6, 0.3]], { chorus: true }),
            line(14.8, [['mirror', 0.6], ['on', 0.3], ['mirror', 1.2, 0.3]], { chorus: true }),
            line(21.6, [['molten', 2.4]]),
        ],
    },
    eclipse: {
        title: 'Long Orbit', artist: 'Skyzic Demo', duration: 32, bpm: 62,
        lines: [
            line(5.2, [['closer', 0.8], ['than', 0.4], ['gravity', 1.0, 0.2]]),
            line(8.0, [['the', 0.3], ['dark', 0.6], ['leans', 0.8], ['in', 0.5, 0.2]]),
            line(10.8, [['nobody', 0.9], ['moves', 1.0, 0.9]]),
            line(14.4, [['pull', 1.3, 0.1], ['me', 0.5], ['under', 1.8, 0.3]], { chorus: true }),
            line(18.8, [['fall', 0.9], ['a', 0.3], ['little', 0.7], ['longer', 1.4, 0.2]], { chorus: true }),
            line(25.0, [['under', 2.6]]),
        ],
    },
    pulse: { title: 'No Words', artist: 'Skyzic Demo', duration: 46, bpm: 104, art: 'art/demo.jpg', lines: [], breaks: [[6.2, 8.1], [16.8, 18.5], [24.6, 26.5], [35.2, 36.9]] },
};

// Where the beat starts over: at the beginning, at the chorus, and after every break.
export const demoAnchors = demo => [0, ...[demo.lines.find(l => l.chorus)?.start].filter(Boolean), ...(demo.breaks ?? []).map(([, b]) => b)];

// Stand-in sound levels, so the demos move without any music playing.
export function demoLevels(demo, t) {
    const beatLength = 60 / demo.bpm * (demo.bpm > 120 ? 2 : 1);
    const phase = (t - demoAnchors(demo).findLast(a => a <= Math.max(t, 0))) / beatLength % 1;
    const chorus = demo.lines.find(l => l.chorus)?.start ?? 0;
    const quiet = t < 3 ? 0.3 : t < chorus - 0.7 ? 0.55 : t < chorus ? 0 : demo.breaks?.some(([a, b]) => t >= a && t < b) ? 0.22 : 1;
    const beat = Math.exp(-phase * 5) * quiet;
    const wave = (f, p) => 0.5 + 0.5 * Math.sin(t * f + p);
    return {
        beat, bass: Math.min(1, 0.2 * quiet + 0.75 * beat),
        mid: quiet * (0.3 + 0.4 * wave(2.1, 1)), high: quiet * (0.2 + 0.5 * wave(5.3, 2) * wave(1.7, 0)),
        level: quiet * (0.45 + 0.3 * beat + 0.15 * wave(1.1, 0)),
    };
}
