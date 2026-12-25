import Adw from 'gi://Adw';
import Gdk from 'gi://Gdk?version=4.0';
import Gio from 'gi://Gio';
import GObject from 'gi://GObject';
import Gtk from 'gi://Gtk?version=4.0';
import { ExtensionPreferences, gettext as _ } from 'resource:///org/gnome/Shell/Extensions/js/extensions/prefs.js';
import { STYLES } from './core/pick.js';

const MODIFIERS = new Set([Gdk.KEY_Shift_L, Gdk.KEY_Shift_R, Gdk.KEY_Control_L, Gdk.KEY_Control_R, Gdk.KEY_Alt_L, Gdk.KEY_Alt_R,
    Gdk.KEY_Super_L, Gdk.KEY_Super_R, Gdk.KEY_Meta_L, Gdk.KEY_Meta_R, Gdk.KEY_ISO_Level3_Shift, Gdk.KEY_Caps_Lock]);

export default class SkyzicPreferences extends ExtensionPreferences {
    fillPreferencesWindow(window) {
        const settings = this.getSettings();
        window._settings = settings;
        window.set_default_size(640, 760);
        window.search_enabled = true;
        const flags = Gio.SettingsBindFlags.DEFAULT;

        const page = (title, icon) => {
            const p = new Adw.PreferencesPage({ title, icon_name: icon });
            window.add(p);
            return p;
        };
        const group = (parent, title, description = '') => {
            const g = new Adw.PreferencesGroup({ title, description });
            parent.add(g);
            return g;
        };
        const toggle = (g, key, title, subtitle = '') => {
            const row = new Adw.SwitchRow({ title, subtitle });
            settings.bind(key, row, 'active', flags);
            g.add(row);
            return row;
        };
        const choice = (g, key, title, options, subtitle = '') => {
            const row = new Adw.ComboRow({ title, subtitle, model: Gtk.StringList.new(options.map(o => o[1])) });
            const load = () => {
                row.selected = Math.max(0, options.findIndex(o => o[0] === settings.get_string(key)));
            };
            load();
            row.connect('notify::selected', () => settings.set_string(key, options[row.selected][0]));
            settings.connect(`changed::${key}`, load);
            g.add(row);
            return row;
        };
        const slider = (g, key, title, unit, subtitle = '') => {
            const [lower, upper] = settings.settings_schema.get_key(key).get_range().recursiveUnpack()[1];
            const row = new Adw.ActionRow({ title, subtitle });
            const scale = new Gtk.Scale({
                adjustment: new Gtk.Adjustment({ lower, upper, step_increment: 1, page_increment: 10 }),
                draw_value: true, digits: 0, value_pos: Gtk.PositionType.LEFT, hexpand: true, width_request: 240, valign: Gtk.Align.CENTER,
            });
            scale.set_format_value_func((_s, v) => `${Math.round(v)}${unit}`);
            settings.bind(key, scale.adjustment, 'value', flags);
            row.add_suffix(scale);
            row.activatable_widget = scale;
            g.add(row);
            return row;
        };
        const spin = (g, key, title, subtitle = '') => {
            const [lower, upper] = settings.settings_schema.get_key(key).get_range().recursiveUnpack()[1];
            const row = Adw.SpinRow.new_with_range(lower, upper, 1);
            row.title = title;
            row.subtitle = subtitle;
            settings.bind(key, row, 'value', flags);
            g.add(row);
            return row;
        };

        // ---- Stage ----
        const stage = page(_('Stage'), 'view-fullscreen-symbolic');
        const start = group(stage, _('Starting the show'));
        this.#shortcut(window, start, settings, 'shortcut-stage', _('Shortcut'), _('Starts the show right away, or closes it'));
        choice(start, 'button-action', _('Top bar icon'), [['stage', _('Starts the show')], ['wave', _('Turns Wave Bar on or off')]]);
        const idle = toggle(start, 'stage-idle', _('Start when idle'), _('Only while music is playing. Stage is not a lock screen.'));
        const minutes = spin(start, 'stage-idle-minutes', _('Idle minutes'));
        idle.bind_property('active', minutes, 'sensitive', GObject.BindingFlags.SYNC_CREATE);
        toggle(start, 'stage-stay', _('Stay open until I press Esc'), _('The mouse and other keys won\'t close the show.'));
        choice(start, 'stage-monitors', _('Show on'), [['primary', _('Main monitor')], ['secondary', _('Second monitor')], ['all', _('All monitors')]]);

        const look = group(stage, _('Look'));
        choice(look, 'stage-style', _('Style'), [['auto', _('Pick for each song')], ...STYLES.filter(s => s.id !== 'pulse').map(s => [s.id, s.name])],
            _('Songs without lyrics always use Pulse'));
        toggle(look, 'stage-calm', _('Calm mode'), _('Less movement, and no cuts to black'));

        const words = group(stage, _('Lyrics'), _('For the show and the top bar'));
        toggle(words, 'lyrics-latin', _('Show Hindi, Punjabi and Urdu in English letters'), _('Converted automatically, so some spellings may be a little off.'));

        const preview = group(stage, _('Preview'), _('Plays a short made-up song. Press Esc to close it.'));
        const buttons = new Gtk.Grid({ column_spacing: 12, row_spacing: 12, column_homogeneous: true });
        STYLES.forEach(({ id, name, suits }, i) => {
            const text = new Gtk.Box({ orientation: Gtk.Orientation.VERTICAL, margin_top: 6, margin_bottom: 6 });
            text.append(new Gtk.Label({ label: `${i + 1}  ${name}` }));
            text.append(new Gtk.Label({ label: suits, wrap: true, justify: Gtk.Justification.CENTER, css_classes: ['caption', 'dim-label'] }));
            const b = new Gtk.Button({ child: text });
            b.connect('clicked', () => {
                try {
                    Gio.Subprocess.new(['gjs', '-m', this.dir.resolve_relative_path('linux/stage.js').get_path(), `--demo=${id}`], Gio.SubprocessFlags.STDIN_PIPE);
                } catch (e) {
                    window.add_toast(new Adw.Toast({ title: e.message }));
                }
            });
            buttons.attach(b, i % 3, Math.floor(i / 3), 1, 1);
        });
        preview.add(buttons);

        const keys = group(stage, _('Keys during the show'));
        for (const [title, subtitle] of [
            ['[   ]', _('Move the lyrics earlier or later. Remembered for each speaker or headphone, and for each video.')],
            ['1  to  9', _('Switch the style')],
            ['0', _('Go back to the style picked for the song')],
            ['Esc', _('Close the show. Any other key does too, unless it\'s set to stay open.')],
        ])
            keys.add(new Adw.ActionRow({ title, subtitle }));

        // ---- Wave Bar ----
        const wave = page(_('Wave Bar'), 'audio-x-generic-symbolic');
        const main = group(wave, '');
        toggle(main, 'wave-enabled', _('Show waves behind the top bar'));
        this.#shortcut(window, main, settings, 'shortcut-wave', _('Shortcut'), _('Turns Wave Bar on or off'));

        const shape = group(wave, _('Look'));
        choice(shape, 'wave-pattern', _('Pattern'), [['smooth', _('Smooth waves')], ['liquid', _('Liquid')], ['ribbons', _('Ribbons')], ['bars', _('Bars')]]);
        slider(shape, 'wave-transparency', _('Transparency'), '%');
        slider(shape, 'wave-height', _('Height'), '%');
        slider(shape, 'wave-strength', _('Brightness'), '%');
        slider(shape, 'wave-tint', _('Shade behind the clock'), '%', _('Raise this if icons are hard to read'));

        const color = group(wave, _('Color'));
        const from = choice(color, 'wave-color', _('Colors from'), [['album', _('Album cover')], ['accent', _('System accent color')], ['custom', _('Your own colors')]]);
        const swatches = [['wave-color-one', _('Main color')], ['wave-color-two', _('Highlight color')]].map(([key, title]) => {
            const row = new Adw.ActionRow({ title });
            const button = new Gtk.ColorDialogButton({ dialog: new Gtk.ColorDialog({ with_alpha: false }), valign: Gtk.Align.CENTER });
            const rgba = new Gdk.RGBA();
            rgba.parse(settings.get_string(key));
            button.rgba = rgba;
            button.connect('notify::rgba', () => {
                const { red, green, blue } = button.rgba;
                settings.set_string(key, `#${[red, green, blue].map(v => Math.round(v * 255).toString(16).padStart(2, '0')).join('')}`);
            });
            row.add_suffix(button);
            row.activatable_widget = button;
            color.add(row);
            return row;
        });
        const showSwatches = () => swatches.forEach(r => {
            r.visible = from.selected === 2;
        });
        from.connect('notify::selected', showSwatches);
        showSwatches();

        const move = group(wave, _('Movement'));
        choice(move, 'wave-react', _('Reacts to'), [['mix', _('The whole mix')], ['bass', _('Bass')], ['tempo', _('Only the tempo')]]);
        slider(move, 'wave-sensitivity', _('Sensitivity'), '%');
        const mode = choice(move, 'wave-bpm-mode', _('Speed'), [['auto', _("Follows the song's BPM")], ['custom', _('Custom BPM')]],
            _('If Auto runs at half or double speed, right-click the icon in the top bar to correct it'));
        const bpm = spin(move, 'wave-bpm', _('BPM'));
        const showBpm = () => {
            bpm.visible = mode.selected === 1;
        };
        mode.connect('notify::selected', showBpm);
        showBpm();
        choice(move, 'wave-paused', _('When music pauses'), [['normal', _('Return to the normal bar')], ['flat', _('Settle to a flat line')]]);
        spin(move, 'wave-fps', _('Frames per second'), _('Higher is smoother and uses more power'));

        const line = group(wave, _('Lyrics'));
        toggle(line, 'wave-lyrics', _('Show the current line in the top bar'));

        // ---- Privacy ----
        const about = page(_('Privacy'), 'preferences-system-privacy-symbolic');
        const net = group(about, _('Lyrics lookup'), _("To find lyrics, Skyzic sends the song's title, artist, album and length to lrclib.net. Nothing else is sent, and sound never leaves this computer."));
        toggle(net, 'lyrics-online', _('Look up lyrics online'), _('When off, only lyrics saved earlier are used'));
    }

    #shortcut(window, group, settings, key, title, subtitle) {
        const row = new Adw.ActionRow({ title, subtitle, activatable: true });
        const label = new Adw.ShortcutLabel({ disabled_text: _('Off'), valign: Gtk.Align.CENTER });
        const load = () => {
            label.accelerator = settings.get_strv(key)[0] ?? '';
        };
        load();
        settings.connect(`changed::${key}`, load);
        row.add_suffix(label);
        group.add(row);
        row.connect('activated', () => {
            const dialog = new Adw.AlertDialog({ heading: title, body: _('Press the new shortcut. Backspace turns it off, Escape cancels.') });
            dialog.add_response('cancel', _('Cancel'));
            const controller = new Gtk.EventControllerKey({ propagation_phase: Gtk.PropagationPhase.CAPTURE });
            controller.connect('key-pressed', (_c, keyval, _code, state) => {
                if (MODIFIERS.has(keyval))
                    return Gdk.EVENT_STOP;
                const mask = state & Gtk.accelerator_get_default_mod_mask();
                if (!mask && keyval === Gdk.KEY_Escape) {
                    dialog.close();
                } else if (!mask && keyval === Gdk.KEY_BackSpace) {
                    settings.set_strv(key, []);
                    dialog.close();
                } else if (mask & ~Gdk.ModifierType.SHIFT_MASK) {
                    settings.set_strv(key, [Gtk.accelerator_name(Gdk.keyval_to_lower(keyval), mask)]);
                    dialog.close();
                } else {
                    dialog.body = _('Include Super, Ctrl or Alt, so the shortcut never gets in the way of typing.');
                }
                return Gdk.EVENT_STOP;
            });
            dialog.add_controller(controller);
            dialog.present(window);
        });
    }
}
