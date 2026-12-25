// The download page. It shows the newest release, the real Wave Bar along the bottom, and the real show as a preview.

import { program } from './stage/gl.js';
import { DECLARATIONS, WaveMotion, hexColor } from './core/waves.js';
import { demos, demoLevels } from './core/demo.js';
import { STYLES } from './core/pick.js';

const REPO = 'https://github.com/ChickenWings-0/Skyzic';
// The app's address in the Microsoft Store, once it's published there.
const STORE = '';
const WINDOWS = /Windows NT/.test(navigator.userAgent);

const $ = selector => document.querySelector(selector);
function make(tag, props = {}, ...children) {
    const el = Object.assign(document.createElement(tag), props);
    el.append(...children);
    return el;
}

// ---- Downloads ----

const size = bytes => `${Math.round(bytes / 1048576)} MB`;
const button = (text, href) => make('p', {}, make('a', { className: 'button', href }, text));

function offer(release) {
    const box = $('#windows'), main = $('#main-download');
    const find = pattern => release.assets.find(a => pattern.test(a.name) && a.browser_download_url.startsWith(`${REPO}/releases/download/`));
    const setup = find(/setup.*\.exe$/i), zip = find(/portable.*\.zip$/i);
    if (!setup)
        return;
    const parts = [button(`Download ${release.tag_name.replace(/^v/i, '')} for Windows`, setup.browser_download_url)];
    parts.push(make('p', { className: 'small' }, `Installer, ${size(setup.size)}. It doesn't need an administrator.`));
    if (zip)
        parts.push(make('p', { className: 'small' }, 'Rather not install? ', make('a', { href: zip.browser_download_url }, 'Get the portable version'), `, ${size(zip.size)}.`));
    if (setup.digest?.startsWith('sha256:'))
        parts.push(make('p', { className: 'hash' }, 'SHA-256 of the installer: ', make('code', {}, setup.digest.slice(7).toUpperCase())));
    box.replaceChildren(...parts);
    if (WINDOWS)
        main.href = setup.browser_download_url;
    // The next step comes up as the download starts.
    for (const link of [WINDOWS && main, box.querySelector('.button')].filter(Boolean))
        link.addEventListener('click', () => {
            const note = $('#started');
            note.hidden = false;
            note.textContent = 'Your download has started. Here\'s what to do when it finishes.';
            setTimeout(() => $('#install').scrollIntoView(), 300);
        });
}

function nothingYet() {
    $('#windows').replaceChildren(
        make('p', {}, make('b', {}, "The first Windows version isn't out yet.")),
        make('p', {}, 'It will appear here. Until then, you can ', make('a', { href: `${REPO}/blob/main/docs/windows.md` }, 'build it yourself'), '.'));
    $('#main-download').textContent = 'See downloads';
}

async function downloads() {
    try {
        const answer = await fetch('https://api.github.com/repos/ChickenWings-0/Skyzic/releases/latest');
        if (answer.status === 404)
            nothingYet();
        else if (answer.ok)
            offer(await answer.json());
    } catch {
        // The plain link to GitHub stays.
    }
    if (STORE)
        $('#windows').prepend(button('Get it from the Microsoft Store', STORE));
}
if (!WINDOWS) {
    $('#main-download').textContent = 'See downloads';
    $('#heads-up').hidden = true;
}
downloads();

// ---- Previews ----

function clip(id, label) {
    const video = make('video', { src: `media/${id}.mp4`, poster: `images/${id}.jpg`, width: 1280, height: 720, muted: true, loop: true, playsInline: true, preload: 'none' });
    video.setAttribute('aria-label', label);
    return video;
}

// What to say about each look, and what its clip shows.
const looks = {
    afterglow: ['Letters melt in warm light', 'The words Burn it slow, dark against orange light'],
    chrome: ['Liquid metal for loud songs', 'Lyrics made of liquid metal'],
    eclipse: ['A black hole bends the words', 'The words The dark leans in, under a glowing black hole'],
    riot: ['Ripped posters for hard rap and punk', 'Rough black, white and red posters that cut from word to word, over a mouth full of teeth'],
    overdrive: ['Neon words over a wet city street', 'A fast drive through a city at night, with the lyrics as neon signs'],
    encore: ['Your song at a packed concert', 'A concert crowd in front of a huge screen that shows the lyrics'],
    helium: ['Balloon letters for pop and parties', 'Shiny foil balloons that spell the lyrics, in a room full of balloons'],
    darkroom: ['Photos in red light, for slow songs', 'Lyrics on photographs that hang from a wire in a red room'],
    pulse: ['A record of light, for songs without lyrics', 'An album cover turned into a glowing record'],
};
$('#looks').append(...STYLES.map(({ id, name }) => {
    const [note, alt] = looks[id];
    const look = make('button', { className: 'look' }, make('span', {}, clip(id, alt)), make('b', {}, name), note);
    look.dataset.play = id;
    return look;
}));

const show = $('#show'), sound = new Audio();
let silent = false, follow = 0;
sound.loop = true;
sound.preservesPitch = false;

// The show runs its own clock. It starts the music when it's ready, and then keeps to it.
function accompany(page) {
    const state = page.skyzic?.state();
    if (!state?.style || !state.position)
        return;
    const file = `media/${Object.keys(demos).find(id => demos[id].title === state.song)}.m4a`;
    if (!sound.src.endsWith(file) || sound.muted !== silent) {
        if (!sound.src.endsWith(file))
            sound.src = file;
        sound.currentTime = state.position;
        sound.muted = silent;
        sound.play().catch(() => {});
    } else if (!sound.paused && sound.readyState > 2) {
        page.skyzic.clock({ position: sound.currentTime, playing: true });
    }
}

function play(style) {
    // Phones only allow sound that starts with a tap, so it starts now, unheard until the show is ready.
    sound.src = `media/${style}.m4a`;
    sound.muted = true;
    sound.play().catch(() => {});
    const frame = make('iframe', { src: `stage/index.html?demo=${style}&keep`, title: 'Skyzic preview' });
    const close = make('button', { onclick: () => show.close() }, 'Close');
    const mute = make('button', { onclick: () => {
        silent = !silent;
        mute.textContent = silent ? 'Sound on' : 'Sound off';
        frame.contentWindow.focus();
    } }, silent ? 'Sound on' : 'Sound off');
    frame.onload = () => {
        const page = frame.contentWindow;
        // The show asks its host to close it, as it would in the app.
        page.webkit = { messageHandlers: { skyzic: { postMessage: text => JSON.parse(text).type === 'close' && show.close() } } };
        page.focus();
        follow = setInterval(() => accompany(page), 250);
    };
    show.replaceChildren(frame, make('div', {}, mute, close));
    show.showModal();
    clips();
    show.requestFullscreen?.().catch(() => {});
}
show.addEventListener('close', () => {
    clearInterval(follow);
    sound.pause();
    clips();
    show.replaceChildren();
    if (document.fullscreenElement)
        document.exitFullscreen();
});
document.addEventListener('fullscreenchange', () => {
    if (!document.fullscreenElement && show.open)
        show.close();
});

document.addEventListener('click', async e => {
    const target = e.target.closest('[data-play], [data-copy]');
    if (target?.dataset.play)
        play(target.dataset.play);
    if (target?.dataset.copy) {
        const code = document.getElementById(target.dataset.copy);
        try {
            await navigator.clipboard.writeText(code.textContent);
            target.textContent = 'Copied';
        } catch {
            getSelection().selectAllChildren(code);
            target.textContent = 'Press Ctrl+C';
        }
        setTimeout(() => {
            target.textContent = 'Copy';
        }, 1800);
    }
});

// ---- Moving pictures ----

// Only the clips in view play, and never behind the show.
let moving = !matchMedia('(prefers-reduced-motion: reduce)').matches;
const inView = new Set();
function clips() {
    for (const video of document.querySelectorAll('video'))
        moving && !show.open && inView.has(video) ? video.play().catch(() => {}) : video.pause();
}
const watch = new IntersectionObserver(entries => {
    entries.forEach(e => inView[e.isIntersecting ? 'add' : 'delete'](e.target));
    clips();
}, { threshold: 0.3 });
document.querySelectorAll('video').forEach(v => watch.observe(v));

// ---- Wave Bar ----

function waves() {
    const box = $('#waves'), canvas = box.querySelector('canvas'), toggle = $('#waves-toggle');
    const gl = canvas.getContext('webgl2', { alpha: true, premultipliedAlpha: true, antialias: false });
    if (!gl)
        return;
    gl.bindVertexArray(gl.createVertexArray());
    const { p, loc } = program(gl, `#version 300 es
precision highp float;
${DECLARATIONS}
out vec4 o;
void main(){ vec2 uv = gl_FragCoord.xy / w_size; o = skyzic_waves(vec2(uv.x, 1.0 - uv.y)); }`, 'waves');
    const motion = new WaveMotion(), song = demos.afterglow;
    let last = 0;
    const draw = now => {
        if (!moving || document.hidden || show.open) {
            last = 0;
            if (moving)
                setTimeout(() => requestAnimationFrame(draw), 400);
            return;
        }
        requestAnimationFrame(draw);
        if (now - last < 15)
            return;
        const dt = last ? (now - last) / 1000 : 0;
        last = now;
        const width = Math.round(canvas.clientWidth * devicePixelRatio), height = Math.round(canvas.clientHeight * devicePixelRatio);
        if (canvas.width !== width || canvas.height !== height)
            Object.assign(canvas, { width, height });
        // The loudest part of the preview song, over and over.
        Object.assign(motion.goal, demoLevels(song, 13 + now / 1000 % 10));
        motion.step(dt, { playing: true, react: 'mix', sensitivity: 1, bpm: song.bpm });
        gl.viewport(0, 0, width, height);
        gl.useProgram(p);
        const values = {
            size: [width, height], pattern: 0, height: 1, strength: 1, solid: 0, tint: 0, ...motion.uniforms(),
            c1: hexColor('#ff5a36'), c2: hexColor('#ffd9b0'), c3: hexColor('#7a1030'),
        };
        for (const [name, v] of Object.entries(values)) {
            const at = loc[`w_${name}`];
            if (at)
                Array.isArray(v) ? v.length === 2 ? gl.uniform2fv(at, v) : gl.uniform3fv(at, v) : gl.uniform1f(at, v);
        }
        gl.drawArrays(gl.TRIANGLES, 0, 3);
    };
    const label = () => {
        toggle.textContent = moving ? 'Pause motion' : 'Play motion';
        canvas.style.visibility = moving ? '' : 'hidden';
    };
    toggle.onclick = () => {
        moving = !moving;
        label();
        clips();
        if (moving)
            requestAnimationFrame(draw);
    };
    box.hidden = false;
    label();
    if (moving)
        requestAnimationFrame(draw);
}
waves();
