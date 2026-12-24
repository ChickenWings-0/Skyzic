import { HEAD, RESOLVE } from './common.js';

// No words, so the cover takes the stage: half a million points of light that dance to the sound.
const VERT = `#version 300 es
precision highp float; precision highp int;
uniform int uSide;
uniform vec2 uRes;
uniform vec4 uCam;       // around, height, distance, how high it looks
uniform float uT, uBeat, uBass, uHigh, uLevel, uPunch, uOpen, uSince, uFrom, uTo, uMorph, uTravel, uLift, uKick, uCalm, uOut;
uniform sampler2D uArt, uHeard;
uniform vec3 uKey, uAccent;
out vec3 vColor; out float vSize;
const float PI = 3.14159265;

float hash(vec2 p){ vec3 q = fract(vec3(p.xyx) * .1031); q += dot(q, q.yzx + 33.33); return fract((q.x + q.y) * q.z); }
float noise(vec2 p){ vec2 i = floor(p), f = fract(p); f = f*f*(3.-2.*f);
  return mix(mix(hash(i), hash(i+vec2(1,0)), f.x), mix(hash(i+vec2(0,1)), hash(i+vec2(1,1)), f.x), f.y); }
// a smooth, swirling push that never bunches the points up
vec3 swirl(vec3 p, float t){
  return vec3(sin(p.y * 2.1 + t) + cos(p.z * 1.7 - t * .7), sin(p.z * 1.9 + t * .8) + cos(p.x * 2.3 + t * .6), sin(p.x * 1.6 - t * .9) + cos(p.y * 2. + t * .5)) * .5;
}
// what was heard this many seconds ago: bass, mid, high, level
vec4 heard(float ago){ return texture(uHeard, vec2(clamp(ago / 2.13, .004, .996), .5)); }

// Every shape answers the same question: where does this point of the cover go, and how lit is it?
uniform float uDawn;
// The cover pressed into a record: which part of the picture each point carries.
vec2 disc(vec2 q){ float r = sqrt(q.y * .5 + .5), a = q.x * PI; return vec2(cos(a), sin(a)) * r; }
vec3 record(vec2 q, vec3 rnd, float lum, out vec2 hot){
  vec2 c = disc(q); float r = length(c), a = atan(c.y, c.x);
  // the grooves carry the last two seconds of sound, from the middle outwards
  vec4 w = heard(r * .62);
  float groove = .5 + .5 * cos(r * 210.), rim = smoothstep(.93, 1., r), label = smoothstep(.012, .0, abs(r - .33));
  // the shine that slides over vinyl as it turns
  float shine = pow(abs(cos(a - uT * .42 + r * .5)), 26.) * (.35 + .65 * groove) * smoothstep(.33, .42, r);
  hot = vec2(pow(w.x, 1.6) * .75 + shine * .55 + w.z * .35 * step(.82, rnd.x), (.66 + .50 * groove) * smoothstep(.045, .06, r) * (1. - .75 * label) + rim * .9 + shine * .5);
  float dust = step(.90, rnd.z) * rim, life = fract(rnd.y + uT * .1);
  float z = w.x * .21 * sin(r * 16. - uT * 5.) * (1. - .4 * r) + .012 * groove + (lum - .35) * .10 + dust * life * (rnd.x - .5) * .3;
  vec3 v = vec3(c * (.56 + .022 * uKick) * (1. + dust * life * .8), z);
  float k = -.70 + .13 * sin(uT * .27) * (1. - .6 * uCalm);
  return vec3(v.x, v.y * cos(k) - v.z * sin(k), v.y * sin(k) + v.z * cos(k));
}
vec3 land(vec2 q, vec3 rnd, float lum, out vec2 hot){
  float d = q.y * .5 + .5;
  vec4 w = heard(d * 1.9);
  float side = abs(q.x);
  // bass is the ridge in the middle, high notes are the hills at the edges
  float a = mix(mix(w.x, w.y, smoothstep(.0, .5, side)), w.z, smoothstep(.45, 1., side));
  // the hills keep rolling towards you
  float go = d + uTravel * .20, peaks = .25 + 1.15 * noise(vec2(q.x * 6., go * 11.)) * (.6 + .8 * noise(vec2(q.x * 17., go * 29.)));
  float ridge = smoothstep(.50, .98, noise(vec2(q.x * 6., go * 11.)));
  hot = vec2(pow(a, 1.5) * peaks * 1.2 + ridge * .5, .30 + 1.2 * a * peaks + .9 * ridge);
  return vec3(q.x * (1.1 + 2.6 * d), -.42 + (.10 + a) * peaks * mix(.34, .85, d) * smoothstep(1.02, .80, d), 1.45 - pow(d, 1.35) * 4.6);
}
vec3 planet(vec2 q, vec3 rnd, float lum, out vec2 hot){
  float lon = q.x * PI + uT * .22, y = clamp(q.y, -.999, .999), ring = sqrt(1. - y * y);
  vec4 w = heard(abs(y) * .75);
  float spike = pow(noise(vec2(q.x * 9. + 20., q.y * 9. + uT * .3)), 3.) * 1.6;
  float r = .40 * (1. + w.x * .26 + spike * (w.y * .35 + w.z * .7) + .05 * uKick);
  // some of it never settles, and circles as a belt
  if (rnd.x > .86){
    float a = rnd.y * 2. * PI + uTravel * (1.4 - .5 * rnd.z), R = .62 + .30 * rnd.z * rnd.z + .10 * w.x;
    hot = vec2(.25 + w.z * 1.2, .25 + 1.6 * pow(rnd.y * rnd.z, 2.));
    vec3 b = vec3(cos(a) * R, (rnd.x - .93) * .10 * (1. + 3. * w.z), sin(a) * R);
    return vec3(b.x, b.y * .94 - b.z * .34, b.z * .94 + b.y * .34);
  }
  hot = vec2(pow(w.x, 1.6) * .5 + spike * w.z * 1.4, .50 + spike * w.y);
  return vec3(cos(lon) * ring, y, sin(lon) * ring) * r;
}
vec3 vortex(vec2 q, vec3 rnd, float lum, out vec2 hot){
  float r = pow(length(q) / 1.15, .8) * 1.05 + .035, a = atan(q.y, q.x);
  vec4 w = heard(r * .8);
  a += uTravel * .62 / (.16 + r) + 2.4 * log(r + .06);
  float arms = pow(.5 + .5 * cos(a * 3. - 9. * log(r + .06)), 2.);
  hot = vec2(pow(w.x, 1.5) * .7 + .8 * exp(-r * 6.) + w.z * step(.93, rnd.x), .16 + 1.25 * arms);
  float h = (rnd.z - .5) * (.02 + .26 * w.y * r * step(.75, rnd.x)) + w.x * .30 * exp(-r * 1.6) * sin(r * 14. - uT * 6.);
  return vec3(cos(a) * r, h + arms * .05, sin(a) * r);
}
vec3 tunnel(vec2 q, vec3 rnd, float lum, out vec2 hot){
  float d = fract(q.y * .5 + .5 + uTravel * .16), a = q.x * PI + d * 1.3 + uT * .10;
  float far = (1. - d) * 9.;
  vec4 w = heard(far * .17);
  float ribs = pow(.5 + .5 * cos(far * 7.5), 6.);
  float r = .98 - w.x * .34 - ribs * .07 * (1. + 2. * w.y) - (rnd.z - .5) * .30 * w.z * step(.8, rnd.x);
  hot = vec2(pow(w.x, 1.4) * 1.2 + ribs * (.5 + 1.4 * w.y) + .8 * smoothstep(5., 8.5, far), .34 + 1.9 * ribs + 1.6 * smoothstep(4.5, 8., far));
  return vec3(cos(a) * r, sin(a) * r, .9 - far);
}
vec3 shape(float which, vec2 q, vec3 rnd, float lum, out vec2 hot){
  if (which < .5) return record(q, rnd, lum, hot);
  if (which < 1.5) return land(q, rnd, lum, hot);
  if (which < 2.5) return planet(q, rnd, lum, hot);
  if (which < 3.5) return vortex(q, rnd, lum, hot);
  return tunnel(q, rnd, lum, hot);
}
void main(){
  ivec2 g = ivec2(gl_VertexID % uSide, gl_VertexID / uSide);
  vec2 uv = (vec2(g) + .5) / float(uSide), q = uv * 2. - 1.;
  vec3 rnd = vec3(hash(vec2(g)), hash(vec2(g) + 71.3), hash(vec2(g) + 191.7));
  vec3 art = textureLod(uArt, disc(q) * vec2(.5, -.5) + .5, .5).rgb;
  float lum = sqrt(dot(art, vec3(.3, .6, .1)));

  // each point sets off at its own moment, bursts outwards, then finds its new place
  float m = clamp(uMorph * 1.55 - .55 * mix(length(q) * .6, rnd.y, .5), 0., 1.), k = m * m * (3. - 2. * m), burst = sin(PI * m);
  vec2 h0, h1; vec3 a = shape(uFrom, q, rnd, lum, h0), b = shape(uTo, q, rnd, lum, h1);
  vec3 p = mix(a, b, k); float hot = mix(h0.x, h1.x, k), shade = mix(h0.y, h1.y, k);
  // most points move with their neighbours, so the picture folds like silk smoke; a few fly free
  float free = step(.90, rnd.x), own = mix(.05, 1.1, free);
  vec3 away = vec3(q * (.7 + .5 * noise(q * 3. + 7.)), .9 * noise(q * 2.4 + 3.) - .15);
  vec3 fold = swirl(vec3(q * 1.9, lum) + rnd * own, uT * .9) + .5 * swirl(vec3(q * 4.6, lum * 2.) + rnd * own, -uT * 1.2);
  p += burst * (away * (.34 + .55 * free * rnd.y) + fold * .36) * (1. - .6 * uCalm);
  // pressure shakes it loose before a drop
  float loose = uOpen * uOpen;
  p += swirl(vec3(q * 2.6, lum * 1.5) + rnd * own, uT * 1.5) * loose * mix(.10, .30, free);
  p += (rnd - .5) * loose * .14 * uHigh * free;
  // a few always peel away and drift, so the rim is alive
  float solid = mix(step(uFrom, .5), step(uTo, .5), k);
  if (rnd.y > .955){
    float life = fract(uT * (.10 + .12 * rnd.x) + rnd.z);
    p += (vec3(q * (.35 + .5 * rnd.x), .5 * rnd.z) + swirl(p * 2. + rnd * 4., uT) * .22) * life * (.35 + uLevel) * solid;
    hot += .5 * (1. - life);
  }
  // the title needs room underneath
  p *= mix(1., .84, uLift * solid); p.y += uLift * .125 * solid;

  vec3 at = vec3(0, uCam.w, 0), dir = vec3(sin(uCam.x) * cos(uCam.y), sin(uCam.y), cos(uCam.x) * cos(uCam.y));
  vec3 eye = at + dir * uCam.z, fw = -dir, rt = normalize(cross(fw, vec3(0, 1, 0))), up = cross(rt, fw);
  vec3 v = p - eye; float depth = dot(v, fw);
  vec2 s = vec2(dot(v, rt), dot(v, up)) * 1.85 / max(depth, .05);
  gl_Position = depth < .06 ? vec4(9, 9, 9, 1) : vec4(s * 2. * vec2(uRes.y / uRes.x, 1.), 0., 1.);

  // points are exactly as far apart as they are big, so the resting record is a solid, sharp picture
  float pitch = .86 / float(uSide), px = pitch * 1.85 / max(depth, .05) * uRes.y;
  float want = px * mix(1.04, 1.7, max(burst, 1. - solid) * .8) * (1. + 1.6 * step(.985, rnd.x) * hot);
  vSize = clamp(want, 1., 7.);
  gl_PointSize = vSize;

  float lit = min(mix(2.6, 1.7, solid), .22 / (dot(textureLod(uArt, vec2(.5), 9.).rgb, vec3(.3, .6, .1)) + .05));
  vec3 c = art * lit * (.72 + .42 * uLevel + .20 * uKick);
  // black stays black: only scattered glints light up where the cover is dark
  c *= mix(1., smoothstep(.0, .10, dot(c, vec3(.3, .6, .1))), .6);
  c += art * hot * lit * 1.3 + mix(uAccent, uKey, .5) * hot * 2.2 * step(.955, rnd.z);
  c *= shade * uDawn;
  // never over the title
  c *= 1. - .9 * uLift * smoothstep(-.17, -.25, s.y);
  // flung points: most dim, a few blazing
  c *= mix(1., .42 + 3.5 * pow(rnd.z, 9.), burst);
  c += mix(art, uKey, .5) * burst * uPunch * .5;
  // overlapping shells would add up to white
  c *= mix(1., .72, 1. - solid);
  c *= smoothstep(mix(7.8, 10.5, step(3.5, uTo)), 3.2, depth) * smoothstep(.06, .30, depth);
  // smaller than a pixel: fade instead of flickering
  c *= min(1., want * want);
  vColor = c;
}`;

export default {
    name: 'Pulse',
    font: { family: 'League Gothic', upper: true, space: 0.2, gap: 0.07 },
    colors: { key: [0.80, 0.90, 1.0], accent: [0.02, 0.45, 0.60], deep: [0.30, 0.02, 0.35] },
    tint: p => p,
    grade: { exposure: 1.0, bloom: 0.15, grain: 0.03 },

    points: {
        side: 720,
        vert: VERT,
        frag: `#version 300 es
precision highp float;
in vec3 vColor; in float vSize; out vec4 o;
void main(){
  // tiny ones are plain pixels, close ones are soft round lights
  vec2 d = gl_PointCoord * 2. - 1.;
  float r = dot(d, d), soft = smoothstep(2.6, 5., vSize);
  o = vec4(vColor * mix(1., exp(-r * 2.6) * 1.5, soft), 0.);
}`,
    },

    // Behind and below the particles: the dark, and the title.
    emit: `${HEAD}
uniform float uLift, uKick, uTo;
void main(){
  vec2 p = screen(), h = p * vec2(.72, 1.) - vec2(0, .06);
  vec3 air = textureLod(uArt, .5 + .35 * sin(p * 1.3 + uT * .06), 7.5).rgb;
  vec3 col = air * exp(-dot(h, h) * 3.4) * (.020 + .050 * uLevel + .050 * uKick + .22 * uPunch);
  Ink k = ink(p);
  float aa = 1.2 / uRes.y, lit = smoothstep(0., .35, k.age) * (1. - uOut);
  col *= 1. - .7 * smoothstep(.05, -.01, k.soft) * lit;
  col += smoothstep(aa, -aa, k.d) * lit * mix(uKey, vec3(1), .5) * (.8 + .4 * k.power);
  o = vec4(col, 1.);
}`,

    comp: `${HEAD}${RESOLVE}
uniform sampler2D uE, uG1, uG3, uG5;
uniform float uKick, uSince;
void main(){
  vec2 uv = gl_FragCoord.xy / uRes, p = screen();
  vec3 col = texture(uE, uv).rgb;
  // light streams off the bright parts, harder on the beat
  vec2 mid = vec2(.5, .53), step_ = (uv - mid) / 26. * .62, s = uv - step_ * hash(gl_FragCoord.xy + fract(uT) * 91.);
  vec3 beam = vec3(0); float w = 1., W = 0.;
  for (int i = 0; i < 26; i++){ beam += max(textureLod(uG1, s, 0.).rgb - .22, 0.) * w; W += w; w *= .92; s -= step_; }
  col += beam / W * (.14 + .50 * uKick + 1.2 * uPunch) * (1. - .6 * uTitle);
  vec3 g3 = texture(uG3, uv).rgb, g5 = texture(uG5, uv).rgb;
  float haze = fbm(p * vec2(1.4, 1.9) + vec2(uT * .04, -uT * .03));
  col += g5 * (.07 + .26 * haze) + g3 * .04;
  // the shock of a drop
  float r = length(p), front = uSince * 1.9;
  col += mix(uKey, uAccent, .4) * exp(-pow((r - front) / (.02 + .05 * uSince), 2.)) * exp(-uSince * 3.4) * .5 * (1. - uCalm);
  col *= smoothstep(1.5, .40, length(p * vec2(.68, 1.)));
  o = vec4(col, 1.);
}`,
};
