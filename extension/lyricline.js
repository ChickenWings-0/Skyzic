// The line being sung, beside the clock. New lines rise in as old ones leave,
// and each word lights up as it's sung.

import Clutter from 'gi://Clutter';
import GLib from 'gi://GLib';
import Gio from 'gi://Gio';
import St from 'gi://St';
import * as Main from 'resource:///org/gnome/shell/ui/main.js';

const WAITING = 125;
const WIDEST = 620;
const clamp = (x, a, b) => Math.min(b, Math.max(a, x));

export class LyricLine {
    constructor() {
        this.text = null;
        this.row = null;
        this.rows = [];
        this.timers = new Set();
        this.access = new Gio.Settings({ schema_id: 'org.gnome.desktop.a11y.interface' });
        // GNOME centers the clock by the width of everything next to it. This takes up none,
        // so the clock stays put however long the line is.
        this.slot = new St.Widget({ name: 'skyzicLyrics', width: 0, reactive: false, y_expand: true, layout_manager: new Clutter.FixedLayout() });
        this.view = new St.Widget({ clip_to_allocation: true, layout_manager: new Clutter.FixedLayout() });
        this.slot.add_child(this.view);
        this.slot.connect('destroy', () => {
            this.#forget();
            this.slot = this.view = this.row = null;
            this.rows = [];
        });
        Main.panel._centerBox.add_child(this.slot);
    }

    destroy() {
        this.slot?.destroy();
    }

    get visible() {
        return !!this.row;
    }

    get still() {
        return this.access.settings_schema.has_key('reduced-motion') && this.access.get_string('reduced-motion') === 'reduce';
    }

    // line: { text, same, words: [[text, starts in ms, lasts ms, space after]] } or null.
    show(line) {
        if (!this.slot)
            return;
        if (!line) {
            this.#forget();
            this.text = null;
            this.#leave(this.row, 220);
            this.row = null;
            return;
        }
        // The player jumped within the same line: only the timing changes.
        if (line.same && this.text === line.text && this.rows.length) {
            this.#forget();
            this.#time(line, true);
            return;
        }
        this.#forget();
        this.text = line.text;
        this.rows = this.#build(line);
        this.#time(line, false);
    }

    #forget() {
        this.timers.forEach(id => GLib.source_remove(id));
        this.timers.clear();
    }

    #later(ms, f) {
        const id = GLib.timeout_add(GLib.PRIORITY_DEFAULT, Math.max(1, Math.round(ms)), () => {
            this.timers.delete(id);
            f();
            return GLib.SOURCE_REMOVE;
        });
        this.timers.add(id);
    }

    // The free space between the clock and the corner icons.
    #room() {
        const scale = St.ThemeContext.get_for_stage(global.stage).scale_factor;
        const [x] = this.slot.get_transformed_position();
        const right = Main.panel._rightBox, [rx] = right.get_transformed_position();
        const rtl = this.slot.get_text_direction() === Clutter.TextDirection.RTL;
        const free = rtl ? x - (rx + right.width) : rx - x;
        this.gap = 8 * scale;
        return { rtl, width: Math.floor(clamp(free - 3 * this.gap, 0, WIDEST * scale)) };
    }

    // Labels are made first and measured, then shared out over as many rows as the space needs.
    #build(line) {
        const { rtl, width } = this.#room(), height = Main.panel.height;
        this.view.set_size(width, height);
        this.view.set_position(rtl ? -width - this.gap : this.gap, 0);
        const words = line.words.map(([text, , , space]) => {
            const label = new St.Label({ text: space ? `${text}\u00a0` : text, style_class: 'skyzic-lyric', opacity: 0, y_align: Clutter.ActorAlign.CENTER });
            this.view.add_child(label);
            return { label, width: label.get_preferred_width(-1)[1] };
        });
        const total = words.reduce((a, w) => a + w.width, 0);
        const count = Math.max(1, Math.ceil(total / Math.max(width, 1)));
        const share = count === 1 ? Infinity : Math.min(width, total / count * 1.12);
        const parts = [[]];
        let used = 0;
        words.forEach((w, i) => {
            if (parts.at(-1).length && used + w.width > share) {
                parts.push([]);
                used = 0;
            }
            parts.at(-1).push(i);
            used += w.width;
        });
        const foreign = /[\u0590-\u08ff\ufb1d-\ufdff\ufe70-\ufefc]/u.test(line.text);
        return parts.map(indexes => {
            const box = new St.BoxLayout({ visible: false, opacity: 0, height });
            box.text_direction = foreign ? Clutter.TextDirection.RTL : Clutter.TextDirection.LTR;
            for (const i of indexes) {
                const { label, width: w } = words[i];
                this.view.remove_child(label);
                label.opacity = WAITING;
                if (w > width)
                    label.width = width;
                box.add_child(label);
            }
            this.view.add_child(box);
            box.x = rtl ? width - box.get_preferred_width(-1)[1] : 0;
            return { box, indexes };
        });
    }

    #time(line, again) {
        this.at = GLib.get_monotonic_time() / 1000;
        this.words = line.words;
        const lead = 160;
        // Which row should be showing right now, and when does each later one arrive?
        const arrive = this.rows.map((r, n) => n ? line.words[r.indexes[0]][1] - lead : -1e9);
        const current = arrive.findLastIndex(ms => ms <= 0);
        const end = Math.max(...line.words.map(w => w[1] + w[2]));
        this.rows.forEach((r, n) => {
            // Short lines get a quicker change.
            const until = arrive[n + 1] ?? end;
            const swap = clamp((until - Math.max(0, arrive[n])) * 0.3, 90, 250);
            if (n === current)
                this.#enter(r, swap);
            else if (n > current)
                this.#later(arrive[n], () => this.#enter(r, swap));
            else if (again)
                r.box.hide();
        });
    }

    // Only works once the row is showing: GNOME skips animations on anything hidden.
    #light(r) {
        const passed = GLib.get_monotonic_time() / 1000 - this.at;
        r.indexes.forEach((i, n) => {
            const label = r.box.get_child_at_index(n), [, from, lasts] = this.words[i], starts = from - passed;
            label.remove_all_transitions();
            label.opacity = starts + lasts <= 0 ? 255 : WAITING;
            if (label.opacity !== 255)
                label.ease({ opacity: 255, delay: Math.round(Math.max(0, starts)), duration: Math.round(clamp(lasts, 120, 380)), mode: Clutter.AnimationMode.EASE_OUT_QUAD });
        });
    }

    #enter(r, duration) {
        const { box } = r;
        if (this.row === box) {
            this.#light(r);
            return;
        }
        this.#leave(this.row, duration);
        this.row = box;
        box.remove_all_transitions();
        box.show();
        box.y = this.still ? 0 : Math.round(box.height * 0.55);
        box.opacity = 0;
        box.ease({ y: 0, opacity: 255, duration, mode: Clutter.AnimationMode.EASE_OUT_CUBIC });
        this.#light(r);
    }

    #leave(box, duration) {
        // Rows of the old line that never got their turn go too.
        const keep = new Set(this.rows.map(r => r.box));
        if (this.text === null)
            keep.clear();
        for (const child of this.view.get_children()) {
            if (child !== box && !keep.has(child) && !child.leaving)
                child.destroy();
        }
        if (!box)
            return;
        const reuse = keep.has(box);
        box.leaving = !reuse;
        box.remove_all_transitions();
        box.ease({
            y: this.still ? 0 : -Math.round(box.height * 0.55), opacity: 0, duration, mode: Clutter.AnimationMode.EASE_OUT_CUBIC,
            onStopped: () => {
                if (!reuse)
                    box.destroy();
                else if (this.row !== box)
                    box.hide();
            },
        });
    }
}
