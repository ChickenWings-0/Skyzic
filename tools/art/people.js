// The people in Encore's crowd. Each one is modeled in 3D from simple shapes and stored as a cut-out: which way every
// spot faces, how much light it lets through, and its outline. That way the show can light them from any side.
// people.mjs runs this.

const CELL_W = 256, CELL_H = 384, ACROSS = 8, SMOOTH = 5;
const FRAG = `#version 300 es
precision highp float;
precision highp int;
uniform vec2 uCell, uJit, uView, uFoot;   // view: how many metres the cell covers. foot: its lower left corner
uniform int uWhat, uHair, uCloth, uProp;
uniform float uWide, uSeed;
uniform vec3 uElbow, uWrist, uAcross, uAlong, uOut;
uniform float uCurl[5], uSpread[5];
out vec4 o;
float h1(float n){ return fract(sin(n * 91.345 + uSeed) * 47453.5453); }
float h3(vec3 p){ return fract(sin(dot(p, vec3(127.1, 311.7, 74.7))) * 43758.5453); }
float noise(vec3 p){ vec3 i = floor(p), f = fract(p); f = f*f*(3.-2.*f); float s = 0.;
  for (int k = 0; k < 8; k++){ vec3 g = vec3(k & 1, (k >> 1) & 1, k >> 2), w = mix(1. - f, f, g); s += w.x * w.y * w.z * h3(i + g); } return s; }
float blend(float a, float b, float k){ float h = max(k - abs(a - b), 0.) / k; return min(a, b) - h * h * k * .25; }
float ball(vec3 p, vec3 r){ float k = length(p / r); return k * (k - 1.) / max(length(p / (r * r)), 1e-4); }
float limb(vec3 p, vec3 a, vec3 b, float ra, float rb){ vec3 q = p - a, d = b - a; float h = clamp(dot(q, d) / dot(d, d), 0., 1.); return length(q - d * h) - mix(ra, rb, h); }
float slab(vec3 p, vec3 b, float r){ vec3 q = abs(p) - b + r; return length(max(q, 0.)) + min(max(q.x, max(q.y, q.z)), 0.) - r; }
mat2 spin(float a){ float c = cos(a), s = sin(a); return mat2(c, s, -s, c); }

// what a spot is made of: 0 skin, 1 cloth, 2 hair, 3 hard things
float mat;
void add(inout float d, float e, float m){ if (e < d){ d = e; mat = m; } }

// A hand with real fingers. p: across the palm (thumb side is +), along the fingers, out of the back.
float hand(vec3 p){
  float d = slab(p - vec3(0, .050, 0), vec3(.041, .050, .0135), .013);
  d = blend(d, limb(p, vec3(0, -.01, 0), vec3(0, .03, 0), .026, .024), .03);
  const float LONG[4] = float[4](.070, .083, .088, .080);
  for (int i = 0; i < 4; i++){
    float x = -.0315 + float(i) * .0205; vec3 a = vec3(x, .094 + .006 * sin(float(i) * 1.1 + .4), 0); vec3 dir = vec3(sin(uSpread[i]), cos(uSpread[i]), 0); float c = 0., L = LONG[i];
    for (int s = 0; s < 3; s++){
      c += uCurl[i] * (s == 0 ? .75 : s == 1 ? 1.05 : .7); float l = L * (s == 0 ? .46 : s == 1 ? .30 : .24);
      vec3 b = a + (dir * cos(c) + vec3(0, 0, -1) * sin(c)) * l; float r = .0098 - .0009 * float(s) - (i == 0 ? .0012 : 0.);
      d = blend(d, limb(p, a, b, r, r - .0008), .006); a = b;
    }
  }
  float k = uCurl[4]; vec3 a = vec3(.030, .018, -.004), b = mix(vec3(.068, .056, -.006), vec3(.044, .062, -.030), k), e = mix(vec3(.088, .092, -.008), vec3(.008, .078, -.038), k);
  d = blend(d, limb(p, a, b, .0165, .0112), .014); return blend(d, limb(p, b, e, .0108, .0088), .006);
}
float arm(vec3 p){
  float d = 9.; mat = 0.;
  float bare = limb(p, vec3(0), uElbow, .050, .039); vec3 up = normalize(uElbow);
  bare = blend(bare, ball(p - uElbow * .45 - vec3(0, 0, .012), vec3(.047, .10, .047)), .04);
  vec3 low = uWrist - uElbow; float fore = blend(limb(p, uElbow, uWrist, .037, .0245), ball(p - uElbow - low * .28, vec3(.043, .085, .042)), .05);
  add(d, blend(bare, fore, .03), 0.);
  vec3 q = p - uWrist; add(d, blend(d, hand(vec3(dot(q, uAcross), dot(q, uAlong), dot(q, uOut))), .012), 0.);
  // a sleeve with an open end, or a long one
  float t = dot(p, up); float fold = .0022 * sin(t * 70. + noise(p * 14.) * 6.) + .008 * (noise(p * vec3(11., 15., 11.)) - .5);
  if (uCloth == 1 || uCloth == 2){ float s = limb(p, vec3(0, -.02, 0), uElbow * .50, .060, .070) + fold; add(d, max(s, t - length(uElbow) * .52), 1.); }
  if (uCloth == 3){ add(d, limb(p, vec3(0, -.02, 0), uElbow, .066, .056) + fold, 1.); add(d, blend(d, limb(p, uElbow, uWrist - low * .06, .055, .040) + fold * .8, .02), 1.); }
  // things people hold up
  vec3 k = vec3(dot(q, uAcross), dot(q, uAlong), dot(q, uOut));
  if (uProp == 1) add(d, slab(k - vec3(.004, .112, -.022), vec3(.0385, .078, .0045), .004), 3.);
  if (uProp == 2) add(d, slab(k - vec3(.004, .100, -.022), vec3(.080, .040, .0045), .004), 3.);
  if (uProp == 3){ float r = .036 + .06 * (k.y - .06); add(d, max(length(k.xz - vec2(.0, -.045)) - r, abs(k.y - .075) - .062), 3.); }
  // a stack of bands round the wrist
  if (uSeed > .6 && uCloth != 3) add(d, max(abs(length(q - low * -.02 - normalize(low) * dot(q, normalize(low))) - .0265) - .0025, abs(dot(q, normalize(low)) + .035) - .008), 3.);
  return d;
}
float body(vec3 p){
  float w = uWide, d = 9.; mat = 1.; vec3 m = vec3(abs(p.x), p.yz);
  float t = blend(ball(p - vec3(0, 1.30, 0), vec3(w * .90, .25, .120)), ball(p - vec3(0, 1.05, .005), vec3(w * .80, .24, .108)), .10);
  t = blend(t, ball(p - vec3(0, .86, 0), vec3(w * .96, .20, .125)), .12);
  t = blend(t, limb(m, vec3(w * .92, 1.425, -.004), vec3(.045, 1.515, 0), .058, .040), .07);
  // arms hanging down
  t = blend(t, limb(m, vec3(w * .98, 1.415, 0), vec3(w + .055, 1.12, .02), .056, .046), .05);
  float fold = .012 * (noise(p * vec3(9., 5., 9.) + uSeed * 9.) - .5) + .008 * (noise(p * vec3(21., 9., 21.)) - .5);
  if (uCloth == 0){ add(d, t, 0.); float top = max(t - .006, p.y - 1.40 + .5 * smoothstep(.07, .15, m.x) * .3); top = max(top, -(m.x - .13 + (p.y - 1.33) * .1) < 0. ? p.y - 1.33 : top); add(d, top, 1.); }
  else add(d, t - (uCloth == 1 ? .010 : .020) + fold, 1.);
  // neck, head, ears
  float skull = blend(ball(p - vec3(0, 1.700, .006), vec3(.0735, .095, .092)), ball(p - vec3(0, 1.640, .034), vec3(.056, .056, .062)), .05);
  float neck = limb(p, vec3(0, 1.45, -.004), vec3(0, 1.61, .010), .060, .050);
  add(d, blend(skull, neck, .035), 0.);
  add(d, ball(m - vec3(.077, 1.672, .012), vec3(.009, .029, .019)), 0.);
  if (uCloth == 1 || uCloth == 2) add(d, max(abs(length((p.xz - vec2(0, .004)) * vec2(1., 1.1)) - .066) - .006, abs(p.y - 1.495 - p.z * .25) - .014), 1.);
  vec3 h = p - vec3(0, 1.705, .0); float strands = noise(vec3(p.x * 130., p.y * 14., p.z * 130.)), curl = noise(p * 44.) * .6 + noise(p * 95.) * .4;
  if (uHair == 0) add(d, max(ball(h - vec3(0, .012, -.006), vec3(.080, .098, .098)) - .006 * curl, 1.655 - p.y - .35 * max(-p.z, 0.)), 2.);
  if (uHair == 1 || uHair == 9){
    float cap = ball(h - vec3(0, .006, -.010), vec3(.090, .106, .108)), fall = limb(vec3(p.x * .74, p.yz), vec3(0, 1.68, -.030), vec3(0, uHair == 1 ? 1.26 : 1.47, -.075), .074, uHair == 1 ? .050 : .070);
    add(d, blend(cap, fall, .04) - .012 * strands - .006 * curl, 2.);
  }
  if (uHair == 2){ add(d, ball(h - vec3(0, .008, -.006), vec3(.079, .097, .098)) - .003 * strands, 2.); add(d, length(p - vec3(.0, 1.812, -.045)) - .045 - .012 * curl, 2.); }
  if (uHair == 3){ add(d, ball(h - vec3(0, .008, -.006), vec3(.079, .097, .098)) - .003 * strands, 2.); add(d, blend(length(p - vec3(0, 1.745, -.115)) - .024, limb(p, vec3(0, 1.745, -.12), vec3(.035, 1.45, -.12), .032, .014) - .012 * strands, .03), 2.); }
  if (uHair == 4) add(d, length((h - vec3(0, .040, -.015)) * vec3(1., 1.04, 1.)) - .150 - .030 * curl, 2.);
  if (uHair == 5){ add(d, max(ball(h - vec3(0, .016, -.002), vec3(.086, .098, .102)), 1.685 - p.y), 1.); { vec3 k = p - vec3(0, 1.682, -.098); k.yz = spin(-.75) * k.yz; add(d, max(slab(k - vec3(0, 0, -.045), vec3(.064, .005, .058), .005), length(k.xz) - .098), 1.); } add(d, max(ball(h - vec3(0, -.02, -.02), vec3(.077, .07, .085)), 1.63 - p.y), 2.); }
  if (uHair == 6){ float hood = blend(ball(p - vec3(0, 1.690, -.012), vec3(.112, .142, .128)), ball(p - vec3(0, 1.55, -.02), vec3(.135, .10, .115)), .10); add(d, hood + fold * .9, 1.); }
  if (uHair == 7){ float r = length(p.xz * vec2(1., .94)); add(d, max(r - .088 - .14 * (1.80 - p.y), abs(p.y - 1.768) - .040) - .010, 1.); add(d, max(abs(p.y - 1.742 + (r - .09) * .85) - .006, max(r - .152, .07 - r)), 1.); add(d, limb(vec3(p.x * .8, p.yz), vec3(0, 1.66, -.03), vec3(0, 1.56, -.05), .064, .052) - .010 * strands, 2.); }
  if (uHair == 8) for (int i = 0; i < 26; i++){ float a = float(i) * 2.39996, r = .030 + .052 * sqrt(fract(float(i) * .618)); vec3 s = vec3(cos(a) * r, 1.775 - r * .5, sin(a) * r - .012), e = s + vec3(cos(a) * (.038 + .03 * h1(float(i))), -.15 - .13 * h1(float(i) + 3.), min(sin(a), .2) * .10 - .03);
      vec3 mid = (s + e) * .5 + vec3(cos(a), .3, sin(a)) * .030; add(d, limb(p, s, mid, .012, .0115) - .002 * curl, 2.); add(d, limb(p, mid, e, .0115, .009) - .002 * curl, 2.); }
  if (uHair == 8) add(d, ball(h - vec3(0, .008, -.004), vec3(.079, .096, .097)), 2.);
  if (uHair == 10){ add(d, max(ball(h - vec3(0, .022, -.004), vec3(.089, .112, .104)), 1.690 - p.y) - .002 * sin(atan(p.z, p.x) * 60.), 1.); add(d, max(abs(ball(h - vec3(0, .02, -.004), vec3(.094, .112, .108))) - .004, abs(p.y - 1.705) - .020), 1.); }
  if (uHair == 11) add(d, max(ball(h - vec3(0, .008, -.004), vec3(.077, .096, .096)), 1.650 - p.y - .35 * max(-p.z, 0.)), 2.);
  if (uCloth == 3){ float hood = ball(p - vec3(0, 1.475, -.075), vec3(.125, .070, .075)); if (uHair != 6) add(d, blend(d, hood + fold, .03), 1.); }
  return d;
}
float scene(vec3 p){ return uWhat == 0 ? body(p) : arm(p); }
void main(){
  vec2 q = uFoot + (gl_FragCoord.xy - uCell + uJit) / vec2(${CELL_W}., ${CELL_H}.) * uView;
  vec3 p = vec3(q, -.45); float t = 0., d = 1.; bool hit = false;
  for (int i = 0; i < 160; i++){ d = scene(p + vec3(0, 0, t)); if (d < .0006){ hit = true; break; } t += d * .62; if (t > .9) break; }
  if (!hit){ o = vec4(0); return; }
  p.z += t; scene(p); float m = mat; vec2 e = vec2(m == 2. ? .016 : .0014, 0);
  vec3 n = normalize(vec3(scene(p + e.xyy) - scene(p - e.xyy), scene(p + e.yxy) - scene(p - e.yxy), scene(p + e.yyx) - scene(p - e.yyx)));
  // hair and thin cloth glow when light comes from behind
  float thin = m == 2. ? .75 : m == 1. ? .30 : m == 0. ? .12 : 0.;
  if (m == 3. && uWhat == 1 && (uProp == 1 || uProp == 2) && n.z < -.9) thin = 1.;
  o = vec4(n.xy * .5 + .5, thin, 1.);
}`;
const VERT = `#version 300 es
void main(){ vec2 p = vec2((gl_VertexID << 1) & 2, gl_VertexID & 2); gl_Position = vec4(p * 2. - 1., 0., 1.); }`;

const norm = v => v.map(x => x / Math.hypot(...v)), cross = (a, b) => [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
const open = [0.10, 0.06, 0.05, 0.08, 0], fist = [1.55, 1.55, 1.55, 1.5, 1], none = [-0.02, 0, 0.01, 0.03, 0], fan = [-0.34, -0.10, 0.10, 0.30, 0];
export const PEOPLE = [
    { hair: 0, cloth: 1, wide: 0.205 }, { hair: 1, cloth: 0, wide: 0.170 }, { hair: 2, cloth: 1, wide: 0.172 }, { hair: 3, cloth: 0, wide: 0.168 },
    { hair: 4, cloth: 2, wide: 0.195 }, { hair: 5, cloth: 2, wide: 0.208 }, { hair: 6, cloth: 3, wide: 0.205 }, { hair: 7, cloth: 1, wide: 0.182 },
    { hair: 8, cloth: 2, wide: 0.200 }, { hair: 9, cloth: 1, wide: 0.176 }, { hair: 10, cloth: 3, wide: 0.204 }, { hair: 11, cloth: 1, wide: 0.216 },
];
// elbow, wrist, which way the fingers point, how far the palm turns away from us
export const ARMS = [
    { elbow: [0.06, 0.275, 0.03], wrist: [0.045, 0.530, 0.02], along: [-0.05, 1, 0], turn: 0.3, curl: fist, spread: none, cloth: 1 },
    { elbow: [0.05, 0.280, 0.02], wrist: [0.085, 0.535, 0.04], along: [0.10, 1, 0.10], turn: 0.1, curl: open, spread: fan, cloth: 0 },
    { elbow: [0.085, 0.265, 0.03], wrist: [0.050, 0.515, 0.05], along: [-0.08, 1, 0.15], turn: 0.2, curl: [1.5, 1.5, 1.5, 0.04, 1], spread: none, cloth: 1 },
    { elbow: [0.070, 0.270, 0.02], wrist: [0.030, 0.525, 0.02], along: [-0.12, 1, 0], turn: 0, curl: [0.05, 1.5, 1.5, 0.05, 1], spread: [-0.25, 0, 0, 0.18, 0], cloth: 3 },
    { elbow: [0.160, 0.215, 0.05], wrist: [0.060, 0.440, 0.08], along: [-0.22, 1, 0.12], turn: 0.4, curl: [0.25, 0.22, 0.2, 0.25, 0.3], spread: [-0.12, -0.04, 0.04, 0.12, 0], cloth: 2 },
    { elbow: [0.150, 0.225, 0.04], wrist: [0.075, 0.455, 0.06], along: [-0.15, 1, 0.05], turn: 0.5, curl: fist, spread: none, cloth: 3 },
    { elbow: [0.045, 0.282, 0.02], wrist: [0.075, 0.540, 0.03], along: [0.55, 0.85, 0.15], turn: 0.5, curl: [0.32, 0.28, 0.25, 0.3, 0.1], spread: [-0.1, -0.03, 0.04, 0.12, 0], cloth: 0 },
    { elbow: [0.100, 0.255, 0.02], wrist: [0.040, 0.500, 0.03], along: [-0.10, 1, 0.05], turn: 0.05, curl: [1.5, 1.5, 0.05, 0.05, 1], spread: [0, 0, -0.16, 0.14, 0], cloth: 1 },
    { elbow: [0.150, 0.190, 0.10], wrist: [0.055, 0.400, 0.18], along: [-0.05, 1, 0], turn: 3.05, curl: [0.95, 0.95, 0.95, 0.9, 0.55], spread: none, cloth: 1, prop: 1 },
    { elbow: [0.060, 0.270, 0.06], wrist: [0.045, 0.515, 0.10], along: [0.02, 1, 0], turn: 3.05, curl: [0.95, 0.95, 0.95, 0.9, 0.55], spread: none, cloth: 3, prop: 1 },
    { elbow: [0.120, 0.230, 0.08], wrist: [0.050, 0.455, 0.14], along: [0.04, 1, 0], turn: 3.05, curl: [0.9, 0.9, 0.9, 0.85, 0.5], spread: none, cloth: 0, prop: 2 },
    { elbow: [0.090, 0.260, 0.04], wrist: [0.040, 0.505, 0.06], along: [-0.04, 1, 0], turn: 0.2, curl: [0.8, 0.8, 0.8, 0.75, 0.6], spread: none, cloth: 2, prop: 3 },
    { elbow: [0.030, 0.285, 0.00], wrist: [0.020, 0.545, 0.00], along: [0.02, 1, 0.05], turn: 0, curl: [0.18, 0.1, 0.08, 0.12, 0], spread: [-0.2, -0.05, 0.06, 0.2, 0], cloth: 1 },
    { elbow: [0.075, 0.270, 0.03], wrist: [0.110, 0.520, 0.04], along: [0.35, 0.95, 0.1], turn: 0.9, curl: [0.12, 0.1, 0.08, 0.1, 0.1], spread: none, cloth: 3 },
    { elbow: [0.130, 0.245, 0.02], wrist: [0.150, 0.500, 0.03], along: [0.12, 1, 0.02], turn: 0.25, curl: open, spread: [-0.26, -0.08, 0.09, 0.24, 0], cloth: 2 },
    { elbow: [0.055, 0.278, 0.03], wrist: [0.020, 0.532, 0.05], along: [-0.18, 1, 0.1], turn: 0.15, curl: [0.5, 0.45, 0.4, 0.42, 0.2], spread: [-0.1, -0.03, 0.03, 0.1, 0], cloth: 1 },
];
// What a cell covers, in metres: lower left corner and size.
export const BODY = { foot: [-0.40, 0.76], size: [0.80, 1.20] }, ARM = { foot: [-0.26, -0.09], size: [0.60, 0.90] };

export async function bake(only = null) {
    const list = [...PEOPLE.map(p => ({ body: p })), ...Array(4).fill(null), ...ARMS.map(a => ({ arm: a }))], rows = Math.ceil(list.length / ACROSS), W = CELL_W * ACROSS, H = CELL_H * rows;
    const canvas = document.createElement('canvas');
    canvas.width = W;
    canvas.height = H;
    const gl = canvas.getContext('webgl2', { alpha: true, premultipliedAlpha: false, preserveDrawingBuffer: true, powerPreference: 'high-performance' });
    gl.getExtension('EXT_color_buffer_float');
    gl.getExtension('EXT_float_blend');
    const prog = gl.createProgram();
    for (const [type, src] of [[gl.VERTEX_SHADER, VERT], [gl.FRAGMENT_SHADER, FRAG]]) {
        const s = gl.createShader(type);
        gl.shaderSource(s, src);
        gl.compileShader(s);
        if (!gl.getShaderParameter(s, gl.COMPILE_STATUS))
            throw new Error(gl.getShaderInfoLog(s));
        gl.attachShader(prog, s);
    }
    gl.linkProgram(prog);
    gl.useProgram(prog);
    const at = n => gl.getUniformLocation(prog, n), tex = gl.createTexture(), fb = gl.createFramebuffer();
    gl.bindTexture(gl.TEXTURE_2D, tex);
    gl.texStorage2D(gl.TEXTURE_2D, 1, gl.RGBA32F, W, H);
    gl.bindFramebuffer(gl.FRAMEBUFFER, fb);
    gl.framebufferTexture2D(gl.FRAMEBUFFER, gl.COLOR_ATTACHMENT0, gl.TEXTURE_2D, tex, 0);
    gl.clearColor(0, 0, 0, 0);
    gl.clear(gl.COLOR_BUFFER_BIT);
    gl.enable(gl.SCISSOR_TEST);
    gl.enable(gl.BLEND);
    gl.blendFunc(gl.ONE, gl.ONE);
    gl.viewport(0, 0, W, H);
    for (const [i, one] of list.entries()) {
        if (!one || only && !only.includes(i))
            continue;
        const x = i % ACROSS * CELL_W, y = (rows - 1 - Math.floor(i / ACROSS)) * CELL_H, { foot, size } = one.body ? BODY : ARM, a = one.arm;
        gl.scissor(x, y, CELL_W, CELL_H);
        gl.uniform2f(at('uCell'), x, y);
        gl.uniform2f(at('uView'), ...size);
        gl.uniform2f(at('uFoot'), ...foot);
        gl.uniform1i(at('uWhat'), a ? 1 : 0);
        gl.uniform1i(at('uHair'), one.body?.hair ?? 0);
        gl.uniform1i(at('uCloth'), (one.body ?? a).cloth);
        gl.uniform1i(at('uProp'), a?.prop ?? 0);
        gl.uniform1f(at('uWide'), one.body?.wide ?? 0);
        gl.uniform1f(at('uSeed'), i * 0.37 % 1);
        if (a) {
            const along = norm(a.along), side = norm(cross(along, [Math.sin(a.turn), 0, -Math.cos(a.turn)])), out = cross(side, along).map(v => -v);
            gl.uniform3f(at('uElbow'), ...a.elbow);
            gl.uniform3f(at('uWrist'), ...a.wrist);
            gl.uniform3f(at('uAlong'), ...along);
            gl.uniform3f(at('uAcross'), ...side.map(v => -v));
            gl.uniform3f(at('uOut'), ...out);
            gl.uniform1fv(at('uCurl'), a.curl);
            gl.uniform1fv(at('uSpread'), a.spread);
        }
        for (let s = 0; s < SMOOTH * SMOOTH; s++) {
            gl.uniform2f(at('uJit'), (s % SMOOTH + 0.5) / SMOOTH - 0.5, (Math.floor(s / SMOOTH) + 0.5) / SMOOTH - 0.5);
            gl.drawArrays(gl.TRIANGLES, 0, 3);
        }
        gl.finish();
        await new Promise(r => setTimeout(r, 0));
    }
    const px = new Float32Array(W * H * 4), out = document.createElement('canvas'), all = SMOOTH * SMOOTH;
    gl.readPixels(0, 0, W, H, gl.RGBA, gl.FLOAT, px);
    out.width = W;
    out.height = H;
    // two pictures next to each other keep every channel exact: colors never get mixed with the outline
    const c = out.getContext('2d'), d = c.createImageData(W, H);
    for (let y = 0; y < H; y++) {
        for (let x = 0; x < W; x++) {
            const from = ((H - 1 - y) * W + x) * 4, to = (y * W + x) * 4, n = Math.max(px[from + 3], 1);
            d.data[to] = 255 * px[from] / n;
            d.data[to + 1] = 255 * px[from + 1] / n;
            d.data[to + 2] = 255 * px[from + 2] / n;
            d.data[to + 3] = 255 * px[from + 3] / all;
        }
    }
    c.putImageData(d, 0, 0);
    return { canvas: out, W, H, data: d };
}
