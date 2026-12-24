// Follows whatever is playing, through MPRIS. The player that started most recently wins.

import Gio from 'gi://Gio';
import GLib from 'gi://GLib';

const PREFIX = 'org.mpris.MediaPlayer2.';
const PATH = '/org/mpris/MediaPlayer2';
const PLAYER = 'org.mpris.MediaPlayer2.Player';
const PROPS = 'org.freedesktop.DBus.Properties';
const BROWSERS = /^(firefox|chromium|chrome|brave|vivaldi|opera|edge|librewolf|zen|floorp|epiphany|waterfox|plasma-browser)/i;

export class PlayerTracker {
    // onChange(song | null) fires for a new song; onClock({ position, playing }) for everything else.
    constructor({ onChange, onClock }) {
        this.onChange = onChange;
        this.onClock = onClock;
        this.players = new Map();
        this.current = null;
        this.songKey = null;
        this.bus = Gio.DBus.session;
        this.subs = [
            this.bus.signal_subscribe('org.freedesktop.DBus', 'org.freedesktop.DBus', 'NameOwnerChanged', null, PREFIX.slice(0, -1),
                Gio.DBusSignalFlags.MATCH_ARG0_NAMESPACE, (_c, _s, _p, _i, _n, params) => {
                    const [name, , owner] = params.deepUnpack();
                    if (owner)
                        this.#add(name, owner);
                    else
                        this.#remove(name);
                }),
        ];
        this.ready = this.#scan();
        // Players only announce jumps, so check now and then for slow drift.
        this.timer = GLib.timeout_add(GLib.PRIORITY_DEFAULT, 2000, () => {
            this.#poll();
            return GLib.SOURCE_CONTINUE;
        });
    }

    destroy() {
        this.gone = true;
        GLib.source_remove(this.timer);
        this.subs.forEach(id => this.bus.signal_unsubscribe(id));
        for (const p of this.players.values())
            p.subs.forEach(id => this.bus.signal_unsubscribe(id));
        this.players.clear();
    }

    #call(dest, path, iface, method, args, type) {
        return new Promise((resolve, reject) => {
            this.bus.call(dest, path, iface, method, args, type ? new GLib.VariantType(type) : null,
                Gio.DBusCallFlags.NO_AUTO_START, 1500, null, (bus, res) => {
                    try {
                        resolve(bus.call_finish(res).recursiveUnpack());
                    } catch (e) {
                        reject(e);
                    }
                });
        });
    }

    async #scan() {
        const [names] = await this.#call('org.freedesktop.DBus', '/org/freedesktop/DBus', 'org.freedesktop.DBus', 'ListNames', null, '(as)');
        await Promise.all(names.filter(n => n.startsWith(PREFIX)).map(async n => {
            try {
                const [owner] = await this.#call('org.freedesktop.DBus', '/org/freedesktop/DBus', 'org.freedesktop.DBus', 'GetNameOwner', new GLib.Variant('(s)', [n]), '(s)');
                await this.#add(n, owner);
            } catch {
                // It closed while we were looking.
            }
        }));
    }

    async #add(name, owner) {
        this.#remove(name);
        const p = { name, owner, status: 'Stopped', metadata: {}, startedAt: 0, subs: [], position: 0, at: 0 };
        this.players.set(name, p);
        p.subs.push(this.bus.signal_subscribe(owner, PROPS, 'PropertiesChanged', PATH, PLAYER, Gio.DBusSignalFlags.NONE,
            (_c, _s, _p, _i, _n, params) => {
                const [, changed] = params.recursiveUnpack();
                this.#update(p, changed);
            }));
        p.subs.push(this.bus.signal_subscribe(owner, PLAYER, 'Seeked', PATH, null, Gio.DBusSignalFlags.NONE,
            (_c, _s, _p, _i, _n, params) => {
                this.#place(p, params.recursiveUnpack()[0]);
                if (p === this.current)
                    this.#clock();
            }));
        try {
            const [all] = await this.#call(name, PATH, PROPS, 'GetAll', new GLib.Variant('(s)', [PLAYER]), '(a{sv})');
            if (this.players.get(name) === p)
                await this.#update(p, all);
        } catch {
            // Some players list themselves before they are ready. They'll send changes later.
        }
    }

    #remove(name) {
        const p = this.players.get(name);
        if (!p)
            return;
        p.subs.forEach(id => this.bus.signal_unsubscribe(id));
        this.players.delete(name);
        this.#choose();
    }

    async #update(p, changed) {
        if ('Metadata' in changed)
            p.metadata = changed.Metadata ?? {};
        if ('Position' in changed)
            this.#place(p, changed.Position);
        if ('PlaybackStatus' in changed && changed.PlaybackStatus !== p.status) {
            if (changed.PlaybackStatus === 'Playing')
                p.startedAt = GLib.get_monotonic_time();
            p.status = changed.PlaybackStatus;
        }
        // Say what changed at once, then correct the position when the player answers.
        this.#choose();
        await this.#fetchPosition(p);
        if (p === this.current)
            this.#clock();
    }

    #place(p, microseconds) {
        p.position = Number(microseconds) / 1e6;
        p.at = GLib.get_monotonic_time();
    }

    async #fetchPosition(p) {
        try {
            const [value] = await this.#call(p.name, PATH, PROPS, 'Get', new GLib.Variant('(ss)', [PLAYER, 'Position']), '(v)');
            this.#place(p, value);
        } catch {
            // Keep counting from the last known position.
        }
    }

    async #poll() {
        const p = this.current;
        if (!p || this.gone)
            return;
        await this.#fetchPosition(p);
        if (p === this.current && !this.gone)
            this.#clock();
    }

    #choose() {
        const list = [...this.players.values()].filter(p => p.metadata['xesam:title']);
        const playing = list.filter(p => p.status === 'Playing').sort((a, b) => b.startedAt - a.startedAt);
        const next = playing[0] ?? (list.includes(this.current) ? this.current : list.sort((a, b) => b.startedAt - a.startedAt)[0]) ?? null;
        this.current = next;
        const song = next ? readSong(next) : null;
        const key = song ? song.id : null;
        if (key !== this.songKey) {
            this.songKey = key;
            this.onChange?.(song);
        } else if (song && song.art !== this.art) {
            // Browsers often send the picture a moment after the title.
            this.onChange?.(song);
        }
        this.art = song?.art ?? null;
        if (next)
            this.#clock();
        else
            this.onClock?.({ position: 0, playing: false });
    }

    #clock() {
        this.onClock?.(this.clock());
    }

    clock() {
        const p = this.current;
        if (!p)
            return { position: 0, playing: false };
        const playing = p.status === 'Playing';
        const passed = playing && p.at ? (GLib.get_monotonic_time() - p.at) / 1e6 : 0;
        return { position: p.position + passed, playing };
    }
}

export function readSong(p) {
    const m = p.metadata;
    const artists = [m['xesam:artist']].flat().filter(Boolean);
    const player = p.name.slice(PREFIX.length).split('.')[0];
    const title = String(m['xesam:title'] ?? '');
    const artist = artists.join(', ');
    const duration = Number(m['mpris:length'] ?? 0) / 1e6;
    return {
        id: `${player}|${artist}|${title}|${Math.round(duration)}`,
        title, artist, duration,
        album: String(m['xesam:album'] ?? ''),
        art: m['mpris:artUrl'] || null,
        player, browser: BROWSERS.test(player),
    };
}
