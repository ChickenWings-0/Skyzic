// Draws the waves in a layer just behind the top bar.

import Clutter from 'gi://Clutter';
import Cogl from 'gi://Cogl';
import GLib from 'gi://GLib';
import GObject from 'gi://GObject';
import St from 'gi://St';
import * as Main from 'resource:///org/gnome/shell/ui/main.js';
import { DECLARATIONS, UNIFORMS, PATTERNS, WaveMotion, barColors, customColors, hexColor } from './core/waves.js';

const WaveEffect = GObject.registerClass(class SkyzicWaveEffect extends Clutter.ShaderEffect {
    vfunc_get_static_snippet() {
        const snippet = Cogl.Snippet.new(Cogl.SnippetHook.FRAGMENT, DECLARATIONS, null);
        snippet.set_replace('cogl_color_out = skyzic_waves(cogl_tex_coord_in[0].xy) * cogl_color_in.a;');
        return snippet;
    }

    put(values) {
        for (const [name, v] of Object.entries(values)) {
            const list = Array.isArray(v) ? v : [v];
            this.set_uniform_float(`w_${name}`, UNIFORMS[name], list);
        }
        this.queue_repaint();
    }
});

const FALLBACK = { c1: hexColor('#ff5a36'), c2: hexColor('#ffd9b0'), c3: hexColor('#7a1030') };

export class WaveBar {
    constructor(settings) {
        this.settings = settings;
        this.motion = new WaveMotion();
        this.colors = { ...FALLBACK };
        this.goal = { ...FALLBACK };
        this.palette = null;
        this.playing = false;
        this.song = null;
        this.tempo = 0;
        this.timer = 0;
        this.shown = 0;

        const panelBox = Main.layoutManager.panelBox;
        this.actor = new St.Widget({ name: 'skyzicWaves', reactive: false, visible: false, opacity: 0, style: 'background-color: #000;' });
        // GNOME can remove the layer itself when it shuts down.
        this.actor.connect('destroy', () => {
            this.#stop();
            this.actor = null;
        });
        this.effect = new WaveEffect();
        this.actor.add_effect(this.effect);
        Main.layoutManager.uiGroup.insert_child_below(this.actor, panelBox);
        // Follow the bar wherever it goes, including when it slides away.
        this.actor.add_constraint(new Clutter.BindConstraint({ source: panelBox, coordinate: Clutter.BindCoordinate.ALL }));
        panelBox.connectObject(
            'notify::visible', () => this.#refresh(),
            'notify::translation-y', () => {
                this.actor.translation_y = panelBox.translation_y;
            }, this);
        settings.connectObject('changed', (_s, key) => key.startsWith('wave-') && this.#refresh(), this);
        this.accent = St.Settings.get();
        this.accent.connectObject('notify::accent-color', () => this.#refresh(), this);
        this.#refresh();
    }

    destroy() {
        this.#stop();
        this.settings.disconnectObject(this);
        this.accent.disconnectObject(this);
        Main.layoutManager.panelBox.disconnectObject(this);
        Main.panel.remove_style_class_name('skyzic-waves');
        this.actor?.destroy();
    }

    get wanted() {
        return this.settings.get_boolean('wave-enabled');
    }

    // Is anyone looking? The helper stops listening to sound when not.
    get active() {
        return this.wanted && this.playing && Main.layoutManager.panelBox.visible;
    }

    setSong(song) {
        this.song = song;
        this.tempo = 0;
        this.#refresh();
    }

    setPalette(palette) {
        this.palette = palette;
        this.#refresh();
    }

    setPlaying(playing) {
        this.playing = playing;
        this.#refresh();
    }

    setLevels([bass, mid, high, level, beat, bpm]) {
        Object.assign(this.motion.goal, { bass, mid, high, level, beat });
        if (bpm)
            this.tempo = bpm;
    }

    get bpm() {
        if (this.settings.get_string('wave-bpm-mode') === 'custom')
            return this.settings.get_int('wave-bpm');
        return this.song?.bpm || Math.round(this.tempo * (this.song?.bpmScale ?? 1));
    }

    #refresh() {
        if (!this.actor)
            return;
        const s = this.settings;
        const source = s.get_string('wave-color');
        if (source === 'custom') {
            this.goal = customColors(s.get_string('wave-color-one'), s.get_string('wave-color-two'));
        } else if (source === 'accent') {
            const [a] = this.accent.get_accent_color?.() ?? [];
            const c = a ? [a.red / 255, a.green / 255, a.blue / 255] : FALLBACK.c1;
            this.goal = { c1: c, c2: c.map(v => v + (1 - v) * 0.6), c3: c.map(v => v * 0.45) };
        } else {
            this.goal = this.palette ? barColors(this.palette) : FALLBACK;
        }
        this.fixed = {
            pattern: PATTERNS.indexOf(s.get_string('wave-pattern')),
            height: s.get_int('wave-height') / 100,
            strength: s.get_int('wave-strength') / 100,
            solid: 1 - s.get_int('wave-transparency') / 100,
            tint: s.get_int('wave-tint') / 100,
        };
        this.look = { react: s.get_string('wave-react'), sensitivity: s.get_int('wave-sensitivity') / 100 };

        const keep = this.playing || s.get_string('wave-paused') === 'flat' && this.song;
        this.#show(this.wanted && !!keep);
        if (this.wanted && Main.layoutManager.panelBox.visible && this.shown)
            this.#run();
        else if (!this.shown || !Main.layoutManager.panelBox.visible)
            this.#stop();
        this.actor.visible = !!(this.shown || this.fading) && Main.layoutManager.panelBox.visible;
    }

    #show(on) {
        if (!!this.shown === on)
            return;
        this.shown = on ? 1 : 0;
        if (on) {
            this.actor.show();
            this.#draw(0);
            Main.panel.add_style_class_name('skyzic-waves');
        }
        this.actor.remove_all_transitions();
        this.fading = !on;
        // Leaving waits for the waves to settle; the bar turns black underneath, then the class goes.
        this.actor.ease({
            opacity: on ? 255 : 0, duration: on ? 450 : 700, delay: on ? 0 : 900, mode: Clutter.AnimationMode.EASE_OUT_QUAD,
            onStopped: finished => {
                if (!finished || !this.actor)
                    return;
                this.fading = false;
                if (!this.shown) {
                    this.actor.hide();
                    this.#stop();
                }
            },
        });
        if (!on)
            Main.panel.remove_style_class_name('skyzic-waves');
    }

    #run() {
        const fps = this.settings.get_int('wave-fps');
        if (this.timer && this.fps === fps)
            return;
        this.#stop();
        this.fps = fps;
        this.last = GLib.get_monotonic_time();
        this.timer = GLib.timeout_add(GLib.PRIORITY_DEFAULT, Math.max(4, Math.round(1000 / fps)), () => {
            const now = GLib.get_monotonic_time();
            this.#draw((now - this.last) / 1e6);
            this.last = now;
            // A flat, finished bar needs no more frames until the music comes back.
            if (!this.playing && this.motion.resting && this.settled) {
                this.timer = 0;
                return GLib.SOURCE_REMOVE;
            }
            return GLib.SOURCE_CONTINUE;
        });
    }

    #stop() {
        if (this.timer)
            GLib.source_remove(this.timer);
        this.timer = 0;
    }

    #draw(dt) {
        this.motion.step(dt, { ...this.look, playing: this.playing, bpm: this.bpm });
        let gap = 0;
        const next = {};
        for (const k of ['c1', 'c2', 'c3']) {
            next[k] = this.colors[k].map((v, i) => v + (this.goal[k][i] - v) * Math.min(1, dt * 3));
            gap = Math.max(gap, ...next[k].map((v, i) => Math.abs(this.goal[k][i] - v)));
        }
        this.colors = next;
        this.settled = gap < 0.004;
        const { width, height } = this.actor;
        this.effect.put({ size: [Math.max(1, width), Math.max(1, height)], ...this.fixed, ...this.motion.uniforms(), ...this.colors });
        this.frames = (this.frames ?? 0) + 1;
    }
}
