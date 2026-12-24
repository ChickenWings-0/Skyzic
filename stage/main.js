// The Stage page. The host window tells it what's playing; it tells the host when to close.
//
// Host -> page:  skyzic.song({...})  .nothing()  .clock({...})  .levels([...]) or .sound(base64, rate)  .leave()
// Page -> host:  { type: 'ready' | 'close' | 'nudge' | 'learned' | 'error', ... }

import { Renderer } from './renderer.js';
import { compose, pickStyle, titleCard } from '../core/compose.js';
import { paletteFromPixels, paletteFromSeed, seedOf } from '../core/palette.js';
import { demos, demoLevels } from '../core/demo.js';
import { Build, SHAPES, HEARD, RATE } from '../core/build.js';
import { linesToLatin } from '../core/latin.js';
import { Learner } from '../core/learn.js';
import { Ear } from './brain.js';
import afterglow from './styles/afterglow.js';
import chrome from './styles/chrome.js';
import eclipse from './styles/eclipse.js';
import pulse from './styles/pulse.js';

const styles = { afterglow, chrome, eclipse, pulse };
const order = Object.keys(styles);
const params = new URLSearchParams(location.search);
const canvas = document.getElementById('stage');
const note = document.getElementById('note');
const reduced = matchMedia('(prefers-reduced-motion: reduce)');
const still = { bass: 0, mid: 0, high: 0, level: 0, beat: 0 };

function tell(message) {
    const text = JSON.stringify(message);
    if (window.webkit?.messageHandlers?.skyzic)
        window.webkit.messageHandlers.skyzic.postMessage(text);
    else
        window.chrome?.webview?.postMessage(text);
}

function fail(error) {
    const box = document.getElementById('error');
    box.style.display = 'grid';
    box.textContent = `Stage couldn't start.\n\n${error.message}`;
    tell({ type: 'error', message: error.message });
}

let noteTimer = 0;
function say(html, ms = 2200) {
    note.innerHTML = html;
    note.classList.add('on');
    clearTimeout(noteTimer);
    noteTimer = setTimeout(() => note.classList.remove('on'), ms);
}

function loadImage(url) {
    return new Promise(resolve => {
        if (!url)
            return resolve(null);
        const img = new Image();
        img.onload = () => resolve(img);
        img.onerror = () => resolve(null);
        img.src = url;
    });
}

class Stage {
    constructor(renderer) {
        this.renderer = renderer;
        this.song = null;
        this.show = null;
        this.pinned = null;
        this.levelsNow = { ...still };
        this.levelsGoal = { ...still };
        this.time = { at: performance.now(), position: 0, playing: false, offset: 0 };
        this.shown = 0;
        this.openedAt = performance.now();
        this.leaving = 0;
        this.changedAt = -1e9;
        this.demo = null;
        this.calmChoice = null;
        this.stay = false;
        this.latin = true;
        this.drift = 0;
        this.delay = 0;
        this.late = [];
        this.learner = null;
    }

    get calm() {
        return this.calmChoice ?? reduced.matches;
    }

    // Where the song is now. Small disagreements with the player are smoothed out, big ones are jumps.
    position(now) {
        if (this.song?.idle) {
            // Nothing is playing, so there's no player to follow.
            this.shown = (now - this.idleSince) / 1000;
            return this.shown;
        }
        const c = this.time;
        const goal = c.position + (c.playing ? (now - c.at) / 1000 : 0) + c.offset;
        const dt = this.lastNow ? (now - this.lastNow) / 1000 : 0;
        this.lastNow = now;
        if (!c.playing)
            this.drift += Math.min(dt, 0.1);
        const guess = this.shown + (c.playing ? dt : 0);
        const gap = goal - guess;
        this.shown = Math.abs(gap) > 0.25 ? goal : guess + gap * Math.min(1, dt * 4);
        return this.shown;
    }

    // Hold sound back by the speaker's delay, so motion lands with what's heard.
    hear(reading) {
        const now = performance.now(), { bass, mid, high, level, beat } = reading;
        this.late.push({ at: now + this.delay * 1000, levels: { bass, mid, high, level, beat } });
        if (this.time.playing)
            this.learner?.add(this.time.position + (now - this.time.at) / 1000, reading);
    }

    // Tell the host what was learned about the song that just ended.
    learned() {
        const { song } = this, profile = this.learner?.profile(song?.duration);
        this.learner = null;
        if (profile)
            tell({ type: 'learned', id: song.id, profile });
    }

    async setSong(song) {
        const ticket = this.ticket = (this.ticket ?? 0) + 1;
        if (this.song && this.song.id !== song.id)
            this.learned();
        const image = await loadImage(song.art);
        if (ticket !== this.ticket)
            return;
        const fresh = !this.song || this.song.id !== song.id;
        if (fresh && this.song)
            await new Promise(done => {
                // The old song melts away before the new one arrives.
                this.changedAt = performance.now();
                setTimeout(done, 650);
            });
        if (ticket !== this.ticket)
            return;
        const seed = seedOf(`${song.artist}/${song.title}`);
        const pixels = image ? this.renderer.setArt(image, null) : null;
        this.palette = song.plain ? null : (pixels && paletteFromPixels(pixels, 4)) ?? paletteFromSeed(seed);
        if (!image)
            this.renderer.setArt(null, this.palette);
        this.song = song;
        this.idleSince = performance.now();
        this.demo = song.demo ?? null;
        if (fresh)
            this.learner = song.demo || song.idle ? null : new Learner();
        this.restage(fresh);
    }

    restage(withTitle) {
        const { song } = this;
        const auto = song.style ?? pickStyle(song.lines, song.profile);
        this.styleName = song.lines?.length ? this.pinned ?? auto : 'pulse';
        this.style = styles[this.styleName];
        this.colors = this.palette ? this.style.tint(this.palette) : this.style.colors;
        this.show = compose(song, this.latin ? linesToLatin(song.lines) : song.lines, this.styleName, song.profile);
        this.renderer.clearLines();
        this.renderer.compile(this.style);
        this.wantTitle = withTitle;
        if (withTitle || !this.build)
            this.build = new Build(this.show.seed);
    }

    setStyle(name) {
        this.pinned = name;
        if (!this.song)
            return;
        if (this.song.demo)
            return playDemo(name);
        this.restage(false);
        if (!this.song.lines?.length && name !== 'pulse')
            say('No synced lyrics for this song, so Pulse stays on.');
        else
            say(`<b>${this.style.name}</b>`);
    }

    draw(now) {
        const { renderer } = this;
        if (!this.show) {
            renderer.gl.bindFramebuffer(renderer.gl.FRAMEBUFFER, null);
            renderer.gl.clearColor(0, 0, 0, 1);
            renderer.gl.clear(renderer.gl.COLOR_BUFFER_BIT);
            return;
        }
        let t = this.position(now);
        if (this.demo) {
            if (t > this.song.duration)
                this.time = { ...this.time, position: 0, at: now };
            this.levelsGoal = demoLevels(this.demo, t);
        }
        if (this.wantTitle) {
            this.wantTitle = false;
            const opening = Math.max(0, 1.3 - (now - this.openedAt) / 1000);
            this.title = titleCard(this.show, t + opening, { stay: !!this.song.idle });
        }
        while (this.late.length && this.late[0].at <= now)
            this.levelsGoal = this.late.shift().levels;
        const k = this.demo ? 1 : 0.5;
        for (const key of Object.keys(still)) {
            const goal = this.time.playing ? this.levelsGoal[key] : 0;
            this.levelsNow[key] += (goal - this.levelsNow[key]) * (goal > this.levelsNow[key] ? Math.max(k, 0.7) : k);
        }
        renderer.prefetch(this.style, this.show, this.title, t);
        const swap = (now - this.changedAt) / 1000;
        const motion = this.styleName === 'pulse' ? this.build.step(this.levelsNow, (now - (this.drawnAt ?? now)) / 1000, { calm: this.calm, playing: this.time.playing, title: !!this.title && t >= this.title.from - 2 && t < this.title.to }) : {};
        this.drawnAt = now;
        renderer.render({
            style: this.style, colors: this.colors, show: this.show, t, title: this.title,
            levels: this.levelsNow, motion, calm: this.calm, drift: this.drift, opened: (now - this.openedAt) / 1000,
            drain: this.leaving ? Math.min(1, (now - this.leaving) / 700) : 0,
            fade: swap < 0.65 ? 1 - swap / 0.65 : Math.min(1, (swap - 0.65) / 0.6),
        });
    }
}

async function start() {
    const loaded = await Promise.all(Object.values(styles).map(({ font }) =>
        document.fonts.load(`${font.style ?? 'normal'} ${font.weight ?? 400} 100px "${font.family}"`)));
    if (loaded.some(f => f.length === 0))
        throw new Error('A font file is missing from stage/fonts.');

    const fit = () => {
        const dpr = window.devicePixelRatio || 1;
        canvas.width = Number(params.get('w')) || Math.round(innerWidth * dpr);
        canvas.height = Number(params.get('h')) || Math.round(innerHeight * dpr);
    };
    fit();
    addEventListener('resize', fit);
    const renderer = new Renderer(canvas);
    const stage = new Stage(renderer);
    const leave = () => {
        if (stage.leaving)
            return;
        stage.leaving = performance.now();
        stage.learned();
        setTimeout(() => tell({ type: 'close' }), stage.calm ? 60 : 640);
    };

    window.playDemo = name => {
        const demo = demos[name];
        stage.time = { at: performance.now(), position: 0, playing: true, offset: 0 };
        stage.shown = 0;
        stage.openedAt = performance.now();
        return stage.setSong({ ...demo, id: `demo-${name}`, plain: !demo.art, style: name, demo });
    };
    const ear = new Ear();
    window.skyzic = {
        song: s => stage.setSong(s),
        nothing: () => stage.setSong({ id: 'nothing', title: 'Play something', artist: 'Your screen will follow', duration: 0, lines: [], idle: true }),
        clock: ({ delay = 0, ...c }) => {
            stage.delay = delay;
            Object.assign(stage.time, c, { at: performance.now() });
        },
        levels: ([bass, mid, high, level, beat]) => {
            stage.levelsGoal = { bass, mid, high, level, beat };
        },
        sound: (samples, rate) => ear.hear(samples, rate, r => stage.hear(r)),
        settings: s => {
            if ('style' in s)
                stage.pinned = order.includes(s.style) ? s.style : null;
            if ('calm' in s)
                stage.calmChoice = s.calm ? true : null;
            if ('stay' in s)
                stage.stay = s.stay;
            if ('latin' in s && s.latin !== stage.latin) {
                stage.latin = s.latin;
                if (stage.song)
                    stage.restage(false);
            }
        },
        leave, say,
        // For tools/shoot.js: exact frames, and honest timing of the graphics card.
        async frame(name, t, { art = null, opened = 99, song = null, drain = 0, from = 0, to = 0, morph = 1, open = 0, since = 9, lift = 0, around = 0, dawn = 1 } = {}) {
            const demo = song ?? demos[name];
            stage.time.playing = false;
            const image = await loadImage(art ?? demo.art);
            const pixels = image ? renderer.setArt(image, null) : null;
            const style = styles[name];
            const palette = pixels ? paletteFromPixels(pixels, 4) : null;
            const colors = palette ? style.tint(palette) : style.colors;
            if (!image)
                renderer.setArt(null, colors);
            const show = compose(demo, demo.lines, name);
            const title = titleCard(show, 1.3);
            const line = title && t >= title.from && t < title.to ? title : show.lines.find(l => t >= l.from && t < l.to);
            // Pulse held in one exact position, with the sound it would just have heard.
            const pose = () => {
                const heard = new Float32Array(HEARD * 4), cam = SHAPES[to].cam.map((v, i) => SHAPES[from].cam[i] + (v - SHAPES[from].cam[i]) * morph);
                for (let i = 0; i < HEARD; i++) {
                    const l = demoLevels(demos[name], Math.max(0, t - i / RATE));
                    heard.set([l.bass, l.mid, l.high, l.level], i * 4);
                }
                return { uDawn: dawn, uOpen: open, uSince: since, uFrom: from, uTo: to, uMorph: morph, uTravel: t * 0.8, uLift: lift, uKick: 0, uCam: [cam[0] + around, ...cam.slice(1)], uHeard: heard, uPunch: since < 4 ? Math.exp(-since * 3.2) : 0 };
            };
            renderer.clearLines();
            renderer.layoutNow(style, line);
            renderer.render({ style, colors, show, t, title, opened, drain, levels: demoLevels(demos[name], t), motion: name === 'pulse' ? pose() : {} });
            return canvas.toDataURL('image/png');
        },
        async bench(name, frames = 80) {
            const demo = demos[name], style = styles[name], show = compose(demo, demo.lines, name);
            renderer.setArt(null, style.colors);
            for (const l of show.lines)
                renderer.layoutNow(style, l);
            const cost = [], build = new Build(1);
            for (let i = 0; i < frames; i++) {
                const a = performance.now(), t = demo.duration * i / frames;
                const motion = name === 'pulse' ? build.step(demoLevels(demo, t), 0.1) : {};
                renderer.render({ style, colors: style.colors, show, t, levels: demoLevels(demo, t), motion });
                renderer.finish();
                cost.push(performance.now() - a);
            }
            cost.sort((a, b) => a - b);
            const at = q => +cost[Math.min(frames - 1, Math.floor(q * frames))].toFixed(2);
            return { style: name, size: `${canvas.width}x${canvas.height}`, median: at(0.5), p95: at(0.95), worst: at(1) };
        },
        state: () => ({
            song: stage.song?.title ?? null, style: stage.styleName ?? null, position: +stage.shown.toFixed(3),
            lines: stage.show?.lines.length ?? 0, drops: stage.show?.drops.length ?? 0, levels: stage.levelsNow,
            title: stage.title?.text ?? null, open: +(stage.build?.open ?? 0).toFixed(2), shape: SHAPES[stage.build?.to ?? 0].name, bursts: stage.build?.drops ?? 0, quality: renderer.quality, playing: stage.time.playing,
            line: stage.show?.lines.find(l => stage.shown >= l.from && stage.shown < l.to)?.text ?? null,
            ready: [...renderer.lines.values()].filter(e => e.box).length, gaps: summary(),
        }),
    };

    const gaps = [];
    const summary = () => {
        const g = [...gaps].sort((a, b) => a - b);
        return g.length ? { frames: g.length, mean: +(g.reduce((a, b) => a + b, 0) / g.length).toFixed(2), median: +g[g.length >> 1].toFixed(2), p99: +g[Math.floor(g.length * 0.99)].toFixed(2), worst: +g.at(-1).toFixed(2) } : null;
    };
    if (params.has('manual')) {
        tell({ type: 'ready' });
        return;
    }

    // Anything closes the show, unless it's set to stay. Then only Escape does.
    const touched = () => {
        if (!armed())
            return;
        if (stage.stay)
            say('Press <b>Esc</b> to close');
        else
            leave();
    };
    // A nudge of the mouse closes it, but not the tiny jitter of a desk being bumped.
    let moved = 0, lastX = null, lastY = null;
    const armed = () => performance.now() - stage.openedAt > 1200;
    if (!params.has('keep')) {
        addEventListener('pointermove', e => {
            if (lastX !== null && armed())
                moved += Math.hypot(e.screenX - lastX, e.screenY - lastY);
            [lastX, lastY] = [e.screenX, e.screenY];
            if (moved > 40 && !stage.stay)
                leave();
        });
        setInterval(() => {
            moved *= 0.5;
        }, 500);
    }
    addEventListener('pointerdown', touched);
    addEventListener('keydown', e => {
        if (['Shift', 'Control', 'Alt', 'Meta', 'Super', 'CapsLock'].includes(e.key) || e.repeat && !['[', ']'].includes(e.key))
            return;
        const pick = order[Number(e.key) - 1];
        if (pick) {
            stage.setStyle(pick);
        } else if (e.key === '0') {
            stage.setStyle(null);
        } else if (e.key === '[' || e.key === ']') {
            tell({ type: 'nudge', by: e.key === ']' ? 0.05 : -0.05 });
        } else if (e.key.startsWith('Audio') || e.key.startsWith('Media') || e.key.startsWith('Brightness')) {
            // Volume and media keys shouldn't end the show.
        } else if (e.key === 'Escape') {
            leave();
        } else {
            touched();
        }
    });

    let slow = 0, checked = 0;
    const loop = now => {
        const dt = loop.last ? now - loop.last : 0;
        loop.last = now;
        if (dt && dt < 500) {
            if (gaps.push(dt) > 900)
                gaps.shift();
            slow = dt > 21 ? slow + 1 : slow;
            if (++checked === 90) {
                // Can't keep 50 frames a second? Draw a little softer rather than stutter.
                if (slow > 45 && renderer.quality > 0.45)
                    renderer.quality = +(renderer.quality * 0.78).toFixed(3);
                slow = checked = 0;
            }
        }
        stage.draw(now);
        requestAnimationFrame(loop);
    };
    requestAnimationFrame(loop);
    if (params.get('demo'))
        await playDemo(order.includes(params.get('demo')) ? params.get('demo') : 'afterglow');
    tell({ type: 'ready' });
}

start().catch(fail);
