//! Finds a place for words where they cover nothing. A scene is drawn once in
//! small to see what its figures and objects take up; the words go into what is
//! left, somewhere else every time.

use super::{
    couple::{Eye, P},
    poster::{Extent, split},
};
use crate::renderer::hash2;
use std::ops::Range;

/// A view of a scene: the place in the middle of the window, and how close it is.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Shot {
    pub at: P,
    pub zoom: f32,
}

impl Shot {
    pub fn eye(&self, (w, h): P, mirror: bool) -> Eye {
        Eye { w, h, zoom: self.zoom, pan: (self.at.0, self.at.1 - 0.5), at: 0.5, mirror }
    }

    /// Between two views, `u` from 0 to 1.
    pub fn to(&self, o: &Self, u: f32) -> Self {
        let mix = |a: f32, b: f32| a + (b - a) * u;
        Self { at: (mix(self.at.0, o.at.0), mix(self.at.1, o.at.1)), zoom: self.zoom * (o.zoom / self.zoom).powf(u) }
    }
}

/// Which parts of a scene are taken, in scene units.
#[derive(Default, Clone)]
pub struct Taken {
    w: usize,
    h: usize,
    from: P,
    k: f32,
    /// Number of taken cells above and left of every corner.
    sum: Vec<u32>,
}

impl Taken {
    /// `cells` holds `w` cells a row; the first is at `from`, `k` of them make one
    /// scene unit.
    pub fn new(cells: &[bool], w: usize, from: P, k: f32) -> Self {
        let h = cells.len() / w.max(1);
        let mut sum = vec![0; (w + 1) * (h + 1)];
        for y in 0..h {
            let mut row = 0;
            for x in 0..w {
                row += cells[y * w + x] as u32;
                sum[(y + 1) * (w + 1) + x + 1] = sum[y * (w + 1) + x + 1] + row;
            }
        }
        Self { w, h, from, k, sum }
    }

    /// The same with more boxes taken.
    pub fn plus(&self, boxes: &[(P, P)]) -> Self {
        let at = |x: usize, y: usize| self.sum[y * (self.w + 1) + x];
        let cells: Vec<bool> = (0..self.w * self.h)
            .map(|i| {
                let (x, y) = (i % self.w, i / self.w);
                let p = (self.from.0 + (x as f32 + 0.5) / self.k, self.from.1 + (y as f32 + 0.5) / self.k);
                at(x + 1, y + 1) + at(x, y) > at(x, y + 1) + at(x + 1, y)
                    || boxes.iter().any(|(a, b)| (a.0.min(b.0)..a.0.max(b.0)).contains(&p.0) && (a.1.min(b.1)..a.1.max(b.1)).contains(&p.1))
            })
            .collect();
        Self::new(&cells, self.w, self.from, self.k)
    }

    /// Number of taken cells in a box.
    pub fn count(&self, a: P, b: P) -> u32 {
        if self.sum.is_empty() {
            return 0;
        }
        let clip = |v: f32, from: f32, n: usize| ((v - from) * self.k).clamp(0.0, n as f32);
        let (x0, x1) = (clip(a.0.min(b.0), self.from.0, self.w).floor() as usize, clip(a.0.max(b.0), self.from.0, self.w).ceil() as usize);
        let (y0, y1) = (clip(a.1.min(b.1), self.from.1, self.h).floor() as usize, clip(a.1.max(b.1), self.from.1, self.h).ceil() as usize);
        let at = |x: usize, y: usize| self.sum[y * (self.w + 1) + x];
        if x0 >= x1 || y0 >= y1 { 0 } else { at(x1, y1) + at(x0, y0) - at(x0, y1) - at(x1, y0) }
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Layout {
    /// The whole line in one place.
    Whole,
    /// Its words around the figures.
    Around,
    /// Small, with much empty space.
    Small,
}

/// What has to be placed, and how.
pub struct Ask<'a> {
    pub words: &'a [Extent],
    /// Space between words, in capitals.
    pub space: f32,
    pub layout: Layout,
    /// Height of a capital in pixels: wanted and smallest.
    pub cap: f32,
    pub min: f32,
    /// Space between rows in pixels.
    pub gap: f32,
    /// Largest turn in radians.
    pub tilt: f32,
    /// The window, and the lowest row of pixels for words.
    pub size: P,
    pub floor: f32,
    /// Middles of the last lines, newest first, as shares of the window.
    pub recent: &'a [P],
    pub dice: i32,
    /// How much a large size counts against a fresh place.
    pub big: f32,
}

/// Room for some of the words, in pixels.
#[derive(Clone, Debug)]
pub struct Room {
    pub words: Range<usize>,
    /// Free from here to there.
    pub a: P,
    pub b: P,
    /// Where the middle of the words should be.
    pub mid: P,
    /// Size of the block and height of its capitals.
    pub w: f32,
    pub h: f32,
    pub cap: f32,
    pub turn: f32,
}

pub struct Placed {
    /// Which of the views it is for.
    pub shot: usize,
    pub rooms: Vec<Room>,
}

/// Room around letters for outlines, shadows and bounces, in capitals.
pub const PAD: f32 = 0.30;
const COLS: usize = 48;
const ROWS: usize = 26;
/// Two places closer than this count as the same, in shares of the window.
pub const APART: f32 = 0.13;

/// A window seen through one view, as a grid of free and taken cells.
struct Grid {
    /// Taken cells above and left of every corner.
    sum: Vec<u32>,
    cell: P,
    from: P,
}

impl Grid {
    fn new(t: &Taken, eye: &Eye, a: &Ask) -> Self {
        let from = (a.size.0 * 0.025, a.size.1 * 0.035);
        let cell = ((a.size.0 - 2.0 * from.0) / COLS as f32, (a.floor - from.1) / ROWS as f32);
        let mut sum = vec![0; (COLS + 1) * (ROWS + 1)];
        for y in 0..ROWS {
            let mut row = 0;
            for x in 0..COLS {
                let p = (from.0 + x as f32 * cell.0, from.1 + y as f32 * cell.1);
                row += (t.count(eye.back(p.0, p.1), eye.back(p.0 + cell.0, p.1 + cell.1)) > 0) as u32;
                sum[(y + 1) * (COLS + 1) + x + 1] = sum[y * (COLS + 1) + x + 1] + row;
            }
        }
        Self { sum, cell, from }
    }

    fn free(&self, x0: usize, y0: usize, x1: usize, y1: usize) -> bool {
        let at = |x: usize, y: usize| self.sum[y * (COLS + 1) + x];
        at(x1, y1) + at(x0, y0) == at(x0, y1) + at(x1, y0)
    }

    fn corner(&self, x: usize, y: usize) -> P {
        (self.from.0 + x as f32 * self.cell.0, self.from.1 + y as f32 * self.cell.1)
    }
}

/// Random numbers that go on as long as they are asked for.
struct Dice(i32, i32);

impl Dice {
    fn roll(&mut self) -> f32 {
        self.1 += 1;
        hash2(self.0.wrapping_mul(31).wrapping_add(self.1), self.1 % 97 + 3)
    }
    fn pick(&mut self, n: usize) -> usize {
        ((self.roll() * n as f32) as usize).min(n.saturating_sub(1))
    }
}

/// Choose at random among the good places. `shots` are the possible views, each
/// with a bonus.
pub fn find(taken: &Taken, shots: &[(Eye, f32)], a: &Ask) -> Option<Placed> {
    if a.size.0 < 24.0 || a.floor < 12.0 || a.words.is_empty() {
        return None;
    }
    let grids: Vec<Grid> = shots.iter().map(|(e, _)| Grid::new(taken, e, a)).collect();
    let mut dice = Dice(a.dice, 0);
    let one = whole(&grids, shots, a, &mut dice);
    if a.layout == Layout::Around {
        let least = one.as_ref().map_or(a.min, |o| o.rooms[0].cap * 0.8).max(a.min);
        if let Some(p) = scattered(&grids, shots, a, least, &mut dice) {
            return Some(p);
        }
    }
    one
}

/// Penalty for a middle close to one of the last lines, bonus for one far away.
fn fresh(a: &Ask, mid: P) -> f32 {
    let at = (mid.0 / a.size.0, mid.1 / a.floor);
    let far = |r: &P| (at.0 - r.0).hypot((at.1 - r.1) * 0.8);
    // Where the last line stood is out of the question, the ones before nearly.
    let same: f32 = a.recent.iter().zip([4.0, 3.0, 2.0]).filter(|(r, _)| far(r) < APART * 1.35).map(|(_, k)| k).sum();
    a.recent.iter().map(far).fold(0.6, f32::min) - same
}

fn whole(grids: &[Grid], shots: &[(Eye, f32)], a: &Ask, dice: &mut Dice) -> Option<Placed> {
    // Widest row and height of the block for every number of rows.
    let wide: Vec<f32> = a.words.iter().map(|w| w.wide).collect();
    let sets: Vec<(f32, f32, f32)> = (1..=wide.len().min(4))
        .map(|n| {
            let rows = split(&wide, n);
            let row = |r: &Range<usize>| wide[r.clone()].iter().sum::<f32>() + a.space * (r.len() - 1) as f32;
            let tall = |r: &Range<usize>| 1.0 + a.words[r.clone()].iter().map(|w| w.up).fold(0.0, f32::max) + a.words[r.clone()].iter().map(|w| w.down).fold(0.0, f32::max);
            (rows.iter().map(row).fold(0.0, f32::max), rows.iter().map(tall).sum(), (n - 1) as f32 * a.gap)
        })
        .collect();
    let mut best: Option<(f32, Placed)> = None;
    for (s, g) in grids.iter().enumerate() {
        for y0 in 0..ROWS {
            for y1 in y0 + 1..=ROWS {
                let mut x0 = 0;
                while x0 < COLS {
                    if !g.free(x0, y0, x0 + 1, y1) {
                        x0 += 1;
                        continue;
                    }
                    let mut x1 = x0 + 1;
                    while x1 < COLS && g.free(x1, y0, x1 + 1, y1) {
                        x1 += 1;
                    }
                    let (p, q) = (g.corner(x0, y0), g.corner(x1, y1));
                    let (w, h) = (q.0 - p.0, q.1 - p.1);
                    x0 = x1;
                    for (n, (row, tall, gaps)) in sets.iter().enumerate() {
                        let cap = (w / (row + 2.0 * PAD)).min((h - gaps) / (tall + 2.0 * PAD)).min(a.cap);
                        if cap < a.min {
                            continue;
                        }
                        let (bw, bh) = (row * cap, tall * cap + gaps);
                        let pad = PAD * cap;
                        let slack = ((w - bw) * 0.5 - pad, (h - bh) * 0.5 - pad);
                        let lean = [-0.8, 0.0, 0.8][dice.pick(3)] * dice.roll().sqrt();
                        let mid = ((p.0 + q.0) * 0.5 + slack.0.max(0.0) * lean, (p.1 + q.1) * 0.5 + slack.1.max(0.0) * (dice.roll() - 0.5));
                        let fill = cap / a.cap;
                        let mut v = a.big * fill.powf(0.8) + 0.9 * fresh(a, mid) + shots[s].1 + 0.45 * dice.roll();
                        // Long thin lines are hard to read; so are towers.
                        v -= 0.25 * ((bw / a.size.0 - 0.72) * 4.0).clamp(0.0, 1.0) + if n == 3 { 0.1 } else { 0.0 };
                        if a.layout == Layout::Small {
                            v += 0.5 * (slack.0.min(slack.1) / (a.size.1 * 0.12)).clamp(0.0, 1.0);
                        }
                        if best.as_ref().is_none_or(|b| v > b.0) {
                            // Turn it if the corners stay inside.
                            let s1 = (a.tilt * (0.45 + 0.55 * dice.roll())).min(slack.1.max(0.0) * 1.2 / bw.max(1.0)).min(slack.0.max(0.0) * 1.2 / bh.max(1.0));
                            let turn = if s1 > 0.02 && dice.roll() < 0.6 { if dice.roll() < 0.6 { -s1 } else { s1 } } else { 0.0 };
                            best = Some((v, Placed { shot: s, rooms: vec![Room { words: 0..wide.len(), a: p, b: q, mid, w: bw, h: bh, cap, turn }] }));
                        }
                    }
                }
            }
        }
    }
    best.map(|b| b.1)
}

/// Words one by one, always readable from the top left to the bottom right.
fn scattered(grids: &[Grid], shots: &[(Eye, f32)], a: &Ask, least: f32, dice: &mut Dice) -> Option<Placed> {
    let wide: Vec<f32> = a.words.iter().map(|w| w.wide).collect();
    if wide.len() < 2 {
        return None;
    }
    let chunks = split(&wide, wide.len().min(4).min(if wide.len() > 5 { 4 } else { 3 }.max(2)));
    let size = |r: &Range<usize>| {
        let w = &a.words[r.clone()];
        let up = w.iter().map(|w| w.up).fold(0.0, f32::max);
        (wide[r.clone()].iter().sum::<f32>() + a.space * (r.len() - 1) as f32, 1.0 + up + w.iter().map(|w| w.down).fold(0.0, f32::max))
    };
    let mut cap = a.cap * 1.2;
    while cap >= least {
        let mut best: Option<(f32, Placed)> = None;
        for (s, g) in grids.iter().enumerate() {
            // Some words are louder than others.
            let caps: Vec<f32> = chunks.iter().map(|_| cap * [1.0, 0.82, 1.18][dice.pick(3)]).map(|c| c.max(a.min)).collect();
            let boxes: Vec<(usize, usize, P)> = chunks
                .iter()
                .zip(&caps)
                .map(|(r, c)| {
                    let (w, h) = size(r);
                    let (w, h) = ((w + 2.0 * PAD) * c, (h + 2.0 * PAD) * c);
                    ((w / g.cell.0).ceil() as usize, (h / g.cell.1).ceil() as usize, (w, h))
                })
                .collect();
            if boxes.iter().any(|b| b.0 > COLS || b.1 > ROWS) {
                continue;
            }
            let spots: Vec<Vec<(usize, usize)>> = boxes
                .iter()
                .map(|b| (0..=ROWS - b.1).flat_map(|y| (0..=COLS - b.0).map(move |x| (x, y))).filter(|(x, y)| g.free(*x, *y, x + b.0, y + b.1)).collect())
                .collect();
            if spots.iter().any(Vec::is_empty) {
                continue;
            }
            'tries: for _ in 0..70 {
                let mut at: Vec<(usize, usize)> = Vec::new();
                for (i, all) in spots.iter().enumerate() {
                    let after = |(x, y): &(usize, usize)| {
                        let Some(((px, py), b)) = at.last().map(|p| (*p, boxes[i - 1])) else { return true };
                        let below = *y + 1 >= py + b.1 && at.iter().zip(&boxes).all(|(q, b)| *y + 1 >= q.1 + b.1);
                        let beside = *x > px + b.0 && y.abs_diff(py) <= b.1 / 3 && at.iter().zip(&boxes).all(|(q, b)| q.1 + b.1 <= *y || q.0 + b.0 <= *x);
                        below || beside
                    };
                    let fits: Vec<(usize, usize)> = all.iter().copied().filter(after).collect();
                    // Prefer the upper ones, so there is room for the rest.
                    let left = (chunks.len() - i) as f32;
                    let Some(n) = fits.len().checked_sub(1) else { continue 'tries };
                    at.push(fits[(dice.roll().powf(1.0 + 0.5 * (left - 1.0)) * n as f32) as usize]);
                }
                let mids: Vec<P> = at.iter().zip(&boxes).map(|((x, y), b)| { let c = g.corner(*x, *y); (c.0 + b.2.0 * 0.5, c.1 + b.2.1 * 0.5) }).collect();
                let (lo, hi) = mids.iter().fold((f32::MAX, f32::MIN), |s, m| (s.0.min(m.0), s.1.max(m.0)));
                let middle = mids.iter().fold((0.0, 0.0), |s, m| (s.0 + m.0 / mids.len() as f32, s.1 + m.1 / mids.len() as f32));
                // Both sides of the figure, but not a leap for the eye.
                let leap = mids.windows(2).map(|w| ((w[0].0 - w[1].0) / a.size.0).hypot((w[0].1 - w[1].1) / a.size.1)).fold(0.0, f32::max);
                let v = ((hi - lo) / a.size.0).min(0.5) * 1.6 - (leap - 0.6).max(0.0) * 1.5 + 0.8 * fresh(a, middle) + shots[s].1 + 0.3 * dice.roll();
                if v > -1.0 && best.as_ref().is_none_or(|b| v > b.0) {
                    let rooms = chunks.iter().zip(&at).zip(boxes.iter().zip(&caps)).zip(&mids).map(|(((r, (x, y)), (b, c)), mid)| {
                        let p = g.corner(*x, *y);
                        let (w, h) = size(r);
                        Room { words: r.clone(), a: p, b: (p.0 + b.2.0, p.1 + b.2.1), mid: *mid, w: w * c, h: h * c, cap: *c, turn: 0.0 }
                    });
                    best = Some((v, Placed { shot: s, rooms: rooms.collect() }));
                }
            }
        }
        if let Some(b) = best {
            return Some(b.1);
        }
        cap *= 0.86;
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A figure in the middle of a scene.
    fn figure() -> Taken {
        let (w, h) = (100, 50);
        let cells: Vec<bool> = (0..w * h).map(|i| (42..58).contains(&(i % w)) && i / w > 12).collect();
        Taken::new(&cells, w, (-1.0, 0.0), 50.0)
    }

    fn ask<'a>(words: &'a [Extent], layout: Layout, recent: &'a [P], dice: i32) -> Ask<'a> {
        Ask { words, space: 0.3, layout, cap: 40.0, min: 8.0, gap: 6.0, tilt: 0.1, size: (400.0, 200.0), floor: 180.0, recent, dice, big: 3.0 }
    }

    #[test]
    fn words_never_touch_what_is_taken() {
        let t = figure();
        let eye = Shot { at: (0.0, 0.5), zoom: 1.0 }.eye((400.0, 200.0), false);
        let words = [3.0, 2.0, 4.0, 1.5, 3.0].map(|wide| Extent { wide, up: 0.0, down: 0.1 });
        for layout in [Layout::Whole, Layout::Around, Layout::Small] {
            for dice in 0..30 {
                let p = find(&t, &[(eye, 0.0)], &ask(&words, layout, &[], dice)).unwrap();
                assert_eq!(p.rooms.iter().map(|r| r.words.len()).sum::<usize>(), 5);
                for r in &p.rooms {
                    assert_eq!(t.count(eye.back(r.a.0, r.a.1), eye.back(r.b.0, r.b.1)), 0, "{r:?}");
                    assert!(r.a.0 >= 0.0 && r.b.0 <= 400.5 && r.b.1 <= 180.5);
                }
            }
        }
    }

    #[test]
    fn neighbours_stand_elsewhere_and_words_read_downwards() {
        let t = figure();
        let eye = Shot { at: (0.0, 0.5), zoom: 1.0 }.eye((400.0, 200.0), false);
        let words = [3.0, 2.0, 4.0].map(|wide| Extent { wide, up: 0.0, down: 0.0 });
        let mut recent: Vec<P> = Vec::new();
        for dice in 0..60 {
            let p = find(&t, &[(eye, 0.0)], &ask(&words, Layout::Whole, &recent[..recent.len().min(3)], dice)).unwrap();
            let at = (p.rooms[0].mid.0 / 400.0, p.rooms[0].mid.1 / 180.0);
            assert!(recent.iter().take(3).all(|r| (at.0 - r.0).hypot(at.1 - r.1) > APART), "{at:?} after {recent:?}");
            recent.insert(0, at);
            let p = find(&t, &[(eye, 0.0)], &ask(&words, Layout::Around, &[], dice)).unwrap();
            assert!(p.rooms.windows(2).all(|w| w[1].mid.1 > w[0].mid.1 || w[1].a.0 >= w[0].b.0 - 1.0), "{:?}", p.rooms);
        }
    }
}
