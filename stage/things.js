// Simple solid things for the darkroom: boxes with soft edges, and round things turned on a lathe, like bottles,
// lamp shades and lenses. Each one is a row of numbers, drawn in one go.

import { program, apply, stamps, weave } from './gl.js';
import { EYE, LAMP, MOVES } from './paper.js';

// A row: middle xyz and what it's made of; size xyz (half) and how round the edges are; how it's turned (around z, then
// x, then y) and how it glows; how it looks turned on the lathe: radius at the bottom, belly, shoulder, neck.
const MOST = 160, VECS = 4;
const VERT = `#version 300 es
precision highp float; precision highp int;
layout(location = 0) in vec4 aAt; layout(location = 1) in vec4 aSize; layout(location = 2) in vec4 aTurn; layout(location = 3) in vec4 aLathe;
uniform vec4 uMesh; ${EYE}
out vec3 vAt, vTurn, vIn; flat out vec4 vMade; flat out vec3 vSize, vRow0, vRow1, vRow2; out vec4 vNow, vThen;
mat3 turned(vec3 a){ vec3 c = cos(a), s = sin(a); mat3 z = mat3(c.x, s.x, 0., -s.x, c.x, 0., 0., 0., 1.), x = mat3(1., 0., 0., 0., c.y, s.y, 0., -s.y, c.y), y = mat3(c.z, 0., -s.z, 0., 1., 0., s.z, 0., c.z); return z * x * y; }
void main(){
  vec3 p, n;
#ifdef BOX
  int face = gl_VertexID / 6, c = gl_VertexID % 6; vec2 e = vec2(c == 1 || c == 2 || c == 4, c == 2 || c == 4 || c == 5) * 2. - 1.; float way = face % 2 == 0 ? 1. : -1.; int axis = face / 2; p = axis == 0 ? vec3(way, e) : axis == 1 ? vec3(e.y, way, e.x) : vec3(e, way); n = axis == 0 ? vec3(way, 0, 0) : axis == 1 ? vec3(0, way, 0) : vec3(0, 0, way); p *= aSize.xyz;
#else
  // the outline from the bottom to the top, as a smooth line through four radii, with closed ends
  int w = int(uMesh.x + .5); float u = float(gl_VertexID % (w + 1)) / uMesh.x, v = float(gl_VertexID / (w + 1)) / uMesh.y;
  float a = u * 6.28319, h = clamp((v - .08) / .84, 0., 1.), k = h * 3.; vec4 r = aLathe; float ra = k < 1. ? mix(r.x, r.y, smoothstep(0., 1., k)) : k < 2. ? mix(r.y, r.z, smoothstep(0., 1., k - 1.)) : mix(r.z, r.w, smoothstep(0., 1., k - 2.)), k2 = min(k + .06, 3.), rb = k2 < 1. ? mix(r.x, r.y, smoothstep(0., 1., k2)) : k2 < 2. ? mix(r.y, r.z, smoothstep(0., 1., k2 - 1.)) : mix(r.z, r.w, smoothstep(0., 1., k2 - 2.));
  float cap = v < .08 ? v / .08 : v > .92 ? (1. - v) / .08 : 1.; vec3 out_ = vec3(cos(a), sin(a), 0.); p = vec3(out_.xy * ra * cap * aSize.xy, (h * 2. - 1.) * aSize.z); float lean = (ra - rb) * aSize.x / max((k2 - k) * aSize.z * .6667, 1e-3); n = v < .04 ? vec3(0, 0, -1) : v > .96 ? vec3(0, 0, 1) : normalize(vec3(out_.xy, k > 2.93 ? 0. : lean));
#endif
  mat3 m = turned(aTurn.xyz); vIn = p / aSize.xyz; vAt = m * p + aAt.xyz; vTurn = m * n; vMade = vec4(aAt.w, aTurn.w, aSize.zw); vSize = aSize.xyz; vRow0 = m[0]; vRow1 = m[1]; vRow2 = m[2]; vNow = gl_Position = put(vAt); vThen = was(vAt);
}`;
const DARK = `#version 300 es
precision highp float; in vec3 vAt; out vec4 o; ${EYE}
void main(){ o = vec4(dot(vAt - uEye, uAhead), 0., 0., 1.); }`;

// Made of: 0 black paint, 1 bare metal, 2 glass, 3 pale plastic, 4 red glowing glass, 5 golden glowing glass, 6 wood, 7 black bellows,
// 8 a wall that a row of lamps shines on, one every 5.2 steps
const LOOK = `#version 300 es
precision highp float; in vec3 vAt, vTurn, vIn; flat in vec4 vMade; flat in vec3 vSize, vRow0, vRow1, vRow2; out vec4 o; uniform vec2 uRes; ${EYE}${LAMP}
void main(){
  vec3 n = normalize(vTurn), way = normalize(vAt - uEye);
#ifdef BOX
  // the edges catch the light as if they were a little round
  float soft = max(vMade.w, .002); vec3 q = vIn * vSize, e = q - clamp(q, -max(vSize - soft, 0.), max(vSize - soft, 0.)); if (dot(e, e) > 1e-9) n = normalize(mat3(vRow0, vRow1, vRow2) * e);
#endif
  if (dot(n, way) > 0.) n = -n; int made = int(vMade.x + .5); float tone = made == 0 ? .030 : made == 1 ? .10 : made == 2 ? .03 : made == 3 ? .55 : made == 6 || made == 8 ? .22 : made == 7 ? .02 : .05, rough = made == 0 ? .18 : made == 1 ? .07 : made == 2 ? .02 : made == 3 ? .15 : .3, base = made == 1 ? .55 : made == 2 ? .06 : .045;
  if (made == 7) n = normalize(n + vec3(0, 0, sin(vIn.z * 34.) * .9));
  float sees = seesLamp(vAt, n), light = falls(vAt, n) * sees, f = base + (1. - base) * pow(1. - max(dot(n, -way), 0.), 5.), l = tone * (light + uLampIs.w * (.6 + .4 * n.z)) + f * (shines(vAt, reflect(way, n), rough) * uLampIs.z * 6. * mix(.25, 1., sees) + uLampIs.w * .6);
  if (made == 8){ vec2 q = vec2((fract(vAt.x / 5.2 + .173) - .5) * 5.2, vAt.z + .9); l += vMade.y * (.80 / (1. + dot(q, q) * dot(q, q) * .16) + .05) * mix(1., .8, step(.965, fract(vAt.x * .9))); }
  l += haze(uEye, way, distance(vAt, uEye)); vec3 col = safe(l) + gold(vAt, n, 0.) * tone; float face = max(dot(n, -way), 0.);
  if (made == 4) col = safe(vMade.y * (.35 + .65 * face)); if (made == 5) col = uKey * uKey * vMade.y * (.35 + .65 * face * face);
  o = vec4(col, smear(vAt));
}`;

export function things(gl) {
    const as = (text, kind) => text.replace('precision', `#define ${kind}\nprecision`), fine = [32, 24];
    const kinds = ['BOX', 'LATHE'].map(kind => ({ look: program(gl, as(LOOK, kind), 'things', as(VERT, kind)), dark: program(gl, DARK, 'things shadow', as(VERT, kind)), moves: program(gl, MOVES, 'things moves', as(VERT, kind)), set: stamps(gl, new Float32Array(VECS * 4), VECS, kind === 'BOX' ? null : weave(gl, ...fine)), rows: new Float32Array(MOST * VECS * 4), count: 0 }));
    const [boxes, turned] = kinds;
    return {
        clear() {
            boxes.count = turned.count = 0;
        },
        box([x, y, z], [w, h, d], { made = 0, soft = 0.02, turn = [0, 0, 0], glow = 0 } = {}) {
            if (boxes.count < MOST)
                boxes.rows.set([x, y, z, made, w, h, d, soft, ...turn, glow, 0, 0, 0, 0], boxes.count++ * VECS * 4);
        },
        // Radii from the bottom to the top, compared with w and h.
        lathe([x, y, z], [w, h, d], radii, { made = 0, turn = [0, 0, 0], glow = 0 } = {}) {
            if (turned.count < MOST)
                turned.rows.set([x, y, z, made, w, h, d, 0, ...turn, glow, ...radii], turned.count++ * VECS * 4);
        },
        // A straight thin thing from a to b.
        rod(a, b, r, options = {}) {
            const d = b.map((v, i) => v - a[i]), l = Math.hypot(...d), flat = Math.hypot(d[0], d[1]);
            this.lathe(a.map((v, i) => (v + b[i]) / 2), [r, r, l / 2], [1, 1, 1, 1], { ...options, turn: [Math.atan2(d[1], d[0]) + Math.PI / 2, Math.atan2(flat, d[2]), 0] });
        },
        pack() {
            for (const k of kinds)
                if (k.count)
                    k.set.update(k.rows.subarray(0, k.count * VECS * 4));
        },
        draw(uniforms, kind = 'paper') {
            for (const k of kinds) {
                if (!k.count)
                    continue;
                apply(gl, { paper: k.look, shadow: k.dark, moves: k.moves }[kind], { ...uniforms, uMesh: [...fine, 0, 0] });
                k.set.draw(36, 0, k.count);
            }
        },
    };
}
