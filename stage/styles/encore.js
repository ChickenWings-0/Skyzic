import { HEAD } from './common.js';
import { crowd } from '../crowd.js';
import { program, pass } from '../gl.js';
import { clamp, ease, cross, unit } from '../math.js';

// You're in the crowd. The words are on a wall as big as a house, two thousand people stand between you and it,
// and the camera is on somebody's shoulder: it sways, it jumps with everyone else, and it cuts to another spot for every line.

// Where the camera stands, what it looks at, how long the lens is, and how it moves while the shot lasts. In metres; the wall is 28 away.
const SHOTS = {
    floor: { eye: [0.3, 1.62, 0.4], to: [0, 5.0, 28], lens: 2.05, go: [-0.6, 0.04, 1.2] },
    pit: { eye: [-1.5, 1.58, 8.2], to: [0.6, 5.7, 28], lens: 1.30, go: [0.9, 0.05, 0.7] },
    left: { eye: [-8.6, 1.66, 3.2], to: [1.2, 5.0, 28], lens: 1.9, go: [1.1, 0, 0.6] },
    right: { eye: [8.6, 1.66, 3.2], to: [-1.2, 5.0, 28], lens: 1.9, go: [-1.1, 0, 0.6] },
    back: { eye: [1.6, 2.9, -11], to: [0, 5.0, 28], lens: 2.7, go: [-1.8, 0.1, 1.2] },
};
// From behind the performer: the whole crowd, and stands full of little lights that spell the words.
// "way" is where the words go: to the side where the performer isn't.
const STAGE = [
    { eye: [2.35, 4.05, 27.4], to: [1.6, 7.4, -30], lens: 1.42, go: [-0.30, 0.10, -0.4], way: 4.5 },
    { eye: [-2.35, 3.70, 26.9], to: [-1.8, 7.9, -30], lens: 1.36, go: [0.35, 0.05, -0.3], way: -6.5 },
    { eye: [0, 4.05, 27.9], to: [0, 8.9, -30], lens: 1.36, go: [0.12, 0.45, 0.9], way: 0 },
];
const QUIET = ['floor', 'back', 'left', 'floor', 'right'], LOUD = ['floor', 'pit', 'right', 'back', 'left'];

// Lights in the stands can only spell short lines in letters with few strokes. Everything else stays on the wall.
const SIMPLE = /^[\p{Script=Latin}\p{Script=Cyrillic}\p{Script=Greek}\p{N}\p{P}\p{Z}]*$/u;
const spells = l => l.rows.length < 3 && SIMPLE.test(l.text) && l.rows.every(r => r.map(w => w.text).join(' ').length < 17);

let people = null;

// The platform and the performer's back, for the view from the stage: they stand in front of the whole crowd.
const PLATFORM = `${HEAD}
uniform vec3 uEye, uRight, uOver, uAhead;
uniform float uLens, uHot, uDark;
uniform sampler2D uStar, uMist, uFar;
const float DECK = 2.85, EDGE = 20.2;
void main(){
  vec2 p = screen(); vec3 d = normalize(uAhead * uLens + uRight * p.x + uOver * p.y), tone = mix(uDeep, uAccent, uHot * .8), light = mix(uKey, vec3(1), .5); float power = 1. - .8 * uDark;
  vec3 col = vec3(0); float a = 0., td = (DECK - uEye.y) / d.y, soft = 1.5 / uRes.y / uLens; vec3 g = uEye + d * td;
  if (d.y < 0. && g.z > EDGE - .1 && abs(g.x) < 3.5){
    float w = td * soft; a = smoothstep(EDGE - w, EDGE + w, g.z) * smoothstep(3.4 + w, 3.4 - w, abs(g.x));
    // black, wet boards that mirror the arena, and low smoke crawling over them
    float bumps = noise(g.xz * vec2(9., 30.)) - .5; vec2 m = vec2(gl_FragCoord.x / uRes.x + bumps * .010, 0.); vec3 away = reflect(d, normalize(vec3(bumps * .012, 1., 0.)));
    vec2 back = vec2(dot(away, uRight), dot(away, uOver)) / max(dot(away, uAhead), .05) * uLens; back = back * vec2(uRes.y / uRes.x, 1.) + .5;
    vec3 shine = textureLod(uFar, back, 0.).rgb * .5 + textureLod(uMist, back, 0.).rgb * .5; float seam = smoothstep(.012, .004, abs(fract(g.x / 1.15 + .5) - .5) * 1.15);
    float roll = fbm3(g.xz * vec2(.9, .55) + vec2(uT * .10, uT * .20) + fbm3(g.xz * 1.7 - uT * .08) * 1.3), low = smoothstep(.42, .80, roll) * smoothstep(EDGE, EDGE + 1.6, g.z);
    col = shine * (.10 + .55 * pow(1. + d.y, 4.)) * (1. - .6 * seam) + (tone * .30 + light * .03) * low * power + tone * .004;
    // two long shadows, thrown towards us by the lamps far away
    for (float i = -1.; i < 2.; i += 2.){ vec2 q = vec2((g.x - i * (g.z - 22.) * -.42) / 1.8 + .5, (g.z - 22.) * .62 / 2.7 + .02); if (g.z > 22. && max(abs(q.x - .5), abs(q.y - .5)) < .5) col *= 1. - .62 * textureLod(uStar, q, 0.).a; }
    col += (tone + light * .25) * 1.6 * smoothstep(.05 + w, .02, g.z - EDGE) * (1. - uDark);
  }
  // the speakers on the floor that play the song back to the performer
  float tm = (20.75 - uEye.z) / d.z; vec3 h = uEye + d * tm;
  for (float i = -1.; i < 2.; i += 2.){
    vec2 q = vec2(h.x - i * 1.65, h.y - DECK); float w = tm * soft, slope = .36 - .10 * abs(q.x) * 0., body = smoothstep(w, -w, max(abs(q.x) - .42 + q.y * .16, q.y - slope)) * step(-.01, q.y);
    vec3 side = vec3(.0012) + tone * .10 * smoothstep(.05, .0, slope - q.y) + tone * .02 * smoothstep(.06, .0, .42 - q.y * .16 - abs(q.x)); side += vec3(.1, 1., .3) * 2. * smoothstep(.012, .006, length(q - vec2(.30, .07)));
    col = mix(col, side, body); a = max(a, body);
  }
  // the performer, from behind: a black shape with a hair of light around it
  float ts = (22. - uEye.z) / d.z; vec3 r = uEye + d * ts; vec2 u = vec2(r.x / 1.8 + .5, (r.y - DECK + .06) / 2.7);
  if (max(abs(u.x - .5), abs(u.y - .5)) < .5){
    vec4 s = textureLod(uStar, u, 0.);
    if (s.a > 0.){
      vec2 n = s.xy / s.a * 2. - 1.; float l = clamp(length(n), 0., 1.), edge = pow(l, 22.), up = smoothstep(-.35, .9, n.y), high = smoothstep(.0, .75, u.y);
      vec3 c = vec3(.0008) + (light * .85 + tone * .35) * (edge * (.10 + 1.25 * up) + .010 * pow(l, 4.) * up) * (.25 + .75 * high) * power * (.8 + .4 * uBeat);
      col = mix(col, c, s.a); a = mix(a, 1., s.a);
    }
  }
  o = vec4(col * a, a);
}`;

export default {
    name: 'Encore',
    font: { family: 'League Gothic', weight: 400, upper: true, space: 0.16, gap: 0.05 },
    colors: { key: [1.0, 0.95, 0.88], accent: [0.62, 1.0, 0.02], deep: [0.20, 0.05, 1.0] },
    // Lamps are always bright, whatever the cover's colors are.
    tint({ key, accent, deep }) {
        const full = c => { const top = Math.max(...c, 0.01); return c.map(v => v / top); };
        return { key: key.map(c => 0.55 + 0.45 * c), accent: full(accent), deep: full(deep) };
    },
    grade: { exposure: 1.0, bloom: 0.12, grain: 0.05, vignette: 0.55, fringe: 1.2 },
    load: async () => {
        const image = new Image();
        image.src = new URL('../art/people.webp', import.meta.url);
        await image.decode();
        people = image;
    },

    move(show, t, { line, calm, drift, levels, wide = 16 / 9 }) {
        const n = show.lines.findLastIndex(l => l.from <= t), T = t + drift, at = show.lines[n], live = calm ? 0.2 : 1;
        let hot = 0;
        for (const l of show.lines) {
            if (l.loud && !l.last)
                hot = Math.max(hot, t >= l.first - 0.02 && t < l.to ? 1 : t >= l.to ? ease(1 - clamp((t - l.to) / 2.2)) : 0);
        }
        // Between lines the director keeps cutting, a little slower.
        const rest = !line && n >= 0, cut = rest ? Math.floor((t - at.to) / 3.6) : 0;
        const list = line?.title || n < 0 || line?.last ? ['floor'] : (rest ? hot > 0.4 : at.loud) ? LOUD : QUIET;
        // Every other quiet line, some of the pauses and the very end are seen from the stage.
        const same = show.lines.filter(l => l.loud === at?.loud).indexOf(at), turned = !line?.title && n >= 0 && (rest ? cut % 3 === 1 : spells(at) && (at.last || (at.loud ? same % 4 === 3 : same % 2 === 0)));
        const shot = turned ? STAGE[line && at.last ? 2 : (rest ? cut : at.loud ? same >> 2 : same >> 1) % 2] : SHOTS[list[(n + (rest ? cut + 1 : 0) + show.seed) % list.length] ?? 'floor'];
        const since = line?.title || n < 0 ? t : rest ? t - at.to - cut * 3.6 : t - at.from;
        const k = clamp(since / 5) * live, sway = (a, b, s) => (Math.sin(T * a + b) + 0.5 * Math.sin(T * a * 2.3 + b * 1.7)) * s * live;
        // the beat, as a step from one hit to the next
        const step = clamp(-Math.log(Math.max(levels.beat / (hot > 0.5 ? 1 : 0.55), 0.0067)) / 5), hop = 4 * step * (1 - step) * hot * live;
        const eye = shot.eye.map((v, i) => v + shot.go[i] * k + [sway(0.9, 0, 0.03), sway(1.2, 2, 0.02) + hop * 0.07, 0][i]);
        const to = shot.to.map((v, i) => v + [sway(0.7, 1, 0.16), sway(1.0, 4, 0.12) + hop * 0.22, 0][i]);
        const ahead = unit(to.map((v, i) => v - eye[i])), lean = sway(0.5, 3, 0.012), level = unit(cross([lean, 1, 0], ahead));
        // Whatever the screen's shape and wherever the camera stands, the words stay in the picture.
        const over = cross(ahead, level), dot = (a, b) => a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
        const fit = turned ? 9 : Math.min(...[[-1, -1], [1, -1], [-1, 1], [1, 1]].map(([x, y]) => {
            const v = [x * 11.6 - eye[0], 7.55 + y * 4.5 - eye[1], 28 - eye[2]], z = dot(v, ahead);
            return Math.min((wide / 2 - 0.03) / Math.abs(dot(v, level) / z), 0.475 / Math.max(dot(v, over) / z, 1e-3));
        }));
        const drop = show.drops.findLast(d => d.at <= t), melt = line?.melt ? clamp((t - line.melt[0]) / (line.melt[1] - line.melt[0])) : 0;
        const first = show.lines.find(l => l.loud)?.first ?? 1e9, tense = clamp(1 - (first - t) / 4);
        // Paper comes down with the last line of the last chorus.
        const top = show.lines.findLast(l => l.loud && !l.last && l.chorus), paper = top && t > top.first ? t - top.first : 0;
        // Every chorus opens with one of the dark designs, then the whole wall lights up, then comes the other dark one.
        let nth = -1;
        for (let i = n; line?.loud && !line.last && i >= 0 && show.lines[i].loud; i--)
            nth++;
        const plan = nth < 0 ? 0 : (show.seed % 2 ? [2, 1, 3] : [3, 1, 2])[nth % 3];
        const poses = turned ? ['reach', 'point', 'wide'] : rest ? ['reach', 'point', 'wide'] : at?.loud ? ['reach', 'crouch', 'wide', 'reach', 'lean'] : ['sing', 'point', 'sing', 'lean'];
        const pose = n < 0 || line?.title ? 'sing' : at.last ? 'wide' : poses[(n + cut + show.seed) % poses.length];
        return {
            body: { pose, back: turned, since },
            uEye: eye, uRight: level, uOver: over, uAhead: ahead, uLens: Math.min(shot.lens, fit) * (1 + 0.02 * hop),
            uView: turned ? 1 : 0, uAside: shot.way ?? 0, uHot: hot, uSinceDrop: drop ? t - drop.at : 99, uDark: melt, uCut: since, uPlan: plan,
            uTense: t < first ? tense : 0, uStep: step, uJump: (0.10 + 0.95 * hot) * live, uRaise: Math.max(turned ? 0.62 : 0.24 + 0.24 * tense * (t < first ? 1 : 0), 0.98 * hot) * (1 - 0.6 * melt),
            uSoft: 0.032, uFocus: 24, uPaper: calm ? 0 : paper, uFlash: 0, uAir: 0.022,
        };
    },

    scene(gl) {
        const all = crowd(gl), platform = program(gl, PLATFORM, 'platform');
        let ready = false;
        return {
            before({ common, show }) {
                if (!ready && people)
                    all.set(people), ready = true;
                // Every cut finds the performer on the way into a new pose; on the drop there's a leap.
                const { pose, back, since } = common.body, hop = 4 * common.uStep * (1 - common.uStep) * common.uJump, leap = common.uSinceDrop / 0.9, hair = show.seed % 97 / 97, close = back || common.uN === 0;
                const at = [Math.sin(common.uT * 0.9) * 0.05, -0.05 * hop, 0], figure = leap < 1
                    ? all.perform(leap < 0.5 ? 'crouch' : 'leap', leap < 0.5 ? 'leap' : 'reach', ease(leap < 0.5 ? leap * 2 : leap * 2 - 1), [0, 0, 0], hair, common.uT, back, close)
                    : all.perform(pose === 'sing' ? 'point' : 'sing', pose, ease(clamp((since + 0.35) / 0.7)), at, hair, common.uT, back, close);
                return { uStar: figure, uSpin: Math.sin(common.uT * 0.4) * 0.5 };
            },
            over({ common, T, soften }) {
                const soft = soften(5);
                all.draw(T.emit, { ...common, uMist: soft[4], uSharp: soft[1] });
                if (common.uView < 0.5)
                    return;
                gl.enable(gl.BLEND);
                gl.blendFuncSeparate(gl.ONE, gl.ONE_MINUS_SRC_ALPHA, gl.ZERO, gl.ONE_MINUS_SRC_ALPHA);
                pass(gl, platform, T.emit, { ...common, uMist: soft[3], uFar: soft[1], uRes: [T.emit.w, T.emit.h] });
                gl.disable(gl.BLEND);
            },
        };
    },

    emit: `${HEAD}
uniform vec3 uEye, uRight, uOver, uAhead;
uniform float uLens, uHot, uSinceDrop, uDark, uCut, uPlan, uTense, uView, uAside;
uniform sampler2D uStar;
const float WALL = 28., MID = 7.45, TALL = 10.5, WIDE = 24., CELL = .055;
vec3 bright(){ return mix(uKey, vec3(1), .55); }

// ---- the wall: a grid of colored lamps, 24 metres of words ----
vec3 wall(vec2 q, float pixel){
  vec2 id = floor(q / CELL), c = (id + .5) * CELL; vec3 col = vec3(0);
  if (uN == 0){
    // between lines: the cover blown up into big squares, and the performer in front of it as flat shapes, one behind the other
    vec2 big = (floor(c / (CELL * 10.)) + .5) * CELL * 10.; float z = .80 + .06 * sin(uT * .4) - .06 * uBeat;
    col = textureLod(uArt, .5 + big / WIDE * vec2(1., -1.) * z, 4.6).rgb; col = max(mix(vec3(dot(col, vec3(.3, .6, .1))), col, 1.25), 0.); col += uDeep * .45 * (1. - smoothstep(.0, .30, dot(col, vec3(.3, .6, .1)))); col *= (.55 + .55 * uBeat) * mix(.45, 1., uHot);
    float close_ = 7.8 + .5 * sin(uT * .3);
    for (float i = 4.; i >= 0.; i--){
      float push = i * (1.15 + .55 * uBeat + .35 * sin(uT * .7)); vec2 u = vec2((c.x + (uDice.x < .5 ? 1. : -1.) * (push - 2.4)) / 1.8 / close_ + .5, (c.y + 2.6 - i * .12) / 2.7 / close_ + .52); if (max(abs(u.x - .5), abs(u.y - .5)) > .5) continue;
      float f = textureLod(uStar, u, 0.).a; vec3 tint = i < .5 ? vec3(.002) : i < 1.5 ? bright() * 1.1 : i < 2.5 ? uAccent * 1.2 : i < 3.5 ? uDeep * 1.5 : uDeep * .45; col = mix(col, tint * (i < .5 ? 1. : .55 + .5 * uBeat), f);
    }
  } else {
    vec2 ib = vec2(uBox.z - uBox.w + 2. * uInk.x, 2. * uInk.x), s = vec2(WIDE * .95 / ib.x, TALL * .84 / ib.y);
    s.y = min(s.y, s.x * 1.5); s.x = min(s.x, s.y * 1.25); if (uTitle > .5) s = vec2(min(s.x, s.y)) * .72;
    if (uPlan > 2.5 && ib.x * s.x > ib.y * s.y * 3.2) s.y = min(s.y, s.x * 1.12); float m = min(s.x, s.y); vec2 at = c - vec2(0, uTitle > .5 ? 1.2 : .1);
    Ink k = ink(at / s + uBox.xy); float age = k.age;
    // words arrive as a few huge squares and sharpen
    if (age < .16 && uTitle < .5){ float b = floor(mix(13., 1., clamp(age / .16, 0., 1.))); vec2 cc = (floor(at / (CELL * b)) + .5) * CELL * b; k.d = ink(cc / s + uBox.xy).d - .004 * b; }
    float d = k.d * m, on = smoothstep(.55, -.55, d / CELL) * (uTitle > .5 ? smoothstep(0., .5, age) : step(0., age));
    float sung = exp(-max(age, 0.) * 11.) * step(uTitle, .5);
    if (uPlan < .5){
      // quiet: a moon behind white words
      vec2 e = (c - vec2(0, -.35)) / 4.7; float r = length(e), z = sqrt(max(1. - r * r, 0.)); vec2 g = e / (1. + z) * 2.2 + vec2(uT * .006, 3.);
      float seas = smoothstep(.40, .66, fbm(g * 1.25 + 2.)), rough = fbm(g * 5.), dents = 0.;
      for (float i = 0.; i < 3.; i++){ float k = 2.6 + i * 2.7; vec2 v = g * k + i * 7., n = floor(v), h = hash2(n + i * 31.); vec2 w = fract(v) - .5 - (h - .5) * .5; float l = length(w), size = .10 + .20 * h.x; dents += (smoothstep(size, size * .82, l) * -.35 + smoothstep(.05, .0, abs(l - size)) * .55 * (.6 + w.y / size)) * step(.45, h.y) / (1. + i * .6); }
      float moon = smoothstep(1., .985, r) * (.30 + .70 * smoothstep(-.9, .7, dot(e, vec2(-.5, .75)) + z * .4)) * (.50 + .55 * rough - .34 * seas + .30 * dents);
      col = mix(uDeep, mix(uAccent, uKey, .35), .22 + .5 * uTense) * moon * (1.1 + .5 * uBeat) + uDeep * (.16 * exp(-max(r - 1., 0.) * 2.2) * step(1., r) + .012);
      col = mix(col, bright() * (1.25 + .4 * uBeat) + uAccent * sung * 1.6, on);
    } else if (uPlan < 1.5){
      // loud: the whole wall lights up and the words are holes in it
      col = uAccent * (.95 + .5 * uBeat) * (1. - .22 * step(.5, fract((c.x * .5 + c.y) * .32 - uT * .5)));
      col = mix(col, vec3(0), on) + bright() * 2.6 * sung * smoothstep(.34, .0, d) * (1. - on) * step(0., age);
    } else if (uPlan < 2.5){
      // loud: the outline of the words runs outwards in waves
      float ring = fract(d * 1.15 - uT * .95), line = smoothstep(.0, .10, ring) * smoothstep(.46, .36, ring), n = floor(d * 1.15 - uT * .95);
      col = mix(uAccent, uDeep * 1.4, step(.5, fract(n * .5 + .25))) * line * exp(-max(d, 0.) * .20) * (.40 + 1.0 * uBeat) * step(0., d) * step(0., age + .4);
      col = mix(col, bright() * (1.35 + .4 * uBeat + 1.6 * sung), on);
    } else if (ib.x * s.x < ib.y * s.y * 3.2){
      // loud: the same words rush out of the wall, one frame around the next
      float run = uT * .62 + .12 * uBeat, go = fract(run);
      for (float i = 4.; i >= 0.; i--){
        float n = i + go, size = exp(n * .20); Ink w = ink((c * vec2(1., .94) + vec2(0, -.30 * n)) / size / s + uBox.xy); float g = w.d * m * size, lit = step(0., w.age), wide_ = .10 + .05 * n;
        vec3 tint = mod(i - floor(run), 2.) < .5 ? uAccent : uDeep * 1.7;
        col = mix(col, tint * (.40 + .95 * uBeat) * (1. - n / 5.) * step(-wide_, g), smoothstep(.06, -.06, g) * lit);
      }
      col *= smoothstep(.06, .40, d); col = mix(col, bright() * (1.35 + .45 * uBeat) + uAccent * sung * 1.8, on);
    } else {
      // loud: the same words over and over, sliding past each other
      float high = ib.y * s.y + .55, row = floor((c.y + high * .5) / high), away = abs(row); vec2 e = vec2(c.x, c.y - row * high);
      e.x += row == 0. ? 0. : (mod(row, 2.) * 2. - 1.) * uT * 1.6; e.x = mod(e.x + WIDE * .5, WIDE) - WIDE * .5;
      Ink w = ink(e / s + uBox.xy); float g = w.d * m, full = smoothstep(.55, -.55, g / CELL), edge = smoothstep(.13, .07, abs(g + .02)), lit = step(0., w.age);
      col = row == 0. ? uDeep * .10 : vec3(0);
      col = row == 0. ? mix(col, bright() * (1.4 + .5 * uBeat) + uAccent * sung * 2., full * lit) : uAccent * edge * lit * (.35 + .9 * uBeat) * exp(-away * .25);
    }
  }
  // going dark, square by square
  col *= step(uDark * 1.35, hash(floor(id / 6.) + 5.) + .15) * (1. - smoothstep(.75, 1., uDark));
  // one lamp per square, the seams between panels, and the slow band every camera sees on such a wall
  float seen = smoothstep(.55, .22, pixel / CELL); vec2 f = (q - c) / CELL;
  col *= mix(1., 1.85 * smoothstep(.54, .26, length(f)), seen);
  vec2 seam = abs(fract(q / 1.1 + .5) - .5) * 1.1; col *= 1. - .30 * smoothstep(.02, .006, min(seam.x, seam.y));
  col *= .93 + .07 * sin(q.y * 1.7 - uT * 2.3);
  return col + vec3(.0015);
}
// Light from a lamp at a, towards b, thick with smoke.
float beam(vec3 ro, vec3 rd, vec3 a, vec3 b, float open_, float lumps){
  vec3 w = ro - a; float k = dot(rd, b), dd = max(1. - k * k, 1e-4), e = dot(b, w), f = dot(rd, w), s = max((e - k * f) / dd, 0.), t = dot(a + b * s - ro, rd);
  if (t < .5) return 0.;
  float gap = length(ro + rd * t - a - b * s), r = .10 + open_ * s; return exp(-gap * gap / (r * r)) * .10 / r * min(1. / sqrt(dd), 2.5) * exp(-s * .07) * mix(.95, .5 + noise(vec2(s * lumps - uT * .7, t * lumps * .5 + uT * .3)), smoothstep(.5, 7., s));
}
// ---- the view from the stage ----
// The stands rise behind the crowd. Everybody up there wears a little light, and together they're a screen.
vec3 stands(vec2 q, float pixel, float far){
  const vec2 SEAT = vec2(.46, .62); vec3 col = vec3(0), tone = mix(uDeep, uAccent, uHot);
  vec2 ib = vec2(uBox.z - uBox.w + 2. * uInk.x, 2. * uInk.x), s = vec2(1); if (uN > 0){ s = vec2(54. / ib.x, 21. / ib.y); s.y = min(s.y, s.x * 1.35); s.x = min(s.x, s.y * 1.15); }
  vec2 home = floor(q / SEAT); float row = smoothstep(.75, 1., fract(q.y / SEAT.y));
  // rows of dim shoulders, and stairs between the blocks
  float stair = smoothstep(.5, .35, abs(mod(q.x + 6., 12.) - 6.)); vec2 body = vec2((fract(q.x / SEAT.x) - .5) * SEAT.x, fract(q.y / SEAT.y) * SEAT.y - .26);
  col += tone * (.010 + .022 * smoothstep(.20, .10, length(body)) * hash(home)) * (1. + 2.2 * uHot) * (1. - stair) * (.7 + .6 * uBeat) * exp(-max(q.y, 0.) * .03);
  for (int k = 0; k < 9; k++){
    vec2 id = home + vec2(k % 3 - 1, k / 3 - 1), h = hash2(id + 3.); bool steps = abs(mod(id.x * SEAT.x + 6., 12.) - 6.) < .45;
    vec2 seat = (id + .5) * SEAT; float wave = sin(uT * 1.9 + seat.x * .12 + h.x * 1.5), on = 0.; vec3 glow = tone;
    vec2 at = seat + (h - .5) * SEAT * .55 + vec2(wave * .13, .05 * wave * wave);
    if (uN > 0){
      Ink i = ink((vec2(uAside - seat.x, seat.y - (uAside == 0. ? 15.2 : 13.8))) / s + uBox.xy); float in_ = smoothstep(.12, -.12, i.d * min(s.x, s.y)), when = uTitle > .5 ? smoothstep(0., .8, i.age - h.y * .4) : smoothstep(0., .10, i.age - h.y * .30);
      on = in_ * when * (1.1 + .5 * uBeat + 1.8 * exp(-max(i.age - h.y * .3, 0.) * 5.)); glow = mix(bright(), uAccent, uHot * .25) * (1. + .9 * uHot);
      // lights go out one by one at the end
      on *= step(uDark * 1.15, h.x * .9 + .12);
    }
    float idle = steps ? 0. : step(.80, h.y) * (.10 + .10 * sin(uT * (2. + 3. * h.x) + h.y * 40.)) * (1. - uDark) * (uN > 0 ? .55 : 2.2); vec2 e = (q - at) * vec2(1., .78);
    float size = max(.085, pixel * 1.1), dot_ = exp(-dot(e, e) / (size * size)) * min(1., .085 * .085 / size / size * 2.5);
    col += (glow * on * 3.4 + mix(tone, bright(), .35) * idle) * dot_;
  }
  return col;
}
vec3 arena(vec3 ro, vec3 d){
  vec3 col = vec3(0), tone = mix(uDeep, uAccent, uHot * .8);
  // the stands: a slope that starts behind the last people on the floor
  const vec3 foot = vec3(0, 2.4, -15.5); vec3 up = normalize(vec3(0, .62, -.78)), n = normalize(vec3(0, .78, .62)); float t = dot(foot - ro, n) / dot(d, n); vec3 h = ro + d * t; vec2 q = vec2(h.x, dot(h - foot, up));
  if (t > 0. && q.y > 0. && q.y < 27.) col = stands(q, t / uLens / uRes.y, t);
  else if (t > 0. && q.y <= 0. && q.y > -2.) col = tone * .012 * step(.1, fract(q.x * .4));
  // the far roof, and the spotlights that follow the performer
  float power = 1. - .8 * uDark;
  for (float i = 0.; i < 5.; i++){
    vec3 a = vec3((i - 2.) * 11.5 + 2., 24. - abs(i - 2.) * 1.2, -41.), l = a - ro; float k = dot(l, d); vec2 e = vec2(dot(l - d * k, uRight), dot(l - d * k, uOver)); float r = length(e), hot = i == 1. || i == 3. ? 1. : .35;
    col += mix(bright(), tone, .3) * hot * power * (3. * smoothstep(.42, .30, r) + .16 / (1. + r * r * 1.4) + .10 * exp(-abs(e.y) * 5.) / (1. + abs(e.x) * .35));
    vec3 to = normalize(vec3(0, 4., 22.) - a); if (hot > .5) col += mix(bright(), tone, .5) * beam(ro, d, a, to, .014, .06) * 2.4 * power;
  }
  // lamps above the stage sweep over everyone's heads
  if (uHot > .01) for (float i = 0.; i < 6.; i++){
    float side = mod(i, 2.) * 2. - 1., n = floor(i * .5); vec3 a = vec3(side * (3.5 + n * 4.2), 11.5, 21.); float swing = sin(uT * .9 + n * 1.3);
    col += mix(bright(), uAccent, mod(n, 2.)) * beam(ro, d, a, normalize(vec3(-side * (.05 + .42 * swing), -.20 - .07 * cos(uT * .7 + n), -1.)), .030, .35) * 2.6 * uHot * (.55 + .7 * uBeat) * power;
  }
  float puff = fbm3(d.xy * vec2(2.6, 4.) + vec2(uT * .03, -uT * .02)); col += tone * (1. + 2.5 * uHot) * (.012 + .05 * puff) * exp(-abs(d.y - .03) * 7.) * power * (.7 + .5 * uBeat);
  return col;
}
void main(){
  vec2 p = screen(); vec3 d = normalize(uAhead * uLens + uRight * p.x + uOver * p.y), ro = uEye;
  if (uView > .5){
    // everything but the stage itself; that comes on top of the crowd
    o = vec4(arena(ro, d), 1.); return;
  }
  float tw = (WALL - ro.z) / d.z; vec2 q = (ro + d * tw).xy - vec2(0, MID); vec3 col = vec3(.0008);
  float pixel = tw / uLens / uRes.y;
  if (abs(q.y) < TALL * .5 && abs(q.x) < 22.) col = wall(q, pixel);
  // smoke lies on the stage, thickest at the bottom, and glows with whatever is on
  float power = (1. - uDark) * (.75 + .5 * uBeat), solid = 1.; vec3 tone = mix(mix(uDeep, uKey, .22) * .62, uAccent * 1.05, uHot);
  vec2 f = vec2(q.x, q.y + MID); float puff = fbm3(vec2(f.x * .22 - uT * .10, f.y * .42 - uT * .16) + fbm3(f * .35 + uT * .07) * 1.4);
  col += tone * power * exp(-max(f.y - 1.6, 0.) * mix(.62, .40, uHot)) * (.18 + .95 * puff) * mix(uN == 0 ? .5 : .85, uN == 0 ? .22 : uPlan > .5 && uPlan < 1.5 ? .14 : .5, uHot);
  // the riser and the one who stands on it
  float tr = (22. - ro.z) / d.z; vec3 r = ro + d * tr; float deck = 2.85;
  if (r.y < deck && abs(r.x) < 2.6) {
    float fall = fbm3(vec2(r.x * 2.6 + .4 * noise(r.xy * 3.), (r.y - deck) * .9 + uT * .55)) ; fall = smoothstep(.34, .78, fall) * exp(-(deck - r.y) * .7);
    col = tone * power * (.02 + .20 * fall + .26 * puff * exp(-max(r.y - 1.6, 0.) * 1.6)) + tone * smoothstep(.030, .012, abs(r.y - deck + .03)) * 1.2;
  }
  vec2 u = vec2(r.x / 1.8 + .5, (r.y - deck + .06) / 2.7);
  if (max(abs(u.x - .5), abs(u.y - .5)) < .5){
    vec4 s = textureLod(uStar, u, 0.);
    if (s.a > 0.){ vec2 n = s.xy / s.a * 2. - 1.; float rim = pow(clamp(length(n), 0., 1.), 6.); col = mix(col, vec3(.0015) + mix(tone, bright(), .3) * rim * .16, s.a); solid = mix(1., .06, s.a); }
  }
  // moving lamps on the roof
  for (float i = 0.; i < 8.; i++){
    float side = i < 4. ? -1. : 1., n = mod(i, 4.); vec3 a = vec3(side * (3.2 + n * 3.1), 13.2, 19.); float swing = uT * mix(.35, .9, uHot) + n * .7;
    vec3 b = normalize(vec3(-side * (.25 + .55 * sin(swing)), -1., -.55 - .35 * cos(swing * .8 + n)));
    col += mix(mod(n, 2.) < .5 ? bright() : uAccent, uDeep + .1, .55 * (1. - uHot)) * beam(ro, d, a, b, .028, .8) * mix(.55, (uN == 0 ? .8 : uPlan > .5 && uPlan < 1.5 ? .5 : 1.7) * (.6 + .6 * uBeat), uHot) * (1. - uDark);
  }
  // jets of cold smoke when it drops
  if (uSinceDrop < 2.4 && uCalm < .5){
    float tj = (17.8 - ro.z) / d.z; vec3 j = ro + d * tj; float up = 9. * (1. - exp(-uSinceDrop * 4.5)), dens = 0., lump = 0.;
    for (float i = -2.; i < 3.; i++){
      vec2 v = vec2(j.x - i * 4.6, j.y - 1.5); if (v.y < 0. || abs(v.x) > 2.6) continue;
      float w = .07 + .115 * v.y + .22 * uSinceDrop * smoothstep(0., 3., v.y); vec2 g = vec2(v.x * 1.5 + i * 9., v.y * .8 - uSinceDrop * 6.5 + i * 5.); g += (fbm3(g * 1.6) - .45) * 1.1;
      float b = fbm(g * 1.5), body = 1. - abs(v.x) / w; body += (b - .47) * 2.6; body *= smoothstep(up + .3, up - 2.4, v.y + b * 2.4);
      dens += smoothstep(.02, .55, body); lump = max(lump, b);
    }
    dens = min(dens, 1.) * exp(-max(uSinceDrop - .5, 0.) * 2.2); col = mix(col, mix(tone, bright(), .6) * (.55 + .4 * uBeat) * (.30 + 1.35 * lump), dens * .9); solid *= 1. - dens * .5;
  }
  // the edge of the stage, with lamps along it
  float te = (17.6 - ro.z) / d.z; vec3 e = ro + d * te;
  if (e.y < 1.55){ float lamp = length(vec2(abs(fract(e.x / 1.4) - .5) * 1.4, e.y - 1.38)); col = tone * .02 + mix(tone, bright(), .5) * power * (smoothstep(.09, .05, lamp) * 6. + .10 / (1. + lamp * lamp * 60.)); }
  o = vec4(col, solid);
}`,

    comp: `${HEAD}
uniform sampler2D uE, uG1, uG3, uG5;
uniform vec3 uEye, uRight, uOver, uAhead;
uniform float uHot, uLens, uPlan, uView, uDark;
uniform sampler2D uStar;
void main(){
  vec2 uv = gl_FragCoord.xy / uRes, p = screen(); float j = hash(gl_FragCoord.xy + fract(uT) * 61.);
  // how much smoke there is before what we see: none in front of the people around us
  vec4 e = texture(uE, uv); vec3 col = e.rgb; float air = mix(.16, 1., e.a) * (uPlan > .5 && uPlan < 1.5 ? .35 : 1.);
  // light from the wall streams through the smoke, past heads and hands
  vec2 mid = uView > .5 ? vec2(.5, .74) : vec2(.5, .64), step_ = (mid - uv) / 22. * .62; vec3 rays = vec3(0); float w = 1., all = 0.;
  for (float i = 0.; i < 22.; i++){ rays += textureLod(uG1, uv + step_ * (i + j), 0.).rgb * w; all += w; w *= .955; }
  rays /= all;
  vec2 s = p * vec2(1.5, 2.2) + vec2(uT * .06, -uT * .05); float smoke = fbm3(s + fbm3(s * 1.7 - uT * .04) * .9);
  vec3 g5 = texture(uG5, uv).rgb;
  vec3 cast_ = mix(vec3(1), uDeep / max(max(uDeep.r, uDeep.g), max(uDeep.b, .01)) * 1.5 + .12, .75 * (1. - uHot)); cast_ = mix(cast_, vec3(1), .5 * uView);
  col += (rays * (.05 + .34 * smoke * smoke) + g5 * (.02 + .10 * smoke)) * cast_ * air * mix(1., .34, uHot);
  // wide lens streaks off the brightest lights
  vec3 streak = vec3(0); float W = 0., k = hash(gl_FragCoord.yx + uT) - .5;
  for (float i = -10.; i <= 10.; i++){ float a = exp(-abs(i) * .24); W += a; streak += max(textureLod(uG3, uv + vec2((i + k) * .034, 0), 0.).rgb - .9, 0.) * a; }
  col += streak / W * mix(uDeep, uKey, .3) * .3;
  o = vec4(col, 1.);
}`,
};
