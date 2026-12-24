import { HEAD } from './common.js';

// A black hole wearing a ring of light. The words burn beside it, and it takes them back.
const FALL = `
uniform float uSwell;    // 0 = seen from the side, far away; 1 = from above, filling the screen
vec2 hole(){ return mix(vec2(0, .135 + .012 * sin(uT * .21)), vec2(0, .0), uSwell); }
// Everything drifts towards the hole in the end. Gives the place a pixel's light came from.
vec2 fall(vec2 p, float k){
  if (k <= 0.) return p;
  vec2 d = p - hole(); float r = length(d) + 1e-4, a = atan(d.y, d.x);
  float pull = k * k * (.030 / (r + .035) + .22 * k * k * r + .9 * k * k * k * k);
  a += k * k * .55 / (r * 3. + .22);
  return hole() + vec2(cos(a), sin(a)) * (r + pull);
}
float leaving(){ return max(uOut, uMelt * uMelt * (3. - 2. * uMelt)); }
Ink letter(vec2 p){
  float k = leaving();
  vec2 q = fall(p, k);
  // held notes send ripples through space
  vec2 d = p - hole(); float r = length(d);
  q += d / (r + .01) * uHold * .0045 * sin(r * 15. - uT * 6.) * smoothstep(0., .3, r);
  return ink(q);
}
`;

export default {
    name: 'Eclipse',
    font: { family: 'Inter Tight', weight: 800, space: 0.24, gap: 0.06 },
    colors: { key: [1.0, 0.80, 0.56], accent: [1.0, 0.27, 0.05], deep: [0.10, 0.04, 0.32] },
    tint: p => ({ key: p.key.map(c => 0.30 + 0.70 * c), accent: p.accent, deep: p.deep }),
    grade: { exposure: 1.0, bloom: 0.20, grain: 0.035 },

    emit: `${HEAD}${FALL}
const float INNER = 2.5;
// From the side the ring reaches almost from one edge of the screen to the other.
float outer(){ return mix(17., 10.5, uSwell); }
mat2 spin(float a){ return mat2(cos(a), sin(a), -sin(a), cos(a)); }
// Gas around the hole. The closer in, the faster it goes.
float gas(vec2 q, float r){
  float w = 2.6 / (r * sqrt(r)), sum = 0.;
  // two copies take turns, so the swirl never winds up into a blur
  for (float i = 0.; i < 2.; i++){
    float f = fract(uT / 9. + i * .5), t = (f - .5) * 9.;
    vec2 g = spin(w * t * 2.2) * q;
    float n = noise(vec2(r * 5.2 + 2.2 * noise(g * .55 + i * 9.), 3. * i)) * .5 + noise(g * 1.15 + 5.) * .55 + noise(g * 3.1 + 11.) * .28;
    float fine = noise(vec2(r * 21. + 3. * noise(g * .8), i * 7.));
    sum += (n * .8 + fine * .42) * (1. - abs(f * 2. - 1.));
  }
  return sum;
}
vec4 disk(vec3 q, vec3 v){
  float r = length(q.xz);
  float rim = outer();
  if (r < INNER || r > rim) return vec4(0);
  float n = gas(q.xz, r), edge = smoothstep(INNER, INNER + .7, r) * smoothstep(rim, rim * mix(.30, .42, uSwell), r);
  // solid near the hole, thinning to wisps further out
  float thin = smoothstep(4., rim, r) * (1. - uSwell);
  float body = edge * smoothstep(.34 + .34 * thin, 1.05 + .10 * thin, n + .30 * edge) * (1. - .45 * thin);
  // the side turning towards us is brighter
  vec3 way = normalize(vec3(-q.z, 0, q.x));
  float beam = pow(1. / (1. + mix(.46, .30, uSwell) * dot(way, v) * sqrt(INNER / r)), 3.2);
  float heat = pow(INNER / r, mix(.86, 1.25, uSwell));
  vec3 c = mix(uAccent * .9, uKey * 1.25, smoothstep(.34, .92, heat * (.62 + .5 * n)));
  c = mix(c, uDeep * 1.3 + uAccent * .25, smoothstep(.36, .20, heat) * .62);
  // each beat runs outwards through the gas
  float wave = exp(-pow((r - INNER - fract(uT * .37) * 9.) / .9, 2.)) * uBass;
  float power = (.34 + 1.9 * pow(heat, mix(2.6, 2., uSwell))) * mix(1., .34, uSwell) * beam * (.75 + .45 * uLevel + .55 * uBeat + 1.1 * wave + 2.2 * uPunch);
  return vec4(c * body * power, body * .82);
}
vec3 stars(vec3 d){
  vec3 c = vec3(0);
  for (float i = 0.; i < 2.; i++){
    vec3 a = abs(d); vec2 uv = a.y > a.x && a.y > a.z ? d.xz / a.y : a.x > a.z ? d.yz / a.x : d.xy / a.z;
    vec2 g = uv * (26. + 34. * i) + i * 7.3, id = floor(g), h = hash2(id), f = fract(g) - .5 - (h - .5) * .7;
    float on = step(.80, hash(id + 4.)), tw = .6 + .4 * sin(uT * (1. + 3. * h.x) + h.y * 40.);
    c += mix(vec3(1), uKey, h.x) * on * tw * exp(-dot(f, f) * (420. - 90. * i)) * (.35 + 1.3 * h.y * h.y);
  }
  return c;
}
void main(){
  vec2 p = screen();
  float shake = uPunch * .012;
  p += shake * vec2(sin(uT * 71.), cos(uT * 57.)) * (1. - uCalm);

  // the camera hangs far off to the side, then swings over the top for the chorus
  float slow = 1. - .7 * uCalm;
  float el = mix(.080 + .026 * sin(uT * .13) * slow, 1.16, uSwell), az = uT * .035 * slow;
  float far = mix(31. - 5. * uBreath, 7.0 - .22 * uBeat - .9 * uPunch - .3 * uHold, uSwell);
  vec3 dir = vec3(sin(az) * cos(el), sin(el), cos(az) * cos(el)), ro = dir * far;
  vec3 fw = -dir, rt = normalize(cross(fw, vec3(0, 1, 0))), up = cross(rt, fw);
  float roll = mix(-.13, .0, uSwell) + .03 * sin(uT * .11);
  vec2 s = spin(roll) * (p - hole());
  vec3 v = normalize(rt * s.x + up * s.y + fw * 1.75);

  // light doesn't travel straight here: follow it as it bends
  vec3 pos = ro + v * max(0., far - 20.), hv = cross(pos, v); float h2 = dot(hv, hv);
  vec3 col = vec3(0); float see = 1.; bool gone = false; float closest = 99.;
  for (int i = 0; i < 120; i++){
    float r2 = dot(pos, pos), r = sqrt(r2);
    closest = min(closest, r);
    if (r < 1.03){ gone = true; break; }
    if (r > 20. && dot(pos, v) > 0.) break;
    float dt = clamp(.105 * r, .045, 1.5);
    v += -1.5 * h2 * pos / (r2 * r2 * r) * dt;
    vec3 next = pos + v * dt;
    if (pos.y * next.y < 0.){
      vec4 d = disk(mix(pos, next, pos.y / (pos.y - next.y)), normalize(v));
      col += d.rgb * see; see *= 1. - d.a;
      if (see < .02) break;
    }
    pos = next;
  }
  if (!gone){
    vec3 d = normalize(v);
    float dust = fbm3(d.xy * 2.2 + d.z * 1.7 + 3.);
    vec3 sky = stars(d) * (.7 + .5 * uHigh);
    sky += textureLod(uArt, .5 + .45 * sin(d.xy * 1.4 + 1.), 7.).rgb * smoothstep(.45, .95, dust) * .045 + uDeep * .010;
    col += sky * see;
    // the last orbit of light
    col += mix(uKey, vec3(1), .4) * exp(-abs(closest - 1.52) * 26.) * .42 * see * (1. + uBeat);
  }
  col *= mix(1., .62, uTitle);

  // the words
  if (uN > 0){
    float k = leaving(), z = uInk.y;
    vec2 at = p / (1. + .07 * uPunch + .006 * uBeat);
    Ink l = letter(at);
    // heavier when it's shouted
    l.d -= .0016 * z * uSwell * l.power;
    float t = max(l.age, 0.), aa = 1.3 / uRes.y;
    // they arrive as a streak of light that cools into a letter
    float in_ = smoothstep(0., .10, l.age - l.u * min(l.len, .55) * .75);
    float hot = exp(-max(l.age - l.u * min(l.len, .55) * .75, 0.) * 4.2);
    float fill = smoothstep(aa, -aa, l.d) * in_;
    float cool = mix(.62, 1., exp(-max(t - l.len, 0.) * .8));
    // lit from the ring's side
    vec2 toward = normalize(hole() - at + 1e-4);
    float e = .006 * z, side = clamp((letter(at + toward * e).d - l.d) / e, -1., 1.);
    float rim = smoothstep(-.016 * z, -.001, l.d) * max(side, 0.);
    vec3 face = mix(uKey, vec3(1), .86) * (.84 + .14 * l.power + .12 * uBeat) * cool;
    // white where it's farthest from the fire, warm where it's close
    float warmth = mix(smoothstep(-.9, 1.1, (at.y - uBox.y) / max(uInk.x, .02)), smoothstep(.18, .62, length(at - hole())), uSwell);
    face *= mix(vec3(1), mix(uKey, uAccent, .30) * 1.25, warmth * .34);
    face += mix(uAccent, uKey, .35) * (rim * 1.3 + hot * 3.2);
    face *= 1. - smoothstep(.55, 1., k);
    // space darkens around them, so they always read
    float shade = smoothstep(.060 * z + .010, -.012, l.soft) * in_ * (1. - k);
    col *= 1. - .78 * shade;
    col = mix(col, face, fill);
    // and burn on the way down
    col += mix(uAccent, uKey, .5) * smoothstep(aa * 5., 0., abs(l.d)) * in_ * smoothstep(0., .5, k) * (1. - smoothstep(.85, 1., k)) * 1.6;
  }
  o = vec4(col, gone ? 1. - see : 1.);
}`,

    comp: `${HEAD}${FALL}
uniform sampler2D uE, uG1, uG3, uG5;
void main(){
  vec2 uv = gl_FragCoord.xy / uRes, p = screen();
  // a drop sends a wave through space itself
  vec2 d = p - hole(); float r = length(d);
  float since = uPunch > .002 ? -log(uPunch) / 3.2 : 9., front = since * 1.5;
  float ripple = exp(-pow((r - front) / .07, 2.)) * exp(-since * 1.6) * uFlip;
  vec2 q = uv - d / (r + .01) * ripple * .035 * vec2(uRes.y / uRes.x, 1.);
  vec4 e = texture(uE, q); vec3 col = e.rgb;
  vec3 g3 = texture(uG3, uv).rgb, g5 = texture(uG5, uv).rgb;
  // nothing shines in front of the hole itself, so it stays truly black
  float open_ = mix(.10, 1., e.a);
  col += (g3 * .05 + g5 * .26) * open_;
  // bright light smears sideways across the lens
  vec3 streak = vec3(0); float W = 0., jitter = hash(gl_FragCoord.xy) - .5;
  for (float i = -12.; i <= 12.; i++){
    float w = exp(-abs(i) * .22); W += w;
    streak += max(textureLod(uG5, uv + vec2((i + jitter) * .032, 0), 0.).rgb - .30, 0.) * w;
  }
  col += streak / W * mix(uAccent, uKey, .3) * (.50 + .9 * uPunch + .25 * uBeat) * open_;
  col += mix(uKey, uAccent, .4) * ripple * .22 * open_ * open_;
  col *= smoothstep(1.55, .40, length(p * vec2(.66, 1.)));
  o = vec4(col, 1.);
}`,
};
