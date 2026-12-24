// Draws a lyric line and hands it to the worker to become a distance field.

import { buildField } from './field-worker.js';

const WIDTH = 1536;
const MAX_HEIGHT = 900;
const PAD = 72;
const BASE = 300;
const RTL = /[\u0590-\u08ff\ufb1d-\ufdff\ufe70-\ufefc]/u;
// Written without spaces between words.
const UNSPACED = /[\u3040-\u30ff\u3400-\u9fff\uf900-\ufaff]/u;
const JOINED = /[\u0590-\u109f\u1780-\u17ff\ufb1d-\ufdff\ufe70-\ufefc]/u;

const canvas = document.createElement('canvas');
const ctx = canvas.getContext('2d', { willReadFrequently: true });

let worker = null;
let serial = 0;
const waiting = new Map();
try {
    worker = new Worker(new URL('field-worker.js', import.meta.url), { type: 'module' });
    worker.onmessage = ({ data }) => {
        waiting.get(data.id)?.(data);
        waiting.delete(data.id);
    };
    worker.onerror = () => {
        worker = null;
    };
} catch {
    worker = null;
}

const fontString = (font, px) => `${font.style ?? 'normal'} ${font.weight ?? 400} ${px}px "${font.family}", "Noto Sans", sans-serif`;

function measureRow(row, font, tracking) {
    ctx.font = fontString(font, BASE);
    const words = row.map(w => {
        const text = font.upper ? w.text.toUpperCase() : w.text;
        // Scripts whose letters join up can't be spaced out.
        const spaced = tracking && !JOINED.test(text);
        const glyphs = spaced ? [...text].map(ch => ({ ch, w: ctx.measureText(ch).width })) : null;
        const width = spaced
            ? glyphs.reduce((a, g) => a + g.w + tracking * BASE, -tracking * BASE)
            : ctx.measureText(text).width;
        return { text, glyphs, width: Math.max(width, 1) };
    });
    const m = ctx.measureText(words.map(w => w.text).join(' '));
    const wide = BASE * (font.space ?? 0.26) + tracking * BASE;
    const rtl = RTL.test(words.map(w => w.text).join(''));
    // The gap that follows each word.
    words.forEach((w, i) => {
        const next = words[i + 1];
        w.gap = !next ? 0 : UNSPACED.test([...w.text].at(-1)) && UNSPACED.test([...next.text][0]) ? BASE * 0.03 : wide;
    });
    return {
        words, rtl,
        width: words.reduce((a, w) => a + w.width + w.gap, 0),
        ascent: Math.max(1, m.actualBoundingBoxAscent),
        descent: Math.max(0, m.actualBoundingBoxDescent),
    };
}

function draw(line, font) {
    const tracking = line.tracking ?? 0;
    const rows = line.rows.map(r => measureRow(r, font, tracking));
    const widest = Math.max(...rows.map(r => r.width));
    rows.forEach((r, i) => {
        r.k = line.justify ? Math.min(widest / r.width, 2.6) : line.sizes?.[i] ?? 1;
    });
    const full = Math.max(...rows.map(r => r.width * r.k));
    const gap = (line.title ? 0.42 : font.gap ?? 0.1) * BASE;
    const tall = rows.reduce((a, r) => a + (r.ascent + r.descent) * r.k, 0) + gap * (rows.length - 1);
    const s = Math.min((WIDTH - 2 * PAD) / full, (MAX_HEIGHT - 2 * PAD) / tall);
    const W = Math.ceil(full * s + 2 * PAD);
    const H = Math.ceil(tall * s + 2 * PAD);

    canvas.width = W;
    canvas.height = H;
    ctx.fillStyle = '#fff';
    ctx.textBaseline = 'alphabetic';
    const boxes = [];
    let y = PAD, index = 0;
    rows.forEach((r, row) => {
        const k = r.k * s, top = y;
        y += r.ascent * k;
        ctx.font = fontString(font, BASE * k);
        let x = PAD + (full - r.width * r.k) * s * 0.5;
        const first = index;
        const order = r.rtl ? r.words.map((_, i) => r.words.length - 1 - i) : r.words.map((_, i) => i);
        order.forEach((i, n) => {
            const w = r.words[i], ww = w.width * k;
            if (w.glyphs) {
                let gx = x;
                for (const g of w.glyphs) {
                    ctx.fillText(g.ch, gx, y);
                    gx += (g.w + tracking * BASE) * k;
                }
            } else {
                ctx.fillText(w.text, x, y);
            }
            boxes.push({ x0: x, x1: x + ww, top, bottom: y + r.descent * k, row, index: first + i, rtl: r.rtl });
            x += ww + (r.rtl ? r.words[order[n + 1]]?.gap ?? 0 : w.gap) * k;
        });
        index += r.words.length;
        y += r.descent * k + gap * s;
    });

    const rgba = ctx.getImageData(0, 0, W, H).data;
    const alpha = new Uint8Array(W * H);
    for (let i = 0; i < alpha.length; i++)
        alpha[i] = rgba[i * 4 + 3];
    return { alpha, boxes, W, H };
}

function upload(gl, line, { W, H, pixels }) {
    const tex = gl.createTexture();
    gl.bindTexture(gl.TEXTURE_2D, tex);
    gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA16F, W, H, 0, gl.RGBA, gl.HALF_FLOAT, pixels);
    for (const [k, v] of [
        [gl.TEXTURE_MIN_FILTER, gl.LINEAR], [gl.TEXTURE_MAG_FILTER, gl.LINEAR],
        [gl.TEXTURE_WRAP_S, gl.CLAMP_TO_EDGE], [gl.TEXTURE_WRAP_T, gl.CLAMP_TO_EDGE],
    ])
        gl.texParameteri(gl.TEXTURE_2D, k, v);
    let w = line.width * W / (W - 2 * PAD);
    let h = w * H / W;
    let ink = h * (H - 2 * PAD) / H;
    if (line.maxHeight && ink > line.maxHeight) {
        w *= line.maxHeight / ink;
        h *= line.maxHeight / ink;
        ink = line.maxHeight;
    }
    // Letter size compared with the largest lettering used on Stage.
    const longest = Math.max(...line.rows.map(r => r.reduce((a, x) => a + [...x.text].length + 1, -1)));
    const size = Math.min(1, Math.max(0.25, w * (W - 2 * PAD) / W / longest / 0.2));
    return { tex, w, h, ink, size };
}

export function buildLine(gl, line, font) {
    const job = draw(line, font);
    return upload(gl, line, { ...job, pixels: buildField(job) });
}

export async function buildLineAsync(gl, line, font) {
    const job = draw(line, font);
    if (!worker)
        return upload(gl, line, { ...job, pixels: buildField(job) });
    const id = ++serial;
    const done = new Promise(resolve => waiting.set(id, resolve));
    worker.postMessage({ id, ...job }, [job.alpha.buffer]);
    return upload(gl, line, await done);
}
