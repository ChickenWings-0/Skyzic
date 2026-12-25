// Saves the people from people.js as one picture. covers.py then packs it into stage/art.
// Usage: node tools/art/people.mjs people.png

import { writeFileSync } from 'node:fs';
import { openStage } from '../browser.mjs';

const page = await openStage(64, 64);
const picture = await page.run("import('/tools/art/people.js').then(async m => (await m.bake()).canvas.toDataURL('image/png'))");
await page.close();
writeFileSync(process.argv[2] ?? 'people.png', Buffer.from(picture.slice(picture.indexOf(',') + 1), 'base64'));
process.exit();
