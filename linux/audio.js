// Listens to one app's sound, or to everything if that app can't be singled out.
// The stream is marked as a monitor, so Bluetooth headphones stay in music mode.

import Gio from 'gi://Gio';
import GLib from 'gi://GLib';
import { Analyzer } from '../core/analyzer.js';

const RATE = 48000;

function run(argv) {
    return new Promise(resolve => {
        try {
            const p = Gio.Subprocess.new(argv, Gio.SubprocessFlags.STDOUT_PIPE | Gio.SubprocessFlags.STDERR_SILENCE);
            p.communicate_utf8_async(null, null, (proc, res) => {
                try {
                    resolve(proc.communicate_utf8_finish(res)[1] ?? '');
                } catch {
                    resolve('');
                }
            });
        } catch {
            resolve('');
        }
    });
}

// Which stream belongs to this player? Prefers one that is actually making sound.
export function findStream(inputs, player) {
    const want = (player ?? '').toLowerCase().replace(/[^a-z0-9]/g, '');
    if (!want)
        return null;
    const tidy = s => (s ?? '').toLowerCase().replace(/[^a-z0-9]/g, '');
    const matches = inputs.filter(i => {
        const p = i.properties ?? {};
        return ['application.name', 'application.process.binary', 'node.name', 'application.id', 'pipewire.access.portal.app_id']
            .some(k => {
                const have = tidy(p[k]);
                return have && (have.includes(want) || have.length > 3 && want.includes(have));
            });
    });
    return (matches.find(i => !i.corked) ?? matches[0])?.index ?? null;
}

export class Listener {
    constructor(onReading) {
        this.onReading = onReading;
        this.analyzer = new Analyzer(RATE);
        this.player = null;
        this.stream = undefined;
        this.proc = null;
        this.wanted = false;
    }

    // Start, or switch to another player.
    async follow(player) {
        this.wanted = true;
        this.player = player;
        await this.#check();
        this.timer ??= GLib.timeout_add(GLib.PRIORITY_DEFAULT, 3000, () => {
            this.#check();
            return GLib.SOURCE_CONTINUE;
        });
    }

    stop() {
        this.wanted = false;
        if (this.timer)
            GLib.source_remove(this.timer);
        this.timer = null;
        this.#close();
        this.stream = undefined;
    }

    async #check() {
        if (this.checking)
            return;
        this.checking = true;
        let inputs = [];
        try {
            inputs = JSON.parse(await run(['pactl', '-f', 'json', 'list', 'sink-inputs']) || '[]');
        } catch {
            inputs = [];
        }
        this.checking = false;
        if (!this.wanted)
            return;
        const stream = findStream(inputs, this.player);
        if (stream !== this.stream || !this.proc) {
            this.stream = stream;
            this.#open(stream);
        }
    }

    #close() {
        this.cancel?.cancel();
        this.cancel = null;
        this.proc?.force_exit();
        this.proc = null;
    }

    #open(stream) {
        this.#close();
        const source = stream === null ? ['--device=@DEFAULT_MONITOR@'] : [`--monitor-stream=${stream}`];
        const argv = ['parec', '--raw', '--format=float32le', `--rate=${RATE}`, '--channels=1', '--latency-msec=16',
            '--client-name=Skyzic', '--stream-name=Skyzic visuals', '--property=stream.monitor=true', ...source];
        try {
            this.proc = Gio.Subprocess.new(argv, Gio.SubprocessFlags.STDOUT_PIPE | Gio.SubprocessFlags.STDERR_SILENCE);
        } catch {
            this.proc = null;
            return;
        }
        this.cancel = new Gio.Cancellable();
        this.#read(this.proc, this.proc.get_stdout_pipe(), this.cancel, new Uint8Array(0));
    }

    #read(proc, pipe, cancel, rest) {
        pipe.read_bytes_async(6400, GLib.PRIORITY_DEFAULT, cancel, (p, res) => {
            let bytes;
            try {
                bytes = p.read_bytes_finish(res).toArray();
            } catch {
                return;
            }
            if (!bytes.length) {
                if (this.proc === proc)
                    this.proc = null;
                return;
            }
            const all = new Uint8Array(rest.length + bytes.length);
            all.set(rest);
            all.set(bytes, rest.length);
            const whole = all.length - all.length % 4;
            this.analyzer.push(new Float32Array(all.buffer, 0, whole / 4), this.onReading);
            this.#read(proc, pipe, cancel, all.slice(whole));
        });
    }
}
