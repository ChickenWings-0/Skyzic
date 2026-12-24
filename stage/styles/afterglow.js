import { HEAD, FLOOR } from './common.js';

// A black room. The words are hot filaments, and everything else is only what they light.
export default {
    name: 'Afterglow',
    font: { family: 'League Gothic', upper: true, space: 0.2, gap: 0.07 },
    colors: { key: [1.0, 0.74, 0.44], accent: [1.0, 0.23, 0.03], deep: [0.42, 0.015, 0.035] },
    // The dark end stays close to the main color, or the edges of the fire turn muddy.
    tint: p => ({ key: p.key, accent: p.accent, deep: p.deep.map((c, i) => 0.26 * p.accent[i] + 0.10 * c) }),
    grade: { exposure: 1.0, bloom: 0.5, grain: 0.05 },

    emit: `${HEAD}
void main(){
  vec2 p = screen();
  p /= 1. + .10 * uPunch + .008 * uBeat;
  vec2 q = p;
  // held notes sag and run
  float drip = pow(noise(vec2(p.x * 9., 3.)), 2.5) * .55 + .12 * noise(vec2(p.x * 31., uT * .3));
  q.y += uHold * drip * smoothstep(.12, -.4, p.y - uBox.y) * .42;
  // heat shimmer
  q += (vec2(noise(p * 9. + vec2(0, -uT * 1.7)), noise(p * 9. + vec2(5, -uT * 1.5))) - .5) * .0045 * (1. + 2. * uFlip + 2. * uHold);
  Ink k = ink(q);
  float aa = 1.2 / uRes.y;

  // burning down
  float n = fbm(q * vec2(5., 4.) + 11.) + .28 * (q.y + .3);
  float eat = mix(-.2, 1.25, uBurn);
  float alive = uBurn > 0. ? smoothstep(-.012, .012, n - eat) : 1.;
  float rim = uBurn > 0. ? exp(-abs(n - eat) * 34.) : 0.;

  float fill = smoothstep(aa, -aa, k.d);
  float lit = smoothstep(0., .09, k.age - k.u * min(k.len, .5) * .7);
  float t = max(k.age, 0.);
  float flash = exp(-t * 5.5);
  float cool = mix(.30, 1., exp(-max(t - k.len, 0.) * 1.3));
  float plasma = fbm(q * vec2(7., 5.) + vec2(0., -uT * .9));
  float core = smoothstep(.0, -.02, k.d);
  float E = lit * cool * (.45 + 1.25 * plasma) * (.55 + .85 * k.power + .4 * uBass + .6 * uBeat) + lit * flash * 3.4 * k.power;
  vec3 hot = mix(uAccent, uKey, clamp(core * (.12 + plasma) + flash, 0., 1.));
  vec3 glow = hot * E * 1.2;
  glow += uDeep * .030 * (1. - lit) * exp(-abs(k.d) * 260.);
  glow *= 1. - uOut * uOut;

  vec3 col = fill * alive * glow;
  col += fill * rim * mix(uAccent, uKey, .55) * 7. * smoothstep(0., .06, uBurn) * (1. - smoothstep(.9, 1., uBurn));

  // the breath: between lines, the cover's colors hang in the room like curtains of light
  if (uBreath > .001){
    vec3 air = vec3(0);
    for (float i = 0.; i < 4.; i++){
      float x = p.x * (1.1 + .22 * i) + i * 3.7;
      float hem = -.20 + .085 * i + .10 * sin(x * 1.7 + uT * (.22 + .05 * i)) + .06 * sin(x * 3.9 - uT * .31 + i) + .035 * uBass * sin(x * 7. + uT * 2.);
      float y = p.y - hem;
      float fine = .35 + .65 * noise(vec2(x * 26. + 3. * sin(y * 3. + uT * .3), uT * .35 + i)) * (.6 + .8 * noise(vec2(x * 5. - uT * .2, i)));
      float tall = .16 + .16 * noise(vec2(x * 2.3 + uT * .13, i * 7.)) + .10 * uLevel;
      float veil = smoothstep(-.012, .010, y) * exp(-max(y, 0.) / tall) * fine;
      vec3 c = artFlow(vec2(x * .55, .3 * i + y * .5), uT * .35);
      c = mix(c * c * 1.5, uAccent, .35);
      air += (c * veil * .62 + mix(uAccent, uKey, .45) * exp(-abs(y) * 120.) * fine * .55) * (1. - .16 * i);
    }
    float reach = smoothstep(1.15, .25, abs(p.x));
    col += air * uBreath * reach * (.55 + .65 * uLevel + .35 * uBeat);
  }

  // the drop: the room is on fire and the words are cut out of it
  if (uFlip > .5){
    vec2 w = p * vec2(.58, 1.) - vec2(0, .02);
    float back = exp(-dot(w, w) * 3.6);
    vec2 sp = p * 1.9 + vec2(uT * .10, -uT * .26);
    float smoke = fbm(sp + 1.5 * fbm3(p * 2.6 - uT * .1));
    float tongue = smoothstep(.42, .95, fbm(vec2(p.x * 2.8 + smoke, p.y * 1.1 - uT * .6)) + .38 * smoke);
    float heat = back * (.30 + .85 * smoke) + .55 * tongue * back;
    vec3 wall = mix(uDeep * .55, uAccent, smoothstep(.08, .62, heat)) * (.20 + 1.05 * heat);
    wall = mix(wall, uKey * 1.05, smoothstep(.58, 1.35, heat + .22 * uPunch) * .85);
    wall *= .95 + .40 * uBeat + 1.5 * uPunch;
    float shown = smoothstep(0., .07, k.age);
    float shut = fill * mix(.34, .985, shown) * (1. - uOut * uOut);
    float edge = exp(-max(k.d, 0.) * 110.) * (1. - fill) * shown * (1. - uOut);
    col = (wall * (1. - shut) + mix(uAccent, uKey, .5) * edge * back * .55) * uWall;
  }
  o = vec4(col, 1.);
}`,

    comp: `${HEAD}${FLOOR}
uniform sampler2D uE, uG1, uG3, uG5;
vec3 shafts(vec2 uv, vec2 c, float amt){
  vec2 dv = (uv - c) / 32. * amt; vec2 s = uv - dv * hash(gl_FragCoord.xy + fract(uT) * 91.);
  vec3 a = vec3(0); float w = 1., W = 0.;
  for (int i = 0; i < 32; i++){ a += textureLod(uG1, s, 0.).rgb * w; W += w; w *= .93; s -= dv; }
  return a / W;
}
void main(){
  vec2 uv = gl_FragCoord.xy / uRes, p = screen();
  vec3 e = texture(uE, uv).rgb;
  vec3 g3 = texture(uG3, uv).rgb, g5 = texture(uG5, uv).rgb;
  float dark = 1. - uFlip;
  float h = floorLine(), depth = (h - p.y) / .34;
  float floor_ = smoothstep(-.10, .16, depth) * dark * (1. - .5 * uTitle);

  // haze that only exists where light reaches it
  vec2 d = p * vec2(1.5, 2.1);
  float haze = fbm(d + vec2(uT * .035, -uT * .02) + .9 * fbm3(d * 1.4 - uT * .04));
  haze = smoothstep(.20, .85, haze);
  vec3 col = e + (g5 + g3 * .55) * haze * mix(.80, .05, uFlip) * (1. - .45 * floor_);

  // light fanning out through the haze
  vec3 sh = shafts(uv, vec2(.5 + uBox.x * .25 * uRes.y / uRes.x, mix(uN > 0 ? .5 + uBox.y + uInk.x + .15 : .9, .52, uFlip)), mix(.66, .5, uFlip));
  col += sh * (.20 + .80 * haze) * mix(.66, .13, uFlip) * (1. - .45 * floor_);

  // wet black floor
  if (floor_ > .001){
    float z = max(depth, 0.);
    float rip = (noise(vec2(p.x * 5., p.y * 60. + uT * .5)) - .5) * .022 * (.3 + z);
    vec2 muv = vec2(p.x + rip, 2. * h - p.y + rip * 2.) * uRes.y / uRes + .5;
    vec3 r = mix(textureLod(uG1, muv, 0.).rgb, textureLod(uG3, muv, 0.).rgb, clamp(z * 1.4, 0., 1.));
    float wet = smoothstep(.25, .75, fbm3(vec2(p.x * 2.2, p.y * 9.)));
    col += floor_ * (r * (.22 + .62 * wet) * exp(-z * 1.5) + g5 * .10 * wet);
  }

  // embers
  float em = 0.;
  for (int i = 0; i < 3; i++){
    float fi = float(i), sc = 7. + fi * 5.;
    vec2 q = p * sc + vec2(sin(uT * .4 + fi) * .4, -uT * (.55 + .25 * fi));
    vec2 id = floor(q); vec2 r = hash2(id + fi * 31.);
    vec2 f = fract(q) - .5 - (r - .5) * .7 - .12 * vec2(sin(uT * 2. + r.x * 40.), cos(uT * 1.6 + r.y * 40.));
    em += step(.80, r.x) * exp(-dot(f, f) * (900. - 180. * fi)) * (.55 + .45 * sin(uT * 7. * r.y + r.x * 60.));
  }
  float lum = dot(g5, vec3(.4, .4, .2));
  col += em * mix(uAccent, uKey, .35) * clamp(lum * 9., 0., 2.4) * (1. + 2. * uBurn + uBeat) * dark;
  o = vec4(col, 1.);
}`,
};
