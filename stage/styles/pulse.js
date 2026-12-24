import { HEAD, RESOLVE } from './common.js';

// No words, so the cover takes the stage: printed on silk, floating over a record made of light.
export default {
    name: 'Pulse',
    font: { family: 'League Gothic', upper: true, space: 0.2, gap: 0.07 },
    colors: { key: [0.80, 0.90, 1.0], accent: [0.02, 0.45, 0.60], deep: [0.30, 0.02, 0.35] },
    tint: p => p,
    grade: { exposure: 1.0, bloom: 0.36, grain: 0.035 },
    fallback: 'afterglow',

    emit: `${HEAD}
mat2 turn(float a){ return mat2(cos(a), sin(a), -sin(a), cos(a)); }
const float HALF = .335;
// how far the silk is pushed out of flat
float billow(vec2 q){
  float a = .052 * sin(q.x * 6.2 + uT * 1.05 + 1.6 * sin(q.y * 2.6 + uT * .4));
  a += .034 * sin(q.y * 8.5 - uT * .9 + q.x * 3.6) + .016 * sin((q.x + q.y) * 17. + uT * 1.7);
  float r = length(q);
  a += (.018 + .050 * uBass) * sin(r * 21. - uT * 5.5) * exp(-r * 2.2);
  a += .055 * uBeat * exp(-r * r * 16.);
  // corners lift and curl
  a += .30 * pow(max(abs(q.x), abs(q.y)) / HALF, 5.) * .16 * sin(uT * .7 + q.x * 4.);
  return a;
}
// grooves of a turning record, lifted by the sound
vec3 record(vec3 ro, vec3 rd, float solid, out float along){
  along = 1e3;
  if (rd.y > -1e-3) return vec3(0);
  float t = (-.30 - ro.y) / rd.y; vec3 q = ro + rd * t; float r = length(q.xz);
  float lift = .030 * uBass * sin(r * 16. - uT * 5.) * smoothstep(.2, .5, r) * smoothstep(1.8, .6, r);
  t = (-.30 + lift - ro.y) / rd.y; q = ro + rd * t; r = length(q.xz); along = t;
    float a = atan(q.z, q.x) + uT * .55;
  float g = r * 64., w = fwidth(g), band = smoothstep(.30 + w, .05, abs(fract(g) - .5)) * smoothstep(1.4, .3, w) + .22 * smoothstep(.3, 1.4, w);
  float ring = floor(g), seed = hash(vec2(ring, 3.));
  float arc = .30 + .70 * pow(.5 + .5 * sin(a * (1. + floor(seed * 3.)) + seed * 40. - uT * (.4 + seed)), 3.);
  float wave = .35 + .95 * exp(-abs(fract(r * .75 - uT * .42) - .5) * 9.) * (.4 + uBass) + .9 * uBeat * exp(-pow(r - .55, 2.) * 14.);
  float edge = smoothstep(.17, .30, r) * smoothstep(1.55, .50, r);
  // two bright wedges, like light on vinyl
  float wedge = pow(abs(cos(atan(q.z, q.x) - .7)), 14.) * 1.3;
  vec3 tint = mix(artFlow(vec2(a * .4, r * 1.6), uT * .3), uKey, .25);
  float cell = a * 40.; vec2 gf = vec2(fract(cell) - .5, fract(g) - .5);
  float glint = step(.975 - .03 * uHigh, hash(vec2(ring, mod(floor(cell), 251.)))) * exp(-dot(gf, gf) * 16.) * (.4 + 3.2 * uHigh) * smoothstep(1.2, .2, w);
  return tint * edge * (band * (arc * wave * .55 + wedge * .55) + glint * 1.6);
}
void main(){
  vec2 p = screen();
  p /= 1. + .010 * uBeat;
  float quiet = 1. - uTitle * .85 * (1. - uOut);
  vec3 ro = vec3(0, .50, 1.75), fw = normalize(vec3(0, -.03, 0) - ro), rt = normalize(cross(fw, vec3(0, 1, 0))), up = cross(rt, fw);
  float sway = .06 * sin(uT * .19) * (1. - uCalm); ro.x += sway * 2.;
  vec3 rd = normalize(rt * (p.x - sway) + up * p.y + fw * 1.55);

  vec3 col = vec3(0); float solid = 1e3, cover = 0.;
  // the silk turns slowly; everything is worked out in its own space
  float yaw = .62 * sin(uT * .23), tilt = -.10 + .07 * sin(uT * .31), lean = .05 * sin(uT * .41);
  mat3 M = mat3(cos(yaw), 0, -sin(yaw), 0, 1, 0, sin(yaw), 0, cos(yaw)) * mat3(1, 0, 0, 0, cos(tilt), sin(tilt), 0, -sin(tilt), cos(tilt)) * mat3(cos(lean), sin(lean), 0, -sin(lean), cos(lean), 0, 0, 0, 1);
  vec3 mid = vec3(0, .135 + .012 * sin(uT * .8), 0), lo = (ro - mid) * M, ld = rd * M;
  float t0 = (.16 - lo.z) / ld.z, t1 = (-.16 - lo.z) / ld.z;
  if (t0 > t1){ float x = t0; t0 = t1; t1 = x; }
  float t = t0, stepSize = (t1 - t0) / 40.; bool hit = false; vec3 q; float last = 0.;
  for (int i = 0; i < 41; i++){
    q = lo + ld * t; float d = q.z - billow(q.xy);
    if (i > 0 && d * last < 0.){
      float a = t - stepSize, z = t;
      for (int j = 0; j < 7; j++){ float m = .5 * (a + z); vec3 w = lo + ld * m; if ((w.z - billow(w.xy)) * last < 0.) z = m; else a = m; }
      t = .5 * (a + z); q = lo + ld * t; hit = true;
      if (max(abs(q.x), abs(q.y)) < HALF + .05) break;
      hit = false; t = z;
    }
    last = d; t += stepSize;
  }
  if (hit){
    // the edges fray into smoke
    float rim = HALF - max(abs(q.x), abs(q.y));
    float fray = fbm(q.xy * 9. + vec2(0, -uT * .35)) * .062 + noise(q.xy * 46. + vec2(0, -uT * .8)) * .012;
    cover = smoothstep(-.004, .016, rim - fray + .012);
    if (cover > .01){
      solid = t;
      float e = .0035, h = billow(q.xy);
      vec3 n = normalize(vec3(h - billow(q.xy + vec2(e, 0)), h - billow(q.xy + vec2(0, e)), e));
      if (dot(n, ld) > 0.) n = -n;
      vec3 l = normalize(vec3(-.55, .75, .60)), l2 = normalize(vec3(.9, -.1, .25)), v = -ld;
      l = normalize(l * M); l2 = normalize(l2 * M);
      vec2 at = q.xy / HALF * .5 + .5; at.y = 1. - at.y;
      vec3 art = texture(uArt, clamp(at, .004, .996)).rgb;
      float dif = max(dot(n, l), 0.), hv = max(dot(n, normalize(l + v)), 0.);
      float graze = pow(1. - max(dot(n, v), 0.), 3.);
      col = art * (.10 + 1.30 * dif);
      col += mix(art, uKey, .5) * (pow(hv, 42.) * .85 + pow(hv, 9.) * .12);
      col += mix(uAccent, uKey, .3) * (graze * .55 + pow(max(dot(n, normalize(l2 + v)), 0.), 24.) * .35);
      col += art * uBeat * .35;
      // embers where it frays
      col += mix(uAccent, uKey, .5) * exp(-abs(rim - fray + .006) * 260.) * (.8 + 1.6 * uHigh);
      col *= (.62 + .45 * uLevel + .15 * uBeat) * cover;
    }
  }
  float far; vec3 disk = record(ro, rd, solid, far);
  disk *= mix(1., quiet, smoothstep(-.18, -.26, p.y) * smoothstep(.95, .45, abs(p.x)));
  col += disk * (.55 + .7 * uLevel) * (far < solid ? 1. : 1. - cover);
  // the cover's own light falls on the record below
  if (far < 1e2){ vec3 g = ro + rd * far; col += artFlow(g.xz * .8, uT * .2) * exp(-dot(g.xz, g.xz) * 7.) * .16 * (.5 + uLevel) * (1. - cover); }
  // threads of ash lifting off the edges
  for (int i = 0; i < 2; i++){
    float fi = float(i), sc = 15. + fi * 9.; vec2 g = p * sc + vec2(sin(uT * .5 + p.y * 5. + fi) * .8, -uT * (.8 + .5 * fi));
    vec2 id = floor(g), r = hash2(id + fi * 17.), f = fract(g) - .5 - (r - .5) * .7;
    float zone = smoothstep(.62, .25, length((p - vec2(0, .12)) * vec2(.9, .8)));
    col += mix(uAccent, uKey, r.y) * step(.86, r.x) * exp(-dot(f, f) * 260.) * zone * (.25 + 1.3 * uHigh + .5 * uBeat) * (1. - cover);
  }

  Ink k = ink(screen());
  float aa = 1.2 / uRes.y, lit = smoothstep(0., .35, k.age - k.u * .3) * (1. - uOut);
  col += smoothstep(aa, -aa, k.d) * lit * uKey * (.7 + .5 * k.power);
  o = vec4(col, 1.);
}`,

    comp: `${HEAD}${RESOLVE}
uniform sampler2D uE, uG1, uG3, uG5;
void main(){
  vec2 uv = gl_FragCoord.xy / uRes, p = screen();
  vec3 g3 = texture(uG3, uv).rgb, g5 = texture(uG5, uv).rgb;
  vec2 d = p * vec2(1.4, 2.);
  float haze = smoothstep(.2, .85, fbm(d + vec2(uT * .03, -uT * .02) + .8 * fbm3(d * 1.4 - uT * .04)));
  vec3 col = resolve(uE, uv) + (g5 * .9 + g3 * .35) * haze * .65;
  col *= smoothstep(1.35, .35, length(p * vec2(.72, 1.)));
  o = vec4(col, 1.);
}`,
};
