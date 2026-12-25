// Puts the website together in dist/site. The previews use the app's own files.
// Usage: node tools/site.mjs [--serve]      --serve also shows it at http://localhost:8080

import { cpSync, mkdirSync, rmSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';
import { STYLES } from '../core/pick.js';
import { root, serve } from './browser.mjs';

const out = join(root, 'dist', 'site');
rmSync(out, { recursive: true, force: true });
mkdirSync(join(out, 'images'), { recursive: true });
cpSync(join(root, 'site'), out, { recursive: true });
for (const folder of ['core', 'stage'])
    cpSync(join(root, folder), join(out, folder), { recursive: true });
for (const { id } of STYLES)
    cpSync(join(root, 'docs', 'images', `${id}.jpg`), join(out, 'images', `${id}.jpg`));
cpSync(join(root, 'LICENSE'), join(out, 'LICENSE'));
// Without this, GitHub Pages runs the files through Jekyll.
writeFileSync(join(out, '.nojekyll'), '');
console.log(`Built ${out}`);

if (process.argv.includes('--serve')) {
    await serve(out, 8080);
    console.log('http://localhost:8080');
}
