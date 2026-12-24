#!/usr/bin/env -S gjs -m
// Runs beside the GNOME extension and does its heavy work: player tracking, sound and lyrics.
// Writes one JSON message per line; reads one JSON command per line.
//
// Out: {song}, {palette}, {playing}, {line}, {l: [bass, mid, high, level, beat, bpm]}
// In:  {listen: bool}, {lyrics: bool}, {online: bool}, {save: {bpm?, bpmScale?}}

import Gio from 'gi://Gio';
import GioUnix from 'gi://GioUnix';
import GLib from 'gi://GLib';
import { PlayerTracker } from './player.js';
import { Listener } from './audio.js';
import * as library from './library.js';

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

const state = { listen: false, online: true, song: null, lines: [], playing: false, line: null, cancel: null };

const listener = new Listener(r => say({ l: [r.bass, r.mid, r.high, r.level, r.beat].map(v => +v.toFixed(3)).concat(+r.bpm.toFixed(1)) }));

function tune() {
    if (state.listen && state.playing && state.song)
        listener.follow(state.song.player);
    else
        listener.stop();
}

async function change(song) {
    state.cancel?.cancel();
    const cancel = state.cancel = new Gio.Cancellable();
    const same = song && state.song?.id === song.id;
    state.song = song;
    if (!same) {
        state.lines = [];
        const known = song ? library.recall(song) : {};
        say({ song: song ? { title: song.title, artist: song.artist, browser: song.browser, player: song.player, bpm: known.bpm ?? 0, bpmScale: known.bpmScale ?? 1, lyrics: null } : null });
    }
    tune();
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

GLib.timeout_add(GLib.PRIORITY_DEFAULT, 120, () => {
    if (state.lines.length) {
        const { position, playing } = tracker.clock();
        const now = playing ? state.lines.findLast(l => l.start <= position + 0.15 && position < l.end + 1.5) : null;
        if ((now?.text ?? null) !== state.line) {
            state.line = now?.text ?? null;
            say({ line: state.line });
        }
    } else if (state.line) {
        state.line = null;
        say({ line: null });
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
