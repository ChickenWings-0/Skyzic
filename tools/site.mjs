// Puts the website together in dist/site. The previews use the app's own files.
// Usage: node tools/site.mjs [--serve]      --serve also shows it at http://localhost:8080

import { cpSync, createReadStream, existsSync, mkdirSync, rmSync, statSync, writeFileSync } from 'node:fs';
import { createServer } from 'node:http';
import { dirname, extname, join, normalize } from 'node:path';
import { fileURLToPath } from 'node:url';

const root = join(dirname(fileURLToPath(import.meta.url)), '..'), out = join(root, 'dist', 'site');
rmSync(out, { recursive: true, force: true });
mkdirSync(join(out, 'images'), { recursive: true });
cpSync(join(root, 'site'), out, { recursive: true });
for (const folder of ['core', 'stage'])
    cpSync(join(root, folder), join(out, folder), { recursive: true });
for (const name of ['afterglow', 'chrome', 'eclipse', 'pulse'])
    cpSync(join(root, 'docs', 'images', `${name}.jpg`), join(out, 'images', `${name}.jpg`));
cpSync(join(root, 'LICENSE'), join(out, 'LICENSE'));
// Without this, GitHub Pages runs the files through Jekyll.
writeFileSync(join(out, '.nojekyll'), '');
console.log(`Built ${out}`);

if (process.argv.includes('--serve')) {
    const types = { '.html': 'text/html', '.js': 'text/javascript', '.css': 'text/css', '.svg': 'image/svg+xml', '.jpg': 'image/jpeg', '.woff2': 'font/woff2' };
    createServer((ask, answer) => {
        let file = join(out, normalize(decodeURIComponent(new URL(ask.url, 'http://x').pathname)));
        if (existsSync(file) && statSync(file).isDirectory())
            file = join(file, 'index.html');
        if (!file.startsWith(out) || !existsSync(file))
            return answer.writeHead(404).end();
        answer.writeHead(200, { 'content-type': types[extname(file)] ?? 'application/octet-stream' });
        createReadStream(file).pipe(answer);
    }).listen(8080, '127.0.0.1', () => console.log('http://localhost:8080'));
}
