// Small sums that several looks share.

export const clamp = (x, a = 0, b = 1) => Math.min(b, Math.max(a, x));
export const mix = (a, b, k) => a + (b - a) * k;
export const fract = x => x - Math.floor(x);
export const ease = x => x * x * (3 - 2 * x);
// Fast at first, then slower and slower.
export const out3 = x => 1 - (1 - clamp(x)) ** 3;

export const sub = (a, b) => a.map((v, i) => v - b[i]);
export const dot = (a, b) => a.reduce((s, v, i) => s + v * b[i], 0);
export const cross = (a, b) => [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
export const unit = a => {
    const l = Math.hypot(...a);
    return a.map(v => v / l);
};

// Looks random, but the same number always gives the same answer, from 0 to 1.
export const hash = n => fract(Math.sin(n * 127.1 + 311.7) * 43758.5453);

// An endless row of random numbers. The same seed always gives the same row.
export const dice = seed => () => {
    seed = seed + 0x6D2B79F5 | 0;
    let t = Math.imul(seed ^ seed >>> 15, 1 | seed);
    t = t + Math.imul(t ^ t >>> 7, 61 | t) ^ t;
    return ((t ^ t >>> 14) >>> 0) / 4294967296;
};
