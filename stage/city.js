// A long wet street at night: real buildings with rooms you can see into, balconies, pipes, cables,
// and signs that carry the song's own words. It's built once per song and then only driven through.

import { program, solidTarget, sized, openSolid, closeSolid, stamps, apply } from './gl.js';
import { drawSigns, lightOf, place, SHEET } from './signs.js';
import { dice } from './math.js';

// The street repeats after this many steps. Lamps stand 21 apart, so it has to be a multiple of that.
export const LONG = 420;
const EDGE = 4.25, TOP = 16, FINE = 4;          // where the buildings start, how high light is kept, spots of light per step
const WALL = 0, PLAIN = 1, SIGN = 2, SHOP = 3, SCREEN = 4;

const patch = (x, y, w, h) => [x / SHEET[0], y / SHEET[1], w / SHEET[0], h / SHEET[1]];

// Everything on the street is a box: [middle, what it's made of], [half size, a number of its own], and eight numbers its surface uses.
function build(random, glow) {
    const big = [], small = [], lamps = [];
    const pick = list => list[Math.floor(random() * list.length)], between = (a, b) => a + (b - a) * random();
    // out: how far from the wall towards the road, as a range. z: along the street. y: up.
    const box = (list, side, [z0, z1], [y0, y1], [out0, out1], kind, p = [0, 0, 0, 0], q = [0, 0, 0, 0]) => list.push([
        side * (EDGE - (out0 + out1) / 2), (y0 + y1) / 2, (z0 + z1) / 2, kind,
        (out1 - out0) / 2, (y1 - y0) / 2, (z1 - z0) / 2, random(), ...p, ...q]);
    const bit = (side, z, y, out, shade = 0.12, pattern = 0, lean = [0, 0], tone = [0, 0, 0, 0]) => box(small, side, z, y, out, PLAIN, [shade, pattern, ...lean], tone);
    const shine = (side, z, y, out, tone, power) => lamps.push([side, z, y, out, ...tone.map(v => v * power)]);
    let turn = Math.floor(random() * 16);
    const next = () => turn += 1 + Math.floor(random() * 4);
    const sign = (side, z, y, out, kind, n = next(), bright = between(1.2, 2.0)) => {
        const [sx, sy, sw, sh] = place(kind, n), tone = glow(kind, n);
        box(big, side, z, y, out, SIGN, patch(sx + 3, sy + 3, sw - 6, sh - 6), [bright, random() < 0.1 ? 1 : 0, kind === 'neon' ? 1 : 0, random()]);
        const tall = y[1] - y[0], parts = Math.max(1, Math.round(tall / 0.6)), wide = Math.max(out[1] - out[0], z[1] - z[0]);
        for (let i = 0; i < parts; i++)
            shine(side, (z[0] + z[1]) / 2, y[0] + tall * (i + 0.5) / parts, (out[0] + out[1]) / 2, tone, bright * wide * tall / parts);
    };

    for (const side of [-1, 1]) {
        let z = side < 0 ? 0 : -2.5, before = -1;
        const end = z + LONG;
        while (z < end - 0.01) {
            let wide = between(3.2, 7.4);
            if (end - z - wide < 3.4)
                wide = Math.min(end - z, 9);
            let type = random() < 0.09 ? 4 : Math.floor(random() * 4);
            if (type === before)
                type = (type + 1) % 4;
            before = type;
            const z1 = z + wide, back = pick([0, 0, 0.05, 0.12, 0.3]), front = -back;
            const floors = [between(5, 9), between(4, 7), between(9, 15), between(4, 8), between(3, 5)][type] | 0, ground = between(1.15, 1.35), high = ground + floors;
            const bays = Math.max(2, Math.round(wide / [0.9, 1.3, 0.75, 1.0, 1.6][type])), bay = wide / bays;
            const look = [pick([1, 2]), 4, 3, 5, 0][type], lit = [0.5, 0.42, 0.46, 0.4, 0][type];
            const shade = [between(0.16, 0.3), between(0.22, 0.4), between(0.08, 0.14), between(0.14, 0.24), between(0.1, 0.3)][type], skin = [pick([0, 1]), 0, 3, 2, pick([0, 3])][type];
            box(big, side, [z, z1], [0, high], [-3, front], WALL, [bay, look, lit, ground], [shade, skin, random(), 0]);

            // the street level: shops, some of them shut for the night, under a row of signs
            const shops = Math.max(1, Math.round(wide / 2.4)), shop = wide / shops;
            for (let i = 0; i < shops; i++) {
                const a = z + i * shop + 0.1, b = a + shop - 0.2, shut = random() < 0.2, tone = pick([[0.15, 1, 0], [0.05, 1, 0.1], [0, 0.8, 0.5], [0.9, 0.35, 0], [0.1, 0.4, 1]]), power = between(0.7, 1.25);
                box(big, side, [a, b], [0.05, ground - 0.34], [front, front + 0.02], SHOP, [shut ? 1 : 0, Math.floor(random() * 4), random(), place('neon', Math.floor(random() * 4))[0] / SHEET[0]], [...tone, power]);
                if (!shut)
                    shine(side, (a + b) / 2, 0.4, front + 0.5, tone, power * (b - a) * 0.5);
                sign(side, [a - 0.04, b + 0.04], [ground - 0.32, ground - 0.32 + Math.min(0.42, (b - a) / 4)], [front, front + between(0.07, 0.14)], 'wide');
                if (random() < 0.45)
                    bit(side, [a, b], [ground - 0.40, ground - 0.37], [front, front + between(0.4, 0.62)], 0.3, 4, [0.35, 0], shut ? [0, 0, 0, 0] : [...tone, 0.12]);
                if (random() < 0.3) {
                    const m = pick([a, b - 0.34]);
                    const n = Math.floor(random() * 3), tall = place('tall', 14), tone_ = glow('tall', 14);
                    box(big, side, [m, m + 0.34], [0.03, 0.62], [front + 0.02, front + 0.27], SIGN, patch(tall[0], tall[1] + n * 256, 128, 256), [1.0, 0, 2, 0]);
                    shine(side, m + 0.17, 0.35, front + 0.4, tone_, 0.35);
                }
                bit(side, [a - 0.16, a - 0.04], [0, ground], [front, front + 0.05], shade * 0.8);
            }
            bit(side, [z, z1], [ground + 0.02, ground + 0.1], [front, front + 0.16], shade * 0.9);

            // what sticks out of the front
            const floor = n => ground + n;
            if (type === 1) {
                for (let f = 0; f < floors; f++) {
                    bit(side, [z + 0.12, z1 - 0.12], [floor(f) - 0.02, floor(f) + 0.05], [front, front + 0.34], shade * 0.9);
                    bit(side, [z + 0.12, z1 - 0.12], [floor(f) + 0.05, floor(f) + 0.36], [front + 0.31, front + 0.34], shade * between(0.9, 1.5), pick([5, 5, 6]));
                    for (let i = 0; i <= bays; i++)
                        bit(side, [z + 0.12 + i * (wide - 0.28) / bays, z + 0.16 + i * (wide - 0.28) / bays], [floor(f), floor(f) + 0.98], [front, front + 0.33], shade * 0.8);
                    for (let i = 0; i < bays; i++) {
                        const m = z + (i + between(0.2, 0.7)) * bay;
                        if (random() < 0.45)
                            bit(side, [m, m + 0.26], [floor(f) + 0.05, floor(f) + 0.25], [front + 0.12, front + 0.28], 0.45, 1);
                        else if (random() < 0.35)
                            for (let k = 0; k < 3; k++)
                                bit(side, [m + k * 0.13, m + k * 0.13 + 0.1], [floor(f) + 0.42, floor(f) + 0.72], [front + 0.24, front + 0.25], between(0.1, 0.6));
                    }
                }
            } else {
                for (let f = 0; f < floors; f++) {
                    if (type !== 2 && random() < 0.6)
                        bit(side, [z, z1], [floor(f) - 0.03, floor(f) + 0.03], [front, front + 0.07], shade * 1.2);
                    // lit bands with names on them between the floors
                    if (type === 0 && f && random() < 0.34)
                        for (let k = 0; k < wide - 1.6; k += 1.7)
                            sign(side, [z + 0.15 + k, z + 1.75 + k], [floor(f) - 0.19, floor(f) + 0.21], [front, front + 0.08], 'wide');
                    for (let i = 0; i < bays; i++) {
                        const m = z + (i + 0.3) * bay;
                        if ((type === 0 || type === 3) && random() < 0.3) {
                            bit(side, [m, m + 0.28], [floor(f) + 0.02, floor(f) + 0.22], [front + 0.02, front + 0.2], 0.42, 1);
                            bit(side, [m + 0.3, m + 0.33], [floor(f) - 0.9, floor(f) + 0.12], [front, front + 0.04], 0.3);
                        }
                    }
                }
                if (type === 3) {
                    // iron stairs down the front
                    const m = z + wide * between(0.15, 0.5), w = Math.min(1.7, wide * 0.4);
                    for (let f = 1; f < floors; f++) {
                        bit(side, [m, m + w], [floor(f) - 0.02, floor(f) + 0.02], [front, front + 0.42], 0.1);
                        for (const y of [0.18, 0.34])
                            bit(side, [m, m + w], [floor(f) + y, floor(f) + y + 0.02], [front + 0.4, front + 0.42], 0.12);
                        for (let k = 0; k <= 6; k++)
                            bit(side, [m + k * w / 6 - 0.008, m + k * w / 6 + 0.008], [floor(f), floor(f) + 0.35], [front + 0.4, front + 0.415], 0.12);
                        if (f > 1)
                            bit(side, [m + 0.2, m + w - 0.2], [floor(f) - 0.52, floor(f) - 0.47], [front + 0.12, front + 0.3], 0.1, 0, [0, (f % 2 ? 1 : -1) * 0.95 / (w - 0.4)]);
                    }
                }
            }
            for (let i = 0, n = 1 + Math.floor(random() * 3); i < n; i++) {
                const m = z + between(0.05, wide - 0.1), r = between(0.03, 0.07);
                bit(side, [m, m + r], [ground, high], [front, front + r], between(0.1, 0.35));
            }

            // the roof: a low wall, tanks, masts
            bit(side, [z, z1], [high, high + between(0.08, 0.3)], [front - 0.12, front + 0.03], shade);
            for (let i = 0; i < 3; i++) {
                const m = z + between(0.2, Math.max(0.3, wide - 1.2)), h = between(0.3, 0.9);
                bit(side, [m, m + between(0.4, 0.9)], [high, high + h], [front - between(0.8, 1.6), front - 0.3], between(0.1, 0.3), 5);
                if (random() < 0.5)
                    bit(side, [m, m + 0.03], [high, high + between(1, 2.4)], [front - 0.4, front - 0.37], 0.15);
            }
            if (random() < 0.55) {
                const tone = pick([[1, 0, 0], [0, 0, 1], [0, 1, 0]]);
                bit(side, [z + 0.05, z1 - 0.05], [high - 0.12, high - 0.07], [front + 0.02, front + 0.06], 0.1, 0, [0, 0], [...tone, 2.2]);
                for (let k = 0.5; k < wide; k += 0.8)
                    shine(side, z + k, high - 0.1, front + 0.15, tone, 0.35);
            }

            // signs that reach out over the pavement, facing the traffic
            const stack = (m, from, n, w, h) => {
                bit(side, [m + 0.02, m + 0.06], [from - 0.05, from + n * (h + 0.05)], [front, front + 0.1], 0.08);
                for (let i = 0; i < n; i++)
                    sign(side, [m, m + 0.1], [from + i * (h + 0.05), from + i * (h + 0.05) + h], [front + 0.07, front + 0.07 + w], 'square');
            };
            const blade = (m, from, h, w) => {
                sign(side, [m, m + 0.12], [from, from + h], [front + 0.1, front + 0.1 + w], 'tall', next() % 14);
                for (const y of [0.15, 0.85])
                    bit(side, [m + 0.04, m + 0.08], [from + h * y, from + h * y + 0.05], [front, front + 0.12], 0.08);
            };
            const reach = (m, y, w, kind) => {
                const h = kind === 'neon' ? w / 2 : w / 4, out = between(0.25, 0.5);
                sign(side, [m, m + 0.1], [y, y + h], [front + out, front + out + w], kind, next(), between(1.5, 2.2));
                for (const k of [y - 0.03, y + h])
                    bit(side, [m + 0.02, m + 0.07], [k, k + 0.035], [front, front + out + w], 0.1);
                bit(side, [m + 0.04, m + 0.055], [y + h + 0.03, y + h + 0.045], [front, front + out + w * 0.7], 0.12, 0, [side * 0.75, 0]);
            };
            const most = Math.min(high - 0.4, 9);
            stack(z + 0.1, ground + between(0.15, 0.5), 3 + Math.floor(random() * Math.min(5, floors - 1)), between(0.62, 0.8), between(0.5, 0.62));
            if (type !== 3 && random() < 0.8)
                blade(z + wide * between(0.4, 0.6), between(ground + 0.2, 2.6), Math.min(between(2.6, 4.4), most - 1.6), between(0.5, 0.72));
            if (random() < 0.5)
                blade(z1 - 0.4, between(2.4, 3.4), Math.min(between(2.2, 3.6), most - 2), between(0.45, 0.6));
            if (random() < 0.42)
                reach(z + wide * between(0.2, 0.8), Math.min(between(3.4, 6.4), high - 1), between(1.5, 2.3), random() < 0.7 ? 'neon' : 'wide');
            // now and then a giant screen with the cover of the record
            if (type === 4) {
                const s = Math.min(wide - 0.6, floors - 0.5, 3.6), y = ground + 0.35, m = (z + z1 - s) / 2;
                box(big, side, [m, m + s], [y, y + s], [front, front + 0.14], SCREEN, [0, 0, 1, 1], [1.0, 0, 0, 0]);
                shine(side, m + s / 2, y + s / 2, front + 0.8, [0.5, 0.3, 0.4], s * s * 0.5);
                for (const k of [m - 0.09, m + s])
                    bit(side, [k, k + 0.09], [y - 0.09, y + s + 0.09], [front, front + 0.2], 0.07);
                bit(side, [m - 0.09, m + s + 0.09], [y + s, y + s + 0.09], [front, front + 0.2], 0.07);
                box(big, side, [z1 - 0.3, z1 - 0.16], [ground + 0.6, ground + 2.6], [front + 0.1, front + 2.1], SCREEN, [0, 0, 1, 1], [1.0, 0, 0, 0]);
                bit(side, [z1 - 0.28, z1 - 0.18], [ground + 0.53, ground + 0.6], [front, front + 2.15], 0.07);
                bit(side, [z1 - 0.28, z1 - 0.18], [ground + 2.6, ground + 2.67], [front, front + 2.15], 0.07);
            }
            z = z1;
        }

        // the kerb: lamp posts, a white rail, poles with cables
        for (let i = 0; i < LONG / 21; i++) {
            const m = (i + 0.5) * 21, tone = [0, 1, 0];
            bit(side, [m - 0.04, m + 0.04], [0, 4.76], [0.6, 0.68], 0.16);
            bit(side, [m - 0.025, m + 0.025], [4.72, 4.76], [0.6, 1.0], 0.16);
            bit(side, [m - 0.07, m + 0.07], [4.68, 4.72], [0.68, 1.02], 0.1, 0, [0, 0], [...tone, 5]);
            shine(side, m, 4.4, 0.9, tone, 2.2);
        }
        for (let m = 0; m < LONG; m += 1.4) {
            if (Math.sin(m * 0.11 + side) > 0.55)
                continue;
            bit(side, [m, m + 1.4], [0.25, 0.275], [0.74, 0.76], 0.55);
            bit(side, [m, m + 1.4], [0.14, 0.16], [0.74, 0.755], 0.5);
            bit(side, [m, m + 0.035], [0, 0.29], [0.735, 0.77], 0.5);
        }
        // sagging cables along the houses
        for (const [y, out] of [[5.4, 0.55], [5.65, 0.5], [6.1, 0.62]]) {
            for (let i = 0; i < LONG / 10.5; i++) {
                for (let k = 0; k < 6; k++) {
                    const sag = x => -0.42 * (1 - (2 * x - 1) ** 2), a = k / 6, b = a + 1 / 6, za = (i + a) * 10.5, mid = (sag(a) + sag(b)) / 2;
                    bit(side, [za, za + 1.75], [y + mid - 0.012, y + mid + 0.012], [out, out + 0.024], 0.05, 0, [0, (sag(b) - sag(a)) / 1.75]);
                }
            }
        }
    }
    // strings of little lamps across the road
    for (let i = 0; i < 16; i++) {
        const z = (i + 0.2 + 0.6 * random()) * LONG / 16, y = between(5.2, 7.2), tone = pick([[1, 0, 0], [0, 1, 0], [0, 0, 1], [0, 1, 0]]), n = 14;
        for (let k = 0; k < n; k++) {
            const sag = x => -0.9 * (1 - (2 * x - 1) ** 2), a = k / n, b = a + 1 / n, wide = 2 * EDGE / n, x = -EDGE + (k + 0.5) * wide, h = y + (sag(a) + sag(b)) / 2;
            small.push([x, h, z, PLAIN, wide / 2, 0.01, 0.01, 0, 0.05, 0, (sag(b) - sag(a)) / wide, 0, 0, 0, 0, 0]);
            small.push([x, h - 0.07, z, PLAIN, 0.035, 0.045, 0.035, 0, 0.1, 0, 0, 0, ...tone, 4]);
        }
    }
    const sorted = list => new Float32Array(list.sort((a, b) => a[2] - b[2]).flat());
    return { big: sorted(big), small: sorted(small), lamps };
}

// Everything that shines throws light on the walls around it. Kept as amounts of the three colors.
function shineOn(lamps) {
    const W = LONG * FINE, H = TOP * FINE, out = new Float32Array(W * H * 2 * 4);
    for (const [side, z, y, away, r, g, b] of lamps) {
        const d = Math.max(away, 0) + 0.22, reach = 5, z0 = Math.floor((z - reach) * FINE), z1 = Math.ceil((z + reach) * FINE);
        const y0 = Math.max(0, Math.floor((y - reach) * FINE)), y1 = Math.min(H - 1, Math.ceil((y + reach) * FINE));
        for (let j = y0; j <= y1; j++) {
            for (let i = z0; i <= z1; i++) {
                const a = (i + 0.5) / FINE - z, c = (j + 0.5) / FINE - y, rr = a * a + c * c + d * d, e = d / (rr * Math.sqrt(rr)) * Math.max(0, 1 - rr / (reach * reach)) * 0.62;
                const o = (((i % W + W) % W) + (j + (side > 0 ? H : 0)) * W) * 4;
                out[o] += r * e;
                out[o + 1] += g * e;
                out[o + 2] += b * e;
            }
        }
    }
    return { W, H: H * 2, out };
}

const VERT = `#version 300 es
precision highp float;
layout(location = 0) in vec4 aAt;
layout(location = 1) in vec4 aSize;
layout(location = 2) in vec4 aP;
layout(location = 3) in vec4 aQ;
uniform vec3 uEye;
uniform vec4 uFrame;
uniform float uShift, uLens;
out vec3 vAt, vIn;
flat out vec3 vN;
flat out vec4 vSize, vP, vQ;
flat out float vKind;
void main(){
  int f = gl_VertexID / 6, c = gl_VertexID % 6, a = f / 2; float s = (f & 1) == 1 ? 1. : -1.;
  vec2 q = vec2(c == 1 || c == 2 || c == 4 ? 1. : -1., c == 2 || c == 4 || c == 5 ? 1. : -1.);
  vec3 k = vec3(0), n = vec3(0); n[a] = s; k[a] = s; k[(a + 1) % 3] = q.x; k[(a + 2) % 3] = q.y * s;
  vec3 p = aAt.xyz + k * aSize.xyz;
  if (aAt.w == 1.) p.y += dot(k.xz * aSize.xz, aP.zw);
  p.z += uShift - uEye.z;
  vAt = p; vIn = (k + 1.) * aSize.xyz; vN = n; vSize = aSize; vP = aP; vQ = aQ; vKind = aAt.w;
  vec3 r = vec3(p.xy - uEye.xy, p.z);
  const float NEAR = .4, FAR = 260.;
  gl_Position = vec4(uLens * r.x / uFrame.x, (uLens * r.y - uFrame.y * r.z) / uFrame.z, (r.z * (FAR + NEAR) - 2. * FAR * NEAR) / (FAR - NEAR), r.z);
}`;

const FRAG = `#version 300 es
precision highp float;
precision highp int;
in vec3 vAt, vIn;
flat in vec3 vN;
flat in vec4 vSize, vP, vQ;
flat in float vKind;
uniform vec3 uEye, uKey, uAccent, uDeep;
uniform float uT, uBeat, uLevel, uHot;
uniform sampler2D uSigns, uShine, uArt;
out vec4 o;
float hash(vec2 p){ vec3 q = fract(vec3(p.xyx) * .1031); q += dot(q, q.yzx + 33.33); return fract((q.x + q.y) * q.z); }
float noise(vec2 p){ vec2 i = floor(p), f = fract(p); f = f*f*(3.-2.*f); return mix(mix(hash(i), hash(i+vec2(1,0)), f.x), mix(hash(i+vec2(0,1)), hash(i+vec2(1,1)), f.x), f.y); }
vec3 white(){ return mix(uKey, vec3(1), .55); }
// Colored tubes are driven harder, so they shine next to white ones.
vec3 mixed(vec3 k){ return uAccent * k.r * 1.45 + white() * k.g * .74 + uDeep * k.b * 1.35; }
// The light that falls on a front at this spot of the street.
vec3 lit(float side, float z, float y){
  float h = (clamp(y, .13, ${(TOP - 0.2).toFixed(1)}) / ${TOP}. + step(0., side)) * .5;
  return mixed(textureLod(uShine, vec2(z / ${LONG}., h), 0.).rgb);
}
// How much of a stripe from a to b a pixel of this width covers.
float bar(float x, float a, float b, float w){ return clamp((min(x + w * .5, b) - max(x - w * .5, a)) / w, 0., 1.); }

// A room behind glass. at: where the view goes in, d: which way it goes, both seen from its lower left corner.
vec3 room(vec3 at, vec3 d, vec3 size, float id, vec3 tone, float shop){
  vec3 t3 = (step(0., d) * size - at) / d; float t = min(t3.x, min(t3.y, t3.z)); vec3 h = at + d * t;
  vec3 lamp = vec3(size.x * .5, size.y * .9, size.z * .5), to = (lamp - h) / vec3(1., 1., 1.4); float near = 1. / (1. + 2.6 * dot(to, to));
  vec3 c;
  if (t == t3.y && d.y > 0.){
    // the ceiling, with its strip lights
    float strips = bar(abs(fract(h.x * mix(1.1, 1.6, shop)) - .5), 0., .13, .02) * step(.12, h.z) * step(h.z, size.z - .1);
    c = tone * (.30 + 3.4 * strips);
  } else if (t == t3.y) {
    c = tone * .16 * near;
  } else {
    bool back = t == t3.z; vec2 q = vec2(back ? h.x : h.z, h.y); float n = hash(vec2(floor(q.x * 3.1), id));
    // shelves and furniture, frames on the wall, a door
    float things = step(q.y, size.y * (.16 + .34 * n)), row = floor(q.y * 7.), goods = hash(vec2(floor(q.x * 13.), row + id * 7.));
    float frames = step(.62, n) * step(abs(fract(q.x * 3.1) - .5), .3) * step(abs(q.y / size.y - .62), .12);
    vec3 wall = tone * mix(.50, .34, float(!back)) * (1. - .75 * things) * (1. - .5 * frames);
    vec3 shelf = mix(tone, mixed(vec3(step(.66, goods), step(goods, .4), step(.4, goods) * step(goods, .66))), .55) * (.25 + .75 * goods) * step(.18, fract(q.y * 7.)) * step(.12, fract(q.x * 13.));
    c = mix(wall, shelf * .8, shop * step(q.y, size.y * .8) * step(.2, n)) * (.25 + 1.1 * near);
  }
  return c;
}
void main(){
  float z = vAt.z + uEye.z, side = sign(vAt.x), id = vSize.w, dist = length(vec3(vAt.xy - uEye.xy, vAt.z));
  vec3 d = vec3(vAt.xy - uEye.xy, vAt.z) / dist, c = vec3(0);
  bool front = abs(vN.x) > .5, flat_ = abs(vN.y) > .5;
  // u runs along the surface, v up it, and the view goes in along the third
  vec2 q = front ? vIn.zy : flat_ ? vIn.zx : vIn.xy, full = (front ? vSize.zy : flat_ ? vSize.zx : vSize.xy) * 2.;
  vec2 px = max(fwidth(q), 1e-5);
  vec3 in_ = vec3(front ? d.z : d.x, d.y, -dot(d, vN)); in_.z = max(in_.z, 1e-3); in_ += vec3(equal(in_.xy, vec2(0)), 0.) * 1e-5;
  // light on this spot: fronts take what falls on them, sides catch it at a slant
  vec3 glow = front ? lit(side, z, vAt.y) : flat_ ? lit(side, z, vAt.y) * (vN.y > 0. ? .35 : .75) : lit(side, z - .45, vAt.y) * .75;
  glow += mix(uDeep, uAccent, .35) * (.020 + .05 * exp(-vAt.y * .5));
  float bright = .90 + .16 * uBeat;

  if (vKind == 0.){
    // ---- walls ----
    float skin = vQ.y, shade = vQ.x, fade = smoothstep(.9, .25, max(px.x, px.y) / .10);
    float line = 0.;
    if (skin == 0.) line = max(bar(fract(q.x / 1.2) * 1.2, 0., .012, px.x), bar(fract(q.y), 0., .012, px.y)) * smoothstep(.5, .1, px.x);
    else if (skin == 1.) line = max(bar(fract(q.x / .14) * .14, 0., .012, px.x), bar(fract(q.y / .07) * .07, 0., .010, px.y)) * fade;
    else if (skin == 2.) line = max(bar(fract(q.x / .18 + .5 * mod(floor(q.y / .065), 2.)) * .18, 0., .014, px.x), bar(fract(q.y / .065) * .065, 0., .012, px.y)) * fade;
    else line = .8 * bar(fract(q.x / .1) * .1, 0., .035, px.x) * fade;
    float dirt = noise(vec2(q.x * 5., q.y * .45) + id * 40.) * .6 + noise(q * 2.3 + id * 9.) * .4;
    float body = shade * (1. - .45 * line) * (.62 + .60 * dirt);
    c = body * glow;
    float ground = vP.w, look = front ? vP.y : hash(vec2(id, 5.)) < .45 ? 6. : 0.;
    if (look > 0. && q.y > ground){
      float bay = front ? vP.x : full.x / 3.; vec2 cell = vec2(floor(q.x / bay), floor(q.y - ground)), f = vec2(q.x - cell.x * bay, fract(q.y - ground));
      // the opening: left, right, bottom, top
      vec4 r = look == 1. ? vec4(.14 * bay, .86 * bay, .24, .82) : look == 2. ? vec4(.02 * bay, .98 * bay, .30, .84) : look == 3. ? vec4(.02 * bay, .98 * bay, .05, .95) : look == 4. ? vec4(.16 * bay, .84 * bay, .06, .80) : look == 5. ? vec4(.28 * bay, .72 * bay, .22, .84) : vec4(.42 * bay, .62 * bay, .34, .74);
      float open_ = bar(f.x, r.x, r.y, px.x) * bar(f.y, r.z, r.w, px.y);
      float ribbon = look == 2. || look == 3. ? 3. : 1., wide = bay * ribbon; vec2 who = vec2(floor(cell.x / ribbon), cell.y) + id * 71.;
      float n = hash(who), n2 = hash(who + 7.3), whole = look == 3. ? step(.5, hash(vec2(cell.y, id * 31.))) : .5;
      float on = step(n, vP.z * (.5 + whole) + (front ? 0. : -.15)), kind = hash(who + 3.1);
      vec3 tone = kind < .60 ? mix(uKey, vec3(1., .66, .34), .66) : kind < .80 ? mix(vec3(.72, .88, 1.), uDeep, .2) : kind < .91 ? uAccent + .06 : uDeep + .08;
      float depth = look == 3. ? .02 : .09, far = smoothstep(.10, .35, px.x / bay);
      // where the view meets the glass, or the side of the opening before it
      vec2 g = f + in_.xy / in_.z * depth, in2 = clamp(g, r.xz, r.yw); float reveal = smoothstep(0., max(px.x, px.y) * 1.5, length(g - in2)) * (1. - far);
      vec3 inside = vec3(0);
      if (on > .5){
        inside = room(vec3(mod(cell.x, ribbon) * bay + in2.x, in2.y, 0.), in_, vec3(wide, 1., 1.3), n * 91., tone, 0.) * (.45 + .9 * n2);
        // blinds, curtains, somebody standing there
        if (n2 < .22) inside = tone * (.20 + .16 * step(.4, fract(in2.y * 22.)) * (1. - smoothstep(.02, .05, px.y)));
        else if (n2 < .52){ float cloth = max(smoothstep(.30, .24, (in2.x - r.x) / (r.y - r.x)), smoothstep(.70, .76, (in2.x - r.x) / (r.y - r.x))); inside = mix(inside, tone * (.22 + .10 * sin(in2.x * 70.)), cloth); }
        else if (n2 > .90){ vec2 b = vec2(in2.x - mix(r.x, r.y, .3 + .4 * n), in2.y); float who_ = min(length(b - vec2(0, .58)) - .045, max(abs(b.x) - .085 + .10 * max(b.y - .42, 0.), b.y - .52)); inside *= smoothstep(-.004, .004, who_); }
        inside = mix(inside, tone * .26, far);
      }
      // dark glass shows the lights across the street
      float slant = pow(1. - in_.z, 3.);
      vec3 across = lit(-side, z + d.z / max(abs(d.x), .05) * 5. * float(front), vAt.y + d.y / max(abs(d.x), .05) * 3.);
      inside += across * (.05 + .5 * slant) * (.6 + .8 * noise(vec2(z * 2.4 + d.z * 9., vAt.y * 1.7)));
      vec3 edge = body * 1.3 * glow + on * tone * .13;
      float mull = look == 2. || look == 3. ? 0. : bar(abs(in2.x - mix(r.x, r.y, .5)), 0., .012, px.x) * (1. - far);
      inside *= 1. - .85 * mull;
      c = mix(c, mix(inside, edge, reveal), open_);
    }
  } else if (vKind == 1.){
    // ---- metal, concrete and small lamps ----
    float pat = vP.y, body = vP.x;
    if (pat == 1.){ vec2 k = (q - full * .5) / (full.y * .5); float r = length(k - vec2(-.25, 0)); body *= mix(1., .35 + .5 * step(.5, fract(r * 5.)), smoothstep(.85, .80, r) * smoothstep(.05, .02, px.y)); }
    else if (pat == 4.) body *= mix(.35, 1., step(.5, fract(q.x / .36)));
    else if (pat == 5.) body *= .75 + .5 * noise(q * vec2(7., 1.4) + id * 30.);
    else if (pat == 6.) body *= mix(.55, .3 + .7 * step(.35, fract(q.x / .06)), smoothstep(.04, .015, px.x));
    c = body * glow * (flat_ && vN.y > 0. ? 1.2 : 1.) + mixed(vQ.rgb) * vQ.w * bright;
    if (pat == 4.) c = body * glow + mixed(vQ.rgb) * vQ.w * (.3 + body * 3.);
  } else if (vKind == 2.){
    // ---- signs ----
    // drinks machines face the road, the others face the traffic or lie flat on the wall
    bool shows = vQ.z == 2. ? front : full.x * full.y > .16 && !flat_;
    if (shows){
      vec2 f = q / full; if (front ? side > 0. : false) f.x = 1. - f.x;
      if (!front && vN.z > 0.) f.x = 1. - f.x;
      vec3 k = texture(uSigns, vP.xy + vec2(f.x, 1. - f.y) * vP.zw).rgb;
      float tubes = mix(.86 + .22 * abs(sin(q.y * 9.)), 1., vQ.z);
      float sick = vQ.y > .5 ? 1. - .75 * step(.90, noise(vec2(uT * 6., id * 90.))) : 1.;
      c = mixed(k) * vQ.x * tubes * bright * sick * mix(1., 1.6, step(.5, vQ.z) * step(vQ.z, 1.5)) + .02 * glow;
      // a thin metal rim
      vec2 e = min(q, full - q); float rim = 1. - bar(min(e.x, e.y), .018, 99., max(px.x, px.y)); c = mix(c, .10 * glow, rim);
    } else c = .10 * glow + .02 * white();
  } else if (vKind == 3.){
    // ---- shops ----
    vec3 tone = mix(mixed(vQ.rgb), mix(uKey, vec3(1., .82, .6), .5), .35);
    if (vP.x > .5){
      // shut: a steel shutter with a tag on it
      float ribs = .5 + .5 * cos(q.y * 6.2832 / .055); vec2 t = (q - vec2(full.x * .5, full.y * .45)) / vec2(full.y * 1.5, full.y * .75) + .5;
      vec3 k = clamp(t, 0., 1.) == t && front ? texture(uSigns, vec2(vP.w, .7778) + vec2(side > 0. ? 1. - t.x : t.x, 1. - t.y) * vec2(.25, .080)).rgb : vec3(0);
      c = glow * (.30 * mix(.75, .55 + .45 * ribs, smoothstep(.05, .015, px.y))) * (.7 + .5 * noise(q * 3. + id * 20.)) + glow * mixed(k) * .8;
    } else {
      float pane = full.x / max(1., floor(full.x / .75)), n = vP.z; vec2 f = vec2(fract(q.x / pane) * pane, q.y);
      vec3 in3 = in_; c = room(vec3(q.x, q.y, 0.), in3, vec3(full.x, full.y, 2.2), n * 57., tone, step(.5, vP.y)) * 1.35;
      // people inside and posters on the glass
      vec2 g = q + in_.xy / in_.z * .7; float who = floor(g.x / .42), h = hash(vec2(who, n * 99.)); vec2 b = vec2(g.x - (who + .5 + (h - .5) * .5) * .42, g.y);
      if (h > .55 && b.y > 0.) c *= mix(.06, 1., smoothstep(-.004, .006, min(length(b - vec2(0, .50 + .05 * h)) - .040, max(abs(b.x) - .075 + .16 * max(b.y - .32, 0.), b.y - .45))));
      float sheet = floor(q.x / pane), s = hash(vec2(sheet, n * 33.)); vec2 e = abs(f - vec2(pane * .5, .30 + .3 * s)) - vec2(pane * .26, .15);
      if (s > .72) c = mix(c, tone * (.25 + .5 * step(.5, noise(q * vec2(24., 34.)))), step(max(e.x, e.y), 0.));
      float frame = max(1. - bar(f.x, .018, pane - .018, px.x), 1. - bar(q.y, .05, full.y - .03, px.y)); c = mix(c, .07 * glow, frame);
      c += lit(-side, z + d.z / max(abs(d.x), .05) * 5., vAt.y + .6) * .35 * pow(1. - in_.z, 3.);
      c *= vQ.w * bright;
    }
  } else {
    // ---- the screen with the cover: rows of colored lamps ----
    vec2 f = q / full; if (front && side > 0. || !front && vN.z > 0.) f.x = 1. - f.x;
    if (max(full.x, full.y) > .5 && min(full.x, full.y) > .5){
      float cell = .045; vec2 g = (floor(q / cell) + .5) * cell / full; if (front && side > 0. || !front && vN.z > 0.) g.x = 1. - g.x;
      float near = smoothstep(.45, .15, px.x / cell); vec2 at = mix(f, g, near);
      vec3 art = textureLod(uArt, vec2(at.x, 1. - at.y), log2(max(px.x / full.x * 640., 1.)) + near).rgb;
      c = art * mix(1., 1.9 * smoothstep(.52, .30, length(fract(q / cell) - .5)), near) * 1.7 * bright * (.96 + .04 * sin(q.y * 14. - uT * 5.));
    } else c = .06 * glow;
  }
  // the air is full of rain and light
  vec3 haze = mix(uAccent, uDeep, .42) * .030 * (1. + .6 * uLevel);
  c = mix(haze, c, exp(-vAt.z * .011));
  float here = 1. - smoothstep(110., 180., vAt.z);
  o = vec4(min(c, vec3(30.)), 1. + .5 / max(vAt.z, 1.)) * here;
}`;

export function city(gl) {
    const prog = program(gl, FRAG, 'street', VERT);
    const aniso = gl.getExtension('EXT_texture_filter_anisotropic');
    let show = null, boxes = null, signs = null, light = null;
    const seen = sized(gl, solidTarget), mirrored = sized(gl, solidTarget);

    const texture = (fill, wrap, mips) => {
        const tex = gl.createTexture();
        gl.bindTexture(gl.TEXTURE_2D, tex);
        fill();
        for (const [k, v] of [[gl.TEXTURE_MIN_FILTER, mips ? gl.LINEAR_MIPMAP_LINEAR : gl.LINEAR], [gl.TEXTURE_MAG_FILTER, gl.LINEAR], [gl.TEXTURE_WRAP_S, wrap], [gl.TEXTURE_WRAP_T, gl.CLAMP_TO_EDGE]])
            gl.texParameteri(gl.TEXTURE_2D, k, v);
        if (mips) {
            gl.generateMipmap(gl.TEXTURE_2D);
            if (aniso)
                gl.texParameterf(gl.TEXTURE_2D, aniso.TEXTURE_MAX_ANISOTROPY_EXT, 8);
        }
        return { tex };
    };
    const make = next => {
        boxes?.forEach(b => b.free());
        [signs, light].forEach(t => t && gl.deleteTexture(t.tex));
        const random = dice(next.seed), sheet = drawSigns(next, random), { big, small, lamps } = build(random, lightOf(sheet));
        const { W, H, out } = shineOn(lamps);
        signs = texture(() => gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA8, gl.RGBA, gl.UNSIGNED_BYTE, sheet), gl.CLAMP_TO_EDGE, true);
        light = texture(() => gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA16F, W, H, 0, gl.RGBA, gl.FLOAT, out), gl.REPEAT, false);
        boxes = [big, small].map(rows => Object.assign(stamps(gl, rows, 4), { rows }));
        show = next;
    };
    // The boxes are sorted along the street, so only the stretch ahead is drawn.
    const from = (rows, z) => {
        let a = 0, b = rows.length / 16;
        while (a < b) {
            const m = a + b >> 1;
            if (rows[m * 16 + 2] < z)
                a = m + 1;
            else
                b = m;
        }
        return a;
    };
    const drive = (into, uniforms, road, far) => {
        openSolid(gl, into);
        gl.enable(gl.CULL_FACE);
        gl.cullFace(gl.FRONT);
        const at = (road % LONG + LONG) % LONG;
        for (const shift of [0, LONG]) {
            apply(gl, prog, { ...uniforms, uEye: [uniforms.uEye[0], uniforms.uEye[1], at], uShift: shift });
            for (const [i, b] of boxes.entries()) {
                const a = from(b.rows, at - shift - 6), z = from(b.rows, at - shift + far[i]);
                b.draw(36, a, z - a);
            }
        }
        gl.disable(gl.CULL_FACE);
        closeSolid(gl, into);
    };
    return {
        // frame: how far the picture reaches sideways, where its middle is and how far it reaches up from there.
        draw({ show: next, common, w, h, quality, eye, road, lens, frame, mirror }) {
            if (next !== show && (next.seed !== show?.seed || next.lines.length !== show.lines.length))
                make(next);
            const wide = seen(w, h, quality > 0.7 ? 4 : 2), wet = mirrored(Math.max(2, w >> 1), Math.max(2, h >> 1), 2);
            const all = { ...common, uSigns: signs, uShine: light, uLens: lens };
            drive(wide, { ...all, uEye: eye, uFrame: frame }, road, [185, 70]);
            drive(wet, { ...all, uEye: [eye[0], -eye[1], 0], uFrame: mirror }, road, [130, 34]);
            return { uCity: wide, uWet: wet, uFrame: frame, uMirror: mirror };
        },
    };
}
