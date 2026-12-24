// Picks three colors out of album art: key (light), accent (vivid), deep (a second, darker tone).
// Input is RGB or RGBA bytes. Output is linear light, which is what the shaders work in.

const lin = c => c <= 0.04045 ? c / 12.92 : ((c + 0.055) / 1.055) ** 2.4;

export function toHsv(r, g, b) {
    const max = Math.max(r, g, b), d = max - Math.min(r, g, b);
    let h = 0;
    if (d > 0)
        h = max === r ? ((g - b) / d + 6) % 6 : max === g ? (b - r) / d + 2 : (r - g) / d + 4;
    return [h / 6, max ? d / max : 0, max];
}

export function fromHsv(h, s, v) {
    const f = n => {
        const k = (n + h * 6) % 6;
        return v - v * s * Math.max(0, Math.min(k, 4 - k, 1));
    };
    return [f(5), f(3), f(1)];
}

const hueGap = (a, b) => Math.min(Math.abs(a - b), 1 - Math.abs(a - b));
const linear = hsv => fromHsv(...hsv).map(lin);

export function paletteFromPixels(bytes, channels = 4, stride = 0, width = 0) {
    const bins = Array.from({ length: 24 }, () => ({ weight: 0, x: 0, y: 0, s: 0, v: 0 }));
    let color = 0, light = 0, count = 0;
    const visit = i => {
        const r = bytes[i] / 255, g = bytes[i + 1] / 255, b = bytes[i + 2] / 255;
        const [h, s, v] = toHsv(r, g, b);
        const w = s * s * v;
        const bin = bins[Math.floor(h * 24) % 24];
        bin.weight += w;
        bin.x += Math.cos(h * 2 * Math.PI) * w;
        bin.y += Math.sin(h * 2 * Math.PI) * w;
        bin.s += s * w;
        bin.v += v * w;
        color += w;
        light += v;
        count++;
    };
    if (stride && width) {
        for (let row = 0; row * stride + width * channels <= bytes.length; row++) {
            for (let x = 0; x < width; x++)
                visit(row * stride + x * channels);
        }
    } else {
        for (let i = 0; i + 2 < bytes.length; i += channels)
            visit(i);
    }
    if (!count)
        return null;
    return choose(bins, color / count, light / count);
}

function choose(bins, color, light) {
    // Black-and-white covers get silver light with a trace of cool shadow.
    if (color < 0.012) {
        return {
            key: linear([0.09, 0.06, 1]), accent: linear([0.60, 0.16, 0.72]), deep: linear([0.62, 0.25, 0.32]),
            light, mono: true,
        };
    }
    const tones = bins.map((b, i) => {
        const near = b.weight + 0.5 * (bins[(i + 1) % 24].weight + bins[(i + 23) % 24].weight);
        return {
            near,
            h: b.weight ? (Math.atan2(b.y, b.x) / (2 * Math.PI) + 1) % 1 : i / 24,
            s: b.weight ? b.s / b.weight : 0,
            v: b.weight ? b.v / b.weight : 0,
            weight: b.weight,
        };
    }).filter(t => t.weight > 0).sort((a, b) => b.near - a.near);
    const first = tones[0];
    const second = tones.find(t => hueGap(t.h, first.h) > 0.11 && t.near > first.near * 0.10);
    const warm = hueGap(first.h, 0.08) < 0.25;
    const h2 = second?.h ?? (first.h + (warm ? 0.955 : 0.06)) % 1;
    return {
        key: linear([first.h, Math.min(0.42, first.s * 0.45), 1]),
        accent: linear([first.h, Math.max(0.72, Math.min(0.97, first.s * 1.15)), Math.max(0.85, first.v)]),
        deep: linear([h2, Math.max(0.65, Math.min(0.95, (second?.s ?? first.s) * 1.1)), second ? 0.85 : 0.55]),
        light, mono: false,
    };
}

// A stable palette for songs with no cover.
export function paletteFromSeed(seed) {
    const h = (seed % 997) / 997;
    return {
        key: linear([h, 0.3, 1]), accent: linear([h, 0.9, 1]), deep: linear([(h + 0.08) % 1, 0.85, 0.6]),
        light: 0.5, mono: false,
    };
}

export function seedOf(text) {
    let h = 2166136261;
    for (const ch of text ?? '')
        h = Math.imul(h ^ ch.codePointAt(0), 16777619);
    return h >>> 0;
}
