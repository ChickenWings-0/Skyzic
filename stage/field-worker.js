// Turns drawn letters into a distance field, away from the thread that draws frames.
//
// Output channels, as half floats:
//   R  signed distance to the letter edge, in texture widths (negative inside)
//   G  index of the word this pixel belongs to
//   B  position along that word, 0..1 in reading order
//   A  a smoothed copy of R, for rounded surfaces
// Blown-up letters only need two: R, and how far they bulge, see puff.js.

import { puff } from './puff.js';

const INF = 1e20;

// "fine": keep every digit. Mirrors show the steps between half floats.
export function buildField({ alpha, boxes, W, H, air = false, fine = false }) {
    const field = distanceField(alpha, W, H);
    if (air) {
        const bulge = puff(field, W, H), data = new Float32Array(W * H * 2);
        for (let i = 0; i < W * H; i++) {
            data[i * 2] = field[i] / W;
            data[i * 2 + 1] = bulge[i] / W;
        }
        return { pixels: fine ? data : toHalf(data) };
    }
    const soft = blur(field, W, H, Math.round(W / 170)), data = new Float32Array(W * H * 4);
    fillWordMap(data, boxes, W, H);
    for (let i = 0; i < W * H; i++) {
        data[i * 4] = field[i] / W;
        data[i * 4 + 3] = soft[i] / W;
    }
    return { pixels: toHalf(data) };
}

// Every pixel gets the nearest word in its row, so light and melt can spread past the letters.
function fillWordMap(data, boxes, W, H) {
    const rows = [];
    for (const b of boxes) {
        const row = rows.find(r => r.id === b.row);
        if (row) {
            row.words.push(b);
            row.top = Math.min(row.top, b.top);
            row.bottom = Math.max(row.bottom, b.bottom);
        } else {
            rows.push({ id: b.row, top: b.top, bottom: b.bottom, words: [b] });
        }
    }
    rows.forEach(r => r.words.sort((a, b) => a.x0 - b.x0));
    let ri = 0;
    for (let y = 0; y < H; y++) {
        while (ri < rows.length - 1 && y > (rows[ri].bottom + rows[ri + 1].top) / 2)
            ri++;
        const words = rows[ri].words;
        let wi = 0;
        for (let x = 0; x < W; x++) {
            while (wi < words.length - 1 && x > (words[wi].x1 + words[wi + 1].x0) / 2)
                wi++;
            const b = words[wi];
            const u = Math.min(1, Math.max(0, (x - b.x0) / (b.x1 - b.x0)));
            const o = (y * W + x) * 4;
            data[o + 1] = b.index;
            data[o + 2] = b.rtl ? 1 - u : u;
        }
    }
}

// Anti-aliased exact distance transform (Felzenszwalb & Huttenlocher, as used by TinySDF).
function distanceField(alpha, W, H) {
    const n = W * H;
    const outer = new Float64Array(n), inner = new Float64Array(n);
    for (let i = 0; i < n; i++) {
        const a = alpha[i] / 255;
        if (a === 0) {
            outer[i] = INF;
        } else if (a === 1) {
            inner[i] = INF;
        } else {
            const d = 0.5 - a;
            outer[i] = d > 0 ? d * d : 0;
            inner[i] = d < 0 ? d * d : 0;
        }
    }
    transform(outer, W, H);
    transform(inner, W, H);
    const out = new Float32Array(n);
    for (let i = 0; i < n; i++)
        out[i] = Math.sqrt(Math.min(outer[i], W * W)) - Math.sqrt(Math.min(inner[i], W * W));
    return out;
}

function transform(grid, W, H) {
    const m = Math.max(W, H);
    const f = new Float64Array(m), v = new Uint32Array(m), z = new Float64Array(m + 1);
    for (let x = 0; x < W; x++)
        line(grid, x, W, H, f, v, z);
    for (let y = 0; y < H; y++)
        line(grid, y * W, 1, W, f, v, z);
}

function line(grid, offset, stride, length, f, v, z) {
    v[0] = 0;
    z[0] = -INF;
    z[1] = INF;
    f[0] = grid[offset];
    for (let q = 1, k = 0; q < length; q++) {
        f[q] = grid[offset + q * stride];
        let s;
        do {
            const r = v[k];
            s = (f[q] - f[r] + q * q - r * r) / (q - r) / 2;
        } while (s <= z[k] && --k > -1);
        k++;
        v[k] = q;
        z[k] = s;
        z[k + 1] = INF;
    }
    for (let q = 0, k = 0; q < length; q++) {
        while (z[k + 1] < q)
            k++;
        const r = v[k];
        grid[offset + q * stride] = f[r] + (q - r) * (q - r);
    }
}

// Three quick box blurs, which together look like a smooth one.
function blur(src, W, H, r) {
    let a = Float32Array.from(src), b = new Float32Array(src.length);
    const k = 1 / (2 * r + 1);
    for (let pass = 0; pass < 3; pass++) {
        for (let y = 0; y < H; y++) {
            const o = y * W;
            let sum = a[o] * (r + 1);
            for (let x = 0; x < r; x++)
                sum += a[o + Math.min(W - 1, x)];
            for (let x = 0; x < W; x++) {
                sum += a[o + Math.min(W - 1, x + r)] - (x ? a[o + Math.max(0, x - r - 1)] : a[o]);
                b[o + x] = sum * k;
            }
        }
        for (let x = 0; x < W; x++) {
            let sum = b[x] * (r + 1);
            for (let y = 0; y < r; y++)
                sum += b[Math.min(H - 1, y) * W + x];
            for (let y = 0; y < H; y++) {
                sum += b[Math.min(H - 1, y + r) * W + x] - (y ? b[Math.max(0, y - r - 1) * W + x] : b[x]);
                a[y * W + x] = sum * k;
            }
        }
    }
    return a;
}

function toHalf(data) {
    const out = new Uint16Array(data.length);
    const f = new Float32Array(1), u = new Uint32Array(f.buffer);
    for (let i = 0; i < data.length; i++) {
        f[0] = data[i];
        const x = u[0], sign = x >>> 16 & 0x8000, e = (x >>> 23 & 255) - 112;
        if (e <= 0)
            out[i] = e < -10 ? sign : sign | ((x & 0x7fffff | 0x800000) >> 14 - e);
        else
            out[i] = e >= 31 ? sign | 0x7bff : sign | e << 10 | (x & 0x7fffff) >> 13;
    }
    return out;
}

if (typeof WorkerGlobalScope !== 'undefined' && globalThis instanceof WorkerGlobalScope) {
    postMessage({ hello: true });
    onmessage = ({ data }) => {
        const { pixels } = buildField(data);
        postMessage({ id: data.id, W: data.W, H: data.H, pixels }, [pixels.buffer]);
    };
}
