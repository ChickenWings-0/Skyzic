// Test tool: draws every Wave Bar pattern at chosen moments. Usage: gjs -m tools/shoot-bar.js OUTDIR

import Gio from 'gi://Gio';
import GLib from 'gi://GLib';
import Gtk from 'gi://Gtk?version=4.0';
import System from 'system';
import { createView } from '../linux/web.js';

const app = new Gtk.Application({ application_id: 'io.github.chickenwings_0.Skyzic.ShootBar' });
app.connect('activate', () => {
    const { view, manager } = createView();
    new Gtk.ApplicationWindow({ application: app, child: view }).present();
    manager.connect('script-message-received::skyzic', async () => {
        const palettes = {
            sunset: { accent: [1, 0.05, 0.14], key: [1, 0.62, 0.68], deep: [0.68, 0.45, 0.1] },
            forest: { accent: [0.01, 0.85, 0.38], key: [0.6, 1, 0.8], deep: [0.75, 0.09, 0.02] },
        };
        const loud = { bass: 0.85, mid: 0.6, high: 0.5, beat: 0.8, beats: 41.1, flow: 33 };
        const soft = { bass: 0.3, mid: 0.35, high: 0.25, beat: 0.1, beats: 57.6, flow: 71 };
        for (const pattern of ['smooth', 'liquid', 'ribbons', 'bars']) {
            for (const [p, moment, name, transparency] of [['sunset', loud, 'loud', 35], ['forest', soft, 'soft', 35], ['sunset', loud, 'clear', 100]]) {
                const code = `return skyzicBar.frame(2560, 41, ${JSON.stringify({ pattern, transparency })}, ${JSON.stringify(palettes[p])}, ${JSON.stringify(moment)})`;
                const url = await new Promise((resolve, reject) => view.call_async_javascript_function(code, -1, null, null, null, null, (v, res) => {
                    try {
                        resolve(v.call_async_javascript_function_finish(res).to_string());
                    } catch (e) {
                        reject(e);
                    }
                }));
                Gio.File.new_for_path(`${ARGV[0]}/${pattern}-${name}.png`).replace_contents(GLib.base64_decode(url.split(',')[1]), null, false, Gio.FileCreateFlags.NONE, null);
            }
        }
        app.quit();
    });
    view.load_uri('skyzic://app/stage/bar.html');
});
app.run([System.programInvocationName]);
