//! Flowers that come up from anywhere until they fill the window, for the small
//! soft beats of style 3. They are drawn in their own colours on their own layer.

use crate::renderer::{Rgb, hash2, hex, mix, scale, smoothstep};
use rayon::prelude::*;
use std::f32::consts::{PI, TAU};

type P = (f32, f32);

const NIGHT: Rgb = hex(0x1E0410);
const STEM: Rgb = hex(0xA32048);
const LEAF: [Rgb; 2] = [hex(0xC03258), hex(0x7E1436)];
const GOLD: Rgb = hex(0xFFC23A);
/// Petals from their tip to their root.
const PETALS: [[Rgb; 2]; 7] = [
    [hex(0xF03048), hex(0x8A0A20)],
    [hex(0xFF7FA6), hex(0xC42460)],
    [hex(0xFFE4EC), hex(0xFF9AB8)],
    [hex(0xFF4F7E), hex(0xA80E3C)],
    [hex(0xFFB3C8), hex(0xE84878)],
    [hex(0xD81838), hex(0x5E0418)],
    [hex(0xFF8C7C), hex(0xD42840)],
];

/// Seconds the full garden stands, and rests after it has withered.
const STAND_SECS: f32 = 6.0;
const REST_SECS: f32 = 7.0;
const WITHER_SECS: f32 = 1.1;
/// Points along a stem.
const N: usize = 11;
const BAND: usize = 8;

#[derive(Clone, Copy, PartialEq, Debug)]
enum Kind {
    Rose,
    Daisy,
    Blossom,
    Tulip,
    Lily,
    Peony,
}
const KINDS: [Kind; 6] = [Kind::Rose, Kind::Daisy, Kind::Blossom, Kind::Tulip, Kind::Lily, Kind::Peony];

/// Places and sizes are in heights of the window.
struct Flower {
    /// Where on the stem it sits, and how far beside it.
    u: f32,
    off: P,
    r: f32,
    kind: Kind,
    paint: [Rgb; 2],
    turn: f32,
    delay: f32,
}

struct Plant {
    stem: [P; N],
    secs: f32,
    leaves: Vec<(f32, f32, f32)>,
    flowers: Vec<Flower>,
    born: f32,
    dies: f32,
    /// Brightness: plants further back are darker.
    depth: f32,
    sway: f32,
}

impl Plant {
    fn at(&self, u: f32) -> P {
        let k = (u * (N - 1) as f32).clamp(0.0, N as f32 - 1.001);
        let (i, f) = (k as usize, k.fract());
        let (a, b) = (self.stem[i], self.stem[i + 1]);
        (a.0 + (b.0 - a.0) * f, a.1 + (b.1 - a.1) * f)
    }
    fn head(&self) -> P {
        self.stem[N - 1]
    }
}

/// One shape in pixels, ready to be drawn.
enum Mark {
    Twig { a: P, b: P, r: f32, tone: Rgb, edge: f32 },
    Leaf { at: P, angle: f32, len: f32, dim: f32 },
    Bloom { at: P, r: f32, turn: f32, age: f32, kind: Kind, paint: [Rgb; 2], dim: f32 },
}

struct Falling {
    at: P,
    v: P,
    age: f32,
    life: f32,
    tone: Rgb,
    seed: f32,
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Phase {
    Growing,
    Full,
    Resting,
}

pub struct Garden {
    plants: Vec<Plant>,
    falling: Vec<Falling>,
    phase: Phase,
    /// When this phase began.
    since: f32,
    dice: i32,
    rolls: i32,
    /// Plants owed, so growth does not depend on the frame rate.
    owed: f32,
    gust: f32,
    w: usize,
    h: usize,
    marks: Vec<Mark>,
    /// Colour times coverage, and coverage.
    pub ink: Vec<[f32; 4]>,
}

impl Garden {
    pub fn new(dice: i32) -> Self {
        Self {
            plants: Vec::new(),
            falling: Vec::new(),
            phase: Phase::Growing,
            since: 0.0,
            dice,
            rolls: 0,
            owed: 0.0,
            gust: 0.0,
            w: 0,
            h: 0,
            marks: Vec::new(),
            ink: Vec::new(),
        }
    }

    fn r(&mut self) -> f32 {
        self.rolls += 1;
        hash2(self.dice, self.rolls)
    }

    fn range(&mut self, a: f32, b: f32) -> f32 {
        a + (b - a) * self.r()
    }

    pub fn bare(&self) -> bool {
        self.plants.is_empty() && self.falling.is_empty()
    }

    /// `soft` lets it grow, `beat` is the strength of a beat on this frame, and
    /// `words` the rectangle of the lyrics in pixels.
    pub fn step(&mut self, t: f32, dt: f32, (w, h): (usize, usize), soft: bool, beat: Option<f32>, words: [i32; 4]) {
        if (w, h) != (self.w, self.h) {
            (self.w, self.h) = (w, h);
            self.plants.clear();
            self.falling.clear();
            (self.phase, self.since) = (Phase::Growing, t);
        }
        if h == 0 {
            return;
        }
        let wide = w as f32 / h as f32;
        // Enough heads to leave no gap, each about a sixth of the height wide.
        let goal = ((wide + 0.2) * 1.2 / (0.150 * 0.150)).min(150.0);
        self.gust += (beat.unwrap_or(0.0) - self.gust) * if beat.is_some() { 0.6 } else { 1.0 - (-dt * 3.0).exp() };
        let alive = self.plants.iter().filter(|p| p.dies == f32::MAX).count() as f32;
        if soft {
            match self.phase {
                Phase::Growing if alive >= goal => (self.phase, self.since) = (Phase::Full, t),
                Phase::Growing => {
                    // Most of them come with the beats, a few in between.
                    self.owed += goal * (dt / 26.0 + if beat.is_some() { 1.0 / 15.0 } else { 0.0 });
                    while self.owed >= 1.0 {
                        self.owed -= 1.0;
                        let late = self.range(0.0, 0.45);
                        self.sow(t + late, wide, words);
                    }
                }
                Phase::Full if t - self.since > STAND_SECS => {
                    self.wither(t, 1.4);
                    (self.phase, self.since) = (Phase::Resting, t);
                }
                Phase::Resting if t - self.since > REST_SECS => (self.phase, self.since) = (Phase::Growing, t),
                _ => {}
            }
        } else if alive > 0.0 {
            self.wither(t, 0.5);
            (self.phase, self.since) = (Phase::Growing, t);
        }
        // What withers lets its petals go.
        for i in 0..self.plants.len() {
            let p = &self.plants[i];
            if t >= p.dies && t - dt < p.dies {
                let heads: Vec<(P, f32, Rgb)> = p.flowers.iter().filter(|f| p.born + f.delay < t).map(|f| { let a = p.at(f.u); ((a.0 + f.off.0, a.1 + f.off.1), f.r, f.paint[0]) }).collect();
                for (at, r, tone) in heads {
                    for _ in 0..3 {
                        let (a, d, seed) = (self.range(0.0, TAU), self.range(0.2, 0.9) * r, self.r());
                        let v = (self.range(-0.06, 0.06), self.range(0.02, 0.12));
                        let life = self.range(1.4, 3.0);
                        self.falling.push(Falling { at: (at.0 + a.cos() * d, at.1 + a.sin() * d), v, age: 0.0, life, tone, seed });
                    }
                }
            }
        }
        self.plants.retain(|p| t < p.dies + WITHER_SECS);
        for f in &mut self.falling {
            f.age += dt;
            f.at.0 += (f.v.0 + 0.06 * (t * 2.2 + f.seed * 30.0).sin()) * dt;
            f.at.1 += f.v.1 * dt;
        }
        self.falling.retain(|f| f.age < f.life);
        if self.falling.len() > 240 {
            self.falling.drain(..self.falling.len() - 240);
        }
    }

    fn wither(&mut self, t: f32, spread: f32) {
        for i in 0..self.plants.len() {
            let wait = self.range(0.0, spread);
            let p = &mut self.plants[i];
            if p.dies == f32::MAX {
                p.dies = t + wait;
            }
        }
    }

    /// Plant one where there is most room. Its root can lie in any direction.
    fn sow(&mut self, born: f32, wide: f32, words: [i32; 4]) {
        let h = self.h as f32;
        let words = words.map(|v| v as f32 / h);
        let mut best = ((0.0, 0.0), f32::MIN);
        for _ in 0..14 {
            let p = (self.range(-0.03, wide + 0.03), self.range(-0.02, 0.98));
            let near = self.plants.iter().map(|q| (q.head().0 - p.0).hypot(q.head().1 - p.1)).fold(0.6, f32::min);
            // The words keep their room; flowers there come last and dimmed.
            let on_words = p.0 > words[0] - 0.05 && p.0 < words[2] + 0.05 && p.1 > words[1] - 0.05 && p.1 < words[3] + 0.05;
            let score = near * if on_words { 0.45 } else { 1.0 };
            if score > best.1 {
                best = (p, score);
            }
        }
        let head = best.0;
        // Up from below more often than not, otherwise from the side or above.
        let from = if self.r() < 0.62 { PI * 0.5 + self.range(-0.8, 0.8) } else { self.range(0.0, TAU) };
        let len = self.range(0.16, 0.46);
        let root = (head.0 + from.cos() * len, head.1 + from.sin() * len);
        let bend = self.range(-0.34, 0.34) * len;
        let curl = self.range(-0.12, 0.12) * len;
        let side = ((head.1 - root.1) / len, (root.0 - head.0) / len);
        let stem = std::array::from_fn(|i| {
            let u = i as f32 / (N - 1) as f32;
            let off = bend * (PI * u).sin() + curl * (TAU * u).sin();
            (root.0 + (head.0 - root.0) * u + side.0 * off, root.1 + (head.1 - root.1) * u + side.1 * off)
        });
        let secs = 0.55 + 1.7 * len;
        let kind = KINDS[(self.r() * 6.0) as usize % 6];
        let paint = PETALS[(self.r() * PETALS.len() as f32) as usize % PETALS.len()];
        let mut flowers = Vec::new();
        for _ in 0..(self.r() * 2.6) as usize {
            let (u, k) = (self.range(0.45, 0.85), if self.r() < 0.5 { -1.0 } else { 1.0 });
            let far = self.range(0.035, 0.065);
            let r = self.range(0.018, 0.034);
            let turn = self.range(0.0, TAU);
            flowers.push(Flower { u, off: (side.0 * far * k, side.1 * far * k), r, kind, paint, turn, delay: secs * (u + 0.25) });
        }
        let r = self.range(0.050, 0.092);
        let turn = self.range(0.0, TAU);
        flowers.push(Flower { u: 1.0, off: (0.0, 0.0), r, kind, paint, turn, delay: secs * 0.80 });
        let n = 2 + (len * 8.0) as usize;
        let leaves = (0..n).map(|i| {
            let k = if i % 2 == 0 { 1.0 } else { -1.0 };
            (0.12 + 0.72 * (i as f32 + self.r() * 0.6) / n as f32, k * self.range(0.5, 1.1), self.range(0.045, 0.085))
        }).collect();
        let depth = self.range(0.66, 1.0);
        let sway = self.range(0.0, TAU);
        let i = self.plants.partition_point(|p| p.depth < depth);
        self.plants.insert(i, Plant { stem, secs, leaves, flowers, born, dies: f32::MAX, depth, sway });
    }

    /// Draw everything into `ink`.
    pub fn paint(&mut self, t: f32) {
        let (w, h) = (self.w, self.h);
        self.ink.resize(w * h, [0.0; 4]);
        self.ink.fill([0.0; 4]);
        let mut marks = std::mem::take(&mut self.marks);
        marks.clear();
        let k = h as f32;
        for p in &self.plants {
            let age = t - p.born;
            if age <= 0.0 {
                continue;
            }
            let life = 1.0 - smoothstep(0.0, WITHER_SECS, t - p.dies);
            let grown = (1.0 - (1.0 - (age / p.secs).clamp(0.0, 1.0)).powi(2)) * life;
            if grown <= 0.02 {
                continue;
            }
            // Tips lean in the breeze, roots do not.
            let place = |u: f32, off: P| -> P {
                let a = p.at(u);
                let lean = u * u * (0.010 * (t * 1.1 + p.sway).sin() + 0.012 * self.gust * (t * 5.0 + p.sway).sin());
                ((a.0 + off.0 + lean) * k, (a.1 + off.1 + lean * 0.3) * k)
            };
            let r = (0.0048 * k).max(0.6);
            let tone = scale(STEM, p.depth);
            let steps = (grown * (N - 1) as f32).ceil() as usize;
            let mut last = place(0.0, (0.0, 0.0));
            for i in 1..=steps {
                let to = place((i as f32 / (N - 1) as f32).min(grown), (0.0, 0.0));
                marks.push(Mark::Twig { a: last, b: to, r, tone, edge: 0.55 });
                last = to;
            }
            for &(u, side, len) in &p.leaves {
                let open = spring((age - p.secs * u) * 1.1, 6.0, 11.0) * life;
                if open > 0.05 {
                    let (a, b) = (place(u, (0.0, 0.0)), place((u + 0.05).min(1.0), (0.0, 0.0)));
                    let angle = (b.1 - a.1).atan2(b.0 - a.0) + side + 0.06 * (t * 1.3 + p.sway + u * 9.0).sin();
                    marks.push(Mark::Leaf { at: a, angle, len: len * k * open, dim: p.depth });
                }
            }
            for f in &p.flowers {
                let age = age - f.delay;
                if age <= 0.0 {
                    continue;
                }
                let at = place(f.u, f.off);
                if f.u < 1.0 {
                    marks.push(Mark::Twig { a: place(f.u - 0.06, (0.0, 0.0)), b: at, r: r * 0.8, tone, edge: 0.55 });
                }
                let turn = f.turn + 0.07 * (t * 0.9 + p.sway).sin();
                marks.push(Mark::Bloom { at, r: f.r * k * life * (1.0 + 0.05 * self.gust), turn, age, kind: f.kind, paint: f.paint, dim: p.depth });
            }
        }
        for f in &self.falling {
            let u = f.age / f.life;
            let tilt = (t * 2.6 + f.seed * 40.0).sin() * 1.3;
            let d = (0.009 * k * (1.0 - u * 0.4)).max(1.0);
            let c = (f.at.0 * k, f.at.1 * k);
            marks.push(Mark::Twig { a: (c.0 - d * tilt.cos(), c.1 - d * tilt.sin()), b: (c.0 + d * tilt.cos(), c.1 + d * tilt.sin()), r: d * 0.62 * (1.0 - u * u), tone: f.tone, edge: 0.0 });
        }
        if w > 0 {
            self.ink.par_chunks_mut(w * BAND).enumerate().for_each(|(i, band)| {
                let y0 = i * BAND;
                // Front to back: what is covered already costs nothing.
                for m in marks.iter().rev() {
                    m.draw(band, w, y0);
                }
            });
        }
        self.marks = marks;
    }
}

impl Mark {
    /// Draw the part that falls into a band of rows starting at `y0`.
    fn draw(&self, band: &mut [[f32; 4]], w: usize, y0: usize) {
        let (a, b) = match self {
            Self::Twig { a, b, r, .. } => {
                let e = r + 1.8;
                ((a.0.min(b.0) - e, a.1.min(b.1) - e), (a.0.max(b.0) + e, a.1.max(b.1) + e))
            }
            Self::Leaf { at, len: r, .. } | Self::Bloom { at, r, .. } => {
                let e = r * 1.22 + 2.0;
                ((at.0 - e, at.1 - e), (at.0 + e, at.1 + e))
            }
        };
        let rows = band.len() / w;
        if b.1 < y0 as f32 || a.1 > (y0 + rows) as f32 || b.0 < 0.0 || a.0 > w as f32 {
            return;
        }
        let (x0, x1) = (a.0.max(0.0) as usize, (b.0.max(0.0) as usize + 1).min(w));
        let (t0, t1) = ((a.1.max(y0 as f32) as usize - y0).min(rows), (b.1.max(y0 as f32) as usize + 1 - y0).min(rows));
        for y in t0..t1 {
            for x in x0..x1 {
                let p = &mut band[y * w + x];
                if p[3] > 0.985 {
                    continue;
                }
                let (c, k) = self.at(x as f32 + 0.5, (y0 + y) as f32 + 0.5);
                if k > 0.004 {
                    let k = k * (1.0 - p[3]);
                    for i in 0..3 {
                        p[i] += c[i] * k;
                    }
                    p[3] += k;
                }
            }
        }
    }

    /// Colour and coverage at one point.
    fn at(&self, x: f32, y: f32) -> (Rgb, f32) {
        match self {
            Self::Twig { a, b, r, tone, edge } => {
                let (dx, dy) = (b.0 - a.0, b.1 - a.1);
                let u = (((x - a.0) * dx + (y - a.1) * dy) / (dx * dx + dy * dy).max(1e-6)).clamp(0.0, 1.0);
                let d = (x - a.0 - dx * u).hypot(y - a.1 - dy * u) - r;
                let core = (0.5 - d).clamp(0.0, 1.0);
                over(*tone, core, edge * smoothstep(1.6, 0.3, d))
            }
            Self::Leaf { at, angle, len, dim } => {
                let (dx, dy) = (x - at.0, y - at.1);
                let (s, c) = angle.sin_cos();
                let (u, v) = ((dx * c + dy * s) / len.max(0.1), dy * c - dx * s);
                if !(0.0..1.0).contains(&u) {
                    return (NIGHT, 0.0);
                }
                let half = len * 0.27 * (PI * u.powf(0.75)).sin();
                let d = v.abs() - half;
                let vein = smoothstep(1.0, 0.2, v.abs()) * 0.35;
                let tone = mix(LEAF[(v > 0.0) as usize], LEAF[0], vein);
                over(scale(tone, *dim), (0.5 - d).clamp(0.0, 1.0), 0.5 * smoothstep(1.6, 0.3, d))
            }
            Self::Bloom { at, r, turn, age, kind, paint, dim } => bloom(*kind, x - at.0, y - at.1, *r, *turn, *age, paint, *dim),
        }
    }
}

/// Darker towards red, so pale petals in the shade turn to pink and not to grey.
fn shaded(c: Rgb, k: f32) -> Rgb {
    [c[0] * k.powf(0.7), c[1] * k.powf(2.6), c[2] * k.powf(1.7)]
}

/// A shape with its dark edge below it.
fn over(tone: Rgb, core: f32, edge: f32) -> (Rgb, f32) {
    let k = core + edge * (1.0 - core);
    if k <= 0.0 { (tone, 0.0) } else { (mix(NIGHT, tone, core / k), k) }
}

#[allow(clippy::too_many_arguments)]
fn bloom(kind: Kind, dx: f32, dy: f32, r: f32, turn: f32, age: f32, paint: &[Rgb; 2], dim: f32) -> (Rgb, f32) {
    if r < 0.8 {
        return (NIGHT, 0.0);
    }
    let d = dx.hypot(dy);
    if d > r * 1.2 + 2.0 {
        return (NIGHT, 0.0);
    }
    let [tip, root] = *paint;
    let th = (dy.atan2(dx) + turn).rem_euclid(TAU);
    let open = |i: f32| spring(age - 0.05 * i, 6.5, 11.0).max(0.0);
    // One ring of `n` petals: how far inside the edge a point is, and how far it
    // lies from the middle line of its petal, 0 to 1.
    let ring = |n: f32, long: f32, wide: f32, pointed: f32, shift: f32| -> (f32, f32) {
        let k = (th + shift) / TAU * n;
        let (i, f) = (k.floor(), (k.fract() - 0.5).abs() * 2.0);
        let shape = (1.0 - (f / wide).min(1.0).powf(2.0)).powf(pointed);
        (long * r * open(i) * shape - d, f)
    };
    let light = 1.0 + 0.12 * (-dx - dy) / r;
    let heart = |size: f32, tone: Rgb| (tone, (size * r * open(4.0).min(1.1) + 0.5 - d).clamp(0.0, 1.0));
    let (tone, inside) = match kind {
        Kind::Rose | Kind::Peony => {
            let n = if kind == Kind::Rose { 5.0 } else { 9.0 };
            let edge = r * (0.82 + 0.18 * (th * n * 0.5).sin().abs()) * open((th / TAU * n).floor() * 0.8);
            // Folds spiral in to the middle.
            let turns = if r < 6.0 { 1.4 } else if kind == Kind::Rose { 2.1 } else { 2.8 };
            let wob = if kind == Kind::Peony { 0.10 * (th * 7.0).sin() } else { 0.0 };
            let wind = (d / r * turns - th / TAU + wob).rem_euclid(1.0);
            let fold = wind.min(1.0 - wind) * r / turns;
            let ink = smoothstep(1.2, 0.3, fold) * smoothstep(1.05, 0.7, d / r);
            let c = mix(tip, root, (0.55 * (1.0 - wind) + 0.35 * (1.0 - d / r)).clamp(0.0, 0.8));
            (mix(c, scale(root, 0.45), ink * 0.85), edge - d)
        }
        Kind::Daisy => {
            let (inside, f) = ring(13.0, 1.05, 1.0, 0.45, 0.0);
            let c = mix(tip, root, (0.75 * f * f + 0.5 * (1.0 - d / r)).clamp(0.0, 0.9));
            let (g, k) = heart(0.30, GOLD);
            let g = mix(g, hex(0xC25A08), smoothstep(0.15, 0.32, d / r));
            (mix(c, g, k), inside.max(0.30 * r * open(4.0).min(1.0) - d))
        }
        Kind::Blossom => {
            let (inside, f) = ring(5.0, 1.02, 1.05, 0.5, 0.0);
            let c = mix(tip, root, (1.0 - d / r * 1.25).clamp(0.0, 1.0));
            // Stamens on fine threads.
            let k = th / TAU * 10.0;
            let s = ((k.fract() - 0.5).abs() * d * TAU / 10.0).max((d - 0.40 * r).abs() - 0.02 * r);
            let c = mix(c, scale(root, 0.8), smoothstep(0.88, 1.0, f) * 0.6);
            let c = mix(c, GOLD, smoothstep(1.3, 0.5, s) * (r > 5.0) as i32 as f32);
            let (g, k) = heart(0.15, scale(root, 0.7));
            (mix(c, g, k), inside)
        }
        Kind::Tulip => {
            // Seen from the side, nearly upright: a petal in front of two others.
            let lean = 0.35 * turn.sin();
            let (sn, cs) = lean.sin_cos();
            let (u, v) = ((dx * cs - dy * sn) / r, (dx * sn + dy * cs) / r);
            let petal = |angle: f32, wide: f32, k: f32| {
                let (s, c) = (angle * k.min(1.1)).sin_cos();
                let (x, y) = (u, 0.85 - v);
                let (along, across) = ((x * s + y * c) / (1.75 * k.max(0.05)), x * c - y * s);
                let half = if (0.0..1.0).contains(&along) { wide * k * (PI * along.powf(0.72)).sin().powf(0.75) } else { -0.2 };
                ((half - across.abs()) * r, along)
            };
            let (front, a0) = petal(0.0, 0.44, open(1.5));
            let (left, a1) = petal(-0.42, 0.40, open(0.0));
            let (right, a2) = petal(0.42, 0.40, open(0.6));
            let side = left.max(right);
            let along = if front > -0.5 { a0 } else if left > right { a1 } else { a2 };
            let c = mix(root, tip, (along * 1.25).clamp(0.0, 1.0));
            let c = if front > -0.5 { c } else { mix(c, root, 0.42) };
            let seam = smoothstep(1.3, 0.2, (front + 0.4).abs());
            (mix(c, scale(root, 0.5), seam * 0.75), front.max(side))
        }
        Kind::Lily => {
            let (a, fa) = ring(3.0, 1.18, 0.72, 0.8, 0.0);
            let (b, fb) = ring(3.0, 1.12, 0.72, 0.8, PI / 3.0);
            let (inside, f, back) = if a > -0.5 { (a, fa, 0.0) } else { (b, fb, 0.35) };
            let c = mix(tip, root, (0.9 * smoothstep(0.30, 0.0, f) * (1.0 - d / r * 0.8) + back).clamp(0.0, 1.0));
            let freckles = (hash2((dx * 0.8) as i32 + 50, (dy * 0.8) as i32) > 0.86 && d < 0.6 * r && r > 7.0) as i32 as f32;
            let c = mix(c, scale(root, 0.6), freckles * 0.6);
            let k = ((th / TAU * 6.0 + 0.25).fract() - 0.5).abs() * d * TAU / 6.0;
            let c = mix(c, GOLD, smoothstep(1.0, 0.3, k) * (d < 0.42 * r) as i32 as f32);
            (c, inside)
        }
    };
    let core = (inside + 0.5).clamp(0.0, 1.0);
    over(shaded(tone, dim).map(|v| (v * light).clamp(0.0, 1.0)), core, 0.75 * smoothstep(-1.9, -0.4, inside) * open(0.0).min(1.0))
}

fn spring(t: f32, damp: f32, rate: f32) -> f32 {
    if t <= 0.0 { 0.0 } else { 1.0 - (-t * damp).exp() * (t * rate).cos() }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cover(g: &mut Garden, t: f32) -> f32 {
        g.paint(t);
        g.ink.iter().filter(|p| p[3] > 0.5).count() as f32 / g.ink.len() as f32
    }

    #[test]
    fn soft_beats_fill_the_window_with_flowers() {
        for size in [(400, 200), (240, 120), (160, 96)] {
            let mut g = Garden::new(5);
            let (mut most, mut full_at, mut bare_again) = (0.0f32, None, false);
            for i in 0..30 * 40 {
                let t = i as f32 / 30.0;
                let beat = (i % 27 == 0).then_some(0.5);
                g.step(t, 1.0 / 30.0, size, true, beat, [20, 60, 150, 120]);
                if i % 15 == 0 {
                    let c = cover(&mut g, t);
                    most = most.max(c);
                    if c > 0.80 && full_at.is_none() {
                        full_at = Some(t);
                    }
                    bare_again |= full_at.is_some() && c < 0.05;
                }
            }
            assert!(most > 0.80, "{size:?}: only {most} covered");
            assert!((5.0..20.0).contains(&full_at.unwrap()), "{size:?}: full after {full_at:?}");
            assert!(bare_again, "{size:?}: the picture never comes back");
        }
    }

    #[test]
    fn it_withers_when_the_beat_picks_up() {
        let mut g = Garden::new(9);
        for i in 0..30 * 24 {
            let t = i as f32 / 30.0;
            g.step(t, 1.0 / 30.0, (240, 120), t < 10.0, (i % 24 == 0).then_some(0.6), [0; 4]);
        }
        assert!(g.bare());
    }
}
