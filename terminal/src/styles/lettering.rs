//! Lyrics as shapes: every letter knows how far each pixel is from its edge, so
//! a style can give it outlines, tubes, bevels and glows, and move it freely.

use super::{
    couple::P,
    paint::Paint,
    poster::{Column, Glyph, Poster},
    shape::Type,
    type_setter::Block,
};
use crate::{lyrics::Line, renderer::Rgb};

/// A letter, or a whole word where a headline joins the letters.
pub struct Part {
    /// Top left corner and size of its field, relative to the block.
    x: i32,
    y: i32,
    w: usize,
    h: usize,
    /// Distance to the edge in pixels, negative inside.
    field: Vec<f32>,
    /// Right end and moment of every syllable.
    spans: Vec<(f32, f64)>,
    pub start: f64,
    pub word: usize,
    pub row: usize,
    /// Middle of the ink, relative to the block.
    pub mid: P,
    /// Top of the capitals and the baseline.
    pub top: f32,
    pub base: f32,
}

pub struct Word {
    pub a: P,
    pub b: P,
    pub start: f64,
}

#[derive(Default)]
pub struct Lettering {
    pub parts: Vec<Part>,
    pub words: Vec<Word>,
    /// Left end, right end, top and base of every row.
    pub rows: Vec<[f32; 4]>,
    pub w: i32,
    pub h: i32,
    /// Height of the smallest capitals, in pixels.
    pub cap: f32,
    /// Has letters that hang from a headline: Hindi and Punjabi. Their fine parts
    /// need more help to be read.
    pub joined: bool,
    /// Terminal text, for scripts without a font and for tiny windows.
    pub cells: Option<Block>,
}

/// Where a part goes: its block at (`x`, `y`), then scaled and turned about a
/// point of the block and moved.
#[derive(Clone, Copy)]
pub struct Put {
    pub x: f32,
    pub y: f32,
    pub about: P,
    pub kx: f32,
    pub ky: f32,
    pub angle: f32,
    /// The whole block after that: its point `hub` goes to `to`, turned and
    /// scaled about it.
    pub hub: P,
    pub to: P,
    pub turn: f32,
    pub k: f32,
}

impl Put {
    pub fn at((x, y): P) -> Self {
        Self { x: x.round(), y: y.round(), about: (0.0, 0.0), kx: 1.0, ky: 1.0, angle: 0.0, hub: (0.0, 0.0), to: (0.0, 0.0), turn: 0.0, k: 1.0 }
    }
    /// A block whose middle `hub` stands at `to`, turned and scaled.
    pub fn standing(hub: P, to: P, turn: f32, k: f32) -> Self {
        Self { hub, to, turn, k, ..Self::at((0.0, 0.0)) }
    }
    /// Where a place in the block ends up on the canvas.
    pub fn out(&self, (x, y): P) -> P {
        let (s, c) = self.turn.sin_cos();
        let (x, y) = ((self.x + x - self.hub.0) * self.k, (self.y + y - self.hub.1) * self.k);
        (self.to.0 + x * c - y * s, self.to.1 + x * s + y * c)
    }
    /// The place in the block seen at a pixel.
    pub fn back(&self, x: f32, y: f32) -> P {
        let (s, c) = self.turn.sin_cos();
        let (x, y) = (x - self.to.0, y - self.to.1);
        (self.hub.0 + (x * c + y * s) / self.k - self.x, self.hub.1 + (y * c - x * s) / self.k - self.y)
    }
    pub fn by(self, dx: f32, dy: f32) -> Self {
        Self { x: self.x + dx.round(), y: self.y + dy.round(), ..self }
    }
}

/// One pixel of a letter, as a style sees it.
#[derive(Clone, Copy)]
pub struct Dot {
    /// Distance to the edge in pixels, negative inside.
    pub sd: f32,
    /// Place in the block, in pixels.
    pub x: f32,
    pub y: f32,
    /// 0 at the top of the capitals, 1 on the baseline.
    pub v: f32,
    /// Seconds since its syllable was sung, negative before.
    pub since: f32,
}

impl Dot {
    /// Coverage of the letter grown by `r` pixels.
    pub fn ink(&self, r: f32) -> f32 {
        (0.5 + r - self.sd).clamp(0.0, 1.0)
    }
    /// Coverage of a line along the edge, `depth` pixels inside it.
    pub fn stroke(&self, depth: f32, width: f32) -> f32 {
        (0.5 + width * 0.5 - (self.sd + depth).abs()).clamp(0.0, 1.0)
    }
}

impl Lettering {
    pub fn set(face: &Type, line: &Line, c: &Column) -> Self {
        let p = Poster::set(face, line, c);
        if p.cells.is_some() {
            return Self { w: p.w, h: p.h, cells: p.cells, ..Self::default() };
        }
        let mut out = Self { w: p.w, h: p.h, cap: p.rows.iter().map(|r| (r.base - r.top) as f32).fold(f32::MAX, f32::min), joined: p.glyphs.iter().any(|g| g.joined), ..Self::default() };
        for (i, r) in p.rows.iter().enumerate() {
            let mine = p.glyphs.iter().filter(|g| g.row == i);
            let (x0, x1) = mine.fold((f32::MAX, f32::MIN), |s, g| (s.0.min(g.x as f32), s.1.max((g.x + g.w as i32) as f32)));
            out.rows.push([x0, x1, r.top as f32, r.base as f32]);
        }
        let mut i = 0;
        while i < p.glyphs.len() {
            let g = &p.glyphs[i];
            let n = if g.joined { p.glyphs[i..].iter().take_while(|o| o.joined && o.word == g.word).count() } else { 1 };
            let r = &p.rows[g.row];
            out.parts.push(Part::new(&p.glyphs[i..i + n], (r.top as f32, r.base as f32)));
            i += n;
        }
        for q in &out.parts {
            let (a, b) = q.ends();
            match out.words.get_mut(q.word) {
                Some(w) => {
                    w.a = (w.a.0.min(a.0), w.a.1.min(a.1));
                    w.b = (w.b.0.max(b.0), w.b.1.max(b.1));
                }
                None => out.words.push(Word { a, b, start: q.start }),
            }
        }
        out
    }

    /// Give the letters a rhythm of their own, for words nobody sings.
    pub fn pace(&mut self, first: f64, step: f64) {
        let mut n = 0;
        let mut next = || {
            n += 1;
            first + (n - 1) as f64 * step
        };
        for p in &mut self.parts {
            p.spans.iter_mut().for_each(|s| s.1 = next());
            p.start = p.spans[0].1;
        }
        if let Some(b) = &mut self.cells {
            b.letters.iter_mut().for_each(|l| l.start = next());
        }
        for i in 0..self.words.len() {
            if let Some(p) = self.parts.iter().find(|p| p.word == i) {
                self.words[i].start = p.start;
            }
        }
    }

    /// Draw every part with the same shading.
    pub fn draw(&self, p: &mut Paint, put: Put, pos: f64, f: impl Fn(&Dot, Rgb) -> Rgb + Sync) {
        for q in &self.parts {
            q.draw(p, put, pos, &f);
        }
    }
}

impl Part {
    fn new(glyphs: &[Glyph], (top, base): P) -> Self {
        let g = &glyphs[0];
        let pad = ((base - top) * 0.24).ceil() as i32 + 2;
        let fold = |f: fn(i32, i32) -> i32, k: fn(&Glyph) -> i32| glyphs.iter().map(k).reduce(f).unwrap();
        let (x0, x1) = (fold(i32::min, |g| g.x), fold(i32::max, |g| g.x + g.w as i32));
        let (y0, y1) = (fold(i32::min, |g| g.y), fold(i32::max, |g| g.y + g.h as i32));
        let (w, h) = ((x1 - x0 + 2 * pad) as usize, (y1 - y0 + 2 * pad) as usize);
        let mut cover = vec![0.0f32; w * h];
        for g in glyphs {
            for (i, a) in g.ink().iter().enumerate() {
                let at = ((g.y - y0 + pad) as usize + i / g.w) * w + (g.x - x0 + pad) as usize + i % g.w;
                // A little gain keeps thin strokes solid.
                cover[at] = cover[at].max((*a as f32 / 255.0 * 1.2).min(1.0));
            }
        }
        // Ends of the syllables: halfway between their middles.
        let mut spans: Vec<(f32, f64)> = Vec::new();
        for (i, g) in glyphs.iter().enumerate() {
            let end = glyphs.get(i + 1).map_or(x1 as f32 + pad as f32, |n| (g.x + g.w as i32 + n.x) as f32 * 0.5);
            spans.push((end, g.start));
        }
        Self {
            x: x0 - pad,
            y: y0 - pad,
            w,
            h,
            field: distance(&cover, w, h),
            spans,
            start: g.start,
            word: g.word,
            row: g.row,
            mid: ((x0 + x1) as f32 * 0.5, (y0 + y1) as f32 * 0.5),
            top,
            base,
        }
    }

    /// Corners of the ink without the field's margin.
    pub fn ends(&self) -> (P, P) {
        let half = (self.mid.0 - self.x as f32, self.mid.1 - self.y as f32);
        let pad = ((self.base - self.top) * 0.24).ceil() + 2.0;
        ((self.x as f32 + pad, self.y as f32 + pad), (self.mid.0 + half.0 - pad, self.mid.1 + half.1 - pad))
    }

    /// Moment the last syllable is sung.
    pub fn last(&self) -> f64 {
        self.spans.last().map_or(self.start, |s| s.1)
    }

    fn read(&self, x: f32, y: f32) -> Option<f32> {
        let (x, y) = (x - 0.5, y - 0.5);
        let (xi, yi) = (x.floor(), y.floor());
        if xi < 0.0 || yi < 0.0 || xi as usize + 1 >= self.w || yi as usize + 1 >= self.h {
            return None;
        }
        let (fx, fy, i) = (x - xi, y - yi, yi as usize * self.w + xi as usize);
        let f = &self.field;
        let a = f[i] + (f[i + 1] - f[i]) * fx;
        let b = f[i + self.w] + (f[i + self.w + 1] - f[i + self.w]) * fx;
        Some(a + (b - a) * fy)
    }

    /// Shade every pixel near the letter: `f(dot, old)` gives its new colour.
    pub fn draw(&self, p: &mut Paint, put: Put, pos: f64, f: impl Fn(&Dot, Rgb) -> Rgb + Sync) {
        self.warp(p, put, pos, 0.0, |x, y| (x, y), f);
    }

    /// `draw` with every pixel taken from elsewhere: `from` turns a place in the
    /// block into the place seen there, at most `far` pixels away.
    pub fn warp(&self, p: &mut Paint, put: Put, pos: f64, far: f32, from: impl Fn(f32, f32) -> P + Sync, f: impl Fn(&Dot, Rgb) -> Rgb + Sync) {
        if put.kx.abs() < 0.02 || put.ky.abs() < 0.02 || put.k < 0.02 {
            return;
        }
        let (s, c) = put.angle.sin_cos();
        let (cx, cy) = (put.x + put.about.0, put.y + put.about.1);
        let to = |x: f32, y: f32| {
            let (x, y) = ((x - put.about.0) * put.kx, (y - put.about.1) * put.ky);
            put.out((cx + x * c - y * s - put.x, cy + x * s + y * c - put.y))
        };
        let (x0, y0) = (self.x as f32, self.y as f32);
        let (x1, y1) = (x0 + self.w as f32, y0 + self.h as f32);
        let q = [to(x0 - far, y0 - far), to(x1 + far, y0 - far), to(x0 - far, y1 + far), to(x1 + far, y1 + far)];
        let low = q.iter().fold((f32::MAX, f32::MAX), |s, p| (s.0.min(p.0), s.1.min(p.1)));
        let high = q.iter().fold((f32::MIN, f32::MIN), |s, p| (s.0.max(p.0), s.1.max(p.1)));
        let size = put.kx.abs().min(put.ky.abs()) * put.k;
        let tall = (self.base - self.top).max(1.0);
        // From a pixel to the letter is one flat map, worked out beforehand.
        let place = |i: f32, j: f32| {
            let q = put.back(i, j);
            let (dx, dy) = (q.0 + put.x - cx, q.1 + put.y - cy);
            ((dx * c + dy * s) / put.kx + put.about.0, (-dx * s + dy * c) / put.ky + put.about.1)
        };
        let (o, ex, ey) = (place(low.0, low.1), place(low.0 + 64.0, low.1), place(low.0, low.1 + 64.0));
        let (ex, ey) = (((ex.0 - o.0) / 64.0, (ex.1 - o.1) / 64.0), ((ey.0 - o.0) / 64.0, (ey.1 - o.1) / 64.0));
        p.map_rect(low, high, |i, j, old| {
            let (dx, dy) = (i - low.0, j - low.1);
            let (x, y) = from(o.0 + dx * ex.0 + dy * ey.0, o.1 + dx * ex.1 + dy * ey.1);
            let Some(sd) = self.read(x - x0, y - y0) else { return old };
            let start = self.spans.iter().find(|s| x < s.0).unwrap_or(&self.spans[self.spans.len() - 1]).1;
            f(&Dot { sd: sd * size, x, y, v: (y - self.top) / tall, since: (pos - start) as f32 }, old)
        });
    }
}

/// Signed distance to the edge of a shape, from its coverage.
fn distance(cover: &[f32], w: usize, h: usize) -> Vec<f32> {
    let far = |inside: bool| {
        let mut d: Vec<f32> = cover.iter().map(|c| if (*c >= 0.5) == inside { 0.0 } else { 1e9 }).collect();
        let mut line = vec![0.0; w.max(h)];
        for x in 0..w {
            (0..h).for_each(|y| line[y] = d[y * w + x]);
            lower(&line[..h]).into_iter().enumerate().for_each(|(y, v)| d[y * w + x] = v);
        }
        for row in d.chunks_mut(w) {
            let v = lower(row);
            row.copy_from_slice(&v);
        }
        d
    };
    let (to_ink, to_air) = (far(true), far(false));
    (0..w * h)
        .map(|i| {
            let c = cover[i];
            if c > 0.02 && c < 0.98 { 0.5 - c } else if c >= 0.5 { 0.5 - to_air[i].min(1e8).sqrt() } else { to_ink[i].min(1e8).sqrt() - 0.5 }
        })
        .collect()
}

/// Squared distances along one line: the lower envelope of parabolas.
fn lower(f: &[f32]) -> Vec<f32> {
    let n = f.len();
    let (mut v, mut z) = (vec![0usize; n], vec![0.0f32; n + 1]);
    let mut k = 0;
    (z[0], z[1]) = (f32::MIN, f32::MAX);
    for q in 1..n {
        loop {
            let p = v[k];
            let s = ((f[q] - f[p]) + (q * q) as f32 - (p * p) as f32) / (2.0 * (q - p) as f32);
            if s <= z[k] && k > 0 {
                k -= 1;
                continue;
            }
            k += 1;
            (v[k], z[k], z[k + 1]) = (q, s.max(z[k - 1]), f32::MAX);
            break;
        }
    }
    k = 0;
    (0..n)
        .map(|q| {
            while z[k + 1] < q as f32 {
                k += 1;
            }
            let d = q as f32 - v[k] as f32;
            d * d + f[v[k]]
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lyrics::fill_words;

    #[test]
    fn distances_grow_away_from_the_edge() {
        let (w, h) = (24, 20);
        let cover: Vec<f32> = (0..w * h).map(|i| if (6..16).contains(&(i % w)) && (5..15).contains(&(i / w)) { 1.0 } else { 0.0 }).collect();
        let d = distance(&cover, w, h);
        let at = |x: usize, y: usize| d[y * w + x];
        assert_eq!((at(5, 10), at(6, 10), at(8, 10), at(3, 10)), (0.5, -0.5, -2.5, 2.5));
        assert!((at(3, 2) - (18f32.sqrt() - 0.5)).abs() < 0.01, "{}", at(3, 2));
        assert!(at(10, 9) < -4.0);
    }

    #[test]
    fn joined_words_are_one_shape_that_keeps_its_timing() {
        let khand = include_bytes!("../../assets/fonts/Khand-Bold.ttf");
        let mut l = vec![Line { start: 0.0, end: 4.0, text: "तेरा प्यार now".into(), words: vec![] }];
        fill_words(&mut l);
        let c = Column { width: 300.0, height: 120.0, max: 60.0, min: 8.0, gap: 6.0, even: false };
        let mut b = Lettering::set(&Type::new(khand, khand), &l[0], &c);
        assert_eq!((b.words.len(), b.parts.len()), (3, 5));
        assert!(b.parts[0].spans.len() == 2 && b.parts[0].last() > b.parts[0].start);
        b.pace(0.2, 0.1);
        assert!((b.words[1].start - 0.4).abs() < 1e-9);
        let mut p = Paint::default();
        p.resize(200, 40);
        b.draw(&mut p, Put::at((10.0, 10.0)), 99.0, |d, old| crate::renderer::mix(old, [1.0; 3], d.ink(0.0)));
        assert!(p.px.iter().filter(|c| c[0] > 0.9).count() > 500);
    }
}
