import Clutter from 'gi://Clutter';
import Gio from 'gi://Gio';
import GLib from 'gi://GLib';
import GObject from 'gi://GObject';
import Meta from 'gi://Meta';
import Shell from 'gi://Shell';
import St from 'gi://St';
import * as Main from 'resource:///org/gnome/shell/ui/main.js';
import * as PanelMenu from 'resource:///org/gnome/shell/ui/panelMenu.js';
import * as PopupMenu from 'resource:///org/gnome/shell/ui/popupMenu.js';
import { Extension, gettext as _ } from 'resource:///org/gnome/shell/extensions/extension.js';
import { WaveBar } from './wavebar.js';
import { LyricLine } from './lyricline.js';

const IDLE_INHIBITED = 8;

// Click to start the show; right-click for the menu.
const Indicator = GObject.registerClass(class SkyzicIndicator extends PanelMenu.Button {
    _init(skyzic) {
        super._init(0.5, 'Skyzic');
        this.add_child(new St.Icon({
            gicon: Gio.icon_new_for_string(skyzic.dir.resolve_relative_path('icons/skyzic-symbolic.svg').get_path()),
            style_class: 'system-status-icon',
        }));
        this._clickGesture.set_enabled(false);
        const primary = new Clutter.ClickGesture({ required_button: Clutter.BUTTON_PRIMARY });
        primary.connect('recognize', () => {
            if (this.menu.isOpen)
                this.menu.close();
            else
                skyzic.press();
        });
        this.add_action(primary);
        const secondary = new Clutter.ClickGesture({ required_button: Clutter.BUTTON_SECONDARY });
        secondary.connect('recognize', () => this.menu.toggle());
        this.add_action(secondary);

        this.now = new PopupMenu.PopupMenuItem(_('Nothing playing'), { reactive: false });
        this.now.label.clutter_text.line_wrap = true;
        this.menu.addMenuItem(this.now);

        this.tempo = new PopupMenu.PopupBaseMenuItem({ activate: false, reactive: false });
        this.tempoLabel = new St.Label({ text: '', x_expand: true, y_align: Clutter.ActorAlign.CENTER });
        this.tempo.add_child(this.tempoLabel);
        for (const [label, name, factor] of [['÷2', _('Half the tempo'), 0.5], ['×2', _('Double the tempo'), 2]]) {
            const button = new St.Button({ label, accessible_name: name, style_class: 'button skyzic-bpm-button', can_focus: true });
            button.connect('clicked', () => skyzic.scaleTempo(factor));
            this.tempo.add_child(button);
        }
        this.menu.addMenuItem(this.tempo);
        this.menu.addMenuItem(new PopupMenu.PopupSeparatorMenuItem());

        this.menu.addAction(_('Start the show'), () => skyzic.toggleStage());
        this.wave = new PopupMenu.PopupSwitchMenuItem(_('Wave Bar'), skyzic.settings.get_boolean('wave-enabled'));
        this.wave.connect('toggled', (_i, on) => skyzic.settings.set_boolean('wave-enabled', on));
        this.menu.addMenuItem(this.wave);
        skyzic.settings.connectObject('changed::wave-enabled', s => this.wave.setToggleState(s.get_boolean('wave-enabled')), this);
        this.menu.addAction(_('Settings'), () => skyzic.openPreferences());
        this.menu.connect('open-state-changed', (_m, open) => open && this.describe(skyzic));
        this.describe(skyzic);
    }

    describe(skyzic) {
        const { song, bar } = skyzic;
        this.now.label.text = song ? [song.title, song.artist].filter(Boolean).join('\n') : _('Nothing playing');
        const bpm = bar?.bpm;
        this.tempo.visible = !!song && !!bpm;
        const custom = skyzic.settings.get_string('wave-bpm-mode') === 'custom';
        this.tempoLabel.text = custom ? `${bpm} BPM, ${_('set by you')}` : `${bpm} BPM`;
    }

    // Keyboard users reach the menu with Enter or Space.
    vfunc_key_press_event(event) {
        if ([Clutter.KEY_Return, Clutter.KEY_KP_Enter, Clutter.KEY_space].includes(event.get_key_symbol())) {
            this.menu.toggle();
            return Clutter.EVENT_STOP;
        }
        return super.vfunc_key_press_event?.(event) ?? Clutter.EVENT_PROPAGATE;
    }
});

export default class Skyzic extends Extension {
    enable() {
        this.settings = this.getSettings();
        this.song = null;
        this.playing = false;
        this.crashes = 0;
        this.bar = new WaveBar(this.settings);
        this.indicator = new Indicator(this);
        Main.panel.addToStatusArea(this.uuid, this.indicator);
        // GNOME removes the icon itself when it shuts down, without calling disable().
        this.indicator.connect('destroy', () => {
            this.indicator = null;
        });

        const keys = Shell.ActionMode.NORMAL | Shell.ActionMode.OVERVIEW | Shell.ActionMode.POPUP;
        Main.wm.addKeybinding('shortcut-stage', this.settings, Meta.KeyBindingFlags.IGNORE_AUTOREPEAT, keys, () => this.toggleStage());
        Main.wm.addKeybinding('shortcut-wave', this.settings, Meta.KeyBindingFlags.IGNORE_AUTOREPEAT, keys, () => this.toggleWave());

        this.settings.connectObject(
            'changed::stage-idle', () => this.#watchIdle(),
            'changed::stage-idle-minutes', () => this.#watchIdle(),
            'changed::wave-enabled', () => this.#listen(),
            'changed::wave-lyrics', () => this.#watchLines(),
            'changed::lyrics-latin', () => this.#send({ latin: this.settings.get_boolean('lyrics-latin') }),
            'changed::lyrics-online', () => this.#send({ online: this.settings.get_boolean('lyrics-online') }), this);
        Main.layoutManager.panelBox.connectObject('notify::visible', () => this.#listen(), this);
        global.display.connectObject('window-created', (_d, window) => this.#raise(window), this);
        this.#watchIdle();
        this.#watchLines();
        this.#startHelper();
    }

    disable() {
        Main.wm.removeKeybinding('shortcut-stage');
        Main.wm.removeKeybinding('shortcut-wave');
        this.settings.disconnectObject(this);
        Main.layoutManager.panelBox.disconnectObject(this);
        global.display.disconnectObject(this);
        if (this.idleWatch)
            this.idleMonitor.remove_watch(this.idleWatch);
        this.idleWatch = 0;
        this.idleMonitor = null;
        if (this.retry)
            GLib.source_remove(this.retry);
        this.retry = 0;
        this.cancel?.cancel();
        this.cancel = null;
        this.helper?.force_exit();
        this.helper = this.commands = null;
        this.stage?.force_exit();
        this.stage = this.stageInput = null;
        if (this.indicator)
            this.settings.disconnectObject(this.indicator);
        this.lyric?.destroy();
        this.lyric = null;
        this.indicator?.destroy();
        this.indicator = null;
        this.bar?.destroy();
        this.bar = null;
        this.song = null;
        this.settings = null;
    }

    press() {
        if (this.settings.get_string('button-action') === 'wave')
            this.toggleWave();
        else
            this.toggleStage();
    }

    toggleWave() {
        this.settings.set_boolean('wave-enabled', !this.settings.get_boolean('wave-enabled'));
    }

    // ---- Stage ----

    toggleStage() {
        if (this.stage)
            this.#write(this.stageInput, 'leave');
        else
            this.startStage();
    }

    startStage({ idle = false } = {}) {
        if (this.stage)
            return;
        this.indicator?.menu.close();
        const args = ['gjs', '-m', this.dir.resolve_relative_path('linux/stage.js').get_path(), `--monitors=${this.#monitors().join(',')}`];
        if (idle)
            args.push('--idle');
        const launcher = new Gio.SubprocessLauncher({ flags: Gio.SubprocessFlags.STDIN_PIPE });
        const context = global.create_app_launch_context(0, -1);
        const token = context.get_startup_notify_id?.(null, []);
        if (token)
            launcher.setenv('XDG_ACTIVATION_TOKEN', token, true);
        try {
            const stage = this.stage = launcher.spawnv(args);
            this.stageInput = stage.get_stdin_pipe();
            stage.wait_async(null, () => {
                if (this.stage !== stage)
                    return;
                this.stage = this.stageInput = null;
                // The timing may have been adjusted during the show.
                this.#send({ timing: true });
            });
        } catch (e) {
            this.stage = null;
            Main.notifyError(_("Skyzic couldn't start the show"), e.message);
        }
    }

    // The chosen monitors' connector names, such as DP-1.
    #monitors() {
        const manager = global.backend.get_monitor_manager();
        const names = manager.get_logical_monitors()
            .map(l => ({ index: l.get_number(), name: l.get_monitors()[0]?.get_connector() }))
            .filter(m => m.name);
        const main = Main.layoutManager.primaryIndex;
        const want = this.settings.get_string('stage-monitors');
        if (want === 'all')
            return names.map(m => m.name);
        const second = names.find(m => m.index !== main);
        if (want === 'secondary' && second)
            return [second.name];
        return names.filter(m => m.index === main).map(m => m.name);
    }

    // New windows can open behind others; the show belongs in front.
    #raise(window) {
        const pid = Number(this.stage?.get_identifier() ?? 0);
        if (!pid)
            return;
        const check = () => {
            if (window.get_pid() !== pid)
                return;
            window.make_above();
            Main.activateWindow(window);
        };
        if (window.get_pid() > 0)
            check();
        window.connectObject('shown', check, this);
    }

    #watchIdle() {
        this.idleMonitor ??= global.backend.get_core_idle_monitor();
        if (this.idleWatch)
            this.idleMonitor.remove_watch(this.idleWatch);
        this.idleWatch = 0;
        if (this.settings.get_boolean('stage-idle'))
            this.idleWatch = this.idleMonitor.add_idle_watch(this.settings.get_int('stage-idle-minutes') * 60000, () => this.idled());
    }

    async idled() {
        if (this.stage || !this.playing || !this.song)
            return;
        // A video isn't a song unless we found its lyrics, and nobody wants a film interrupted.
        if (this.song.browser && !this.song.lyrics)
            return;
        const focus = global.display.focus_window;
        if (focus?.is_fullscreen())
            return;
        if (!this.song.browser && await this.#inhibited())
            return;
        // Things may have changed while waiting for the answer.
        if (this.settings && !this.stage && this.playing)
            this.startStage({ idle: true });
    }

    #inhibited() {
        return new Promise(resolve => {
            Gio.DBus.session.call('org.gnome.SessionManager', '/org/gnome/SessionManager', 'org.gnome.SessionManager', 'IsInhibited',
                new GLib.Variant('(u)', [IDLE_INHIBITED]), new GLib.VariantType('(b)'), Gio.DBusCallFlags.NO_AUTO_START, 1000, null, (bus, res) => {
                    try {
                        resolve(bus.call_finish(res).deepUnpack()[0]);
                    } catch {
                        resolve(false);
                    }
                });
        });
    }

    // ---- Helper ----

    #startHelper() {
        const cancel = this.cancel = new Gio.Cancellable();
        try {
            this.helper = Gio.Subprocess.new(['gjs', '-m', this.dir.resolve_relative_path('linux/helper.js').get_path()],
                Gio.SubprocessFlags.STDIN_PIPE | Gio.SubprocessFlags.STDOUT_PIPE);
        } catch (e) {
            console.error(`Skyzic helper did not start: ${e.message}`);
            return;
        }
        this.commands = this.helper.get_stdin_pipe();
        const lines = new Gio.DataInputStream({ base_stream: this.helper.get_stdout_pipe() });
        const read = () => lines.read_line_async(GLib.PRIORITY_DEFAULT, cancel, (s, res) => {
            let line = null;
            try {
                [line] = s.read_line_finish_utf8(res);
            } catch {
                // Handled below, the same as a normal end.
            }
            // The extension was turned off, so this helper is no longer ours to answer.
            if (cancel.is_cancelled())
                return;
            if (line === null) {
                this.#helperStopped();
                return;
            }
            try {
                this.#hear(JSON.parse(line));
            } catch (e) {
                console.warn(`Skyzic: ${e.message}`);
            }
            read();
        });
        read();
        this.#send({ online: this.settings.get_boolean('lyrics-online'), latin: this.settings.get_boolean('lyrics-latin'), lines: !!this.lyric });
        this.#listen();
    }

    #helperStopped() {
        this.helper = this.commands = null;
        this.#hear({ playing: false });
        this.#hear({ song: null });
        // Try again a few times, waiting longer each time.
        if (++this.crashes > 5)
            return;
        this.retry = GLib.timeout_add_seconds(GLib.PRIORITY_DEFAULT, 2 ** this.crashes, () => {
            this.retry = 0;
            this.#startHelper();
            return GLib.SOURCE_REMOVE;
        });
    }

    #hear(m) {
        if (m.l) {
            this.bar.setLevels(m.l);
            return;
        }
        if ('song' in m) {
            this.song = m.song;
            this.bar.setSong(m.song);
            this.indicator?.describe(this);
        }
        if (m.palette)
            this.bar.setPalette(m.palette);
        if ('lyrics' in m && this.song)
            this.song.lyrics = m.lyrics;
        if ('playing' in m) {
            this.playing = m.playing;
            this.bar.setPlaying(m.playing);
            this.#listen();
        }
        if ('line' in m)
            this.lyric?.show(m.line);
    }

    #listen() {
        const listen = !!this.bar?.active;
        this.#send({ listen });
    }

    #send(command) {
        if (this.commands)
            this.#write(this.commands, JSON.stringify(command));
    }

    #write(pipe, text) {
        try {
            pipe?.write_all(new TextEncoder().encode(`${text}\n`), null);
        } catch (e) {
            console.warn(`Skyzic: ${e.message}`);
        }
    }

    // The lyric line only exists, and is only worked out, while it's wanted.
    #watchLines() {
        const on = this.settings.get_boolean('wave-lyrics');
        if (on && !this.lyric)
            this.lyric = new LyricLine();
        if (!on) {
            this.lyric?.destroy();
            this.lyric = null;
        }
        this.#send({ lines: on });
    }

    // GNOME allows one settings window at a time, so bring it forward if it's already open.
    openPreferences() {
        const open = global.get_window_actors().map(a => a.meta_window).find(w => /^org\.gnome\.Shell\.Extensions$/i.test(w.get_wm_class() ?? ''));
        if (open)
            Main.activateWindow(open);
        else
            super.openPreferences();
    }

    // Auto sometimes hears half or double the real tempo. The fix is remembered for this song.
    scaleTempo(factor) {
        if (this.settings.get_string('wave-bpm-mode') === 'custom') {
            this.settings.set_int('wave-bpm', Math.min(240, Math.max(30, Math.round(this.settings.get_int('wave-bpm') * factor))));
        } else if (this.song) {
            this.song.bpmScale = Math.min(4, Math.max(0.25, (this.song.bpmScale ?? 1) * factor));
            this.#send({ save: { bpmScale: this.song.bpmScale } });
        }
        this.indicator?.describe(this);
    }
}
