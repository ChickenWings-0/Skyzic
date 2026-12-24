// Test tool: draws exact moments to PNG files and measures drawing cost.
// Usage: gjs -m tools/shoot.js OUTDIR [style:seconds[:opened[:drain]][:shot=N][:open=0..1][:since=S] ...] [bench:style ...] [live:style:seconds ...]
// Set ART=/path/to/cover.png to use an album cover.

import Gio from 'gi://Gio';
import GLib from 'gi://GLib';
import Gtk from 'gi://Gtk?version=4.0';
import System from 'system';
import { createView } from '../linux/web.js';

const [out, ...jobs] = ARGV;
const cover = GLib.getenv('ART');
const art = cover ? `data:image/png;base64,${GLib.base64_encode(Gio.File.new_for_path(cover).load_contents(null)[1])}` : null;
const wait = ms => new Promise(r => GLib.timeout_add(GLib.PRIORITY_DEFAULT, ms, () => (r(), GLib.SOURCE_REMOVE)));
const run = (view, body) => new Promise((resolve, reject) =>
    view.call_async_javascript_function(body, -1, null, null, null, null, (v, res) => {
        try {
            resolve(v.call_async_javascript_function_finish(res).to_string());
        } catch (e) {
            reject(e);
        }
    }));

function open(app, query) {
    return new Promise(resolve => {
        const { view, manager } = createView();
        const window = new Gtk.ApplicationWindow({ application: app, child: view });
        manager.connect('script-message-received::skyzic', (_, value) => {
            const message = JSON.parse(value.to_string());
            if (message.type === 'error')
                printerr(`PAGE ERROR: ${message.message}`);
            resolve({ view, window });
        });
        view.load_uri(`skyzic://app/stage/index.html?${query}`);
        window.fullscreen();
        window.present();
    });
}

const app = new Gtk.Application({ application_id: 'io.github.ChickenWings_0.Skyzic.Shoot' });
app.connect('activate', async () => {
    try {
        const still = jobs.filter(j => !j.startsWith('live:'));
        if (still.length) {
            const { view, window } = await open(app, 'manual&w=2560&h=1440');
            for (const job of still) {
                const extra = Object.fromEntries(job.split(':').filter(x => x.includes('=')).map(x => x.split('=')).map(([k, v]) => [k, Number(v)]));
                const [a, b, opened = 99, drain = 0] = job.split(':').filter(x => !x.includes('='));
                if (a === 'bench') {
                    print(await run(view, `return JSON.stringify(await skyzic.bench('${b}'))`));
                    continue;
                }
                const url = await run(view, `return await skyzic.frame('${a}', ${Number(b)}, { opened: ${Number(opened)}, drain: ${Number(drain)}, ...${JSON.stringify(extra)}, art: ${JSON.stringify(art)} })`);
                const file = Gio.File.new_for_path(`${out}/${a}-${b}${opened < 99 ? `-o${opened}` : ''}${drain ? `-d${drain}` : ''}${Object.entries(extra).map(([k, v]) => `-${k}${v}`).join('')}.png`);
                file.replace_contents(GLib.base64_decode(url.split(',')[1]), null, false, Gio.FileCreateFlags.NONE, null);
            }
            if (jobs.length > still.length)
                window.hide();
        }
        for (const job of jobs.filter(j => j.startsWith('live:'))) {
            const [, style, seconds] = job.split(':');
            const { view, window } = await open(app, `demo=${style}&keep`);
            await wait(Number(seconds) * 1000);
            print(style, await run(view, 'return JSON.stringify(skyzic.state())'));
            window.destroy();
        }
    } catch (e) {
        printerr(`FAILED: ${e.message}`);
    }
    app.quit();
});
app.run([System.programInvocationName]);
