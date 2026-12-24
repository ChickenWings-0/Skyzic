// The Wave Bar's look, written once and used by both GNOME Shell and the Windows taskbar strip.
// Works in screen color, and returns premultiplied alpha.

export const PATTERNS = ['smooth', 'liquid', 'ribbons', 'bars'];

export const UNIFORMS = {
    size: 2, beats: 1, flow: 1, pattern: 1, alive: 1, bass: 1, mid: 1, high: 1, beat: 1,
    height: 1, strength: 1, solid: 1, tint: 1, c1: 3, c2: 3, c3: 3,
};

export const DECLARATIONS = `
uniform vec2 w_size; uniform float w_beats, w_flow, w_pattern, w_alive, w_bass, w_mid, w_high, w_beat;
uniform float w_height, w_strength, w_solid, w_tint; uniform vec3 w_c1, w_c2, w_c3;
float w_hash(vec2 p){ vec3 q = fract(vec3(p.xyx) * 0.1031); q += dot(q, q.yzx + 33.33); return fract((q.x + q.y) * q.z); }
float w_noise(vec2 p){
  vec2 i = floor(p), f = fract(p); f = f * f * (3.0 - 2.0 * f);
  return mix(mix(w_hash(i), w_hash(i + vec2(1.0, 0.0)), f.x), mix(w_hash(i + vec2(0.0, 1.0)), w_hash(i + vec2(1.0, 1.0)), f.x), f.y);
}
vec3 w_ramp(float t){ t = clamp(t, 0.0, 1.0); return t < 0.5 ? mix(w_c3, w_c1, t * 2.0) : mix(w_c1, w_c2, t * 2.0 - 1.0); }
// uv: 0..1 across the bar, y down
vec4 skyzic_waves(vec2 uv){
  float px = 1.0 / w_size.y, x = uv.x * w_size.x / w_size.y, y = 1.0 - uv.y;
  float go = w_beats * 0.7854, drift = w_flow;
  vec3 light = vec3(0.0); float cover = 0.0;
  // colors slide slowly along the bar, so it never looks like a fixed gradient
  float hue = 0.5 + 0.5 * sin(uv.x * 5.0 - drift * 0.23 + 1.2 * sin(uv.x * 2.3 + drift * 0.11));
  float amp = w_height * w_alive;
  if (w_pattern < 2.5) x *= 2.6;

  if (w_pattern < 0.5) {
    // three deep swells, back to front, each with a lit crest
    for (int i = 0; i < 3; i++) {
      float n = float(i), k = 0.125 + n * 0.045;
      float push = n < 0.5 ? w_mid : w_bass;
      float s = sin(x * k - go * (0.8 + n * 0.25) + n * 2.1) * 0.60 + sin(x * k * 2.17 + go * (0.5 + n * 0.12) + n) * 0.25
              + (w_noise(vec2(x * k * 1.7 - go * 0.7, n * 9.0 + drift * 0.3)) - 0.5) * 0.75;
      float top = 0.10 + amp * (0.26 + 0.66 * push + 0.20 * w_beat) * (0.62 + 0.52 * s) * (1.18 - n * 0.24);
      float body = smoothstep(top + px, top - px, y);
      float depth = clamp(y / max(top, 0.05), 0.0, 1.0);
      vec3 c = w_ramp(0.10 + hue * 0.36 + n * 0.09);
      vec3 fill = c * (0.10 + 1.15 * pow(depth, 1.5));
      light = mix(light, fill, body * 0.94);
      cover = max(cover, body * (0.55 + 0.45 * depth));
      float glow = exp(-max(y - top, 0.0) * 4.5) * (1.0 - body) * (0.10 + 0.22 * w_beat);
      float crest = exp(-abs(y - top + px) * w_size.y * 0.80);
      light += c * glow * w_alive + mix(c, w_c2, 0.62) * crest * (0.55 + 0.45 * push + 0.4 * w_beat) * w_alive;
      cover = max(cover, max(crest * 0.95, glow * 1.6) * w_alive);
    }
  } else if (w_pattern < 1.5) {
    // ink in water
    vec2 q = vec2(x * 0.13 - go * 0.30, y * 0.55);
    q += (0.9 + 0.5 * w_bass) * vec2(w_noise(q * 1.5 + drift * 0.35), w_noise(q * 1.5 + 7.0 - drift * 0.3));
    float n = w_noise(q * 1.4 + 3.0) * 0.62 + w_noise(q * 3.1 - drift * 0.4) * 0.38;
    float level = 0.60 - 0.22 * amp * (0.30 + 0.70 * w_bass) - 0.05 * w_beat * amp;
    float body = smoothstep(level - 0.07, level + 0.10, n);
    float skin = exp(-abs(n - level) * 34.0), inner = exp(-abs(n - level - 0.13) * 26.0);
    vec3 c = w_ramp(0.05 + (n - level) * 1.5 + hue * 0.22);
    light = c * body * (0.30 + 0.95 * smoothstep(level, level + 0.32, n)) + mix(c, w_c2, 0.6) * (skin * (0.35 + 0.5 * w_mid + 0.5 * w_beat) + inner * 0.35 * (0.4 + w_high));
    light *= 0.15 + 0.85 * w_alive;
    cover = max(body * 0.92, skin * 0.8) * (0.20 + 0.80 * w_alive);
  } else if (w_pattern < 2.5) {
    // silk ribbons twisting around each other
    for (int i = 0; i < 4; i++) {
      float n = float(i), k = 0.085 + n * 0.014;
      float turn = x * k * 1.6 - go * (0.9 + n * 0.12) + n * 1.57;
      float env = 0.45 + 0.55 * w_noise(vec2(x * 0.06 - go * 0.25, n * 3.0));
      float push = mix(w_bass, w_mid, n / 3.0);
      float mid = 0.5 + amp * env * (0.14 + 0.30 * push) * sin(x * k - go * 0.8 + n * 1.3 + 0.8 * sin(x * 0.05 + drift * 0.25));
      float face = cos(turn), wide = (0.035 + amp * (0.10 + 0.20 * push) * env) * (0.18 + 0.82 * abs(face));
      float d = (y - mid) / wide;
      float body = smoothstep(1.0 + px / wide, 1.0 - px / wide, abs(d));
      vec3 c = w_ramp(0.05 + hue * 0.28 + n * 0.12 + 0.08 * face);
      float sheen = pow(max(1.0 - abs(d * 0.8 - face * 0.5), 0.0), 3.0);
      vec3 cloth = c * (0.22 + 0.80 * abs(face)) + mix(c, w_c2, 0.7) * sheen * (0.30 + 0.35 * w_beat + 0.25 * w_high);
      float edge = exp(-abs(abs(d) - 1.0) * wide * w_size.y * 0.9);
      light = mix(light, cloth, body * 0.88) + mix(c, w_c2, 0.6) * edge * 0.38 * (0.3 + 0.7 * w_alive);
      cover = max(cover, max(body * 0.90, edge * 0.6));
    }
    light *= 0.25 + 0.75 * w_alive; cover *= 0.35 + 0.65 * w_alive;
  } else {
    // a mirrored spectrum of thin rounded columns
    float cell = 0.26, id = floor(x / cell), f = (fract(x / cell) - 0.5) * cell;
    float at = abs(uv.x - 0.5) * 2.0;
    float band = at < 0.4 ? mix(w_bass, w_mid, at / 0.4) : mix(w_mid, w_high, (at - 0.4) / 0.6);
    float r = 0.35 + 0.65 * w_noise(vec2(id * 0.73, drift * 2.6 + w_beats * 0.5)), slow = 0.5 + 0.5 * sin(id * 0.19 - go * 0.9);
    float tall = 0.045 + amp * (band * r * 0.40 + 0.07 * slow * (0.4 + w_beat));
    float half_w = 0.078, dy = max(abs(y - 0.5) - max(tall - half_w, 0.0), 0.0);
    float d = length(vec2(f, dy)) - half_w;
    float body = smoothstep(px * 0.7, -px * 0.7, d), glow = exp(-max(d, 0.0) * 13.0) * 0.22 * (0.3 + band);
    vec3 c = w_ramp(0.10 + 0.34 * hue + 0.35 * tall);
    light = mix(c, w_c2, 0.30 * smoothstep(0.20, 0.45, tall)) * body * (0.70 + 0.55 * band) + c * glow;
    cover = max(body, glow * 1.4) * (0.40 + 0.60 * w_alive);
  }

  // hold on to color when things get bright, instead of drifting to white
  light *= w_strength; float top_ = max(max(light.r, light.g), max(light.b, 1.0)); light /= top_;
  cover = clamp(cover * min(w_strength * 1.1, 1.15), 0.0, 1.0);
  // shade sits behind the clock and the two corners, and leaves the rest of the bar vivid
  float wide = w_size.y / w_size.x, mid_ = abs(uv.x - 0.5) / wide;
  float shade = max(smoothstep(6.5, 2.0, mid_), max(smoothstep(12.0, 6.0, (1.0 - uv.x) / wide), smoothstep(6.0, 2.5, uv.x / wide)));
  shade *= w_tint;
  light *= 1.0 - shade * 0.80;
  float a = max(cover, w_solid);
  a = max(a, shade * 0.75);
  light += (w_hash(uv * w_size + fract(w_flow) * 61.0) - 0.5) / 255.0;
  return vec4(clamp(light, 0.0, 1.0) * max(cover, 0.0), a);
}
`;

const toScreen = c => c.map(v => Math.min(1, Math.max(0, v)) ** (1 / 2.2));
// A thin strip needs richer color than a whole screen: keep the highlight tinted, and the far end alive.
export const barColors = p => {
    const c1 = toScreen(p.accent), key = toScreen(p.key), deep = toScreen(p.deep);
    return { c1, c2: key.map((v, i) => v * 0.72 + c1[i] * 0.28), c3: deep.map((v, i) => v * 0.82 + c1[i] * 0.10) };
};
export const hexColor = hex => [1, 3, 5].map(i => parseInt(hex.slice(i, i + 2), 16) / 255);
// Two chosen colors, plus a darker third made from the first.
export const customColors = (a, b) => ({ c1: hexColor(a), c2: hexColor(b), c3: hexColor(a).map(v => v * 0.45) });

// Keeps the bar's motion smooth between readings. Shared by both systems.
export class WaveMotion {
    constructor() {
        this.beats = 0;
        this.flow = 0;
        this.alive = 0;
        this.now = { bass: 0, mid: 0, high: 0, beat: 0 };
        this.goal = { bass: 0, mid: 0, high: 0, beat: 0, level: 0 };
        this.bpm = 100;
    }

    // options: { playing, react: 'bass' | 'mix' | 'tempo', sensitivity, bpm }
    step(dt, { playing, react, sensitivity, bpm }) {
        dt = Math.min(dt, 0.1);
        this.bpm += ((bpm || 100) - this.bpm) * Math.min(1, dt * 2);
        this.alive += ((playing ? 1 : 0) - this.alive) * Math.min(1, dt * (playing ? 2.5 : 1.4));
        if (!playing && this.alive < 0.004)
            this.alive = 0;
        this.beats = (this.beats + dt * this.bpm / 60 * (0.25 + 0.75 * this.alive)) % 4096;
        this.flow = (this.flow + dt * (0.5 + 0.5 * this.alive)) % 4096;
        const g = this.goal;
        let want = { bass: g.bass, mid: g.mid, high: g.high, beat: g.beat };
        if (react === 'bass')
            want = { bass: g.bass, mid: g.bass * 0.75 + g.mid * 0.15, high: g.bass * 0.55, beat: g.beat };
        else if (react === 'tempo') {
            const hit = Math.exp(-(this.beats % 1) * 4);
            want = { bass: 0.30 + 0.55 * hit, mid: 0.35 + 0.30 * hit, high: 0.30 + 0.25 * hit, beat: hit * 0.8 };
        }
        for (const k of Object.keys(this.now)) {
            const v = playing ? Math.min(1, want[k] * sensitivity) : 0;
            const speed = v > this.now[k] ? 22 : k === 'beat' ? 9 : 5.5;
            this.now[k] += (v - this.now[k]) * Math.min(1, dt * speed);
        }
        return this;
    }

    get resting() {
        return this.alive === 0;
    }

    uniforms() {
        return { beats: this.beats, flow: this.flow, alive: this.alive, ...this.now };
    }
}
