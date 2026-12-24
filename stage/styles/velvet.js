import { HEAD } from './common.js';

// Heavy cloth in the dark. The words are light falling across the folds.
const CLOTH = `
float fold(float x){ float c = .5 + .5 * cos(x); return c * c * (3. - 2. * c); }
float cloth(vec2 p){
  float ph = uT * .16;
  vec2 q = mat2(.80, .60, -.60, .80) * p;
  // slow, wide drift bends the folds; nothing small, or silk turns to cloud
  float bend = .55 * sin(q.x * 1.7 + ph) + .30 * sin(q.x * 3.1 - ph * 1.3 + q.y * 1.4) + .22 * sin(q.y * 2.3 + ph * .7);
  float s = q.y * 7.5 + bend * 1.9;
  float gather = .5 + .5 * sin(q.x * 1.3 - ph * .8 + q.y * 2.);
  float h = .120 * fold(s) + .062 * fold(s * 1.93 + 1.7 + bend * 1.1) * (.35 + .65 * gather);
  h += .026 * fold(s * 4.1 + bend * 3. + q.x * 2.2) * gather;
  h += .010 * fold(s * 8.7 - bend * 4. + q.x * 5.) * gather * gather;
  return h * (1. + .10 * uBass + .22 * uPunch);
}
vec3 clothN(vec2 p){
  float e = .0028, h = cloth(p);
  return normalize(vec3(h - cloth(p + vec2(e, 0)), h - cloth(p + vec2(0, e)), e * .85));
}
vec2 view(){ return screen() / (1. + .05 * uPunch + .004 * uBeat); }
`;
export default {
    name: 'Velvet',
    font: { family: 'Bodoni Moda', weight: 700, style: 'italic', space: 0.24, gap: 0.02 },
    colors: { key: [1.0, 0.80, 0.70], accent: [0.62, 0.012, 0.060], deep: [0.20, 0.002, 0.03] },
    tint: p => ({ key: p.key.map(c => 0.35 + 0.65 * c), accent: p.accent.map(c => c * 0.62), deep: p.deep.map(c => c * 0.3) }),
    grade: { exposure: 1.0, bloom: 0.28, grain: 0.035 },

    emit: `${HEAD}${CLOTH}
void main(){
  vec2 p = view();
  vec3 n = clothN(p);
  float h = cloth(p);
  // the lettering lies on the cloth, so the folds carry it
  vec2 q = p + n.xy * .012 + vec2(-.05, .16) * (h - .09);
  q.y += uHold * .05 * sin(q.x * 5. + uT * .8);
  Ink k = ink(q);
  float aa = 1.3 / uRes.y;
  float fill = smoothstep(aa, -aa, k.d);
  float lit = smoothstep(0., .28, k.age - k.u * min(k.len, .9) * .75);
  float t = max(k.age, 0.);
  float cool = mix(.60, 1., exp(-max(t - k.len, 0.) * .8));
  float facing = .34 + .80 * pow(max(n.z, 0.), 1.5) + .9 * max(dot(n, normalize(vec3(-.4, .7, .5))), 0.);
  float n2 = fbm(q * 5. + 3.);
  float gone = smoothstep(n2 - .12, n2 + .12, mix(-.15, 1.15, uBurn));
  float E = lit * cool * (1. - gone) * (1. - uOut) * (.80 + .5 * k.power + 1.1 * exp(-t * 3.) + .25 * uBeat);
  vec3 col = uKey * fill * facing * E * 1.5;
  // between lines, light from the cover drifts over the folds
  vec2 m = p - vec2(.35 * sin(uT * .21), .12 * cos(uT * .27));
  col += uBreath * artFlow(p * 1.5 + n.xy * .3, uT * .6) * exp(-dot(m, m) * 7.) * (.55 + .7 * uLevel) * pow(max(dot(n, normalize(vec3(-.3, .6, .6))), 0.), 1.5);
  if (uFlip > .5) col = vec3(0);
  o = vec4(col, fill * mix(.22 * uFlip, 1., lit) * (1. - gone) * (1. - uOut));
}`,

    comp: `${HEAD}${CLOTH}
uniform sampler2D uE, uG1, uG3, uG5;
void main(){
  vec2 uv = gl_FragCoord.xy / uRes, p = view();
  vec4 e = texture(uE, uv);
  vec3 n = clothN(p); float h = cloth(p);
  vec3 g3 = texture(uG3, uv).rgb, g5 = texture(uG5, uv).rgb;
  float ao = smoothstep(.0, .15, h);
  float nap = .96 + .08 * noise(p * vec2(520., 380.));
  vec3 dye = uAccent * nap;
  float vg = smoothstep(1.30, .20, length(p * vec2(.78, 1.05)));
  vec3 V = vec3(0, 0, 1), col;

  if (uFlip < .5){
    // light arrives from wherever the glowing words are
    vec2 s = vec2(.045, .08);
    vec3 L3 = vec3(.35, .4, .25);
    float gx = dot(texture(uG5, uv + vec2(s.x, 0)).rgb - texture(uG5, uv - vec2(s.x, 0)).rgb, L3);
    float gy = dot(texture(uG5, uv + vec2(0, s.y)).rgb - texture(uG5, uv - vec2(0, s.y)).rgb, L3);
    float base = dot(g5, L3) + 1e-4;
    vec3 l = normalize(vec3(vec2(gx, gy) / base * 1.1, .42));
    vec3 near = g5 * 4.2 + g3 * .5;
    float diff = pow(max(dot(n, l), 0.), 1.4);
    float hl = pow(max(dot(n, normalize(l + V)), 0.), 34.);
    float graze = pow(1. - max(n.z, 0.), 2.);
    col = dye * near * (diff * 3.2 + graze * 1.8) * (.12 + .88 * ao);
    col += near * mix(uAccent, uKey, .6) * hl * .42 * ao;
    // one low lamp keeps the folds readable
    vec3 l2 = normalize(vec3(-.75 + .15 * sin(uT * .2), .62, .42));
    float d2 = pow(max(dot(n, l2), 0.), 2.2);
    float h2 = pow(max(dot(n, normalize(l2 + V)), 0.), 40.);
    col += (dye * 1.45 * d2 + mix(uAccent, uKey, .40) * .55 * h2 + dye * .10 * graze) * (.06 + .94 * ao) * vg * (.70 + .45 * uBass + .25 * uBeat) * (1. - .55 * uTitle);
    col += e.rgb;
  } else {
    // the drop: the cloth turns pale and the words are the dark dye
    vec3 lf = normalize(vec3(-.62 + .2 * sin(uT * .3), .70, .50));
    float fd = max(dot(n, lf), 0.);
    float hv = max(dot(n, normalize(lf + V)), 0.);
    float shade = fd * (.25 + .75 * ao);
    vec3 pale = mix(uAccent * .10, uAccent * .75, smoothstep(.0, .30, shade));
    pale = mix(pale, uKey * vec3(1., .92, .88) * (.18 + .72 * shade), smoothstep(.16, .62, shade)) * nap;
    pale += uKey * (pow(hv, 60.) * .55 + pow(hv, 14.) * .10) * ao;
    vec3 print = uAccent * (.035 + .22 * shade) + uAccent * pow(hv, 40.) * .30;
    col = mix(pale * (.88 + .16 * uBeat + .5 * uPunch), print, e.a) * vg * uWall;
  }
  o = vec4(col, 1.);
}`,
};
