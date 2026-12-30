//! A two-ink print: paper white and one spot colour on black.
//!
//! Two plates share one picture. `v` is brightness, `k` is how much of it is
//! printed in the spot colour. Both are fitted to block glyphs together.

use super::plate::{GLYPHS, Place, Plate, Sprite};
use crate::renderer::{ColorMode, Rgb, TextLayer, mix};
use ratatui::{
    buffer::Buffer,
    style::{Color, Modifier},
};
use rayon::prelude::*;

/// Brightness, and the share of spot colour in it.
pub type Tone = (f32, f32);
pub const PAPER: Tone = (0.97, 0.0);
pub const INK: Tone = (0.97, 1.0);
pub const BLACK: Tone = (0.02, 0.0);

type Point = (f32, f32);

#[derive(Default)]
pub struct Duo {
    pub v: Plate,
    pub k: Plate,
    old: [Vec<f32>; 2],
}

/// A pressure front that pushes the picture outwards as it passes.
#[derive(Clone, Copy)]
pub struct Front {
    pub x: f32,
    pub y: f32,
    pub r: f32,
    pub width: f32,
    /// Displacement in pixels.
    pub push: f32,
}

impl Duo {
    pub fn resize(&mut self, cols: usize, rows: usize) {
        self.v.resize(cols, rows);
        self.k.resize(cols, rows);
    }

    /// Set every pixel to `f(x, y)`.
    pub fn paint(&mut self, f: impl Fn(f32, f32) -> Tone + Sync) {
        let w = self.v.w;
        if w == 0 {
            return;
        }
        self.v.v.par_chunks_mut(w).zip(self.k.v.par_chunks_mut(w)).enumerate().for_each(|(y, (v, k))| {
            for (x, (v, k)) in v.iter_mut().zip(k).enumerate() {
                (*v, *k) = f(x as f32 + 0.5, y as f32 + 0.5);
            }
        });
    }

    /// Paint inside a box; `f` gives the tone and its opacity.
    pub fn patch(&mut self, a: Point, b: Point, f: impl Fn(f32, f32) -> (Tone, f32) + Sync) {
        let g = |x: usize, y: usize| f(x as f32 + 0.5, y as f32 + 0.5);
        self.v.map_rect(a, b, |x, y, old| {
            let (t, alpha) = g(x, y);
            old + (t.0 - old) * alpha
        });
        self.k.map_rect(a, b, |x, y, old| {
            let (t, alpha) = g(x, y);
            old + (t.1 - old) * alpha
        });
    }

    pub fn line(&mut self, a: Point, b: Point, width: f32, t: Tone, alpha: f32) {
        self.v.line(a, b, width, t.0, alpha);
        self.k.line(a, b, width, t.1, alpha);
    }

    pub fn disc(&mut self, x: f32, y: f32, r: f32, t: Tone, alpha: f32) {
        self.line((x, y), (x + 0.01, y), r * 2.0, t, alpha);
    }

    pub fn ring(&mut self, x: f32, y: f32, r: f32, width: f32, t: Tone, alpha: f32) {
        self.v.ring(x, y, r, width, t.0, alpha);
        self.k.ring(x, y, r, width, t.1, alpha);
    }

    pub fn rect(&mut self, a: Point, b: Point, t: Tone, alpha: f32) {
        self.patch(a, b, |_, _| (t, alpha));
    }

    /// Filled triangle with smooth edges, in either winding.
    pub fn tri(&mut self, p: [Point; 3], t: Tone, alpha: f32) {
        let area = (p[1].0 - p[0].0) * (p[2].1 - p[0].1) - (p[2].0 - p[0].0) * (p[1].1 - p[0].1);
        if area.abs() < 0.5 {
            return;
        }
        let edges: [(Point, Point); 3] = std::array::from_fn(|i| {
            let (a, b) = (p[i], p[(i + 1) % 3]);
            let len = (b.0 - a.0).hypot(b.1 - a.1).max(1e-3) * area.signum();
            (a, ((a.1 - b.1) / len, (b.0 - a.0) / len))
        });
        let lo = (p[0].0.min(p[1].0).min(p[2].0), p[0].1.min(p[1].1).min(p[2].1));
        let hi = (p[0].0.max(p[1].0).max(p[2].0), p[0].1.max(p[1].1).max(p[2].1));
        self.patch(lo, hi, |x, y| {
            let d = edges.iter().map(|(a, n)| (x - a.0) * n.0 + (y - a.1) * n.1).fold(f32::MAX, f32::min);
            (t, (d + 0.5).clamp(0.0, 1.0) * alpha)
        });
    }

    /// Paste a cut-out in one ink. `tone` turns its brightness into the value drawn.
    pub fn sprite(&mut self, s: &Sprite, p: Place, alpha: f32, ink: f32, tone: impl Fn(f32) -> f32 + Sync) {
        self.v.sprite(s, p, alpha, tone);
        self.k.sprite(s, p, alpha, |_| ink);
    }

    /// Paste a cut-out whose second picture says where the spot colour goes.
    pub fn sprite_two(&mut self, s: &Sprite, ink: &Sprite, p: Place, alpha: f32, tone: impl Fn(f32) -> f32 + Sync) {
        self.v.sprite(s, p, alpha, tone);
        self.k.sprite(ink, p, alpha, |v| v);
    }

    pub fn slip(&mut self, y0: usize, y1: usize, by: i32) {
        self.v.slip(y0, y1, by);
        // The inks separate where the paper tears.
        self.k.slip(y0, y1, by + 2 * by.signum());
    }

    /// Pressure fronts drag the picture along, the spot colour further than the
    /// rest, so the print comes apart where they pass.
    pub fn bend(&mut self, fronts: &[Front]) {
        let (w, h) = (self.v.w, self.v.h);
        if fronts.is_empty() || w == 0 || h == 0 {
            return;
        }
        let [ov, ok] = &mut self.old;
        ov.clone_from(&self.v.v);
        ok.clone_from(&self.k.v);
        let (ov, ok) = (&*ov, &*ok);
        self.v.v.par_chunks_mut(w).zip(self.k.v.par_chunks_mut(w)).enumerate().for_each(|(y, (v, k))| {
            for (x, (v, k)) in v.iter_mut().zip(k).enumerate() {
                let (mut dx, mut dy) = (0.0, 0.0);
                for f in fronts {
                    let (px, py) = (x as f32 + 0.5 - f.x, y as f32 + 0.5 - f.y);
                    let d = px.hypot(py).max(1.0);
                    let q = (d - f.r) / f.width;
                    if q.abs() < 1.0 {
                        let s = f.push * (1.0 - q * q).powi(2) / d;
                        (dx, dy) = (dx + px * s, dy + py * s);
                    }
                }
                if dx != 0.0 || dy != 0.0 {
                    let at = |k: f32| {
                        let sx = (x as f32 + 0.5 - dx * k).clamp(0.0, w as f32 - 1.0) as usize;
                        let sy = (y as f32 + 0.5 - dy * k).clamp(0.0, h as f32 - 1.0) as usize;
                        sy * w + sx
                    };
                    (*v, *k) = (ov[at(1.0)], ok[at(1.7)]);
                }
            }
        });
    }
}

/// Steps per ink in the colour table.
const STEPS: usize = 40;

/// Paper and ink amounts of the two areas of a glyph, in steps.
#[derive(Clone, Copy, PartialEq, Debug)]
struct Shown {
    glyph: u8,
    fg: [u8; 2],
    bg: [u8; 2],
}

type Samples = [[f32; 2]; 8];

fn level(c: [u8; 2]) -> [f32; 2] {
    c.map(|v| v as f32 / (STEPS - 1) as f32)
}

fn snap(c: [f32; 2]) -> [u8; 2] {
    c.map(|v| (v.clamp(0.0, 1.0) * (STEPS - 1) as f32).round() as u8)
}

fn error(s: &Samples, c: Shown) -> f32 {
    let mask = GLYPHS[c.glyph as usize].1;
    let (fg, bg) = (level(c.fg), level(c.bg));
    let mut sum = 0.0;
    for (i, p) in s.iter().enumerate() {
        let q = if mask >> i & 1 == 1 { fg } else { bg };
        sum += (p[0] - q[0]).powi(2) + (p[1] - q[1]).powi(2);
    }
    sum / 8.0
}

fn fit(s: &Samples) -> Shown {
    let sum = |mask: u8| (0..8).filter(|i| mask >> i & 1 == 1).fold([0.0; 2], |t, i| [t[0] + s[i][0], t[1] + s[i][1]]);
    let total = sum(0xFF);
    let mean = total.map(|v| v / 8.0);
    let spread: f32 = s.iter().map(|p| (p[0] - mean[0]).abs().max((p[1] - mean[1]).abs())).fold(0.0, f32::max);
    if spread < 0.012 {
        return Shown { glyph: 0, fg: snap(mean), bg: snap(mean) };
    }
    let sq = |p: [f32; 2]| p[0] * p[0] + p[1] * p[1];
    let mut best = (f32::MIN, Shown { glyph: 0, fg: [0; 2], bg: [0; 2] });
    for (g, (_, mask)) in GLYPHS.iter().enumerate() {
        let n = mask.count_ones() as f32;
        let on = sum(*mask);
        let off = [total[0] - on[0], total[1] - on[1]];
        let score = sq(on) / n + sq(off) / (8.0 - n);
        if score > best.0 + 1e-6 {
            best = (score, Shown { glyph: g as u8, fg: snap(on.map(|v| v / n)), bg: snap(off.map(|v| v / (8.0 - n))) });
        }
    }
    best.1
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Inks {
    pub black: Rgb,
    pub paper: Rgb,
    pub spot: Rgb,
}

impl Inks {
    pub fn at(&self, c: [f32; 2]) -> Rgb {
        std::array::from_fn(|i| {
            let b = self.black[i];
            (b + (self.paper[i] - b) * c[0] + (self.spot[i] - b) * c[1]).clamp(0.0, 1.0)
        })
    }
}

/// Like `PlateWriter`, for two inks.
#[derive(Default)]
pub struct DuoWriter {
    shown: Vec<Option<Shown>>,
    size: (usize, usize),
}

impl DuoWriter {
    pub fn write(&mut self, p: &Duo, text: &TextLayer, inks: &Inks, mode: ColorMode, tolerance: u8, buf: &mut Buffer) {
        let (cols, rows, w) = (p.v.cols, p.v.rows, p.v.w);
        if self.size != (cols, rows) {
            self.size = (cols, rows);
            self.shown = vec![None; cols * rows];
        }
        if cols == 0 {
            return;
        }
        let tol = (tolerance as f32 * 2.2 / 255.0).powi(2);
        self.shown.par_chunks_mut(cols).enumerate().for_each(|(y, row)| {
            for (x, old) in row.iter_mut().enumerate() {
                let s: Samples = std::array::from_fn(|i| {
                    let at = (y * 4 + i / 2) * w + x * 2 + i % 2;
                    let (v, k) = (p.v.v[at].clamp(0.0, 1.0), p.k.v[at].clamp(0.0, 1.0));
                    [v * (1.0 - k), v * k]
                });
                let new = fit(&s);
                if old.is_none_or(|o| error(&s, o) > error(&s, new) + tol) {
                    *old = Some(new);
                }
            }
        });
        let table: Vec<Color> =
            (0..STEPS * STEPS).map(|i| mode.shade(inks.at(level([(i % STEPS) as u8, (i / STEPS) as u8])))).collect();
        let shade = |c: [u8; 2]| table[c[1] as usize * STEPS + c[0] as usize];
        let area = buf.area;
        for y in 0..rows.min(area.height as usize) {
            for x in 0..cols.min(area.width as usize) {
                let s = self.shown[y * cols + x].unwrap();
                let cell = &mut buf[(area.x + x as u16, area.y + y as u16)];
                if let Some(t) = text.get(x, y) {
                    let n = GLYPHS[s.glyph as usize].1.count_ones() as f32 / 8.0;
                    let (fg, bg) = (level(s.fg), level(s.bg));
                    let back = snap(std::array::from_fn(|i| fg[i] * n + bg[i] * (1.0 - n)));
                    cell.bg = shade(back);
                    cell.fg = mode.shade(mix(inks.at(level(back)), t.fg, t.alpha.min(1.0)));
                    cell.set_symbol(if t.tail { " " } else { &t.sym });
                    cell.modifier = if t.bold { Modifier::BOLD } else { Modifier::empty() };
                } else {
                    (cell.fg, cell.bg) = (shade(s.fg), shade(s.bg));
                    // The writer sends "▀" with equal colours as a plain space.
                    cell.set_symbol(if s.fg == s.bg { "▀" } else { GLYPHS[s.glyph as usize].0 });
                    cell.modifier = Modifier::empty();
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const INKS: Inks = Inks { black: [0.0; 3], paper: [1.0; 3], spot: [1.0, 0.0, 0.5] };

    fn show(p: &Duo) -> Buffer {
        let mut b = Buffer::empty(ratatui::layout::Rect::new(0, 0, p.v.cols as u16, p.v.rows as u16));
        let mut t = TextLayer::default();
        t.reset(p.v.cols, p.v.rows);
        DuoWriter::default().write(p, &t, &INKS, ColorMode::TrueColor, 3, &mut b);
        b
    }

    #[test]
    fn both_inks_reach_the_screen_pure() {
        let mut p = Duo::default();
        p.resize(8, 4);
        p.paint(|x, _| if x < 8.0 { (1.0, 1.0) } else { (1.0, 0.0) });
        let b = show(&p);
        assert_eq!(b[(0, 0)].fg, Color::Rgb(255, 0, 128));
        assert_eq!(b[(7, 0)].fg, Color::Rgb(255, 255, 255));
        // Equally bright inks side by side in one cell still get an edge.
        p.paint(|x, _| (1.0, if x < 9.0 { 1.0 } else { 0.0 }));
        assert_eq!(show(&p)[(4, 1)].symbol(), "▌");
    }

    #[test]
    fn triangles_fill_in_either_winding() {
        for order in [[0, 1, 2], [2, 1, 0]] {
            let p = [(2.0, 2.0), (30.0, 2.0), (2.0, 30.0)];
            let mut d = Duo::default();
            d.resize(20, 10);
            d.tri(order.map(|i| p[i]), INK, 1.0);
            assert!(d.v.v[8 * 40 + 8] > 0.9 && d.k.v[8 * 40 + 8] > 0.9);
            assert_eq!(d.v.v[28 * 40 + 28], 0.0);
        }
    }

    #[test]
    fn fronts_only_move_what_they_touch() {
        let mut d = Duo::default();
        d.resize(40, 20);
        d.paint(|x, _| (if x < 60.0 { 0.0 } else { 1.0 }, 0.0));
        d.bend(&[Front { x: 40.0, y: 40.0, r: 22.0, width: 8.0, push: 5.0 }]);
        assert!(d.v.v[40 * 80 + 61] < 0.1, "the edge moved outwards");
        assert!(d.v.v[5 * 80 + 61] > 0.9, "beyond the front nothing moved");
        Duo::default().bend(&[Front { x: 0.0, y: 0.0, r: 1.0, width: 1.0, push: 1.0 }]);
    }
}
