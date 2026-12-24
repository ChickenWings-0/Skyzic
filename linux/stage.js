#!/usr/bin/env -S gjs -m
// The fullscreen show. Started by the extension, or by hand:
//   gjs -m linux/stage.js [--monitors=DP-1,HDMI-1] [--idle] [--demo=afterglow|chrome|velvet|pulse] [--window]
// For tests, --report=FILE (or SKYZIC_REPORT) keeps writing what the show is doing to a file.
// While it runs, a line saying "leave" on standard input closes it gracefully.

import Gdk from 'gi://Gdk?version=4.0';
import Gio from 'gi://Gio';
import GioUnix from 'gi://GioUnix';
import GLib from 'gi://GLib';
import Gtk from 'gi://Gtk?version=4.0';
import System from 'system';
import { createView, root } from './web.js';
import { PlayerTracker } from './player.js';
import { Listener } from './audio.js';
import * as library from './library.js';
import { openSettings } from './settings.js';

const options = Object.fromEntries(ARGV.map(a => a.replace(/^--/, '').split('=')).map(([k, v]) => [k, v ?? true]));
const settings = openSettings(root);

const later = (ms, f) => GLib.timeout_add(GLib.PRIORITY_DEFAULT, ms, () => (f(), GLib.SOURCE_REMOVE));

class StageApp {
    constructor(app) {
        this.app = app;
        this.views = [];
        this.song = null;
        this.sent = null;
        this.delay = { device: 0, song: 0, name: null };
        this.late = [];
        this.cancel = null;
        this.learned = null;
        this.quietSince = 0;
        this.inhibitor = 0;
    }

    start() {
        const all = [...Array(Gdk.Display.get_default().get_monitors().get_n_items()).keys()]
            .map(i => Gdk.Display.get_default().get_monitors().get_item(i));
        const names = typeof options.monitors === 'string' ? options.monitors.split(',') : [];
        const chosen = all.filter(m => names.includes(m.get_connector()));
        (chosen.length ? chosen : all.slice(0, 1)).forEach(m => this.#open(m));

        const report = options.report ?? GLib.getenv('SKYZIC_REPORT');
        if (report)
            GLib.timeout_add(GLib.PRIORITY_DEFAULT, 200, () => {
                this.#report(report);
                return GLib.SOURCE_CONTINUE;
            });
        if (options.demo)
            return;
        this.listener = new Listener(r => this.#sound(r));
        this.tracker = new PlayerTracker({
            onChange: song => this.#change(song),
            onClock: clock => this.#clock(clock),
        });
        this.tracker.ready.then(() => {
            if (!this.song)
                this.#send(null);
        });
        this.#findOutput();
        this.timer = GLib.timeout_add_seconds(GLib.PRIORITY_DEFAULT, 5, () => {
            this.#findOutput();
            this.#watchQuiet();
            return GLib.SOURCE_CONTINUE;
        });
    }

    #open(monitor) {
        const { view, manager } = createView();
        const black = new Gdk.RGBA();
        black.parse('#000');
        view.set_background_color(black);
        const window = new Gtk.ApplicationWindow({ application: this.app, title: 'Skyzic', child: view, decorated: false });
        const entry = { view, window, ready: false };
        this.views.push(entry);
        manager.connect('script-message-received::skyzic', (_, value) => this.#hear(entry, JSON.parse(value.to_string())));
        window.connect('close-request', () => {
            this.quit();
            return false;
        });
        view.connect('web-process-terminated', () => {
            console.warn('Skyzic: the picture stopped unexpectedly, so Stage is closing.');
            this.quit();
        });
        const query = options.demo ? `demo=${encodeURIComponent(options.demo)}` : '';
        view.load_uri(`skyzic://app/stage/index.html?${query}`);
        window.set_cursor(Gdk.Cursor.new_from_name('none', null));
        if (options.window)
            window.set_default_size(1280, 720);
        else
            window.fullscreen_on_monitor(monitor);
        window.present();
        view.grab_focus();
    }

    #tell(entry, code) {
        entry.view.evaluate_javascript(code, -1, null, null, null, null);
    }

    #all(code) {
        this.views.filter(e => e.ready).forEach(e => this.#tell(e, code));
    }

    #hear(entry, message) {
        if (message.type === 'ready') {
            entry.ready = true;
            const style = settings.get_string('stage-style');
            this.#tell(entry, `skyzic.settings(${JSON.stringify({ style, calm: settings.get_boolean('stage-calm') })})`);
            if (this.sent)
                this.#tell(entry, this.sent);
            if (this.tracker)
                this.#clock(this.tracker.clock());
        } else if (message.type === 'close') {
            this.quit();
        } else if (message.type === 'error') {
            console.error(`Skyzic Stage: ${message.message}`);
            later(6000, () => this.quit());
        } else if (message.type === 'nudge' && this.song) {
            this.#nudge(message.by);
        }
    }

    #report(path) {
        this.views.forEach((e, i) => e.ready && e.view.call_async_javascript_function('return JSON.stringify(skyzic.state())', -1, null, null, null, null, (v, res) => {
            try {
                const state = JSON.parse(v.call_async_javascript_function_finish(res).to_string());
                GLib.file_set_contents(`${path}.${i}`, JSON.stringify({ ...state, clock: this.tracker?.clock() ?? null, delay: this.delay }));
            } catch {
                // The page is closing.
            }
        }));
    }

    leave() {
        if (this.views.some(e => e.ready))
            this.#all('skyzic.leave()');
        else
            this.quit();
        later(1500, () => this.quit());
    }

    quit() {
        if (this.done)
            return;
        this.done = true;
        this.#learn();
        this.cancel?.cancel();
        this.listener?.stop();
        this.tracker?.destroy();
        if (this.timer)
            GLib.source_remove(this.timer);
        this.app.quit();
    }

    // null means nothing is playing.
    #send(song) {
        this.sent = song ? `skyzic.song(${JSON.stringify(song)})` : 'skyzic.nothing()';
        this.#all(this.sent);
    }

    async #change(song) {
        const same = song && this.song?.id === song.id;
        if (!same)
            this.#learn();
        this.song = song;
        this.cancel?.cancel();
        const cancel = this.cancel = new Gio.Cancellable();
        if (!song) {
            this.listener.stop();
            this.#send(null);
            return;
        }
        const known = library.recall(song);
        this.delay.song = known.delay ?? 0;
        if (!same)
            this.learned = { energy: [], beats: 0, count: 0, bpm: 0 };
        this.listener.follow(song.player);
        const [{ lines }, cover] = await Promise.all([
            library.findLyrics(song, { online: settings.get_boolean('lyrics-online'), cancel }),
            library.loadCover(song.art, cancel),
        ]);
        if (cancel.is_cancelled())
            return;
        this.#send({
            ...song, lines, art: library.coverAsDataUrl(cover), profile: known.profile ?? null,
        });
        this.#clock(this.tracker.clock());
    }

    #clock(clock) {
        const offset = -(this.delay.device + this.delay.song);
        this.#all(`skyzic.clock(${JSON.stringify({ ...clock, offset })})`);
        // Pressing the button is like watching a video: keep the screen awake while music plays.
        const awake = clock.playing && !options.idle;
        if (awake && !this.inhibitor)
            this.inhibitor = this.app.inhibit(this.views[0]?.window ?? null, Gtk.ApplicationInhibitFlags.IDLE, 'Showing lyrics');
        if (!awake && this.inhibitor) {
            this.app.uninhibit(this.inhibitor);
            this.inhibitor = 0;
        }
    }

    #sound(r) {
        const now = GLib.get_monotonic_time() / 1e6;
        // Hold levels back by the output's delay, so motion lands with what's heard.
        this.late.push({ at: now + this.delay.device, v: [r.bass, r.mid, r.high, r.level, r.beat].map(x => +x.toFixed(3)) });
        let ready = null;
        while (this.late.length && this.late[0].at <= now)
            ready = this.late.shift().v;
        if (ready)
            this.#all(`skyzic.levels([${ready}])`);
        if (this.learned && this.tracker) {
            const clock = this.tracker.clock(), slot = Math.floor(clock.position * 2);
            if (clock.playing && slot >= 0 && slot < 2400) {
                const e = this.learned.energy;
                e[slot] = Math.max(e[slot] ?? 0, 0.6 * r.level + 0.4 * r.bass);
                this.learned.beats += r.beat;
                this.learned.count++;
                this.learned.bpm = r.bpm || this.learned.bpm;
            }
        }
    }

    // After most of a song has been heard, remember where it's loud and quiet for next time.
    #learn() {
        const l = this.learned, song = this.song;
        this.learned = null;
        if (!l || !song?.duration)
            return;
        const heard = l.energy.filter(v => v !== undefined).length;
        if (heard < song.duration * 2 * 0.6)
            return;
        const raw = Array.from({ length: Math.ceil(song.duration * 2) }, (_, i) => l.energy[i] ?? null);
        const sorted = raw.filter(v => v !== null).sort((a, b) => a - b);
        const lo = sorted[Math.floor(sorted.length * 0.05)], hi = sorted[Math.floor(sorted.length * 0.95)];
        const energy = raw.map((v, i) => {
            const near = raw.slice(Math.max(0, i - 3), i + 4).filter(x => x !== null);
            const mean = near.length ? near.reduce((a, b) => a + b, 0) / near.length : (lo + hi) / 2;
            return +Math.min(1, Math.max(0, (mean - lo) / (hi - lo || 1))).toFixed(2);
        });
        library.remember(song, { profile: { energy, bpm: Math.round(l.bpm), punch: +(l.beats / l.count * 4).toFixed(2) } });
    }

    #nudge(by) {
        // Videos have their own intros, so they're adjusted one by one. Everything else is the speaker's delay.
        const which = this.song.browser ? 'song' : 'device';
        this.delay[which] = Math.round((this.delay[which] + by) * 100) / 100;
        if (which === 'song')
            library.remember(this.song, { delay: this.delay.song });
        else if (this.delay.name)
            library.setDeviceOffset(this.delay.name, this.delay.device);
        this.#clock(this.tracker.clock());
        const ms = Math.round(this.delay[which] * 1000);
        const text = ms === 0 ? 'Lyrics on time' : `Lyrics ${Math.abs(ms)} ms ${ms > 0 ? 'later' : 'earlier'}`;
        this.#all(`skyzic.say(${JSON.stringify(text)})`);
    }

    #findOutput() {
        try {
            const p = Gio.Subprocess.new(['pactl', 'get-default-sink'], Gio.SubprocessFlags.STDOUT_PIPE | Gio.SubprocessFlags.STDERR_SILENCE);
            p.communicate_utf8_async(null, null, (proc, res) => {
                const name = proc.communicate_utf8_finish(res)[1]?.trim();
                if (name && name !== this.delay.name) {
                    this.delay.name = name;
                    this.delay.device = library.deviceOffset(name);
                }
            });
        } catch {
            // Without it, timing just isn't remembered per output.
        }
    }

    // A show that started by itself also ends by itself once the music does.
    #watchQuiet() {
        if (this.tracker.clock().playing) {
            this.quietSince = 0;
            return;
        }
        this.quietSince ||= GLib.get_monotonic_time();
        if (options.idle && GLib.get_monotonic_time() - this.quietSince > 30e6)
            this.leave();
    }
}

const app = new Gtk.Application({ application_id: 'io.github.chickenwings_0.Skyzic', flags: Gio.ApplicationFlags.NON_UNIQUE });
app.connect('activate', () => {
    const stage = new StageApp(app);
    stage.start();
    const input = new Gio.DataInputStream({ base_stream: new GioUnix.InputStream({ fd: 0, close_fd: false }) });
    const listen = () => input.read_line_async(GLib.PRIORITY_DEFAULT, null, (s, res) => {
        try {
            const [line] = s.read_line_finish_utf8(res);
            if (line === null)
                return;
            if (line.trim() === 'leave')
                stage.leave();
            listen();
        } catch {
            // Standard input isn't readable; nothing to listen to.
        }
    });
    listen();
});
app.run([System.programInvocationName]);
