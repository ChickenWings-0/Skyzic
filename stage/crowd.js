// Two thousand people in front of a stage, and the one they came for.
//
// The crowd is made of cut-outs (tools/people.js models them in 3D once). Every person jumps, sways and
// raises their arms on their own, and is lit by whatever the wall shows.
// The performer is a small moving figure, drawn fresh for every frame.

import { program, pass, target, stamps, apply } from './gl.js';
import { dice } from './math.js';

const ACROSS = 8, DOWN = 4, BODY = [-0.40, 0.76, 0.80, 1.20], ARM = [-0.26, -0.09, 0.60, 0.90], PHONES = [24, 25, 26];

// How common every head is: short hair more than hats.
const HEADS = [0, 0, 0, 0, 1, 1, 1, 2, 2, 3, 3, 4, 5, 5, 5, 6, 6, 8, 9, 9, 9, 10, 10, 11, 11];

// Where everybody stands, and which of their arms ever go up.
function gather(random) {
    const wide = [0.205, 0.170, 0.172, 0.168, 0.195, 0.208, 0.205, 0.182, 0.200, 0.176, 0.204, 0.216], people = [];
    let odd = 0;
    for (let z = 16.4; z > -14; z -= 0.60) {
        odd ^= 1;
        for (let x = -21 + odd * 0.3; x < 21; x += 0.60) {
            if (random() < 0.06)
                continue;
            const kind = pick(random, HEADS), size = (kind === 1 || kind === 2 || kind === 3 || kind === 9 ? 0.93 : 1) * (0.95 + 0.11 * random());
            const at = [x + (random() - 0.5) * 0.3, z + (random() - 0.5) * 0.3], own = [random(), random(), random()], rows = [];
            // on somebody's shoulders
            const up = random() < 0.012 && Math.abs(x) > 2.4 ? 0.60 : 0;
            if (up)
                rows.push([...at, size, 1 + Math.floor(random() * 3), 0, up, random() < 0.5 ? 1 : -1, 0, ...own, 0]);
            rows.push([...at, size, kind, 0, 0, random() < 0.5 ? 1 : -1, 0, ...own, 0]);
            const arm = (side, which, when) => rows.push([...at, size, 16 + which, side * wide[kind] * 0.96, up + 1.405, side, when, ...own, which >= 8 && which <= 10 ? 1 : 0]);
            const r = random();
            if (up) {
                arm(1, pick(random, [0, 1, 3, 14]), 0.05);
                arm(-1, pick(random, [1, 6, 12, 14]), 0.05);
            } else if (r < 0.13) {
                arm(random() < 0.5 ? 1 : -1, 8 + Math.floor(random() * 3), 0.1 + 0.55 * random());
            } else if (r < 0.62) {
                const side = random() < 0.5 ? 1 : -1, when = 0.12 + 0.86 * random();
                arm(side, pick(random, [0, 1, 2, 3, 4, 5, 6, 7, 11, 12, 13, 14, 15]), when);
                if (random() < 0.42)
                    arm(-side, pick(random, [0, 1, 4, 5, 6, 12, 14, 15]), Math.min(0.98, when + 0.15 * random()));
            }
            people.push(...rows);
        }
    }
    return new Float32Array(people.sort((a, b) => b[1] - a[1]).flat());
}
const pick = (random, list) => list[Math.floor(random() * list.length)];

const VERT = `#version 300 es
precision highp float;
layout(location = 0) in vec4 aAt;    // across, along, size, which cut-out
layout(location = 1) in vec4 aOn;    // where it's attached, which way round, how loud it has to get before it goes up
layout(location = 2) in vec4 aOwn;   // numbers of their own; the last says it's a phone
uniform vec3 uEye, uRight, uOver, uAhead;
uniform vec2 uRes;
uniform float uLens, uT, uStep, uJump, uRaise, uSoft, uFocus, uCalm, uView;
out vec2 vUv;
out vec3 vSpot;
out vec2 vAt;
flat out vec4 vCell;
flat out vec3 vHow;    // blur in cut-out pixels, distance, phone
flat out vec2 vTurn;
void main(){
  int c = gl_VertexID; vec2 q = vec2(c == 1 || c == 2 || c == 4 ? 1. : 0., c == 2 || c == 4 || c == 5 ? 1. : 0.);
  bool arm = aAt.w > 15.5; vec4 box = arm ? vec4(${ARM}) : vec4(${BODY}); float side = aOn.z;
  vec3 to = vec3(aAt.x, 1.4, aAt.y) - uEye; float far = max(dot(to, uAhead), .05), behind_ = step(.5, uView);
  // out of focus things spread out, so their cut-outs need a wider rim
  float soft = abs(1. / far - 1. / uFocus) * uSoft * far, rim = soft * .55; vec2 u = (q * (box.zw + 2. * rim) - rim) / box.zw;
  vec2 p = box.xy + u * box.zw;
  // people right in front of the lens keep out of the way of the words
  float aside = abs(dot(to, uRight)) / far * uLens, clear_ = smoothstep(8.5, 4., far) * (arm ? smoothstep(1.02, .74, aside) : smoothstep(.92, .60, aside)) * (1. - behind_);
  float step_ = clamp(uStep * 1.28 - aOwn.y * .28, 0., 1.), hop = 4. * step_ * (1. - step_) * uJump * (.35 + .95 * aOwn.z);
  float sway = sin(uT * (1.1 + aOwn.x * .8) + aOwn.y * 31.) * (1. - .7 * uCalm);
  float turn = 0., rise = 0.;
  if (arm){
    float up = smoothstep(aOn.w - .10, aOn.w + .06, uRaise); rise = -(1. - up) * .85 - clear_ * .95;
    turn = side * ((aOwn.x - .62) * .42 + sway * (aOwn.w > .5 ? .02 : .09) + (aOwn.w > .5 ? 0. : hop * (.55 - aOwn.y)) + (1. - up) * .5);
  } else turn = sway * .022;
  p.x *= side; p = mat2(cos(turn), -sin(turn), sin(turn), cos(turn)) * p;
  p += vec2(arm ? aOn.x : aOn.x + sway * .02, aOn.y + rise); p *= aAt.z; p.y += hop * .20 - clear_ * (aOn.y > .5 ? 1.1 : .30);
  vec3 w = vec3(aAt.x, 0., aAt.y) + normalize(vec3(uRight.x, 0., uRight.z)) * p.x + vec3(0, p.y, 0) - uEye;
  vec3 s = vec3(dot(w, uRight), dot(w, uOver), dot(w, uAhead));
  vUv = u; vAt = vec2(aAt.x, aAt.y); vSpot = vec3(s.xy / max(s.z, .05) * uLens, far);
  float id = aAt.w; vCell = vec4(mod(id, ${ACROSS}.), floor(id / ${ACROSS}.), box.zw);
  vHow = vec3(soft / box.w * 384., far, aOwn.w > .5 ? id - 23. : 0.); vTurn = vec2(side, turn);
  gl_Position = far < .75 ? vec4(2., 2., 2., 1.) : vec4(s.x * uLens * 2. * uRes.y / uRes.x, s.y * uLens * 2., 0., s.z);
}`;

const FRAG = `#version 300 es
precision highp float;
in vec2 vUv;
in vec3 vSpot;
flat in vec4 vCell;
flat in vec3 vHow;
flat in vec2 vTurn;
uniform sampler2D uPeople, uMist, uSharp;
uniform vec2 uRes;
uniform vec3 uKey, uAccent, uDeep;
uniform float uFlash, uAir, uT, uView, uBeat, uHot;
in vec2 vAt;
out vec4 o;
vec4 tap(vec2 u, float lod){
  float keep = exp2(lod) / 384.; vec2 k = clamp(u, keep, 1. - keep), out_ = smoothstep(vec2(keep * 2. + .01), vec2(0), abs(u - k));
  return textureLod(uPeople, (vCell.xy + vec2(k.x, 1. - k.y)) / vec2(${ACROSS}., ${DOWN}.), lod) * (u.y < 0. ? 1. : out_.x * out_.y);
}
void main(){
  float r = vHow.x * .5, base = log2(max(length(fwidth(vUv) * vCell.zw * 320.) * .8, 1.)); vec4 s = vec4(0);
  if (r < 1.5) s = tap(vUv, base);
  else {
    // a soft lens: a round patch of the cut-out lands on every spot
    float a = fract(sin(dot(gl_FragCoord.xy, vec2(12.99, 78.23))) * 43758.55) * 6.283, lod = max(base, log2(r * .80));
    for (float i = 0.; i < 5.; i++){ float d = sqrt((i + .5) / 5.); vec2 e = vec2(cos(a + i * 2.39996), sin(a + i * 2.39996)) * d * r * .92 / 384.; s += tap(vUv + e * vec2(384. / 256., 1.), lod); }
    s /= 5.;
  }
  if (s.a < .004) discard;
  vec3 k = s.rgb / s.a; vec2 n = k.xy * 2. - 1.; n.x *= vTurn.x; n = mat2(cos(vTurn.y), -sin(vTurn.y), sin(vTurn.y), cos(vTurn.y)) * n;
  float nz = sqrt(max(1. - dot(n, n), 0.)), edge = pow(1. - nz, 3.4), thin = min(k.z, .75), near = smoothstep(1., 9., vHow.y);
  vec2 at = gl_FragCoord.xy / uRes;
  // everybody stands with their back to us, so light only catches their edges, and glows through hair
  vec3 behind = textureLod(uMist, at + n * vec2(.05, .09) + vec2(0, .05), 0.).rgb, air = textureLod(uMist, at, 0.).rgb;
  float top = .35 + .65 * smoothstep(-.4, .9, n.y);
  vec3 c = behind * edge * top * (.55 + 1.5 * thin) * mix(.45, 1.15, near) + behind * thin * .05 * smoothstep(1., .4, s.a);
  c += mix(uKey, vec3(1), .5) * uFlash * edge * top * 1.2;
  if (uView > .5){
    // light from the roof lands on hair, shoulders and raised hands, less and less towards the back
    float over = pow(max(n.y, 0.), 3.) * (.25 + .75 * edge); vec3 lamp = mix(mix(uDeep, uKey, .3), uAccent, uHot);
    float row = max(16.4 - vAt.y, 0.); c = lamp * (.003 + over * (.30 + 1.5 * exp(-row * .35))) * exp(-row * .05) * (.7 + .5 * uBeat) * (1. + 1.6 * uHot) + behind * edge * top * .4;
  }
  if (vHow.z > .5 && k.z > .92 && uView > .5){
    // from here a phone is a dark back with its light on
    float kind = vHow.z; vec2 mid = kind < 1.5 ? vec2(.0494, .5119) : kind < 2.5 ? vec2(.0472, .627) : vec2(.054, .555);
    vec2 f = vec2(-.26, -.09) + vUv * vCell.zw - mid - vec2(-.018, .052); c = vec3(.01) + mix(uKey, vec3(1), .6) * exp(-dot(f, f) * 9000.) * 60.;
  } else if (vHow.z > .5 && k.z > .92){
    // a phone, filming the wall
    float kind = vHow.z; vec2 mid = kind < 1.5 ? vec2(.0494, .5119) : kind < 2.5 ? vec2(.0472, .627) : vec2(.054, .555), half_ = kind < 2.5 ? vec2(.0355, .0745) : vec2(.0765, .0365);
    vec2 f = (vec2(-.26, -.09) + vUv * vCell.zw - mid) / half_; f.x *= vTurn.x;
    if (max(abs(f.x), abs(f.y)) < 1.){
      vec2 look = vec2(.5, .60) + f * half_ / .0745 * vec2(.30 * uRes.y / uRes.x, .30); vec3 film = textureLod(uSharp, look, 0.).rgb;
      film = film / (1. + film * .55) * 1.15 + .012; film += vec3(1., .1, .05) * smoothstep(.10, .06, length((f - vec2(0, -.82)) * half_ / .0365)) * 1.2 + smoothstep(.012, .0, abs(length((f - vec2(0, -.82)) * half_ / .0365) - .15)) * .7;
      c = film;
    } else c = vec3(.004);
  }
  c = mix(c, air * .85, 1. - exp(-vHow.y * uAir));
  o = vec4(c * s.a, s.a);
}`;

// ---- paper raining from the roof ----
const PAPER = `#version 300 es
precision highp float;
uniform vec3 uEye, uRight, uOver, uAhead;
uniform vec2 uRes;
uniform float uLens, uT, uPaper, uSoft, uFocus;
out vec2 vUv;
flat out vec4 vOwn;
flat out vec3 vHow;
vec4 h4(float n){ return fract(sin(n * vec4(12.9898, 78.233, 37.719, 93.989) + 3.1) * vec4(43758.5453, 22578.1459, 19642.3490, 31415.9265)); }
void main(){
  float n = float(gl_InstanceID); int c = gl_VertexID; vec2 q = vec2(c == 1 || c == 2 || c == 4 ? 1. : -1., c == 2 || c == 4 || c == 5 ? 1. : -1.);
  vec4 h = h4(n), g = h4(n + 717.); float age = uPaper - h.w * 1.6, fall = .75 + .8 * g.x;
  // shot up first, then it floats down, rocking from side to side
  float y = 13.5 * (1. - exp(-max(age, 0.) * 2.6)) - fall * max(age - .5, 0.) + 1.5; y = y < 0. ? 99. : y;
  vec3 at = vec3((h.x - .5) * 30. + sin(uT * (1.1 + g.y) + n) * .5 * fall, y + sin(uT * (2.1 + g.z) + n * 2.) * .10, 2. + 19. * h.y) - uEye;
  vec3 s = vec3(dot(at, uRight), dot(at, uOver), dot(at, uAhead)); float turn = uT * (3. + 7. * g.x) * (g.w < .5 ? -1. : 1.) + n, tip = cos(turn);
  float soft = abs(1. / max(s.z, .1) - 1. / uFocus) * uSoft * s.z, way = uT * (g.y - .5) * 2. + n; vec2 size = vec2(.070, .032), p = q * (size * vec2(1., max(abs(tip), .08)) + soft); p = mat2(cos(way), -sin(way), sin(way), cos(way)) * p;
  vUv = q * (1. + soft / size.x); vOwn = vec4(g.w, tip, h.z, age); vHow = vec3(soft / size.x, s.z, abs(tip));
  gl_Position = s.z < .8 || age < 0. ? vec4(2., 2., 2., 1.) : vec4((s.x + p.x) * uLens * 2. * uRes.y / uRes.x, (s.y + p.y) * uLens * 2., 0., s.z);
}`;
const PAPER_LIGHT = `#version 300 es
precision highp float;
in vec2 vUv;
flat in vec4 vOwn;
flat in vec3 vHow;
uniform sampler2D uMist;
uniform vec2 uRes;
uniform vec3 uKey, uAccent, uDeep;
out vec4 o;
void main(){
  vec2 e = abs(vUv); float w = vHow.x + .25, a = smoothstep(1. + w, 1. - w * .5, e.x) * smoothstep(1. + w, 1. - w * .5, e.y) / (1. + vHow.x * vHow.x * 1.5);
  vec3 tone = vOwn.x < .45 ? mix(uKey, vec3(1), .6) : vOwn.x < .75 ? uAccent : uDeep + .1, back = textureLod(uMist, gl_FragCoord.xy / uRes, 0.).rgb;
  vec3 c = tone * (dot(back, vec3(.3, .6, .1)) * (.30 + 1.2 * pow(abs(vOwn.y), 2.)) + .06 + 2.4 * pow(max(vOwn.y, 0.), 18.));
  o = vec4(c, 1.) * a;
}`;

// ---- the performer ----
// A skeleton of 18 joints: hips, chest, neck, head, then both arms and both legs.
const V = {
    add: (a, b, k = 1) => a.map((v, i) => v + b[i] * k),
    norm: a => { const l = Math.hypot(...a) || 1; return a.map(v => v / l); },
    mix: (a, b, k) => a.map((v, i) => v + (b[i] - v) * k),
};
// Directions of the body's parts. x: to the right as we see it, y: up, z: away from us.
const POSES = {
    //          lean            head               left arm: upper, lower                      right arm (with the microphone)              left leg: upper, lower               right leg
    sing: { low: 0.04, spine: [0.02, 1, 0.04], head: [0, 1, -0.1], la: [-0.62, -0.78, -0.1], lf: [-0.35, -0.55, -0.6], ra: [0.55, -0.62, -0.35], rf: [-0.62, 0.72, -0.35], lt: [-0.22, -1, -0.04], ls: [-0.10, -1, 0.1], rt: [0.22, -1, 0.02], rs: [0.08, -1, 0.1] },
    reach: { low: 0.03, spine: [-0.06, 1, 0.10], head: [0.10, 1, 0.22], la: [-0.42, 0.88, -0.1], lf: [-0.10, 1, -0.05], ra: [0.62, -0.45, -0.45], rf: [-0.72, 0.66, -0.2], lt: [-0.30, -1, -0.05], ls: [-0.12, -1, 0.12], rt: [0.30, -1, 0.05], rs: [0.14, -1, 0.1] },
    lean: { low: 0.10, spine: [0.20, 1, 0.42], head: [0.14, 1, 0.55], la: [-0.92, -0.25, 0.1], lf: [-0.85, 0.35, -0.2], ra: [0.52, 0.30, -0.6], rf: [-0.70, 0.62, 0.1], lt: [-0.34, -0.9, -0.45], ls: [-0.10, -1, 0.42], rt: [0.30, -0.95, -0.30], rs: [0.10, -1, 0.35] },
    crouch: { low: 0.34, spine: [-0.10, 0.86, -0.52], head: [-0.05, 0.9, -0.5], la: [-0.85, -0.25, -0.4], lf: [-0.60, 0.30, -0.7], ra: [0.60, -0.55, -0.5], rf: [-0.75, 0.45, -0.55], lt: [-0.70, -0.62, -0.45], ls: [0.06, -1, 0.35], rt: [0.72, -0.60, -0.42], rs: [-0.05, -1, 0.35] },
    wide: { low: 0.02, spine: [0, 1, 0.12], head: [0, 1, 0.32], la: [-1, 0.16, 0], lf: [-1, 0.30, -0.05], ra: [1, 0.18, 0], rf: [1, 0.34, -0.05], lt: [-0.20, -1, 0], ls: [-0.10, -1, 0.05], rt: [0.20, -1, 0], rs: [0.10, -1, 0.05] },
    leap: { low: -0.52, spine: [0.05, 1, -0.10], head: [0, 1, 0.05], la: [-0.40, 0.90, 0], lf: [0.08, 1, -0.1], ra: [0.80, -0.20, -0.4], rf: [-0.60, 0.75, -0.3], lt: [-0.62, -0.55, -0.55], ls: [-0.05, -0.75, 0.66], rt: [0.50, -0.66, -0.55], rs: [0.30, -0.62, 0.72] },
    point: { low: 0.06, spine: [-0.12, 1, -0.18], head: [-0.10, 1, -0.22], la: [-0.80, 0.10, -0.6], lf: [-0.72, -0.05, -0.70], ra: [0.55, -0.66, -0.3], rf: [-0.60, 0.74, -0.35], lt: [-0.42, -0.9, -0.35], ls: [-0.05, -1, 0.25], rt: [0.24, -1, 0.15], rs: [0.14, -1, 0.15] },
};
function stand(pose, more = {}) {
    const hips = [0, 0.95 - pose.low, 0], up = V.norm(pose.spine), chest = V.add(hips, up, 0.42), neck = V.add(hips, up, 0.55), head = V.add(neck, V.norm(pose.head), 0.19);
    const across = V.norm([up[1], -up[0], 0]), joints = [hips, chest, neck, head];
    const limb = (from, a, la, b, lb) => {
        const m = V.add(from, V.norm(a), la);
        joints.push(from, m, V.add(m, V.norm(b), lb));
    };
    limb(V.add(chest, across, -0.185).map((v, i) => v + up[i] * 0.06), pose.la, 0.30, pose.lf, 0.27);
    limb(V.add(chest, across, 0.185).map((v, i) => v + up[i] * 0.06), pose.ra, 0.30, pose.rf, 0.27);
    limb(V.add(hips, across, -0.09), pose.lt, 0.45, pose.ls, 0.42);
    limb(V.add(hips, across, 0.09), pose.rt, 0.45, pose.rs, 0.42);
    return new Float32Array(joints.flatMap(j => [...j.map((v, i) => v + (more.at?.[i] ?? 0)), 0]));
}
const between = (a, b, k) => Object.fromEntries(Object.keys(a).map(n => [n, typeof a[n] === 'number' ? a[n] + (b[n] - a[n]) * k : V.mix(a[n], b[n], k)]));

const STAR = `#version 300 es
precision highp float;
uniform vec4 uJ[16];
uniform vec2 uRes, uSize;
uniform float uT, uHair, uBack;
out vec4 o;
#define ZERO min(0, int(uRes.x))
// Soft bumps from a few waves: quick to prepare and to draw.
float noise(vec3 p){ return .5 + .25 * (sin(p.x * 2.1 + 1.7 * sin(p.y * 1.3 + p.z)) * cos(p.z * 1.9 + 1.3 * sin(p.x * 1.1 - p.y)) + sin(p.y * 2.3 + 1.1 * sin(p.z * 1.7)) * cos(p.x * 1.7 + p.y * .6)); }
float blend(float a, float b, float k){ float h = max(k - abs(a - b), 0.) / k; return min(a, b) - h * h * k * .25; }
float limb(vec3 p, vec3 a, vec3 b, float ra, float rb){ vec3 q = p - a, d = b - a; float h = clamp(dot(q, d) / dot(d, d), 0., 1.); return length(q - d * h) - mix(ra, rb, h); }
// Cloth: long creases across a sleeve or a leg, deepest where it bends.
float crease(vec3 p, vec3 a, vec3 b, float bend){ vec3 d = normalize(b - a); float t = dot(p - a, d); vec3 r = p - a - d * t; r = normalize(r + 1e-5); float w = noise(vec3(r.x * 1.25 + bend, t * 13., r.z * 1.25) + 5.) - .5; return w * .030 * (.45 + .9 * exp(-abs(t - length(b - a)) * 7.)); }
float hand(vec3 p, vec3 at, vec3 way, vec3 side, float curl){
  // a flat palm, four fingers fanned out, and a thumb
  vec3 deep_ = normalize(cross(way, side)), q = p - at; vec3 l = vec3(dot(q, side), dot(q, way), dot(q, deep_)); float fan = 1. - curl;
  float palm = length(vec3(max(abs(l.x) - .021 - .10 * clamp(l.y, 0., .08), 0.), max(abs(l.y - .040) - .036, 0.), l.z)) - .0125, d = blend(palm, limb(p, at - way * .03, at + way * .015, .025, .023), .02);
  for (int n = ZERO; n < 4; n++){
    float i = float(n), x = i - 1.5, long_ = i < .5 || i > 2.5 ? (i < .5 ? .84 : .74) : 1.; vec3 a = at + way * (.074 - .004 * x * x) + side * x * .0185, dir = normalize(way + side * x * .15 * fan);
    vec3 m = a + dir * .048 * long_, e = m + normalize(mix(dir, -deep_ * .6 - way * .5, curl * .95)) * .042 * long_; d = blend(d, min(limb(p, a, m, .0100, .0088), limb(p, m, e, .0088, .0066)), .006);
  }
  vec3 b = at + way * .016 + side * .020, k = b + normalize(way * .75 + side * (.35 + .75 * fan)) * .046; return blend(d, min(limb(p, b, k, .0135, .0105), limb(p, k, k + normalize(way + side * (.10 + .45 * fan)) * .034, .0105, .0080)), .010);
}
float body(vec3 p){
  vec3 hips = uJ[0].xyz, chest = uJ[1].xyz, neck = uJ[2].xyz, head = uJ[3].xyz, up = normalize(chest - hips), side = normalize(uJ[7].xyz - uJ[4].xyz);
  // a loose shirt that hangs past the belt
  vec3 q = p - hips; float along = dot(q, up), across = dot(q, side), wave = noise(vec3(p.x * 9., p.y * 3.2, p.z * 9.) + 2.) - .5;
  float d = blend(limb(p, uJ[4].xyz + side * .035 - up * .05, hips - side * .085 - up * .13, .088, .082), limb(p, uJ[7].xyz - side * .035 - up * .05, hips + side * .085 - up * .13, .088, .082), .10);
  d = blend(d, limb(p, chest - up * .02, hips - up * .10, .110, .098), .08); d = blend(d, limb(p, uJ[4].xyz + up * .004, uJ[7].xyz + up * .004, .060, .060), .06); d = blend(d, limb(p, chest + up * .03, neck + up * .01, .075, .056), .07);
  d += wave * .038 * smoothstep(.45, -.1, along) + (noise(p * vec3(24., 10., 24.)) - .5) * .010;
  d = max(d, -along - .155 + .02 * sin(across * 22.));
  for (int s = ZERO; s < 2; s++){
    int j = 4 + s * 3; vec3 A = uJ[j].xyz, B = uJ[j + 1].xyz, C = uJ[j + 2].xyz, way = normalize(C - B); float bend = float(s) * 7., rough = min(limb(p, A, B, .11, .11), limb(p, B, C + way * .16, .075, .11)); if (rough > .05){ d = min(d, rough); continue; }
    // a wide short sleeve that hangs open, then a bare arm
    vec3 upper = normalize(B - A), end = A + upper * .215 - vec3(0, .012, 0); float sleeve = limb(p, A - up * .008, end + upper * .06, .064, .088) + crease(p, A, end, bend); sleeve = max(sleeve, dot(p - end, upper) - .012); d = blend(d, sleeve, .045);
    d = min(d, blend(limb(p, B, C, .041, .0255), limb(p, A, B, .046, .040), .025)); vec3 out_ = normalize(cross(way, vec3(0, 0, 1)) + 1e-4) * (s == 0 ? 1. : -1.);
    d = min(d, hand(p, C, way, out_, s == 0 ? .12 : 1.));
  }
  // straight trousers that bunch up over the shoes
  for (int s = ZERO; s < 2; s++){
    int j = 10 + s * 3; vec3 A = uJ[j].xyz, B = uJ[j + 1].xyz, C = uJ[j + 2].xyz, way = normalize(C - B); float bend = 20. + float(s) * 9., rough = min(limb(p, A, B, .13, .11), limb(p, B, C + way * .10 - vec3(0, 0, .06), .11, .20)); if (rough > .05){ d = min(d, rough); continue; }
    float leg = blend(limb(p, A, B, .092, .070) + crease(p, A, B, bend) * .8, limb(p, B, C + way * .035, .068, .076) + crease(p, B, C, bend + 3.) * 1.15, .035); d = blend(d, leg, .03);
    vec3 heel = C + way * .062, toe = heel + normalize(vec3(sign(A.x - hips.x) * .45, -.06, -1.)) * .175; float shoe = blend(limb(p, heel + vec3(0, .018, .02), toe, .043, .034), limb(p, heel - vec3(0, .022, -.03), toe - vec3(0, .014, .0), .030, .026), .03); d = min(d, shoe);
  }
  // neck, head, hair
  d = min(d, limb(p, neck - up * .02, head - up * .03, .052, .047)); q = p - head; vec3 axis = normalize(head - neck);
  d = min(d, min(length(q * vec3(1.28, .98, 1.02)) - .100, length((q + axis * .055 + vec3(0, 0, .022)) * vec3(1.25, 1., 1.)) - .064));
  if (uHair < .25){ d = min(d, length((q - axis * .025 - vec3(0, 0, .022)) * vec3(1.12, 1., 1.)) - .103 + .016 * noise(p * 60.)); for (int n = ZERO; n < 11; n++){ float i = float(n), a = i * .56 - 2.8, l = .11 + .06 * fract(i * .618); vec3 r = vec3(sin(a) * .080, .035, cos(a) * .070 + .03), m = head + r * vec3(1.35, 0., 1.25) + vec3(0, -.03, 0); d = min(d, min(limb(p, head + r, m, .0135, .0125), limb(p, m, m + vec3(sin(a) * .012, -l, .01), .0125, .0095))); } }
  else if (uHair < .5) d = min(d, blend(length((q - axis * .020 - vec3(0, 0, .012)) * vec3(1.02, .92, .96)) - .124, limb(p, neck - up * .035, neck + axis * .06 + vec3(0, 0, .02), .150, .108), .09) + wave * .026);
  else if (uHair < .75){ float t = dot(q, axis); vec3 r = q - axis * t - vec3(0, 0, .012); d = min(d, max(length((q - axis * .030 - vec3(0, 0, .012)) * vec3(1.10, .84, 1.)) - .099 + .0012 * sin(atan(r.x, r.z) * 26.), -t + .012)); d = min(d, max(length(r.xz * vec2(1.10, 1.)) - .0955, abs(t - .030) - .020) - .005); }
  else d = min(d, length((q - axis * .018 - vec3(0, 0, .010)) * vec3(1.20, 1., 1.)) - .106 + .012 * noise(p * 80.));
  // the microphone
  vec3 at = uJ[9].xyz, way = normalize(uJ[9].xyz - uJ[8].xyz), mic = normalize(mix(way, vec3(-way.y * .4, .6, -.3), .5));
  return min(d, min(limb(p, at + way * .06 - mic * .10, at + way * .06 + mic * .09, .013, .017), length(p - at - way * .06 - mic * .115) - .029));
}
// How far this spot of the picture is from the body, seen flat. Most of the picture is empty.
float flat_(vec2 q, int a, int b, float r){ vec2 e = q - uJ[a].xy, d = uJ[b].xy - uJ[a].xy; return length(e - d * clamp(dot(e, d) / max(dot(d, d), 1e-5), 0., 1.)) - r; }
void main(){
  vec2 q = (gl_FragCoord.xy / uRes - vec2(.5, 0)) * uSize; q.y -= .06; float px = uSize.y / uRes.y;
  float empty = min(min(flat_(q, 0, 1, .30), flat_(q, 2, 3, .26)), min(min(flat_(q, 4, 5, .13), flat_(q, 7, 8, .13)), min(min(flat_(q, 5, 6, .20), flat_(q, 8, 9, .26)), min(min(flat_(q, 10, 11, .15), flat_(q, 13, 14, .15)), min(flat_(q, 11, 12, .27), flat_(q, 14, 15, .27))))));
  if (empty > 0.){ o = vec4(0); return; }
  float way = uBack > .5 ? -1. : 1., t = 0., near = 9., cover = 0., c = 0.; vec3 p = vec3(q, -.80 * way), off = vec3(0); vec2 n = vec2(0); int feel = 0; const float e = .006;
  for (int i = ZERO; i < 56; i++){
    float d = body(p + vec3(0, 0, t * way) + off);
    if (feel == 1){ n.x = d - c; feel = 2; off = vec3(0, e, 0); }
    else if (feel == 2){ n.y = d - c; feel = 3; break; }
    else {
      near = min(near, d);
      if (d < .0015 || t > 1.7 || i > 51){ cover = d < .0015 ? 1. : smoothstep(px * 1.1, 0., near); if (cover <= 0.) break; c = d; feel = 1; off = vec3(e, 0, 0); }
      else t += d * .80;
    }
  }
  if (cover <= 0.){ o = vec4(0); return; }
  n = cover < 1. ? normalize(n + 1e-5) : n / e;
  n /= max(1., length(n)); o = vec4((n * .5 + .5) * cover, 0., cover);
}`;

export function crowd(gl, { seed = 7 } = {}) {
    const prog = program(gl, FRAG, 'crowd', VERT), star = program(gl, STAR, 'performer'), paper = program(gl, PAPER_LIGHT, 'paper', PAPER), rows = gather(dice(seed)), people = stamps(gl, rows, 3);
    // The same people from the other end, for the view from the stage.
    const turned = new Float32Array(rows.length);
    for (let i = 0, n = rows.length / 12; i < n; i++)
        turned.set(rows.subarray(i * 12, i * 12 + 12), (n - 1 - i) * 12);
    const facing = stamps(gl, turned, 3);
    // Seen from far away, half as many pixels are enough.
    const figures = [target(gl, 240, 360), target(gl, 480, 720)];
    let sheet = null;
    return {
        poses: POSES,
        // Two poses, how far the body is from one to the other, and whether we stand behind it.
        perform(a, b, k, at, hair, t, back = false, close = true) {
            const figure = figures[close ? 1 : 0];
            pass(gl, star, figure, { uJ: stand(between(POSES[a], POSES[b], k), { at }), uSize: [1.8, 2.7], uRes: [figure.w, figure.h], uT: t, uHair: hair, uBack: back ? 1 : 0 });
            return figure;
        },
        set(image) {
            const tex = gl.createTexture();
            gl.bindTexture(gl.TEXTURE_2D, tex);
            gl.pixelStorei(gl.UNPACK_PREMULTIPLY_ALPHA_WEBGL, true);
            gl.pixelStorei(gl.UNPACK_COLORSPACE_CONVERSION_WEBGL, gl.NONE);
            gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA8, gl.RGBA, gl.UNSIGNED_BYTE, image);
            gl.pixelStorei(gl.UNPACK_PREMULTIPLY_ALPHA_WEBGL, false);
            gl.pixelStorei(gl.UNPACK_COLORSPACE_CONVERSION_WEBGL, gl.BROWSER_DEFAULT_WEBGL);
            gl.generateMipmap(gl.TEXTURE_2D);
            for (const [k, v] of [[gl.TEXTURE_MIN_FILTER, gl.LINEAR_MIPMAP_LINEAR], [gl.TEXTURE_MAG_FILTER, gl.LINEAR], [gl.TEXTURE_WRAP_S, gl.CLAMP_TO_EDGE], [gl.TEXTURE_WRAP_T, gl.CLAMP_TO_EDGE]])
                gl.texParameteri(gl.TEXTURE_2D, k, v);
            sheet = { tex };
        },
        draw(dst, uniforms) {
            if (!sheet)
                return;
            // sorted from the stage towards us; nobody stands on the camera
            let a = 0, b = people.count;
            while (a < b) {
                const m = a + b >> 1;
                if (rows[m * 12 + 1] > uniforms.uEye[2] + 0.4)
                    a = m + 1;
                else
                    b = m;
            }
            if (uniforms.uView > 0.5)
                a = people.count;
            gl.bindFramebuffer(gl.FRAMEBUFFER, dst.fb);
            gl.viewport(0, 0, dst.w, dst.h);
            apply(gl, prog, { ...uniforms, uPeople: sheet, uRes: [dst.w, dst.h] });
            gl.enable(gl.BLEND);
            gl.blendFuncSeparate(gl.ONE, gl.ONE_MINUS_SRC_ALPHA, gl.ZERO, gl.ONE_MINUS_SRC_ALPHA);
            (uniforms.uView > 0.5 ? facing : people).draw(6, 0, a);
            if (uniforms.uPaper > 0) {
                apply(gl, paper, { ...uniforms, uRes: [dst.w, dst.h] });
                gl.drawArraysInstanced(gl.TRIANGLES, 0, 6, 900);
            }
            gl.disable(gl.BLEND);
        },
    };
}
