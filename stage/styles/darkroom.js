import { HEAD } from './common.js';
import { program, apply, pass, target, solidTarget, sized, openSolid, closeSolid, stamps } from '../gl.js';
import { paper, Sheet, EYE, LAMP, MOVES, NX, WORDS, STOCK } from '../paper.js';
import { lens, shutter, STREAK } from '../lens.js';
import { tray, TRAY } from '../liquid.js';
import { things } from '../things.js';
import { clamp, ease, out3, mix, hash, sub, dot, unit, cross } from '../math.js';

// A darkroom, where photos are made by hand, by the light of one red lamp and one golden one.

// A camera: where it stands, what it looks at, how long the lens is, how crooked it's held, how wide it's open.
// "sharp" is the plane that's in focus, as the way it faces, and "tilt" how far the lens is tilted towards it.
function camera(eye, look, zoom, wide, { roll = 0, opening = 0.02, focus = null, up = [0, 0, 1], sharp = null, tilt = 0 } = {}) {
    const f = unit(sub(look, eye)), r = unit(cross(f, up)), u = cross(r, f), c = Math.cos(roll), s = Math.sin(roll), k = sharp && 1 / dot(f, sharp);
    return {
        uPlane: f.map((v, i) => sharp ? mix(v, sharp[i] * k, tilt) : v),
        uEye: eye, uAhead: f, uRight: r.map((v, i) => v * c + u[i] * s), uUp: u.map((v, i) => v * c - r[i] * s), uView: [zoom, wide, 0],
        uFocus: [focus ? dot(sub(focus, eye), f) : Math.hypot(...sub(look, eye)), opening],
    };
}
// The camera now, and where it was a moment ago.
const MOMENT = 1 / 60;
function filmed(at, t) {
    const now = at(t), old = at(t - MOMENT);
    return { ...now, uEyeWas: old.uEye, uAheadWas: old.uAhead, uRightWas: old.uRight, uUpWas: old.uUp, uViewWas: old.uView.slice(0, 2) };
}
// The same view for something that stands elsewhere, or leans: its own middle is at "at", and it's turned by "lean"
// (how far its right and its far side go down), "leanWas" a moment ago.
function seenFrom(view, at, lean = [0, 0], leanWas = lean) {
    const turned = ([a, b]) => { const ca = Math.cos(a), sa = Math.sin(a), cb = Math.cos(b), sb = Math.sin(b); return v => { const x = v[0] * ca - v[2] * sa, z = v[0] * sa + v[2] * ca; return [x, v[1] * cb - z * sb, v[1] * sb + z * cb]; }; };
    const now = turned(lean), old = turned(leanWas), out = { ...view };
    for (const k of ['uEye', 'uLampAt', 'uProjAt'])
        out[k] = now(sub(view[k], at));
    out.uEyeWas = old(sub(view.uEyeWas ?? view.uEye, at));
    for (const k of ['uAhead', 'uRight', 'uUp', 'uPlane', 'uLampAhead', 'uLampRight', 'uLampUp', 'uProjAhead', 'uProjRight', 'uProjUp'])
        out[k] = now(view[k]);
    for (const k of ['uAheadWas', 'uRightWas', 'uUpWas'])
        if (view[k])
            out[k] = old(view[k]);
    return out;
}
// The red lamp under its shade: where it hangs, what it shines on, how strong.
function lampAt(at, look, power, room, size = [0.24, 0.15]) {
    const f = unit(sub(look, at)), r = unit(cross(f, [0.02, 1, 0])), u = cross(r, f);
    return { uLampAt: at, uLampAhead: f, uLampRight: r, uLampUp: u, uLampIs: [...size, power, room], uLampView: 0.72 };
}
// The enlarger: throws a picture. "spread" is half the picture's width and height, one step away from it.
function enlarger(at, look, spread, power, { soft = 0.004, up = [0, 1, 0] } = {}) {
    const f = unit(sub(look, at)), r = unit(cross(f, up)), u = cross(r, f);
    return { uProjAt: at, uProjAhead: f, uProjRight: r, uProjUp: u, uProjIs: [...spread, power, soft] };
}

// ---- The table ----

const FLAT = `#version 300 es
precision highp float; precision highp int; out vec3 vAt; out vec4 vNow, vThen; ${EYE}
void main(){ vec2 p = vec2(gl_VertexID == 1 || gl_VertexID == 2 || gl_VertexID == 4, gl_VertexID == 2 || gl_VertexID == 4 || gl_VertexID == 5) * 2. - 1.; vAt = vec3(p * 5., 0.); vNow = gl_Position = put(vAt); vThen = was(vAt); }`;
const TABLE = `#version 300 es
precision highp float; in vec3 vAt; out vec4 o; uniform vec2 uRes; ${EYE}${LAMP}
float hash(vec2 p){ vec3 q = fract(vec3(p.xyx) * .1031); q += dot(q, q.yzx + 33.33); return fract((q.x + q.y) * q.z); }
float noise(vec2 p){ vec2 i = floor(p), f = fract(p); f = f*f*(3.-2.*f); return mix(mix(hash(i), hash(i+vec2(1,0)), f.x), mix(hash(i+vec2(0,1)), hash(i+vec2(1,1)), f.x), f.y); }
void main(){
  vec3 way = normalize(vAt - uEye); vec2 q = vAt.xy; float wet = smoothstep(.42, .62, noise(q * 2.3 + 4.) * .7 + noise(q * 6.1) * .3);
  vec2 g = vec2(noise(q * 7. + vec2(.05, 0.)) - noise(q * 7. - vec2(.05, 0.)), noise(q * 7. + vec2(0., .05)) - noise(q * 7. - vec2(0., .05))) * .10; vec3 n = normalize(vec3(-g * mix(.25, 1., wet), 1.));
  float sees = seesLamp(vAt, vec3(0, 0, 1)), light = falls(vAt, vec3(0, 0, 1)) * sees, f = .05 + .95 * pow(1. - max(dot(n, -way), 0.), 5.), wood = .04 * (.7 + .6 * noise(q * vec2(3., 90.))), l = wood * (light + uLampIs.w);
  l += f * shines(vAt, reflect(way, n), mix(.10, .03, wet)) * uLampIs.z * 5. * mix(.12, 1., sees); l += haze(uEye, way, distance(vAt, uEye)); o = vec4(safe(l) + gold(vAt, vec3(0, 0, 1), 0.) * wood, smear(vAt));
}`;

// ---- What the enlarger throws ----

const SLIDE = `${HEAD}
uniform vec4 uFilm; // how bright the photo is, how bright the words, how soft the photo is, and how much bigger the words are; without words, how much light gets through its darkest parts
uniform float uPale; // white light instead of a tungsten bulb's
uniform vec3 uTones;
// Without corners between the pixels, for very soft pictures.
vec3 even(vec2 uv, float lod){ vec2 s = vec2(textureSize(uArt, int(lod))), q = uv * s - .5, i = floor(q), f = q - i, w0 = (1. - f) * (1. - f) * (1. - f) / 6., w1 = (4. - 6. * f * f + 3. * f * f * f) / 6., w3 = f * f * f / 6., g0 = w0 + w1, g1 = 1. - g0, a = (i - .5 + w1 / g0) / s, b = (i + 1.5 + w3 / g1) / s; return g0.y * (g0.x * textureLod(uArt, a, lod).rgb + g1.x * textureLod(uArt, vec2(b.x, a.y), lod).rgb) + g1.y * (g0.x * textureLod(uArt, vec2(a.x, b.y), lod).rgb + g1.x * textureLod(uArt, b, lod).rgb); }
float shot(vec2 uv, float soft){ uv.y = 1. - uv.y; uv = clamp(uv, .002, .998); vec3 c = soft > 3.5 ? even(uv, floor(soft)) : textureLod(uArt, uv, soft).rgb; float l = pow(dot(c, vec3(.36, .50, .14)), .4545); l = pow(clamp((l - uTones.x) / (uTones.y - uTones.x), 0., 1.), uTones.z); return mix(l, l * l * (3. - 2. * l), .7); }
void main(){
  vec2 uv = gl_FragCoord.xy / uRes, e = abs(uv - .5) * 2.; float edge = smoothstep(1., .985, e.x) * smoothstep(1., .98, e.y), l = mix(shot((uv - .5) * vec2(1., uRes.y / uRes.x) + .5, uFilm.z), 1., uPale);
  if (uFilm.y <= 0.) l = mix(l, 1., uFilm.w);
  float light = uFilm.x * (.04 + .96 * l); if (uFilm.z > 3.5) light *= mix(1.25, .45, smoothstep(.2, 1.35, length(e)));
  if (uFilm.y > 0. && uN > 0){
    // every word is pulled into focus when it's sung
    Ink i = ink((uv * 2. - 1.) * vec2(1., uRes.y / uRes.x) / uFilm.w); float age = i.age + .06, f = age < 0. ? 0. : 1. - exp(-age * 11.) * cos(age * 17.), blur_ = mix(.055, .0012, clamp(f, 0., 1.)) + .5 * fwidth(i.d), at = smoothstep(blur_, -blur_, mix(i.d, i.soft, clamp(blur_ * 14., 0., 1.)));
    light *= (1. - .45 * l) * (1. - .5 * exp(-max(i.d, 0.) * 7.) * smoothstep(0., .5, age));
    light = light * (1. - at * .8) + at * uFilm.y * mix(.10, 1., clamp(f, 0., 1.)) * (.86 + .14 * l) * (1. + .5 * exp(-max(age, 0.) * 5.) * step(0., age));
  }
  // a tungsten bulb: gold, and only the brightest parts get paler
  o = vec4(mix(mix(uKey * uKey * uKey, uKey * uKey, min(light, 1.)), mix(uKey, vec3(1), .45), uPale) * light * edge, 1.);
}`;

// ---- The light on its way down ----

const SHAFT = `${HEAD}
uniform sampler2D uFast; ${EYE}${LAMP.replace('uniform vec3 uAccent, uKey;', '')}
float smoke(vec3 p){ vec2 a = p.xy * 1.7 + vec2(p.z * .9, -p.z * .5), b = vec2(p.x - p.y, p.z) * 1.9; return noise(a + vec2(uT * .11, uT * .05)) * .6 + noise(b - vec2(uT * .07, uT * .16) + 7.) * .55 + noise(a * 3.3 - vec2(uT * .22, 0.) + b.yx) * .25; }
void main(){
  vec2 uv = gl_FragCoord.xy / uRes; vec3 way = uAhead + ((uv.x * 2. - 1.) * uView.y * uRight + (uv.y * 2. - 1.) * uUp) / uView.x; float far = texture(uFast, uv).z; far = far <= 0. ? 9. : far;
  // where the ray goes in and out of the pyramid of light
  vec3 e = uEye - uProjAt; float ez = dot(e, uProjAhead), wz = dot(way, uProjAhead), a = .05, b = far; vec2 es = vec2(dot(e, uProjRight), dot(e, uProjUp)), ws = vec2(dot(way, uProjRight), dot(way, uProjUp));
  for (int i = 0; i < 4; i++){ float s = i % 2 == 0 ? 1. : -1.; bool side = i < 2; float o_ = s * (side ? es.x : es.y) - ez * (side ? uProjIs.x : uProjIs.y), d = s * (side ? ws.x : ws.y) - wz * (side ? uProjIs.x : uProjIs.y); if (abs(d) < 1e-5){ if (o_ > 0.) b = -1.; } else { float t = -o_ / d; if (d > 0.) b = min(b, t); else a = max(a, t); } }
  if (wz < -1e-5) b = min(b, (.06 - ez) / wz); else if (wz > 1e-5) a = max(a, (.06 - ez) / wz);
  vec3 s = vec3(0); if (b > a){ float turn = dice(gl_FragCoord.xy + fract(uT * 7.3) * 61.), step_ = (b - a) / 30.; for (int i = 0; i < 30; i++){ vec3 p = uEye + way * (a + (float(i) + turn) * step_); vec3 q = thrown(p); s += textureLod(uSlide, q.xy, 0.).rgb / (q.z * q.z + .05) * (.12 + 1.5 * pow(smoke(p), 2.)); } s *= step_; }
  o = vec4(s * uProjIs.z * uAir.y, 1.);
}`;
const MOTES = `#version 300 es
precision highp float; precision highp int; layout(location = 0) in vec4 aSpot; uniform float uT; ${EYE}${LAMP.replaceAll('gl_FragCoord', 'vec4(0)')}
out vec2 vAt; flat out vec4 vLight;
void main(){
  vec2 c = vec2(gl_VertexID == 1 || gl_VertexID == 2 || gl_VertexID == 4, gl_VertexID == 2 || gl_VertexID == 4 || gl_VertexID == 5) * 2. - 1.; float s = aSpot.w * 6.283; vec3 p = aSpot.xyz + .10 * vec3(sin(uT * .31 + s), cos(uT * .27 + s * 2.), sin(uT * .23 + s * 3.)); p.z = mod(p.z - uT * .03 * (.4 + aSpot.w), 2.4) + .05;
  vec4 q = put(p); float blur_ = abs(smear(p)), r = blur_ + .0016 + .0012 * aSpot.w; vec3 t = thrown(p); bool in_ = t.z > .05 && min(t.x, t.y) > 0. && max(t.x, t.y) < 1.; vec3 l = in_ ? textureLod(uSlide, t.xy, 0.).rgb / (t.z * t.z + .05) * uProjIs.z : vec3(0); l += uAccent * falls(p, normalize(uLampAt - p)) * .05;
  vLight = vec4(l * .05 * min(1., 9e-6 / (r * r)) * (.3 + aSpot.w), r); vAt = c; gl_Position = q + vec4(c * r * vec2(2. / uView.y, 2.) * q.w, 0., 0.); if (q.w < .15) gl_Position = vec4(9);
}`;
const MOTE = `#version 300 es
precision highp float; in vec2 vAt; flat in vec4 vLight; out vec4 o;
void main(){ float d = length(vAt); o = vec4(vLight.rgb * smoothstep(1., .8, d) * (.7 + .5 * d * d), 0.); }`;

export default {
    name: 'Darkroom',
    font: { family: 'Inter Tight', weight: 900, lower: true, space: 0.20, gap: 0.0, tracking: -0.034 },
    colors: { key: [1.0, 0.80, 0.50], accent: [1.0, 0.045, 0.02], deep: [0.18, 0.004, 0.004] },
    tint({ key, accent, deep }) {
        const top = (c, to) => { const m = Math.max(...c, 1e-3); return c.map(v => v / m * to); };
        const warm = clamp((accent[0] - Math.max(accent[1], accent[2]) * 1.2) / Math.max(...accent, 1e-3));
        return { key: top(key, 1).map((v, i) => (0.35 + 0.65 * v) * mix(1, [1, 0.74, 0.42][i], warm * 0.85)), accent: top(accent, 1).map(v => v * v * 0.9 + v * 0.1), deep };
    },
    grade: { exposure: 1.0, bloom: 0.22, grain: 0.075, vignette: 0.55, fringe: 1.4 },

    emit: `${HEAD}
uniform sampler2D uRoom, uRoomSoft;
vec3 seen(vec2 uv){ vec4 a = textureLod(uRoom, uv, 0.), b = textureLod(uRoomSoft, uv, 0.); return mix(a.rgb, b.rgb, b.a); }
${STREAK}
uniform sampler2D uShaft; uniform float uShafts;
void main(){
  vec2 uv = gl_FragCoord.xy / uRes; vec3 c = streak(uv, uRes);
  if (uShafts > 0.){ vec2 px = 1. / vec2(textureSize(uShaft, 0)); for (int i = 0; i < 9; i++) c += .1111 * textureLod(uShaft, uv + (vec2(i % 3, i / 3) - 1.) * px * 1.2, 0.).rgb; }
  o = vec4(c, 1.);
}`,

    comp: `${HEAD}
uniform sampler2D uE, uG1, uG3, uG5;
void main(){
  vec2 uv = gl_FragCoord.xy / uRes; vec3 col = texture(uE, uv).rgb; col += max(texture(uG3, uv).rgb - .5, 0.) * .20 + max(texture(uG5, uv).rgb - .3, 0.) * .25;
  o = vec4(col, 1.);
}`,

    scene(gl) {
        const sheets = paper(gl), bath = tray(gl), stuff = things(gl), shaft = program(gl, SHAFT, 'light shafts'), mote = program(gl, MOTE, 'dust', MOTES), dust = stamps(gl, Float32Array.from({ length: 420 * 4 }, (_, i) => [(hash(i * 1.3) - 0.5) * 4.4, (hash(i * 1.7) - 0.5) * 4, hash(i * 2.1) * 2.4, hash(i * 2.9)][i % 4]), 1), table = program(gl, TABLE, 'table', FLAT), tableMoves = program(gl, MOVES, 'table moves', FLAT), glass = lens(gl), film_ = shutter(gl), blank = target(gl, 1, 1), slide = program(gl, SLIDE, 'slide');
        const roomFor = sized(gl, solidTarget), shaftFor = sized(gl, target);
        let red = null, golden = null, film = null, thin = null, stock = null;

        // Shadows are a picture of how far away things are, taken from the lamp.
        const shadowMap = size => {
            const tex = gl.createTexture(), fb = gl.createFramebuffer(), depth = gl.createRenderbuffer();
            gl.bindTexture(gl.TEXTURE_2D, tex);
            gl.texStorage2D(gl.TEXTURE_2D, 1, gl.R32F, size, size);
            for (const [k, v] of [[gl.TEXTURE_MIN_FILTER, gl.NEAREST], [gl.TEXTURE_MAG_FILTER, gl.NEAREST], [gl.TEXTURE_WRAP_S, gl.CLAMP_TO_EDGE], [gl.TEXTURE_WRAP_T, gl.CLAMP_TO_EDGE]])
                gl.texParameteri(gl.TEXTURE_2D, k, v);
            gl.bindFramebuffer(gl.FRAMEBUFFER, fb);
            gl.framebufferTexture2D(gl.FRAMEBUFFER, gl.COLOR_ATTACHMENT0, gl.TEXTURE_2D, tex, 0);
            gl.bindRenderbuffer(gl.RENDERBUFFER, depth);
            gl.renderbufferStorage(gl.RENDERBUFFER, gl.DEPTH_COMPONENT24, size, size);
            gl.framebufferRenderbuffer(gl.FRAMEBUFFER, gl.DEPTH_ATTACHMENT, gl.RENDERBUFFER, depth);
            return { tex, fb, w: size, h: size };
        };
        const castShadows = (map, from) => {
            gl.bindFramebuffer(gl.FRAMEBUFFER, map.fb);
            gl.viewport(0, 0, map.w, map.h);
            gl.clearColor(50, 0, 0, 1);
            gl.enable(gl.DEPTH_TEST);
            gl.clear(gl.COLOR_BUFFER_BIT | gl.DEPTH_BUFFER_BIT);
            sheets.draw(from, 'shadow');
        };

        // Prints that lie around: the cover in a few croppings, contact sheets, test strips.
        const STOCKED = [[3, 0.62, 0.50, 1.05], [3, 0.50, 0.62, 1.6], [4, 0.62, 0.50, 1.2], [3, 0.62, 0.46, 2.3], [2, 0.62, 0.46, 1.5], [6, 0.5, 0.4, 1], [3, 0.42, 0.55, 2.9], [5, 0.6, 0.5, 1], [4, 0.50, 0.62, 1.7], [3, 0.55, 0.55, 1.0]];
        const restock = common => {
            if (stock === common.uArt.tex)
                return;
            stock = common.uArt.tex;
            sheets.make(STOCKED.map(([kind, w, h, zoom], i) => ({ to: WORDS * 2 + i, w, h, kind, seed: hash(i * 3.1 + 2), crop: [0.5 + (hash(i * 7.7) - 0.5) * (1 - 1 / zoom), 0.5 + (hash(i * 5.3) - 0.5) * (1 - 1 / zoom), zoom] })), common);
        };

        // The words of a line in a few groups, one for every print, in rows.
        const groupsOf = (line, box, most = 6) => {
            const words = line.rows.flat(), groups = [];
            let i = 0;
            for (const [y, row] of line.rows.entries()) {
                const total = words.length, per = Math.max(1, Math.ceil(row.length / Math.max(1, Math.round(most * row.length / total))));
                for (let k = 0, size; k < row.length; k += size) {
                    // a single letter shares its print with the next word
                    size = per === 1 && [...row[k].text].length === 1 && k + 1 < row.length ? 2 : per;
                    const first = i + k, last = Math.min(i + k + size, i + row.length) - 1, r = box.rects.slice(first, last + 1), x0 = Math.min(...r.map(v => v[0] - v[2] / 2)), x1 = Math.max(...r.map(v => v[0] + v[2] / 2)), y0 = Math.min(...r.map(v => v[1] - v[3] / 2)), y1 = Math.max(...r.map(v => v[1] + v[3] / 2));
                    groups.push({ row: y, first, last, at: words[first].at, part: [(x0 + x1) / 2, (y0 + y1) / 2, (x1 - x0) / 2, (y1 - y0) / 2] });
                }
                i += row.length;
            }
            return groups;
        };

        // Rows of prints, as wide as "span" and together at most "tall" high. Every print holds a word or a few.
        const arrange = (line, box, { span, tall: most, between, tilt }) => {
            const groups = groupsOf(line, box), rows = line.rows.length, d = line.dice, edge = 0.07, inRow = y => groups.filter(o => o.row === y);
            const fits = line.rows.map((_, y) => (span - inRow(y).length * edge * 1.7) / inRow(y).reduce((a, o) => a + o.part[2] * 2, 0)), high = fits.map((f, y) => f * Math.max(...inRow(y).map(o => o.part[3] * 2)) + between), all = high.reduce((a, v) => a + v, 0), k = Math.min(1, most / all);
            fits.forEach((f, y) => { fits[y] = f * k; high[y] = (high[y] - between) * k + between; });
            let top = high.reduce((a, v) => a + v, 0) / 2, i = 0;
            const list = [];
            for (let y = 0; y < rows; y++) {
                const mine = inRow(y), sum = mine.reduce((a, o) => a + o.part[2] * 2 * fits[y] + edge * 1.7, 0);
                let x = -sum / 2;
                for (const g of mine) {
                    const seed = hash(i * 5.7 + d[0] * 91), half = g.part[2] * fits[y] + edge * 0.85, up = y ? 0.02 : 0.16 + 0.10 * hash(seed * 71), down = y < rows - 1 ? between * 0.75 : 0.12 + 0.14 * hash(seed * 73), letters = g.part[3] * fits[y] + edge * 0.6;
                    const w = half + 0.015, h = letters + (up + down) / 2, move = [0, (down - up) / 2], angle = (hash(seed * 29) - 0.5) * tilt / Math.max(w, 0.5);
                    list.push({ ...g, i, seed, fit: fits[y], w, h, move, angle, to: [x + half - move[1] * -Math.sin(angle), top - high[y] / 2 - move[1] + (hash(seed * 17) - 0.5) * 0.02], kind: [1, 0, 1, 2, 0][(i + Math.floor(d[1] * 5)) % 5] });
                    x += half * 2;
                    i++;
                }
                top -= high[y];
            }
            return list.slice(0, WORDS);
        };
        const printed = (g, common, to, box) => sheets.make([{ to, w: g.w, h: g.h, kind: g.kind, seed: g.seed, crop: [0.5 + (hash(g.seed * 3) - 0.5) * 0.4, 0.5 + (hash(g.seed * 7) - 0.5) * 0.4, 1.4], part: g.part, fit: g.fit, move: g.move, only: [g.first, g.last] }], { ...common, uLine: box, uBox: [0, 0, box.w, box.h] });

        // ---- PILE: every word is a print, slapped down on the table when it's sung ----
        const T = 0.17, STEP = 1 / 120;
        const mess = [];
        const layPile = (line, box, wide) => {
            const list = arrange(line, box, { span: Math.min(2.9, 1.52 * wide), tall: 1.42, between: 0.133, tilt: 0.07 });
            for (const g of list) {
                // It comes flying past the camera, front edge down.
                const far = 1.7 + 0.5 * hash(g.seed * 43), from = (hash(g.seed * 41) - 0.5) * 1.7, dir = [Math.sin(from), -Math.cos(from)], fall = 46, high = 1.25;
                const yaw = g.angle + (hash(g.seed * 47) - 0.5) * 1.5, pitch = -(0.55 + 0.35 * hash(g.seed * 53)), roll = (hash(g.seed * 59) - 0.5) * 0.8, c = Math.cos(yaw), s = Math.sin(yaw), right = unit([c, s, roll]), up = unit(cross(cross(right, [-s, c, pitch]), right));
                g.sheet = new Sheet(g.w, g.h);
                g.sheet.floor = 0.130 + g.row * 0.022 + g.i * 0.008;
                // Only the last one may curl up. Nothing lies on it, so it can't poke through anything or hide a word.
                g.free = g === list.at(-1);
                g.sheet.place([g.to[0] + dir[0] * far, g.to[1] + dir[1] * far, high], right, up, [-dir[0] * far / T, -dir[1] * far / T, (0.5 * fall * T * T - high + g.sheet.floor) / T], [-pitch / T * 0.62, roll / T * 0.7, (g.angle - yaw) / T], STEP);
                g.sheet.warp((u, v) => [0, 0, 0.10 * v * v + 0.05 * u * u + 0.04 * v * u]);
                g.sheet.record(100, STEP, { air: 0.06, grip: 0.24, keep: 0.996, gravity: [0, 0, -fall] }, { to: g.to, angle: g.angle, every: 1 });
                // The word is sung when it hits the table.
                g.begin = () => g.at - g.sheet.landed;
            }
            return { list };
        };

        // ---- LINE: the words hang on a wire, and the camera races along it from one to the next ----
        const RUN = 0.17, LONG = 1.9;
        const layLine = (line, box, wide) => {
            const list = [], d = line.dice, side = d[2] > 0.5 ? 1 : -1;
            let x = 0;
            for (const [i, g] of groupsOf(line, box).slice(0, WORDS).entries()) {
                const seed = hash(i * 5.7 + d[0] * 91), fit = Math.min(0.31 / g.part[3], 1.55 / g.part[2]), up = 0.15 + 0.08 * hash(seed * 71), down = 0.13 + 0.14 * hash(seed * 73), w = g.part[2] * fit + 0.10, h = g.part[3] * fit + (up + down) / 2;
                const angle = (hash(seed * 29) - 0.5) * 0.07, c = Math.cos(angle), s = Math.sin(angle), move = [0, (down - up) / 2], to = [x + w, (hash(seed * 17) - 0.5) * 0.10 - h], turn = side * (0.40 + 0.20 * (hash(seed * 83) - 0.5));
                const one = { ...g, i, seed, fit, w, h, move, angle, to, kind: [1, 0, 1, 2, 0][(i + Math.floor(d[1] * 5)) % 5] };
                one.sheet = new Sheet(w, h).place([to[0], 0, to[1]], [c, 0, s], [-s, 0, c], [0, 0, 0], [0, 0, 0], STEP);
                // Photo paper is stiff: the edge between the clips stays straight. The camera's draught swings the rest.
                const held = Array.from({ length: NX - 2 }, (_, k) => [k + 1, ...one.sheet.at.slice((k + 1) * 3, (k + 1) * 3 + 3)]), kick = (2.6 + 1.6 * hash(seed * 23)) * (hash(seed * 31) > 0.4 ? 1 : -1), twist = (hash(seed * 37) - 0.5) * 1.5;
                let now = 0;
                one.clips = held.filter(([k]) => k === 2 || k === NX - 3).map(([, ...at]) => at);
                one.sheet.record(330, STEP, { air: 0.050 + 0.022 * hash(seed * 19), keep: 0.9984, gravity: [0, 0, -34], wind: px => [now < RUN ? 2 : 0, now < RUN + 0.03 ? kick * (1 + twist * (px - to[0]) / w) : 0.25 * Math.sin(now * 2.1 + seed * 9), 0] }, { every: 2, pins: t => { now = t; return held; } });
                one.begin = () => one.at - RUN;
                // Where the camera looks, from how far and from which side, and how much the golden light has to cover.
                // The nearer end of a long word looks bigger, so it gets more room.
                const a = g.part[2] * fit, b = g.part[3] * fit, lean = a * Math.sin(Math.abs(turn));
                const far = Math.max(LONG * a * Math.cos(turn) / wide / 0.80 + lean, LONG * b / 0.40 + lean * 0.5, 1.05), shift = Math.sign(turn) * -0.32 * lean * a / far;
                one.spot = [to[0] - move[1] * s + shift, to[1] + move[1] * c, far, turn, w * 1.15 + 0.12, h * 1.15 + 0.12, one.at];
                list.push(one);
                x += w * 2 + 0.09 + 0.13 * hash(seed * 79);
            }
            return { list, end: x };
        };

        // Lay out a line's prints ahead of time, a little in every frame, so nothing stutters when it starts.
        const laid = new Map();
        let shelf = 0;
        const prepare = (how, line, box, wide, common, until) => {
            let p = laid.get(line);
            if (p?.box !== box || p.how !== how || p.wide !== wide || p.art !== common.uArt.tex) {
                laid.delete(line);
                p = { ...(how === 'line' ? layLine : layPile)(line, box, wide), how, box, wide, art: common.uArt.tex, layer: shelf = shelf ? 0 : WORDS, drawn: 0 };
                laid.set(line, p);
                for (const old of [...laid.keys()].slice(0, -2))
                    laid.delete(old);
            }
            for (const g of p.list) {
                if (!g.sheet.work(until))
                    return p;
                g.start ??= g.begin();
            }
            for (; p.drawn < p.list.length; p.drawn++) {
                if (performance.now() > until)
                    return p;
                printed(p.list[p.drawn], common, p.layer + p.drawn, box);
                until = Math.min(until, until === Infinity ? Infinity : 0);
            }
            return p;
        };

        // How long the lens has to be, so all of these points stay in the picture.
        const fit = (cam, points, wide, share = 0.92) => {
            let most = 0;
            for (const p of points) {
                const v = sub(p, cam.uEye), z = dot(v, cam.uAhead);
                most = Math.max(most, Math.abs(dot(v, cam.uRight)) / z / wide, Math.abs(dot(v, cam.uUp)) / z);
            }
            return share / most;
        };
        const cornersOf = (g, z = 0.12) => [[-1, -1], [1, -1], [1, 1], [-1, 1]].map(([a, b]) => { const c = Math.cos(g.angle), s = Math.sin(g.angle), x = a * (g.w - 0.05), y = g.move[1] + b * g.part[3] * g.fit; return [g.to[0] + x * c - y * s, g.to[1] + x * s + y * c, z]; });
        const pileOf = ({ line, box, common, wide, calm, t, time, busy }) => {
            // The light throws the cover across the words. One with a lot of small detail has to be out of focus for that.
            const soft = ease(clamp((busy - 0.045) / 0.04));
            if (!mess.length) {
                for (let i = 0; i < 26; i++) {
                    const k = i % STOCK, [, sw, sh] = STOCKED[k], r = n => hash(i * 9.1 + n * 3.7), a = r(1) * 6.283, x = (r(2) - 0.5) * 5.4, y = (r(3) - 0.45) * 4.4, out = clamp(Math.hypot(x / 1.6, y / 1.0) - 0.6), s = new Sheet(sw, sh).place([x, y, 0.004 + i * 0.003], [Math.cos(a), Math.sin(a), 0], [-Math.sin(a), Math.cos(a), 0]);
                    mess.push({ sheet: s, front: WORDS * 2 + k, back: -1, curl: [0.010 + (0.02 + 0.07 * r(4)) * out * out, 0.008 + 0.05 * r(5) * out * out], gloss: 0.10, bright: 0.85 });
                }
            }
            const list = [], pile = line && box ? prepare('pile', line, box, wide, common, Infinity) : null;
            let slap = 9;
            if (pile) {
                pile.list.forEach((g, i) => {
                    g.sheet.show(t - g.start);
                    if (t > g.start)
                        list.unshift({ sheet: g.sheet, was: g.sheet.old, front: pile.layer + i, back: -1, curl: g.free ? [(0.012 + 0.02 * hash(g.seed * 61)) * (1 + 0.8 * out3((t - g.at) / 2)), 0.010 + 0.012 * out3((t - g.at) / 2)] : [0.003 + 0.002 * hash(g.seed * 61), 0.001], gloss: 0.07 });
                    if (t >= g.at)
                        slap = t - g.at;
                });
            }
            list.push(...[...mess].reverse());
            const side = (line?.dice[2] ?? 1) > 0.5 ? 1 : -1, shake = calm ? 0 : 0.05 * Math.exp(-slap * 13), sway = calm ? 0.3 : 1;
            const cam = time => {
                const look = [shake * Math.sin(time * 91), -0.02 + shake * Math.sin(time * 77 + 1), 0.08], turn = side * 0.30, eye = [-1.35 * Math.sin(turn), -1.35 * Math.cos(turn), 2.55], roll = side * -0.04 + 0.03 * Math.sin(time * 0.47 + 1);
                if (pile && !pile.zoom)
                    pile.zoom = fit(camera(eye, [0, -0.02, 0.08], 1, wide, { roll: side * -0.04 }), pile.list.flatMap(g => cornersOf(g)), wide, 0.86);
                return camera(eye, look, (pile?.zoom ?? 2.4) * (0.97 + 0.02 * (time - (line?.from ?? time) - common.uT + t)), wide, { roll: roll + shake * 0.4 * Math.sin(time * 63), opening: 0.028, sharp: [0, 0, 1], tilt: 0.75 });
            };
            return {
                list, table: true, film: { uFilm: [1 + 0.15 * soft, 0, 2 + 2.3 * soft, 0.15 * soft] },
                view: {
                    ...filmed(cam, time),
                    ...lampAt([-0.55 + 0.55 * sway * Math.sin(time * 1.9), 0.95 + 0.12 * Math.cos(time * 1.9), 1.55], [-0.1, 0.1, 0], 1.9, 0.045), uAir: [0.004, 0, 0],
                    ...enlarger([2.3, -0.2, 1.7], [0.0, -0.05, 0.1], [0.66, 0.44], 9.5 * (0.70 + 0.45 * Math.exp(-slap * 4))),
                },
            };
        };

        // ---- TRAY: the line lies in the developer and comes up word by word ----
        let dish = null;
        const trayOf = ({ line, box, common, wide, calm, t, time, since, id, wake, crop }) => {
            const d = line?.dice ?? [0.3, 0.7, 0.4, 0.6], drift = time - t;
            if (dish?.key !== id || dish.box !== box) {
                dish = { key: id, box, zoom: 0 };
                const lw = box ? Math.max(...box.rects.map(r => Math.abs(r[0]) + r[2] / 2)) : 1, lh = box ? Math.max(...box.rects.map(r => Math.abs(r[1]) + r[3] / 2)) : 1;
                dish.fit = Math.min(0.98 / lw, 0.60 / lh);
                dish.half = [1.12, clamp(lh * dish.fit + 0.17, 0.70, 0.80)];
                dish.words = [lw * dish.fit, lh * dish.fit];
                dish.drops = line && box ? line.rows.flat().map((w, i) => [w.at - 0.05, box.rects[i][0] * dish.fit, box.rects[i][1] * dish.fit, 0.016 + 0.012 * w.power]) : [];
            }
            const start = line?.from ?? t - since, rock = calm ? 0.35 : 1, tilt = s => [rock * (0.030 * Math.sin(s * 2.7 + d[0] * 6.28) + 0.004 * Math.sin(s * 8.3)), rock * (0.020 * Math.sin(s * 1.9 + d[1] * 6.28) + 0.004 * Math.sin(s * 10.9 + 1))];
            bath.run(id, d, time - start, tilt, dish.drops.map(([at, ...o]) => [at - start, ...o]));
            const s = time - start, lean = tilt(s), leanWas = tilt(s - MOMENT), lies = [0.03 * Math.sin(s * 1.35 + d[2] * 6), 0.02 * Math.sin(s * 1.1 + d[3] * 6), (d[2] - 0.5) * 0.09 + 0.012 * Math.sin(s * 1.35 + d[2] * 6)];
            const side = d[2] > 0.5 ? 1 : -1, cam = time => {
                const s = time - start - drift, turn = side * (0.30 - 0.035 * s), eye = [-2.0 * Math.sin(turn), -2.0 * Math.cos(turn), 2.15], look = [0, 0.02, 0.05];
                if (!dish.zoom)
                    dish.zoom = fit(camera([-2.0 * Math.sin(side * 0.30), -2.0 * Math.cos(side * 0.30), 2.15], look, 1, wide), [[-1, -1], [1, -1], [1, 1], [-1, 1]].map(([a, b]) => [a * dish.words[0], b * dish.words[1], 0.05]), wide, 0.80);
                return camera(eye, look, dish.zoom * (0.98 + 0.018 * s), wide, { roll: 0.02 * Math.sin(time * 0.6), opening: 0.040, sharp: [0, 0, 1], tilt: 0.7 });
            };
            // The last line: somebody turns the light on, and the paper goes black.
            const m = common.uMelt, on = clamp(m / 0.02) * (1 - ease(clamp((m - 0.16) / 0.34))), off = (1 - ease(clamp((m - 0.52) / 0.36))) * wake;
            const own = { uSheet: [...dish.half, dish.fit, line ? 0.42 : 1], uLies: [...lies, ease(clamp((m - 0.05) / 0.36))], uPhoto: [...crop, s * (line ? 0.5 : 0.8) + 0.1] };
            return {
                list: [], table: true, film: on > 0 ? { uFilm: [1, 0, 0, 0], uPale: 1 } : { uFilm: [1, 0, 1, 0] },
                trays: [{ at: [0, 0, 0], lean, leanWas, own }],
                view: {
                    ...filmed(cam, time),
                    ...lampAt([0.55 + 0.1 * Math.sin(time * 0.9), 2.5, 1.95], [0, 0, 0], 13 * off, 0.05 * off, [0.30, 0.17]), uAir: [0.0016, 0, 0],
                    ...(on > 0 ? enlarger([0.5, 1.5, 3.0], [0, 0, 0], [1.4, 1.4], 21 * on) : enlarger([1.6, 4.4, 2.6], [1.0, 2.9, 0], [0.34, 0.24], 16 * off)),
                },
            };
        };

        let dusty = null, lit = null;

        // ---- BEAM: the enlarger throws the words down through the smoke ----
        const easel = new Sheet(1.32, 0.86).place([0, 0, 0.052], [1, 0, 0], [0, 1, 0]);
        const beamOf = ({ line, box, wide, calm, t, time, since, wake }) => {
            const d = line?.dice ?? [0.3, 0.7, 0.4, 0.6], lw = box ? Math.max(...box.rects.map(r => Math.abs(r[0]) + r[2] / 2)) : 1, lh = box ? Math.max(...box.rects.map(r => Math.abs(r[1]) + r[3] / 2)) : 1, half = [1.25, 0.79], bigger = Math.min(1.10 / lw, 0.60 / lh), high = 2.55;
            stuff.clear();
            // the machine
            stuff.box([0, 0, 0.018], [1.62, 1.16, 0.022], { made: 0, soft: 0.012 });
            for (const y of [-1, 1])
                stuff.box([0, y * 0.845, 0.062], [1.50, 0.050, 0.006], { made: 1, soft: 0.004 });
            for (const x of [-1, 1])
                stuff.box([x * 1.305, 0, 0.070], [0.050, 1.0, 0.006], { made: 1, soft: 0.004 });
            stuff.box([0, 1.02, 0.07], [1.62, 0.07, 0.05], { made: 0, soft: 0.03 });
            stuff.rod([0, 1.75, 0], [0, 1.45, 4.4], 0.075, { made: 1 });
            stuff.box([0, 0.85, 3.05], [0.12, 0.75, 0.10], { made: 0, soft: 0.03 });
            stuff.lathe([0, 0.05, 3.55], [0.52, 0.52, 0.55], [0.86, 1, 1, 0.55], { made: 0 });
            stuff.box([0, 0.05, 2.93], [0.24, 0.24, 0.16], { made: 7, soft: 0.02 });
            stuff.lathe([0, 0.05, 2.70], [0.15, 0.15, 0.11], [0.8, 1, 1, 1], { made: 1 });
            stuff.lathe([0, 0.05, 2.60], [0.10, 0.10, 0.02], [1, 1, 1, 1], { made: 5, glow: 9 });
            // the room behind it, out of focus
            stuff.box([0, 4.3, 1.5], [16, 0.05, 4], { made: 3, soft: 0.01 });
            stuff.box([-1.9, 3.85, 1.15], [2.0, 0.30, 0.03], { made: 6, soft: 0.01 });
            for (let i = 0; i < 9; i++) {
                const r = n => hash(i * 7.3 + n * 2.9), tall = 0.24 + 0.22 * r(1), made = [2, 3, 2, 0][Math.floor(r(2) * 4)];
                stuff.lathe([-3.6 + i * 0.42 + 0.1 * r(3), 3.8 + 0.1 * r(4), 1.18 + tall], [0.13 + 0.05 * r(5), 0.13 + 0.05 * r(5), tall], [1, 1, 0.95, 0.36], { made });
            }
            stuff.rod([2.9, 3.4, 3.6], [2.9, 3.4, 2.0], 0.012, { made: 0 });
            stuff.lathe([2.9, 3.4, 1.92], [0.30, 0.30, 0.14], [1, 0.7, 0.35, 0.2], { made: 0 });
            stuff.lathe([2.9, 3.4, 1.76], [0.15, 0.15, 0.12], [0.5, 1, 0.9, 0.5], { made: 4, glow: 7 });
            for (const [i, x] of [2.5, 3.4].entries())
                stuff.box([x, 2.2 - i * 0.2, 0.75], [0.03, 0.03, 0.75], { made: 1, soft: 0.01 });
            const side = d[2] > 0.5 ? 1 : -1, start = line?.from ?? t - since, cam = time => {
                const s = calm ? 0 : time - start - (common_.uT - t), turn = side * (0.36 - 0.045 * s), eye = [-2.5 * Math.sin(turn), -2.5 * Math.cos(turn), 1.55 + 0.02 * s];
                if (!lit || lit.key !== line || lit.box !== box || lit.wide !== wide) {
                    // The words fill the width and stand in the lower half, so there's room for the light above them.
                    const corners = [[-1, -1], [1, -1], [1, 1], [-1, 1]].map(([a, b]) => [a * lw * bigger, b * lh * bigger, 0.05]), from = [-2.5 * Math.sin(side * 0.36), -2.5 * Math.cos(side * 0.36), 1.55];
                    lit = { key: line, box, wide, zoom: Math.min(fit(camera(from, [0, 0, 0.05], 1, wide), corners, wide, 0.80), 4.4) };
                }
                const look = [0, 0, 0.05 + 0.62 / lit.zoom];
                return camera(eye, look, lit.zoom * (0.98 + 0.012 * s), wide, { roll: side * 0.02, opening: 0.034, focus: [0, -0.1, 0.05], sharp: [0, 0, 1], tilt: 0.8 });
            };
            const common_ = { uT: time };
            return {
                list: [{ sheet: easel, front: -1, back: -1, curl: [0, 0], gloss: 0.16 }], table: true, beam: true, things: true,
                film: { uFilm: [box ? 0.16 : 0.55 * wake, 1, 1, bigger / half[0]] },
                trays: [{ at: [-3.4, 1.5, 0], own: { uN: 0, uSheet: [1.0, 0.72, 1, 1], uLies: [0.05, 0, 0.1, 0], uPhoto: [0.5, 0.5, 1, 9] } }],
                view: {
                    ...filmed(cam, time),
                    ...lampAt([2.9, 3.3, 1.72], [0.2, 0.2, 0], 5.2, 0.030, [0.15, 0.15]), uAir: [0.005, 0.12, 0],
                    ...enlarger([0, 0.05, high + 0.05], [0, 0.0499, 0], [half[0] / high, half[1] / high], 24),
                },
            };
        };

        // How far a push has got: quick, a little too far, and back.
        const land = t => t <= 0 ? 0 : 1 - Math.exp(-13 * t) * (Math.cos(13 * t) + Math.sin(13 * t));
        const lineOf = ({ line, box, common, wide, calm, t, time, since }) => {
            const row = line && box ? prepare('line', line, box, wide, common, Infinity) : null, d = line?.dice ?? [0.3, 0.7, 0.4, 0.6], side = d[2] > 0.5 ? 1 : -1, list = [], start = line?.from ?? t - since, drift = time - t;
            const clip = (x, y, z) => {
                stuff.box([x, y, z + 0.012], [0.034, 0.018, 0.040], { made: y ? 0 : 1, soft: 0.008 });
                stuff.rod([x - 0.040, y, z + 0.040], [x + 0.040, y, z + 0.040], 0.013, { made: y ? 0 : 1 });
            };
            // The way along the wire, at any moment.
            const way = t => {
                if (!row)
                    return [0.25 * (t - start), -0.55, 2.3, side * 0.38, 1, 0.8, t];
                const all = row.list, p = [...all[0].spot], u = clamp((t - start) / Math.max(all[0].at + 0.08 - start, 0.12));
                p[0] -= 2.1 * (1 - u) ** 3;
                for (let i = 1; i < all.length; i++) {
                    const k = land(t - all[i].at + RUN);
                    p.forEach((_, q) => { p[q] += (all[i].spot[q] - all[i - 1].spot[q]) * k; });
                }
                // It never stands quite still.
                p[0] += 0.05 * clamp(t - p[6], 0, 2.5);
                return p;
            };
            const [cx, cz, far, turn, lw, lh] = way(t);
            let stop = 9;
            stuff.clear();
            const hang = (k, x, deep, high, sway) => {
                const r = q => hash(k * 6.1 + q * 3.3), one = Math.abs(k * 7) % STOCK, [, sw, sh] = STOCKED[one], a = sway * 0.05 * Math.sin(time * (1.3 + 0.5 * r(2)) + r(3) * 6) + 0.12 * sway * Math.exp(-stop * 1.8) * Math.sin(stop * 6 - deep), yaw = (r(4) - 0.5) * 0.4 * sway + 0.06 * Math.sin(time * (0.9 + 0.4 * r(5)) + r(6) * 6), c = Math.cos(yaw), s = Math.sin(yaw), one_ = back_[list.length] ??= new Sheet(0.5, 0.5);
                if (one_.w !== sw || one_.h !== sh)
                    Object.assign(one_, { w: sw, h: sh });
                one_.place([x + Math.sin(a) * s * sh, deep - Math.sin(a) * c * sh, high - Math.cos(a) * sh], [c, s, 0], [-Math.sin(a) * s, Math.sin(a) * c, Math.cos(a)]);
                list.push({ sheet: one_, front: WORDS * 2 + one, back: -1, curl: [0.03, 0.03], gloss: 0.10, bright: 0.9 });
                for (const e of [-0.55, 0.55])
                    clip(x + c * e * sw, deep + s * e * sw, high);
            };
            if (row) {
                for (const g of row.list) {
                    if (t >= g.at)
                        stop = t - g.at;
                }
                for (const [i, g] of row.list.entries()) {
                    g.sheet.show(t - g.start);
                    list.push({ sheet: g.sheet, was: g.sheet.old, front: row.layer + i, back: WORDS * 2 + (i * 3 + 1) % STOCK, curl: [0.014 + 0.012 * hash(g.seed * 61), 0.018], gloss: 0.06 });
                    g.clips.forEach(([x, y, z]) => clip(x, y, z));
                }
                // Other prints before the first word and after the last one.
                for (let k = 0, x = -0.75; k < 3; k++, x -= 1.45)
                    hang(k + 1, x, 0, -0.02, 0.6);
                for (let k = 0, x = row.end + 0.6; k < 2; k++, x += 1.4)
                    hang(k + 5, x, 0, -0.02, 0.6);
                const spots = row.list.flatMap(g => g.clips.map(([x, , z]) => [x, z + 0.040])), all = [[-9, 0.10], [-4, 0.02], ...spots, [row.end + 2.4, 0.02], [row.end + 9, 0.12]];
                for (let k = 1; k < all.length; k++)
                    stuff.rod([all[k - 1][0], 0, all[k - 1][1]], [all[k][0], 0, all[k][1]], 0.0065, { made: 1 });
            }
            // More wires further back, full of other prints.
            for (const [deep, high, n, gap] of [[1.3, -0.62, 6, 1.35], [2.3, 0.30, 7, 1.5], [3.1, -0.35, 7, 1.7]]) {
                const mid = cx + Math.tan(turn) * deep, from = Math.round(mid / gap) - (n >> 1);
                stuff.rod([mid - 9, deep, high + 0.02], [mid + 9, deep, high + 0.02], 0.006, { made: 1 });
                for (let i = 0; i < n; i++)
                    hang(Math.round(deep * 10) * 31 + from + i, (from + i) * gap + (hash((from + i) * 3.7 + deep) - 0.5) * 0.35, deep, high, 1);
            }
            // The room: a bench along the wall with bottles and trays on it, and red lamps.
            const mid = cx + Math.tan(turn) * 4.2;
            stuff.box([mid, 5.4, 0], [40, 0.05, 20], { made: 8, soft: 0.01, glow: 0.7 });
            stuff.box([mid, 4.4, -2.62], [40, 0.80, 0.05], { made: 6, soft: 0.02 });
            stuff.box([mid, 5.1, 1.55], [40, 0.25, 0.04], { made: 6, soft: 0.02 });
            for (let i = 0, from = Math.round(mid / 0.52) - 14; i < 28; i++) {
                const k = from + i, r = n => hash(k * 7.3 + n * 2.9), tall = 0.18 + 0.36 * r(1), x = (k + 0.4 * r(3)) * 0.52, shape = [[1, 1, 0.95, 0.36], [1, 1, 1, 0.9], [0.8, 1, 0.9, 0.3]][Math.floor(r(7) * 3)], made = [2, 0, 2, 3][Math.floor(r(2) * 4)];
                if (r(6) > 0.30)
                    stuff.lathe([x, 4.0 + 0.6 * r(4), -2.57 + tall], [0.11 + 0.09 * r(5), 0.11 + 0.09 * r(5), tall], shape, { made });
                if (r(8) > 0.45)
                    stuff.lathe([x + 0.2, 5.05, 1.59 + tall * 0.8], [0.12 + 0.08 * r(9), 0.12 + 0.08 * r(9), tall * 0.8], shape, { made });
            }
            // Enlargers stand on the bench.
            for (let i = -1, from = Math.round(mid / 6.8); i < 2; i++) {
                const x = (from + i) * 6.8 - 1.5;
                stuff.box([x, 4.3, -2.52], [0.55, 0.55, 0.05], { made: 3, soft: 0.02 });
                stuff.rod([x, 4.75, -2.5], [x, 4.55, 1.2], 0.07, { made: 1 });
                stuff.lathe([x, 4.2, 0.25], [0.34, 0.34, 0.42], [0.86, 1, 1, 0.5], { made: 0 });
                stuff.box([x, 4.2, -0.32], [0.17, 0.17, 0.18], { made: 7, soft: 0.02 });
            }
            for (let i = -1, from = Math.round(cx / 5.2); i < 3; i++) {
                const x = (from + i) * 5.2 + 1.7;
                stuff.rod([x, 3.7, 6], [x, 3.7, 1.75], 0.012, { made: 0 });
                stuff.lathe([x, 3.7, 1.66], [0.34, 0.34, 0.15], [1, 0.7, 0.35, 0.2], { made: 0 });
                stuff.lathe([x, 3.7, 1.48], [0.17, 0.17, 0.14], [0.5, 1, 0.9, 0.5], { made: 4, glow: 6 });
            }
            const cam = time => {
                const [x, z, d, a] = way(time - drift), k = calm ? 0 : d * 0.006, near = d * (0.99 - 0.012 * Math.min(time - drift - start, 6));
                return camera([x - near * Math.sin(a) + k * Math.sin(time * 1.7), -near * Math.cos(a), z - 0.10 * d + k * Math.sin(time * 2.3 + 1)], [x + k * Math.sin(time * 2.9 + 2), 0, z + k * Math.sin(time * 1.3)], LONG, wide, { roll: side * 0.03 + 0.012 * Math.sin(time * 0.9), opening: 0.052, sharp: [0, 1, 0], tilt: 0.9 });
            };
            const off = turn - side * 0.60, away = far * 1.05, light = [cx - away * Math.sin(off), -away * Math.cos(off), cz + 0.42 * far], to = Math.hypot(away, 0.42 * far);
            return {
                list, things: true, film: { uFilm: [1, 0, 5, 0] },
                view: {
                    ...filmed(cam, time),
                    ...lampAt([cx + 1.7, 3.0, 1.70], [cx + 0.6, 2.6, -1.6], 12, 0.022, [0.17, 0.17]), uAir: [0.0045, 0, 0],
                    ...enlarger(light, [cx, 0, cz], [lw / to, lh / to], 3.6 * to * to * (0.75 + 0.35 * Math.exp(-stop * 4)), { up: [0, 0, 1], soft: 0.006 }),
                },
            };
        };
        const back_ = [];

        const places = { pile: pileOf, tray: trayOf, beam: beamOf, line: lineOf };
        // Quiet lines wander through the room. Every chorus starts on the table, where the prints slap down.
        const placeOf = (show, line, calm) => {
            if (line.title)
                return 'beam';
            if (line.last)
                return 'tray';
            const n = show.lines.indexOf(line);
            if (calm)
                return ['tray', 'beam'][n % 2];
            let first = n;
            while (show.lines[first - 1]?.chorus)
                first--;
            return line.chorus ? ['pile', 'line', 'beam'][(n - first) % 3] : ['line', 'tray', 'beam'][show.lines.slice(0, n).filter(l => !l.chorus).length % 3];
        };
        // Without words the cover comes up in the developer, and then the enlarger throws it, again and again in
        // another cropping.
        const REST = 10;
        const crops = [[0.5, 0.5, 1], [0.5, 0.42, 1.7], [0.38, 0.55, 1.5], [0.62, 0.5, 1.6]];

        return {
            before({ show, colors, line, common, T: targets, t, box, busy, boxOf }) {
                const { w, h } = targets.emit, wide = w / h, calm = common.uCalm > 0.5, time = common.uT, room = roomFor(w, h);
                red ??= shadowMap(1280);
                golden ??= shadowMap(1024);
                film ??= target(gl, 1600, 1000);
                thin ??= target(gl, 400, 250);
                restock(common);

                // Words stay a moment longer, or until the next ones when those come soon.
                const before = show.lines.findLast(l => l.to <= t), next = show.lines.find(l => l.from > t), hold = next && before && next.from - before.to < 2.8 ? next.from - before.to : 0.45, held = !line && before && !before.last && t - before.to < hold && boxOf(before);
                if (held) {
                    line = before;
                    box = held;
                    common = { ...common, uLine: box, uBox: [0, 0, box.w, box.h], uInk: [box.ink / 2, box.size], uN: Math.min(40, line.rows.flat().length) };
                    line.rows.flat().slice(0, 40).forEach((w, i) => common.uW.set([w.at + time - t, w.len, w.power, 0], i * 4));
                }
                if (box)
                    common = { ...common, uBox: [0, 0, box.w, box.h] };
                let since = line ? t - line.from : Math.max(t - (before ? before.to + (before.last ? 0 : hold) : 0), 0), id = line ?? before ?? show, place = line && placeOf(show, line, calm), wake = 1, crop = crops[0];
                if (!line) {
                    // A new picture every few seconds. After the last line the lamp comes back on slowly.
                    const left = (next?.from ?? Infinity) - t + since, turns = Math.max(1, Math.floor(left / REST)), turn = Math.min(Math.floor(since / REST), turns - 1);
                    wake = before?.last && !turn ? ease(clamp((since - 0.4) / 2)) : 1;
                    since -= turn * REST;
                    place = turn % 2 ? 'beam' : 'tray';
                    crop = crops[(turn >> 1) % crops.length];
                    id = `${show.seed} ${show.lines.indexOf(before)} ${turn}`;
                }
                const { list, view: shot, film: slides, trays = [], table: bench, things: some, beam: shafts } = places[place]({ show, line, box, common, wide, calm, t, time, since, id, colors, wake, crop, busy });
                // Get the next line's prints ready, a little in every frame.
                const how = next && (placeOf(show, next, calm));
                if ((how === 'pile' || how === 'line') && boxOf(next))
                    prepare(how, next, boxOf(next), wide, common, performance.now() + 1.5);
                const view = { ...shot, uShutter: 0.6, uShadow: { tex: red.tex }, uProjShadow: { tex: golden.tex }, uSlide: film }, more = { ...common, ...view, uRes: [w, h] };
                sheets.load(list);
                pass(gl, slide, film, { ...common, uPale: 0, uRes: [film.w, film.h], ...slides });
                if (some)
                    stuff.pack();
                const each = (from, draw) => trays.forEach(one => draw(seenFrom(from, one.at, one.lean, one.leanWas), one));
                const fast = film_.look(w, h, () => {
                    sheets.draw(view, 'moves');
                    if (some)
                        stuff.draw(view, 'moves');
                    each(view, v => {
                        bath.walls(v, [[0, 0, 0, 0]], 'moves');
                        bath.liquid(v, 'moves');
                    });
                    if (bench) {
                        apply(gl, tableMoves, view);
                        gl.drawArrays(gl.TRIANGLES, 0, 6);
                    }
                });
                const none = { ...view, uShadow: blank, uProjShadow: blank };
                for (const [map, from] of [[red, { ...none, uEye: view.uLampAt, uAhead: view.uLampAhead, uRight: view.uLampRight, uUp: view.uLampUp, uView: [view.uLampView, 1, 1] }], [golden, { ...none, uEye: view.uProjAt, uAhead: view.uProjAhead, uRight: view.uProjRight, uUp: view.uProjUp, uView: [1 / view.uProjIs[1], view.uProjIs[0] / view.uProjIs[1], 1] }]]) {
                    castShadows(map, from);
                    if (some)
                        stuff.draw(from, 'shadow');
                    each(from, v => bath.walls(v, [[0, 0, 0, 0]], 'shadow'));
                }
                if (trays.length)
                    bath.gather(seenFrom(view, trays[0].at, trays[0].lean));
                // what we see
                openSolid(gl, room);
                sheets.draw(more);
                if (some)
                    stuff.draw(more);
                each(more, (v, one) => {
                    bath.walls(v, [[0, 0, 0, 0]]);
                    bath.liquid({ ...v, ...one.own });
                });
                if (bench) {
                    apply(gl, table, more);
                    gl.drawArrays(gl.TRIANGLES, 0, 6);
                }
                closeSolid(gl, room);
                const beam = shafts && shaftFor(Math.round(w / 3), Math.round(h / 3));
                if (shafts) {
                    pass(gl, slide, thin, { ...common, uPale: 0, uRes: [thin.w, thin.h], ...slides });
                    pass(gl, shaft, beam, { ...common, ...view, ...fast, uSlide: thin, uRes: [beam.w, beam.h] });
                }
                dusty = shafts ? { ...common, ...view, uSlide: thin } : null;
                return { ...view, ...fast, uRoom: room, uRoomSoft: glass.blur(room, 0.03), uShaft: beam || blank, uShafts: shafts ? 1 : 0 };
            },
            over({ T: targets }) {
                if (!dusty)
                    return;
                gl.bindFramebuffer(gl.FRAMEBUFFER, targets.emit.fb);
                gl.viewport(0, 0, targets.emit.w, targets.emit.h);
                apply(gl, mote, dusty);
                gl.enable(gl.BLEND);
                gl.blendFunc(gl.ONE, gl.ONE);
                dust.draw(6, 0, dust.count);
                gl.disable(gl.BLEND);
            },
        };
    },
};
