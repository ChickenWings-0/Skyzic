import { HEAD, RESOLVE, FLOOR } from './common.js';

// Letters made of liquid metal. Each word pools together out of droplets as it is sung.
export default {
    name: 'Chrome',
    font: { family: 'Dela Gothic One', upper: false, space: 0.3, gap: 0.06 },
    colors: { key: [0.86, 0.93, 1.0], accent: [0.05, 0.16, 1.0], deep: [0.86, 1.0, 0.12] },
    tint: p => ({ key: p.key.map(c => 0.55 + 0.45 * c), accent: p.accent, deep: p.deep.map(c => Math.min(1, c * 1.3)) }),
    grade: { exposure: 1.0, bloom: 0.30, grain: 0.03 },

    emit: `${HEAD}
const float SLAB = .125;
float smax(float a, float b, float k){ float h = max(k - abs(a - b), 0.) / k; return max(a, b) + h*h*h*k*(1./6.); }
float smin(float a, float b, float k){ return -smax(-a, -b, k); }
Ink gInk;
float drops(vec3 p){
  float d = 9.;
  for (float i = 0.; i < 6.; i++){
    float a = uT * (.22 + .05 * i) + i * 2.1;
    vec3 c = vec3(sin(a) * (.22 + .05 * i), cos(a * 1.31) * .11, sin(a * .7 + i) * .05);
    d = smin(d, length(p - c) - (.058 + .030 * sin(i * 3.7) + .022 * uBass + .012 * uBeat), .13);
  }
  d += .006 * sin(p.x * 21. + uT * 2.) * sin(p.y * 19. - uT * 1.6) * (.4 + uMid);
  return d + (1. - uBreath) * .22;
}
float map(vec3 p){
  float d = 9.;
  if (uN > 0){
    float z0 = uInk.y;
    vec2 q = p.xy;
    float w1 = noise(q * 4.5 + vec2(uT * .35, p.z * 3.)), w2 = noise(q * 4.5 + vec2(9., -uT * .3 + p.z * 3.));
    float loose = max(uHold, uMelt);
    // melting: the lower half runs away downward
    float run = pow(noise(vec2(q.x * 8., 2.)), 2.) * uMelt * uMelt;
    q.y += run * 1.1 * smoothstep(.22, -.5, q.y);
    q += (vec2(w1, w2) - .5) * (.010 + .045 * loose + .014 * uBeat) * z0;
    Ink k = ink(q); gInk = k;
    float a = max(k.age, 0.);
    float born = step(0., k.age) * (1. - exp(-a * 7.5) * cos(a * 10.));
    float gone = max(uOut * uOut, smoothstep(.45, 1., uMelt));
    float shrink = ((1. - clamp(born, 0., 1.06)) * .070 + gone * .085) * z0;
    float blobs = (noise(q * 13. / sqrt(z0) + uT * .8) - .5) * .07 * z0 * clamp(1. - born + gone * 1.5, 0., 1.);
    float inside = clamp(-(k.soft + shrink + blobs) / (.040 * z0), 0., 1.);
    float puff = (.014 + .070 * sqrt(inside * (2. - inside))) * z0;
    d = smax(k.d + shrink + blobs, abs(p.z) - puff, .030 * z0);
  }
  if (uBreath > .001) d = min(d, drops(p));
  return d;
}
// How much a letter covers this spot. It grows together with the metal, and there's none before the word is sung.
float covers(vec2 p, float edge){
  Ink k = ink(p); float a = max(k.age, 0.);
  float grown = step(0., k.age) * clamp(1. - exp(-a * 7.5) * cos(a * 10.), 0., 1.);
  return smoothstep(edge, -edge, k.d + (1. - grown) * .070 * uInk.y) * smoothstep(0., .25, a);
}
vec3 normal(vec3 p){
  float h = uN > 0 ? .0014 + .0022 * uInk.y : .0030; vec2 e = vec2(h, -h);
  return normalize(e.xyy * map(p + e.xyy) + e.yyx * map(p + e.yyx) + e.yxy * map(p + e.yxy) + e.xxx * map(p + e.xxx));
}
float panel(vec2 q, vec2 c, vec2 s, float soft){ vec2 a = abs(q - c) - s; return smoothstep(soft, -soft, max(a.x, a.y)); }
// the studio the metal is reflecting
vec3 studio(vec3 r){
  vec2 q = vec2(atan(r.x, -r.z) / 3.14159, r.y);
  q.x += .07 * sin(uT * .31) + .05 * uPunch;
  q += (noise(q * 3. + uT * .1) - .5) * .12;
  vec3 c = vec3(.004, .005, .009);
  c += uKey * 2.7 * panel(q, vec2(-.16, .55), vec2(.24, .080), .03);
  c += uKey * 1.4 * panel(q, vec2(.46, .22), vec2(.045, .42), .02);
  c += uKey * .8 * panel(q, vec2(-.62, .1), vec2(.03, .6), .025);
  c += uAccent * 2.2 * smoothstep(.10, -.75, q.y) * smoothstep(-1.2, -.35, q.y + .25 * sin(q.x * 5.));
  c += uAccent * 3.0 * panel(q, vec2(.12, -.28), vec2(.34, .035), .025);
  c += uDeep * 2.0 * panel(q, vec2(-.36, -.08), vec2(.12, .018), .015) * (.4 + uMid);
  // the cover hangs in the room as well
  c += artFlow(q * 1.6, uT * .5) * 1.1 * panel(q, vec2(.05, .16), vec2(.30, .16), .10);
  return c * (1. + .5 * uBeat + 1.2 * uPunch);
}
void main(){
  vec2 p = screen();
  p /= 1. + .09 * uPunch + .010 * uBeat;
  float a = .15 * sin(uT * .42) + .05 * sin(uT * .9), b = .08 * cos(uT * .37);
  a *= 1. - .8 * uCalm; b *= 1. - .8 * uCalm;
  mat3 cam = mat3(cos(a), 0, -sin(a), 0, 1, 0, sin(a), 0, cos(a)) * mat3(1, 0, 0, 0, cos(b), sin(b), 0, -sin(b), cos(b));
  vec3 ro = cam * vec3(0, 0, 2.2), rd = normalize(cam * vec3(p, -2.2));

  // the drop: a lit wall, and the metal turns black against it
  vec3 bg = vec3(.0004, .0006, .0012);
  if (uFlip > .5){
    float r = length(p * vec2(.72, 1.05) - vec2(0, .04));
    vec3 wall = mix(uAccent * .80 + uKey * .035, uAccent * .035, smoothstep(.0, .98, r));
    float ring = sin(r * 34. - uT * 5.) * .5 + .5;
    wall *= .80 + .20 * ring * smoothstep(1., .2, r) + .30 * uBeat + 1.3 * uPunch;
    wall += uKey * .30 * exp(-dot(p - vec2(0, .30), p - vec2(0, .30)) * 26.) * (.4 + uPunch);
    if (uN > 0){
      wall *= 1. - .42 * covers(p * 1.01, .006) * (1. - uOut);
      // The soft shadow is an average of many small sharp ones. Spreading one out instead would fill
      // each word's rectangle in the texture and show its edges.
      float soft = 0., turn = hash(gl_FragCoord.xy) * 6.283;
      for (float i = 0.; i < 14.; i++)
        soft += covers(p + vec2(-.012, .022) + sqrt((i + .5) / 14.) * .034 * uInk.y * vec2(cos(i * 2.4 + turn), sin(i * 2.4 + turn)), .012);
      wall *= 1. - .40 * soft / 14. * (1. - uOut);
    }
    bg = wall * uWall;
  }

  bool any = uN > 0 || uBreath > .001;
  float slab = uBreath > .001 ? .20 : SLAB;
  float t = (slab - ro.z) / rd.z, tEnd = (-slab - ro.z) / rd.z;
  float near = 1e3; bool hit = false; vec3 pos;
  if (any) for (int i = 0; i < 72; i++){
    pos = ro + rd * t;
    float d = map(pos);
    near = min(near, d / t);
    if (d < .0008){ hit = true; break; }
    t += max(d * .62, .0011);
    if (t > tEnd) break;
  }
  vec3 col = bg;
  if (hit){
    vec3 n = normal(pos), r = reflect(rd, n);
    float fr = pow(1. - max(dot(n, -rd), 0.), 5.);
    vec3 tint = mix(vec3(.93, .95, 1.), vec3(.16, .17, .22), uFlip);
    vec3 metal = studio(r) * mix(tint, vec3(1.), fr);
    metal += studio(reflect(rd, normalize(n + .25))) * .12 * tint;
    // a glint sweeps across as the word is sung
    if (uN > 0){
      float sweep = gInk.age / max(gInk.len, .2) - gInk.u * .8;
      metal += uKey * 2.0 * exp(-sweep * sweep * 50.) * pow(max(n.y * .6 + n.z * .5, 0.), 3.) * gInk.power;
    }
    metal += mix(uKey, uAccent, .5) * fr * mix(.4, 1.6, uFlip);
    col = metal;
  } else if (any){
    col += uKey * .10 * smoothstep(2.2 / uRes.y, 0., near);
  }
  o = vec4(col, 1.);
}`,

    comp: `${HEAD}${RESOLVE}${FLOOR}
uniform sampler2D uE, uG1, uG3, uG5;
void main(){
  vec2 uv = gl_FragCoord.xy / uRes, p = screen();
  vec3 e = resolve(uE, uv);
  vec3 g3 = texture(uG3, uv).rgb, g5 = texture(uG5, uv).rgb;
  vec3 col = e;
  // a pool of the same metal lies underneath, with no edge to it
  float h = floorLine(), depth = (h - p.y) / .34;
  float pool = smoothstep(-.02, .10, depth) * (1. - uFlip) * (1. - .4 * uTitle);
  if (pool > .001){
    float z = max(depth, 0.);
    float wave = fbm3(vec2(p.x * 2.6 + uT * .12, p.y * 13. - uT * .22)) - .45;
    float fine = noise(vec2(p.x * 9., p.y * 50. + uT)) - .5;
    vec2 muv = vec2(p.x + wave * .16 * (.15 + z), 2. * h - p.y + wave * .12 * (.2 + z) + fine * .010) * uRes.y / uRes + .5;
    vec3 r = mix(textureLod(uG1, muv, 0.).rgb, textureLod(uG3, muv, 0.).rgb, .25 + .5 * z);
    float sheen = smoothstep(.06, .30, wave);
    col += pool * (r * 1.05 * exp(-z * 1.1) + (uAccent * .8 + uKey * .1) * sheen * dot(g5, vec3(.35)) * 1.1);
  }
  col += g5 * .12 + g3 * .05;
  o = vec4(col, 1.);
}`,
};
