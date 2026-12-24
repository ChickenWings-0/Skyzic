#!/usr/bin/env -S gjs -m
// Runs beside the GNOME extension and does its heavy work: player tracking, sound and lyrics.
// Writes one JSON message per line; reads one JSON command per line.
//
// Out: {song}, {palette}, {playing}, {line}, {l: [bass, mid, high, level, beat, bpm]}
// In:  {listen: bool}, {lines: bool}, {online: bool}, {latin: bool}, {save: {bpm?, bpmScale?}}, {timing: true} after the show closes

import Gio from 'gi://Gio';
import GioUnix from 'gi://GioUnix';
import GLib from 'gi://GLib';
import { PlayerTracker } from './player.js';
import { Listener } from './audio.js';
import * as library from './library.js';
import { linesToLatin } from '../core/latin.js';

const loop = new GLib.MainLoop(null, false);
const out = new GioUnix.OutputStream({ fd: 1, close_fd: false });
const say = message => {
    try {
        out.write_all(new TextEncoder().encode(`${JSON.stringify(message)}\n`), null);
    } catch {
        // The extension is gone, so there's nobody left to help.
        loop.quit();
    }
};

const state = { listen: false, online: true, latin: true, song: null, lines: [], shown: [], playing: false, line: null, wanted: false, delay: 0, cancel: null };

const listener = new Listener(r => say({ l: [r.bass, r.mid, r.high, r.level, r.beat].map(v => +v.toFixed(3)).concat(+r.bpm.toFixed(1)) }));

function tune() {
    if (state.listen && state.playing && state.song)
        listener.follow(state.song.player);
    else
        listener.stop();
}

// Lyrics keep the timing set during the show: per speaker or headphone, and per video.
function findDelay() {
    const song = state.song;
    if (!song)
        return;
    const own = library.recall(song).delay ?? 0;
    state.delay = own;
    library.findOutput(name => {
        if (state.song === song)
            state.delay = own + library.deviceOffset(name);
    });
}

async function change(song) {
    state.cancel?.cancel();
    const cancel = state.cancel = new Gio.Cancellable();
    const same = song && state.song?.id === song.id;
    state.song = song;
    if (!same) {
        state.lines = state.shown = [];
        const known = song ? library.recall(song) : {};
        say({ song: song ? { title: song.title, artist: song.artist, browser: song.browser, player: song.player, bpm: known.bpm ?? 0, bpmScale: known.bpmScale ?? 1, lyrics: null } : null });
    }
    tune();
    findDelay();
    if (!song)
        return;
    const cover = await library.loadCover(song.art, cancel);
    if (cancel.is_cancelled())
        return;
    say({ palette: library.coverPalette(cover, song) });
    const { lines, instrumental } = await library.findLyrics(song, { online: state.online, cancel });
    if (cancel.is_cancelled())
        return;
    state.lines = lines;
    write();
    say({ lyrics: lines.length > 0, instrumental });
}

const tracker = new PlayerTracker({
    onChange: change,
    onClock: ({ playing }) => {
        if (playing !== state.playing) {
            state.playing = playing;
            say({ playing });
            tune();
        }
    },
});

// Each word comes with how long until it's sung, so the bar can light it up on time by itself.
function describe(line, position, same) {
    let from = 0;
    const words = line.words.map(w => {
        const at = line.text.indexOf(w.text, from);
        from = at < 0 ? from : at + w.text.length;
        return [w.text, Math.round((w.start - position) * 1000), Math.round((w.end - w.start) * 1000), at < 0 || /\s/.test(line.text[from] ?? '')];
    });
    return { text: line.text, same, words };
}

// Hindi, Punjabi and Urdu in English letters, if wanted. The timing of each word stays as it was.
function write() {
    state.shown = state.latin ? linesToLatin(state.lines) : state.lines;
}

const LEAD = 0.25;
GLib.timeout_add(GLib.PRIORITY_DEFAULT, 120, () => {
    const { position: heard, playing } = tracker.clock(), position = heard - state.delay;
    const now = state.wanted && playing ? state.shown.findLast(l => l.start <= position + LEAD && position < l.end + 1.5) ?? null : null;
    const began = GLib.get_monotonic_time() / 1e6 - position;
    const jumped = now && Math.abs(began - state.began) > 0.15;
    if (now !== state.line || jumped) {
        const same = now === state.line;
        state.line = now;
        state.began = began;
        say({ line: now?.words.length ? describe(now, position, same) : null });
    }
    return GLib.SOURCE_CONTINUE;
});

const input = new Gio.DataInputStream({ base_stream: new GioUnix.InputStream({ fd: 0, close_fd: false }) });
const read = () => input.read_line_async(GLib.PRIORITY_DEFAULT, null, (s, res) => {
    let line = null;
    try {
        [line] = s.read_line_finish_utf8(res);
    } catch {
        // Treated the same as the extension going away.
    }
    if (line === null) {
        listener.stop();
        loop.quit();
        return;
    }
    try {
        const c = JSON.parse(line);
        if ('listen' in c) {
            state.listen = c.listen;
            tune();
        }
        if ('lines' in c)
            state.wanted = c.lines;
        if ('latin' in c) {
            state.latin = c.latin;
            write();
        }
        if (c.timing)
            findDelay();
        if ('online' in c)
            state.online = c.online;
        if (c.save && state.song)
            library.remember(state.song, c.save);
    } catch (e) {
        console.warn(`Skyzic helper did not understand a command: ${e.message}`);
    }
    read();
});
read();
loop.run();
