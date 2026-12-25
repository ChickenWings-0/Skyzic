// Opens one of the project's own pages in a hidden, silent browser, so tools can draw exact frames.
// Needs Edge or Chrome. Set BROWSER to the path of another one.

import { spawn } from 'node:child_process';
import { createReadStream, existsSync, mkdtempSync, rmSync, statSync } from 'node:fs';
import { createServer } from 'node:http';
import { tmpdir } from 'node:os';
import { dirname, extname, join, normalize } from 'node:path';
import { fileURLToPath } from 'node:url';

export const root = join(dirname(fileURLToPath(import.meta.url)), '..');
const TYPES = {
    '.html': 'text/html', '.js': 'text/javascript', '.css': 'text/css', '.svg': 'image/svg+xml', '.jpg': 'image/jpeg', '.webp': 'image/webp',
    '.woff2': 'font/woff2', '.ttf': 'font/ttf', '.mp4': 'video/mp4', '.m4a': 'audio/mp4',
};
const wait = ms => new Promise(done => setTimeout(done, ms));

/** Shows a folder at http://127.0.0.1:port. Port 0 picks a free one. "take" gets whatever a page sends back. */
export async function serve(folder, port = 0, take = null) {
    const server = createServer((ask, answer) => {
        if (ask.method === 'POST' && take) {
            const parts = [];
            ask.on('data', part => parts.push(part)).on('end', async () => {
                await take(Buffer.concat(parts));
                answer.writeHead(204).end();
            });
            return;
        }
        let file = join(folder, normalize(decodeURIComponent(new URL(ask.url, 'http://x').pathname)));
        if (existsSync(file) && statSync(file).isDirectory())
            file = join(file, 'index.html');
        if (!file.startsWith(folder) || !existsSync(file))
            return answer.writeHead(404).end();
        answer.writeHead(200, { 'content-type': TYPES[extname(file)] ?? 'application/octet-stream' });
        createReadStream(file).pipe(answer);
    });
    await new Promise(done => server.listen(port, '127.0.0.1', done));
    return { address: `http://127.0.0.1:${server.address().port}`, close: () => server.close() };
}

/** Opens a page of the project. Gives a way to run code in it, and one to close it. */
export async function open(path, take = null) {
    const exe = [
        process.env.BROWSER, 'C:/Program Files (x86)/Microsoft/Edge/Application/msedge.exe', 'C:/Program Files/Google/Chrome/Application/chrome.exe',
        '/usr/bin/google-chrome', '/usr/bin/chromium-browser',
    ].find(file => file && existsSync(file));
    if (!exe)
        throw new Error('Set BROWSER to the path of Edge or Chrome.');
    const server = await serve(root, 0, take), profile = mkdtempSync(join(tmpdir(), 'skyzic-tools-'));
    const app = spawn(exe, ['--headless=new', '--remote-debugging-port=0', '--mute-audio', '--no-first-run', '--force_high_performance_gpu', `--user-data-dir=${profile}`, server.address + path], { stdio: ['ignore', 'ignore', 'pipe'] });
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
        await wait(150);
        page = (await (await fetch(`http://127.0.0.1:${port}/json`)).json()).find(t => t.type === 'page' && t.url.startsWith(server.address));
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
    const close = async () => {
        socket.close();
        const closed = new Promise(done => app.once('close', done));
        app.kill();
        server.close();
        await Promise.race([closed, wait(3000)]);
        try {
            rmSync(profile, { recursive: true, force: true, maxRetries: 5, retryDelay: 300 });
        } catch {
            console.log(`Couldn't clear ${profile}`);
        }
    };
    return { run, close };
}

/** The Stage page, ready to draw frames of the size you ask for. */
export async function openStage(width, height, take = null) {
    const page = await open(`/stage/index.html?manual&w=${width}&h=${height}`, take);
    for (let i = 0; !await page.run('!!window.skyzic'); i++) {
        if (i > 100)
            throw new Error('The page did not start.');
        await wait(150);
    }
    return page;
}
