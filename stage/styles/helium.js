import { HEAD, RESOLVE } from './common.js';
import { program, apply, stamps, target, solidTarget, sized, openSolid, closeSolid } from '../gl.js';
import { buildShapes } from '../text.js';
import { balloons, settle, spread, AIR, NEAR } from '../balloons.js';
import { lens } from '../lens.js';
import { clamp, ease, out3, hash } from '../math.js';

// A pop video from the days of shiny suits: a fisheye lens, a room full of balloons, and every word blown up
// from foil. The letters get their shape from air pressure (puff.js) and their looks from what they reflect.

const EYE = 1.15, WIDE = 1.12, HALF = 0.62;

const spin = (yaw, pitch, roll) => {
    const [cy, sy, cp, sp, cr, sr] = [Math.cos(yaw), Math.sin(yaw), Math.cos(pitch), Math.sin(pitch), Math.cos(roll), Math.sin(roll)];
    return [[cy * cr + sy * sp * sr, -cy * sr + sy * sp * cr, sy * cp], [cp * sr, cp * cr, -sp], [-sy * cr + cy * sp * sr, sy * sr + cy * sp * cr, cy * cp]];
};

const SET = `
${AIR}
uniform float uHeat;
uniform vec3 uFoil[3];
`;
// What the foil sees: the real room, seen from the middle of the lettering, and the lamps.
const MIRROR = `
uniform sampler2D uMirror;
vec3 room(vec3 from, vec3 way, float soft){
  float b = dot(from, way), c = dot(from, from) - 2.6; vec3 d = normalize(from + way * (-b + sqrt(max(b * b - c, 0.)))); float r = max(length(d.xy), 1e-5);
  return textureLod(uMirror, d.xy / r * acos(clamp(d.z, -1., 1.)) / 6.28319 + .5, log2(max(soft * 90., 1.))).rgb;
}
vec3 mirror_(vec3 from, vec3 way, float soft){
  vec3 o = room(from, way, soft); float back = smoothstep(.10, .92, way.z); o *= 1. - back * .80;
  vec3 v = normalize(vec3(0, 0, EYE + .9) - from); float a = acos(clamp(dot(v, way), -1., 1.)); o += mix(vec3(1), uKey, .3) * 2.6 * smoothstep(.055 + soft, .055 - soft * .6, abs(a - .30));
  // two tall softboxes left and right
  vec2 q = way.xy / max(way.z + .25, .05); o += vec3(1.) * 2.1 * smoothstep(.10 + soft, .10 - soft, abs(abs(q.x) - 1.05)) * smoothstep(1.3, 1.1, abs(q.y)) * step(-.2, way.z);
  return o;
}
`;

const LETTER = `#version 300 es
precision highp float; precision highp int;
layout(location = 0) in vec4 aX; layout(location = 1) in vec4 aY; layout(location = 2) in vec4 aZ; layout(location = 3) in vec4 aRect; layout(location = 4) in vec4 aMore;
uniform vec2 uRes; uniform vec3 uKey, uAccent, uDeep;
${SET}
flat out vec4 vX, vY, vZ, vRect, vMore;
void main(){
  vX = aX; vY = aY; vZ = aZ; vRect = aRect; vMore = aMore; vec2 lo = vec2(9), hi = vec2(-9); vec3 h = vec3(aRect.zw * .5 + .03 * aRect.w, .30 * aRect.w);
  for (int i = 0; i < 8; i++){ vec4 q = vec4(vec3(aRect.xy, 0.) + h * vec3(i & 1, (i >> 1) & 1, i >> 2) * 2. - h, 1.); vec2 s = seen(vec3(dot(aX, q), dot(aY, q), dot(aZ, q) - EYE)); lo = min(lo, s); hi = max(hi, s); }
  vec2 k = vec2(gl_VertexID == 1 || gl_VertexID == 2 || gl_VertexID == 4, gl_VertexID == 2 || gl_VertexID == 4 || gl_VertexID == 5), pad = vec2(.02);
  gl_Position = aMore.x < .02 ? vec4(2., 2., 0., 1.) : vec4(mix(lo - pad, hi + pad, k) * 2. * vec2(uRes.y / uRes.x, 1.), 0., 1.);
}`;

const FOIL = `#version 300 es
precision highp float; precision highp int;
uniform vec2 uRes; uniform vec3 uKey, uAccent, uDeep; uniform vec4 uBox; uniform sampler2D uLine, uArt; uniform float uT, uCover;
uniform int uN2; uniform vec4 uNear[48]; uniform vec3 uKeyLamp;
${SET}${MIRROR}
flat in vec4 vX, vY, vZ, vRect, vMore; out vec4 o;
float hash(vec2 p){ vec3 q = fract(vec3(p.xyx) * .1031); q += dot(q, q.yzx + 33.33); return fract((q.x + q.y) * q.z); }
float noise(vec2 p){ vec2 i = floor(p), f = fract(p); f = f*f*(3.-2.*f); return mix(mix(hash(i), hash(i+vec2(1,0)), f.x), mix(hash(i+vec2(0,1)), hash(i+vec2(1,1)), f.x), f.y); }
// x: distance to the seam (negative inside), y: square of how far it bulges there
vec2 skin(vec2 q){
  if (uCover > .5){ vec2 a = abs(q) / ${HALF.toFixed(2)}; q *= 1. + .085 * vec2(1. - a.y * a.y, 1. - a.x * a.x); a = abs(q) / ${HALF.toFixed(2)}; float r = .10; vec2 e = abs(q) - ${HALF.toFixed(2)} + r; float d = length(max(e, 0.)) + min(max(e.x, e.y), 0.) - r; vec2 k = max(1. - a * a, 0.); return vec2(d, d > 0. ? 0. : .125 * pow(k.x * k.y, .80)); }
  vec2 h = vRect.zw * .5 + .012, c = vRect.xy + clamp(q - vRect.xy, -h, h), uv = (c - uBox.xy) / uBox.zw + .5; uv.y = 1. - uv.y; vec2 s = textureLod(uLine, clamp(uv, .002, .998), 0.).rg;
  float d = s.r * uBox.z + length(q - c); return vec2(d, 2. * max(-d, 0.) * s.g * uBox.z);
}
// Which way the skin rises. Eight looks around, so single pixels don't show in the mirror.
vec2 rise(vec2 q, float x){ vec2 g = vec2(0); for (int i = 0; i < 8; i++){ float a = (float(i) + .5) * .7854; vec2 d = vec2(cos(a), sin(a)); g += d * skin(q + d * x).y; } return g * .25 / x; }
vec2 slope(vec2 q, float x){ return vec2(skin(q + vec2(x, 0.)).x - skin(q - vec2(x, 0.)).x, skin(q + vec2(0., x)).x - skin(q - vec2(0., x)).x); }
// Foil can't stretch, so it gathers along the seam. The folds run straight inwards from the edge.
// Gives short folds in x and a few long creases in y.
vec2 fold(vec2 q, float x, float size, float big){
  float d = skin(q).x; vec2 g = slope(q, x); g /= max(length(g), 1e-5); vec2 b = q - d * g;
  float a = noise(b * mix(21., 30., big) / size + g * 1.4 + vMore.z * 40.), c = noise(b * mix(6.5, 9., big) / size + g * 1.1 + 9. + vMore.z * 9.); a = 1. - abs(a * 2. - 1.); c = 1. - abs(c * 2. - 1.);
  return vec2(a * a, c * c * c);
}
void main(){
  vec2 p = (gl_FragCoord.xy - .5 * uRes) / uRes.y; vec3 eye = vec3(0, 0, EYE), way = aim(p); float s2 = dot(vX.xyz, vX.xyz), scale = sqrt(s2);
  vec3 from = eye - vec3(vX.w, vY.w, vZ.w); mat3 m = mat3(vX.xyz, vY.xyz, vZ.xyz); vec3 ro = m * from / s2, rd = m * way / s2; // rows used as columns: the inverse of a turn
  float size = vRect.w, air = vMore.x, px = 1. / uRes.y;
  vec3 h = vec3(vRect.zw * .5 + .02 * size, (uCover > .5 ? .30 : .32) * size), c = vec3(vRect.xy, 0.), k = 1. / rd, a = (c - h - ro) * k, b = (c + h - ro) * k, lo = min(a, b), hi = max(a, b); float t0 = max(max(lo.x, lo.y), max(lo.z, 0.)), t1 = min(min(hi.x, hi.y), hi.z);
  if (t0 >= t1) discard;
  // Look for the surface. Next to the letter the ray can jump as far as the outline is away, above it a good part of the gap.
  float step_ = (t1 - t0) / 26., t = t0 + step_ * .5, last = t0, hit = -1., side = max(length(rd.xy), 1e-4), down = max(abs(rd.z), 1e-4);
  for (int i = 0; i < 26 && t < t1; i++){
    vec3 q = ro + rd * t; vec2 s = skin(q.xy); float gap = abs(q.z) - air * sqrt(s.y);
    if (s.x < 0. && gap < 0.){ hit = t; break; } last = t; t += max(step_, s.x > 0. ? s.x / side : gap * .55 / down);
  }
  if (hit < 0.) discard;
  for (int i = 0; i < 7; i++){ float mid = (last + hit) * .5; vec3 q = ro + rd * mid; vec2 s = skin(q.xy); if (abs(q.z) - air * sqrt(s.y) < 0. && s.x < 0.) hit = mid; else last = mid; }
  vec3 q = ro + rd * hit; float x = max(.0042 * size, 1.7 * uBox.z / 1536.); vec2 sk = skin(q.xy), g = rise(q.xy, x * 1.3); float big = smoothstep(.45, 1.1, size * scale);
  vec3 n = vec3(-g * .5 * air * air, q.z); n /= max(length(n), 1e-6);
  // folds near the seam
  vec2 e = slope(q.xy, x); e /= max(length(e), 1e-5); vec2 along = vec2(-e.y, e.x); float y = .008 * size, deep = -sk.x / size, near_ = exp(-deep * 34.), long_ = 1. - smoothstep(.0, .115, deep); long_ *= long_;
  vec2 f1 = fold(q.xy + along * y, x, size, big), f0 = fold(q.xy - along * y, x, size, big); n = normalize(n + vec3(-along * dot(f1 - f0, uCover > .5 ? vec2(1.3 * near_, 1.7 * exp(-deep * 9.)) : vec2(mix(1.05, .60, big) * near_, mix(1.15, .55, big) * long_)) * (1.6 - air * .6), 0.));
  // big soft dents, stronger while there isn't much air in it
  vec2 w = q.xy * 5. / size + vMore.z * 30.; float loose = .05 + .9 * (1. - min(air, 1.)); n = normalize(n + vec3(noise(w) - .5, noise(w + 40.) - .5, 0.) * loose);
  vec3 N = normalize(vec3(dot(vX.xyz, n), dot(vY.xyz, n), dot(vZ.xyz, n))), at = eye + way * hit; if (dot(N, way) > 0.) N = normalize(N - way * dot(N, way) * 1.02);
  vec3 r = reflect(way, N); float face = max(-dot(N, way), 0.), rim = pow(1. - face, 5.); int id = int(vMore.y + .5);
  float soft = .02 + .45 * px * hit / (.11 * size * scale) + .12 * max(near_, long_); vec3 foil = uFoil[id], light = mirror_(at, r, soft) * .86 + mirror_(at, normalize(r + N * .5), .22 + soft) * .22;
  // the other balloons show up in this one
  for (int i = 0; i < uN2; i++){ vec3 v = uNear[i].xyz - at; float along_ = dot(v, r), rr = abs(uNear[i].w); if (along_ < .02 || dot(v, v) < rr * rr * 1.7) continue; float away = length(v - r * along_); float in_ = smoothstep(rr, rr * .25, away); if (in_ > 0.) light = mix(light, uFoil[uNear[i].w < 0. ? 1 : 0] * (.10 + 1.1 * in_ * in_), in_ * .8); }
  // folds hold a little shadow
  float dark = 1. - .5 * near_ * smoothstep(.5, .0, (f0.x + f1.x) * .5);
  vec3 col = light * mix(foil, vec3(1), .08 + .75 * rim) * dark;
  if (uCover > .5 && q.z > -.001){ vec2 uv = q.xy / ${(HALF * 2 * 0.955).toFixed(3)} + .5; uv.y = 1. - uv.y; vec3 art = texture(uArt, clamp(uv, 0., 1.)).rgb; float day = max(dot(N, uKeyLamp) * .72 + .28, 0.), l = dot(light, vec3(.33)); col = art * (.05 + .85 * day * day) * mix(.35, 1., smoothstep(0., .09, deep)) + art * min(light, 1.5) * .34 + light * (.05 + .75 * rim) + vec3(1) * max(l - 1.2, 0.) * .55; col *= dark; }
  // the seam itself: two flat sheets pressed together
  float seam = smoothstep(.016, .004, deep); col = mix(col, foil * (room(at, reflect(way, normalize(N + vec3(0, .3, .6))), .2) * .55), seam * .55);
  // the outline of a round thing: it thins out over the last pixel
  float curve = (uCover > .5 ? .12 : .10 * size) * scale; o = vec4(col, 1.) * clamp(face * face * curve / (2.2 * px * hit) + .15, 0., 1.);
}`;

// Bits of foil. Each one is flat, so it flashes when it happens to face a lamp.
const BIT = `#version 300 es
precision highp float; precision highp int;
layout(location = 0) in vec4 aAt; layout(location = 1) in vec4 aTurn; layout(location = 2) in vec4 aKind;
uniform vec2 uRes; uniform vec3 uKey, uAccent, uDeep; uniform float uT;
${SET}${MIRROR}
flat out vec3 vTone; flat out float vEdge; out vec2 vUv;
vec3 turn(vec4 q, vec3 v){ return v + 2. * cross(q.xyz, cross(q.xyz, v) + q.w * v); }
void main(){
  vec2 k = vec2(gl_VertexID == 1 || gl_VertexID == 2 || gl_VertexID == 4, gl_VertexID == 2 || gl_VertexID == 4 || gl_VertexID == 5) * 2. - 1.; vec3 n = turn(aTurn, vec3(0, 0, 1)), way = normalize(aAt.xyz - vec3(0, 0, EYE)); if (dot(n, way) > 0.) n = -n;
  float far = distance(aAt.xyz, vec3(0, 0, EYE)), blur = .010 * abs(1. / max(far, .12) - 1. / EYE) * EYE, size = aAt.w / far / WIDE; vec2 c = seen(aAt.xyz - vec3(0, 0, EYE));
  vec3 a = turn(aTurn, vec3(k.x * aAt.w * 1.5, k.y * aAt.w, 0.)); vec2 e = seen(aAt.xyz + a - vec3(0, 0, EYE)) - c; float l = max(length(e), 1e-5); e *= 1. + (blur + .7 / uRes.y) / l;
  vUv = k; vEdge = (blur + 1. / uRes.y) / max(size, 1e-4); vec3 foil = uFoil[int(aKind.x + .5)]; vTone = (mirror_(aAt.xyz, reflect(way, n), .25) * foil + foil * .10) * min(1., size * size / pow(size + blur, 2.) + .1);
  vTone = vec3(vTone) * aKind.y; gl_Position = far < .1 || aAt.z > EYE - .08 ? vec4(2., 2., 0., 1.) : vec4((c + e) * 2. * vec2(uRes.y / uRes.x, 1.), 0., 1.);
}`;
const SKY = `#version 300 es
precision highp float; uniform vec2 uRes, uBlur; uniform float uAll; out vec4 o;
${AIR}
void main(){ vec2 p = (gl_FragCoord.xy - .5 * uRes) / uRes.y; vec3 d = aim(p); if (uAll > .5){ float r = length(p) * 2., a = min(r, 1.) * 3.14159; d = vec3(p / max(length(p), 1e-6) * sin(a), cos(a)); } o = vec4(sky(d), uBlur.x * .87); }`;
const OVER = `#version 300 es
precision highp float; uniform sampler2D uSrc; uniform vec2 uRes; out vec4 o; void main(){ o = texture(uSrc, gl_FragCoord.xy / uRes); }`;
const FLAKE = `#version 300 es
precision highp float; flat in vec3 vTone; flat in float vEdge; in vec2 vUv; out vec4 o;
void main(){ vec2 e = 1. - abs(vUv); float a = smoothstep(0., clamp(vEdge * 1.6, .05, 1.), min(e.x, e.y)); o = vec4(vTone, 1.) * a; }`;

// ---- Places. Each one fills the room with balloons and says how the camera, the light and the air are. ----

const unit = v => { const l = Math.hypot(...v); return v.map(x => x / l); };
const swell = (x, z, t) => 0.15 * Math.sin(x * 0.9 + z * 0.75 - t * 1.3) + 0.09 * Math.sin(x * -1.5 + z * 1.2 - t * 1.7 + 1) + 0.045 * Math.sin(x * 2.3 + z * 2.6 - t * 2.3 + 2);
// Colours that belong together: every balloon a little different, and now and then a paler one.
const paint = (wall, key, seed) => { const tone = 0.55 + 0.45 * hash(seed * 91), pale = seed > 0.95 ? 0.22 : 0; return wall.map((v, k) => (v + (key[k] - v) * pale) * tone * (0.86 + 0.28 * hash(seed * 50 + k))); };

// A sea of them, packed tight. "pitch": how far down the camera looks. "flip": they're up against the ceiling.
// "strings": how many of them have one. The beat runs through it in rings that start under the lettering.
function ocean({ time, wide, wall, key, latex, sea, heard, beat, calm }, { pitch, high, reach = 7.6, flip = 1, go = 0, side = 0, turn = 0, strings = 0, centre = 1.2, force = 0.2 }) {
    const c = Math.cos(pitch), s = Math.sin(pitch), ct = Math.cos(turn), st = Math.sin(turn), { count, size, at, near, looks } = sea, up = [0, c * flip, s], puff = 1 + (calm ? 0 : 0.035 * beat);
    const edge = Math.max(wide, Math.tan(Math.min(1.4, WIDE * wide / 2))) * 1.1;
    // The rings, worked out for a few distances.
    const rings = Float32Array.from({ length: 34 }, (_, i) => calm ? 0 : force * heard(i / 4 / 5) * Math.exp(-i / 4 * 0.28));
    const span = shift => [Math.floor((-reach - shift) / size), Math.ceil((reach - shift) / size)], [x0, x1] = span(side), [z0, z1] = span(go), nx = x1 - x0, tiles = new Array(nx * (z1 - z0));
    // The part of the sea around the camera, as squares. Leave out what's all behind the camera or out of reach.
    for (let tz = z0; tz < z1; tz++) {
        for (let tx = x0; tx < x1; tx++) {
            const mx = (tx + 0.5) * size + side, mz = (tz + 0.5) * size + go, half = size * 0.71;
            if (-(mx * st + mz * ct) * c + high * s < -half - 0.9 || Math.hypot(mx, mz) - half > reach)
                continue;
            const slot = (tz - z0) * nx + tx - x0, all = tiles[slot] = sea.pool[slot] ??= new Float32Array(count * 3);
            for (let i = 0; i < count; i++) {
                const x = at[i * 4] + tx * size, z = at[i * 4 + 2] + tz * size, wx = x + side, wz = z + go, xx = wx * ct - wz * st, zz = wx * st + wz * ct, far = Math.sqrt(xx * xx + (zz + centre) * (zz + centre)) * 4, k = Math.min(far, 32) | 0;
                const ring = rings[k] + (rings[k + 1] - rings[k]) * Math.min(far - k, 1), y = at[i * 4 + 1] + swell(x, z, time) + ring - high;
                all[i * 3] = xx; all[i * 3 + 1] = (y * c - zz * s) * flip; all[i * 3 + 2] = y * s + zz * c + EYE;
            }
        }
    }
    for (let tz = z0; tz < z1; tz++) {
        for (let tx = x0; tx < x1; tx++) {
            const mine = tiles[(tz - z0) * nx + tx - x0], look = looks[(tx & 1) + 2 * (tz & 1)];
            if (!mine)
                continue;
            for (let i = 0; i < count; i++) {
                const x = mine[i * 3], y = mine[i * 3 + 1], z = mine[i * 3 + 2], r = at[i * 4 + 3] * puff, deep = EYE - z;
                // outside the picture?
                if (deep < -0.7 || deep > reach || Math.abs(x) - r > (deep + 0.9) * edge || Math.abs(y) - r > deep + 0.9)
                    continue;
                const l = i * 8, lean = flip > 0 ? 1 : 0.4, kx = look[l + 4] * lean, kz = look[l + 5] * lean, ky = -c, kk = -s * flip, k = 1 / Math.sqrt(kx * kx + ky * ky + (kk + kz) * (kk + kz)), pale = look[l + 3];
                const room = latex.add(x, y, z, r, kx * k, ky * k, (kk + kz) * k, -at[i * 4 + 1] / r, (wall[0] + (key[0] - wall[0]) * pale) * look[l], (wall[1] + (key[1] - wall[1]) * pale) * look[l + 1], (wall[2] + (key[2] - wall[2]) * pale) * look[l + 2], look[l + 6]);
                for (let n = 0; room && n < NEAR; n++) {
                    const f = (i * NEAR + n) * 3, j = near[f];
                    if (j < 0)
                        break;
                    const other = tiles[(tz + near[f + 2] - z0) * nx + tx + near[f + 1] - x0];
                    if (!other || tx + near[f + 1] < x0 || tx + near[f + 1] >= x1)
                        continue;
                    room[n * 4] = other[j * 3] - x; room[n * 4 + 1] = other[j * 3 + 1] - y; room[n * 4 + 2] = other[j * 3 + 2] - z; room[n * 4 + 3] = at[j * 4 + 3] * puff;
                }
                // only the lowest ones: a string can't go through another balloon
                if (strings && deep < reach * 0.8 && at[i * 4 + 1] > -0.02 && look[l + 7] < strings)
                    latex.tie(0.7 + 0.9 * look[l + 6], key[0] * 0.8, key[1] * 0.8, key[2] * 0.8, look[l + 6]);
            }
        }
    }
    return up;
}
// What stays the same about every balloon in the sea: colour, how pale, how it leans, two numbers of its own.
function looksOf(count) {
    return [0, 1, 2, 3].map(v => {
        const out = new Float32Array(count * 8);
        for (let i = 0; i < count; i++) {
            const seed = hash(i * 1.7 + v * 37.1), tone = 0.55 + 0.45 * hash(seed * 91), a = seed * 40, lean = 0.5 * hash(seed * 77);
            out.set([...[0, 1, 2].map(k => tone * (0.86 + 0.28 * hash(seed * 50 + k))), seed > 0.95 ? 0.22 : 0, Math.sin(a) * lean, Math.cos(a) * lean, hash(seed * 21), hash(seed * 33)], i * 8);
        }
        return out;
    });
}

// Balloons on their own in the air. "up" is the way they fly, x and y the ways across it, and "from" and "travel" say
// how far along each one is.
function fly({ time, wall, other, key, latex, flock, beat, calm }, up, x, y, { travel, from, spin: turned = 0.1, hole = 1.15, big = 1, twist = 0.03, until = -9, shift = 0 }) {
    const puff = big * (1 + (calm ? 0 : 0.05 * beat)), tints = [wall, other, key];
    for (let i = 0; i < flock.length; i += 12) {
        const deep = (flock[i + 2] + travel + shift) % 16 + from, z = up[2] * deep;
        if (z > 0.6)
            continue;
        const turn = time * turned + deep * twist + shift, c = Math.cos(turn), s = Math.sin(turn), u = flock[i], v = flock[i + 1], px = u * c - v * s, py = u * s + v * c, n = flock[i + 3], l = Math.sqrt(px * px + py * py) || 1, out = Math.max(l, hole + 0.25 * n) / l;
        // Still inside the shaft: only what fits between its walls.
        if (deep < until && out * l > 1.45)
            continue;
        const sway = px * out + 0.06 * Math.sin(time * 1.7 + n * 60), high = py * out;
        const kx = -up[0] + 0.2 * Math.sin(time + n * 50), ky = -up[1] + 0.2 * Math.cos(time * 1.2 + n * 70), kz = -up[2], k = 1 / Math.sqrt(kx * kx + ky * ky + kz * kz), tint = tints[flock[i + 4]], pale = flock[i + 8];
        latex.add(x[0] * sway + y[0] * high + up[0] * deep, x[1] * sway + y[1] * high + up[1] * deep, x[2] * sway + y[2] * high + z + EYE, (0.17 + 0.20 * n * n) * puff, kx * k, ky * k, kz * k, -9,
            (tint[0] + (key[0] - tint[0]) * pale) * flock[i + 5], (tint[1] + (key[1] - tint[1]) * pale) * flock[i + 6], (tint[2] + (key[2] - tint[2]) * pale) * flock[i + 7], -9);
        latex.tie(flock[i + 9], key[0] * 0.8, key[1] * 0.8, key[2] * 0.8, flock[i + 10]);
    }
}
// Place, and what stays the same: a number of its own, which colour, how strong, how pale, its string.
function flockOf(count, gap, seed) {
    return Float32Array.from(spread(count, [10, 10, 16], gap, seed).flatMap(([a, b, c, n]) => {
        const pick = hash(n * 63), tone = 0.55 + 0.45 * hash(n * 91), kind = pick < 0.68 ? 0 : pick < 0.90 ? 1 : 2;
        return [a - 5, b - 5, c, n, kind, ...[0, 1, 2].map(k => kind === 2 ? 0.55 + 0.25 * hash(n * 7) : tone * (0.86 + 0.28 * hash(n * 50 + k))), 0, 1.0 + 0.9 * hash(n * 9), hash(n * 5), 0];
    }));
}

// Through a shaft. Its walls are the sea again, rolled up, with the open side of the pile facing inwards. "way": 1 flies
// towards what you see, -1 away from it. "until": how far ahead the walls end. The colours wind around it like the
// stripes on a candy cane, and it bends, so the far end swings about. Returns the way to the far end.
function shaft({ time, travel, wide, wall, other, key, latex, sea, heard, beat, calm }, { way = 1, until = 99 }) {
    const { count, size, at, near, looks } = sea, BIG = 1.15, REACH = 15, ROUND = 2, STRIPES = 2, long = size * BIG, radius = ROUND * long / 6.28319, puff = BIG * (1 + (calm ? 0 : 0.035 * beat)), here = way * travel, spun = way * time * 0.10, tints = [wall, other, key];
    // The bend, seen from a camera that follows it: how far off to the side the middle is, for every step ahead.
    const bend = s => [1.1 * Math.sin(s * 0.19), 0.8 * Math.sin(s * 0.23 + 1.3)], [from, back, ahead] = [here, here - 0.01, here + 0.01].map(bend), slope = ahead.map((v, k) => (v - back[k]) / 0.02);
    const middle = Array.from({ length: REACH + 5 }, (_, i) => bend(here + i - 2).map((v, k) => v - from[k] - slope[k] * (i - 2)));
    // The beat runs ahead through the walls as a wave.
    const waves = Float32Array.from({ length: 70 }, (_, i) => calm ? 0 : 0.26 * heard(i / 28) * Math.exp(-i * 0.03));
    const edge = Math.max(wide, Math.tan(Math.min(1.4, WIDE * wide / 2))) * 1.1, z0 = Math.floor((here - 1.8) / long), z1 = Math.ceil((here + REACH) / long), tiles = [];
    for (let tz = z0; tz < z1; tz++) {
        for (let tx = 0; tx < ROUND; tx++) {
            const slot = (tz - z0) * ROUND + tx, all = tiles[slot] = sea.rolled[slot] ??= new Float32Array(count * 7);
            for (let i = 0; i < count; i++) {
                const a = (at[i * 4] + tx * size) / (ROUND * size) * 6.28319, s = (at[i * 4 + 2] + tz * size) * BIG, deep = s - here, c = Math.cos(a + spun), n = Math.sin(a + spun);
                const w = clamp(deep * 4, 0, 68), w0 = w | 0, m = clamp(deep + 2, 0, REACH + 3), m0 = m | 0, p = middle[m0], q = middle[m0 + 1];
                const high = (at[i * 4 + 1] + 0.10 * Math.sin(a * 2 + s * 0.9 - time * 1.4) + 0.06 * Math.sin(a * -3 + s * 1.3 + time * 1.1)) * BIG + waves[w0] + (waves[w0 + 1] - waves[w0]) * (w - w0);
                const o = i * 7;
                all[o] = c * (radius - high) + p[0] + (q[0] - p[0]) * (m - m0); all[o + 1] = n * (radius - high) + p[1] + (q[1] - p[1]) * (m - m0); all[o + 2] = EYE - deep;
                all[o + 3] = c; all[o + 4] = n; all[o + 5] = a + spun; all[o + 6] = a / 6.28319 * STRIPES + s / 5.5;
            }
        }
    }
    for (let tz = z0; tz < z1; tz++) {
        for (let tx = 0; tx < ROUND; tx++) {
            const mine = tiles[(tz - z0) * ROUND + tx], look = looks[(tx & 1) + 2 * (tz & 1)];
            for (let i = 0; i < count; i++) {
                const m = i * 7, x = mine[m], y = mine[m + 1], z = mine[m + 2], r = at[i * 4 + 3] * puff, deep = EYE - z;
                // Those around the camera count even when they're outside the picture: the foil mirrors them.
                if (deep < -1.6 || deep > Math.min(REACH, until) || deep > 2.4 && (Math.abs(x) - r > (deep + 0.9) * edge || Math.abs(y) - r > deep + 0.9))
                    continue;
                const l = i * 8, kx = mine[m + 3] + look[l + 4] * 0.5, ky = mine[m + 4] + look[l + 5] * 0.5, kz = 0.25 * way, k = 1 / Math.sqrt(kx * kx + ky * ky + kz * kz), stripe = mine[m + 6] - Math.floor(mine[m + 6]), tint = tints[stripe < 0.62 ? 0 : stripe < 0.88 ? 1 : 2], pale = look[l + 3];
                const room = latex.add(x, y, z, r, kx * k, ky * k, kz * k, -at[i * 4 + 1] / at[i * 4 + 3], (tint[0] + (key[0] - tint[0]) * pale) * look[l], (tint[1] + (key[1] - tint[1]) * pale) * look[l + 1], (tint[2] + (key[2] - tint[2]) * pale) * look[l + 2], mine[m + 5]);
                for (let n = 0; room && n < NEAR; n++) {
                    const f = (i * NEAR + n) * 3, j = near[f];
                    if (j < 0)
                        break;
                    const next = tiles[(tz + near[f + 2] - z0) * ROUND + (tx + near[f + 1] + ROUND) % ROUND];
                    if (!next)
                        continue;
                    room[n * 4] = next[j * 7] - x; room[n * 4 + 1] = next[j * 7 + 1] - y; room[n * 4 + 2] = next[j * 7 + 2] - z; room[n * 4 + 3] = at[j * 4 + 3] * puff;
                }
            }
        }
    }
    return unit([...middle[13], -11]);
}

// A few drift past right in front of the lens, near the edges of the picture.
function close({ time, since, wall, other, key, latex, wide, dice, calm }, speed = 1, mix = false) {
    for (let i = 0; i < 4; i++) {
        const r = k => hash(i * 9.31 + k * 4.7 + dice[0] * 60), run = (r(1) + i * 0.27 + since * (calm ? 0.05 : 0.16) * speed) % 1, deep = 0.40 + 0.22 * r(2), side = i % 2 ? 1 : -1, edge = (1.02 + 0.14 * r(3)) * WIDE * wide / 2, size = (0.075 + 0.05 * r(4)) * Math.min(1, wide / 1.6), seed = r(5), tint = mix && seed < 0.35 ? other : wall, tone = 0.6 + 0.4 * r(6);
        latex.add(side * deep * Math.tan(Math.min(edge, 1.25)) + 0.02 * Math.sin(time * 1.3 + i), (run - 0.5) * 2.1 * deep, EYE - deep, size, ...unit([0.2 * Math.sin(time + i * 2), -1, 0.15]), -9, ...tint.map(v => v * tone), -9, true);
    }
}

const places = {
    // Low above the waves. Some have let go and drift up.
    sea(all) {
        const { time, since, wall, key, latex, wide, dice, calm } = all, land = calm ? 0 : Math.exp(-since * 2.4), pitch = 0.17 + 0.10 * land, side = dice[1] < 0.5 ? -1 : 1, up = ocean(all, { pitch, high: 0.92 - 0.16 * land, go: time * 0.42, side: side * time * 0.16, turn: side * (0.10 + 0.22 * land) });
        for (let i = 0; i < 46; i++) {
            const r = k => hash(i * 5.17 + k * 9.7 + 3), deep = 1.2 + 9 * r(1) ** 1.3, z = EYE - deep, run = ((i * 0.618 + 0.1 * r(2)) % 1 + time * (0.05 + 0.03 * r(3)) / (0.6 + deep * 0.12)) % 1, x = ((i * 0.382 + 0.2 * r(4)) % 1 * 2 - 1) * (deep * 1.25 * wide / 1.78 + 0.4) + 0.08 * Math.sin(time + r(6) * 6), y = -0.95 + deep * 0.17 + run * (1.2 + deep * 0.72), size = 0.15 + 0.13 * r(5);
            latex.add(x, y, z, size, ...unit([0.12 * Math.sin(time * 1.1 + i), -1, 0.12 * Math.cos(time * 0.9 + i * 2)]), -9, ...paint(wall, key, r(7) * 0.94), r(7));
            latex.tie(0.8 + 0.7 * r(8), ...key.map(v => v * 0.8), r(9));
        }
        close(all);
        return { uUp: up, uOpen: up, uSun: unit([-0.30, 0.75, -0.45]), uGlow: unit([0, 0.02, -1]), uKeyLamp: unit([-0.55, 0.75, 0.75]), uLamp: [0.72, 0.75, 1.2], uAir: [0.24, 1.9, 1.3, 0.16], uBlur: [0.016, 0.03] };
    },
    // Straight down onto them.
    top(all) {
        // On very wide screens the picture reaches further out, so go closer and lay out more of them.
        const { time, since, wide, dice, calm } = all, land = calm ? 0 : Math.exp(-since * 2.4), high = (2.15 + 0.35 * land) * Math.min(1, 1.95 / wide), up = ocean(all, { pitch: 1.36, high, reach: clamp(high * Math.tan(Math.min(1.4, WIDE * wide / 2)) * 1.15, 5.4, 9), go: time * 0.22, turn: (dice[1] < 0.5 ? -1 : 1) * (0.3 + 0.25 * land + time * 0.03), centre: -0.4, force: 0.34 });
        close(all);
        return { uUp: up, uOpen: up, uSun: unit([-0.75, 0.55, 0.42]), uGlow: unit([-0.9, 0.7, 0.3]), uKeyLamp: unit([-0.5, 0.6, 0.8]), uLamp: [0.72, 0.30, 1.2], uAir: [0.10, 2.6, 1.0, 0.05], uBlur: [0.018, 0.03] };
    },
    // They've all gone up to the ceiling, and their strings hang down.
    ceiling(all) {
        const { time, since, dice, calm } = all, land = calm ? 0 : Math.exp(-since * 2.4), side = dice[1] < 0.5 ? -1 : 1, open = ocean(all, { pitch: 0.30 - 0.12 * land, high: 1.02 - 0.12 * land, go: time * 0.42, flip: -1, strings: 0.75, turn: side * (0.12 + 0.2 * land), force: 0.12 });
        return { uUp: open.map(v => -v), uOpen: open, uSun: unit([-0.35, -0.55, -0.35]), uGlow: unit([0, -0.12, -1]), uKeyLamp: unit([-0.55, -0.35, 0.9]), uLamp: [0.72, 0.6, 1.1], uAir: [0.24, 1.9, 1.3, 0.16], uBlur: [0.016, 0.03] };
    },
    // Up a shaft, towards the light.
    shaft(all) {
        const end = shaft(all, { way: 1 });
        close(all, 3, true);
        return { uUp: [0, 0.2, -0.98], uOpen: [0, 0, 1], uTube: [0, 0.25, -0.9, 1], uSun: unit([0, 0.35, -1]), uGlow: end, uKeyLamp: unit([-0.5, 0.5, 0.8]), uLamp: [0.80, 0.75, 1.1], uAir: [0.13, 2.4, 1.35, 0.16], uBlur: [0.018, 0.03] };
    },
    // Up the same shaft, looking back down into the dark.
    well(all) {
        shaft(all, { way: -1 });
        close(all, 3, true);
        return { uUp: [0, 0.2, 0.98], uOpen: [0, 0, 1], uTube: [0, 0.25, 0.9, 1], uSun: unit([-0.5, 0.6, 0.7]), uGlow: unit([0, 0.3, 1]), uKeyLamp: unit([-0.5, 0.6, 0.8]), uLamp: [0.85, 0.4, 1.1], uAir: [0.20, 2.0, 0.5, 0.16], uBlur: [0.018, 0.03] };
    },
    // The end: out of the shaft, into the open air, together with all the balloons that got away.
    rise(all) {
        const { travel, ride, line, t } = all, out = Math.max(line.from + 0.4, line.to - 1.7), until = ride(out) - travel, end = until > 0 ? shaft(all, { until }) : [0, 0, -1], open = ease(clamp((t - out) / 1.2 + 0.7));
        // three times the same ones, each time turned and moved
        for (const shift of [0, 5.3, 10.9])
            fly(all, [0, 0, -1], [1, 0, 0], [0, 1, 0], { travel, from: -1.5, until, shift });
        close(all, 3, true);
        return { uUp: [0, 0.2, -0.98], uOpen: [0, 0, 1], uTube: [0, 0.25, -0.9, 1], uSun: unit([0, 0.35, -1]), uGlow: unit(end.map((v, k) => v + ([0, 0.1, -1][k] - v) * open)), uKeyLamp: unit([-0.5, 0.5, 0.8]), uLamp: [0.72, 0.95, 1.0], uAir: [0.115, 3.0, 1.4, 0.14], uBlur: [0.018, 0.03] };
    },
};

// Verses go around the room, the chorus takes off.
function placeOf(show, line, t) {
    if (!line || line.title) {
        const last = show.lines.findLast(l => l.to <= t), next = show.lines.find(l => l.from > t);
        return last?.chorus && next?.chorus ? placeOf(show, last, t) : 'sea';
    }
    if (line.last)
        return 'rise';
    const n = show.lines.indexOf(line);
    if (!line.chorus)
        return ['sea', 'ceiling', 'top'][n % 3];
    let first = n;
    while (show.lines[first - 1]?.chorus)
        first--;
    return (n - first) % 2 ? 'well' : 'shaft';
}

// Words stay in the air until the next ones when those come soon.
function lasting(show, line, t) {
    const n = line ? show.lines.indexOf(line) : show.lines.findLastIndex(l => l.to <= t), one = show.lines[n], next = show.lines[n + 1];
    return one && next && !one.last && next.from - one.to < 2.8 ? { line: one, to: next.from } : { line, to: line?.to };
}

// Where all the balloons are.
let sea = null, flock = null;

export default {
    name: 'Helium',
    font: { family: 'Fredoka', weight: 700, upper: true, space: 0.30, gap: 0.16, tracking: 0.055, fat: 0.045, air: true },
    colors: { key: [1.0, 0.93, 0.86], accent: [1.0, 0.13, 0.42], deep: [0.10, 0.16, 0.95] },
    tint({ key, accent, deep }) {
        const top = (c, to) => { const m = Math.max(...c, 1e-3); return c.map(v => v / m * to); };
        return { key: top(key, 1).map(v => 0.5 + 0.5 * v), accent: top(accent, 0.95), deep: top(deep, 0.9) };
    },
    grade: { exposure: 0.92, bloom: 0.10, grain: 0.03, vignette: 0.45, fringe: 2.2 },
    load: async () => {
        sea = { ...await settle(330, 6, 0.6, 0.17, 0.34, 5), looks: looksOf(330), pool: [], rolled: [] };
        flock = flockOf(620, 1.05, 3);
    },

    move(show, t, { line, calm, drift, levels }) {
        line = lasting(show, line, t).line;
        const T = t + drift, beat = calm ? 0 : levels?.beat ?? 0, n = line && !line.title ? show.lines.indexOf(line) : -1, a = line ? t - line.from : 0, side = n < 0 ? 0 : hash(n * 3.3 + 1) < 0.5 ? -1 : 1;
        // every line stands a little crooked and slowly straightens while the camera pushes in
        const tilt = calm || n < 0 ? 0 : side * (0.10 * Math.exp(-a * 1.1) + 0.022), push = calm ? 1 : 0.955 + 0.085 * (1 - Math.exp(-a * 0.55)) + 0.022 * beat;
        return { uLens: [tilt + (calm ? 0 : 0.018 * Math.sin(T * 0.5)), line ? push : 1 + 0.02 * beat], uHeat: beat, uCover: 0 };
    },

    emit: `${HEAD}
uniform sampler2D uFar, uFarSoft;
void main(){ vec2 uv = gl_FragCoord.xy / uRes; vec4 a = texture(uFar, uv), b = texture(uFarSoft, uv); o = vec4(mix(a.rgb, b.rgb, b.a), 1.); }`,

    comp: `${HEAD}${RESOLVE}
uniform sampler2D uE, uG1, uG3, uG5;
void main(){
  vec2 uv = gl_FragCoord.xy / uRes; vec3 col = resolve(uE, uv);
  col += max(texture(uG3, uv).rgb - .9, 0.) * .18 + max(texture(uG5, uv).rgb - .8, 0.) * .22;
  o = vec4(col, 1.);
}`,

    scene(gl) {
        const foil = program(gl, FOIL, 'helium foil', LETTER), bit = program(gl, FLAKE, 'helium confetti', BIT), air = program(gl, SKY, 'helium sky'), lay_ = program(gl, OVER, 'helium front');
        const latex = balloons(gl), glass = lens(gl);
        const room = sized(gl, solidTarget), mirrors = sized(gl, solidTarget), close = sized(gl, solidTarget), closeSoft = sized(gl, target);
        const stage = stamps(gl, new Float32Array(20), 5), party = stamps(gl, new Float32Array(20), 5), flakes = stamps(gl, new Float32Array(12), 3), cover = stamps(gl, new Float32Array(20), 5);
        // A star, a heart and a round one, for company.
        let toys = null;
        const ready = buildShapes(gl, 1500, 500, [[20, 20, 480, 480], [520, 20, 980, 480], [1020, 20, 1480, 480]], c => {
            c.lineWidth = 44;
            c.beginPath();
            for (let i = 0; i < 10; i++) {
                const a = i / 10 * Math.PI * 2 - Math.PI / 2, r = i % 2 ? 100 : 196;
                c.lineTo(250 + r * Math.cos(a), 262 + r * Math.sin(a));
            }
            c.closePath();
            c.fill();
            c.stroke();
            c.beginPath();
            c.moveTo(750, 440);
            c.bezierCurveTo(480, 262, 560, 60, 690, 84);
            c.bezierCurveTo(728, 92, 744, 120, 750, 142);
            c.bezierCurveTo(756, 120, 772, 92, 810, 84);
            c.bezierCurveTo(940, 60, 1020, 262, 750, 440);
            c.closePath();
            c.fill();
            c.stroke();
            c.beginPath();
            c.arc(1250, 250, 205, 0, 7);
            c.fill();
        }, { air: true }).then(box => {
            toys = box;
        });
        // One balloon as numbers: turned around its own middle, then moved into the room.
        const row = (rect, all, scale, at, more) => {
            const a = all.map(r => r.map(v => v * scale));
            return { z: at[2], data: [...a.flatMap((r, k) => [...r, at[k] - r[0] * rect[0] - r[1] * rect[1]]), ...rect.slice(0, 4), ...more] };
        };
        // A burst of confetti: thrown out, slowed by the air, then drifting down.
        const burst = (list, from, count, age, seed, force = 1, wide = 0, high = 0) => {
            if (age < 0 || age > 6)
                return;
            for (let i = 0; i < count; i++) {
                const r = k => hash(i * 7.13 + seed * 31.7 + k * 3.31), a = r(1) * 6.283, up = 1.2 + 2.6 * r(2), out = (0.6 + 2.2 * r(3)) * force, drag = 2.2 + 1.6 * r(4), slow = (1 - Math.exp(-drag * age)) / drag, fall = 0.34 + 0.30 * r(5), sway = 0.05 * Math.sin(age * (3 + 4 * r(6)) + r(7) * 6) * Math.min(1, age);
                const s = 0.5 * (age * (3 + 8 * r(8)) + r(9) * 6), x = r(10) - 0.5, y = r(11) - 0.5, z = r(12) - 0.5, l = Math.hypot(x, y, z) || 1;
                const px = (r(15) - 0.5) * wide, py = (r(16) - 0.5) * high, away = wide ? 1.3 : 0;
                list.push(from[0] + px + (Math.cos(a) * out + px * away * 3) * slow + sway, from[1] + py + (up * 1.5 * force + py * away * 3) * slow - fall * (age - slow), from[2] + Math.sin(a) * out * slow * 0.7, 0.010 + 0.011 * r(13), Math.sin(s) * x / l, Math.sin(s) * y / l, Math.sin(s) * z / l, Math.cos(s), Math.floor(r(14) * 3), clamp((6 - age) * 1.5), 0, 0);
            }
        };
        // Where every letter is right now, and how full of air.
        const lay = ({ common, show, t, box, line, to, wide }) => {
            const calm = common.uCalm > 0.5, beat = common.uHeat, rows = [], near = [], bits = [], time = common.uT, melt = common.uMelt;
            let face = null;
            if (line && box) {
                const w = box.w - box.h + box.ink, h = box.ink, words = line.rows.flat(), n = box.letters.length;
                const scale = Math.min(EYE * WIDE * wide * (line.title ? 0.78 : 0.98) / w, EYE * Math.tan(WIDE * (line.title ? 0.26 : 0.41)) * 2 / h);
                // Small letters sway less, or a narrow one would end up behind its neighbour.
                const sway = Math.min(1, box.letters.reduce((sum, l) => sum + l[2], 0) / n * scale / 0.27);
                box.letters.forEach((l, i) => {
                    const word = words[l[4]], seed = hash(i * 3.7 + (line.dice?.[0] ?? 0) * 50), since = t - Math.max(word?.at ?? 0, line.from + 0.03) + 0.06, k = clamp(since / 0.30);
                    if (since < 0)
                        return;
                    // it fills with air: a rush, a little too much, then it settles (always on screen, also when lines come fast)
                    const wobble = calm ? 0 : Math.exp(-since * 5.5) * Math.sin(since * 21 + seed * 2), air = Math.min(1.15, (calm ? k : out3(k)) * (1 + 0.16 * wobble) + 0.05), grow = 0.72 + 0.28 * out3(k) + 0.05 * wobble;
                    const left = to - t, go = line.last ? 0 : clamp(1 - left / 0.22), lift = calm ? 0 : go * go * 2.2, hop = calm ? 0 : beat * 0.05 * sway * (i % 2 ? 1 : -1);
                    const bend = l[0] * scale / EYE * 0.62, side = EYE * Math.sin(bend) + l[0] * scale * 0.38;
                    const at = [side * (1 + 0.02 * wobble), l[1] * scale + 0.025 * sway * Math.sin(time * 1.7 + seed * 6.3) + hop + lift * (0.8 + 0.5 * seed), EYE * (1 - Math.cos(bend)) + sway * (0.05 * Math.sin(time * 1.3 + seed * 9) + 0.10 * wobble + 0.2 * (1 - out3(k)))];
                    // at the very end they pop, one after another
                    const pop = 0.10 + 0.52 * (i + 0.5) / n, age = line.last ? (melt - pop) * 3 : -1;
                    if (age > 0)
                        return void burst(bits, at, Math.round(460 / n), age, i + 5, 0.42, l[2] * scale * 0.9, l[3] * scale * 0.9);
                    const strain = age > -0.25 && line.last ? 1 + 0.10 * (1 + age / 0.25) : 1;
                    const yaw = -bend * 0.9 + 0.22 * Math.sin(time * 1.1 + seed * 6.3) + (1 - out3(k)) * (seed - 0.5) * 2.4, pitch = 0.13 * Math.sin(time * 0.9 + seed * 4), roll = 0.07 * Math.sin(time * 1.4 + seed * 5) + (1 - out3(k)) * (seed - 0.5) * 0.9 + hop * 0.9, kind = line.chorus && n < 9 ? i % 2 : l[4] % 2;
                    rows.push(row(l, spin(yaw, pitch, roll), scale * grow * strain * (1 + 0.03 * beat), at, [air * strain, kind, seed, 0]));
                    near.push([...at, Math.min(l[2], l[3]) * scale * 0.42 * (kind ? -1 : 1)]);
                });
            } else {
                // No words: the cover, printed on a balloon of its own. It fills up when the singing stops and leaves when it starts again.
                const last = show.lines.findLast(l => l.to <= t), next = show.lines.find(l => l.from > t), since = last ? t - last.to : 9, left = next ? next.from - t : 9, k = clamp(since / 0.45), wobble = calm ? 0 : Math.exp(-since * 4) * Math.sin(since * 15), air = out3(k) * (1 + 0.12 * wobble), go = calm ? 0 : clamp(1 - left / 0.25) ** 2;
                face = row([0, 0, HALF * 2, HALF * 2], spin(0.42 * Math.sin(time * 0.8) + (1 - out3(k)) * 1.6, 0.12 * Math.sin(time * 0.63 + 1), 0.07 * Math.sin(time * 1.1)), (0.6 + 0.4 * out3(k) + 0.04 * beat) * Math.min(1, wide / 1.15), [0.05 * Math.sin(time * 0.7), 0.03 * Math.sin(time * 1.6) + 0.03 + 2.4 * go, -0.05], [Math.max(0.03, air) + 0.05 * beat, 0, 0.3, 0]);
                face.air = out3(k);
            }
            return { rows, near, face, bits };
        };
        let scene_ = null;
        return {
            ready,
            before({ show, colors, line, common, T, t, box, heard, boxOf }) {
                const stay = lasting(show, line, t), kept = !line && stay.line && boxOf(stay.line);
                if (kept)
                    [line, box] = [stay.line, kept];
                // Every line gets its own paint, and foil that stands out from it.
                const place = placeOf(show, line, t), { key, accent, deep } = colors, silver = key.map(v => v * 0.97), n = place === 'shaft' || place === 'rise' ? 1 : !line || line.title || place === 'well' ? 0 : line.dice[3] < 0.6 ? 0 : 1;
                const [wall, one, two] = [[accent, silver, deep], [deep, silver, accent]][n], light = 0.3 * wall[0] + 0.6 * wall[1] + 0.1 * wall[2], k = Math.min(1, 0.26 / Math.max(light, 0.01));
                const time = common.uT, calm = common.uCalm > 0.5, wide = T.emit.w / T.emit.h, ride = at => (time + at - t) * (calm ? 0.6 : 2.0) + (calm ? 0 : show.drops.reduce((sum, d) => sum + (d.at <= at ? 3.6 * (1 - Math.exp(-(at - d.at) * 1.5)) : 0), 0));
                latex.clear();
                const view = places[place]({ time, since: line ? t - line.from : 9, travel: ride(t), ride, line, t, calm, wide, wall, other: two, key, beat: common.uHeat, heard, dice: line?.dice ?? [0.5, 0.2, 0.5, 0.5], latex, sea, flock });
                scene_ = lay({ common, show, t, box, line, to: stay.to, wide });
                const shade = new Float32Array(96), blocks = place === 'sea' || place === 'top' ? scene_.face ? [[0, 0, 0, HALF * scene_.face.air]] : scene_.near.slice(0, 24) : [];
                blocks.forEach((v, i) => shade.set([v[0], v[1], v[2], Math.abs(v[3])], i * 4));
                const more = { ...common, uTube: [0, 0, 0, 0], ...view, uFront: 0, uTime: time, uPaint: wall, uHaze: wall.map(v => v * k * 0.9 + 0.01), uShade: shade, uShades: blocks.length };
                // Everything in the room is a little out of focus, so it doesn't need every pixel.
                const far = room(Math.round(T.emit.w * 0.7), Math.round(T.emit.h * 0.7), 2), mirror = mirrors(320, 320, 1);
                latex.pack();
                for (const [to, all] of [[mirror, true], [far, false]]) {
                    openSolid(gl, to);
                    gl.disable(gl.DEPTH_TEST);
                    apply(gl, air, { ...more, uRes: [to.w, to.h], uAll: all ? 1 : 0 });
                    gl.drawArrays(gl.TRIANGLES, 0, 3);
                    gl.enable(gl.DEPTH_TEST);
                    latex.draw({ ...more, uRes: [to.w, to.h] }, all);
                    closeSolid(gl, to);
                }
                if (latex.front) {
                    const front = close(Math.round(T.emit.w / 4), Math.round(T.emit.h / 4), 1);
                    openSolid(gl, front);
                    latex.draw({ ...more, uFront: 1, uShades: 0, uRes: [front.w, front.h] }, false, true);
                    closeSolid(gl, front);
                    glass.veil(front, closeSoft(front.w, front.h), 0.034);
                }
                return { ...view, ...kept && { uLine: box, uBox: [line.x ?? 0, line.y ?? 0, box.w, box.h], uInk: [box.ink / 2, box.size] }, uPaint: more.uPaint, uHaze: more.uHaze, uFoil: new Float32Array([...one, ...two, ...wall]), uFar: far, uFarSoft: glass.blur(far, view.uBlur[1], 0.7), uMirror: mirror };
            },
            over({ common, show, T, t, line }) {
                const { rows, near, face, bits } = scene_, extra = [], time = common.uT, calm = common.uCalm > 0.5;
                // Company for the cover: they rise slowly past it.
                for (let i = 0; i < (face && toys ? 13 : 0); i++) {
                    const r = k => hash(i * 5.17 + k * 9.7 + 3), deep = -0.4 - 3.0 * r(1), reach = EYE - deep, run = ((i * 0.618 + 0.1 * r(2)) % 1 + time * (0.035 + 0.02 * r(3))) % 1, side = (i % 2 ? 1 : -1) * (0.50 + 0.50 * ((i * 0.382 + 0.3 * r(4)) % 1)) * reach * 0.92;
                    extra.push(row(toys.letters[Math.floor(r(5) * 3)], spin(0.42 * Math.sin(time * 0.7 + r(6) * 6), 0.2 * Math.sin(time * 0.6 + r(7) * 6), 0.25 * Math.sin(time * 0.8 + r(8) * 6)), (0.72 + 0.50 * r(9)) * face.air, [side + 0.06 * Math.sin(time + r(6) * 6), (run - 0.5) * 2.6 * reach * 0.62, deep], [1.02, Math.floor(r(10) * 2.2), r(11), 0]));
                }
                const last = show.drops.findLast(d => d.at <= t);
                if (last && !calm) {
                    burst(bits, [-1.5, -1.0, -0.1], 130, t - last.at, 1, 1.25);
                    burst(bits, [1.5, -1.0, -0.1], 130, t - last.at, 2, 1.25);
                }
                gl.bindFramebuffer(gl.FRAMEBUFFER, T.emit.fb);
                gl.viewport(0, 0, T.emit.w, T.emit.h);
                gl.enable(gl.BLEND);
                gl.blendFunc(gl.ONE, gl.ONE_MINUS_SRC_ALPHA);
                const list = new Float32Array(48 * 4);
                near.slice(0, 48).forEach((v, i) => list.set(v, i * 4));
                const draw = (set, all, more, count) => {
                    if (!all.length)
                        return;
                    // furthest first
                    set.update(new Float32Array(all.sort((a, b) => a.z - b.z).flatMap(r => r.data)));
                    apply(gl, foil, { ...common, uNear: list, ...more, uRes: [T.emit.w, T.emit.h] });
                    gl.uniform1i(foil.loc.uN2, count);
                    gl.uniform3fv(foil.loc.uFoil, common.uFoil);
                    set.draw(6, 0, all.length);
                };
                if (toys)
                    draw(party, extra.filter(r => r.z < -0.6), { uLine: toys, uBox: [0, 0, toys.w, toys.h] }, 0);
                draw(stage, rows, {}, Math.min(48, near.length));
                if (face)
                    draw(cover, [face], { uCover: 1 }, 0);
                if (toys)
                    draw(party, extra.filter(r => r.z >= -0.6), { uLine: toys, uBox: [0, 0, toys.w, toys.h] }, 0);
                if (bits.length) {
                    flakes.update(new Float32Array(bits));
                    apply(gl, bit, { ...common, uRes: [T.emit.w, T.emit.h] });
                    gl.uniform3fv(bit.loc.uFoil, common.uFoil);
                    flakes.draw(6, 0, flakes.count);
                }
                if (latex.front) {
                    apply(gl, lay_, { uSrc: closeSoft(Math.round(T.emit.w / 4), Math.round(T.emit.h / 4)), uRes: [T.emit.w, T.emit.h] });
                    gl.drawArrays(gl.TRIANGLES, 0, 3);
                }
                gl.disable(gl.BLEND);
            },
        };
    },
};
