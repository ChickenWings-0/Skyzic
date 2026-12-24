// Makes the website's sound and moving pictures from the app's own files, and saves them in site/media.
// Needs Edge or Chrome, and ffmpeg. Only run it again after changing the demo songs, tools/music.js or a style.
// Usage: node tools/media.mjs [music|clips] [style]

import { spawn } from 'node:child_process';
import { createReadStream, existsSync, mkdirSync, mkdtempSync, rmSync, statSync } from 'node:fs';
import { createServer } from 'node:http';
import { tmpdir } from 'node:os';
import { dirname, extname, join, normalize } from 'node:path';
import { fileURLToPath } from 'node:url';

const root = join(dirname(fileURLToPath(import.meta.url)), '..'), out = join(root, 'site', 'media');
const [what, only] = process.argv.slice(2), STYLES = ['afterglow', 'chrome', 'eclipse', 'pulse'].filter(s => !only || s === only);
const FPS = 30, W = 1280, H = 720;
// The part of each demo that loops on the page, in seconds.
const CLIPS = { afterglow: [12.8, 19.4], chrome: [5.0, 11.2], eclipse: [14.3, 22.4], pulse: [8.2, 15.2] };
// Thousands of moving points barely compress, so Pulse is smaller and a little softer.
const POINTS = ['-vf', 'scale=960:-2:flags=area,hqdn3d=3:3:6:6', '-crf', '33'];
const browser = [process.env.BROWSER, 'C:/Program Files (x86)/Microsoft/Edge/Application/msedge.exe', 'C:/Program Files/Google/Chrome/Application/chrome.exe', '/usr/bin/google-chrome', '/usr/bin/chromium-browser'].find(f => f && existsSync(f));
if (!browser)
    throw new Error('Set BROWSER to the path of Edge or Chrome.');
mkdirSync(out, { recursive: true });

const types = { '.html': 'text/html', '.js': 'text/javascript', '.jpg': 'image/jpeg', '.woff2': 'font/woff2' };
const server = createServer((ask, answer) => {
    const file = join(root, normalize(decodeURIComponent(new URL(ask.url, 'http://x').pathname)));
    if (!file.startsWith(root) || !existsSync(file) || !statSync(file).isFile())
        return answer.writeHead(404).end();
    answer.writeHead(200, { 'content-type': types[extname(file)] ?? 'application/octet-stream' });
    createReadStream(file).pipe(answer);
});
await new Promise(done => server.listen(0, '127.0.0.1', done));
const base = `http://127.0.0.1:${server.address().port}`, profile = mkdtempSync(join(tmpdir(), 'skyzic-media-'));
const app = spawn(browser, ['--headless=new', '--remote-debugging-port=0', '--mute-audio', '--no-first-run', `--user-data-dir=${profile}`, `${base}/stage/index.html?manual&w=${W}&h=${H}`], { stdio: ['ignore', 'ignore', 'pipe'] });
const port = await new Promise((done, fail) => {
    let text = '';
    app.stderr.on('data', d => {
        text += d;
        const found = text.match(/127\.0\.0\.1:(\d+)\/devtools/);
        if (found)
            done(found[1]);
    });
    setTimeout(() => fail(new Error('The browser did not start.')), 20000).unref();
});
let page;
while (!page) {
    page = (await (await fetch(`http://127.0.0.1:${port}/json`)).json()).find(t => t.type === 'page' && t.url.startsWith(base));
    await new Promise(r => setTimeout(r, 200));
}
const socket = new WebSocket(page.webSocketDebuggerUrl), waiting = new Map();
await new Promise(done => {
    socket.onopen = done;
});
socket.onmessage = e => {
    const { id, result } = JSON.parse(e.data);
    waiting.get(id)?.(result);
    waiting.delete(id);
};
let calls = 0;
const run = code => new Promise((done, fail) => {
    waiting.set(++calls, r => r.exceptionDetails ? fail(new Error(r.exceptionDetails.exception?.description ?? r.exceptionDetails.text)) : done(r.result.value));
    socket.send(JSON.stringify({ id: calls, method: 'Runtime.evaluate', params: { expression: code, awaitPromise: true, returnByValue: true } }));
});
const ffmpeg = args => {
    const p = spawn('ffmpeg', ['-y', '-loglevel', 'error', ...args], { stdio: ['pipe', 'inherit', 'inherit'] });
    return {
        write: data => p.stdin.write(data) || new Promise(done => p.stdin.once('drain', done)),
        end: () => new Promise((done, fail) => {
            p.on('close', code => code ? fail(new Error('ffmpeg failed.')) : done());
            p.stdin.end();
        }),
    };
};

async function saveMusic(style) {
    const sound = await run(`import('/tools/music.js').then(async m => {
        const b = await m.music('${style}'), l = b.getChannelData(0), r = b.getChannelData(1), both = new Float32Array(b.length * 2);
        for (let i = 0; i < b.length; i++) { both[i * 2] = l[i]; both[i * 2 + 1] = r[i]; }
        const bytes = new Uint8Array(both.buffer); let text = '';
        for (let i = 0; i < bytes.length; i += 32768) text += String.fromCharCode(...bytes.subarray(i, i + 32768));
        return btoa(text); })`);
    const file = ffmpeg(['-f', 'f32le', '-ar', '44100', '-ac', '2', '-i', '-', '-af', 'loudnorm=I=-16:TP=-1.5:LRA=11', '-ar', '44100', '-c:a', 'aac', '-b:a', '144k', '-movflags', '+faststart', join(out, `${style}.m4a`)]);
    await file.write(Buffer.from(sound, 'base64'));
    await file.end();
    console.log(`${style}.m4a`);
}

async function saveClip(style) {
    const [from, to] = CLIPS[style], frames = Math.round((to - from) * FPS);
    const file = ffmpeg(['-f', 'image2pipe', '-c:v', 'png', '-r', `${FPS}`, '-i', '-', ...(style === 'pulse' ? POINTS : ['-crf', '25']), '-c:v', 'libx264', '-preset', 'slow', '-pix_fmt', 'yuv420p', '-movflags', '+faststart', join(out, `${style}.mp4`)]);
    for (let i = 0; i < frames; i++) {
        const t = from + i / FPS, since = i / FPS, k = Math.min(1, since / 2.2);
        const pose = style === 'pulse' ? { to: 2, morph: k * k * (3 - 2 * k), since, open: 0.15 + 0.4 * Math.min(1, since / 5), around: since * 0.05 } : {};
        const image = await run(`skyzic.frame('${style}', ${t}, ${JSON.stringify(pose)})`);
        await file.write(Buffer.from(image.slice(image.indexOf(',') + 1), 'base64'));
    }
    await file.end();
    console.log(`${style}.mp4`);
}

try {
    while (!await run('!!window.skyzic'))
        await new Promise(r => setTimeout(r, 200));
    for (const style of STYLES) {
        if (what !== 'clips')
            await saveMusic(style);
        if (what !== 'music')
            await saveClip(style);
    }
} finally {
    socket.close();
    const closed = new Promise(done => app.once('close', done));
    app.kill();
    server.close();
    await Promise.race([closed, new Promise(r => setTimeout(r, 3000))]);
    try {
        rmSync(profile, { recursive: true, force: true, maxRetries: 5, retryDelay: 300 });
    } catch {
        console.log(`Couldn't clear ${profile}`);
    }
}
process.exit();
