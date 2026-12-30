//! Thorned vines that grow out of lyrics as they are sung.
//!
//! Each letter plants a small bush the moment it is typed: vines climb and weave
//! behind and in front of the type, leaves spring open and roses unfold at the
//! tips. A tendril gropes ahead of the newest letter, and words end in a bloom.
//! Growth depends only on the song position, so it pauses and seeks with it.

use super::{plate::Plate, type_setter::Block};
use crate::renderer::{hash2, smoothstep};
use std::f32::consts::{FRAC_PI_2, PI, TAU};

const POINTS: usize = 20;
const NIGHT: f32 = 0.02;

type P = (f32, f32);

/// Lengths are in letter sizes, from the middle of the letter's baseline.
struct Stem {
    letter: usize,
    path: Vec<P>,
    /// Seconds after the letter is typed, and how long the growth takes.
    delay: f32,
    secs: f32,
    /// Share of the path drawn over the type rather than under it.
    over: [(f32, f32); 2],
    thorns: Vec<(f32, f32)>,
    /// A feeler that withdraws once the next letter is typed.
    tendril: bool,
}

struct Leaf {
    letter: usize,
    at: P,
    angle: f32,
    len: f32,
    delay: f32,
    over: bool,
}

struct Rose {
    letter: usize,
    at: P,
    r: f32,
    turn: f32,
    delay: f32,
    over: bool,
}

#[derive(Default)]
pub struct Briar {
    /// Small type: keep every plant clear of the letters.
    small: bool,
    /// Vowel signs above and below the letters, which nothing may touch: a rose
    /// on one of them would spell another word.
    signs: Option<(f32, f32)>,
    /// Baselines of all rows, from the letter being planted.
    rows: Vec<f32>,
    stems: Vec<Stem>,
    leaves: Vec<Leaf>,
    roses: Vec<Rose>,
}

/// How the briar stands at one moment.
pub struct Growth {
    /// Block origin in pixels.
    pub ox: f32,
    pub oy: f32,
    /// Song position, in the time of the letters.
    pub pos: f64,
    /// Seconds, for the breeze.
    pub t: f32,
    /// Push from the kick, 0 to 1.
    pub gust: f32,
    /// 1 alive, falling to 0 as it withers.
    pub life: f32,
    pub alpha: f32,
}

struct Dice(i32, i32);
impl Dice {
    fn next(&mut self) -> f32 {
        self.1 += 1;
        hash2(self.0, self.1)
    }
    fn range(&mut self, a: f32, b: f32) -> f32 {
        a + (b - a) * self.next()
    }
    fn sign(&mut self) -> f32 {
        if self.next() < 0.5 { -1.0 } else { 1.0 }
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Tip {
    Rose,
    Leaves,
    Curl,
}

struct Shoot {
    from: P,
    dir: f32,
    len: f32,
    delay: f32,
    tip: Tip,
}

impl Briar {
    pub fn plant(block: &Block, seed: i32) -> Self {
        let small = block.em < 25.0 || block.signs.is_some();
        let mut b = Self { small, signs: block.signs, ..Self::default() };
        let dense = if block.cells { 0.45 } else if block.em < 25.0 { 0.55 } else if small { 0.8 } else { 1.0 };
        let mut bases: Vec<i32> = block.letters.iter().map(|l| l.base).collect();
        bases.dedup();
        for (i, l) in block.letters.iter().enumerate() {
            if l.sym.chars().all(|c| !c.is_alphanumeric()) {
                continue;
            }
            // Small letters are rooted at their edges instead of inside, and those
            // with vowel signs at the very top of their own ink.
            let top = if b.signs.is_some() { (l.y - l.base) as f32 / block.em + 0.05 } else { -0.62 };
            let root = |y: f32| if small { top } else { y };
            // Words share a temper; letters roll their own dice.
            let mut w = Dice(seed ^ (l.word as i32 * 7919), 0);
            let (roses, lean) = (w.range(0.25, 0.55), w.range(-0.35, 0.35));
            b.rows.clear();
            b.rows.extend(bases.iter().map(|y| (y - l.base) as f32 / block.em));
            let mut d = Dice(seed ^ (i as i32 * 104_729 + 1), 0);
            let first = i == 0 || block.letters[i - 1].word != l.word;
            let last = block.letters.get(i + 1).is_none_or(|n| n.word != l.word);

            // Few pixels: a stem on a vowel sign, or a tendril between two words,
            // would read as part of the writing.
            let tight = b.signs.is_some() && block.em < 34.0;
            let clear = !tight || top > -0.75;
            if clear && (first || d.next() < 0.66 * dense) {
                let tip = if first || d.next() < roses {
                    Tip::Rose
                } else if d.next() < 0.5 {
                    Tip::Leaves
                } else {
                    Tip::Curl
                };
                let shoot = Shoot {
                    from: (d.range(-0.2, 0.2), root(d.range(-0.30, 0.0))),
                    dir: -FRAC_PI_2 + lean + d.range(-0.4, 0.4),
                    len: d.range(0.62, 1.0),
                    delay: 0.03,
                    tip,
                };
                b.grow(i, shoot, &mut d);
            }
            if d.next() < 0.34 * dense && !small {
                let tip = if d.next() < 0.35 { Tip::Rose } else { Tip::Leaves };
                let shoot = Shoot {
                    from: (d.range(-0.2, 0.2), d.range(-0.35, -0.1)),
                    dir: FRAC_PI_2 + d.range(-0.5, 0.5),
                    len: d.range(0.42, 0.62),
                    delay: 0.14,
                    tip,
                };
                b.grow(i, shoot, &mut d);
            }
            if first && !tight {
                let shoot = Shoot { from: (-0.2, d.range(-0.5, -0.15)), dir: PI + d.range(-0.6, 0.6), len: d.range(0.4, 0.6), delay: 0.1, tip: Tip::Curl };
                b.grow(i, shoot, &mut d);
            } else if d.next() < 0.5 * dense && !small {
                // An arch back to the letter before.
                let step = (l.mid - block.letters[i - 1].mid) as f32 / block.em;
                let (y0, y1) = (d.range(-0.5, -0.1), d.range(-0.5, -0.1));
                let bulge = if d.next() < 0.6 { -1.0 } else { 1.0 } * d.range(0.35, 0.6);
                let path = (0..=POINTS)
                    .map(|k| {
                        let u = k as f32 / POINTS as f32;
                        (-step * u, y0 + (y1 - y0) * u + bulge * (u * PI).sin())
                    })
                    .collect();
                b.stem(i, path, 0.08, 0.45, &mut d);
            }
            if last && clear {
                for k in 0..1 + (d.next() < 0.5 * dense) as usize {
                    let shoot = Shoot {
                        from: (d.range(-0.1, 0.25), root(d.range(-0.5, -0.1))),
                        dir: -FRAC_PI_2 + 0.75 + k as f32 * 0.9 + d.range(-0.2, 0.2),
                        len: d.range(0.42, 0.72),
                        delay: 0.16 + k as f32 * 0.09,
                        tip: if k == 0 { Tip::Rose } else { Tip::Leaves },
                    };
                    b.grow(i, shoot, &mut d);
                }
            }
            if b.signs.is_some() && !last || tight {
                continue;
            }
            let path = curl(vine((0.18, d.range(-0.45, -0.1)), d.range(-0.7, 0.7), d.range(0.45, 0.7), &mut d), d.sign() * 0.10);
            b.stem(i, path, 0.02, 0.32, &mut d);
            let feeler = b.stems.last_mut().unwrap();
            feeler.tendril = true;
            feeler.thorns.clear();
        }
        b
    }

    fn stem(&mut self, letter: usize, path: Vec<P>, delay: f32, secs: f32, d: &mut Dice) {
        // Weave: over the type for one or two stretches, under it for the rest.
        let a = d.range(0.0, 0.5);
        let c = d.range(0.65, 0.9);
        let over = if self.small { [(1.0, 1.0); 2] } else { [(a, a + d.range(0.08, 0.18)), (c, if d.next() < 0.4 { 1.0 } else { c })] };
        let thorns = (0..(d.next() * 3.4) as usize).map(|_| (d.range(0.15, 0.85), d.sign())).collect();
        self.stems.push(Stem { letter, path, delay, secs, over, thorns, tendril: false });
    }

    fn in_other_row(&self, at: P) -> bool {
        let (up, down) = self.signs.unwrap_or_default();
        self.rows.iter().any(|b| b.abs() > 0.1 && (b - 0.72 - up..b + down + 0.10).contains(&at.1))
    }

    /// Whether something of radius `r` here would touch a letter with signs.
    fn hides(&self, at: P, r: f32) -> bool {
        self.signs.is_some_and(|(up, down)| self.rows.iter().any(|b| at.1 + r > b - 0.62 - up && at.1 - r < b + down))
    }

    fn covers(&self, at: P) -> bool {
        self.small || self.rows.iter().any(|b| (b - 0.74..b + 0.12).contains(&at.1))
    }

    fn grow(&mut self, letter: usize, s: Shoot, d: &mut Dice) {
        let mut path = vine(s.from, s.dir, s.len, d);
        if s.tip == Tip::Curl {
            let r = d.sign() * d.range(0.07, 0.12);
            path = curl(path, r);
        }
        // Stop short of the row above.
        if self.signs.is_some() {
            let free = path.iter().take_while(|p| !self.in_other_row(**p)).count();
            if free < 3 {
                return;
            }
            path.truncate(free);
        }
        let secs = 0.18 + s.len * 0.5;
        let along = |path: &[P], u: f32| {
            let k = ((u * (path.len() - 1) as f32) as usize).clamp(1, path.len() - 1);
            (path[k], (path[k].1 - path[k - 1].1).atan2(path[k].0 - path[k - 1].0))
        };
        let mut side = d.sign();
        for _ in 0..(d.next() * 2.6) as usize {
            let u = d.range(0.3, 0.8);
            let (at, a) = along(&path, u);
            side = -side;
            if self.hides(at, 0.15) {
                continue;
            }
            self.leaves.push(Leaf { letter, at, angle: a + side * d.range(0.6, 1.1), len: d.range(0.17, 0.30), delay: s.delay + secs * u, over: d.next() < 0.4 && !self.covers(at) });
        }
        let (at, a) = along(&path, 1.0);
        let delay = s.delay + secs * 0.75;
        // Roses that would cover type go behind it.
        let covers = self.covers(at);
        match s.tip {
            Tip::Rose | Tip::Leaves if self.hides(at, 0.12) => {}
            Tip::Rose => {
                let mut r = d.range(0.17, 0.27) * if self.small { 1.25 } else { 1.0 };
                while self.hides(at, r) {
                    r *= 0.9;
                }
                self.roses.push(Rose { letter, at, r, turn: d.range(0.0, TAU), delay, over: !covers });
            }
            Tip::Leaves => {
                for k in [-1.0, 1.0] {
                    self.leaves.push(Leaf { letter, at, angle: a + k * d.range(0.3, 0.6), len: d.range(0.20, 0.32), delay: delay + 0.04, over: !covers });
                }
            }
            Tip::Curl => {}
        }
        self.stem(letter, path, s.delay, secs, d);
    }

    /// Draw the part that lies under the type, or the part over it.
    pub fn draw(&self, p: &mut Plate, block: &Block, g: &Growth, over: bool) {
        let em = block.em;
        if g.alpha <= 0.01 || g.life <= 0.0 || block.letters.is_empty() {
            return;
        }
        let age = |i: usize| (g.pos - block.letters[i].start) as f32;
        // Everything leans with the breeze, more so further from the letter, and
        // young shoots whip about before they settle.
        let place = |i: usize, (x, y): P, age: f32| -> P {
            let l = &block.letters[i];
            let up = -y;
            let whip = 0.08 * (-age * 3.4).exp() * (age * 11.0).sin() * if i.is_multiple_of(2) { 1.0 } else { -1.0 };
            let breeze = 0.022 * (g.t * 1.3 + l.mid as f32 * 0.02 + up).sin() + 0.055 * g.gust;
            (g.ox + l.mid as f32 + (x + up * (whip + breeze)) * em, g.oy + l.base as f32 + (y + up.max(0.0) * whip * 0.4) * em)
        };
        let width = (em * 0.036).max(1.15);
        for s in &self.stems {
            let a = age(s.letter);
            let mut grown = out(((a - s.delay) / s.secs).clamp(0.0, 1.0)) * g.life;
            if s.tendril && let Some(next) = block.letters.get(s.letter + 1) {
                grown *= 1.0 - 0.94 * out(((g.pos - next.start) as f32 / 0.16).clamp(0.0, 1.0));
                if grown < 0.08 {
                    continue;
                }
            }
            if grown <= 0.01 {
                continue;
            }
            let n = s.path.len() - 1;
            let at = |u: f32| {
                let k = (u * n as f32).min(n as f32 - 0.001);
                let (i, f) = (k as usize, k.fract());
                let (a, b) = (s.path[i], s.path[i + 1]);
                (a.0 + (b.0 - a.0) * f, a.1 + (b.1 - a.1) * f)
            };
            let tone = if s.tendril { 0.60 } else { 0.74 };
            for (u0, u1) in spans(&s.over, over) {
                let u1 = u1.min(grown);
                if u1 <= u0 {
                    continue;
                }
                let steps = (((u1 - u0) * n as f32).ceil() as usize).max(1);
                let pts: Vec<P> = (0..=steps).map(|k| place(s.letter, at(u0 + (u1 - u0) * k as f32 / steps as f32), a)).collect();
                // The dark edge is what separates a vine from the type it crosses.
                for (w, v, k) in [(width + 1.6, NIGHT, if over { 0.6 } else { 0.4 }), (width, tone, 1.0)] {
                    for q in pts.windows(2) {
                        p.line(q[0], q[1], w, v, k * g.alpha);
                    }
                }
            }
            for &(u, side) in s.thorns.iter().filter(|(u, _)| *u < grown && spans(&s.over, over).any(|(a, b)| (a..b).contains(u))) {
                let (q, r) = (place(s.letter, at(u), a), place(s.letter, at((u + 0.05).min(1.0)), a));
                let dir = (r.1 - q.1).atan2(r.0 - q.0) + side * 2.0;
                let len = em * 0.085;
                p.line(q, (q.0 + dir.cos() * len, q.1 + dir.sin() * len), width * 0.85, tone, g.alpha);
            }
        }
        for l in self.leaves.iter().filter(|l| l.over == over) {
            let a = age(l.letter);
            let open = spring(a - l.delay, 7.0, 15.0) * g.life;
            if open > 0.05 {
                leaf(p, place(l.letter, l.at, a), l.angle + 0.10 * g.gust, l.len * em * open, g.alpha);
            }
        }
        for r in self.roses.iter().filter(|r| r.over == over) {
            let a = age(r.letter);
            if a > r.delay {
                let size = r.r * em * g.life * (1.0 + 0.10 * g.gust);
                rose(p, place(r.letter, r.at, a), size, r.turn + 0.12 * g.gust, a - r.delay, g.alpha);
            }
        }
    }

    /// Where the roses that have opened are, for petals to fall from.
    pub fn blooms<'a>(&'a self, block: &'a Block, pos: f64) -> impl Iterator<Item = P> + 'a {
        self.roses.iter().filter(move |r| pos - block.letters[r.letter].start > r.delay as f64 + 0.2).map(|r| {
            let l = &block.letters[r.letter];
            (l.mid as f32 + r.at.0 * block.em, l.base as f32 + r.at.1 * block.em)
        })
    }
}

/// The stretches over the type, or the gaps between them.
fn spans(over: &[(f32, f32); 2], front: bool) -> impl Iterator<Item = P> {
    let [(a, b), (c, d)] = *over;
    let b = b.min(c);
    if front { [(a, b), (c, d), (1.0, 1.0)] } else { [(0.0, a), (b, c), (d, 1.0)] }.into_iter()
}

/// A wandering line.
fn vine(from: P, dir: f32, len: f32, d: &mut Dice) -> Vec<P> {
    let (amp, waves, phase, bend) = (d.range(0.35, 0.95), d.range(1.0, 2.4), d.range(0.0, TAU), d.range(-0.6, 0.6));
    let (mut x, mut y) = from;
    let mut out = vec![from];
    for k in 1..=POINTS {
        let u = k as f32 / POINTS as f32;
        let a = dir + bend * u + amp * (u * PI * waves + phase).sin() * (u * 3.0).min(1.0);
        x += a.cos() * len / POINTS as f32;
        y += a.sin() * len / POINTS as f32;
        out.push((x, y));
    }
    out
}

/// Wind the end of a path into a spiral. The sign of `r` picks the side.
fn curl(mut path: Vec<P>, r: f32) -> Vec<P> {
    let (e, b) = (path[path.len() - 1], path[path.len() - 2]);
    let a = (e.1 - b.1).atan2(e.0 - b.0);
    let c = (e.0 - a.sin() * r, e.1 + a.cos() * r);
    let start = (e.1 - c.1).atan2(e.0 - c.0);
    for k in 1..=10 {
        let u = k as f32 / 10.0;
        let t = start + r.signum() * u * PI * 1.7;
        let q = r.abs() * (1.0 - 0.55 * u);
        path.push((c.0 + t.cos() * q, c.1 + t.sin() * q));
    }
    path
}

fn leaf(p: &mut Plate, at: P, angle: f32, len: f32, alpha: f32) {
    if len < 1.0 {
        return;
    }
    let (sin, cos) = angle.sin_cos();
    let r = len + 2.0;
    p.map_rect((at.0 - r, at.1 - r), (at.0 + r, at.1 + r), |x, y, old| {
        let (dx, dy) = (x as f32 + 0.5 - at.0, y as f32 + 0.5 - at.1);
        let (u, v) = ((dx * cos + dy * sin) / len, -dx * sin + dy * cos);
        let half = if (0.0..1.0).contains(&u) { len * 0.24 * (PI * u.powf(0.8)).sin() } else { 0.0 };
        let d = v.abs() - half;
        let edge = if (-0.1..1.1).contains(&u) { smoothstep(1.5, 0.4, d) } else { 0.0 };
        let old = old + (NIGHT - old) * edge * 0.7 * alpha;
        // Lit on one side of the vein.
        let tone = if v < 0.0 { 0.66 } else { 0.42 };
        old + (tone - old) * (0.5 - d).clamp(0.0, 1.0) * if half > 0.0 { alpha } else { 0.0 }
    });
}

/// A rose seen from above, `age` seconds into opening: the outer petals swing
/// out one after another, then the heart winds itself up.
fn rose(p: &mut Plate, at: P, r: f32, turn: f32, age: f32, alpha: f32) {
    if r < 1.0 {
        return;
    }
    const PETALS: f32 = 5.0;
    let heart = out((age * 2.6).clamp(0.0, 1.0));
    let reach = r * 1.25 + 2.0;
    p.map_rect((at.0 - reach, at.1 - reach), (at.0 + reach, at.1 + reach), |x, y, old| {
        let (dx, dy) = (x as f32 + 0.5 - at.0, (y as f32 + 0.5 - at.1) * 1.08);
        let d = dx.hypot(dy);
        let th = (dy.atan2(dx) + turn).rem_euclid(TAU);
        let petal = (th / TAU * PETALS).floor();
        let open = spring(age - petal * 0.06, 8.0, 14.0).max(0.0);
        let scallop = 0.80 + 0.20 * (th * PETALS * 0.5).sin().abs();
        let edge = r * scallop * open;
        let rim = smoothstep(edge + 1.8, edge + 0.5, d) * open.min(1.0);
        let old = old + (NIGHT - old) * rim * 0.85 * alpha;
        let body = (edge + 0.5 - d).clamp(0.0, 1.0);
        if body <= 0.0 {
            return old;
        }
        // Folds spiral in to the middle; between them petals catch the light.
        let turns = if r < 6.0 { 1.3 } else { 2.0 };
        let wind = (d / r * turns - th / TAU + 0.15).rem_euclid(1.0);
        let fold = (wind.min(1.0 - wind)) * r / turns;
        let ink = smoothstep(1.1, 0.3, fold) * smoothstep(1.0, 0.72, d / r) * heart;
        let light = 0.98 - 0.26 * (d / r) + 0.10 * (-dx - dy) / r;
        let v = light * (1.0 - 0.82 * ink);
        old + (v.clamp(0.0, 1.0) - old) * body * alpha
    });
}

fn out(t: f32) -> f32 {
    1.0 - (1.0 - t).powi(3)
}

/// Rises to 1 with a wobble.
fn spring(t: f32, damp: f32, rate: f32) -> f32 {
    if t <= 0.0 { 0.0 } else { 1.0 - (-t * damp).exp() * (t * rate).cos() }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn spans_cover_the_whole_stem_once() {
        for over in [[(0.1, 0.3), (0.7, 1.0)], [(0.5, 0.8), (0.6, 0.6)]] {
            let total: f32 = [true, false].into_iter().flat_map(|f| spans(&over, f)).map(|(a, b)| (b - a).max(0.0)).sum();
            assert!((total - 1.0).abs() < 1e-5, "{over:?}: {total}");
        }
    }

    fn block(text: &str) -> Block {
        use crate::{lyrics::{Line, fill_words}, styles::{shape::Type, type_setter::Limits}};
        let font = Type::new(include_bytes!("../../assets/fonts/CourierPrime-Bold.ttf"), include_bytes!("../../assets/fonts/VesperLibre-Heavy.ttf"));
        let mut l = vec![Line { start: 10.0, end: 14.0, text: text.into(), words: vec![] }];
        fill_words(&mut l);
        Block::set(&font, &l[0], &Limits { width: 200.0, height: 100.0, max: 40.0, min: 15.0, lead: 1.1, right: false })
    }

    #[test]
    fn hindi_signs_stay_uncovered() {
        let block = block("ये हसीं रातें, दिल है जवाँ, तुम हो कहाँ");
        let (up, down) = block.signs.expect("drawn, with signs");
        for seed in 0..40 {
            let briar = Briar::plant(&block, seed);
            let mut p = Plate::default();
            p.resize(130, 40);
            let g = Growth { ox: 30.0, oy: 40.0, pos: 20.0, t: 0.0, gust: 0.0, life: 1.0, alpha: 1.0 };
            briar.draw(&mut p, &block, &g, true);
            assert!(p.v.iter().all(|v| *v == 0.0), "something lies over the type");
            for r in &briar.roses {
                let y = block.letters[r.letter].base as f32 + r.at.1 * block.em;
                let reach = r.r * block.em;
                for l in &block.letters {
                    let (top, end) = (l.base as f32 - (0.62 + up) * block.em, l.base as f32 + down * block.em);
                    assert!(y + reach <= top + 0.5 || y - reach >= end - 0.5, "a rose touches {}", l.sym);
                }
            }
        }
    }

    #[test]
    fn nothing_grows_before_its_letter_is_sung() {
        let block = block("Sound and light");
        let briar = Briar::plant(&block, 5);
        let ink = |pos: f64, life: f32| {
            let mut p = Plate::default();
            p.resize(130, 40);
            let g = Growth { ox: 30.0, oy: 40.0, pos, t: 0.0, gust: 0.0, life, alpha: 1.0 };
            briar.draw(&mut p, &block, &g, false);
            briar.draw(&mut p, &block, &g, true);
            p.v.iter().sum::<f32>()
        };
        assert_eq!(ink(9.9, 1.0), 0.0);
        let (early, late) = (ink(11.0, 1.0), ink(16.0, 1.0));
        assert!(early > 5.0 && late > early * 1.5, "{early} {late}");
        assert!(ink(16.0, 0.2) < late * 0.6, "withers");
        assert_eq!(ink(16.0, 0.0), 0.0);
        assert!(briar.blooms(&block, 16.0).count() >= 3);
    }
}
