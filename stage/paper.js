// Photographic paper. Every sheet is a net of points that obeys gravity, air, its own stiffness and friction, so
// it bends, slaps down and swings like the real thing. One lamp lights it, and every sheet throws a shadow.

import { HEAD } from './styles/common.js';
import { program, apply, stamps, weave } from './gl.js';

export const NX = 9, NY = 11, POINTS = NX * NY, MOST = 40, WORDS = 8, STOCK = 10;
const WIDE = 2048, HIGH = 1024;

// ---- How paper moves ----

// Which points hold on to each other, and how hard. Neighbours can't come apart; points further away keep it stiff.
const TIES = [];
for (const [dx, dy, k] of [[1, 0, 1], [0, 1, 1], [1, 1, 0.8], [1, -1, 0.8], [2, 0, 0.7], [0, 2, 0.7], [4, 0, 0.26], [0, 5, 0.24]]) {
    for (let y = 0; y < NY; y++) {
        for (let x = 0; x < NX; x++) {
            if (x + dx < NX && y + dy < NY && y + dy >= 0)
                TIES.push([y * NX + x, (y + dy) * NX + x + dx, dx, dy, k]);
        }
    }
}
const FROM = Int32Array.from(TIES, t => t[0] * 3), TO = Int32Array.from(TIES, t => t[1] * 3), HARD = Float64Array.from(TIES, t => t[4] * 0.5);

export class Sheet {
    // Half its width and half its height.
    constructor(w, h) {
        this.w = w;
        this.h = h;
        this.at = new Float64Array(POINTS * 3);
        this.was = new Float64Array(POINTS * 3);
        this.long = Float64Array.from(TIES, ([, , dx, dy]) => Math.hypot(dx * 2 * w / (NX - 1), dy * 2 * h / (NY - 1)));
        this.pins = [];
        this.floor = null;
    }

    // Lay it out flat. "right" and "up" are the directions of its sides, "speed" is how fast it already moves.
    place(c, right, up, speed = [0, 0, 0], turn = [0, 0, 0], dt = 1 / 240) {
        for (let y = 0; y < NY; y++) {
            for (let x = 0; x < NX; x++) {
                const a = (x / (NX - 1) * 2 - 1) * this.w, b = (1 - y / (NY - 1) * 2) * this.h, o = (y * NX + x) * 3, r = [0, 1, 2].map(k => right[k] * a + up[k] * b);
                const v = [speed[0] + turn[1] * r[2] - turn[2] * r[1], speed[1] + turn[2] * r[0] - turn[0] * r[2], speed[2] + turn[0] * r[1] - turn[1] * r[0]];
                for (let k = 0; k < 3; k++) {
                    this.at[o + k] = c[k] + r[k];
                    this.was[o + k] = this.at[o + k] - v[k] * dt;
                }
            }
        }
        return this;
    }

    // Push it out of shape a little, so it doesn't fall like a board.
    warp(f) {
        for (let i = 0; i < POINTS; i++) {
            const d = f(i % NX / (NX - 1) * 2 - 1, 1 - Math.floor(i / NX) / (NY - 1) * 2);
            for (let k = 0; k < 3; k++) {
                this.at[i * 3 + k] += d[k];
                this.was[i * 3 + k] += d[k];
            }
        }
        return this;
    }

    // A moment further. "air": how much the air holds it back, broadside on. "wind(x, y, z)": push from the side.
    step(dt, { gravity = [0, 0, -30], air = 0.10, keep = 0.999, wind = null, grip = 0.10, rounds = 5 } = {}) {
        const { at, was, long, pins, floor } = this, g = dt * dt;
        for (let y = 0; y < NY; y++) {
            for (let x = 0; x < NX; x++) {
                const o = (y * NX + x) * 3, l = (y * NX + Math.max(x - 1, 0)) * 3, r = (y * NX + Math.min(x + 1, NX - 1)) * 3, a = (Math.max(y - 1, 0) * NX + x) * 3, b = (Math.min(y + 1, NY - 1) * NX + x) * 3;
                const ux = at[r] - at[l], uy = at[r + 1] - at[l + 1], uz = at[r + 2] - at[l + 2], wx = at[a] - at[b], wy = at[a + 1] - at[b + 1], wz = at[a + 2] - at[b + 2];
                let nx = uy * wz - uz * wy, ny = uz * wx - ux * wz, nz = ux * wy - uy * wx;
                const n = 1 / (Math.sqrt(nx * nx + ny * ny + nz * nz) || 1);
                nx *= n; ny *= n; nz *= n;
                let vx = (at[o] - was[o]) * keep, vy = (at[o + 1] - was[o + 1]) * keep, vz = (at[o + 2] - was[o + 2]) * keep;
                let blow = vx * nx + vy * ny + vz * nz;
                if (wind) {
                    const f = wind(at[o], at[o + 1], at[o + 2]);
                    blow -= (f[0] * nx + f[1] * ny + f[2] * nz) * dt;
                }
                blow *= air;
                vx -= nx * blow; vy -= ny * blow; vz -= nz * blow;
                was[o] = at[o]; was[o + 1] = at[o + 1]; was[o + 2] = at[o + 2];
                at[o] += vx + gravity[0] * g; at[o + 1] += vy + gravity[1] * g; at[o + 2] += vz + gravity[2] * g;
            }
        }
        const count = HARD.length;
        for (let turn = 0; turn < rounds; turn++) {
            for (let t = 0; t < count; t++) {
                const a = FROM[t], b = TO[t], dx = at[b] - at[a], dy = at[b + 1] - at[a + 1], dz = at[b + 2] - at[a + 2], k = (1 - long[t] / (Math.sqrt(dx * dx + dy * dy + dz * dz) + 1e-9)) * HARD[t];
                at[a] += dx * k; at[a + 1] += dy * k; at[a + 2] += dz * k;
                at[b] -= dx * k; at[b + 1] -= dy * k; at[b + 2] -= dz * k;
            }
            for (const [i, x, y, z] of pins) {
                at[i * 3] = x; at[i * 3 + 1] = y; at[i * 3 + 2] = z;
            }
        }
        if (floor === null)
            return;
        for (let o = 0; o < POINTS * 3; o += 3) {
            if (at[o + 2] < floor) {
                at[o + 2] = floor;
                was[o + 2] = floor + (at[o + 2] - was[o + 2]) * 0.12;
                was[o] += (at[o] - was[o]) * grip;
                was[o + 1] += (at[o + 1] - was[o + 1]) * grip;
            }
        }
    }


    // Let it happen once and keep every moment. It's then moved as a whole, so it comes to rest right at "to",
    // turned by "angle".
    record(steps, dt, options, { to = null, angle = 0, every = 2, pins = null } = {}) {
        this.take = { i: 0, steps, dt, options, to, angle, every, pins, frames: [] };
        return this;
    }

    // Works on the recording until "until" (a performance.now() time). True when it's finished.
    work(until = Infinity) {
        const k = this.take;
        if (!k)
            return true;
        for (; k.i <= k.steps; k.i++) {
            if (k.i % 8 === 0 && performance.now() > until)
                return false;
            if (k.i % k.every === 0)
                k.frames.push(Float32Array.from(this.at));
            if (k.pins)
                this.pins = k.pins(k.i * k.dt);
            this.step(k.dt, k.options);
        }
        if (k.to) {
            const [cx, cy] = this.middle, a = k.angle - this.angle, c = Math.cos(a), s = Math.sin(a);
            for (const f of k.frames) {
                for (let o = 0; o < POINTS * 3; o += 3) {
                    const x = f[o] - cx, y = f[o + 1] - cy;
                    f[o] = k.to[0] + x * c - y * s;
                    f[o + 1] = k.to[1] + x * s + y * c;
                }
            }
        }
        this.frames = k.frames;
        this.pace = k.dt * k.every;
        this.take = null;
        if (k.to) {
            // Whatever is still bent when it has landed settles until it lies flat, just where it belongs.
            const c = Math.cos(k.angle), s = Math.sin(k.angle), from = this.landed / this.pace;
            for (let i = Math.ceil(from); i < k.frames.length; i++) {
                const f = k.frames[i], u = Math.min((i - from) * this.pace / 0.24, 1), m = u * u * (3 - 2 * u);
                for (let p = 0; p < POINTS; p++) {
                    const a = (p % NX / (NX - 1) * 2 - 1) * this.w, b = (1 - Math.floor(p / NX) / (NY - 1) * 2) * this.h, o = p * 3;
                    f[o] += (k.to[0] + a * c - b * s - f[o]) * m;
                    f[o + 1] += (k.to[1] + a * s + b * c - f[o + 1]) * m;
                    f[o + 2] += (this.floor - f[o + 2]) * m;
                }
            }
        }
        return true;
    }

    // When it first lies flat on the floor, in seconds from the start.
    get landed() {
        const i = this.frames.findIndex(f => {
            let high = 0;
            for (let o = 2; o < POINTS * 3; o += 3)
                high += f[o];
            return high / POINTS < this.floor + 0.025;
        });
        return Math.max(i, 0) * this.pace;
    }

    // Take the shape it had this many seconds in, and remember the one from a moment before.
    show(t, moment = 1 / 60) {
        this.old ??= new Float64Array(POINTS * 3);
        this.pose(t - moment, this.old);
        this.pose(t, this.at);
        return this;
    }

    pose(t, at) {
        const { frames } = this, k = Math.min(Math.max(t / this.pace, 0), frames.length - 1), i = Math.min(Math.floor(k), frames.length - 2), f = k - i, a = frames[i], b = frames[i + 1];
        for (let o = 0; o < POINTS * 3; o++)
            at[o] = a[o] + (b[o] - a[o]) * f;
    }

    get middle() {
        const m = (POINTS >> 1) * 3;
        return [this.at[m], this.at[m + 1], this.at[m + 2]];
    }

    // The direction its lines of text run in, seen from above.
    get angle() {
        const a = (NY >> 1) * NX * 3, b = a + (NX - 1) * 3;
        return Math.atan2(this.at[b + 1] - this.at[a + 1], this.at[b] - this.at[a]);
    }
}

// ---- Camera, lamp and paper, for every shader in the room ----

export const EYE = `
uniform vec3 uEye, uAhead, uRight, uUp; uniform vec3 uView; // the camera; how long its lens is, how wide the picture, 1 = seen by the lamp
uniform vec2 uFocus; // how far away it's sharp, and how wide the lens is open
uniform vec3 uPlane; // which way things get blurry. A lens can be tilted, so a whole table is sharp from front to back.
vec4 put(vec3 p){ vec3 v = p - uEye; float z = dot(v, uAhead); return vec4(dot(v, uRight) * uView.x / uView.y, dot(v, uUp) * uView.x, z * 1.0025 - .1001, z); }
// The same for the camera a moment ago.
uniform vec3 uEyeWas, uAheadWas, uRightWas, uUpWas; uniform vec2 uViewWas;
vec4 was(vec3 p){ vec3 v = p - uEyeWas; float z = dot(v, uAheadWas); return vec4(dot(v, uRightWas) * uViewWas.x / uViewWas.y, dot(v, uUpWas) * uViewWas.x, z * 1.0025 - .1001, z); }
// How much a point is smeared, in screen heights. Negative: it's in front of what the camera looks at.
float smear(vec3 p){ vec3 v = p - uEye; float z = max(dot(v, uAhead), .02); return clamp(uFocus.y * uView.x * dot(v - uAhead * uFocus.x, uPlane) / (uFocus.x * z), -.05, .05); }
`;

export const LAMP = `
uniform vec3 uLampAt, uLampAhead, uLampRight, uLampUp; uniform vec4 uLampIs; // half its width and height, how strong, how strong the room around it
uniform float uLampView; uniform sampler2D uShadow; uniform vec3 uAir; // haze: how thick for the lamp, and for the enlarger
uniform vec3 uProjAt, uProjAhead, uProjRight, uProjUp; uniform vec4 uProjIs; // the enlarger: half its width and height one step away, how strong, how big its lens is
uniform sampler2D uProjShadow, uSlide; // what's in its light, and the picture it throws
uniform vec3 uAccent, uKey;
// The lamp has one color, so the whole room has. Only film gives up when it gets too bright, and goes pale.
vec3 safe(float l){ float hot = max(l - .55, 0.); return uAccent * l + mix(uAccent, vec3(1., .74, .46), .50) * hot * hot / (hot + 1.1) * .95; }
float dice(vec2 p){ return fract(52.9829189 * fract(dot(p, vec2(.06711056, .00583715)))); }
// How much of the lamp a point can see. What's close to it throws a hard shadow, what's far away a soft one.
float seesLamp(vec3 p, vec3 n){
  vec3 v = p + n * .006 - uLampAt; float z = dot(v, uLampAhead); if (z < .05) return 0.; vec2 q = vec2(dot(v, uLampRight), dot(v, uLampUp)) / z * uLampView * .5 + .5; if (min(q.x, q.y) < .01 || max(q.x, q.y) > .99) return 1.;
  float turn = dice(gl_FragCoord.xy) * 6.283, a = 0., c = 0., wide = uLampIs.x * uLampView * .5;
  for (int i = 0; i < 9; i++){ float r = sqrt((float(i) + .5) / 9.), w = float(i) * 2.39996 + turn, d = textureLod(uShadow, q + vec2(cos(w), sin(w)) * r * wide * .55 / z, 0.).r; if (d < z - .010){ a += d; c += 1.; } }
  if (c < .5) return 1.; a /= c; float soft = clamp((z - a) / a * wide / z, .0008, .06), s = 0.;
  for (int i = 0; i < 14; i++){ float r = sqrt((float(i) + .5) / 14.), w = float(i) * 2.39996 + turn; s += step(z - .008 - soft * .35, textureLod(uShadow, q + vec2(cos(w), sin(w)) * r * soft, 0.).r); }
  return s / 14.;
}
// Light that falls on a surface straight from the lamp.
float falls(vec3 p, vec3 n){ vec3 v = uLampAt - p; float d = dot(v, v), l = inversesqrt(d); v *= l; return uLampIs.z * max((dot(n, v) + .10) / 1.10, 0.) * pow(max(dot(-v, uLampAhead), 0.), 1.4) / d; }
// The lamp itself, as something shiny sees it.
float shines(vec3 p, vec3 r, float rough){
  float k = dot(r, uLampAhead); if (k > -.02) return 0.; float t = dot(uLampAt - p, uLampAhead) / k; if (t < 0.) return 0.; vec3 q = p + r * t - uLampAt; float small = min(uLampIs.x, uLampIs.y), soft = rough * t / small, d = length(vec2(dot(q, uLampRight), dot(q, uLampUp)) / uLampIs.xy);
  // a round glass with a bulb behind it: brightest in the middle
  return smoothstep(1. + soft, 1. - soft, d) * mix(1., .35 + 1.3 * exp(-d * d * 3.5), 1. / (1. + soft * 2.)) / (1. + soft) + .10 * exp(-max(d - 1., 0.) * small * 2.2);
}
// The picture in the enlarger's light at a point: where it would land, and how far away that is.
vec3 thrown(vec3 p){ vec3 v = p - uProjAt; float z = dot(v, uProjAhead); return vec3(vec2(dot(v, uProjRight), dot(v, uProjUp)) / max(z, .01) / uProjIs.xy * .5 + .5, z); }
vec3 gold(vec3 p, vec3 n, float back){
  if (uProjIs.z <= 0.) return vec3(0); vec3 q = thrown(p + n * .004); if (q.z < .05 || min(q.x, q.y) < 0. || max(q.x, q.y) > 1.) return vec3(0); vec3 v = normalize(uProjAt - p); float face = mix(max(dot(n, v), 0.), max(-dot(n, v), 0.) * .25, back); if (face <= 0.) return vec3(0);
  float s = 0., turn = dice(gl_FragCoord.yx) * 6.283; for (int i = 0; i < 6; i++){ float r = sqrt((float(i) + .5) / 6.), w = float(i) * 2.39996 + turn; s += step(q.z - .012, textureLod(uProjShadow, q.xy + vec2(cos(w), sin(w)) * r * uProjIs.w, 0.).r); }
  return textureLod(uSlide, q.xy, 0.).rgb * uProjIs.z * face * s / 6. / (q.z * q.z);
}
// Red smoke between the camera and a point.
float haze(vec3 eye, vec3 way, float far){ vec3 q = eye - uLampAt; float b = dot(way, q), h = sqrt(max(dot(q, q) - b * b, 1e-4)); return uAir.x * uLampIs.z * (atan((far + b) / h) - atan(b / h)) / h; }
`;

const FACE = `#version 300 es
precision highp float; precision highp int;
layout(location = 0) in vec4 aA; layout(location = 1) in vec4 aB; // row in the net, print on it, print on the back, how developed; curl along both sides, gloss, brightness
uniform sampler2D uNet; uniform vec4 uMesh; ${EYE}
out vec3 vAt, vTurn; out vec2 vUv; flat out vec4 vA, vB;
#ifdef MOVES
out vec4 vNow, vThen;
#endif
int shift = 0;
vec3 knot(int x, int y){ return texelFetch(uNet, ivec2(y * ${NX} + x, int(aA.x + .5) + shift), 0).xyz; }
// beyond the edge it goes on straight
vec3 net(int x, int y){ int cx = clamp(x, 0, ${NX - 1}), cy = clamp(y, 0, ${NY - 1}); vec3 p = knot(cx, cy); if (x != cx) p += p - knot(cx + (x < 0 ? 1 : -1), cy); if (y != cy) p += p - knot(cx, cy + (y < 0 ? 1 : -1)); return p; }
vec4 curve(float t){ return vec4(((-.5 * t + 1.) * t - .5) * t, (1.5 * t - 2.5) * t * t + 1., ((-1.5 * t + 2.) * t + .5) * t, (.5 * t - .5) * t * t); }
vec4 steep(float t){ return vec4((-1.5 * t + 2.) * t - .5, (4.5 * t - 5.) * t, (-4.5 * t + 4.) * t + .5, (1.5 * t - 1.) * t); }
void main(){
  int w = int(uMesh.x + .5); vec2 uv = vec2(gl_VertexID % (w + 1), gl_VertexID / (w + 1)) / uMesh.xy, g = uv * vec2(${NX - 1}, ${NY - 1}); ivec2 c = ivec2(min(floor(g), vec2(${NX - 2}, ${NY - 2}))); vec2 f = g - vec2(c); vec4 a = curve(f.x), b = curve(f.y), da = steep(f.x), db = steep(f.y); vec3 p = vec3(0), x = vec3(0), y = vec3(0);
  for (int j = 0; j < 4; j++) for (int i = 0; i < 4; i++){ vec3 q = net(c.x + i - 1, c.y + j - 1); p += q * a[i] * b[j]; x += q * da[i] * b[j]; y -= q * a[i] * db[j]; }
  // paper that has dried is never quite flat
  vec2 e = uv * 2. - 1.; vec3 n = normalize(cross(x, y)); float lx = length(x) * ${(NX - 1) / 2}., ly = length(y) * ${(NY - 1) / 2}.; p += n * (aB.x * e.x * e.x * abs(e.x) + aB.y * e.y * e.y * abs(e.y)); x += n * aB.x * 3. * e.x * abs(e.x) / ${(NX - 1) / 2}.; y -= n * aB.y * 3. * e.y * abs(e.y) / ${(NY - 1) / 2}.;
  vAt = p; vTurn = cross(x, y); vUv = uv; vA = aA; vB = aB; gl_Position = put(p);
#ifdef MOVES
  // where the same spot was a moment ago
  shift = ${MOST}; vec3 old = vec3(0); for (int j = 0; j < 4; j++) for (int i = 0; i < 4; i++) old += net(c.x + i - 1, c.y + j - 1) * a[i] * b[j];
  vNow = gl_Position; vThen = was(old);
#endif
}`;

const DEEP = `#version 300 es
precision highp float; in vec3 vAt; out vec4 o; ${EYE}
void main(){ o = vec4(dot(vAt - uEye, uAhead), 0., 0., 1.); }`;

// How fast something moves across the picture.
export const MOVES = `#version 300 es
precision highp float; in vec4 vNow, vThen; out vec4 o; uniform float uShutter;
void main(){ vec2 v = vThen.w < .05 ? vec2(0) : (vNow.xy / vNow.w - vThen.xy / vThen.w) * .5 * uShutter; float l = length(v); o = vec4(v * min(1., .08 / max(l, 1e-4)), vNow.w, 1.); }`;

const GLOSS = `#version 300 es
precision highp float; precision highp int; precision highp sampler2DArray;
in vec3 vAt, vTurn; in vec2 vUv; flat in vec4 vA, vB; out vec4 o;
uniform sampler2DArray uPrints; uniform vec2 uRes; uniform float uBackLight; ${EYE}${LAMP}
void main(){
  vec3 n = normalize(vTurn), way = normalize(vAt - uEye); bool back = dot(n, way) > 0.; if (back) n = -n;
  float layer = back ? vA.z : vA.y; vec2 uv = back ? vec2(1. - vUv.x, vUv.y) : vUv; vec4 k = layer < 0. ? vec4(0) : texture(uPrints, vec3(uv, layer)); float black = k.r;
  // the other side shows faintly when there's light behind it
  float other = back ? vA.y : vA.z, ghost = other < 0. ? 0. : textureLod(uPrints, vec3(1. - uv.x, uv.y, other), 2.).r;
  float sees = seesLamp(vAt, n), light = falls(vAt, n) * sees, room = uLampIs.w * (.6 + .4 * n.z), through = falls(vAt, -n) * .20 * (1. - .75 * ghost);
  float paper = mix(.90, .018, pow(black, .85)), l = paper * (light + room + through) * vB.w;
  // gloss: the lamp slides over it, and the dark room lies on top of it
  float nv = max(dot(n, -way), 0.), f = .045 + .955 * pow(1. - nv, 5.); vec3 r = reflect(way, n); l += f * (shines(vAt, r, vB.z) * uLampIs.z * 6. * mix(.25, 1., sees) + uLampIs.w * .8);
  float far = distance(vAt, uEye); l += haze(uEye, way, far);
  vec3 g = (gold(vAt, n, 0.) + gold(vAt, n, 1.) * (1. - .8 * ghost)) * paper * vB.w;
  o = vec4(safe(l) + g, smear(vAt));
}`;

// ---- What's printed on it ----

// How black the paper gets.
const PRINT = `${HEAD}
uniform vec4 uCell;  // half the size of the sheet, what kind of print, a number of its own
uniform vec4 uPart;  // its words: their middle and half their size, measured on the line
uniform vec3 uCrop;  // the part of the cover: middle and zoom
uniform vec3 uFit;   // how much bigger the words are on paper than in the line, and where they sit on it
uniform vec2 uOnly;  // the first and last word that may be seen
uniform float uGrainy;
uniform vec3 uTones; // the cover's darkest and lightest tone, and a curve between them
float rect(vec2 q, vec2 h, float r){ vec2 e = abs(q) - h + r; return length(max(e, 0.)) + min(max(e.x, e.y), 0.) - r; }
// The record's cover the way black-and-white film would have seen it.
float shot(vec2 uv, float soft){
  uv.y = 1. - uv.y; uv = abs(fract(uv * .5) * 2. - 1.); uv = 1. - uv; float l = pow(dot(textureLod(uArt, clamp(uv, .002, .998), soft).rgb, vec3(.36, .50, .14)), .4545); l = pow(clamp((l - uTones.x) / (uTones.y - uTones.x), 0., 1.), uTones.z); return mix(.02, .98, mix(l, l * l * (3. - 2. * l), .7));
}
// A few words of the line, cut out of it: how far the nearest letter is, on paper.
float letters(vec2 q){ vec2 p = (q - uFit.yz) / uFit.x, h = uPart.zw + .012, c = clamp(p, -h, h), uv = (uPart.xy + c) / uBox.zw + .5; uv.y = 1. - uv.y; vec4 s = textureLod(uLine, clamp(uv, .002, .998), 0.); float d = s.r * uBox.z; if (s.g < uOnly.x - .5 || s.g > uOnly.y + .5) d = max(d, .02); return (d + length(p - c)) * uFit.x; }
void main(){
  vec2 q = (gl_FragCoord.xy / uRes * 2. - 1.) * uCell.xy; q.y = -q.y; float kind = uCell.z, seed = uCell.w, px = 2. * max(uCell.x / uRes.x, uCell.y / uRes.y), aa = px * 1.1;
  vec2 half_ = uCell.xy - .045; float rough = fbm3(q * 34. + seed * 9.) - .5, e = rect(q, half_, .010) + .0022 * rough, frame = smoothstep(aa, -aa, e), line = smoothstep(.0035 + aa, -aa, abs(e - .004) - .003);
  float side = max(half_.x, half_.y), l = shot(uCrop.xy + q / side * .5 / uCrop.z, log2(max(1024. * px / side * .5 / uCrop.z, 1.))), d = 0.;
  float in_ = 0., near = 0.; if (uPart.z > 0.){ float k = letters(q) + (noise(q * 95.) - .5) * .0014; in_ = smoothstep(aa, -aa, k); near = exp(-max(k, 0.) * 11.); }
  if (kind < .5) d = in_ * (.80 + .20 * smoothstep(.75, .1, l));                                     // the photo shows inside the letters
  else if (kind < 1.5) d = max(frame * (1. - in_) * mix(.80 + .20 * smoothstep(.85, .1, l), .97, .8 * near), line); // white letters in a dark photo, darkest around them
  else if (kind < 2.5){ float step_ = floor((q.x / half_.x * .5 + .5) * 5.); d = max(frame * mix(.02, .34, step_ / 4.) * (1. - .7 * l) * .9, in_ * .97); d = max(d, line * .8); }  // a test strip: longer and longer in the light
  else if (kind < 3.5) d = max(frame * (1. - l), line);                                              // just the photo
  else if (kind < 4.5){
    // a contact sheet: every picture of the film, side by side
    vec2 g = q / uCell.xy * vec2(2.5, 3.); vec2 id = floor(g + vec2(.5, 0.)), f = fract(g + vec2(.5, 0.)) - .5; vec2 h = hash2(id + seed * 17.); float s = shot(uCrop.xy + (h - .5) * .5 + f * vec2(.42, .30) * (1. + h.y), 3.), pic = smoothstep(.01, -.01, rect(f, vec2(.46, .36), .02));
    float hole = smoothstep(.01, -.01, rect(vec2(fract(f.x * 7.) - .5, (abs(f.y) - .43) * 6.), vec2(.24, .20), .08)); d = mix(.95 * (1. - hole), 1. - s, pic) * step(max(abs(q.x) - uCell.x, abs(q.y) - uCell.y) + .03, 0.);
  } else if (kind < 5.5) d = .0; else d = .96 * frame;                                                // fresh paper; or light got to it
  d += uGrainy * ((hash(gl_FragCoord.xy + seed * 91.) - .5) * .10 * d * (1.3 - d) + (noise(gl_FragCoord.xy * .37 + seed * 40.) - .5) * .08 * d * (1.25 - d));
  o = vec4(clamp(d, 0., 1.), 0., 0., 1.);
}`;

export function paper(gl) {
    const face = program(gl, GLOSS, 'paper', FACE), deep = program(gl, DEEP, 'paper shadows', FACE), print = program(gl, PRINT, 'prints'), moves = program(gl, MOVES, 'paper moves', FACE.replace('precision', '#define MOVES\nprecision'));
    const fine = [22, 28], set = stamps(gl, new Float32Array(8), 2, weave(gl, ...fine));
    const net = gl.createTexture(), shapes = new Float32Array(POINTS * MOST * 4), before = new Float32Array(POINTS * MOST * 4), rows = new Float32Array(MOST * 8);
    gl.bindTexture(gl.TEXTURE_2D, net);
    gl.texStorage2D(gl.TEXTURE_2D, 1, gl.RGBA32F, POINTS, MOST * 2);
    for (const [k, v] of [[gl.TEXTURE_MIN_FILTER, gl.NEAREST], [gl.TEXTURE_MAG_FILTER, gl.NEAREST], [gl.TEXTURE_WRAP_S, gl.CLAMP_TO_EDGE], [gl.TEXTURE_WRAP_T, gl.CLAMP_TO_EDGE]])
        gl.texParameteri(gl.TEXTURE_2D, k, v);
    // All prints in one stack of pictures: the words of this line and of the next one, then a stock of others.
    const levels = Math.floor(Math.log2(WIDE)) + 1, prints = gl.createTexture(), fb = gl.createFramebuffer(), sharp = gl.getExtension('EXT_texture_filter_anisotropic');
    gl.bindTexture(gl.TEXTURE_2D_ARRAY, prints);
    gl.texStorage3D(gl.TEXTURE_2D_ARRAY, levels, gl.R8, WIDE, HIGH, WORDS * 2 + STOCK);
    for (const [k, v] of [[gl.TEXTURE_MIN_FILTER, gl.LINEAR_MIPMAP_LINEAR], [gl.TEXTURE_MAG_FILTER, gl.LINEAR], [gl.TEXTURE_WRAP_S, gl.CLAMP_TO_EDGE], [gl.TEXTURE_WRAP_T, gl.CLAMP_TO_EDGE]])
        gl.texParameteri(gl.TEXTURE_2D_ARRAY, k, v);
    if (sharp)
        gl.texParameterf(gl.TEXTURE_2D_ARRAY, sharp.TEXTURE_MAX_ANISOTROPY_EXT, 8);
    let count = 0;
    return {
        // Make a few prints: [{ to, w, h, kind, seed, crop, part, fit }]. Their smaller copies are drawn the same way.
        make(jobs, common) {
            gl.bindFramebuffer(gl.FRAMEBUFFER, fb);
            for (const [j, level] of jobs.flatMap(j => Array.from({ length: levels }, (_, i) => [j, i]))) {
                const w = Math.max(1, WIDE >> level), h = Math.max(1, HIGH >> level);
                gl.framebufferTextureLayer(gl.FRAMEBUFFER, gl.COLOR_ATTACHMENT0, prints, level, j.to);
                gl.viewport(0, 0, w, h);
                apply(gl, print, { ...common, uGrainy: 0.5 ** level, uRes: [w, h], uCell: [j.w, j.h, j.kind, j.seed], uCrop: j.crop, uPart: j.part ?? [0, 0, 0, 0], uFit: [j.fit ?? 1, ...(j.move ?? [0, 0])], uOnly: j.only ?? [0, 99] });
                gl.drawArrays(gl.TRIANGLES, 0, 3);
            }
        },
        // Hand over the shapes: [{ sheet, was, front, back, curl, gloss, bright }]. "was" is the shape a moment ago, if it moved.
        load(list) {
            count = Math.min(list.length, MOST);
            for (let i = 0; i < count; i++) {
                const s = list[i], { at } = s.sheet, old = s.was ?? at;
                for (let p = 0, o = i * POINTS * 4; p < POINTS * 3; p += 3, o += 4) {
                    shapes[o] = at[p]; shapes[o + 1] = at[p + 1]; shapes[o + 2] = at[p + 2];
                    before[o] = old[p]; before[o + 1] = old[p + 1]; before[o + 2] = old[p + 2];
                }
                rows.set([i, s.front ?? -1, s.back ?? -1, 1, s.curl?.[0] ?? 0, s.curl?.[1] ?? 0, s.gloss ?? 0.10, s.bright ?? 1], i * 8);
            }
            if (!count)
                return;
            gl.bindTexture(gl.TEXTURE_2D, net);
            gl.texSubImage2D(gl.TEXTURE_2D, 0, 0, 0, POINTS, count, gl.RGBA, gl.FLOAT, shapes.subarray(0, POINTS * count * 4));
            gl.texSubImage2D(gl.TEXTURE_2D, 0, 0, MOST, POINTS, count, gl.RGBA, gl.FLOAT, before.subarray(0, POINTS * count * 4));
            set.update(rows.subarray(0, count * 8));
        },
        draw(uniforms, kind = 'paper') {
            if (!count)
                return;
            const prog = { paper: face, shadow: deep, moves }[kind];
            apply(gl, prog, { ...uniforms, uNet: { tex: net }, uMesh: [...fine, 0, 0] });
            if (kind === 'paper') {
                gl.activeTexture(gl.TEXTURE0 + 7);
                gl.bindTexture(gl.TEXTURE_2D_ARRAY, prints);
                gl.uniform1i(prog.loc.uPrints, 7);
                gl.activeTexture(gl.TEXTURE0);
            }
            set.draw(0, 0, count);
        },
        prints,
    };
}
