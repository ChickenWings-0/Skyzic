// The Stage page. The host window tells it what's playing; it tells the host when to close.
//
// Host -> page:  skyzic.song({...})  .nothing()  .clock({...})  .levels([...]) or .sound(base64, rate)  .leave()
// Page -> host:  { type: 'ready' | 'close' | 'nudge' | 'learned' | 'warning' | 'error', ... }

import { giveBack } from './gl.js';
import { Renderer } from './renderer.js';
import { compose, titleCard } from '../core/compose.js';
import { STYLES, pickStyle } from '../core/pick.js';
import { paletteFromPixels, paletteFromSeed, seedOf } from '../core/palette.js';
import { demos, demoLevels } from '../core/demo.js';
import { Build, SHAPES, HEARD, RATE } from '../core/build.js';
import { linesToLatin } from '../core/latin.js';
import { Learner } from '../core/learn.js';
import { Ear } from './brain.js';
import afterglow from './styles/afterglow.js';
import chrome from './styles/chrome.js';
import eclipse from './styles/eclipse.js';
import riot from './styles/riot.js';
import overdrive from './styles/overdrive.js';
import encore from './styles/encore.js';
import helium from './styles/helium.js';
import darkroom from './styles/darkroom.js';
import pulse from './styles/pulse.js';

const styles = { afterglow, chrome, eclipse, riot, overdrive, encore, helium, darkroom, pulse };
const order = STYLES.map(s => s.id);
const params = new URLSearchParams(location.search);
const canvas = document.getElementById('stage');
const note = document.getElementById('note');
const reduced = matchMedia('(prefers-reduced-motion: reduce)');
const still = { bass: 0, mid: 0, high: 0, level: 0, beat: 0 };
// Seconds for a song to melt away, and for the next one to appear.
const OUT = 0.65, IN = 0.6;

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

const cannot = name => `<b>${styles[name].name}</b> doesn't work on this graphics card.`;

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
        this.ticket = 0;
        this.swapping = false;
        this.loading = 0;
        this.pictures = 0;
        this.changedAt = -1e9;
        this.broken = new Set();
        this.quality = new Map();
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
        // The clock may already be the next song's.
        if (this.swapping)
            return this.shown += Math.min(dt, 0.1);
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

    // Shows a song. Gives false if another one came in the meantime.
    async setSong(song) {
        const ticket = ++this.ticket;
        if (this.song && this.song.id !== song.id)
            this.learned();
        const image = await loadImage(song.art);
        if (ticket !== this.ticket)
            return false;
        const fresh = this.song?.id !== song.id;
        const cover = image && this.renderer.readArt(image);
        const palette = song.plain ? null : (cover && paletteFromPixels(cover.small, 4)) ?? paletteFromSeed(seedOf(`${song.artist}/${song.title}`));
        if (fresh && this.song && !this.swapping) {
            // The old song melts away while the new one gets ready.
            this.swapping = true;
            this.changedAt = performance.now();
        }
        const wait = this.swapping ? Math.max(0, this.changedAt + OUT * 1000 - performance.now()) : 0;
        await Promise.all([this.prepare(song, palette), new Promise(done => setTimeout(done, wait))]);
        // Again, in case another look was asked for while the old song faded.
        const name = await this.prepare(song, palette);
        if (ticket !== this.ticket)
            return false;
        if (!this.song)
            this.openedAt = performance.now();
        if (this.swapping)
            this.changedAt = performance.now();
        this.swapping = false;
        this.palette = palette;
        this.renderer.setArt(cover ?? this.renderer.readArt(null, palette));
        this.song = song;
        this.idleSince = performance.now();
        this.demo = song.demo ?? null;
        if (fresh)
            this.learner = song.demo || song.idle ? null : new Learner();
        this.restage(name, fresh);
        return true;
    }

    // Songs without lyrics get Pulse. The others get the look that was asked for, or the one that suits them best.
    choose(song, palette) {
        const wanted = song.demo ? song.style : !song.lines?.length ? 'pulse' : this.pinned;
        return wanted && !this.broken.has(wanted) ? wanted : pickStyle(song, palette, this.broken);
    }

    // Decides on a look and gets it ready. If this graphics card can't draw it, another one takes its place.
    async prepare(song, palette) {
        for (;;) {
            const name = this.choose(song, palette);
            if (!name)
                throw new Error('This graphics card can\'t draw any of the looks.');
            this.loading++;
            try {
                await this.renderer.prepare(styles[name]);
                // Another one may have been asked for in the meantime.
                if (name === this.choose(song, palette))
                    return name;
            } catch (error) {
                this.broken.add(name);
                tell({ type: 'warning', message: `${styles[name].name} doesn't work here. ${error.message}` });
            } finally {
                this.loading--;
            }
        }
    }

    restage(name, withTitle) {
        const { song } = this;
        if (name !== this.styleName)
            giveBack();
        this.styleName = name;
        this.style = styles[name];
        this.colors = this.palette ? this.style.tint(this.palette) : this.style.colors;
        this.show = compose(song, this.latin ? linesToLatin(song.lines) : song.lines, name, song.profile);
        this.renderer.quality = this.quality.get(name) ?? 1;
        this.renderer.clearLines();
        this.pictures = 0;
        this.wantTitle = withTitle;
        if (withTitle || !this.build)
            this.build = new Build(this.show.seed);
    }

    // null goes back to the look picked for the song.
    async setStyle(name) {
        this.pinned = name;
        const { song, palette } = this;
        if (!song)
            return;
        if (song.demo)
            return playDemo(name ?? song.style);
        if (!song.lines?.length)
            return say('No synced lyrics for this song, so Pulse stays on.');
        say(`<b>${styles[this.choose(song, palette)].name}</b>`);
        const next = await this.prepare(song, palette);
        if (this.broken.has(name))
            say(cannot(name));
        if (song === this.song && !this.swapping && next !== this.styleName)
            this.restage(next, false);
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
        // A slow first picture doesn't cut the entrance short.
        if (this.pictures++ < 3 && !this.swapping) {
            const lost = Math.max(0, now - (this.drawnAt ?? now) - 50);
            this.changedAt += lost;
            this.openedAt += lost;
        }
        const since = (now - this.changedAt) / 1000;
        const motion = this.styleName === 'pulse' ? this.build.step(this.levelsNow, (now - (this.drawnAt ?? now)) / 1000, { calm: this.calm, playing: this.time.playing, title: !!this.title && t >= this.title.from - 2 && t < this.title.to }) : {};
        this.drawnAt = now;
        renderer.render({
            style: this.style, colors: this.colors, show: this.show, t, title: this.title,
            levels: this.levelsNow, motion, calm: this.calm, drift: this.drift, opened: (now - this.openedAt) / 1000,
            drain: this.leaving ? Math.min(1, (now - this.leaving) / 700) : 0,
            fade: this.swapping ? Math.max(0, 1 - since / OUT) : Math.min(1, since / IN),
        });
    }
}

async function start() {
    const loaded = await Promise.all(Object.values(styles).flatMap(s => s.faces ?? [s.font]).map(font =>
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

    window.playDemo = async name => {
        const demo = demos[name];
        if (!await stage.setSong({ ...demo, id: `demo-${name}`, plain: !demo.art, style: name, demo }))
            return;
        if (stage.broken.has(name))
            say(cannot(name), 5000);
        // It starts once its picture is ready.
        stage.time = { at: performance.now(), position: 0, playing: true, offset: 0 };
        stage.shown = 0;
        stage.openedAt = performance.now();
    };
    // Gets a look and a cover ready for a script. Gives the colors.
    const dress = async (style, art) => {
        await renderer.prepare(style);
        const image = await loadImage(art), cover = image && renderer.readArt(image);
        const palette = cover && paletteFromPixels(cover.small, 4), colors = palette ? style.tint(palette) : style.colors;
        renderer.setArt(cover ?? renderer.readArt(null, colors));
        return colors;
    };
    const ear = new Ear();
    window.skyzic = {
        song: s => stage.setSong(s).catch(fail),
        nothing: () => stage.setSong({ id: 'nothing', title: 'Play something', artist: 'Your screen will follow', duration: 0, lines: [], idle: true }).catch(fail),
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
                    stage.restage(stage.styleName, false);
            }
        },
        leave, say,
        // For the scripts in tools/: exact frames, and honest timing of the graphics card.
        async frame(name, t, { art = null, opened = 99, song = null, drain = 0, from = 0, to = 0, morph = 1, open = 0, since = 9, lift = 0, around = 0, dawn = 1, calm = false } = {}) {
            const demo = song ?? demos[name], style = styles[name];
            stage.time.playing = false;
            const colors = await dress(style, art ?? demo.art);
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
            renderer.render({ style, colors, show, t, title, opened, drain, calm: !!calm, levels: demoLevels(demos[name], t), motion: name === 'pulse' ? pose() : {} });
            return canvas.toDataURL('image/png');
        },
        // A stretch of a demo, frame by frame. "see" gets every one of them.
        async film(name, from, to, fps, see, { calm = false } = {}) {
            const demo = demos[name], style = styles[name], show = compose(demo, demo.lines, name), title = titleCard(show, 1.3);
            stage.time.playing = false;
            const colors = await dress(style, demo.art);
            renderer.clearLines();
            for (let i = 0; from + i / fps < to; i++) {
                const t = from + i / fps, line = title && t >= title.from && t < title.to ? title : show.lines.find(l => t >= l.from && t < l.to);
                renderer.layoutNow(style, line);
                renderer.render({ style, colors, show, t, title, calm, levels: demoLevels(demo, t) });
                await see(canvas, i, t);
            }
        },
        async bench(name, frames = 80) {
            const demo = demos[name], style = styles[name], show = compose(demo, demo.lines, name);
            await dress(style, null);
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
            title: stage.title?.text ?? null, open: +(stage.build?.open ?? 0).toFixed(2), shape: SHAPES[stage.build?.to ?? 0].name, bursts: stage.build?.drops ?? 0, quality: renderer.quality, broken: [...stage.broken], playing: stage.time.playing,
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
            stage.setStyle(pick).catch(fail);
        } else if (e.key === '0') {
            stage.setStyle(null).catch(fail);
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

    // Can't keep 50 frames a second? Draw this look softer rather than stutter.
    let seen = 0, slow = 0, frames = 0, sharp = 0, slowScreen = false;
    const adapt = dt => {
        seen += Math.min(dt, 500);
        slow += dt > 21 ? Math.min(dt, 500) : 0;
        frames++;
        // Loading a look is slow too, but softer pictures don't help with that.
        const loading = stage.loading || stage.pictures < 3;
        if (seen < 1200 && !loading)
            return;
        const each = seen / frames, { quality } = renderer;
        if (slow > seen * 0.6 && !slowScreen && !loading) {
            if (quality === 1)
                sharp = each;
            if (quality > 0.45) {
                renderer.quality = +(quality * (each > 45 ? 0.61 : 0.78)).toFixed(3);
                stage.quality.set(stage.styleName, renderer.quality);
            } else if (each > sharp * 0.93) {
                // Softer didn't help, so it's the screen that doesn't show more frames.
                slowScreen = true;
                renderer.quality = 1;
                stage.quality.clear();
            }
        }
        seen = slow = frames = 0;
    };
    const loop = now => {
        const dt = loop.last ? now - loop.last : 0;
        loop.last = now;
        if (dt && dt < 500 && gaps.push(dt) > 900)
            gaps.shift();
        if (dt)
            adapt(dt);
        stage.draw(now);
        requestAnimationFrame(loop);
    };
    requestAnimationFrame(loop);
    if (params.get('demo'))
        playDemo(order.includes(params.get('demo')) ? params.get('demo') : 'afterglow').catch(fail);
    tell({ type: 'ready' });
}

start().catch(fail);
