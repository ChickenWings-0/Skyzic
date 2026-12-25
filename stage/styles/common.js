// Shared GLSL: inputs, noise, album art and how a lyric line is sampled.

export const HEAD = `#version 300 es
precision highp float;
precision highp int;
uniform vec2 uRes;
uniform float uT, uBeat, uBass, uMid, uHigh, uLevel, uFlip, uWall, uPunch, uHold, uBurn, uMelt, uTitle, uOut, uBreath, uCalm;
uniform sampler2D uLine, uArt;
uniform vec4 uBox;      // line centre x,y and size w,h, in screen heights
uniform vec2 uInk;      // half height of the lettering, and letter size (1 = the largest)
uniform int uN;
uniform vec4 uW[40];    // per word: start, length, power
uniform vec4 uR[40];    // per word: middle and size, in screen heights from the middle of the line
uniform vec4 uDice;     // four numbers from 0 to 1 that stay the same for a whole line
uniform vec3 uKey, uAccent, uDeep;
out vec4 o;

float hash(vec2 p){ vec3 q = fract(vec3(p.xyx) * .1031); q += dot(q, q.yzx + 33.33); return fract((q.x + q.y) * q.z); }
vec2 hash2(vec2 p){ vec3 q = fract(vec3(p.xyx) * vec3(.1031, .1030, .0973)); q += dot(q, q.yzx + 33.33); return fract((q.xx + q.yz) * q.zy); }
float noise(vec2 p){
  vec2 i = floor(p), f = fract(p); f = f*f*f*(f*(f*6.-15.)+10.);
  return mix(mix(hash(i), hash(i+vec2(1,0)), f.x), mix(hash(i+vec2(0,1)), hash(i+vec2(1,1)), f.x), f.y);
}
const mat2 R2 = mat2(.8, .6, -.6, .8);
// uMelt is never negative. The compiler can't know that, so it keeps these loops short instead of spelling them out,
// and looks are ready much sooner.
float fbm(vec2 p){ float a = .5, s = 0.; for (int i = 0; i < 5 + int(uMelt < -9.); i++){ s += a * noise(p); p = R2 * p * 2.03 + 7.1; a *= .5; } return s; }
float fbm3(vec2 p){ float a = .5, s = 0.; for (int i = 0; i < 3 + int(uMelt < -9.); i++){ s += a * noise(p); p = R2 * p * 2.03 + 7.1; a *= .5; } return s; }

// A smooth bump at x = at, about w wide.
float bump(float x, float at, float w){ x = (x - at) / w; return exp(-x * x); }

struct Ink { float d; float soft; float age; float len; float power; float u; };
Ink ink(vec2 p){
  vec2 uv = (p - uBox.xy) / uBox.zw + .5; uv.y = 1. - uv.y;
  vec2 c = clamp(uv, .003, .997);
  vec4 s = textureLod(uLine, c, 0.);
  Ink k;
  float away = length((uv - c) * uBox.zw);
  k.d = uN == 0 ? 9. : s.r * uBox.z + away;
  k.soft = uN == 0 ? 9. : s.a * uBox.z + away;
  vec4 w = uW[clamp(int(s.g + .5), 0, max(uN - 1, 0))];
  k.age = uT - w.x; k.len = w.y; k.power = w.z;
  // Lyrics light up from left to right. Title words come in whole.
  k.u = uTitle > .5 ? 0. : s.b;
  return k;
}
// One word on its own, so it can move without the others. q is measured from the middle of the line.
float word(int i, vec2 q){
  vec4 r = uR[i]; vec2 h = r.zw * .5 + .010 * uInk.y, c = r.xy + clamp(q - r.xy, -h, h);
  vec2 uv = c / uBox.zw + .5; uv.y = 1. - uv.y;
  return textureLod(uLine, clamp(uv, .002, .998), 0.).r * uBox.z + length(q - c);
}
vec2 screen(){ return (gl_FragCoord.xy - .5 * uRes) / uRes.y; }

// album art, stirred like paint
vec3 artFlow(vec2 p, float t){
  vec2 q = p;
  for (float i = 1.; i < 5.; i++) q += .34 / i * sin(q.yx * 1.9 * i + vec2(t * .31, -t * .27) + i * 1.7);
  vec2 uv = abs(fract(q * .42 + .25) * 2. - 1.);
  return textureLod(uArt, uv, 2.5).rgb;
}
`;

// Smooths the jagged edges that ray marching leaves.
export const RESOLVE = `
vec3 tone(vec3 c){ return c / (1. + dot(c, vec3(.3, .6, .1))); }
vec3 resolve(sampler2D src, vec2 uv){
  vec2 px = 1. / vec2(textureSize(src, 0));
  vec3 m = texture(src, uv).rgb;
  vec3 n = tone(texture(src, uv + vec2(0, px.y)).rgb), s = tone(texture(src, uv - vec2(0, px.y)).rgb);
  vec3 e = tone(texture(src, uv + vec2(px.x, 0)).rgb), w = tone(texture(src, uv - vec2(px.x, 0)).rgb);
  vec3 L = vec3(.3, .6, .1);
  float ln = dot(n, L), ls = dot(s, L), le = dot(e, L), lw = dot(w, L), lm = dot(tone(m), L);
  float range = max(max(ln, ls), max(le, max(lw, lm))) - min(min(ln, ls), min(le, min(lw, lm)));
  if (range < .04) return m;
  vec2 dir = vec2(-(ln - ls), le - lw); dir /= max(length(dir), 1e-4);
  vec3 a = vec3(0);
  for (float i = -1.5; i < 2.; i += 1.) a += tone(texture(src, uv + dir * px * i * 1.2).rgb);
  a *= .25; a = a / max(1. - dot(a, L), .05);
  return mix(m, a, smoothstep(.04, .16, range));
}
`;

// The floor starts just under the lettering, so words stand on their own reflection.
export const FLOOR = `
float floorLine(){ return uN > 0 ? min(-.15, uBox.y - uInk.x - .045) : -.27; }
`;
