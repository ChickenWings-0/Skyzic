import { HEAD } from './common.js';
import { city } from '../city.js';
import { clamp, ease } from '../math.js';

// A wet road at two in the morning. Every word comes out of the distance and slams into place above it,
// and when the line is over you drive straight through it.

const STEP = 1 / 60;
const plans = new WeakMap();

// How far the car has gone at any moment. It surges through the end of every line and flies through the chorus.
function plan(show) {
    let p = plans.get(show);
    if (p)
        return p;
    const { lines } = show, end = Math.max(show.duration, lines.at(-1)?.to ?? 0) + 5;
    const loud = [];
    for (const l of lines) {
        if (l.loud && l !== lines.at(-1)) {
            if (loud.length && l.from - loud.at(-1)[1] < 3)
                loud.at(-1)[1] = l.to;
            else
                loud.push([l.first, l.to]);
        }
    }
    const last = lines.at(-1), road = new Float64Array(Math.ceil(end / STEP) + 1), hot = new Float32Array(road.length);
    let at = 0;
    for (let i = 0; i < road.length; i++) {
        const t = i * STEP;
        let inside = 0, surge = 0;
        for (const [a, b] of loud)
            inside = Math.max(inside, Math.min(clamp((t - a) / 0.12), clamp((b + 1.6 - t) / 1.6)));
        for (const l of lines) {
            if (l !== last && Math.abs(t - l.to) < 0.7)
                surge = Math.max(surge, Math.exp(-(((t - l.to) / 0.22) ** 2)));
        }
        const stop = last ? 1 - ease(clamp((t - last.sungTo) / 2.6)) : 1;
        hot[i] = inside;
        road[i] = at += (8 + 38 * inside + 34 * surge) * stop * STEP;
    }
    plans.set(show, p = { road, hot });
    return p;
}

const read = (list, t) => {
    const x = clamp(t / STEP, 0, list.length - 1.001), i = Math.floor(x);
    return list[i] + (list[i + 1] - list[i]) * (x - i);
};

// How many times further away than its resting place a line is.
function away(line, t) {
    const out = line.melt ? 0 : clamp((t - (line.to - line.fade)) / line.fade);
    const rest = 1 - 0.035 * Math.max(0, t - line.first);
    return out > 0 ? rest * (1 - out ** 1.7) + 0.03 : rest;
}

export default {
    name: 'Overdrive',
    font: { family: 'Kanit', weight: 900, style: 'italic', upper: true, space: 0.2, gap: 0.02 },
    colors: { key: [1.0, 0.72, 0.86], accent: [1.0, 0.03, 0.22], deep: [0.0, 0.30, 1.0] },
    // Neon is always bright, whatever the cover's colors are.
    tint({ key, accent, deep }) {
        const full = c => { const top = Math.max(...c, 0.01); return c.map(v => v / top); };
        return { key: key.map(c => 0.45 + 0.55 * c), accent: full(accent), deep: full(deep) };
    },
    grade: { exposure: 1.0, bloom: 0.17, grain: 0.035, vignette: 0.45, fringe: 2.2 },

    move(show, t, { line, calm, drift }) {
        const { road, hot } = plan(show), now = read(road, t), speed = calm ? 6 : (now - read(road, t - 0.05)) / 0.05, rush = Math.max(read(hot, t), ease(clamp((speed - 10) / 24)));
        return {
            uRoad: calm ? (t + drift) * 6 : now + drift * 12,
            uSpeed: speed,
            // How many metres of the street go by while the shutter is open: ahead, and at the sides.
            // Going fast, the city turns into streaks of light.
            uSmear: speed / 60 * (1 + 1.1 * rush),
            uLinger: speed * (0.02 + 0.13 * rush),
            uHot: read(hot, t),
            // The words are the brightest thing on the road, so the camera closes down for them and the street sinks back.
            uDim: line && !line.title ? (0.62 - 0.16 * read(hot, t)) * ease(clamp((t - line.first + 0.2) / 0.3)) * (line.melt ? 1 - ease(clamp((t - line.melt[0]) / 2)) : 1 - 0.7 * ease(clamp((t - line.to + line.fade) / line.fade))) : 0,
            uAway: line && !line.title && !calm ? [away(line, t), away(line, t - 1 / 40)] : [1, 1],
        };
    },

    // The street is real geometry. It's drawn twice: as you see it, and upside down for the wet road.
    scene(gl) {
        const street = city(gl);
        return {
            before({ show, common, T, quality }) {
                const { w, h } = T.emit, bend = 0.18 + 0.006 * common.uSpeed, flat = v => v / (1 + v * v * bend);
                const wide = flat(w / h / 2 + 0.03), up = flat(0.65), down = -flat(0.42);
                return street.draw({
                    show, common, w, h, quality, lens: 1.1, road: common.uRoad, eye: [0.55 * Math.sin(common.uT * 0.21), 0.30],
                    frame: [wide, (up + down) / 2, (up - down) / 2, 0], mirror: [wide, 0.3, 0.31, 0],
                });
            },
        };
    },

    emit: `${HEAD}
uniform float uRoad, uSpeed, uSmear, uLinger, uHot, uDim;
uniform vec2 uAway;
uniform sampler2D uCity, uWet;
uniform vec4 uFrame, uMirror;
const float H = .30, F = 1.10, HOR = -.115, REST = 6., BASE = -.070;
mat2 spin(float a){ return mat2(cos(a), sin(a), -sin(a), cos(a)); }

// ---- the words, as neon signs ----
// How lit a word is: it strikes like a tube, then burns steadily.
float strike(int i, out float hit){
  float age = uT - uW[i].x; hit = exp(-max(age, 0.) * 6.) * step(0., age);
  // now and then a tube flickers a little
  float buzz = 1. - .12 * step(.985, noise(vec2(uT * 9., float(i) * 7.))) * step(.3, age);
  float dying = uMelt > 0. ? step(uMelt * 1.35 + .25 * hash(vec2(floor(uT * 17.), 3.)), 1.) : 1.;
  return step(0., age) * mix(1., buzz, 1. - .8 * uCalm) * dying * (1. - uCalm * uOut);
}
// q: where we look, measured from the middle of the line. rough: how much wet asphalt smears it.
// Signs come in two colors, and a line keeps one of them.
vec3 hue(){ return mix(uAccent, uDeep, step(.62, uDice.x)); }
// sunk: how much lower the same sign sits in the wet road's mirror.
vec3 sign_(vec2 v, float rough, float sunk, out float solid, out float shade){
  solid = shade = 0.;
  if (uN == 0) return vec3(0);
  vec3 c = vec3(0), tone = hue(), hot = mix(tone, vec3(1), .80); float z = uInk.y;
  float blur = uAway.y - uAway.x, passes = abs(blur) > .012 ? sunk > 0. ? 1. : 4. : 1., layers = abs(blur) > .012 ? 2. : 9.;
  for (int i = 0; i < min(uN, 16); i++){
    float hit, lit = strike(i, hit), age = uT - uW[i].x;
    // each word arrives on its own, exactly when it's sung
    float come = clamp((age + .20) / .20, 0., 1.);
    if (come <= 0.) continue;
    float kick = come < 1. ? mix(9., 1., 1. - pow(1. - come, 3.)) : 1. - .10 * exp(-age * 9.) * cos(age * 26.) * (1. - uCalm);
    kick = mix(kick, 1., uCalm);
    float seen = smoothstep(.0, .7, come), cover = 0.; vec3 w = vec3(0);
    vec2 lift = vec2(uBox.x, BASE + uInk.x + .006 * sin(uT * 1.1 + float(i)));
    for (float j = 0.; j < passes; j++){
      float k = kick * (uAway.x + blur * (j + hash(gl_FragCoord.xy + uT)) / passes);
      vec2 q = v * k; q.y += HOR - sunk; q -= lift;
      vec2 far = max(abs(q - uR[i].xy) - uR[i].zw * .5, 0.); float gap = length(far);
      if (gap > .34) continue;
      float d = word(i, q), slide = abs(blur) * kick * length(v) / passes * .55, px = 1.2 * k / uRes.y + rough + slide;
      float body = smoothstep(px, -px, d);
      shade = max(shade, smoothstep(.085, -.01, d) * step(0., age));
      // thick letters: their sides run back towards the horizon
      float side = 0.;
      if (sunk == 0. && d > -px) for (float n = 1.; n <= layers; n++){
        float back = n / layers, kk = k * (1. + back * .1125); vec2 b = v * kk; b.y += HOR; b -= lift;
        side = max(side, smoothstep(px * 1.5, -px, word(i, b)) * (1. - back * .82));
      }
      side *= 1. - body;
      float tube = smoothstep(.0040 * z + px, .0008 * z, abs(d + .0065 * z)) * .0045 * z / (.0045 * z + slide * .7);
      float halo = exp(-abs(d) * 90. / z) * .42 + exp(-max(d, 0.) * 17.) * .055;
      // the face is black glass, or full of light when it's loud. Street lamps slide over it.
      float up = clamp((q.y - uR[i].y) / max(uR[i].w, .01) + .5, 0., 1.);
      float sheen = smoothstep(.10, .0, abs(fract(q.x * .5 + q.y * 1.2 + uRoad / 21.) - .5) - .02) * .10;
      vec3 face = tone * (.018 + .30 * exp(d * 60. / z)) + hot * sheen * .5;
      // a second, thinner tube runs inside the big ones
      float inner = smoothstep(.0022 * z + px, .0004 * z, abs(d + .026 * z)) * step(.5, z) * .0025 * z / (.0025 * z + slide * .7);
      face = mix(face, tone * (.10 + .50 * up * up + .30 * exp(d * 40. / z)) + hot * (sheen + inner * .55), uHot);
      vec3 one = body * face + side * mix(tone, uDeep, .15) * (.030 + .16 * side * side) * mix(1., 1.6, uHot);
      one += tone * halo + hot * tube * 2.3 + mix(tone, vec3(1), .45) * body * hit * .62;
      w += one; cover = max(cover, max(body, side));
    }
    w /= passes;
    c = mix(c, w * 0., 0.) + w * lit * (.90 + .35 * uW[i].z + .10 * uBeat) * seen;
    solid = max(solid, cover * lit * seen);
  }
  // flying through them, they turn into light
  float near = smoothstep(.05, .46, uAway.x);
  solid *= near; shade *= near;
  return c * near;
}

// ---- the city ----
// Its picture is already drawn. In its last channel: 0 where there's nothing, otherwise 1 and a bit more the closer it is.
vec4 seen(sampler2D from, vec4 frame, vec2 w, float soft){ return textureLod(from, vec2(w.x / frame.x, (w.y - frame.y) / frame.z) * .5 + .5, soft); }
float close(vec4 c){ return max(c.a - 1., 0.) * 2.; }
// What goes by while the shutter is open: everything slides outwards from the end of the road, near things furthest.
// Towards the sides it stays open longer, so bright signs close by turn into even streaks instead of flickering.
vec4 city(vec2 w){
  vec4 here = seen(uCity, uFrame, w, 0.); float most = min(abs(w.x) / (F * 1.5) + .02, 1.), near = close(here), side = smoothstep(.06, .30, abs(w.x));
  // metres driven before and after the moment the picture shows
  float past = uSmear * .5, next = mix(past, max(uLinger - past, past), side), all = past + next;
  for (float i = 0.; i < 4.; i++) near = max(near, close(seen(uCity, uFrame, w * (1. + mix(-next, past, i / 3.) * most), 2.)));
  near = min(near, most);
  float lo = min(next * near, .6), span = lo + min(past * near, .7), px = span * .5 * length(w) * uRes.y, dim = 1. - side * mix(.5, .4, uHot) * smoothstep(.0, .12, w.y);
  if (px < .7) return vec4(here.rgb * dim, min(here.a, 1.));
  float N = 14. + 6. * side, j = hash(gl_FragCoord.xy + fract(uT * 3.7) * 91.), soft = clamp(log2(px * 2. / N) - .3, 0., 4.); vec4 sum = vec4(0);
  for (float i = 0.; i < N; i++){
    float k = 1. - lo + span * (i + j) / N; vec4 c = seen(uCity, uFrame, w * k, soft);
    float own = close(c), part = smoothstep(-span / N, 0., min(past * own + 1. - k, next * own + k - 1.)) * min(span / max(all * own, 1e-4), N) / N;
    sum += vec4(c.rgb * (.66 + 1.0 * smoothstep(.25, 1.6, dot(c.rgb, vec3(.35, .45, .2)))), min(c.a, 1.)) * part;
  }
  sum *= (sum.a > .8 ? min(1.25, 1. / min(sum.a, 1.)) : 1.) / max(sum.a, 1.);
  // White signs would wash the streaks out, so their colors are pushed.
  float gray = dot(sum.rgb, vec3(.2126, .7152, .0722));
  return vec4(max(mix(vec3(gray), sum.rgb, 1. + .7 * side * uHot), 0.) * dim, sum.a);
}
float lane(float z, float every, float on, float soft){ float a = abs(fract(z / every) - .5) * every; return smoothstep(on * .5 + soft, on * .5 - soft, a); }
// A light that runs along the road, seen from anywhere: where the view passes closest to it.
vec3 rail(vec3 ro, vec3 d, vec2 P, float r, vec3 tone, float every, float on, float drive){
  vec2 a = P - ro.xy; float dd = dot(d.xy, d.xy) + 1e-6, z = dot(a, d.xy) / dd;
  if (z < .35) return vec3(0);
  float off = length(a - d.xy * z), blur = .4 + uSpeed * .030;
  float cars = every > 0. ? lane(z + uRoad * drive, every, on, blur) : 1.;
  float far = exp(-z * .020);
  return tone * cars * far * (r * r / (off * off + r * r * .35) + .10 * r / (off + r * 3.) * exp(-off * 2.5)) * smoothstep(.35, 1.6, z);
}
vec3 sky(vec3 d){
  float y = d.y / length(d.xz), g = exp(-max(y, 0.) * 5.5);
  vec3 c = mix(uDeep * .010, mix(uAccent, uDeep, .35) * .085, g * g);
  c += uAccent * exp(-length(vec2(d.x * .9, y * 2.2)) * 7.) * .40;
  return c;
}
// neon arches over the road, which come out for the parts without words and for the chorus
vec3 arches(vec3 ro, vec3 d){
  float on = max(uHot, uBreath); if (on < .01) return vec3(0);
  vec3 c = vec3(0); const float EVERY = 21.;
  float first = (ceil(uRoad / EVERY - .5) + .5) * EVERY - uRoad;
  for (float i = 0.; i < 6.; i++){
    float z = first + i * EVERY; vec2 q = ro.xy + d.xy * z - vec2(0, 1.7);
    vec2 b = abs(q) - vec2(3.1, 2.5) + 1.1; float e = abs(length(max(b, 0.)) + min(max(b.x, b.y), 0.) - 1.1);
    float id = floor((z + uRoad) / EVERY), w = .035 + z * .0010 + uSpeed * .0004;
    float small = step(.5, fract(id * .5 + .1)); vec3 tone = mix(uAccent, uDeep, small);
    c += (mix(tone, vec3(1), .55) * smoothstep(w, w * .25, e) * 2.4 + tone * exp(-e * 3.4) * .30) * exp(-z * .013) * smoothstep(mix(3., 12., small), mix(13., 30., small), z);
  }
  return c * on * (.9 + .3 * uBeat);
}
vec3 world(vec3 ro, vec3 d, float rough, vec4 town){
  vec3 c = town.rgb + sky(d) * (1. - town.a);
  vec3 red = vec3(1., .02, .03) * .5 + uAccent * .7, white = mix(uKey, vec3(1), .5);
  // traffic, as long exposure streaks: red ahead of us, white coming the other way
  c += rail(ro, d, vec2(1.45, .62), .030 + rough, red * 1.5, 46., 13., .72) + rail(ro, d, vec2(2.35, .62), .030 + rough, red * 1.5, 46., 13., .72);
  c += rail(ro, d, vec2(-2.05, .60), .034 + rough, white, 174., 20., 2.2) + rail(ro, d, vec2(-2.85, .60), .034 + rough, white, 174., 20., 2.2);
  // the glowing kerb
  c += rail(ro, d, vec2(3.75, .16), .020 + rough, uAccent * 1.1, 0., 0., 0.) + rail(ro, d, vec2(-3.75, .16), .020 + rough, uDeep * 1.2, 0., 0., 0.);
  return c + arches(ro, d);
}

void main(){
  vec2 p = screen();
  float live = 1. - .75 * uCalm;
  // the car: it rolls, breathes with the bass and shakes when it hits
  p += (vec2(noise(vec2(uT * 9., 1.)), noise(vec2(uT * 9., 7.))) - .5) * (.0030 + .00006 * uSpeed + .020 * uPunch) * live;
  p = spin((.018 * sin(uT * .47) + .010 * sin(uT * 1.1)) * live) * p;
  p /= 1. + (.020 * uBeat + .16 * uPunch) * live;
  vec3 ro = vec3(.55 * sin(uT * .21), H, 0.);
  vec2 v = p - vec2(0, HOR);
  // going faster pulls the edges of the picture outwards
  vec2 w = v / (1. + dot(v, v) * (.18 + .006 * uSpeed));
  vec3 d = vec3(w / F, 1.);

  // Looking up, a ray meets the city once. Looking down, it bounces off the road, and wet tarmac scatters it.
  bool road = d.y < -.0008;
  vec3 col = vec3(0), floor_ = vec3(0), bounce = vec3(1); vec2 grit = vec2(0), at = vec2(0);
  float z = 0., puddle = 0., wave = 0., ring = 0., glance = 1.;
  if (road){
    z = -H / d.y; at = vec2(ro.x + d.x * z, z + uRoad);
    float near = exp(-z * .09), streak = uSpeed * .008;
    puddle = smoothstep(.46, .60, fbm3(at * vec2(.62, .13) + 3.));
    grit = vec2(noise(at * vec2(34., 22.)), noise(at * vec2(31., 25.) + 40.)) - .5; wave = noise(at * vec2(2.2, 1.1) + uT * .3) - .5;
    // raindrops leave rings in the puddles
    vec2 cell = at * vec2(1.6, 1.0), id = floor(cell), h2 = hash2(id), f = (fract(cell) - .5 - (h2 - .5) * .5) / vec2(1.6, 1.);
    float life = fract(uT * 1.3 + h2.x * 9.), rr = length(f);
    ring = sin((rr - life * .42) * 60.) * exp(-abs(rr - life * .42) * 26.) * (1. - life) * near * puddle;
    glance = pow(1. - clamp(-d.y / length(d), 0., 1.), 5.);
    floor_ = vec3(.0030, .0034, .0050) * (.6 + .8 * near * (grit.x + .5));
    float worn = .45 + .55 * noise(at * vec2(9., 3.)), paint = smoothstep(.075, .055, abs(abs(at.x) - .82)) * lane(at.y, 9., 3.4, .25 + streak) + smoothstep(.065, .045, abs(abs(at.x) - 3.35));
    floor_ += mix(uKey, vec3(1), .5) * paint * worn * (.016 + .11 * near);
    bounce = vec3(mix(.16, .80, puddle) * (.20 + .80 * glance));
  }
  int tries = road ? 2 : 1;
  for (int i = 0; i < tries; i++){
    vec3 r = d, from = ro;
    if (road){
      float j = (float(i) + hash(gl_FragCoord.xy + uT + float(i) * 7.)) / 2. - .5;
      from.y = -H; r.y = -d.y;
      r.x += (grit.x * .020 + wave * .010 + ring * .03) * mix(1., .35, puddle);
      r.y = max(r.y * (1. + (j * 1.1 + grit.y * .8) * mix(1., .10, puddle)) + wave * .012 + ring * .05, .0008);
    }
    vec4 town = road ? seen(uWet, uMirror, r.xy * F * (1. + (hash(gl_FragCoord.yx + uT + float(i)) - .5) * .02 * uSmear), mix(2.6, .6, puddle)) : city(w);
    town.a = min(town.a, 1.);
    col += world(from, r, road ? .05 : 0., town) / float(tries);
  }
  col = floor_ + col * bounce;
  if (road) col = mix(col, mix(uAccent, uDeep, .42) * .045, 1. - exp(-z * .010));
  // pavement, shops and railings stand in front of the road
  if (road){ vec4 town = city(w); col = col * (1. - town.a) + town.rgb; }
  col *= mix(1., .5, uTitle) * (1. - uDim);

  // the words, or their light dragged out in the wet
  float still = 1.;
  if (uN > 0){
    vec3 words = vec3(0); float solid = 0., shade = 0.; int n = road && uAway.x > .5 ? 3 : 1;
    for (int i = 0; i < n + (road ? 1 : 0); i++){
      // The last one is always the sign itself. The others are its reflection.
      bool real = i == n || !road; float cover, dim, j = (float(i) + hash(gl_FragCoord.xy * 1.3 + uT + float(i))) / float(n) - .5;
      vec2 u_ = real ? v : vec2(v.x, -v.y) + vec2(grit.x * .012 + wave * .010 + ring * .02, (j * .20 + grit.y * .05) * mix(1., .10, puddle) + wave * .02 * puddle + ring * .03);
      vec3 w = sign_(u_, real ? 0. : mix(.010, .002, puddle), real ? 0. : 2. * H * F / REST, cover, dim);
      if (real){
        col = (col + words) * (1. - .72 * dim) * (1. - .97 * cover) + w; still = 1. - cover;
      } else {
        // mostly the sign's color, not its white core
        w = mix(w, hue() * dot(w, vec3(.4, .4, .2)) * 1.5, mix(.80, .25, puddle)) / float(n);
        words += w * mix(.26, .85, puddle) * (.30 + .70 * glance) * smoothstep(0., .02, -v.y) * exp(v.y * 1.2);
      }
    }
  }

  // rain rushing at the windscreen
  float a = atan(v.y, v.x) / 6.2832, r_ = length(v), rain = 0.;
  for (float i = 0.; i < 3.; i++){
    float n = 70. + 60. * i, id = floor(a * n), h = hash(vec2(id, i)), f = fract(h * 7. - uT * (.8 + .5 * h) * (.6 + uSpeed * .022));
    float at = .10 + 1.3 * (1. - f) * (1. - f), len = .02 + .10 * at;
    rain += smoothstep(.5, .0, abs(fract(a * n) - .5) / (.10 + .10 * h)) * smoothstep(len, 0., abs(r_ - at)) * step(.35, h) * r_;
  }
  col += rain * mix(uKey, uDeep, .4) * (.035 + .05 * uHot);
  o = vec4(col, still);
}`,

    comp: `${HEAD}
uniform sampler2D uE, uG1, uG3, uG5;
uniform float uHot, uSpeed;
void main(){
  vec2 uv = gl_FragCoord.xy / uRes, p = screen();
  vec2 mid = vec2(.5, .5 - .115);
  // speed: the edges of the picture streak towards you
  vec3 e = vec3(0); float amt = (.010 + .0009 * uSpeed + .05 * uPunch) * dot(uv - mid, uv - mid) * 2.4 * (1. - .8 * uCalm), j = hash(gl_FragCoord.xy + uT);
  // the words stay sharp
  float n = 0.; amt *= texture(uE, uv).a;
  for (float i = 0.; i < 8.; i++){ vec4 s = texture(uE, uv + (mid - uv) * amt * (i + j) / 8.); float w = .02 + s.a; if (amt < 1e-5) w = 1.; e += s.rgb * w; n += w; }
  e /= n;
  vec3 g3 = texture(uG3, uv).rgb, g5 = texture(uG5, uv).rgb;
  float mist = fbm3(p * vec2(1.6, 3.) + vec2(uT * .05, -uT * .12));
  vec3 col = e + g5 * (.01 + .07 * mist) + g3 * .02;
  // wide lens streaks off the brightest lights
  vec3 streak = vec3(0); float W = 0., jit = hash(gl_FragCoord.yx + uT) - .5;
  for (float i = -12.; i <= 12.; i++){ float w = exp(-abs(i) * .20); W += w; streak += max(textureLod(uG3, uv + vec2((i + jit) * .034, 0), 0.).rgb - .55, 0.) * w; }
  col += streak / W * mix(uDeep, uKey, .25) * (.32 + .3 * uBeat + 1.0 * uPunch);
  o = vec4(col, 1.);
}`,
};
