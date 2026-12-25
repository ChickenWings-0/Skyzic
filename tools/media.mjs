// Makes the website's music, moving pictures and stills from the app's own files, and saves them in site/media and docs/images.
// Needs Edge or Chrome, and ffmpeg. Only run it again after changing a style, a demo song or its music.
// Usage: node tools/media.mjs [music|clips|stills|all] [style ...]

import { spawn } from 'node:child_process';
import { mkdirSync } from 'node:fs';
import { join } from 'node:path';
import { STYLES } from '../core/pick.js';
import { openStage, root } from './browser.mjs';

const [what = 'all', ...only] = process.argv.slice(2), styles = STYLES.map(s => s.id).filter(id => !only.length || only.includes(id));
const media = join(root, 'site', 'media'), images = join(root, 'docs', 'images'), FPS = 30;
// The part of each demo that loops on the page, in seconds, and how hard it's packed.
const CLIPS = {
    afterglow: [12.8, 19.4, 25], chrome: [5.0, 11.2, 25], eclipse: [14.3, 22.4, 25], riot: [11.3, 17.2, 33], overdrive: [6.3, 13.6, 30],
    encore: [9.6, 17.4, 27], helium: [4.75, 12.4, 30], darkroom: [7.0, 14.2, 27], pulse: [8.2, 15.2, 33],
};
// Thousands of moving points barely compress, so Pulse is a little softer.
const SOFTER = { pulse: 'hqdn3d=3:3:6:6' };
// Without these labels, browsers guess the colors, and guess wrong.
const COLORS = 'setparams=range=tv:colorspace=bt709:color_primaries=bt709:color_trc=bt709';
// The moment each still shows.
const STILLS = { riot: 7.1, overdrive: 23, encore: 14.6, helium: 14.3, darkroom: 9.2 };
// Songs from tracks.js: how much brighter they get, in decibels, and where loud peaks are held back.
const SOUND = { riot: [5, 0.78], overdrive: [9, 0.78], encore: [5, 0.78], helium: [7, 0.70], darkroom: [7, 0.68] };
[media, images].forEach(folder => mkdirSync(folder, { recursive: true }));

function ffmpeg(args, input) {
    const p = spawn('ffmpeg', ['-y', '-hide_banner', ...args], { stdio: ['pipe', 'ignore', 'pipe'] });
    let said = '';
    p.stderr.on('data', d => {
        said += d;
    });
    const ended = new Promise((done, fail) => p.on('close', code => code ? fail(new Error(said.slice(-900))) : done(said)));
    if (input)
        p.stdin.end(input);
    return { write: data => new Promise(done => p.stdin.write(data, done)), end: () => (p.stdin.end(), ended), ended };
}

async function saveMusic(style) {
    const page = await openStage(64, 64);
    const sound = Buffer.from(await page.run(`import('/tools/${style in SOUND ? 'tracks' : 'music'}.js').then(async m => {
        const b = await (m.track ?? m.music)('${style}'), l = b.getChannelData(0), r = b.getChannelData(1), both = new Float32Array(b.length * 2);
        for (let i = 0; i < b.length; i++) { both[i * 2] = l[i]; both[i * 2 + 1] = r[i]; }
        const bytes = new Uint8Array(both.buffer); let text = '';
        for (let i = 0; i < bytes.length; i += 32768) text += String.fromCharCode(...bytes.subarray(i, i + 32768));
        return btoa(text); })`), 'base64');
    await page.close();
    const raw = ['-f', 'f32le', '-ar', '44100', '-ac', '2', '-i', '-'];
    let shape = 'loudnorm=I=-16:TP=-1.5:LRA=11';
    if (style in SOUND) {
        // Measure how loud it is, then turn it up or down as a whole, so the quiet parts stay quiet.
        const [bright, limit] = SOUND[style], tone = `treble=g=${bright}:f=3400,bass=g=-1.5:f=90`;
        const heard = await ffmpeg([...raw, '-af', `${tone},ebur128`, '-f', 'null', '-'], sound).ended;
        const now = Number(heard.slice(heard.lastIndexOf('Integrated loudness')).match(/I:\s+(-?[\d.]+)/)[1]);
        shape = `${tone},volume=${(-14 - now).toFixed(2)}dB,alimiter=limit=${limit}:attack=3:release=60:level=disabled,volume=-2dB`;
    }
    await ffmpeg([...raw, '-af', shape, '-ar', '44100', '-c:a', 'aac', '-aac_coder', 'fast', '-b:a', '160k', '-movflags', '+faststart', join(media, `${style}.m4a`)], sound).ended;
    console.log(`${style}.m4a`);
}

async function saveClip(style) {
    const [from, to, crf] = CLIPS[style], width = style === 'afterglow' ? 1280 : 960;
    const file = ffmpeg(['-f', 'image2pipe', '-c:v', 'png', '-r', `${FPS}`, '-i', '-',
        '-vf', [`scale=${width}:-2:flags=area:in_range=full:out_range=tv:out_color_matrix=bt709`, SOFTER[style], 'format=yuv420p', COLORS].filter(Boolean).join(), '-c:v', 'libx264', '-preset', 'veryslow', '-crf', `${crf}`, '-movflags', '+faststart', join(media, `${style}.mp4`)]);
    const page = await openStage(1280, 720, file.write), send = "const send = canvas => new Promise(r => canvas.toBlob(r, 'image/png')).then(body => fetch('/frame', { method: 'POST', body }));";
    // Pulse has no words to follow, so its shape is moved by hand.
    await page.run(style !== 'pulse' ? `(async () => { ${send} await skyzic.film('${style}', ${from}, ${to}, ${FPS}, send); })()` : `(async () => {
        ${send}
        for (let i = 0; i < ${Math.round((to - from) * FPS)}; i++) {
            const since = i / ${FPS}, k = Math.min(1, since / 2.2);
            await skyzic.frame('pulse', ${from} + since, { to: 2, morph: k * k * (3 - 2 * k), since, open: 0.15 + 0.4 * Math.min(1, since / 5), around: since * 0.05 });
            await send(document.getElementById('stage'));
        }
    })()`);
    await file.end();
    await page.close();
    console.log(`${style}.mp4`);
}

async function saveStill(style) {
    const page = await openStage(2560, 1440), url = await page.run(`skyzic.frame('${style}', ${STILLS[style]})`);
    await page.close();
    await ffmpeg(['-f', 'image2pipe', '-c:v', 'png', '-i', '-', '-vf', 'scale=1280:720:flags=area', '-q:v', '3', join(images, `${style}.jpg`)], Buffer.from(url.slice(url.indexOf(',') + 1), 'base64')).ended;
    console.log(`${style}.jpg`);
}

for (const style of styles) {
    await Promise.all([
        ['music', 'all'].includes(what) && saveMusic(style),
        ['clips', 'all'].includes(what) && saveClip(style),
        ['stills', 'all'].includes(what) && style in STILLS && saveStill(style),
    ]);
}
process.exit();
