import test from 'node:test';
import assert from 'node:assert/strict';
import { cleanTitle, cleanArtist, mainArtist, guesses, fold } from '../core/names.js';
import { similarity, pick, score } from '../core/match.js';
import { parseLrc, parseLyricsFile, readLyrics, syllables, splitWords } from '../core/lyrics.js';
import { compose, findChoruses, wrap, sample, titleCard, pickStyle } from '../core/compose.js';
import { paletteFromPixels, seedOf } from '../core/palette.js';
import { Analyzer } from '../core/analyzer.js';
import { lookup } from '../core/lookup.js';
import { WaveMotion, UNIFORMS } from '../core/waves.js';
import { demos } from '../core/demo.js';

const still = { bass: 0, mid: 0, high: 0, level: 0, beat: 0 };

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
        for (const style of ['afterglow', 'chrome', 'velvet']) {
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

test('style follows the song', () => {
    assert.equal(pickStyle([]), 'pulse');
    assert.equal(pickStyle([say(1, 'a b c d e f g h')]), 'chrome');
    assert.equal(pickStyle([say(1, 'slow words')]), 'velvet');
    assert.equal(pickStyle([say(1, 'some words here now')]), 'afterglow');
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
    assert.equal(asked.length, 1);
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
