import test from 'node:test';
import assert from 'node:assert/strict';
import { execFile } from 'node:child_process';
import { existsSync, readFileSync, readdirSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { cleanTitle, cleanArtist, mainArtist, guesses, fold } from '../core/names.js';
import { similarity, pick, score } from '../core/match.js';
import { mistimed } from '../core/agree.js';
import { parseLrc, parseLyricsFile, readLyrics, syllables, splitWords } from '../core/lyrics.js';
import { compose, findChoruses, wrap, sample, titleCard } from '../core/compose.js';
import { STYLES, pickStyle } from '../core/pick.js';
import { paletteFromPixels, seedOf } from '../core/palette.js';
import { Analyzer } from '../core/analyzer.js';
import { lookup } from '../core/lookup.js';
import { WaveMotion, UNIFORMS } from '../core/waves.js';
import { Build, SHAPES, HEARD, RATE } from '../core/build.js';
import { toLatin, linesToLatin } from '../core/latin.js';
import { demos, demoLevels } from '../core/demo.js';
import { Learner } from '../core/learn.js';

const still = { bass: 0, mid: 0, high: 0, level: 0, beat: 0 };

test('every script can be loaded', async () => {
    const root = fileURLToPath(new URL('..', import.meta.url));
    const files = ['core', 'stage', 'linux', 'extension', 'tools', 'tests'].flatMap(d => readdirSync(root + d, { recursive: true }).filter(f => /\.m?js$/.test(f)).map(f => `${d}/${f}`));
    assert.ok(files.includes('extension/prefs.js') && files.length > 30, `${files.length} files`);
    const broken = await Promise.all(files.map(f => new Promise(done => execFile(process.execPath, ['--check', root + f], (e, _out, err) => done(e && `${f}: ${/\w*Error: .*/.exec(err)?.[0]}`)))));
    assert.deepEqual(broken.filter(Boolean), []);
});

test('video titles lose their decorations', () => {
    for (const [raw, want] of [
        ['Night Bus (Official Video)', 'Night Bus'],
        ['Night Bus [Official Music Video] [4K]', 'Night Bus'],
        ['Night Bus (feat. Someone Else)', 'Night Bus'],
        ['Night Bus ft. Someone', 'Night Bus'],
        ['Night Bus - 2011 Remaster', 'Night Bus'],
        ['Night Bus (Remastered 2009)', 'Night Bus'],
        ['Night Bus | Official Audio', 'Night Bus'],
        ['Night Bus (Some Remix)', 'Night Bus (Some Remix)'],
        ['Night Bus Official Video', 'Night Bus'],
        ['夜のバス【Official Video】', '夜のバス'],
        ['Video', 'Video'],
    ])
        assert.equal(cleanTitle(raw), want, raw);
});

test('channel names become artist names', () => {
    assert.equal(cleanArtist('PaperLanternsVEVO'), 'Paper Lanterns');
    assert.equal(cleanArtist('Paper Lanterns - Topic'), 'Paper Lanterns');
    assert.equal(mainArtist('Paper Lanterns, Other & Third'), 'Paper Lanterns');
});

test('a video title is read as artist and song', () => {
    const g = guesses({ browser: true, title: 'Paper Lanterns - Night Bus (Official Video)', artist: 'PaperLanternsVEVO' });
    assert.deepEqual(g[0], { artist: 'Paper Lanterns', title: 'Night Bus' });
    const app = guesses({ browser: false, title: 'Night Bus', artist: 'Paper Lanterns, Guest' });
    assert.deepEqual(app[0], { artist: 'Paper Lanterns, Guest', title: 'Night Bus' });
});

test('accents and punctuation do not block a match', () => {
    assert.equal(fold('Beyoncé & Friends’'), 'beyonce and friends');
    assert.equal(similarity("Don't Look", 'Dont look'), 1);
    assert.ok(similarity('Night Bus', 'Ocean Floor') < 0.3);
});

const result = o => ({ trackName: 'Night Bus', artistName: 'Paper Lanterns', duration: 200, syncedLyrics: '[00:01.00]x', ...o });

test('only confident matches are used', () => {
    const app = { title: 'Night Bus', artist: 'Paper Lanterns', duration: 201 };
    assert.ok(pick(app, guesses(app), [result()]));
    assert.equal(pick(app, guesses(app), [result({ duration: 260 })]), null, 'wrong length');
    assert.equal(pick(app, guesses(app), [result({ artistName: 'Somebody Else' })]), null, 'wrong artist');
    assert.equal(pick(app, guesses(app), [result({ trackName: 'Day Train' })]), null, 'wrong title');
    assert.equal(pick(app, guesses(app), [result({ syncedLyrics: null })]), null, 'no timing');
});

test('ordinary videos never get lyrics', () => {
    const video = { browser: true, title: 'I Tried Fixing My Bike in 10 Minutes', artist: 'Garage Person', duration: 640 };
    const found = [result({ trackName: 'Ten Minutes', artistName: 'Garage', duration: 638 }), result({ trackName: 'Bike', artistName: 'Person', duration: 641 })];
    assert.equal(pick(video, guesses(video), found), null);
});

test('word timing wins between equal matches', () => {
    const app = { title: 'Night Bus', artist: 'Paper Lanterns', duration: 200 };
    const best = pick(app, guesses(app), [result({ id: 1 }), result({ id: 2, hasWordSync: true, lyricsfile: 'x' })]);
    assert.equal(best.found.id, 2);
    assert.ok(score(guesses(app)[0], 200, result()) > 0.99);
});

test('line-timed lyrics', () => {
    const l = parseLrc('[ti:x]\n[00:10.50]one two three\n[00:14.00]\n[00:20.00]four\n[00:22.00]♪');
    assert.equal(l.length, 2);
    assert.equal(l[0].start, 10.5);
    assert.equal(l[0].end, 14);
    assert.equal(l[0].exact, false);
    assert.deepEqual(l[0].words.map(w => w.text), ['one', 'two', 'three']);
    assert.ok(l[0].words.every((w, i, a) => w.end > w.start && (!i || w.start >= a[i - 1].end - 1e-9)));
    assert.ok(l[0].words.at(-1).end <= 14);
});

test('repeated stamps, offsets and word tags', () => {
    const l = parseLrc('[offset:500]\n[00:05.00][00:15.00]again\n[00:20.00]<00:20.00>big <00:20.60>word<00:21.40>');
    assert.deepEqual(l.map(x => x.start), [4.5, 14.5, 19.5]);
    assert.equal(l[2].exact, true);
    assert.deepEqual(l[2].words.map(w => [w.text, +w.start.toFixed(2), +w.end.toFixed(2)]), [['big', 19.5, 20.1], ['word', 20.1, 20.9]]);
});

test('word-timed file', () => {
    const file = `version: "1.0"
metadata:
  title: Night Bus
  duration_ms: 200000
lines:
- text: "It's a \\"late\\" one"
  start_ms: 1000
  end_ms: 3000
  words:
  - text: "It's "
    start_ms: 1000
    end_ms: 1400
  - text: 'a '
    start_ms: 1400
    end_ms: 1500
  - text: "\\"late\\" "
    start_ms: 1500
    end_ms: 2200
  - text: one
    start_ms: 2200
    end_ms: 3000
- text: plain
  start_ms: 5000
  end_ms: 6000
plain: ignored
`;
    const l = parseLyricsFile(file);
    assert.equal(l.length, 2);
    assert.equal(l[0].text, 'It\'s a "late" one');
    assert.deepEqual(l[0].words.map(w => w.text), ["It's", 'a', '"late"', 'one']);
    assert.equal(l[0].words[2].end, 2.2);
    assert.equal(l[0].exact, true);
    assert.equal(l[1].exact, false);
    assert.equal(readLyrics({ hasWordSync: true, lyricsfile: 'broken', syncedLyrics: '[00:01.00]ok' })[0].text, 'ok');
    assert.deepEqual(readLyrics({ instrumental: true }), []);
});

test('syllables and scripts without spaces', () => {
    assert.equal(syllables('water'), 2);
    assert.equal(syllables('strength'), 1);
    assert.equal(syllables('late'), 1);
    assert.ok(splitWords('夜のバスに乗って').length >= 2);
    assert.deepEqual(splitWords('रात की बस'), ['रात', 'की', 'बस']);
});

const say = (start, text, extra) => {
    const words = text.split(' ');
    return { text, start, end: start + 2, exact: false, words: words.map((w, i) => ({ text: w, start: start + i * 2 / words.length, end: start + (i + 1) * 2 / words.length })), ...extra };
};
const songLines = [
    say(10, 'first verse line here'), say(13, 'second verse line'), say(20, 'here it comes'), say(23, 'round again'),
    say(40, 'another verse now'), say(60, 'here it comes'), say(63, 'round again'), say(80, 'the end'),
];

test('the chorus is found and slams in after black', () => {
    assert.deepEqual(findChoruses(songLines), [[2, 3], [5, 6]]);
    const show = compose({ title: 'x', artist: 'y', duration: 90 }, songLines);
    assert.deepEqual(show.drops.map(d => d.at), [20, 60]);
    assert.equal(sample(show, 19.9, still).uniforms.uBlack, 1);
    assert.equal(sample(show, 20.01, still).uniforms.uBlack, 0);
    assert.ok(sample(show, 20.01, still).uniforms.uPunch > 0.9);
    assert.equal(sample(show, 20.5, still).uniforms.uFlip, 1);
    assert.equal(sample(show, 10.5, still).uniforms.uFlip, 0);
});

test('lines never overlap, and every word is on screen while it is sung', () => {
    const songs = [songLines, ...Object.values(demos).map(d => d.lines)];
    for (const lines of songs) {
        for (const { id: style } of STYLES) {
            const show = compose({ title: 't', artist: 'a' }, lines, style);
            show.lines.forEach((l, i) => {
                assert.ok(l.to > l.from);
                if (i)
                    assert.ok(l.from >= show.lines[i - 1].to - 1e-9);
                for (const w of l.rows.flat())
                    assert.equal(sample(show, w.at + 0.01, still).line, l, `${style}: ${w.text}`);
            });
        }
    }
});

test('flashes stay well under three a second', () => {
    const fast = Array.from({ length: 120 }, (_, i) => say(5 + i * 1.5, i % 2 ? 'round again' : 'here it comes'));
    const show = compose({ title: 'x', artist: 'y' }, fast);
    for (let i = 1; i < show.drops.length; i++)
        assert.ok(show.drops[i].at - show.drops[i - 1].at >= 18);
    let changes = 0, last = 0, worst = 0;
    const times = [];
    for (let t = 0; t < 190; t += 1 / 60) {
        const u = sample(show, t, still).uniforms;
        const bright = u.uFlip * u.uWall * (1 - u.uBlack) > 0.5 ? 1 : 0;
        if (bright !== last) {
            times.push(t);
            changes++;
        }
        last = bright;
        worst = Math.max(worst, times.filter(x => x > t - 1).length);
    }
    assert.ok(changes > 0 && worst <= 4, `${worst} changes in a second`);
});

test('reduced motion removes the slam', () => {
    const show = compose({ title: 'x', artist: 'y' }, songLines);
    const u = sample(show, 20.01, { ...still, beat: 1 }, { calm: true }).uniforms;
    assert.equal(u.uPunch, 0);
    assert.ok(u.uBeat <= 0.3);
    assert.ok(sample(show, 19.9, still, { calm: true }).uniforms.uBlack < 1);
});

test('wrapping keeps every word, in order, in balanced rows', () => {
    const words = 'a much longer line that needs several rows to fit'.split(' ').map(text => ({ text }));
    const rows = wrap(words, 14);
    assert.deepEqual(rows.flat(), words);
    const len = rows.map(r => r.map(w => w.text).join(' ').length);
    assert.ok(Math.max(...len) <= 18, len.join());
    assert.equal(wrap([{ text: 'one' }], 2).length, 1);
});

test('the title only shows when there is room', () => {
    const show = compose({ title: 'Night Bus', artist: 'Paper Lanterns' }, songLines);
    assert.ok(titleCard(show, 0));
    assert.equal(titleCard(show, 9), null);
    const card = titleCard(show, 0);
    assert.ok(card.to < show.lines[0].from);
    assert.equal(sample(show, card.first + 0.1, still, { title: card }).uniforms.uTitle, 1);
});

test('the same song is staged the same way every time', () => {
    const a = compose({ title: 'x', artist: 'y' }, songLines), b = compose({ title: 'x', artist: 'y' }, songLines);
    assert.deepEqual(a, b);
    assert.notDeepEqual(a.lines[0].x, compose({ title: 'other', artist: 'y' }, songLines).lines[0].x);
});

// Made-up verses. "each" is how long a line takes to sing.
const song = (title, text, each, more = {}) => ({ title, artist: 'Nobody', lines: text.split('/').map((t, i) => ({ ...say(5 + i * each, t.trim()), end: 5 + (i + 1) * each })), ...more });
const songs = {
    riot: song('Kill The Lights', 'smash the glass and fight the war / we scream until the blood runs black / the devil wants a rage like this / no god no king just kill the lights', 2.2),
    chrome: song('Top Floor', 'count my money while the whole block watch me count it twice again / diamonds on my chain and now the rich folks wanna shake my hand / came up from the bottom with my gang and never asked for no advice', 3),
    overdrive: song('Night Drive', 'headlights on the empty road / midnight and the city glows / driving faster through the neon / street lights falling in a row', 2.8),
    encore: song('Hands Up High', 'everybody sing it together / we will stand forever / oh oh oh / everybody sing it together / we will stand forever / oh oh oh', 3.4),
    helium: song('Sugar Summer', 'dance with me honey all night / summer sugar feels so right / dance with me honey all night / shake it on the party floor / summer sugar feels so right', 2.6, { light: 0.8 }),
    darkroom: song('Tere Bina', 'without you I cry / tears on goodbye / broken and lonely / yaad teri aayi', 4),
    eclipse: song('Slow Orbit', 'floating past the moon / dreaming of the stars / dark sky ocean', 4.5, { light: 0.2 }),
};

test('style follows the song', () => {
    for (const [style, s] of Object.entries(songs))
        assert.equal(pickStyle(s, { light: s.light ?? 0.5 }), style, s.title);
    assert.equal(pickStyle({ title: 'x', lines: [] }), 'pulse');
    // The same words in Hindi letters.
    assert.equal(pickStyle(song('तेरे बिना', 'तेरी याद में रोना / तन्हाई का दर्द / आँसू और जुदाई', 4)), 'darkroom');
    // Nothing to go by.
    assert.equal(pickStyle(song('Untitled', 'some words here now / another few of them / then something else again', 2.1)), 'afterglow');
});

test('a look that cannot be drawn is never picked', () => {
    const all = STYLES.map(s => s.id), empty = { title: 'x', lines: [] };
    for (const s of [...Object.values(songs), empty]) {
        for (const only of all)
            assert.equal(pickStyle(s, null, new Set(all.filter(id => id !== only))), only);
    }
});

test('every look can be drawn, previewed, chosen in both settings windows, and seen on the website', () => {
    const read = f => readFileSync(new URL(`../${f}`, import.meta.url), 'utf8'), ids = STYLES.map(s => s.id), stage = read('stage/main.js');
    assert.deepEqual(readdirSync(new URL('../stage/styles', import.meta.url)).sort(), ['common.js', ...ids.map(id => `${id}.js`)].sort());
    assert.deepEqual(Object.keys(demos).sort(), [...ids].sort());
    for (const id of ids) {
        assert.ok(stage.includes(`from './styles/${id}.js'`), id);
        assert.ok(!demos[id].art || existsSync(new URL(`../stage/${demos[id].art}`, import.meta.url)), `cover of ${id}`);
        for (const file of [`docs/images/${id}.jpg`, `site/media/${id}.mp4`, `site/media/${id}.m4a`])
            assert.ok(existsSync(new URL(`../${file}`, import.meta.url)), `${file} is missing. Make it with tools/media.mjs`);
    }
    const onSite = /const looks = \{\n([^]*?)\n\};/.exec(read('site/site.js'))[1];
    assert.deepEqual([...onSite.matchAll(/^ {4}(\w+): \['[^']+', '[^']+'\],$/gm)].map(m => m[1]), ids);
    const inWindows = [...read('windows/Skyzic/SettingsWindow.cs').matchAll(/^ {8}\("(\w+)", "([^"]+)", "([^"]+)"\),\r?$/gm)].map(([, id, name, suits]) => ({ id, name, suits }));
    assert.deepEqual(inWindows, STYLES);
    const [, key] = /name="stage-style"[^]*?<choices>([^]*?)<\/choices>/.exec(read('extension/schemas/org.gnome.shell.extensions.skyzic.gschema.xml'));
    assert.deepEqual([...key.matchAll(/value="(\w+)"/g)].map(m => m[1]), ['auto', ...ids.filter(id => id !== 'pulse')]);
});

test('the terminal show has the styles its settings offer', () => {
    const read = f => readFileSync(new URL(`../${f}`, import.meta.url), 'utf8');
    const has = /const ALL: \[Self; \d+\] = \[([^\]]*)\]/.exec(read('terminal/src/styles/mod.rs'))[1].match(/\w+(?=,|$)/g);
    const offered = /TerminalStyles =\s*\[([^\]]*)\]/.exec(read('windows/Skyzic/SettingsWindow.cs'))[1];
    assert.deepEqual([...offered.matchAll(/\("(\d)", "(\w+)"\)/g)].map(m => [+m[1], m[2]]), has.map((name, i) => [i + 1, name]));
});

test('colors come from the cover', () => {
    const fill = (...c) => Uint8Array.from({ length: 400 }, (_, i) => c[i % 4]);
    const red = paletteFromPixels(fill(220, 30, 20, 255));
    assert.ok(red.accent[0] > red.accent[1] * 4 && red.accent[0] > red.accent[2] * 4);
    const blue = paletteFromPixels(fill(20, 40, 220, 255));
    assert.ok(blue.accent[2] > blue.accent[0] * 4);
    const gray = paletteFromPixels(fill(128, 128, 128, 255));
    assert.equal(gray.mono, true);
    for (const p of [red, blue, gray])
        assert.ok([...p.key, ...p.accent, ...p.deep].every(v => v >= 0 && v <= 1));
    assert.equal(seedOf('a'), seedOf('a'));
});

// A drum loop: a low thump on each beat, a hiss halfway between.
function drums(bpm, seconds, rate = 48000) {
    const out = new Float32Array(seconds * rate);
    let noise = 1;
    for (let i = 0; i < out.length; i++) {
        const t = i / rate, beat = t * bpm / 60 % 1 * 60 / bpm, off = (t * bpm / 60 + 0.5) % 1 * 60 / bpm;
        noise = noise * 16807 % 2147483647;
        out[i] = 0.7 * Math.sin(2 * Math.PI * 55 * beat) * Math.exp(-beat * 18)
            + 0.08 * (noise / 1073741823 - 1) * Math.exp(-off * 60) + 0.04 * Math.sin(2 * Math.PI * 440 * t);
    }
    return out;
}

for (const bpm of [72, 95, 120, 140, 174]) {
    test(`tempo of a ${bpm} BPM loop`, () => {
        const a = new Analyzer();
        let beats = 0, last = 0;
        const readings = [];
        a.push(drums(bpm, 14), r => {
            if (r.beat > last + 0.3)
                beats++;
            last = r.beat;
            readings.push({ ...r });
        });
        const got = readings.at(-1).bpm;
        const ratio = got / bpm;
        assert.ok([0.5, 1, 2].some(k => Math.abs(ratio - k) < 0.02), `got ${got}`);
        assert.ok(Math.abs(beats / 14 * 60 - bpm) < bpm * 0.12, `${beats} hits`);
        assert.ok(readings.every(r => [r.bass, r.mid, r.high, r.level, r.beat].every(v => v >= 0 && v <= 1)));
        assert.ok(Math.max(...readings.slice(300).map(r => r.bass)) > 0.7);
    });
}

test('silence is still', () => {
    const a = new Analyzer();
    const r = a.push(new Float32Array(48000 * 6));
    assert.deepEqual([r.bass, r.level, r.beat, r.bpm], [0, 0, 0, 0]);
});

test('analysis is far faster than real time', () => {
    const a = new Analyzer(), sound = drums(120, 10);
    const t0 = performance.now();
    a.push(sound);
    const share = (performance.now() - t0) / 10000;
    assert.ok(share < 0.06, `${(share * 100).toFixed(1)}% of a core`);
});

test('lookup sends little, stops early, and survives failures', async () => {
    const song = { title: 'Night Bus', artist: 'Paper Lanterns', album: 'Late', duration: 200 };
    const asked = [];
    const word = result({ id: 5, hasWordSync: true, lyricsfile: 'x', plainLyrics: 'dropped' });
    const found = await lookup(song, async url => (asked.push(url), word), 'http://x');
    assert.equal(asked.length, 2, 'one exact question, one to compare versions');
    assert.deepEqual([...new URL(asked[0]).searchParams.keys()], ['artist_name', 'track_name', 'album_name', 'duration']);
    assert.equal(found.plainLyrics, undefined);
    assert.equal(await lookup(song, async () => null, 'http://x'), null);
    await assert.rejects(lookup(song, async () => {
        throw new Error('offline');
    }, 'http://x'));
});

test('paused songs hold their words while the picture keeps moving', () => {
    const show = compose({ title: 'x', artist: 'y' }, songLines);
    const a = sample(show, 10.5, still), b = sample(show, 10.5, still, { drift: 7 });
    assert.equal(a.line, b.line);
    assert.equal(b.uniforms.uT, 17.5);
});

test('waves follow the beat, and come to a full stop', () => {
    const m = new WaveMotion(), on = { playing: true, react: 'mix', sensitivity: 1, bpm: 120 };
    Object.assign(m.goal, { bass: 1, mid: 0.5, high: 0.2, beat: 1 });
    for (let i = 0; i < 600; i++)
        m.step(1 / 60, on);
    const before = m.beats;
    for (let i = 0; i < 60; i++)
        m.step(1 / 60, on);
    assert.ok(Math.abs(m.beats - before - 2) < 0.02, '120 BPM is two beats a second');
    assert.ok(m.now.bass > 0.95);
    for (let i = 0; i < 600; i++)
        m.step(1 / 60, { ...on, playing: false });
    assert.equal(m.resting, true);
    assert.ok(Object.keys(m.uniforms()).every(k => k in UNIFORMS));
});

test('Pulse shakes loose as the music builds and bursts into a new shape on every drop', () => {
    const demo = demos.pulse;
    for (const seed of [0, 1, 2, 3, 77]) {
        const build = new Build(seed), drops = [], shapes = new Set();
        let loosest = 0;
        for (let t = 0; t < demo.duration; t += 1 / 60) {
            const before = build.drops, u = build.step(demoLevels(demo, t), 1 / 60);
            for (const v of [u.uOpen, u.uSince, u.uPunch, u.uMorph, u.uTravel, u.uKick, ...u.uCam])
                assert.ok(Number.isFinite(v));
            if (!before)
                loosest = Math.max(loosest, u.uOpen);
            if (build.drops > before) {
                drops.push(t);
                assert.notEqual(u.uFrom, u.uTo, 'it always changes shape');
                assert.ok(u.uFrom === 0 || u.uTo === 0, 'the record comes back in between');
                shapes.add(u.uTo);
            }
        }
        assert.ok(loosest > 0.4, `shook loose to ${loosest}`);
        assert.equal(drops.length, demo.breaks.length, `dropped at ${drops}`);
        drops.forEach((t, i) => assert.ok(t >= demo.breaks[i][1] - 0.1 && t < demo.breaks[i][1] + 1.3, `drop ${i} came at ${t}`));
        assert.equal(shapes.size, 3, 'two different shapes and the record');
    }
});

test('Pulse opens by gathering the record out of the dark, even while paused', () => {
    const quiet = { bass: 0, mid: 0, high: 0, level: 0, beat: 0 }, build = new Build(0);
    const first = build.step(quiet, 1 / 60, { playing: false });
    assert.equal(SHAPES[first.uFrom].name, 'vortex');
    assert.equal(SHAPES[first.uTo].name, 'record');
    assert.ok(first.uDawn < 0.01 && first.uMorph < 0.01);
    let u;
    for (let i = 0; i < 300; i++)
        u = build.step(quiet, 1 / 60, { playing: false });
    assert.equal(u.uDawn, 1);
    assert.equal(u.uMorph, 1);
    assert.equal(u.uPunch, 0, 'and without a flash');
});

test('the record is out of the way before the title shows', () => {
    const quiet = { bass: 0, mid: 0, high: 0, level: 0, beat: 0 }, build = new Build(0);
    assert.equal(build.step(quiet, 1 / 60, { title: true }).uLift, 1);
    for (let i = 0; i < 180; i++)
        build.step(quiet, 1 / 60);
    assert.ok(build.lift < 0.01, 'and it comes back afterwards');
    assert.equal(new Build(0).step(quiet, 1 / 60).uLift, 0);
});

test('Pulse remembers the last two seconds of sound, newest first', () => {
    const build = new Build(0), quiet = { bass: 0, mid: 0, high: 0, level: 0, beat: 0 };
    const at = seconds => build.step(quiet, 0).uHeard[Math.round(seconds * RATE) * 4];
    build.step({ ...quiet, bass: 1 }, 1 / 60);
    for (let i = 0; i < 60; i++)
        build.step(quiet, 1 / 60);
    assert.ok(Math.max(at(0.98), at(1), at(1.02)) === 1, 'a thump a second ago is a second along');
    assert.equal(at(0), 0);
    // A faster screen must not make ripples run faster.
    const fast = new Build(0);
    fast.step({ ...quiet, bass: 1 }, 1 / 60);
    for (let i = 0; i < 240; i++)
        fast.step(quiet, 1 / 240);
    const where = b => b.heard.findIndex((v, i) => i % 4 === 0 && v === 1) / 4;
    assert.ok(Math.abs(where(build) - where(fast)) <= 2, `${where(build)} and ${where(fast)}`);
    fast.step(quiet, 30);
    assert.equal(fast.heard.length, HEARD * 4);
});

test('steady music still changes shape now and then, and calm mode never flashes', () => {
    const steady = t => ({ bass: 0.6, mid: 0.4, high: 0.4, level: 0.6, beat: t % 0.5 < 0.05 ? 1 : 0 });
    const run = (calm, seconds) => {
        const build = new Build(1), seen = new Set();
        let flash = 0;
        for (let t = 0; t < seconds; t += 1 / 60) {
            const u = build.step(steady(t), 1 / 60, { calm });
            flash = Math.max(flash, u.uPunch);
            seen.add(u.uTo);
        }
        return { drops: build.drops, flash, seen };
    };
    const bold = run(false, 90);
    assert.ok(bold.drops >= 5 && bold.drops <= 9, `${bold.drops} drops`);
    assert.equal(run(false, 200).seen.size, SHAPES.length, 'every shape gets its turn');
    assert.equal(run(true, 90).flash, 0);
    const paused = new Build(1);
    for (let t = 0; t < 60; t += 1 / 60)
        paused.step({ bass: 0, mid: 0, high: 0, level: 0, beat: 0 }, 1 / 60, { playing: false });
    assert.equal(paused.drops, 0);
});

test('a version timed to another recording is avoided', async () => {
    const song = { title: 'Night Bus', artist: 'Paper Lanterns', album: 'Late', duration: 200, browser: false };
    const words = ['The night bus never waits', 'Paper lanterns on the river', 'Nobody knows the last stop', 'Hold the window open wide', 'We were almost home by then', 'Counting every yellow light'];
    const timed = by => words.map((w, i) => `[00:${(30 + i * 4 - by).toFixed(2)}]${w}`).join('\n');
    const early = result({ id: 1, syncedLyrics: timed(20), hasWordSync: true, lyricsfile: 'x' });
    const right = [2, 3, 4].map(id => result({ id, duration: 198, syncedLyrics: timed(id / 10) }));
    assert.deepEqual([...mistimed(song, [early, ...right])], [early]);
    assert.equal(pick(song, guesses(song), [early, ...right]).found, right[0]);
    // Two that disagree can't settle it, and other lengths or other songs don't count.
    assert.equal(mistimed(song, [early, right[0]]).size, 0);
    assert.equal(mistimed(song, [early, ...right.map(r => ({ ...r, duration: 260 }))]).size, 0);
    assert.equal(mistimed(song, [early, ...right.map(r => ({ ...r, syncedLyrics: '[00:01.00]Something else entirely' }))]).size, 0);
    assert.equal(pick(song, guesses(song), [early]).found, early, 'better than nothing');
    const found = await lookup(song, async url => url.includes('/get?') ? early : [early, ...right], 'http://x');
    assert.equal(found.syncedLyrics, right[0].syncedLyrics);
    const alone = await lookup(song, async url => {
        if (url.includes('/get?'))
            return early;
        throw new Error('429');
    }, 'http://x');
    assert.ok(alone.unsure && alone.syncedLyrics, 'kept for now, checked again next time');
});

test('Eclipse spends most of a song inside the black hole, and moves there smoothly', () => {
    const still = { bass: 0, mid: 0, high: 0, level: 0, beat: 0 };
    // Forty made-up lines, a chorus in the middle, and a long break without words.
    const text = Array.from({ length: 40 }, (_, i) => {
        const at = 5 + i * 4 + (i > 25 ? 50 : 0);
        return `[${String(Math.floor(at / 60)).padStart(2, '0')}:${String(at % 60).padStart(2, '0')}.00]${[12, 13, 30, 31].includes(i) ? ['Pull me under now', 'Never let me go'][i % 2] : `Made up line number ${'abcdefghijklmnopqrstuvwxyzabcdefghijklmnop'[i]}${i}`}`;
    }).join('\n');
    const show = compose({ title: 'Long Orbit', artist: 'Made Up', duration: 230 }, parseLrc(text), 'eclipse');
    const from = show.lines[0].from, to = show.lines.at(-1).from;
    let inside = 0, all = 0, before = sample(show, from, still).uniforms.uSwell;
    for (let t = from; t < to; t += 1 / 60) {
        const now = sample(show, t, still).uniforms.uSwell;
        if (!show.dives.some(d => d.cut && Math.abs(d.from - t) < 0.05))
            assert.ok(Math.abs(now - before) < 0.02, `jumps at ${t.toFixed(2)}`);
        before = now;
        all++;
        inside += now > 0.5;
    }
    assert.ok(inside / all > 0.55 && inside / all < 0.85, `${Math.round(100 * inside / all)}% inside`);
    assert.ok(show.dives.length >= 6, `${show.dives.length} visits`);
    assert.ok(show.drops.length && show.drops.every(d => show.dives.some(v => v.cut)), 'a chorus still cuts straight in');
    for (const l of show.lines.filter(l => l.flip))
        assert.ok(l.x === 0 && l.y === 0 && l.width <= 1.22, 'lines sung inside sit in the middle');
    assert.equal(compose({ title: 'x', artist: 'y', duration: 230 }, parseLrc(text), 'chrome').dives.length, 0);
});

test('a lookup that is cut off partway is not taken for a song without lyrics', async () => {
    const song = { title: 'Paper Boats', artist: 'Someone', duration: 200, album: '', browser: false };
    const other = { id: 9, trackName: 'Other', artistName: 'Else', duration: 100, syncedLyrics: '[00:01.00]no' };
    let calls = 0;
    await assert.rejects(lookup(song, async () => {
        if (++calls === 1)
            return other;
        throw new Error('429');
    }, 'http://x'));
    let why = null;
    assert.equal(await lookup(song, async () => [other], 'http://x', w => (why = w)), null);
    assert.equal(why.reason, 'no close match');
    assert.equal(why.closest.title, 'Other');
});

test('video titles that list a whole cast, or quote the song name', () => {
    const has = (title, channel, artist, name) => {
        const list = guesses({ title, artist: channel, browser: true });
        assert.ok(list.some(g => fold(g.title) === fold(name) && fold(g.artist) === fold(artist)), `${title}: ${JSON.stringify(list)}`);
    };
    has('Paper Moon - Night Film | Some Actor | Other Actor | Asha Example, Ravi Sample', 'Big Label', 'Ravi Sample', 'Paper Moon');
    has('"Paper Moon" Night Film Full Song With Lyrics | Asha Example', 'Big Label', 'Asha Example', 'Paper Moon');
    has('Paper Moon - Full Audio | Night Film | Some Actor| Asha Example', 'Big Label', 'Asha Example', 'Paper Moon');
    has('夜の楽団「紙の月」 Official Music Video', 'Channel', '夜の楽団', '紙の月');
    has('Someone - PAPER MOON(종이달) M/V', 'someonetv', 'Someone', 'Paper Moon');
});

// Every line below is made up.
const spelled = pairs => pairs.forEach(([from, to]) => assert.equal(toLatin(from), to));

test('Hindi is written the way people type it', () => {
    spelled([
        ['सड़क की पीली रोशनी में तेरा चेहरा देखा था', 'sadak ki peeli roshni mein tera chehra dekha tha'],
        ['कागज़ की नाव पे बैठ के निकले थे हम दोनों', 'kaagaz ki naav pe baith ke nikle the hum dono'],
        ['क्यों नहीं कहते हो जो आँखों में छुपा रखा है', 'kyun nahi kehte ho jo aankhon mein chhupa rakha hai'],
        ['तुझे ढूँढता फिरता हूँ मैं हर गली हर मोड़ पर', 'tujhe dhoondhta phirta hoon main har gali har mod par'],
        ['धड़कन लड़की समझना निकलना ज़िंदगी', 'dhadkan ladki samajhna nikalna zindagi'],
        ['मित्र सच्चाई ज्ञान विश्वास तस्वीर', 'mitra sacchai gyaan vishwaas tasveer'],
        ['जिंदगी नजर ज़िन्दगी', 'zindagi nazar zindagi'],
    ]);
});

test('Punjabi is written the way people type it', () => {
    spelled([
        ['ਮੈਨੂੰ ਲੱਗਦਾ ਏ ਤੇਰੇ ਬਿਨਾ ਸ਼ਹਿਰ ਸੁੰਨਾ ਹੋ ਗਿਆ', 'mainu lagda ae tere bina shehar sunna ho gaya'],
        ['ਪਿੰਡ ਦੀਆਂ ਗਲੀਆਂ ਵਿੱਚ ਤੇਰੀ ਯਾਦ ਘੁੰਮਦੀ ਰਹਿੰਦੀ', 'pind diyan galiyan vich teri yaad ghumdi rehndi'],
        ['ਤੈਨੂੰ ਵੇਖ ਕੇ ਚੰਨ ਵੀ ਸ਼ਰਮਾ ਜਾਂਦਾ ਏ ਸੋਹਣੀਏ', 'tenu vekh ke chann vi sharma jaanda ae sohniye'],
        ['ਸੜਕ ਕਰਦਾ ਪੱਕਾ ਸੱਚ ਪੜ੍ਹਦਾ ਆਇਆ ਕੁੜੀਆਂ ਪਿਆਰ', 'sadak karda pakka sach padhda aaya kudiyan pyaar'],
    ]);
});

test('English words in Indian letters come out as English', () => {
    spelled([
        ['पार्टी में डांस करेंगे सारी रात बेबी', 'party mein dance karenge saari raat baby'],
        ['ਨੱਚ ਲੈ ਅੱਜ ਫਲੋਰ ਤੇ ਬੇਬੀ', 'nach lai ajj floor te baby'],
        ['आई लव यू', 'I love you'], ['ਆਈ ਲਵ ਯੂ', 'I love you'],
        ['पार्टी आई', 'party aayi'], ['वन टू थ्री', 'one two three'],
    ]);
});

test('other languages, marks and numbers are left as they are', () => {
    for (const same of ['شب سرد و خیابان خالی', 'Hello street, 1 more time!', '夜のバス', 'ضوء الشارع', 'été à Paris', ''])
        assert.equal(toLatin(same), same);
    spelled([['"नहीं, नहीं!" (रात)', '"nahi, nahi!" (raat)'], ['Hello सड़क', 'Hello sadak'], ['१०० रातें।', '100 raatein.']]);
});

test('Urdu is spelled the way people type it, not translated', () => {
    spelled([
        ['یہ رات پرانی ہے', 'yeh raat purani hai'], ['سڑک کی روشنی میں تم نہیں ہو', 'sadak ki roshni mein tum nahi ho'],
        ['میں نے کہا، تو ہی ہے', 'main ne kaha, tu hi hai'], ['تم آؤ تو کیا ہو؟', 'tum aao toh kya ho?'],
        ['شامِ غم میں', 'shaam-e gham mein'], ['ہے ۱۰۰ راتیں۔', 'hai 100 raatein.'],
    ]);
    // A short line with none of Urdu's own letters still belongs to an Urdu song.
    const lines = linesToLatin(parseLrc('[00:01.00]یہ سڑک نہیں ہے\n[00:05.00]رات کا سفر\n[00:09.00]stay here'));
    assert.deepEqual(lines.map(l => l.text), ['Yeh sadak nahi hai', 'Raat ka safar', 'stay here']);
    assert.equal(lines[1].words.map(w => w.text).join(' '), 'Raat ka safar');
});

const sungAndTranslated = [['Sadak ki peeli roshni', 'The yellow light of the street'], ['Raat abhi baaki hai', 'There is still some of the night'], ['Tum kahan ho', 'Where are you now'],
    ['Khidki khuli hai', 'The window is open for you'], ['Subah door hai', 'And the morning is far']];

test('a translation under every line is left out', () => {
    for (const flip of [false, true]) {
        const text = sungAndTranslated.map(([a, b], i) => (flip ? [b, a] : [a, b]).map(t => `[00:${10 + i * 4}.00]${t}`).join('\n')).join('\n');
        const lines = parseLrc(text);
        assert.deepEqual(lines.map(l => l.text), sungAndTranslated.map(([a]) => a));
        assert.equal(lines[0].end, 14);
    }
    const file = `lines:\n${sungAndTranslated.map(([a, b], i) => `- text: ${a}\n  start_ms: ${10000 + i * 4000}\n  end_ms: ${10000 + i * 4000}\n- text: ${b}\n  start_ms: ${10000 + i * 4000}\n  end_ms: ${14000 + i * 4000}`).join('\n')}`;
    const lines = parseLyricsFile(file);
    assert.deepEqual([lines.length, lines[0].text, lines[0].end], [5, 'Sadak ki peeli roshni', 14]);
});

test('two voices at once are not mistaken for a translation', () => {
    const duet = Array.from({ length: 6 }, (_, i) => `[00:${10 + i * 4}.00]I will wait for you\n[00:${10 + i * 4}.00]and you will be there`).join('\n');
    assert.equal(parseLrc(duet).length, 12);
    assert.equal(parseLrc('[00:01.00]Raat hai\n[00:01.00]It is the night\n[00:05.00]Sadak\n[00:09.00]Roshni').length, 4);
});

test('versions without a translation are preferred', () => {
    const song = { title: 'Peeli Roshni', artist: 'Made Up', duration: 200, browser: false }, base = { trackName: song.title, artistName: song.artist, duration: 200 };
    const lrc = (n, both) => Array.from({ length: 3 }, () => sungAndTranslated).flat().map(([a, b], i) => `[00:${10 + i}.00]${n ? b : a}${both ? `\n[00:${10 + i}.00]${b}` : ''}`).join('\n');
    const plain = { ...base, id: 1, duration: 197, syncedLyrics: lrc(0) }, mixed = { ...base, id: 2, syncedLyrics: lrc(0, true) }, translated = { ...base, id: 3, syncedLyrics: lrc(1) };
    assert.equal(pick(song, guesses(song), [mixed, plain]).found, plain);
    assert.equal(pick(song, guesses(song), [translated, plain, plain]).found, plain);
    assert.equal(pick(song, guesses(song), [mixed]).found, mixed, 'better than nothing');
    assert.equal(pick(song, guesses(song), [translated]).found, translated, 'an English song stays');
});

test('converting keeps every word on time', () => {
    const lines = parseLrc('[00:01.00]सड़क की  पीली, रोशनी\n[00:05.00]stay here\n[00:08.00]<00:08.00>ਤੇਰੀ <00:08.70>ਯਾਦ <00:09.40>ਆਉਂਦੀ');
    const before = JSON.stringify(lines), out = linesToLatin(lines);
    assert.deepEqual(out.map(l => l.text), ['Sadak ki peeli, roshni', 'stay here', 'Teri yaad aundi']);
    out.forEach((l, i) => {
        assert.deepEqual(l.words.map(w => [w.start, w.end]), lines[i].words.map(w => [w.start, w.end]));
        assert.equal(l.words.map(w => w.text).join(' '), l.text);
        assert.equal(l.exact, lines[i].exact);
    });
    assert.equal(JSON.stringify(lines), before, 'the original lines are untouched');
    assert.equal(out[1], lines[1]);
});

test('no Hindi or Punjabi letters are ever left behind', () => {
    const letters = [[0x915, 0x939], [0xa15, 0xa39]].flatMap(([a, b]) => Array.from({ length: b - a + 1 }, (_, i) => String.fromCodePoint(a + i))).filter(c => /\p{L}/u.test(c));
    let seed = 7;
    const pick = list => list[(seed = (seed * 48271) % 2147483647) % list.length];
    for (let i = 0; i < 4000; i++) {
        const shift = i % 2 ? 0x100 : 0, sign = c => String.fromCodePoint(c + shift);
        const own = letters.filter(c => (c.codePointAt(0) >= 0xa00) === !!shift);
        let word = '';
        for (let k = 0; k < 1 + i % 5; k++)
            word += pick(own) + pick(['', '', sign(0x93e), sign(0x93f), sign(0x940), sign(0x941), sign(0x947), sign(0x94b), sign(0x94d), sign(0x902), sign(0x93c)]);
        assert.match(toLatin(word), /^[a-zA-Z' -]+$/, word);
    }
});

test('a Hindi title still marks its chorus', () => {
    const say = (start, text) => ({ start, end: start + 2, text, words: splitWords(text).map((t, i, all) => ({ text: t, start: start + i * 2 / all.length, end: start + (i + 1) * 2 / all.length })) });
    const lines = linesToLatin([say(1, 'सड़क सूनी'), say(20, 'पीली रोशनी'), say(40, 'पीली रोशनी'), say(60, 'पीली रोशनी')]);
    assert.ok(findChoruses(lines, 'पीली रोशनी').length > 0);
    assert.ok(findChoruses(lines, 'Peeli Roshni').length > 0);
});

test('the first play learns where a song is loud and quiet', () => {
    const learner = new Learner();
    for (let t = 0; t < 60; t += 1 / 60)
        learner.add(t, { bass: t < 30 ? 0.1 : 0.9, level: t < 30 ? 0.1 : 0.9, beat: t % 0.5 < 1 / 60 ? 1 : 0, bpm: 120 });
    const { energy, bpm } = learner.profile(60);
    assert.equal(energy.length, 120);
    assert.equal(bpm, 120);
    assert.ok(energy[10] < 0.1 && energy[100] > 0.9);
});

test('a song that was mostly skipped teaches nothing', () => {
    const learner = new Learner();
    for (let t = 0; t < 20; t += 1 / 60)
        learner.add(t, { bass: 0.5, level: 0.5, beat: 0, bpm: 0 });
    learner.add(-1, { bass: 1, level: 1, beat: 1, bpm: 1 });
    assert.equal(learner.profile(60), null);
    assert.equal(learner.profile(0), null);
});
