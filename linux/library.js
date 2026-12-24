// Lyrics and covers: looked up once, then kept on this computer.

import Gio from 'gi://Gio';
import GLib from 'gi://GLib';
import Soup from 'gi://Soup?version=3.0';
import GdkPixbuf from 'gi://GdkPixbuf';
import { fold } from '../core/names.js';
import { lookup, LRCLIB, RULES } from '../core/lookup.js';
import { readLyrics } from '../core/lyrics.js';
import { paletteFromPixels, paletteFromSeed, seedOf } from '../core/palette.js';

const API = GLib.getenv('SKYZIC_LYRICS_API') ?? LRCLIB;
const DAY = 86400;
const session = new Soup.Session({ timeout: 15, user_agent: 'synced-lyrics-client/1.0' });

function folder(kind, base = GLib.get_user_cache_dir()) {
    const path = GLib.build_filenamev([base, 'skyzic', kind]);
    GLib.mkdir_with_parents(path, 0o700);
    return path;
}

const keyOf = song => GLib.compute_checksum_for_string(GLib.ChecksumType.SHA1, `${fold(song.artist)}|${fold(song.title)}|${Math.round((song.duration ?? 0) / 3)}`, -1);

function readJson(path) {
    try {
        return JSON.parse(new TextDecoder().decode(GLib.file_get_contents(path)[1]));
    } catch {
        return null;
    }
}

function writeJson(path, value) {
    try {
        GLib.file_set_contents(path, JSON.stringify(value));
    } catch (e) {
        console.warn(`Skyzic could not save ${path}: ${e.message}`);
    }
}

const wait = seconds => new Promise(resolve => GLib.timeout_add(GLib.PRIORITY_DEFAULT, seconds * 1000, () => (resolve(), GLib.SOURCE_REMOVE)));

// Asked to slow down? Wait as long as the server says, then try once more.
async function get(url, cancel) {
    try {
        return await ask(url, cancel);
    } catch (e) {
        if (!e.busy)
            throw e;
        await wait(e.busy);
        if (cancel?.is_cancelled())
            throw e;
        return ask(url, cancel);
    }
}

function ask(url, cancel) {
    return new Promise((resolve, reject) => {
        const msg = Soup.Message.new('GET', url);
        if (!msg)
            return reject(new Error('Bad address'));
        session.send_and_read_async(msg, GLib.PRIORITY_DEFAULT, cancel ?? null, (s, res) => {
            try {
                const bytes = s.send_and_read_finish(res);
                if (msg.status_code === 404)
                    return resolve(null);
                if (msg.status_code !== 200) {
                    const error = new Error(`Server answered ${msg.status_code}`);
                    if (msg.status_code === 429)
                        error.busy = Math.min(20, Math.max(2, Number(msg.response_headers.get_one('Retry-After')) || 5));
                    throw error;
                }
                resolve(bytes);
            } catch (e) {
                reject(e);
            }
        });
    });
}

// Resolves to { lines, instrumental, source } and never throws: no lyrics is a normal answer.
export async function findLyrics(song, { online = true, cancel = null } = {}) {
    const path = GLib.build_filenamev([folder('lyrics'), `${keyOf(song)}.json`]);
    const now = Date.now() / 1000;
    const saved = readJson(path);
    // Songs with no lyrics are asked about again after a week, or if an older version missed them.
    if (saved && (saved.found ? saved.rules === RULES : saved.why && now - saved.at < 7 * DAY))
        return answer(saved.found, 'saved');
    if (!online || !song.title)
        return answer(saved?.found ?? null, 'off');
    try {
        // Why a song was missed is kept beside it, on this computer only.
        let why;
        const found = await lookup(song, async url => {
            if (cancel?.is_cancelled())
                throw new Error('Cancelled');
            const bytes = await get(url, cancel);
            return bytes ? JSON.parse(new TextDecoder().decode(bytes.toArray())) : null;
        }, API, reason => {
            why = reason;
        }) ?? saved?.found ?? null;
        writeJson(path, { at: now, rules: found?.unsure ? 0 : RULES, found, why });
        return answer(found, 'online');
    } catch (e) {
        if (!cancel?.is_cancelled())
            console.warn(`Skyzic could not reach the lyrics service: ${e.message}`);
        return answer(saved?.found ?? null, 'unreachable');
    }
}

function answer(found, source) {
    let lines = [];
    try {
        lines = readLyrics(found);
    } catch (e) {
        console.warn(`Skyzic could not read these lyrics: ${e.message}`);
    }
    return { lines, instrumental: !!found?.instrumental, source };
}

// The cover's bytes, from the web (saved for later) or from a local file.
export async function loadCover(url, cancel = null) {
    if (!url)
        return null;
    try {
        if (/^https?:/.test(url)) {
            const path = GLib.build_filenamev([folder('covers'), GLib.compute_checksum_for_string(GLib.ChecksumType.SHA1, url, -1)]);
            if (GLib.file_test(path, GLib.FileTest.EXISTS))
                return GLib.file_get_contents(path)[1];
            const bytes = (await get(url, cancel))?.toArray();
            if (bytes?.length)
                GLib.file_set_contents(path, bytes);
            return bytes ?? null;
        }
        if (url.startsWith('file:')) {
            const file = Gio.File.new_for_uri(url);
            const info = file.query_info('standard::size', Gio.FileQueryInfoFlags.NONE, null);
            return info.get_size() < 20e6 ? file.load_contents(null)[1] : null;
        }
        const data = url.match(/^data:image\/[\w.+-]+;base64,(.+)$/s);
        return data ? GLib.base64_decode(data[1]) : null;
    } catch {
        return null;
    }
}

export function coverAsDataUrl(bytes) {
    if (!bytes?.length)
        return null;
    const type = bytes[0] === 0x89 ? 'png' : bytes[0] === 0x52 ? 'webp' : bytes[0] === 0x47 ? 'gif' : 'jpeg';
    return `data:image/${type};base64,${GLib.base64_encode(bytes)}`;
}

export function coverPalette(bytes, song) {
    if (bytes?.length) {
        try {
            const loader = new GdkPixbuf.PixbufLoader();
            loader.write(bytes);
            loader.close();
            const small = loader.get_pixbuf().scale_simple(48, 48, GdkPixbuf.InterpType.BILINEAR);
            const palette = paletteFromPixels(small.get_pixels(), small.get_n_channels(), small.get_rowstride(), 48);
            if (palette)
                return palette;
        } catch {
            // Not an image we can read.
        }
    }
    return paletteFromSeed(seedOf(`${song.artist}/${song.title}`));
}

// What was learned or set for each song: loudness over time, tempo, timing offset, custom BPM.
const songPath = song => GLib.build_filenamev([folder('songs', GLib.get_user_data_dir()), `${keyOf(song)}.json`]);
export const recall = song => readJson(songPath(song)) ?? {};
export function remember(song, changes) {
    const next = { ...recall(song), ...changes };
    writeJson(songPath(song), next);
    return next;
}

// Bluetooth and speakers delay sound differently, so timing is also kept per output.
const devicePath = () => GLib.build_filenamev([folder('.', GLib.get_user_data_dir()), 'outputs.json']);
export const deviceOffset = name => readJson(devicePath())?.[name] ?? 0;
export function setDeviceOffset(name, seconds) {
    writeJson(devicePath(), { ...readJson(devicePath()), [name]: seconds });
}

// Calls back with the name of the output in use, such as a Bluetooth headset.
export function findOutput(done) {
    try {
        const p = Gio.Subprocess.new(['pactl', 'get-default-sink'], Gio.SubprocessFlags.STDOUT_PIPE | Gio.SubprocessFlags.STDERR_SILENCE);
        p.communicate_utf8_async(null, null, (proc, res) => {
            const name = proc.communicate_utf8_finish(res)[1]?.trim();
            if (name)
                done(name);
        });
    } catch {
        // Without it, timing just isn't remembered per output.
    }
}
