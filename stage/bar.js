// The Wave Bar as a web page. Windows shows it behind the taskbar; tests use it to look at patterns.
//
// Host -> page:  skyzicBar.settings({...})  .song({...})  .playing(bool)  .sound(base64, rate)  .scale(x)  .seen(bool)
// Page -> host:  { type: 'ready' | 'song' | 'tempo' | 'load' | 'save', ... }

import { program } from './gl.js';
import { Ear, findLyrics, findPalette, loaded } from './brain.js';
import { DECLARATIONS, PATTERNS, WaveMotion, barColors, customColors, hexColor } from '../core/waves.js';

const canvas = document.getElementById('bar');
const gl = canvas.getContext('webgl2', { alpha: true, premultipliedAlpha: true, antialias: false, preserveDrawingBuffer: true });
gl.bindVertexArray(gl.createVertexArray());
const waves = program(gl, `#version 300 es
precision highp float;
${DECLARATIONS}
out vec4 o;
void main(){ vec2 uv = gl_FragCoord.xy / w_size; o = skyzic_waves(vec2(uv.x, 1.0 - uv.y)); }`, 'waves');

const FALLBACK = { c1: hexColor('#ff5a36'), c2: hexColor('#ffd9b0'), c3: hexColor('#7a1030') };
const motion = new WaveMotion();
const ear = new Ear();

function tell(message) {
    const text = JSON.stringify(message);
    window.webkit?.messageHandlers?.skyzic?.postMessage(text);
    window.chrome?.webview?.postMessage(text);
}
const state = {
    playing: false, seen: true, palette: null, tempo: 0, scale: 1, colors: { ...FALLBACK },
    settings: {
        enabled: true, pattern: 'smooth', transparency: 35, height: 100, strength: 90, tint: 35, react: 'mix', sensitivity: 100,
        bpmMode: 'auto', bpm: 110, color: 'album', colorOne: '#ff3d2e', colorTwo: '#ffd9a0', accent: null, paused: 'normal', fps: 60,
    },
};

function fit() {
    const dpr = window.devicePixelRatio || 1;
    canvas.width = Math.max(1, Math.round(innerWidth * dpr));
    canvas.height = Math.max(1, Math.round(innerHeight * dpr));
}

function goal() {
    const s = state.settings;
    if (s.color === 'custom')
        return customColors(s.colorOne, s.colorTwo);
    if (s.color === 'accent' && s.accent) {
        const c = hexColor(s.accent);
        return { c1: c, c2: c.map(v => v + (1 - v) * 0.6), c3: c.map(v => v * 0.45) };
    }
    return state.palette ? barColors(state.palette) : FALLBACK;
}

function draw() {
    const s = state.settings, values = {
        size: [canvas.width, canvas.height], pattern: Math.max(0, PATTERNS.indexOf(s.pattern)), height: s.height / 100,
        strength: s.strength / 100, solid: 1 - s.transparency / 100, tint: s.tint / 100, ...motion.uniforms(), ...state.colors,
    };
    gl.viewport(0, 0, canvas.width, canvas.height);
    gl.useProgram(waves.p);
    for (const [name, v] of Object.entries(values)) {
        const at = waves.loc[`w_${name}`];
        if (at)
            Array.isArray(v) ? v.length === 2 ? gl.uniform2fv(at, v) : gl.uniform3fv(at, v) : gl.uniform1f(at, v);
    }
    gl.drawArrays(gl.TRIANGLES, 0, 3);
    frames++;
}

let last = 0, running = false, frames = 0;
function loop(now) {
    // Hidden bars cost nothing.
    if (!state.seen) {
        running = false;
        last = 0;
        return;
    }
    const s = state.settings, every = 1000 / s.fps - 2;
    if (now - last < every) {
        requestAnimationFrame(loop);
        return;
    }
    const dt = last ? (now - last) / 1000 : 0;
    last = now;
    motion.step(dt, {
        playing: state.playing, react: s.react, sensitivity: s.sensitivity / 100,
        bpm: s.bpmMode === 'custom' ? s.bpm : state.tempo * state.scale,
    });
    const want = goal();
    for (const k of ['c1', 'c2', 'c3'])
        state.colors[k] = state.colors[k].map((v, i) => v + (want[k][i] - v) * Math.min(1, dt * 3));
    draw();
    // Stop drawing once everything has settled; the next change starts it again.
    if (!state.playing && motion.resting) {
        running = false;
        last = 0;
        return;
    }
    requestAnimationFrame(loop);
}

function wake() {
    const s = state.settings;
    canvas.classList.toggle('on', s.enabled && (state.playing || s.paused === 'flat'));
    if (!running && s.enabled && state.seen) {
        running = true;
        requestAnimationFrame(loop);
    }
}

window.skyzicBar = {
    settings: s => (Object.assign(state.settings, s), wake()),
    async song(song) {
        if (state.song?.id !== song?.id)
            state.tempo = 0;
        state.song = song;
        if (!song) {
            state.palette = null;
            return;
        }
        const palette = await findPalette(song);
        if (state.song !== song)
            return;
        state.palette = palette;
        wake();
        const lines = await findLyrics(song, tell, state.settings.online !== false);
        if (state.song === song)
            tell({ type: 'song', id: song.id, lyrics: lines.length > 0, song: { ...song, lines } });
    },
    loaded,
    playing: p => {
        state.playing = p;
        wake();
    },
    seen: s => {
        state.seen = s;
        wake();
    },
    scale: x => {
        state.scale = x;
    },
    sound: (samples, rate) => ear.hear(samples, rate, r => {
        Object.assign(motion.goal, { bass: r.bass, mid: r.mid, high: r.high, level: r.level, beat: r.beat });
        if (r.bpm && Math.round(r.bpm) !== Math.round(state.tempo))
            tell({ type: 'tempo', bpm: Math.round(r.bpm) });
        if (r.bpm)
            state.tempo = r.bpm;
    }),
    // For tests.
    state: () => ({ running, seen: state.seen, playing: state.playing, tempo: state.tempo, frames, level: motion.now.level, size: [canvas.width, canvas.height] }),
    // One exact picture, for tests.
    frame(width, height, settings, palette, moment) {
        Object.assign(state.settings, settings);
        state.palette = palette;
        state.colors = goal();
        canvas.width = width;
        canvas.height = height;
        Object.assign(motion, { beats: moment.beats, flow: moment.flow, alive: moment.alive ?? 1 });
        Object.assign(motion.now, moment);
        draw();
        return canvas.toDataURL('image/png');
    },
};
fit();
addEventListener('resize', () => (fit(), wake()));
tell({ type: 'ready' });
