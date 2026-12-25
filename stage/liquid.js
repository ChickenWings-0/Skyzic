// A tray of developer. The liquid is a real wave simulation: it sloshes when the tray is rocked, runs up against the
// walls and comes back. The picture lies underneath it and is seen through it.

import { HEAD } from './styles/common.js';
import { program, apply, pass, target, stamps, weave } from './gl.js';
import { EYE, LAMP, MOVES } from './paper.js';

// Half the tray's width and height inside, how high the liquid stands, how high the walls are.
export const TRAY = { w: 1.32, h: 0.99, level: 0.17, rim: 0.40, turn: 0.20 };
const N = 160, M = 120, RATE = 360, PULL = 62, LONG = TRAY.w * 2 / N;

const START = `#version 300 es
precision highp float; uniform vec4 uSeed; out vec4 o;
void main(){ vec2 q = gl_FragCoord.xy / vec2(${N}, ${M}); float a = 3.14159, h = .020 * cos(a * q.x) * sign(uSeed.x - .5) + .012 * cos(a * q.y) * (uSeed.y - .5);
  // smaller waves that already run about
  for (int i = 0; i < 9; i++){ float f = float(i); vec2 k = floor(1.5 + 9. * fract(vec2(f * .618 + uSeed.z, f * .755 + uSeed.w))); h += .055 / (4. + dot(k, k) * .30) * cos(a * k.x * q.x) * cos(a * k.y * q.y) * sign(fract(f * .37 + uSeed.x) - .5); }
  o = vec4(h, 0., 0., 1.); }`;
// Red is the height, green how fast it runs to the right, blue how fast it runs up.
const WAVES = `#version 300 es
precision highp float; uniform sampler2D uSrc; uniform vec2 uTilt; uniform vec4 uDrop; out vec4 o;
void main(){
  const ivec2 lim = ivec2(${N - 1}, ${M - 1}); const float dt = 1. / ${RATE}., k = dt * ${PULL}. / ${LONG}, w = dt * ${TRAY.level} / ${LONG}; ivec2 c = ivec2(gl_FragCoord.xy);
  vec4 s = texelFetch(uSrc, c, 0), l = texelFetch(uSrc, max(c - ivec2(1, 0), ivec2(0)), 0), r = texelFetch(uSrc, min(c + ivec2(1, 0), lim), 0), b = texelFetch(uSrc, max(c - ivec2(0, 1), ivec2(0)), 0), t = texelFetch(uSrc, min(c + ivec2(0, 1), lim), 0);
  float keep = 1. - .32 * dt, u = c.x == lim.x ? 0. : (s.g - k * (r.r - s.r) + dt * uTilt.x) * keep, ul = c.x == 0 ? 0. : (l.g - k * (s.r - l.r) + dt * uTilt.x) * keep, v = c.y == lim.y ? 0. : (s.b - k * (t.r - s.r) + dt * uTilt.y) * keep, vb = c.y == 0 ? 0. : (b.b - k * (s.r - b.r) + dt * uTilt.y) * keep;
  float h = s.r - w * (u - ul + v - vb) + .006 * (l.r + r.r + b.r + t.r - 4. * s.r); vec2 p = (gl_FragCoord.xy / vec2(${N}, ${M}) * 2. - 1.) * vec2(${TRAY.w}, ${TRAY.h}); float q = dot(p - uDrop.xy, p - uDrop.xy) / (uDrop.w * uDrop.w + 1e-6);
  o = vec4(h - uDrop.z * (1. - q) * exp(-q), u, v, 1.);
}`;
const SLOPES = `#version 300 es
precision highp float; uniform sampler2D uSrc; out vec4 o;
float h(ivec2 c){ return texelFetch(uSrc, clamp(c, ivec2(0), ivec2(${N - 1}, ${M - 1})), 0).r; }
void main(){ ivec2 c = ivec2(gl_FragCoord.xy); o = vec4((h(c + ivec2(1, 0)) - h(c - ivec2(1, 0))) / ${2 * LONG}, (h(c + ivec2(0, 1)) - h(c - ivec2(0, 1))) / ${2 * LONG}, h(c), 1.); }`;

// Smooth between the points of the simulation, so highlights don't show its grid.
const SMOOTH = `
uniform sampler2D uShape;
vec4 shape(vec2 p){
  vec2 q = (p / vec2(${TRAY.w}, ${TRAY.h}) * .5 + .5) * vec2(${N}, ${M}) - .5, i = floor(q), f = q - i; vec4 a, b; vec2 w0 = (1. - f) * (1. - f) * (1. - f) / 6., w1 = (4. - 6. * f * f + 3. * f * f * f) / 6., w3 = f * f * f / 6., w2 = 1. - w0 - w1 - w3, g0 = w0 + w1, g1 = w2 + w3, h0 = (i - .5 + w1 / g0) / vec2(${N}, ${M}), h1 = (i + 1.5 + w3 / g1) / vec2(${N}, ${M});
  return g0.y * (g0.x * textureLod(uShape, vec2(h0.x, h0.y), 0.) + g1.x * textureLod(uShape, vec2(h1.x, h0.y), 0.)) + g1.y * (g0.x * textureLod(uShape, vec2(h0.x, h1.y), 0.) + g1.x * textureLod(uShape, vec2(h1.x, h1.y), 0.));
}
`;

// Light bent by the waves gathers in bright lines on whatever lies below.
const BENT = `#version 300 es
precision highp float; precision highp int; uniform vec4 uMesh; uniform vec3 uLampAt; out vec2 vOld, vNew; ${SMOOTH}
void main(){
  int w = int(uMesh.x + .5); vec2 uv = vec2(gl_VertexID % (w + 1), gl_VertexID / (w + 1)) / uMesh.xy, p = (uv * 2. - 1.) * vec2(${TRAY.w}, ${TRAY.h}); vec4 s = shape(p); vec3 l = normalize(vec3(p, ${TRAY.level}) - uLampAt), flat_ = refract(l, vec3(0, 0, 1), .746), now = refract(l, normalize(vec3(-s.xy * 2.2, 1.)), .746); float deep = ${TRAY.level} - .03 + s.z;
  vOld = p; vNew = p + (now.xy / -now.z - flat_.xy / -flat_.z) * deep * 2.6; gl_Position = vec4(vNew / vec2(${TRAY.w}, ${TRAY.h}), 0., 1.);
}`;
const BRIGHT = `#version 300 es
precision highp float; in vec2 vOld, vNew; out vec4 o;
void main(){ float a = length(dFdx(vOld)) * length(dFdy(vOld)), b = length(dFdx(vNew)) * length(dFdy(vNew)); o = vec4(min(a / max(b, 1e-9), 6.), 0., 0., 1.); }`;

const WATER = `#version 300 es
precision highp float; precision highp int; uniform vec4 uMesh; ${EYE}${SMOOTH}
out vec3 vAt; out vec4 vNow, vThen;
void main(){ int w = int(uMesh.x + .5); vec2 uv = vec2(gl_VertexID % (w + 1), gl_VertexID / (w + 1)) / uMesh.xy, p = (uv * 2. - 1.) * (vec2(${TRAY.w}, ${TRAY.h}) + .03); vAt = vec3(p, ${TRAY.level} + shape(clamp(p, -vec2(${TRAY.w}, ${TRAY.h}), vec2(${TRAY.w}, ${TRAY.h}))).z); vNow = gl_Position = put(vAt); vThen = was(vAt); }`;

const SEEN = `${HEAD}
in vec3 vAt; ${EYE}${LAMP.replace('uniform vec3 uAccent, uKey;', '')}${SMOOTH}
uniform sampler2D uBright; uniform vec3 uTones;
uniform vec4 uSheet;  // the paper in the tray: half its width and height, how much bigger the words are on it, how much the photo shows
uniform vec4 uLies;   // where it lies, how it's turned, how black the light has made it
uniform vec4 uPhoto;  // the part of the cover on it: middle and zoom, and how long it has been in there
float shot(vec2 uv, float soft){ uv.y = 1. - uv.y; float l = pow(dot(textureLod(uArt, clamp(uv, .002, .998), soft).rgb, vec3(.36, .50, .14)), .4545); l = pow(clamp((l - uTones.x) / (uTones.y - uTones.x), 0., 1.), uTones.z); return mix(l, l * l * (3. - 2. * l), .7); }
float rect(vec2 q, vec2 h, float r){ vec2 e = abs(q) - h + r; return length(max(e, 0.)) + min(max(e.x, e.y), 0.) - r; }
// A picture comes up out of nothing: the darkest parts first, a little later here than there.
float comes(float t, float late, float dark){ float x = max(t - late * .30 - (1. - dark) * .55, 0.) * 2.6; return dark * (1. - exp(-x * (1. + x * .9))); }
void main(){
  vec4 s = shape(vAt.xy); vec3 way = normalize(vAt - uEye), n = normalize(vec3(-s.xy, 1.)), in_ = refract(way, n, .746);
  // down through the liquid, to the paper or the floor of the tray
  float lift = .035; vec2 q = vAt.xy; float z = .035; for (int i = 0; i < 2; i++){ float d = (vAt.z - z) / max(-in_.z, .15); q = vAt.xy + in_.xy * d; z = .035 + .45 * shape(clamp(q, -vec2(${TRAY.w}, ${TRAY.h}), vec2(${TRAY.w}, ${TRAY.h}))).z; }
  float c = cos(uLies.z), sn = sin(uLies.z); vec2 p = q - uLies.xy; p = vec2(p.x * c + p.y * sn, -p.x * sn + p.y * c); float e = rect(p, uSheet.xy, .012), aa = fwidth(e) + 1e-5, on = smoothstep(aa, -aa, e);
  vec3 at = vec3(q, z); float sees = seesLamp(vec3(q, ${TRAY.level}), vec3(0, 0, 1)), bright = texture(uBright, clamp(q / vec2(${TRAY.w}, ${TRAY.h}) * .5 + .5, .004, .996)).r, light = falls(at, vec3(0, 0, 1)) * sees * mix(1., bright, .85);
  vec3 gone = exp(-(vAt.z - z) * vec3(.6, 1.6, 2.6));
  // the floor: dark plastic with ribs, and the paper's shadow on it
  float rib = abs(fract(q.x * 7.) - .5) * 2.; rib = smoothstep(.55, .9, rib) - .5 * smoothstep(.3, .5, rib) * smoothstep(.6, .5, rib); vec2 off = (uLampAt.xy - q) / max(uLampAt.z, .3) * .03; vec2 sp = p + off; float under = 1. - .75 * smoothstep(.035, -.03, rect(sp, uSheet.xy, .03));
  float wall = smoothstep(0., .10, max(abs(q.x) - ${TRAY.w - 0.10}, abs(q.y) - ${TRAY.h - 0.10})), body = (.085 + .05 * rib) * (1. - .6 * wall) * under, black = 0.;
  if (on > 0.){
    float grain = hash(floor(p * 420.)) - .5, late = fbm3(p * 3.1 + uDice.xy * 9.), l = shot(uPhoto.xy + p / max(uSheet.x, uSheet.y) * .5 / uPhoto.z, 1.5), edge = rect(p, uSheet.xy - .055, .008) + .0018 * (noise(p * 60.) - .5), inner = smoothstep(.004, -.004, edge);
    black = comes(uPhoto.w, late, (1. - l) * uSheet.w) * inner; float rim = smoothstep(.004, 0., abs(edge) - .0028) * .85; black = max(black, comes(uPhoto.w, late, rim * step(.01, uSheet.w)));
    if (uN > 0){ vec2 k = p / uSheet.z; Ink i = ink(k); float word_ = smoothstep(.0022, -.0022, (i.d + (noise(k * 160.) - .5) * .0009) * uSheet.z), came = comes((i.age + .13) * 1.6 - i.u * min(i.len, .7) * .9, late * .4, 1.); black = max(black * (1. - .75 * word_ * came), word_ * came * (.93 + .07 * (1. - l))); }
    black = max(black, smoothstep(0., .45, uLies.w * 1.45 - late * .45)); black += grain * .09 * black * (1.2 - black);
  }
  float paper = mix(.90, .018, pow(clamp(black, 0., 1.), .85)), stuff = mix(body, paper, on), l = stuff * (light + uLampIs.w * .8);
  vec3 col = safe(l) * mix(vec3(1), gone, .5) + gold(at, vec3(0, 0, 1), 0.) * stuff * gone * mix(1., bright, .7);
  // on top: the lamp's reflection, broken by the waves
  float f = .02 + .98 * pow(1. - max(dot(n, -way), 0.), 5.); vec3 r = reflect(way, n); r.z = abs(r.z); float shine = shines(vAt, r, .012); col = col * (1. - f) + safe(f * (shine * uLampIs.z * 9. + uLampIs.w * 1.5));
  // and the enlarger's lens, a small golden light further back
  vec3 g = uProjAt - vAt; float away = length((r * (g.z / max(r.z, .05)) - g).xy); col += uKey * uKey * f * uProjIs.z * (smoothstep(.17, .10, away) * 3. + .10 * exp(-away * 1.6)); col += safe(haze(uEye, way, distance(vAt, uEye)));
  o = vec4(col, smear(mix(at, vAt, .3)));
}`;

// The tray itself: a wall with a lip, all the way round.
const WALL = `#version 300 es
precision highp float; precision highp int; layout(location = 0) in vec4 aPlace; uniform vec4 uMesh; ${EYE}
out vec3 vAt, vTurn; out float vIn; out vec4 vNow, vThen;
// one step round a rectangle with round corners: where it is, and which way is out
vec4 round_(float t, vec2 h, float r){
  vec2 s = h - r; float a = 1.5708 * r, all = 4. * (s.x + s.y) + 4. * a, d = fract(t) * all; vec2 k = vec2(1.), g; float sx = 2. * s.x, sy = 2. * s.y;
  if (d < sy) return vec4(h.x, -s.y + d, 1., 0.); d -= sy; if (d < a){ float w = d / r; g = vec2(cos(w), sin(w)); return vec4(s + g * r, g); } d -= a;
  if (d < sx) return vec4(s.x - d, h.y, 0., 1.); d -= sx; if (d < a){ float w = d / r + 1.5708; g = vec2(cos(w), sin(w)); return vec4(vec2(-s.x, s.y) + g * r, g); } d -= a;
  if (d < sy) return vec4(-h.x, s.y - d, -1., 0.); d -= sy; if (d < a){ float w = d / r + 3.14159; g = vec2(cos(w), sin(w)); return vec4(-s + g * r, g); } d -= a;
  if (d < sx) return vec4(-s.x + d, -h.y, 0., -1.); d -= sx; float w = d / r + 4.71239; g = vec2(cos(w), sin(w)); return vec4(vec2(s.x, -s.y) + g * r, g);
}
void main(){
  int w = int(uMesh.x + .5); float u = float(gl_VertexID % (w + 1)) / uMesh.x; int k = gl_VertexID / (w + 1); vec4 e = round_(u, vec2(${TRAY.w}, ${TRAY.h}), ${TRAY.turn});
  // the wall's outline: up the inside, over the lip, down the outside. Out, up, and which way it faces
  const vec4 line_[13] = vec4[13](vec4(-.07, .02, -.3, 1.), vec4(-.02, .035, -.75, .65), vec4(0., .09, -.97, .22), vec4(.045, .30, -.97, .22), vec4(.060, .365, -.92, .40), vec4(.080, .393, -.45, .90), vec4(.110, .400, 0., 1.), vec4(.150, .398, .15, .98), vec4(.176, .386, .72, .70), vec4(.184, .362, 1., 0.), vec4(.178, .335, .8, -.6), vec4(.12, .328, .3, -.9), vec4(.05, .0, .98, -.15));
  vec4 q = line_[k]; vec3 p = vec3(e.xy + e.zw * q.x, q.y), t = vec3(e.zw * q.z, q.w); float c = cos(aPlace.z), s = sin(aPlace.z); mat2 m = mat2(c, s, -s, c);
  vAt = vec3(m * p.xy + aPlace.xy, p.z); vTurn = vec3(m * t.xy, t.z); vIn = k < 6 ? 1. : 0.; vNow = gl_Position = put(vAt); vThen = was(vAt);
}`;
const PLASTIC = `#version 300 es
precision highp float; in vec3 vAt, vTurn; in float vIn; out vec4 o; uniform vec2 uRes; ${EYE}${LAMP}
void main(){
  vec3 n = normalize(vTurn), way = normalize(vAt - uEye); float sees = seesLamp(vAt, n), light = falls(vAt, n) * sees, f = .045 + .955 * pow(1. - max(dot(n, -way), 0.), 5.), wet = vIn * smoothstep(.30, .22, vAt.z);
  float l = .10 * (light + uLampIs.w * (.5 + .5 * n.z)) * (1. - .4 * wet) + f * (shines(vAt, reflect(way, n), mix(.16, .04, wet)) * uLampIs.z * 7. * mix(.2, 1., sees) + uLampIs.w * .7);
  o = vec4(safe(l + haze(uEye, way, distance(vAt, uEye))) + gold(vAt, n, 0.) * .10, smear(vAt));
}`;
const DARK = `#version 300 es
precision highp float; in vec3 vAt; out vec4 o; ${EYE}
void main(){ o = vec4(dot(vAt - uEye, uAhead), 0., 0., 1.); }`;

export function tray(gl) {
    const start = program(gl, START, 'still water'), waves = program(gl, WAVES, 'waves'), slopes = program(gl, SLOPES, 'slopes'), bright = program(gl, BRIGHT, 'bent light', BENT), seen = program(gl, SEEN, 'developer', WATER), wall = program(gl, PLASTIC, 'tray', WALL), dark = program(gl, DARK, 'tray shadow', WALL), wallMoves = program(gl, MOVES, 'tray moves', WALL), waterMoves = program(gl, MOVES, 'water moves', WATER);
    const across = [120, 90], round = [220, 12], rays = [200, 150], net = stamps(gl, new Float32Array(4), 1, weave(gl, ...across)), rim = stamps(gl, new Float32Array(4), 1, weave(gl, ...round)), beam = stamps(gl, new Float32Array(4), 1, weave(gl, ...rays));
    const pool = () => {
        const t = target(gl, N, M), tex = gl.createTexture();
        gl.deleteTexture(t.tex);
        gl.bindTexture(gl.TEXTURE_2D, tex);
        gl.texStorage2D(gl.TEXTURE_2D, 1, gl.RGBA32F, N, M);
        for (const [k, v] of [[gl.TEXTURE_MIN_FILTER, gl.NEAREST], [gl.TEXTURE_MAG_FILTER, gl.NEAREST], [gl.TEXTURE_WRAP_S, gl.CLAMP_TO_EDGE], [gl.TEXTURE_WRAP_T, gl.CLAMP_TO_EDGE]])
            gl.texParameteri(gl.TEXTURE_2D, k, v);
        gl.bindFramebuffer(gl.FRAMEBUFFER, t.fb);
        gl.framebufferTexture2D(gl.FRAMEBUFFER, gl.COLOR_ATTACHMENT0, gl.TEXTURE_2D, tex, 0);
        return { ...t, tex };
    };
    let a = pool(), b = pool(), key = null, done = 0, spots = 0;
    const shape = target(gl, N, M), light = target(gl, 480, 360);
    return {
        // Bring the liquid to "time" seconds after it was poured. tilt(s): how the tray leans then. drops: [[when, x, y, strength]]
        run(id, seed, time, tilt, drops) {
            const want = Math.max(1, Math.min(Math.floor(time * RATE), RATE * 14));
            if (id !== key || want < done) {
                key = id;
                done = 0;
                pass(gl, start, a, { uSeed: seed });
            }
            if (done < want) {
                gl.useProgram(waves.p);
                gl.viewport(0, 0, N, M);
                gl.activeTexture(gl.TEXTURE0);
                gl.uniform1i(waves.loc.uSrc, 0);
                for (; done < want; done++) {
                    const s = done / RATE, [x, y] = tilt(s), drop = drops.find(d => s >= d[0] && s < d[0] + 0.03);
                    gl.bindFramebuffer(gl.FRAMEBUFFER, b.fb);
                    gl.bindTexture(gl.TEXTURE_2D, a.tex);
                    gl.uniform2f(waves.loc.uTilt, x * PULL, y * PULL);
                    gl.uniform4f(waves.loc.uDrop, drop?.[1] ?? 0, drop?.[2] ?? 0, (drop?.[3] ?? 0) / (0.03 * RATE), 0.075);
                    gl.drawArrays(gl.TRIANGLES, 0, 3);
                    [a, b] = [b, a];
                }
            }
            pass(gl, slopes, shape, { uSrc: a });
        },
        // Where the lamp's light gathers after the waves have bent it.
        gather(uniforms) {
            gl.bindFramebuffer(gl.FRAMEBUFFER, light.fb);
            gl.viewport(0, 0, light.w, light.h);
            gl.clearColor(0, 0, 0, 1);
            gl.clear(gl.COLOR_BUFFER_BIT);
            gl.enable(gl.BLEND);
            gl.blendFunc(gl.ONE, gl.ONE);
            apply(gl, bright, { uShape: shape, uLampAt: uniforms.uLampAt, uMesh: [...rays, 0, 0] });
            beam.draw(0, 0, 1);
            gl.disable(gl.BLEND);
        },
        // kind: paper, shadow or moves, like the sheets. trays: [[x, y, turned, 0]]
        walls(uniforms, trays, kind = 'paper') {
            rim.update(Float32Array.from(trays.flat()));
            apply(gl, { paper: wall, shadow: dark, moves: wallMoves }[kind], { ...uniforms, uMesh: [...round, 0, 0] });
            rim.draw(0, 0, trays.length);
        },
        liquid(uniforms, kind = 'paper') {
            apply(gl, kind === 'moves' ? waterMoves : seen, { ...uniforms, uShape: shape, uBright: light, uMesh: [...across, 0, 0] });
            net.draw(0, 0, 1);
        },
    };
}
