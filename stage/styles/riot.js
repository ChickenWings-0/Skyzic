import { HEAD } from './common.js';
import { clamp, fract } from '../math.js';

// A photocopied zine. Every few words get a page of their own, slammed down on the beat: black ink,
// white paper and one color. The record's cover is printed in coarse dots, and the last page tears in half.

const hash = n => fract(Math.sin(n * 127.1 + 3.7) * 43758.5453);
const WALL = 0, STRIPS = 1, ECHO = 2, TINY = 3, DRAG = 4;
const WHITE = 0, BLACK = 1, SPOT = 2;

function layoutOf(line) {
    if (!line || line.title)
        return STRIPS;
    if (line.last)
        return WALL;
    const words = line.rows.flat().length, chars = [...line.text].length, d = line.dice[0];
    const fits = line.rows.length === 1 && chars <= 9 ? [ECHO, WALL, DRAG, ECHO, WALL, TINY] : words > 1 ? [WALL, STRIPS, WALL, STRIPS, DRAG] : [WALL, DRAG, STRIPS];
    const pick = fits[Math.floor(d * fits.length)];
    // Smearing is for short words in plain letters, or nobody could read them.
    if (pick === DRAG && (/[^\u0000-\u024f]/.test(line.text) || Math.max(...line.rows.flat().map(w => w.text.length)) > 8))
        return WALL;
    return pick === TINY && line.chorus ? ECHO : pick;
}

// Verses are printed on white or black, choruses on the cover's color. One page color for a whole line.
const pageOf = line => !line ? null : line.title ? BLACK : line.last ? SPOT : line.chorus ? (line.dice[3] < 0.7 ? SPOT : BLACK) : line.dice[3] < 0.56 ? WHITE : BLACK;

const PAGE = `
uniform float uBoil, uLayout, uPage, uSeed, uPhoto, uTurn;
uniform vec3 uJolt;
uniform vec2 uTear;
mat2 rot(float a){ float c = cos(a), s = sin(a); return mat2(c, s, -s, c); }
float h1(float n){ return fract(sin(n * 91.345) * 47453.5453); }
`;

export default {
    name: 'Riot',
    font: { family: 'Special Gothic', upper: true, space: 0.24, gap: 0.05 },
    faces: [
        { family: 'Special Gothic', upper: true, space: 0.24, gap: 0.05 },
        { family: 'UnifrakturCook', weight: 700, space: 0.24, gap: 0.02 },
        { family: 'League Gothic', upper: true, space: 0.2, gap: 0.06 },
    ],
    colors: { key: [0.94, 0.90, 0.82], accent: [0.74, 0.012, 0.016], deep: [0.012, 0.011, 0.012] },
    // The most vivid color of the cover becomes the ink. A gray cover gets blood red.
    tint({ key, accent, deep }) {
        const vivid = c => (Math.max(...c) - Math.min(...c)) / Math.max(...c, 1e-4) * Math.sqrt(Math.max(...c));
        const best = [accent, key, deep].sort((a, b) => vivid(b) - vivid(a))[0], top = Math.max(...best, 1e-4), low = Math.min(...best);
        const spot = (top - low) / top < 0.35 ? this.colors.accent : best.map(v => 0.76 * ((v - low * 0.8) / (top - low * 0.8)) ** 1.25 + 0.008);
        return { key: this.colors.key, accent: spot, deep: this.colors.deep };
    },
    grade: { exposure: 1.12, bloom: 0, grain: 0.05, vignette: 0.10, fringe: 0.5 },

    move(show, t, { line, calm, drift }) {
        const n = show.lines.findLastIndex(l => l.from <= t), at = line ?? show.lines[Math.max(n, 0)], T = t + drift;
        // Without words the pages keep turning, but never so fast that they flicker. The title lies on top of them.
        const rest = !line || line.title, next = show.lines[n + 1], from = n < 0 ? 0 : at?.to ?? 0, gap = next && n >= 0 ? next.from - from : Infinity;
        const each = Number.isFinite(gap) ? gap / Math.max(1, Math.floor(gap / 1.9)) : 1.9, pages = n < 0 && next ? (T - next.from) / each : (T - from) / each;
        const turn = rest ? Math.floor(pages) : n, seed = hash((show.seed % 997) + turn * 1.7 + (rest ? 300 : 0));
        let x = 0, y = 0, r = 0, z = 0;
        if (line && !calm) {
            line.rows.flat().forEach((w, i) => {
                const a = t - w.at + 0.015;
                if (a > 0 && a < 0.6) {
                    const k = Math.exp(-a * 15) * (0.6 + 0.7 * w.power), way = hash(n * 7.3 + i * 3.1) * 6.283;
                    x += Math.cos(way) * k * 0.019;
                    y += Math.sin(way) * k * 0.019;
                    r += (hash(n + i * 5.7) - 0.5) * k * 0.06;
                    z += k * 0.05;
                }
            });
        }
        const page = line ? pageOf(line) : show.lines.length && n >= 0 && n < show.lines.length - 1 ? pageOf(at) : BLACK;
        const melt = line?.melt ? clamp((t - line.melt[0]) / (line.melt[1] - line.melt[0])) : 0;
        return {
            uLayout: layoutOf(line), uPage: page, uSeed: seed, uTurn: rest ? pages - turn : clamp((t - at.from) / Math.max(0.3, at.to - at.from)),
            uPhoto: rest ? 1 : line.title ? 1 : line.last ? 0 : line.chorus ? (line.dice[1] < 0.62 ? 1 : 0) : line.dice[1] < 0.36 ? 1 : 0,
            uJolt: [x, y, r + z * 0.001], uBoil: Math.floor(T * (calm ? 4 : 11)), uTear: [melt, z],
        };
    },

    // The artwork, before it goes through the copier.
    emit: `${HEAD}${PAGE}
const float TAU = 6.2831853;
float boil(vec2 p){ return noise(p + uBoil * 3.17); }
// The cover in dots. Gives how much ink lands on a point.
float dots(vec2 p, float cell, float turn, vec2 mid, float zoom, float gain){
  vec2 uv = .5 + (rot((uDice.w - .5) * .7) * (p - mid)) * zoom; uv.y = 1. - uv.y; uv = 1. - abs(1. - mod(uv, 2.));
  vec3 a = textureLod(uArt, uv, 1.5).rgb, all = textureLod(uArt, vec2(.5), 9.).rgb;
  const vec3 L = vec3(.3, .6, .1);
  float lum = pow(dot(a, L), .4545), mean = pow(dot(all, L), .4545); lum = clamp((lum - mean) * 1.75 + .50, .03, .97);
  vec2 g = rot(turn) * p / cell; float s = .5 + .25 * (cos(TAU * g.x) + cos(TAU * g.y)), w = 1.6 / (uRes.y * cell);
  return smoothstep(lum - w, lum + w, s + (gain - .5) * .22);
}
// Rough edges, like toner on cheap paper.
float ragged;
float edge(float d, float rough){ return d + ragged * rough; }
// How a word comes in: too big, and landing hard exactly on time.
float slam(float age, float far){ float k = clamp(1. - (age + .075) / .085, 0., 1.); return 1. + far * k * k * (1. - uCalm); }
vec3 INK = vec3(.011, .010, .011);

void put(inout vec3 c, vec3 ink, float a){ c = mix(c, ink, clamp(a, 0., 1.)); }
void main(){
  vec2 p = screen(); float asp = uRes.x / uRes.y, px = 1.3 / uRes.y;
  p = rot(uJolt.z + (h1(uBoil) - .5) * .003) * (p + uJolt.xy + (vec2(h1(uBoil + 3.), h1(uBoil + 7.)) - .5) * .0022) / (1. + uTear.y + .012 * uBeat * (1. - uCalm) + .025 * uTurn);
  ragged = (noise(p * 210. + uBoil * 5.) - .5) * .0036 + (noise(p * 70. + uBoil) - .5) * .0030;
  vec3 white = uKey, spot = uAccent;
  vec3 page = uPage < .5 ? white : uPage < 1.5 ? INK : spot, ink = uPage < .5 ? INK : uPage < 1.5 ? white : INK, second = uPage > 1.5 ? white : spot;
  vec3 col = page;

  // the cover, blown up until it's only dots
  if (uPhoto > .5){
    vec2 mid = vec2((h1(uSeed * 91.) - .5) * .9, (h1(uSeed * 57.) - .5) * .35) * (uN > 0 && uTitle < .5 ? 1. : .45);
    float zoom = mix(.34, .62, h1(uSeed * 33.)) * (1. - .05 * uTurn), cell = mix(.0125, .021, h1(uSeed * 71.));
    float k = dots(p, cell, .42, mid, zoom, .5 + .10 * uBeat);
    // white ink on black, black ink on the rest
    col = uPage < 1.5 && uPage > .5 ? mix(mix(white, spot, step(.5, h1(uSeed * 19.)) * .97), INK, k) : mix(page, INK, k * .94);
    // sometimes the second color is printed off to one side
    if (uPage < .5) put(col, spot, dots(p + vec2(.010, -.007), cell, .42 + 1.2, mid, zoom, .30) * (1. - k) * .9);
  } else if (uPage > 1.5 || h1(uSeed * 13.) > .60){
    // rays bursting from behind the words
    vec2 q = p - vec2((h1(uSeed * 3.) - .5) * .5, -.10); float a = atan(q.y, q.x) / TAU, n = 22.;
    float ray = abs(fract(a * n + uSeed * 9. + .02 * uBoil * step(.5, uBeat)) - .5) * 2., r = length(q);
    float jag = (noise(vec2(floor(a * n + uSeed * 9.) * 3.1, 1.)) - .5) * .22 + (boil(q * 40.) - .5) * .02;
    put(col, uPage < .5 ? spot : uPage < 1.5 ? spot * .9 : INK, smoothstep(px * 14., -px * 14., (ray - (.08 + .62 * smoothstep(.25, 1.25, r + jag))) * r * .3) * step(.36, r + jag));
  }

  if (uN > 0){
    // fit the lettering to the page, whatever its shape
    vec2 inkbox = vec2(uBox.z - uBox.w + 2. * uInk.x, 2. * uInk.x), q0 = p;
    float wide = asp * .925 / inkbox.x, tall = .86 / inkbox.y;
    if (uLayout == 0. || uLayout == 4.){
      // WALL and DRAG: stretched until it touches every edge
      vec2 s = vec2(wide, min(tall, wide * 2.5)); s.x = min(s.x, s.y * 2.1);
      float tilt = (uDice.y - .5) * (uLayout == 4. ? .02 : .07), m = min(s.x, s.y);
      vec3 plate = vec3(0); float a = 0., b = 0.;
      for (int i = 0; i < min(uN, 10); i++){
        float age = uT - uW[i].x; if (age < -.075) continue;
        float n = age < .02 ? 3. : 1.;
        for (float j = 0.; j < n * 2.; j++){
          // every other look is the second color, printed a little off
          float k = slam(age - floor(j * .5) * .008, .36), off = mod(j, 2.); vec2 q = rot(tilt + (k - 1.) * .10 * (h1(float(i) + uSeed) - .5)) * q0 / k + off * vec2(.016, .013);
          float in_ = smoothstep(px, -px, edge(word(i, q / s) * m, 1.));
          if (off < .5) a += in_ / n; else b = max(b, in_);
        }
      }
      // on a printed page the letters need a clean edge to stay readable
      if (uPhoto > .5){ float halo = 9.; for (int i = 0; i < min(uN, 10); i++) if (uT > uW[i].x - .03) halo = min(halo, word(i, rot(tilt) * q0 / s) * m); put(col, page, smoothstep(px, -px, edge(halo - .020, 2.))); }
      put(col, second, b * .96); put(col, ink, a);
    } else if (uLayout == 2.){
      // ECHO: one row, over and over
      float s = min(wide * 1.02, .30 / inkbox.y * 1.25), high = inkbox.y * s * 1.13, row = round(p.y / high);
      vec2 q = vec2(p.x, p.y - row * high) ; float way = mod(row, 2.) < .5 ? 1. : -1.; q.x += way * row * .02 * sin(uT * 2.) ;
      float hit = 0.;
      for (int i = 0; i < min(uN, 6); i++){
        float age = uT - uW[i].x - abs(row) * .045; if (age < -.075) continue;
        float k = slam(age, row == 0. ? .4 : .2), d = word(i, q / k / s) * s;
        float fill = smoothstep(px, -px, edge(d, 1.)), line_ = smoothstep(px, -px, edge(abs(d + .0055) - .0042, .5));
        if (row == 0.){ put(col, page, smoothstep(px, -px, d - .020) * uPhoto); put(col, second, smoothstep(px, -px, edge(word(i, (q + vec2(.014, .011)) / k / s) * s, 1.))); put(col, ink, fill); }
        else { put(col, page, fill * uPhoto); put(col, mod(row, 3.) == 0. ? second : ink, mod(abs(row), 2.) < .5 ? fill : line_); }
      }
    } else if (uLayout == 3.){
      // TINY: hardly anything on the page, and somebody circled it
      float s = min(.40 / inkbox.x, .15 / inkbox.y), age = uT - uW[0].x; vec2 c = vec2((uDice.x * 7. - floor(uDice.x * 7.) - .5) * .5, (uDice.y - .5) * .24), q = p - c;
      put(col, page, .96);
      for (int i = 0; i < min(uN, 6); i++) if (uT > uW[i].x - .02) put(col, ink, smoothstep(px, -px, edge(word(i, q / s) * s, .6)));
      vec2 r = inkbox * s * .5 * vec2(1.25, 1.9) + .035; float a = atan(q.y / r.y, q.x / r.x) / TAU + .5, ring = 0.;
      for (float k = 0.; k < 3.; k++){
        float way = a + k, R = .96 + .22 * (noise(vec2(way * 4.3, uSeed * 40.)) - .5) + .12 * way, d = abs(length(q / r) - R) * min(r.x, r.y);
        float drawn = step(way / 2.6, clamp((age - .03) / .26, 0., 1.)), thick = .0070 * smoothstep(0., .10, way) * smoothstep(2.62, 2.3, way), dry = smoothstep(.20, .55, noise(vec2(way * 70., d * 700. + 9.)) + .25 * smoothstep(.006, .0, d));
        ring = max(ring, smoothstep(thick + .0016, thick - .0016, d + (noise(q * 75.) - .5) * .003) * drawn * (.40 + .60 * dry));
      }
      put(col, uPage > 1.5 ? INK : spot, ring);
    } else {
      // STRIPS: every word on its own torn piece of paper
      float s = min(min(wide * .88, .66 / inkbox.y), uTitle > .5 ? .55 / inkbox.x * 1.6 : 9.);
      for (int i = 0; i < min(uN, 14); i++){
        float age = uT - uW[i].x, id = float(i) + uSeed * 50.; if (age < -.075) continue;
        float k = slam(age, .45), far = k - 1.; vec4 r = uR[i];
        vec2 c = r.xy * s * vec2(1.0 + .10 * uTitle, 1.0 + .20 * (1. - uTitle)) + (vec2(h1(id), h1(id + 3.)) - .5) * vec2(.05, .010) * (1. - uTitle);
        vec2 q = rot((h1(id + 1.) - .5) * (uTitle > .5 ? .05 : .17 * min(1., .34 / (r.z * s))) + far * .3) * (p - c) / k, hs = r.zw * .5 * s + vec2(.030, .010) * (.4 + s * .6);
        float rip = (noise(q * 16. + id * 7.) - .5) * .020 + (noise(q * 60. + id) - .5) * .008 + (noise(q * 190.) - .5) * .003;
        vec2 e = abs(q) - hs; float d = max(e.x, e.y) + rip * (e.x > e.y ? 1.5 : .8);
        // its shadow, further away while it's still coming down
        vec2 qs = q + vec2(-.010, .014) * (1. + far * 9.); vec2 es = abs(qs) - hs; float ds = max(es.x, es.y) + rip;
        put(col, col * .12, smoothstep(.018 + far * .1, -.012 - far * .1, ds) * .75);
        float kind = i == uN - 1 && uN > 1 && uTitle < .5 ? 2. : mod(float(i) + floor(uSeed * 7.), 2.);
        vec3 back = kind == 2. ? (uPage > 1.5 ? white : spot) : kind == 0. ? INK : white, fore = kind == 0. ? white : INK;
        if (kind == 2. && uPage < 1.5) fore = white;
        float grain = .90 + .16 * noise(q * vec2(60., 220.)) - .10 * smoothstep(.62, .75, noise(q * vec2(5., 40.) + id));
        // torn paper shows its white middle along the edge
        put(col, white * (.92 + .16 * noise(q * 150.)), smoothstep(px, -px, d));
        put(col, back * grain, smoothstep(px, -px, d + .0050 + .010 * noise(q * 28. + id * 3.)));
        put(col, fore, smoothstep(px, -px, edge(word(i, q / s + r.xy) * s, .8)));
      }
    }
  }
  o = vec4(col, 1.);
}`,

    // The copier: it drags, slips and runs low on toner. Then the page tears.
    comp: `${HEAD}${PAGE}
uniform sampler2D uE, uG1, uG5;
vec2 toUv(vec2 p){ return p * uRes.y / uRes + .5; }
vec3 scan(vec2 p){
  float since = uN > 0 ? uT - uW[0].x : 9., hit = exp(-max(since, 0.) * 13.) * step(-.05, since) * (1. - uCalm);
  // strips of the page slip sideways when a word lands
  float band = floor(p.y * 13. + h1(uBoil) * 3.), slip = (h1(band + floor(since * 9.) * 7.) - .5) * step(.45, h1(band * 3.1 + uSeed * 9.));
  p.x += slip * (.16 * hit + .05 * uPunch);
  if (uLayout == 4. && uN > 0){
    // the page was pulled while it was being copied
    float y0 = mix(-.27, -.10, uDice.z), pull = smoothstep(.10, .55, uT - uW[min(uN, 40) - 1].x), below = y0 - p.y;
    if (below > 0.){ float w = noise(vec2(p.x * 5., uSeed * 30.)); p.y = y0 - below * mix(1., .12 + .20 * w, pull); p.x += (noise(vec2(below * 7. + uSeed * 20., 2.)) - .5) * .10 * below * 3. * pull; }
  }
  vec2 uv = toUv(p); vec3 c = texture(uE, uv).rgb;
  // two bad copies on top of each other
  c.r = mix(c.r, texture(uE, uv + vec2(.0016, .0006)).r, .8);
  float lum = dot(c, vec3(.3, .6, .1)), dark = smoothstep(.30, .02, lum);
  // worn toner: pinholes and pale streaks in the black
  float worn = smoothstep(.745, .86, noise(R2 * p * 150. + 9.) * .40 + noise(R2 * R2 * p * 430.) * .38 + fbm3(p * 3.4 + uSeed * 20.) * .42);
  float streak = smoothstep(.72, .95, noise(vec2(p.x * 46., p.y * 1.3 + uSeed * 9.))) * smoothstep(.35, .7, fbm3(p * 2. + 3.));
  c += dark * uKey * (worn * .26 + streak * .055 + .012 * fbm3(p * 5.));
  // paper: fibers, folds, and specks on the glass
  float fiber = noise(p * vec2(420., 160.)) * .5 + noise(p * vec2(130., 480.)) * .5;
  c *= mix(1., .86 + .20 * fiber + .10 * fbm3(p * 2.2 + 8.), 1. - dark);
  vec2 wob = R2 * p + .012 * vec2(noise(p * 85.), noise(p * 85. + 31.)) + .004 * vec2(noise(p * 260.), noise(p * 260. + 17.));
  float speck = smoothstep(.945, .965, noise(wob * 74. + uBoil * 13.1)) + smoothstep(.965, .975, noise(wob * vec2(19., 27.) + floor(uBoil / 3.) * 7.7));
  c = mix(c, dark > .5 ? uKey * .8 : vec3(.02), clamp(speck, 0., 1.) * .85);
  for (float i = 0.; i < 2.; i++){
    float a = i * 1.5708 + (h1(i + 40.) - .5) * .05, d = dot(p - vec2(.21, -.07), vec2(cos(a), sin(a))) + (noise(p * 6. + i * 9.) - .5) * .004;
    c *= 1. + .16 * smoothstep(.010, .0, abs(d - .003)) - .24 * smoothstep(.007, .0, abs(d + .003)); c += uKey * .05 * dark * smoothstep(.0035, .0, abs(d));
  }
  // the edge of the glass
  vec2 e = vec2(uRes.x / uRes.y * .5, .5) - abs(p); float rim = min(e.x, e.y) - .010 - .016 * noise(p * 7. + uSeed * 5.) - .006 * noise(p * 50.);
  c = mix(vec3(.010), c, smoothstep(-.003, .004, rim));
  return c;
}
void main(){
  vec2 p = screen(), q = p; float tear = uTear.x, print = 1., shade = 1., lip = 0.;
  if (tear > 0.){
    // a rip runs down the page, then the halves fall away
    vec2 dir = normalize(vec2(1., .26)); float along = dot(p, vec2(-dir.y, dir.x)), run = smoothstep(.0, .16, tear), px = 1.4 / uRes.y;
    float open_ = smoothstep(-.62, .62, .62 - along + (run * 2.4 - 1.2)) * run, apart = pow(clamp((tear - .10) / .62, 0., 1.), 2.2);
    float fray = (noise(vec2(along * 70., 4.)) - .3) * .014 + .012; print = 0.;
    for (float s = -1.; s < 2.; s += 2.){
      vec2 k = p - s * dir * (.012 * open_ + apart * 1.25) + vec2(0, apart * apart * (s > 0. ? .9 : .55)); k = rot(-s * apart * .42) * k;
      float al = dot(k, vec2(-dir.y, dir.x)), j = (noise(vec2(al * 6., 3.)) - .5) * .17 + (noise(vec2(al * 26., 7.)) - .5) * .035 + (noise(vec2(al * 110., 1.)) - .5) * .010;
      float side = s * (dot(k, dir) - j); vec2 e = vec2(uRes.x / uRes.y * .5, .5) - abs(k); float inside = min(e.x, e.y);
      float in_ = smoothstep(-px, px, side) * smoothstep(-px, px, inside);
      // a shadow on what's underneath, then the torn white lip, then the print
      shade *= 1. - .6 * smoothstep(-.05, .0, side) * (1. - in_) * step(0., inside);
      if (in_ > print){ print = in_; q = k; lip = smoothstep(fray + px, fray - px, side) * smoothstep(0., .02, open_ + apart) * step(0., s); }
    }
  }
  vec3 col = mix(scan(q), uKey * (.86 + .2 * noise(q * 160.)), lip);
  o = vec4(mix(vec3(.006), col * mix(1., shade, .5 * step(.001, tear)), print), 1.);
}`,
};
