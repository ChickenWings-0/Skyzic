// Rubber balloons, hundreds of them. Each one is a real shape with a neck and a knot. Where two touch they press
// each other flat, they shade each other, and light that gets inside glows through the skin.

import { program, apply, stamps, weave } from './gl.js';

const EYE = 1.15;
export const NEAR = 6; // how many neighbours each balloon knows
const TURNS = 64; // pieces a ribbon is made of

// The lens and the air. A balloon's place is given in the room of the lettering: camera at (0, 0, EYE), looking at -z.
export const AIR = `
const float EYE = 1.15, WIDE = 1.12;
uniform vec3 uUp, uSun, uGlow, uPaint, uHaze; uniform vec4 uAir; // fog: how thick and where it starts; z: glow around the lamp; w: how dark the top is
uniform vec2 uLens; // how far the camera is rolled, and how far it has pushed in
vec2 roll(vec2 p, float a){ float c = cos(a), s = sin(a); return vec2(c * p.x - s * p.y, s * p.x + c * p.y); }
// The angle grows evenly from the middle, the way a fisheye sees.
vec3 aim(vec2 p){ p = roll(p, uLens.x) / uLens.y; float r = max(length(p), 1e-5), a = r * WIDE; return vec3(p / r * sin(a), -cos(a)); }
vec2 seen(vec3 v){ float r = max(length(v.xy), 1e-6); return roll(v.xy / r * atan(r, -v.z) / WIDE, -uLens.x) * uLens.y; }
vec3 sky(vec3 d){
  float s = max(dot(d, uGlow), 0.); vec3 c = uPaint * uAir.w * mix(1., .35, smoothstep(-.2, 1., dot(d, uUp)));
  return c + uHaze * pow(s, 2.5) * .9 * uAir.z + mix(uHaze, vec3(1), .55) * (pow(s, 9.) * .55 + pow(s, 60.) * .5) * uAir.z;
}
`;

// "close": this one knows its neighbours. Far away nobody could tell.
const SHAPE = close => `#version 300 es
precision highp float; precision highp int;
layout(location = 0) in vec4 aC; layout(location = 1) in vec4 aAxis; layout(location = 2) in vec4 aTone;
${close ? 'layout(location = 3) in vec4 aN0; layout(location = 4) in vec4 aN1; layout(location = 5) in vec4 aN2; layout(location = 6) in vec4 aN3; layout(location = 7) in vec4 aN4; layout(location = 8) in vec4 aN5; flat out vec4 vN0, vN1, vN2, vN3, vN4, vN5;' : ''}
uniform vec2 uRes; uniform vec4 uGrid; // corners around, rows of the body, rows of the knot; w: 0 = through the lens, 1 = all around, for mirrors
${AIR}
uniform vec4 uTube; uniform vec3 uOpen; // in a shaft: where its light comes from along the way, and 1
flat out vec4 vC, vAxis, vTone; flat out vec3 vSun, vOpen; out vec3 vRaw, vTurn, vWay;
const vec2 KNOT[6] = vec2[6](vec2(.161, -1.122), vec2(.085, -1.172), vec2(.052, -1.215), vec2(.096, -1.240), vec2(.106, -1.285), vec2(.0, -1.300));
vec2 side(float row){
  if (row > uGrid.y) return KNOT[int(min(row - uGrid.y, 5.) + .5)];
  float a = row / uGrid.y * 2.98, w = max(a - 1.5708, 0.) / 1.5708; return vec2(sin(a) * (1. - .07 * sin(w * 3.1416)), cos(a) * (1. + .17 * w * w));
}
void press(inout vec3 q, vec4 n){ float l = length(n.xyz); if (n.w <= 0. || l > n.w + aC.w * 1.16) return; vec3 e = n.xyz / l; float h = (l * l + aC.w * aC.w - n.w * n.w) / (2. * l), k = .10 * aC.w, f = dot(q, e) - h; q -= e * (f > k ? f : f < -k ? 0. : (f + k) * (f + k) / (4. * k)); }
void main(){
  float around = uGrid.x, row = float(gl_VertexID / int(around + 1.5)), a = float(gl_VertexID % int(around + 1.5)) / around * 6.28319, c = cos(a), s = sin(a);
  vec2 p = side(row), d = row >= uGrid.y ? side(min(row + 1., uGrid.y + 5.)) - side(row - 1.) : side(row + .02) - side(max(row - .02, 0.)); if (row < .5) d = vec2(1., 0.); d /= max(length(d), 1e-6);
  vec3 y = -aAxis.xyz, x = normalize(cross(y, abs(y.y) < .9 ? vec3(0, 1, 0) : vec3(1, 0, 0))), z = cross(x, y);
  vRaw = (x * c * p.x + z * s * p.x + y * p.y) * aC.w; vTurn = normalize(x * c * -d.y + z * s * -d.y + y * d.x); vec3 q = vRaw;
  ${close ? 'press(q, aN0); press(q, aN1); press(q, aN2); press(q, aN3); press(q, aN4); press(q, aN5); vN0 = aN0; vN1 = aN1; vN2 = aN2; vN3 = aN3; vN4 = aN4; vN5 = aN5;' : ''}
  vC = aC; vAxis = aAxis; vTone = aTone; vSun = uSun; vOpen = uOpen;
  // In the wall of a shaft every balloon looks at the middle, and its number says where in the round it is.
  if (uTube.w > .5 && aTone.w > -5.){ vOpen = -vec3(cos(aTone.w), sin(aTone.w), 0.); vSun = normalize(vOpen + uTube.xyz); }
  vec3 at = aC.xyz + q;
  if (uGrid.w > .5){ vWay = at; float l = length(at), r = length(at.xy); gl_Position = vec4(at.xy / max(r, 1e-6) * acos(clamp(at.z / l, -1., 1.)) / 3.14159, 1. - .1 / l, 1.); }
  else { vWay = at - vec3(0, 0, EYE); gl_Position = vec4(seen(vWay) * 2. * vec2(uRes.y / uRes.x, 1.), 1. - .16 / max(length(vWay), .08), 1.); }
}`;

const SKIN = close => `#version 300 es
precision highp float; precision highp int;
flat in vec4 vC, vAxis, vTone${close ? ', vN0, vN1, vN2, vN3, vN4, vN5' : ''}; flat in vec3 vSun, vOpen; in vec3 vRaw, vTurn, vWay; out vec4 o;
uniform vec2 uRes, uBlur; uniform vec4 uGrid; uniform vec3 uKey; uniform vec4 uShade[24]; uniform float uShades, uFront; // the lettering's shadow: middle and size
uniform vec3 uLamp, uKeyLamp; // how strong the light is, how much of it shines through, how bright the window is; where the window is
${AIR}
// Pressed against a neighbour: the skin is flat there, and turns away from it around the edge.
void press(inout vec3 q, inout vec3 n, vec4 o){ float l = length(o.xyz); if (o.w <= 0. || l > o.w + vC.w * 1.16) return; vec3 e = o.xyz / l; float h = (l * l + vC.w * vC.w - o.w * o.w) / (2. * l), k = .10 * vC.w, f = dot(q, e) - h, g = clamp((f + k) / (2. * k), 0., 1.); q -= e * (f > k ? f : f < -k ? 0. : (f + k) * (f + k) / (4. * k)); n = normalize(n + e * dot(n, e) * g / (1.03 - g)); }
// How much of what this spot could see is another balloon, and how much of the lamp it hides.
vec2 near(vec3 q, vec3 n, vec4 o){ if (o.w <= 0.) return vec2(1); vec3 v = o.xyz - q; float l = length(v), h = max(l / o.w, 1.), c = dot(n, v) / l, f = clamp((c * h + 1.) / (h + 1.), 0., 1.), b = dot(v, vSun), p = sqrt(max(l * l - b * b, 0.)); return vec2(1. - .92 * f * f / (h * h), b < 0. ? 1. : smoothstep(o.w * .62, o.w * 1.22, p)); }
void main(){
  if (uGrid.w > .5){ // stretched across the back of the mirror map
    vec2 p = gl_FragCoord.xy / uRes * 2. - 1.; float r = length(p), a = r * 3.14159; if (r > 1. || dot(normalize(vWay), vec3(p / max(r, 1e-6) * sin(a), cos(a))) < .97) discard; }
  vec3 q = vRaw, n = normalize(vTurn); vec2 k = vec2(1);
  ${close ? `press(q, n, vN0); press(q, n, vN1); press(q, n, vN2); press(q, n, vN3); press(q, n, vN4); press(q, n, vN5);
  k = near(q, n, vN0) * near(q, n, vN1) * near(q, n, vN2) * near(q, n, vN3) * near(q, n, vN4) * near(q, n, vN5);` : ''}
  vec3 at = vC.xyz + q, e = -normalize(vWay); float up = dot(n, uUp), high = dot(q, vOpen) / vC.w - vAxis.w, pile = smoothstep(-1.5, .7, high), ao = k.x * mix(.06, 1., pile), lit = k.y * mix(.15, 1., pile);
  ${close ? '' : '//'} for (int i = 0; i < int(uShades); i++){ vec3 v = uShade[i].xyz - at; float b = dot(v, vSun); if (b > 0.){ float p = sqrt(max(dot(v, v) - b * b, 0.)), w = uShade[i].w; lit *= mix(1., smoothstep(.0, w * 1.7 + .10 * b, p), .8); } }
  vec3 paint = vTone.rgb; float nv = max(dot(n, e), 0.), nl = dot(n, vSun);
  // where light can't reach directly it has bounced between balloons first, and each time it takes on more colour
  vec3 bounce = ao / (1. - paint * (1. - ao) * .80);
  float day = max((nl + .22) / 1.22, 0.); day *= mix(day, 1., .35); vec3 room = mix(uHaze, vec3(1), .25);
  vec3 light = room * (.05 + .20 * pow(max(up * .5 + .5, 0.), 1.5)) * bounce + vec3(1., .98, .95) * uLamp.x * day * mix(lit, 1., .06);
  // light from behind goes in, fills the inside, and comes out through the skin
  float back = max(dot(-n, vSun) * .5 + .5, 0.); vec3 deep = paint * (paint * .9 + .10);
  float in_ = (.05 + uLamp.y * back * back) * mix(ao, 1., .25) * mix(.25, 1., lit);
  // seen edge-on there's more rubber to look through
  vec3 col = paint * light * mix(.50, 1., pow(nv, .6)) + deep * in_ * mix(.7, 1., nv);
  // the knot and the neck: thick rubber
  float neck = smoothstep(1.02, 1.16, dot(q, vAxis.xyz) / vC.w); col *= 1. - .45 * neck;
  // the skin shines: a big soft window, a glow around it, and at the edges the room itself
  vec3 r = reflect(-e, n), sx = normalize(cross(vec3(0, 1, 0), uKeyLamp)), sy = cross(uKeyLamp, sx); float front = dot(r, uKeyLamp); vec2 w = vec2(dot(r, sx), dot(r, sy)) / max(front, .05), b = abs(w) - vec2(.20, .27); float d = length(max(b, 0.)) + min(max(b.x, b.y), 0.);
  float win = smoothstep(.10, -.10, d) * step(0., front) * (.62 + .38 * smoothstep(-.3, .3, w.y)), halo = pow(max(front, 0.), 14.) * .16, fres = .035 + .80 * pow(1. - nv, 5.), see = clamp(ao * 1.2 - .10, 0., 1.);
  col += (win * uLamp.z * (.55 + 3. * fres) + halo) * mix(.15, 1., k.y) * see * vec3(1., .985, .96) + sky(r) * fres * see * see;
  float far = length(vWay), fog = 1. - exp(-max(far - uAir.y, 0.) * uAir.x); col = mix(col, sky(-e), fog);
  o = vec4(col, uFront > .5 ? 1. : clamp(uBlur.x * abs(1. / max(far, .05) - 1. / EYE), 0., uBlur.y));
}`;

// The ribbon under a balloon: it hangs, sways, and curls up at its end.
const HANG = `#version 300 es
precision highp float; precision highp int;
layout(location = 0) in vec4 aFrom; layout(location = 1) in vec4 aLook; // where it's tied on and how long it is; colour and a number of its own
uniform vec2 uRes; uniform vec4 uGrid; uniform float uTime;
${AIR}
out vec3 vWay; out float vShine; flat out vec3 vTone;
vec3 bend(float s){
  float n = aLook.w, t = uTime, l = aFrom.w; vec3 x = normalize(cross(uUp, abs(uUp.x) < .8 ? vec3(1, 0, 0) : vec3(0, 0, 1))), y = cross(uUp, x); float a = n * 6.28, w = s * s;
  vec2 q = vec2(cos(a), sin(a)) * (.16 * sin(s * 3.1 - t * 1.6 + n * 17.) * s + .05 * sin(s * 7.3 - t * 2.7 + n * 31.) * s); q += .035 * smoothstep(.45, 1., s) * vec2(cos(s * 30. + n * 40.), sin(s * 30. + n * 40.));
  return aFrom.xyz + (-uUp * s * (1. - .10 * w) + x * q.x + y * q.y) * l;
}
void main(){
  float s = float(gl_VertexID / 2) / uGrid.y, side = float(gl_VertexID % 2) * 2. - 1.; vec3 at = bend(s), next = bend(s + .01), v = at - vec3(0, 0, EYE), v2 = next - vec3(0, 0, EYE); vWay = v; vTone = aLook.rgb;
  float turn = s * 14. + aLook.w * 20. + sin(uTime * 1.3 + aLook.w * 9.) * 1.5, far = max(length(v), .05); vShine = pow(abs(sin(turn)), 6.);
  if (uGrid.w > .5){ gl_Position = vec4(2., 2., 0., 1.); return; }
  vec2 p = seen(v), d = seen(v2) - p; d /= max(length(d), 1e-6); float wide = max(.0021 * mix(.35, 1., abs(cos(turn))) / far / WIDE, .60 / uRes.y);
  gl_Position = vec4((p + vec2(-d.y, d.x) * side * wide) * 2. * vec2(uRes.y / uRes.x, 1.), 1. - .16 / max(far, .08), 1.);
}`;
const RIBBON = `#version 300 es
precision highp float; in vec3 vWay; in float vShine; flat in vec3 vTone; out vec4 o; uniform vec2 uBlur;
${AIR}
void main(){ float far = length(vWay), fog = 1. - exp(-max(far - uAir.y, 0.) * uAir.x), thin = clamp(1.6 / far, 0., 1.); vec3 s = sky(vWay / far), c = vTone * (.10 + .95 * vShine) + s * .22; o = vec4(mix(c, s, 1. - (1. - fog) * mix(thin, 1., .35)), clamp(uBlur.x * abs(1. / max(far, .05) - 1. / EYE), 0., uBlur.y)); }`;

const breath = () => new Promise(done => setTimeout(done));
// The shortest way from one to the other on something that repeats.
const wrap = (d, size) => d - size * Math.round(d / size);
// Farther apart than "l"? Most are, and this is much quicker than measuring exactly.
const apart = (x, y, z, l) => x * x + y * y + z * z > l * l * 1.001;

// Balloons pushed apart until they only just squeeze each other, on a square that repeats. "thick" lets them pile up.
// Takes a breath now and then, because something else is still on screen.
export async function settle(count, size, thick, small, large, seed = 1) {
    let s = seed * 7919 + 13;
    const random = () => { s = Math.imul(s ^ s >>> 15, 0x2c1b3c6d) + 0x9e3779b9 | 0; const x = Math.imul(s ^ s >>> 13, 0x297a2d39); return ((x ^ x >>> 16) >>> 0) / 4294967296; };
    const at = new Float32Array(count * 4);
    for (let i = 0; i < count; i++)
        at.set([random() * size, (random() - 0.5) * thick, random() * size, small + (large - small) * random() ** 1.4], i * 4);
    let pairs = [];
    for (let turn = 0; turn < 260; turn++) {
        if (turn % 20 === 0) {
            await breath();
            pairs = [];
            for (let i = 0; i < count; i++) {
                for (let j = i + 1; j < count; j++) {
                    const dx = wrap(at[j * 4] - at[i * 4], size), dz = wrap(at[j * 4 + 2] - at[i * 4 + 2], size), reach = at[i * 4 + 3] + at[j * 4 + 3] + 0.12;
                    if (dx * dx + dz * dz < reach * reach)
                        pairs.push(i, j);
                }
            }
        }
        for (let p = 0; p < pairs.length; p += 2) {
            const i = pairs[p] * 4, j = pairs[p + 1] * 4, dx = wrap(at[j] - at[i], size), dy = at[j + 1] - at[i + 1], dz = wrap(at[j + 2] - at[i + 2], size), least = (at[i + 3] + at[j + 3]) * 0.90;
            if (apart(dx, dy, dz, least))
                continue;
            const l = Math.hypot(dx, dy, dz) || 1e-4, over = least - l;
            if (over <= 0)
                continue;
            const k = over * 0.42 / l, a = at[j + 3] / (at[i + 3] + at[j + 3]);
            at[i] -= dx * k * a; at[i + 1] -= dy * k * a * 0.8; at[i + 2] -= dz * k * a;
            at[j] += dx * k * (1 - a); at[j + 1] += dy * k * (1 - a) * 0.8; at[j + 2] += dz * k * (1 - a);
        }
        for (let i = 0; i < count; i++)
            at[i * 4 + 1] *= 0.985;
    }
    // Everyone's closest neighbours: number, and how many squares over they are.
    const near = new Int16Array(count * NEAR * 3).fill(-1);
    for (let i = 0; i < count; i++) {
        if (i % 60 === 0)
            await breath();
        const all = [];
        for (let j = 0; j < count; j++) {
            for (const sx of [-1, 0, 1]) {
                for (const sz of [-1, 0, 1]) {
                    if (i === j && !sx && !sz)
                        continue;
                    const dx = at[j * 4] + sx * size - at[i * 4], dy = at[j * 4 + 1] - at[i * 4 + 1], dz = at[j * 4 + 2] + sz * size - at[i * 4 + 2];
                    if (apart(dx, dy, dz, at[i * 4 + 3] + at[j * 4 + 3] + 0.12))
                        continue;
                    const d = Math.hypot(dx, dy, dz) - at[i * 4 + 3] - at[j * 4 + 3];
                    if (d < 0.12)
                        all.push([d, j, sx, sz]);
                }
            }
        }
        all.sort((a, b) => a[0] - b[0]).slice(0, NEAR).forEach((v, n) => near.set(v.slice(1), (i * NEAR + n) * 3));
    }
    return { count, size, at, near, random };
}

// Points spread out evenly in a box that repeats in all three directions, none closer together than "gap".
export function spread(count, size, gap, seed = 1) {
    let s = seed * 104729 + 7;
    const random = () => { s = Math.imul(s ^ s >>> 15, 0x2c1b3c6d) + 0x9e3779b9 | 0; const x = Math.imul(s ^ s >>> 13, 0x297a2d39); return ((x ^ x >>> 16) >>> 0) / 4294967296; };
    const [w, h, d] = size, at = Float64Array.from({ length: count * 3 }, (_, i) => random() * size[i % 3]);
    let pairs = [];
    for (let turn = 0; turn < 40; turn++) {
        // Only those that are close can meet in the next few turns.
        if (turn % 8 === 0) {
            pairs = [];
            for (let i = 0; i < count * 3; i += 3) {
                for (let j = i + 3; j < count * 3; j += 3) {
                    if (!apart(wrap(at[j] - at[i], w), wrap(at[j + 1] - at[i + 1], h), wrap(at[j + 2] - at[i + 2], d), gap * 1.6))
                        pairs.push(i, j);
                }
            }
        }
        for (let p = 0; p < pairs.length; p += 2) {
            const i = pairs[p], j = pairs[p + 1];
            let x = wrap(at[j] - at[i], w), y = wrap(at[j + 1] - at[i + 1], h), z = wrap(at[j + 2] - at[i + 2], d);
            const l = Math.hypot(x, y, z) || 1e-4;
            if (l >= gap)
                continue;
            x = x / l * (gap - l) * 0.5; y = y / l * (gap - l) * 0.5; z = z / l * (gap - l) * 0.5;
            at[i] -= x; at[i + 1] -= y; at[i + 2] -= z;
            at[j] += x; at[j + 1] += y; at[j + 2] += z;
        }
    }
    return Array.from({ length: count }, (_, i) => [...size.map((v, k) => at[i * 3 + k] - v * Math.floor(at[i * 3 + k] / v)), random()]);
}

const VECS = 3 + NEAR, MOST = 3000;

export function balloons(gl) {
    const ribbon = program(gl, RIBBON, 'ribbons', HANG), ties = stamps(gl, new Float32Array(8), 2, weave(gl, 1, TURNS)), tied = new Float32Array(1200 * 8);
    const skin = program(gl, SKIN(true), 'balloons', SHAPE(true)), plain = program(gl, SKIN(false), 'far balloons', SHAPE(false));
    // The closer, the smoother. Far ones have no knot and don't know their neighbours.
    const kinds = [[52, 26, 5, VECS], [32, 16, 5, VECS], [14, 8, 0, 3]].map(([a, b, c, vecs]) => ({ grid: [a, b, c], vecs, prog: vecs > 3 ? skin : plain, front: false, set: stamps(gl, new Float32Array(vecs * 4), vecs, weave(gl, a, b + c)), rows: new Float32Array(MOST * vecs * 4), far: new Float32Array(MOST), out: new Float32Array(MOST * vecs * 4), n: 0 }));
    kinds.push({ ...kinds[0], front: true, set: stamps(gl, new Float32Array(VECS * 4), VECS, weave(gl, 40, 25)), grid: [40, 20, 5], rows: new Float32Array(16 * VECS * 4), far: new Float32Array(16), out: new Float32Array(16 * VECS * 4) });
    const rough = weave(gl, 16, 9); // enough for a mirror
    const SHELVES = 96, shelf = new Int32Array(SHELVES + 1);
    let hung = 0, latest = null;
    return {
        clear() {
            hung = 0;
            kinds.forEach(k => { k.n = 0; });
        },
        // One more: middle, size, the way its knot points, how high it lies in the pile, colour, and where in the
        // round of a shaft it is (-9: it isn't part of a wall).
        // Returns where its neighbours go, or null if it's too far away for that to matter.
        // "front": it's between the lens and the lettering, and drawn on top of everything.
        add(x, y, z, r, ax, ay, az, level, red, green, blue, round, front = false) {
            // Out of focus nobody sees corners, so those can do with fewer.
            const d = Math.max(Math.hypot(x, y, z - EYE) - r, 0.05), size = r / d * (1 - 0.4 * Math.min(1, Math.abs(1 / d - 1 / EYE) * 2.5)), kind = kinds[front ? 3 : size > 0.16 ? 0 : size > 0.05 ? 1 : 2];
            if (kind.n >= kind.far.length)
                return null;
            const o = kind.n * kind.vecs * 4, to = kind.rows;
            kind.far[kind.n++] = d;
            to[o] = x; to[o + 1] = y; to[o + 2] = z; to[o + 3] = r;
            to[o + 4] = ax; to[o + 5] = ay; to[o + 6] = az; to[o + 7] = level;
            to[o + 8] = red; to[o + 9] = green; to[o + 10] = blue; to[o + 11] = round;
            latest = to;
            latest.last = o;
            if (kind.vecs === 3)
                return null;
            to.fill(0, o + 12, o + VECS * 4);
            return to.subarray(o + 12, o + VECS * 4);
        },
        // A ribbon for the balloon that was just added.
        tie(long, red, green, blue, seed) {
            if (hung >= 1200)
                return;
            const o = latest.last, r = latest[o + 3] * 1.27, p = hung++ * 8;
            tied[p] = latest[o] + latest[o + 4] * r; tied[p + 1] = latest[o + 1] + latest[o + 5] * r; tied[p + 2] = latest[o + 2] + latest[o + 6] * r; tied[p + 3] = long;
            tied[p + 4] = red; tied[p + 5] = green; tied[p + 6] = blue; tied[p + 7] = seed;
        },
        // Hand them to the graphics card, closest first, so that hidden ones cost nothing.
        pack() {
            for (const kind of kinds) {
                const { n, far, rows, out } = kind, step = kind.vecs * 4;
                if (!n)
                    continue;
                shelf.fill(0);
                const place = d => Math.min(SHELVES - 1, d * 10 | 0);
                for (let i = 0; i < n; i++)
                    shelf[place(far[i]) + 1]++;
                for (let i = 0; i < SHELVES; i++)
                    shelf[i + 1] += shelf[i];
                for (let i = 0; i < n; i++) {
                    let a = i * step, b = shelf[place(far[i])]++ * step;
                    for (const end = a + step; a < end;)
                        out[b++] = rows[a++];
                }
                kind.set.update(out.subarray(0, n * step));
            }
            if (hung)
                ties.update(tied.subarray(0, hung * 8));
            return [...kinds.map(k => k.n), hung];
        },
        get front() {
            return kinds[3].n;
        },
        draw(uniforms, all = false, front = false) {
            for (const [i, kind] of kinds.entries()) {
                // Mirrors are too small to show the far ones.
                if (!kind.n || kind.front !== front || all && i > 1)
                    continue;
                apply(gl, kind.prog, { ...uniforms, uGrid: all ? [16, 9, 0, 1] : [...kind.grid, 0] });
                kind.set.draw(0, 0, kind.n, all ? rough : undefined);
            }
            if (hung && !all && !front) {
                apply(gl, ribbon, { ...uniforms, uGrid: [1, TURNS, 0, 0] });
                ties.draw(0, 0, hung);
            }
        },
    };
}
