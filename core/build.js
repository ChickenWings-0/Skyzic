// Songs without lyrics have no words to time the show to, so Pulse follows the sound instead.
// The cover is a record made of points of light. Pressure shakes them loose, and a drop throws
// them into a new shape.

const clamp = (x, a = 0, b = 1) => Math.min(b, Math.max(a, x));
const smooth = (a, b, x) => { const t = clamp((x - a) / (b - a)); return t * t * (3 - 2 * t); };

// Where the camera sits for each shape: around, height, distance, how high it looks.
export const SHAPES = [
    { name: 'record', cam: [0, 0.05, 2.05, 0] },
    { name: 'land', cam: [0, 0.20, 2.0, 0.02] },
    { name: 'planet', cam: [0.3, 0.16, 2.1, 0] },
    { name: 'vortex', cam: [0.2, 0.82, 2.1, -0.02] },
    { name: 'tunnel', cam: [0, 0, 0.35, 0] },
];
// How long to stay: the record moves on sooner than the big shapes do.
const SOONEST = [4.5, 7], LATEST = [10, 16], MORPH = 2.2, GATHER = 3.6;
// Songs start with the record and the title, so the first move waits a little longer.
const FIRST = 6;
export const HEARD = 128, RATE = 60;

export class Build {
    constructor(seed = 0) {
        this.seed = seed;
        this.fast = this.slow = 0;
        // The quietest moment lately. It creeps back up, so a break is remembered for a few seconds.
        this.low = 1;
        this.since = 0;
        this.open = 0;
        // A song opens with the points swirling out of the dark and gathering into the record.
        this.from = SHAPES.findIndex(s => s.name === 'vortex');
        this.to = 0;
        this.angle = 0;
        this.fromAngle = 0;
        this.drops = 0;
        this.primed = 0;
        this.armed = false;
        this.clock = 0;
        this.travel = 0;
        this.lift = null;
        this.kick = 0;
        this.left = 0;
        // The last two seconds of sound, newest first: bass, mid, high, level.
        this.heard = new Float32Array(HEARD * 4);
    }

    // Call once per frame. levels are 0..1, dt is in seconds. Returns uniforms for the renderer.
    step(levels, dt, { calm = false, playing = true, title = false } = {}) {
        dt = clamp(dt, 0, 0.1);
        this.clock += dt;
        this.#remember(levels, dt);
        if (playing) {
            const energy = 0.6 * levels.bass + 0.4 * levels.level;
            this.fast += (energy - this.fast) * clamp(dt / 0.3);
            this.slow += (energy - this.slow) * clamp(dt / Math.min(9, 1 + this.clock));
            this.low += (this.fast - this.low) * (this.fast < this.low ? 1 : clamp(dt / 5));
            this.since += dt;
            // A drop is a jump from a quiet moment back to full strength, not just a loud part.
            // It waits for the next beat, so the move lands on one.
            const back = this.fast > this.low * 1.7 + 0.07 && this.fast > this.slow * 0.9;
            if (!back)
                this.primed = Math.max(0, this.primed - dt);
            else if (this.armed)
                this.primed = 0.9, this.armed = false;
            // It has to get quiet again before the next one counts.
            if (this.fast < this.slow * 0.62)
                this.armed = true;
            const away = this.to ? 1 : 0, soonest = this.drops ? SOONEST[away] : FIRST;
            if (!title && ((this.since > soonest && this.primed > 0 && levels.beat > 0.45) || (this.since > LATEST[away] && levels.beat > 0.5)))
                this.#drop();
        }
        // Long stretches and quiet passages both shake it loose.
        const lull = clamp((this.slow - this.fast) / (this.slow + 0.05));
        const goal = this.since < 1.2 ? 0 : clamp(smooth(2.5, 9, this.since) * 0.75 + lull * 0.6) * (calm ? 0.35 : 1);
        this.open += (goal - this.open) * clamp(dt * (goal < this.open ? 6 : 0.9));
        // Louder music flies faster and turns faster.
        const pace = playing ? 0.35 + 1.3 * this.fast : 0.12;
        this.travel += dt * pace * (calm ? 0.4 : 1);
        // The record makes room for the title. A new song starts with that room already there.
        this.lift ??= title ? 1 : 0;
        this.lift += ((title ? 1 : 0) - this.lift) * clamp(dt * 2.6);
        // Beats push the camera, which then eases back.
        this.kick = Math.max(this.kick - dt * 2.6, calm ? 0 : levels.beat * 0.9);

        // The opening plays even if the music is paused.
        const morph = clamp((this.drops ? this.since : this.clock) / ((this.drops ? MORPH : GATHER) * (calm ? 1.8 : 1)));
        const k = morph * morph * (3 - 2 * morph);
        const a = SHAPES[this.from].cam, b = SHAPES[this.to].cam;
        const cam = a.map((v, i) => v + (b[i] - v) * k);
        cam[0] += this.fromAngle + (this.angle - this.fromAngle) * k + 0.34 * Math.sin(this.clock * 0.23) * (calm ? 0.3 : 1) * (this.to === 4 ? 0.25 : 1);
        cam[1] += 0.05 * Math.sin(this.clock * 0.31);
        cam[2] -= 0.07 * this.kick * (this.to === 4 ? 0 : 1);
        return {
            uOpen: this.open, uSince: this.drops ? this.since : 9, uPunch: calm || !this.drops ? 0 : Math.exp(-this.since * 3.2),
            uFrom: this.from, uTo: this.to, uMorph: morph, uDawn: this.drops ? 1 : smooth(0, 1.6, this.clock), uTravel: this.travel, uLift: this.lift, uKick: this.kick, uCam: cam, uHeard: this.heard,
        };
    }

    #remember(levels, dt) {
        this.left += dt * RATE;
        const steps = Math.min(HEARD, Math.floor(this.left));
        this.left -= steps;
        if (!steps)
            return;
        this.heard.copyWithin(steps * 4, 0, (HEARD - steps) * 4);
        for (let i = 0; i < steps; i++)
            this.heard.set([levels.bass, levels.mid, levels.high, levels.level], i * 4);
    }

    // The record comes back every other time, so it's never gone for long.
    #drop() {
        this.drops++;
        this.since = this.primed = 0;
        this.from = this.to;
        this.to = this.from ? 0 : 1 + (this.seed + (this.drops >> 1) * 3) % (SHAPES.length - 1);
        this.fromAngle = this.angle;
        this.angle = this.to === 4 || !this.to ? 0 : (this.drops % 4 < 2 ? 1 : -1) * 0.35;
    }
}
