// Frame pipeline shared by every style:
//   emit  -> what gives off light, in HDR
//   glow  -> progressively wider blurs of that light
//   comp  -> the room it lights
//   grade -> entrance, exposure, grain, vignette

import { createGL, program, target, freeTarget, pass, sparks } from './gl.js';
import { HEARD } from '../core/build.js';
import { buildLine, buildLineAsync } from './text.js';
import { sample } from '../core/compose.js';

const LEVELS = 7;

const DOWN = `#version 300 es
precision highp float; uniform sampler2D uSrc; uniform vec2 uRes, uTexel; out vec4 o;
vec3 s(vec2 uv, float x, float y){ return min(textureLod(uSrc, uv + vec2(x, y) * uTexel, 0.).rgb, vec3(40.)); }
void main(){ vec2 uv = gl_FragCoord.xy / uRes;
  vec3 c = s(uv,0.,0.) * .125;
  c += (s(uv,-2.,2.) + s(uv,2.,2.) + s(uv,-2.,-2.) + s(uv,2.,-2.)) * .03125;
  c += (s(uv,0.,2.) + s(uv,-2.,0.) + s(uv,2.,0.) + s(uv,0.,-2.)) * .0625;
  c += (s(uv,-1.,1.) + s(uv,1.,1.) + s(uv,-1.,-1.) + s(uv,1.,-1.)) * .125;
  o = vec4(c, 1.); }`;

const UP = `#version 300 es
precision highp float; uniform sampler2D uSrc, uSame; uniform vec2 uRes, uTexel; out vec4 o;
vec3 s(vec2 uv, float x, float y){ return textureLod(uSrc, uv + vec2(x, y) * uTexel, 0.).rgb; }
void main(){ vec2 uv = gl_FragCoord.xy / uRes;
  vec3 c = s(uv,0.,0.) * 4.;
  c += (s(uv,-1.,0.) + s(uv,1.,0.) + s(uv,0.,-1.) + s(uv,0.,1.)) * 2.;
  c += s(uv,-1.,-1.) + s(uv,1.,-1.) + s(uv,-1.,1.) + s(uv,1.,1.);
  o = vec4(mix(textureLod(uSame, uv, 0.).rgb, c / 16., .62), 1.); }`;

const GRADE = `#version 300 es
precision highp float;
uniform sampler2D uC, uG1; uniform vec2 uRes;
uniform float uT, uExposure, uBloom, uGrain, uBlack, uPour, uDrain, uFade, uPunch;
uniform vec3 uKey, uAccent, uDeep; out vec4 o;
float hash(vec2 p){ vec3 q = fract(vec3(p.xyx) * .1031); q += dot(q, q.yzx + 33.33); return fract((q.x + q.y) * q.z); }
float noise(vec2 p){ vec2 i = floor(p), f = fract(p); f = f*f*(3.-2.*f);
  return mix(mix(hash(i), hash(i+vec2(1,0)), f.x), mix(hash(i+vec2(0,1)), hash(i+vec2(1,1)), f.x), f.y); }
vec3 aces(vec3 x){ return clamp((x * (2.51 * x + .03)) / (x * (2.43 * x + .59) + .14), 0., 1.); }
vec3 film(vec3 x){
  // half filmic, half hue-true: bright colors stay themselves and only the very hottest go white
  float m = max(max(x.r, x.g), max(x.b, 1e-4));
  vec3 h = x / m * aces(vec3(m)).r;
  h = mix(h, vec3(1), smoothstep(1.6, 7., m) * .85);
  h = max(mix(vec3(dot(h, vec3(.3, .6, .1))), h, 1.12), 0.);
  return mix(aces(x), h, .5);
}
void main(){
  vec2 uv = gl_FragCoord.xy / uRes, c = uv - .5; float asp = uRes.x / uRes.y;
  float ab = (.0011 + .004 * uPunch) * dot(c, c) * 4.;
  vec3 col = vec3(texture(uC, uv + c * ab).r, texture(uC, uv).g, texture(uC, uv - c * ab).b);
  col = mix(col, col + texture(uG1, uv).rgb, uBloom);
  col *= mix(1., smoothstep(1.25, .25, length(c * vec2(asp * .62, 1.))), .7);
  col *= uExposure * (1. - uBlack) * uFade;

  // the pour: the top bar's waves spill down over the screen, then drain away
  if (uPour < 1.){
    float x = uv.x * asp, y = 1. - uv.y;
    float fall = smoothstep(0., .52, uPour), drain = smoothstep(.40, 1., uPour);
    float lip = .10 * noise(vec2(x * 2.3, uT * 1.4)) + .05 * noise(vec2(x * 7., uT * 2.1 + 5.)) + .22 * pow(noise(vec2(x * 4.1, 9.)), 2.);
    float front = fall * fall * 1.45 - .30 + lip, tail = drain * drain * 1.5 - .36 + lip * 1.15;
    float inside = smoothstep(front + .002, front - .002, y) * smoothstep(tail - .002, tail + .002, y);
    // thick falling liquid: long streaks, lit so it looks wet
    float fallen = uT * 1.1 + uPour * 1.5;
    vec2 q = vec2(x * 4.2, y * .8 - fallen);
    q.x += .35 * noise(vec2(x * 1.6, y * 1.1 - fallen * .7)) + .10 * noise(vec2(x * 6., y * 3. - fallen * 2.));
    float h0 = noise(q) * .55 + noise(q * vec2(3.1, 1.7) + 4.) * .30 + noise(q * vec2(8., 2.6) + 9.) * .15;
    float gloss = noise(q * vec2(1.7, .8) + 21.) * .6 + noise(q * vec2(5.3, 1.3) + 33.) * .4;
    float near = min(abs(front - y), abs(y - tail));
    float bead = exp(-near * 22.);
    vec3 liquid = mix(uDeep * .06 + uAccent * .025, uAccent * .60, smoothstep(.24, .82, h0));
    liquid += mix(uAccent, uKey, .7) * smoothstep(.62, .92, gloss) * .85 + uKey * smoothstep(.80, .98, gloss) * 1.1;
    liquid = mix(liquid, liquid * .35, smoothstep(.10, .0, near) * .6) + mix(uAccent, uKey, .6) * bead * bead * 1.5;
    col = mix(col * smoothstep(.40, .75, uPour), liquid, inside);
  }
  // leaving: a sheet of the same liquid rises back up into the bar and takes the picture with it
  if (uDrain > 0.){
    float x = uv.x * asp, y = 1. - uv.y, d = uDrain * uDrain * (3. - 2. * uDrain);
    float lip = .07 * noise(vec2(x * 2.3, uT * 1.4)) + .16 * pow(noise(vec2(x * 4.1, 9.)), 2.);
    float edge = 1.05 - d * 1.35 + lip;
    float rim = exp(-abs(edge - y) * 30.);
    col = col * smoothstep(edge + .002, edge - .002, y) + mix(uAccent, uKey, .5) * rim * (1. - d) * 1.6;
  }
  col = film(col);
  col = pow(col, vec3(1. / 2.2));
  float g = hash(gl_FragCoord.xy + fract(uT * 7.13) * 517.) + hash(gl_FragCoord.yx + fract(uT * 5.71) * 313.) - 1.;
  float lum = dot(col, vec3(.3, .6, .1));
  col += g * uGrain * (.25 + .75 * smoothstep(0., .35, lum)) * (1. - .5 * lum);
  col += (hash(gl_FragCoord.xy + 3.) - .5) / 255.;
  o = vec4(col, 1.);
}`;

const WHITE = { bass: 0, mid: 0, high: 0, level: 0, beat: 0 };

export class Renderer {
    constructor(canvas) {
        this.canvas = canvas;
        this.gl = createGL(canvas);
        this.down = program(this.gl, DOWN, 'down');
        this.up = program(this.gl, UP, 'up');
        this.grade = program(this.gl, GRADE, 'grade');
        this.blank = target(this.gl, 1, 1);
        this.targets = null;
        this.programs = new Map();
        this.lines = new Map();
        this.quality = 1;
        this.art = null;
        this.setArt(null, null);
    }

    compile(style) {
        let p = this.programs.get(style.name);
        if (!p) {
            p = { emit: program(this.gl, style.emit, `${style.name} emit`), comp: program(this.gl, style.comp, `${style.name} comp`) };
            if (style.points)
                p.points = program(this.gl, style.points.frag, `${style.name} points`, style.points.vert);
            this.programs.set(style.name, p);
        }
        return p;
    }

    // image: anything drawable, or null for a soft wash of the palette.
    setArt(image, palette) {
        const { gl } = this;
        // Sharp enough for Pulse, where the record fills most of the screen's height.
        const size = image ? Math.min(1024, Math.max(640, image.width, image.height)) : 640;
        const c = document.createElement('canvas');
        c.width = c.height = size;
        const ctx = c.getContext('2d', { willReadFrequently: true });
        if (image) {
            const side = Math.min(image.width, image.height);
            ctx.drawImage(image, (image.width - side) / 2, (image.height - side) / 2, side, side, 0, 0, size, size);
        } else {
            const css = v => `rgb(${v.map(x => Math.round(255 * x ** (1 / 2.2))).join(',')})`;
            const g = ctx.createLinearGradient(0, 0, size, size);
            const { key, accent, deep } = palette ?? { key: [1, 0.74, 0.44], accent: [1, 0.23, 0.03], deep: [0.3, 0.01, 0.05] };
            g.addColorStop(0, css(deep));
            g.addColorStop(0.55, css(accent));
            g.addColorStop(1, css(key));
            ctx.fillStyle = g;
            ctx.fillRect(0, 0, size, size);
        }
        const pixels = ctx.getImageData(0, 0, size, size).data;
        // A small copy is plenty for picking colors from.
        const small = document.createElement('canvas');
        small.width = small.height = 128;
        const sctx = small.getContext('2d', { willReadFrequently: true });
        sctx.drawImage(c, 0, 0, 128, 128);
        if (this.art)
            gl.deleteTexture(this.art.tex);
        const tex = gl.createTexture();
        gl.bindTexture(gl.TEXTURE_2D, tex);
        gl.texImage2D(gl.TEXTURE_2D, 0, gl.SRGB8_ALPHA8, size, size, 0, gl.RGBA, gl.UNSIGNED_BYTE, new Uint8Array(pixels.buffer));
        gl.generateMipmap(gl.TEXTURE_2D);
        gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, gl.LINEAR_MIPMAP_LINEAR);
        gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_S, gl.CLAMP_TO_EDGE);
        gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_T, gl.CLAMP_TO_EDGE);
        this.art = { tex };
        return sctx.getImageData(0, 0, 128, 128).data;
    }

    // The last two seconds of sound as a strip of pixels, so shapes can ripple with it.
    sound(heard) {
        const { gl } = this;
        if (!this.strip) {
            this.strip = { tex: gl.createTexture() };
            gl.bindTexture(gl.TEXTURE_2D, this.strip.tex);
            gl.texStorage2D(gl.TEXTURE_2D, 1, gl.RGBA16F, HEARD, 1);
            for (const [k, v] of [[gl.TEXTURE_MIN_FILTER, gl.LINEAR], [gl.TEXTURE_MAG_FILTER, gl.LINEAR], [gl.TEXTURE_WRAP_S, gl.CLAMP_TO_EDGE], [gl.TEXTURE_WRAP_T, gl.CLAMP_TO_EDGE]])
                gl.texParameteri(gl.TEXTURE_2D, k, v);
        }
        gl.bindTexture(gl.TEXTURE_2D, this.strip.tex);
        gl.texSubImage2D(gl.TEXTURE_2D, 0, 0, 0, HEARD, 1, gl.RGBA, gl.FLOAT, heard);
        return this.strip;
    }

    clearLines() {
        for (const entry of this.lines.values()) {
            entry.dropped = true;
            if (entry.box)
                this.gl.deleteTexture(entry.box.tex);
        }
        this.lines.clear();
    }

    // Lay out this line and the next few ahead of time, and forget ones that have passed.
    prefetch(style, show, title, t) {
        const coming = show.lines.filter(l => l.to > t - 0.5).slice(0, 3);
        const wanted = new Set(title && title.to > t ? [title, ...coming] : coming);
        for (const [line, entry] of this.lines) {
            if (!wanted.has(line)) {
                entry.dropped = true;
                if (entry.box)
                    this.gl.deleteTexture(entry.box.tex);
                this.lines.delete(line);
            }
        }
        for (const line of wanted) {
            if (this.lines.has(line))
                continue;
            const entry = { box: null, dropped: false };
            this.lines.set(line, entry);
            buildLineAsync(this.gl, line, style.font).then(box => {
                if (entry.dropped)
                    this.gl.deleteTexture(box.tex);
                else
                    entry.box = box;
            });
            // One new line per frame keeps this from ever causing a hitch.
            break;
        }
    }

    // For still frames: don't wait for the worker.
    layoutNow(style, line) {
        if (line && !this.lines.get(line)?.box)
            this.lines.set(line, { box: buildLine(this.gl, line, style.font), dropped: false });
    }

    resize(w, h, scale) {
        const key = `${w}x${h}@${scale}`;
        if (this.targets?.key === key)
            return;
        const { gl } = this;
        if (this.targets)
            [this.targets.emit, this.targets.comp, ...this.targets.d, ...this.targets.u].forEach(t => freeTarget(gl, t));
        const d = [], u = [];
        for (let i = 0; i < LEVELS; i++) {
            const lw = Math.max(2, w >> (i + 1)), lh = Math.max(2, h >> (i + 1));
            d.push(target(gl, lw, lh));
            u.push(target(gl, lw, lh));
        }
        this.targets = {
            key, d, u,
            emit: target(gl, Math.round(w * scale), Math.round(h * scale)),
            comp: target(gl, Math.round(w * Math.max(scale, 0.7)), Math.round(h * Math.max(scale, 0.7))),
        };
    }

    render({ style, colors, show, t, levels = WHITE, title = null, opened = 99, drain = 0, fade = 1, calm = false, drift = 0, motion = {} }) {
        const { gl, canvas } = this;
        const prog = this.compile(style);
        this.resize(canvas.width, canvas.height, this.quality);
        const T = this.targets;
        const s = sample(show, t, levels, { calm, opened, title, drift });
        const box = s.line ? this.lines.get(s.line)?.box : null;

        const words = new Float32Array(160);
        s.words.slice(0, 40).forEach((w, i) => words.set([w.at + drift, w.len, w.power, 0], i * 4));
        const common = {
            uSince: 9, ...s.uniforms, ...motion, uHeard: motion.uHeard ? this.sound(motion.uHeard) : this.blank, uDrain: drain, uFade: fade,
            uKey: colors.key, uAccent: colors.accent, uDeep: colors.deep, uArt: this.art,
            uN: box ? Math.min(40, s.words.length) : 0, uW: words,
            uLine: box ?? this.blank,
            uBox: box ? [s.line.x ?? 0, s.line.y ?? 0, box.w, box.h] : [0, 0, 1, 1],
            uInk: box ? [box.ink / 2, box.size] : [0, 1],
        };
        pass(gl, prog.emit, T.emit, { ...common, uRes: [T.emit.w, T.emit.h] });
        if (prog.points) {
            // Slower graphics cards get fewer particles.
            const side = Math.round(style.points.side * Math.max(0.45, this.quality));
            sparks(gl, prog.points, T.emit, { ...common, uSide: side, uRes: [T.emit.w, T.emit.h] }, side * side);
        }

        let src = T.emit;
        for (const d of T.d) {
            pass(gl, this.down, d, { uSrc: src, uRes: [d.w, d.h], uTexel: [1 / src.w, 1 / src.h] });
            src = d;
        }
        let wide = T.d[LEVELS - 1];
        for (let i = LEVELS - 2; i >= 0; i--) {
            const u = T.u[i];
            pass(gl, this.up, u, { uSrc: wide, uSame: T.d[i], uRes: [u.w, u.h], uTexel: [1 / wide.w, 1 / wide.h] });
            wide = u;
        }

        const glow = { uG1: T.u[0], uG3: T.u[2], uG5: T.u[4] };
        pass(gl, prog.comp, T.comp, { ...common, ...glow, uE: T.emit, uRes: [T.comp.w, T.comp.h] });
        pass(gl, this.grade, null, {
            ...common, uC: T.comp, uG1: T.u[0], uRes: [canvas.width, canvas.height],
            uExposure: style.grade.exposure, uBloom: style.grade.bloom, uGrain: style.grade.grain,
        }, canvas.width, canvas.height);
        return s;
    }

    // Wait until the graphics card has really finished, for honest timing.
    finish() {
        this.gl.readPixels(0, 0, 1, 1, this.gl.RGBA, this.gl.UNSIGNED_BYTE, new Uint8Array(4));
    }
}
