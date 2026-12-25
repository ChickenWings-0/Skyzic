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
    riot: {
        breaks: [[18.4, 20.8]], title: 'All Teeth', artist: 'Skyzic Demo', duration: 27, bpm: 150, art: 'art/teeth.jpg',
        lines: [
            line(4.8, [['no', 0.2], ['sleep', 0.4], ['no', 0.2], ['signal', 0.6, 0.2]]),
            line(6.4, [['all', 0.25], ['teeth', 0.55], ['no', 0.2], ['smile', 0.6]]),
            line(8.0, [['run', 0.22], ['it', 0.18], ['back', 0.4], ['till', 0.2], ['it', 0.2], ['bleeds', 0.8, 0.6]]),
            line(11.2, [['louder', 0.4], ['than', 0.2], ['the', 0.2], ['sirens', 0.8]], { chorus: true }),
            line(12.8, [['louder', 0.4], ['than', 0.2], ['your', 0.2], ['heart', 0.8]], { chorus: true }),
            line(14.4, [['bite', 0.4], ['the', 0.2], ['hand', 0.4], ['bite', 0.4], ['the', 0.2], ['moon', 0.9, 0.4]], { chorus: true }),
            line(20.8, [['louder', 2.0]]),
        ],
    },
    encore: {
        breaks: [[21.6, 24.4]], title: 'Ten Thousand', artist: 'Skyzic Demo', duration: 32, bpm: 128, art: 'art/thousand.jpg',
        lines: [
            line(5.0, [['ten', 0.35], ['thousand', 0.6], ['strangers', 0.8, 0.2]]),
            line(7.5, [['one', 0.4], ['heartbeat', 1.0, 0.4]]),
            line(9.6, [['wait', 0.4], ['for', 0.3], ['it', 1.1, 1.4]]),
            line(13.1, [['everybody', 0.9], ['lift', 0.8, 0.2]], { chorus: true }),
            line(15.0, [['sing', 0.35], ['it', 0.25], ['till', 0.25], ['the', 0.2], ['lights', 0.4], ['give', 0.3], ['out', 0.7, 0.2]], { chorus: true }),
            line(17.8, [['one', 0.45], ['more', 0.45], ['time', 1.0, 0.4]], { chorus: true }),
            line(24.4, [['one', 0.5], ['heartbeat', 2.2]]),
        ],
    },
    overdrive: {
        breaks: [[20.4, 22.2]], title: 'Every Light Green', artist: 'Skyzic Demo', duration: 30, bpm: 130, art: 'art/green-light.jpg',
        lines: [
            line(4.6, [['two', 0.3], ['a.m.', 0.55, 0.25]]),
            line(6.3, [['empty', 0.4], ['lanes', 0.7, 0.2]]),
            line(8.0, [['every', 0.35], ['light', 0.4], ['goes', 0.3], ['green', 0.9, 0.7]]),
            line(11.08, [['outrun', 0.7, 0.1], ['the', 0.2], ['morning', 1.1, 0.2]], { chorus: true }),
            line(14.0, [['chase', 0.45], ['the', 0.2], ['red', 0.4], ['line', 0.45], ['down', 1.0, 0.3]], { chorus: true }),
            line(17.4, [['outrun', 0.7, 0.1], ['the', 0.2], ['morning', 1.1, 0.2]], { chorus: true }),
            line(22.2, [['outrun', 2.4]]),
        ],
    },
    darkroom: {
        breaks: [[23.4, 26.6]], title: "Don't Turn the Light On", artist: 'Skyzic Demo', duration: 34, bpm: 76, art: 'art/moon.jpg',
        lines: [
            line(7.2, [['I', 0.3], ['kept', 0.5], ['your', 0.35], ['photograph', 1.1, 0.3]]),
            line(10.0, [['under', 0.5], ['the', 0.2], ['water', 0.9, 0.3]]),
            line(12.2, [["you're", 0.35], ['coming', 0.5], ['back', 1.0, 0.5]]),
            line(15.0, [["don't", 0.45], ['turn', 0.45], ['the', 0.25], ['light', 0.6], ['on', 1.0, 0.2]], { chorus: true }),
            line(18.4, [["I'm", 0.35], ['not', 0.5], ['done', 0.7], ['with', 0.35], ['you', 1.3, 0.3]], { chorus: true }),
            line(26.6, [['not', 0.8], ['yet', 2.2]]),
        ],
    },
    helium: {
        breaks: [[18.6, 20.7]], title: 'Lighter Than Air', artist: 'Skyzic Demo', duration: 28, bpm: 118, art: 'art/air.jpg',
        lines: [
            line(4.6, [['shoes', 0.4], ['off', 0.5, 0.2]]),
            line(6.1, [['on', 0.2], ['the', 0.2], ['ceiling', 0.8, 0.2]]),
            line(7.7, [['hold', 0.35], ['on', 0.3], ['to', 0.2], ['the', 0.2], ['string', 0.8, 0.8]]),
            line(10.7, [['up', 0.45], ['up', 0.45], ['up', 0.7, 0.2]], { chorus: true }),
            line(12.7, [['higher', 0.6], ['than', 0.25], ['the', 0.2], ['party', 0.8, 0.2]], { chorus: true }),
            line(14.9, [['we', 0.25], ["don't", 0.35], ['come', 0.35], ['down', 1.1, 0.6]], { chorus: true }),
            line(20.7, [['up', 2.2]]),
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
