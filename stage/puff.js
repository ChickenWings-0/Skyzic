// How far a flat letter bulges when it's blown up. Air pushes equally everywhere and the edge is held,
// which is Poisson's equation; its square root is a round, balloon-like cross-section.
//
// Gives one number per pixel of the field: multiply it by the distance to the edge, take the root of twice
// that, and you have the height, in the same unit as the field. Solved at half size, which is plenty.
export function puff(field, W, H) {
    const w = W >> 1, h = H >> 1, n = w * h, d = new Float32Array(n), u = new Float32Array(n), inside = [];
    for (let y = 0; y < h; y++) {
        for (let x = 0; x < w; x++) {
            const o = y * 2 * W + x * 2;
            d[y * w + x] = (field[o] + field[o + 1] + field[o + W] + field[o + W + 1]) / 8;
        }
    }
    let widest = 1;
    for (let y = 1; y < h - 1; y++) {
        for (let x = 1; x < w - 1; x++) {
            const i = y * w + x;
            if (d[i] < 0) {
                inside.push(i);
                widest = Math.max(widest, -d[i]);
                u[i] = d[i] * d[i] * 0.5;
            }
        }
    }
    // Over-relaxation, with the step that suits the widest stroke.
    const list = Int32Array.from(inside), odd = list.filter(i => (i % w + (i / w | 0)) & 1), even = list.filter(i => !((i % w + (i / w | 0)) & 1)), k = 2 / (1 + Math.sin(Math.PI / (2.4 * widest + 2)));
    for (let turn = Math.min(160, Math.ceil(widest * 2.2 + 14)); turn > 0; turn--) {
        for (const set of [odd, even]) {
            for (let j = 0; j < set.length; j++) {
                const i = set[j];
                u[i] += k * ((u[i - 1] + u[i + 1] + u[i - w] + u[i + w] + 1) * 0.25 - u[i]);
            }
        }
    }
    // Store it as a share of the edge distance, which changes slowly, and spread it a little past the edge.
    let g = new Float32Array(n), mark = new Uint8Array(n);
    for (const i of list) {
        if (d[i] < -1.2) {
            g[i] = u[i] / -d[i];
            mark[i] = 1;
        }
    }
    for (let turn = 0; turn < 5; turn++) {
        const next = g.slice(), seen = mark.slice();
        for (let y = 1; y < h - 1; y++) {
            for (let x = 1; x < w - 1; x++) {
                const i = y * w + x;
                if (mark[i])
                    continue;
                let sum = 0, count = 0;
                for (const j of [i - 1, i + 1, i - w, i + w, i - w - 1, i - w + 1, i + w - 1, i + w + 1]) {
                    if (mark[j]) {
                        sum += g[j];
                        count++;
                    }
                }
                if (count) {
                    next[i] = sum / count;
                    seen[i] = 1;
                }
            }
        }
        g = next;
        mark = seen;
    }
    // Back to full size. Heights were measured in half-size pixels. Deep inside, the smooth solution itself
    // is taken, so the middle line of a stroke leaves no crease; near the edge its share of the distance.
    const out = new Float32Array(W * H), full = new Float32Array(W * H);
    for (let y = 0; y < H; y++) {
        const v = Math.min(h - 1.001, Math.max(0, y / 2 - 0.25)), j = v | 0, b = v - j;
        for (let x = 0; x < W; x++) {
            const s = Math.min(w - 1.001, Math.max(0, x / 2 - 0.25)), i = s | 0, a = s - i, o = j * w + i;
            out[y * W + x] = 2 * ((g[o] * (1 - a) + g[o + 1] * a) * (1 - b) + (g[o + w] * (1 - a) + g[o + w + 1] * a) * b);
            full[y * W + x] = 4 * ((u[o] * (1 - a) + u[o + 1] * a) * (1 - b) + (u[o + w] * (1 - a) + u[o + w + 1] * a) * b);
        }
    }
    const even_ = smooth(smooth(full, W, H), W, H);
    for (let i = 0; i < out.length; i++) {
        const deep = -field[i];
        if (deep > 4) {
            const k = Math.min(1, (deep - 4) / 6);
            out[i] += (even_[i] / deep - out[i]) * k;
        }
    }
    return out;
}

function smooth(src, W, H) {
    const mid = new Float32Array(src.length), out = new Float32Array(src.length);
    for (let i = 2; i < src.length - 2; i++)
        mid[i] = (src[i - 2] + src[i + 2]) * 0.0625 + (src[i - 1] + src[i + 1]) * 0.25 + src[i] * 0.375;
    for (let i = 2 * W; i < src.length - 2 * W; i++)
        out[i] = (mid[i - 2 * W] + mid[i + 2 * W]) * 0.0625 + (mid[i - W] + mid[i + W]) * 0.25 + mid[i] * 0.375;
    return out;
}
