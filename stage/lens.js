// A camera lens. Whatever isn't in focus turns into soft discs, the way real glass draws it.

import { program, pass, target, sized } from './gl.js';

// Alpha says how wide a point is smeared, in screen heights: below zero for things in front of what's in focus, above
// for things behind. What's behind never creeps over something sharp in front of it; what's in front does.
// The answer's alpha says how much of the blurry picture to use.
const GATHER = `#version 300 es
precision highp float; uniform sampler2D uSrc; uniform vec2 uRes; uniform float uWidest, uSharp; out vec4 o;
void main(){
  vec2 uv = gl_FragCoord.xy / uRes, k = vec2(uRes.y / uRes.x, 1.); vec4 c = textureLod(uSrc, uv, uSharp); float px = .7 / uRes.y, own = abs(c.a), sum = .02, front = 0.; vec3 s = c.rgb * sum;
  float most = own; for (int i = 0; i < 4; i++){ float a = float(i) * 1.5708 + .7854; most = max(most, abs(textureLod(uSrc, uv + vec2(cos(a), sin(a)) * uWidest * .5 * k, 4.).a)); }
  // right along the edge of something sharp the sharp picture stays, so the edge stays smooth
  float calm = own; for (int i = 0; i < 4; i++) calm = min(calm, abs(textureLod(uSrc, uv + vec2(i % 2, i / 2) * 1.5 / uRes - .75 / uRes, 0.).a));
  float widest = min(uWidest, most + 2. * px), turn = 2.39996 * fract(52.9829189 * fract(dot(gl_FragCoord.xy, vec2(.06711056, .00583715)))) * .35;
  for (int i = 0; i < 30; i++){
    float r = sqrt((float(i) + .5) / 30.) * widest, a = float(i) * 2.39996 + turn; vec4 t = textureLod(uSrc, uv + vec2(cos(a), sin(a)) * r * k, uSharp);
    float reach = abs(t.a); bool near = t.a < c.a - .002 && t.a < 0.; if (!near && reach > own) reach = min(reach, own + .0015); float w = smoothstep(r - px, r + px, reach); if (near) front += w; w /= 1. + 800. * reach * reach; s += t.rgb * w; sum += w;
  }
  o = vec4(s / sum, max(smoothstep(.0008, .0022, calm), min(front / 12., 1.)));
}`;

// The same for a layer right in front of the lens: everything in it is equally blurry, and alpha says where it is.
const VEIL = `#version 300 es
precision highp float; uniform sampler2D uSrc; uniform vec2 uRes; uniform float uWidest; out vec4 o;
void main(){
  vec2 uv = gl_FragCoord.xy / uRes, k = vec2(uRes.y / uRes.x, 1.) * uWidest; vec4 s = vec4(0);
  for (int i = 0; i < 36; i++){ float r = sqrt((float(i) + .5) / 36.), a = float(i) * 2.39996; s += textureLod(uSrc, uv + vec2(cos(a), sin(a)) * r * k, 1.); }
  o = s / 36.;
}`;

export function lens(gl) {
    const veil = program(gl, VEIL, 'veil');
    const gather = program(gl, GATHER, 'lens'), half = sized(gl, target);
    return {
        // Half as many pixels are plenty, everything in here is blurry anyway.
        blur(src, widest, share = 0.5, sharp = 1) {
            const soft = half(Math.round(src.w * share), Math.round(src.h * share));
            pass(gl, gather, soft, { uSrc: src, uWidest: widest, uSharp: sharp, uRes: [soft.w, soft.h] });
            return soft;
        },
        veil(src, dst, widest) {
            pass(gl, veil, dst, { uSrc: src, uWidest: widest, uRes: [dst.w, dst.h] });
        },
    };
}

// Film sees a moment, not an instant: whatever moves leaves a streak. The scene draws how fast everything goes into
// a small picture; from that this finds the fastest thing near every spot.
const FASTEST = `#version 300 es
precision highp float; uniform sampler2D uSrc; uniform vec2 uRes; out vec4 o;
void main(){
  ivec2 size = textureSize(uSrc, 0), at = ivec2(gl_FragCoord.xy); vec2 step_ = vec2(size) / uRes, best = vec2(0); float most = 0.;
  for (int y = 0; y < 6; y++) for (int x = 0; x < 6; x++){ vec2 v = texelFetch(uSrc, clamp(ivec2((vec2(at) + (vec2(x, y) + .5) / 6.) * step_), ivec2(0), size - 1), 0).xy; float d = dot(v, v); if (d > most){ most = d; best = v; } }
  o = vec4(best, 0., 1.);
}`;
const AROUND = `#version 300 es
precision highp float; uniform sampler2D uSrc; uniform vec2 uRes; out vec4 o;
void main(){
  ivec2 size = textureSize(uSrc, 0), at = ivec2(gl_FragCoord.xy); vec2 best = vec2(0); float most = 0.;
  for (int y = -1; y < 2; y++) for (int x = -1; x < 2; x++){ vec2 v = texelFetch(uSrc, clamp(at + ivec2(x, y), ivec2(0), size - 1), 0).xy; float d = dot(v, v); if (d > most){ most = d; best = v; } }
  o = vec4(best, 0., 1.);
}`;

export function shutter(gl) {
    const fastest = program(gl, FASTEST, 'fastest'), around = program(gl, AROUND, 'around'), tiled = sized(gl, target), spread = sized(gl, target);
    const speeds = sized(gl, (_, w, h) => {
        const small = target(gl, w, h), depth = gl.createRenderbuffer();
        gl.bindRenderbuffer(gl.RENDERBUFFER, depth);
        gl.renderbufferStorage(gl.RENDERBUFFER, gl.DEPTH_COMPONENT24, w, h);
        gl.bindFramebuffer(gl.FRAMEBUFFER, small.fb);
        gl.framebufferRenderbuffer(gl.FRAMEBUFFER, gl.DEPTH_ATTACHMENT, gl.RENDERBUFFER, depth);
        return { ...small, parts: [depth] };
    });
    return {
        // draw() fills the small picture with speeds. Returns { uFast, uFastNear } for STREAK.
        look(w, h, draw) {
            const small = speeds(Math.max(2, Math.round(w / 4)), Math.max(2, Math.round(h / 4))), tiles = tiled(Math.ceil(small.w / 8), Math.ceil(small.h / 8)), near = spread(tiles.w, tiles.h);
            gl.bindFramebuffer(gl.FRAMEBUFFER, small.fb);
            gl.viewport(0, 0, small.w, small.h);
            gl.clearColor(0, 0, 0, 1);
            gl.enable(gl.DEPTH_TEST);
            gl.clear(gl.COLOR_BUFFER_BIT | gl.DEPTH_BUFFER_BIT);
            draw();
            gl.disable(gl.DEPTH_TEST);
            pass(gl, fastest, tiles, { uSrc: small, uRes: [tiles.w, tiles.h] });
            pass(gl, around, near, { uSrc: tiles, uRes: [near.w, near.h] });
            return { uFast: small, uFastNear: near };
        },
    };
}

// Goes into a shader that has "vec3 seen(vec2 uv)", the picture without streaks.
export const STREAK = `
uniform sampler2D uFast, uFastNear;
vec3 streak(vec2 uv, vec2 res){
  float turn = fract(52.9829189 * fract(dot(gl_FragCoord.xy, vec2(.06711056, .00583715)))); vec2 v = texture(uFastNear, uv + (turn - .5) * .5 / vec2(textureSize(uFastNear, 0))).xy; float long_ = length(v * res); if (long_ < 1.) return seen(uv);
  vec2 mine = texture(uFast, uv).xy; float own = length(mine * res); vec3 s = seen(uv) * .6; float sum = .6;
  for (int i = 0; i < 11; i++){ float k = (float(i) + turn) / 11. - .5; vec2 q = uv + v * k; float other = length(texture(uFast, q).xy * res), w = clamp(1. - abs(k) * long_ / max(other, 1.) , 0., 1.) + clamp(1. - abs(k) * long_ / max(own, 1.), 0., 1.) + .0001; s += seen(q) * w; sum += w; }
  return s / sum;
}
`;
