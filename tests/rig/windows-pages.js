// Stands in for the Windows app and checks that its pages behave: song in, lyrics, colors and show out.
// Usage: tools/isolated.sh gjs -m tests/rig/windows-pages.js DRUMS.raw OUT.png   (sends one well-known sample song to the lyrics service)

import Gio from 'gi://Gio';
import GLib from 'gi://GLib';
import Gtk from 'gi://Gtk?version=4.0';
import System from 'system';
import { createView } from '../../linux/web.js';

let failed = 0;
const check = (what, ok, detail = '') => {
    print(`  ${ok ? 'ok   ' : 'FAIL '} ${what}${ok ? '' : `  (${detail})`}`);
    failed += ok ? 0 : 1;
};
const wait = ms => new Promise(r => GLib.timeout_add(GLib.PRIORITY_DEFAULT, ms, () => (r(), GLib.SOURCE_REMOVE)));
const run = (view, code) => new Promise((resolve, reject) => view.call_async_javascript_function(code, -1, null, null, null, null, (v, res) => {
    try {
        resolve(v.call_async_javascript_function_finish(res).to_string());
    } catch (e) {
        reject(e);
    }
}));
const app = new Gtk.Application({ application_id: 'io.github.chickenwings_0.Skyzic.Pages' });
const open = (page, hear) => new Promise(resolve => {
    const { view, manager } = createView();
    manager.connect('script-message-received::skyzic', (_, value) => {
        const m = JSON.parse(value.to_string());
        if (m.type === 'ready')
            resolve(view);
        else
            hear(m, view);
    });
    view.load_uri(`skyzic://app/stage/${page}`);
    const w = new Gtk.ApplicationWindow({ application: app, child: view, default_width: 1200, default_height: 700 });
    w.present();
});

app.connect('activate', async () => {
    try {
        const messages = [], files = {};
        const bar = await open('bar.html', (m, view) => {
            messages.push(m);
            if (m.type === 'load')
                run(view, `skyzicBar.loaded(${JSON.stringify(m.key)}, ${files[m.key] ?? 'null'})`);
            if (m.type === 'save')
                files[m.key] = JSON.stringify(m.value);
        });
        const until = async (type, ms = 15000) => {
            for (let i = 0; i < ms / 50; i++) {
                const m = messages.find(x => x.type === type);
                if (m)
                    return m;
                await wait(50);
            }
            return null;
        };
        const song = { id: 's1', title: 'Never Gonna Give You Up', artist: 'Rick Astley', album: '', duration: 213, browser: false, art: null };
        await run(bar, `skyzicBar.settings({ enabled: true }); skyzicBar.song(${JSON.stringify(song)}); skyzicBar.playing(true);`);
        const done = await until('song');
        check('the page finds lyrics by itself', done?.lyrics && done.song.lines.length > 20, JSON.stringify(done)?.slice(0, 120));
        check('and asks the app to keep them', Object.keys(files).length === 1);
        messages.length = 0;
        await run(bar, `skyzicBar.song(null); skyzicBar.song(${JSON.stringify({ ...song, id: 's2' })});`);
        const again = await until('song', 3000);
        check('next time they come from this computer', again?.id === 's2' && again.lyrics && !messages.some(m => m.type === 'save'));

        const raw = new Float32Array(GLib.file_get_contents(ARGV[0])[1].slice(0, 48000 * 4 * 9).buffer);
        const pack = part => {
            const bytes = new Uint8Array(part.length * 2), view = new DataView(bytes.buffer);
            part.forEach((v, i) => view.setInt16(i * 2, v * 32767, true));
            return GLib.base64_encode(bytes);
        };
        const stage = await open('index.html', () => {});
        await run(stage, `skyzic.song(${JSON.stringify(done.song)}); skyzic.clock({ position: 44, playing: true, offset: 0 });`);
        for (let i = 0; i < raw.length; i += 4800) {
            const code = `('${pack(raw.subarray(i, i + 4800))}', 48000)`;
            await run(stage, `skyzic.sound${code}`);
            await run(bar, `skyzicBar.sound${code}`);
        }
        await wait(300);
        const state = JSON.parse(await run(stage, 'return JSON.stringify(skyzic.state())'));
        check('Stage plays the song it was handed', state.song === song.title && state.lines > 20 && state.position > 44, JSON.stringify(state));
        check('sound in the Windows format moves the picture', state.levels.bass > 0.05, JSON.stringify(state.levels));
        await run(stage, 'skyzic.nothing()');
        await wait(1200);
        check('nothing playing is handled', JSON.parse(await run(stage, 'return JSON.stringify(skyzic.state())')).song === 'Play something');
    } catch (e) {
        check('no errors', false, e.message);
    }
    print(failed ? `\n${failed} failed` : '\nAll passed');
    app.quit();
});
app.run([System.programInvocationName]);
System.exit(failed ? 1 : 0);
