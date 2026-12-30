//! A sharp single-channel canvas for monochrome styles.
//!
//! Every cell holds 2x4 square samples. Because a style only needs shades of one
//! ramp, each cell can spend its two colours on detail: `PlateWriter` picks the
//! block glyph whose two areas match the samples best.

use crate::renderer::{ColorMode, Rgb, TextLayer, mix, smoothstep};
use ratatui::{
    buffer::Buffer,
    style::{Color, Modifier},
};
use rayon::prelude::*;

#[derive(Clone, Default)]
pub struct Plate {
    pub cols: usize,
    pub rows: usize,
    pub w: usize,
    pub h: usize,
    /// Brightness as shown on screen, 0 to 1.
    pub v: Vec<f32>,
    scratch: Vec<f32>,
}

/// Position, size and orientation of a picture on the plate.
#[derive(Clone, Copy, Debug)]
pub struct Place {
    /// Centre in pixels.
    pub x: f32,
    pub y: f32,
    /// Height in pixels.
    pub size: f32,
    /// Clockwise, in radians.
    pub angle: f32,
    pub flip: bool,
}

impl Plate {
    pub fn resize(&mut self, cols: usize, rows: usize) {
        if (cols, rows) != (self.cols, self.rows) {
            (self.cols, self.rows, self.w, self.h) = (cols, rows, cols * 2, rows * 4);
            self.v = vec![0.0; self.w * self.h];
        }
    }

    /// Replace each pixel by `f(x, y, old)`.
    pub fn map(&mut self, f: impl Fn(usize, usize, f32) -> f32 + Sync) {
        self.map_rect((0.0, 0.0), (self.w as f32, self.h as f32), f);
    }

    /// `map` limited to the pixels between two corners.
    pub fn map_rect(&mut self, a: (f32, f32), b: (f32, f32), f: impl Fn(usize, usize, f32) -> f32 + Sync) {
        let (w, h) = (self.w, self.h);
        let clip = |v: f32, max: usize| v.clamp(0.0, max as f32) as usize;
        let (x0, x1) = (clip(a.0.floor(), w), clip(b.0.ceil(), w));
        let (y0, y1) = (clip(a.1.floor(), h), clip(b.1.ceil(), h));
        if x0 >= x1 || y0 >= y1 {
            return;
        }
        let run = |(j, row): (usize, &mut [f32])| {
            for (x, p) in row[x0..x1].iter_mut().enumerate() {
                *p = f(x0 + x, y0 + j, *p);
            }
        };
        let rows = &mut self.v[y0 * w..y1 * w];
        // Handing small areas to other threads costs more than drawing them.
        if (x1 - x0) * (y1 - y0) < 2000 {
            rows.chunks_mut(w).enumerate().for_each(run);
        } else {
            rows.par_chunks_mut(w).enumerate().for_each(run);
        }
    }

    /// Mix in `value` at one pixel.
    pub fn blend(&mut self, x: i32, y: i32, value: f32, alpha: f32) {
        if x >= 0 && y >= 0 && (x as usize) < self.w && (y as usize) < self.h {
            let p = &mut self.v[y as usize * self.w + x as usize];
            *p += (value - *p) * alpha.clamp(0.0, 1.0);
        }
    }

    /// Paste a cut-out. `tone` turns its brightness into the value drawn.
    pub fn sprite(&mut self, s: &Sprite, p: Place, alpha: f32, tone: impl Fn(f32) -> f32 + Sync) {
        self.warp(s, p, 0.0, alpha, |lum, _, _| tone(lum));
    }

    /// Soft shadow of a cut-out, offset by the caller through `p`.
    pub fn shadow(&mut self, s: &Sprite, p: Place, blur: f32, alpha: f32) {
        self.warp(s, p, blur, alpha, |_, old, _| old * 0.12);
    }

    /// Sample a cut-out through its placement. `f(lum, old, coverage)` gives the
    /// new value, which is then blended by coverage. `blur` is in pixels.
    pub fn warp(&mut self, s: &Sprite, p: Place, blur: f32, alpha: f32, f: impl Fn(f32, f32, f32) -> f32 + Sync) {
        if p.size < 1.0 || alpha <= 0.0 {
            return;
        }
        let (sw, sh) = (s.w as f32, s.h as f32);
        let k = sh / p.size;
        let (sin, cos) = p.angle.sin_cos();
        let (hw, hh) = (p.size * sw / sh * 0.5, p.size * 0.5);
        let ex = hw * cos.abs() + hh * sin.abs() + blur * 2.0 + 1.0;
        let ey = hw * sin.abs() + hh * cos.abs() + blur * 2.0 + 1.0;
        let level = (k * blur.max(1.0)).log2().max(0.0);
        // A blurred copy does not need blending between sizes.
        let level = if blur > 1.0 { level.round() } else { level };
        self.map_rect((p.x - ex, p.y - ey), (p.x + ex, p.y + ey), |x, y, old| {
            let (dx, dy) = (x as f32 + 0.5 - p.x, y as f32 + 0.5 - p.y);
            let (mut u, v) = (dx * cos + dy * sin, -dx * sin + dy * cos);
            if p.flip {
                u = -u;
            }
            let [lum, a] = s.sample(u * k + sw * 0.5, v * k + sh * 0.5, level);
            let a = a * alpha;
            if a <= 0.004 { old } else { old + (f(lum, old, a) - old) * a }
        });
    }

    /// Smooth line, `width` pixels thick.
    pub fn line(&mut self, a: (f32, f32), b: (f32, f32), width: f32, value: f32, alpha: f32) {
        let (dx, dy) = (b.0 - a.0, b.1 - a.1);
        let len2 = (dx * dx + dy * dy).max(1e-6);
        let r = width * 0.5;
        let pad = r + 1.0;
        self.map_rect((a.0.min(b.0) - pad, a.1.min(b.1) - pad), (a.0.max(b.0) + pad, a.1.max(b.1) + pad), |x, y, old| {
            let (px, py) = (x as f32 + 0.5 - a.0, y as f32 + 0.5 - a.1);
            let t = ((px * dx + py * dy) / len2).clamp(0.0, 1.0);
            let d = (px - dx * t).hypot(py - dy * t);
            old + (value - old) * (r + 0.5 - d).clamp(0.0, 1.0) * alpha
        });
    }

    pub fn disc(&mut self, x: f32, y: f32, r: f32, value: f32, alpha: f32) {
        self.line((x, y), (x + 0.01, y), r * 2.0, value, alpha);
    }

    pub fn ring(&mut self, x: f32, y: f32, r: f32, width: f32, value: f32, alpha: f32) {
        let e = r + width;
        self.map_rect((x - e, y - e), (x + e, y + e), |i, j, old| {
            let d = ((i as f32 + 0.5 - x).hypot(j as f32 + 0.5 - y) - r).abs();
            old + (value - old) * (width * 0.5 + 0.5 - d).clamp(0.0, 1.0) * alpha
        });
    }

    /// Darken a rectangle with soft edges, so type on it stays readable.
    pub fn scrim(&mut self, a: (f32, f32), b: (f32, f32), strength: f32, feather: f32) {
        self.map_rect((a.0 - feather, a.1 - feather), (b.0 + feather, b.1 + feather), |x, y, old| {
            let (px, py) = (x as f32 + 0.5, y as f32 + 0.5);
            let d = (a.0 - px).max(px - b.0).max(0.0).hypot((a.1 - py).max(py - b.1).max(0.0));
            let k = strength * (1.0 - smoothstep(0.0, feather, d));
            // Pull highlights down harder than shadows.
            old * (1.0 - k) / (1.0 + 1.6 * k * old)
        });
    }

    /// Streak the picture along a direction, for fast camera moves.
    pub fn smear(&mut self, dx: f32, dy: f32) {
        let n = (dx.hypot(dy) / 2.0).ceil().clamp(0.0, 14.0) as i32;
        if n < 1 || self.v.is_empty() {
            return;
        }
        let (w, h) = (self.w, self.h);
        let mut out = std::mem::take(&mut self.scratch);
        out.resize(w * h, 0.0);
        let src = &self.v;
        out.par_chunks_mut(w).enumerate().for_each(|(y, row)| {
            for (x, p) in row.iter_mut().enumerate() {
                let mut sum = 0.0;
                for i in 0..=n {
                    let t = i as f32 / n as f32 - 0.5;
                    let sx = (x as f32 + dx * t).clamp(0.0, (w - 1) as f32) as usize;
                    let sy = (y as f32 + dy * t).clamp(0.0, (h - 1) as f32) as usize;
                    sum += src[sy * w + sx];
                }
                *p = sum / (n + 1) as f32;
            }
        });
        self.scratch = std::mem::replace(&mut self.v, out);
    }

    /// Shift the rows from `y0` to `y1` sideways, wrapping round.
    pub fn slip(&mut self, y0: usize, y1: usize, by: i32) {
        let w = self.w;
        if w == 0 {
            return;
        }
        for y in y0.min(self.h)..y1.min(self.h) {
            self.v[y * w..(y + 1) * w].rotate_right(by.rem_euclid(w as i32) as usize);
        }
    }
}

/// A grey picture with coverage, plus smaller copies for clean scaling.
pub struct Sprite {
    pub w: usize,
    pub h: usize,
    /// Premultiplied brightness and coverage, halved in size per level.
    levels: Vec<(usize, usize, Vec<[f32; 2]>)>,
}

impl Sprite {
    pub fn from_png(bytes: &[u8]) -> Self {
        let decode = || -> anyhow::Result<Self> {
            let mut r = png::Decoder::new(std::io::Cursor::new(bytes)).read_info()?;
            let mut buf = vec![0; r.output_buffer_size().unwrap_or(0)];
            let info = r.next_frame(&mut buf)?;
            let n = info.color_type.samples();
            let px = buf[..info.buffer_size()].chunks(n).map(|p| [p[0], if n == 2 { p[1] } else { 255 }]);
            Ok(Self::new(info.width as usize, info.height as usize, px))
        };
        decode().expect("bundled image")
    }

    pub fn new(w: usize, h: usize, px: impl Iterator<Item = [u8; 2]>) -> Self {
        let base: Vec<[f32; 2]> = px
            .map(|[l, a]| {
                let a = a as f32 / 255.0;
                [l as f32 / 255.0 * a, a]
            })
            .collect();
        assert_eq!(base.len(), w * h);
        let mut levels = vec![(w, h, base)];
        while let Some((w, h, src)) = levels.last().filter(|(w, h, _)| *w > 1 || *h > 1) {
            let (w, h) = (*w, *h);
            let (nw, nh) = (w.div_ceil(2), h.div_ceil(2));
            let mut out = Vec::with_capacity(nw * nh);
            for y in 0..nh {
                for x in 0..nw {
                    let at = |i: usize, j: usize| src[(2 * y + j).min(h - 1) * w + (2 * x + i).min(w - 1)];
                    let q = [at(0, 0), at(1, 0), at(0, 1), at(1, 1)];
                    out.push(std::array::from_fn(|c| q.iter().map(|p| p[c]).sum::<f32>() * 0.25));
                }
            }
            levels.push((nw, nh, out));
        }
        Self { w, h, levels }
    }

    /// Brightness and coverage at full-size pixel coordinates.
    pub fn sample(&self, x: f32, y: f32, level: f32) -> [f32; 2] {
        let top = (self.levels.len() - 1) as f32;
        let l = level.clamp(0.0, top);
        let (i, t) = (l as usize, l.fract());
        let a = self.tap(x, y, i);
        let p = if t < 0.02 { a } else { lerp2(a, self.tap(x, y, (i + 1).min(top as usize)), t) };
        [if p[1] > 1e-3 { p[0] / p[1] } else { 0.0 }, p[1]]
    }

    fn tap(&self, x: f32, y: f32, level: usize) -> [f32; 2] {
        let (w, h, px) = &self.levels[level];
        let k = 1.0 / (1 << level) as f32;
        let (x, y) = (x * k - 0.5, y * k - 0.5);
        let (xi, yi) = (x.floor(), y.floor());
        let at = |i: f32, j: f32| {
            if i < 0.0 || j < 0.0 || i >= *w as f32 || j >= *h as f32 { [0.0; 2] } else { px[j as usize * w + i as usize] }
        };
        let (fx, fy) = (x - xi, y - yi);
        lerp2(lerp2(at(xi, yi), at(xi + 1.0, yi), fx), lerp2(at(xi, yi + 1.0), at(xi + 1.0, yi + 1.0), fx), fy)
    }

    /// Brightness of a picture that repeats in both directions.
    pub fn tile(&self, x: f32, y: f32, level: f32) -> f32 {
        let l = level.clamp(0.0, (self.levels.len() - 1) as f32);
        let one = |i: usize| {
            let (w, h, px) = &self.levels[i];
            let k = 1.0 / (1 << i) as f32;
            let (x, y) = (x * k - 0.5, y * k - 0.5);
            let (xi, yi) = (x.floor(), y.floor());
            let (fx, fy) = (x - xi, y - yi);
            let wrap = |v: f32, n: usize| (v as i64).rem_euclid(n as i64) as usize;
            let (x0, y0) = (wrap(xi, *w), wrap(yi, *h));
            let (x1, y1) = ((x0 + 1) % w, (y0 + 1) % h);
            let at = |i: usize, j: usize| px[j * w + i][0];
            let a = at(x0, y0) + (at(x1, y0) - at(x0, y0)) * fx;
            let b = at(x0, y1) + (at(x1, y1) - at(x0, y1)) * fx;
            a + (b - a) * fy
        };
        let (i, t) = (l as usize, l.fract());
        if t < 0.02 { one(i) } else { one(i) * (1.0 - t) + one((i + 1).min(self.levels.len() - 1)) * t }
    }
}

fn lerp2(a: [f32; 2], b: [f32; 2], t: f32) -> [f32; 2] {
    [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t]
}

/// Glyphs and the samples they cover, bit 0 at the top left, two per row.
pub(super) const GLYPHS: [(&str, u8); 9] = [
    ("▀", 0b0000_1111),
    ("▌", 0b0101_0101),
    ("▘", 0b0000_0101),
    ("▝", 0b0000_1010),
    ("▖", 0b0101_0000),
    ("▗", 0b1010_0000),
    ("▚", 0b1010_0101),
    ("▂", 0b1100_0000),
    ("▆", 0b1111_1100),
];

#[derive(Clone, Copy, PartialEq, Debug)]
struct Shown {
    glyph: u8,
    fg: f32,
    bg: f32,
}

fn error(s: &[f32; 8], c: Shown) -> f32 {
    let mask = GLYPHS[c.glyph as usize].1;
    s.iter().enumerate().map(|(i, v)| (v - if mask >> i & 1 == 1 { c.fg } else { c.bg }).powi(2)).sum::<f32>() / 8.0
}

fn fit(s: &[f32; 8]) -> Shown {
    let total: f32 = s.iter().sum();
    let (lo, hi) = s.iter().fold((f32::MAX, f32::MIN), |(l, h), v| (l.min(*v), h.max(*v)));
    if hi - lo < 0.02 {
        return Shown { glyph: 0, fg: total / 8.0, bg: total / 8.0 };
    }
    let mut best = (f32::MIN, Shown { glyph: 0, fg: 0.0, bg: 0.0 });
    for (g, (_, mask)) in GLYPHS.iter().enumerate() {
        let n = mask.count_ones() as f32;
        let on: f32 = (0..8).filter(|i| mask >> i & 1 == 1).map(|i| s[i]).sum();
        let off = total - on;
        // Largest variance explained is the smallest error left.
        let score = on * on / n + off * off / (8.0 - n);
        if score > best.0 + 1e-6 {
            best = (score, Shown { glyph: g as u8, fg: on / n, bg: off / (8.0 - n) });
        }
    }
    best.1
}

/// Shades of a style from its black to its white.
#[derive(Clone, Copy, Debug)]
pub struct Ramp(pub [Rgb; 3]);

impl Ramp {
    pub fn at(&self, v: f32) -> Rgb {
        let v = v.clamp(0.0, 1.0);
        if v < 0.5 { mix(self.0[0], self.0[1], v * 2.0) } else { mix(self.0[1], self.0[2], v * 2.0 - 1.0) }
    }
}

const SHADES: usize = 72;

/// Turns plates into cells. A cell keeps what it shows while that is still close
/// enough, which stops shimmer and saves most of the output.
#[derive(Default)]
pub struct PlateWriter {
    shown: Vec<Option<Shown>>,
    size: (usize, usize),
}

impl PlateWriter {
    pub fn write(&mut self, p: &Plate, text: &TextLayer, ramp: &Ramp, mode: ColorMode, tolerance: u8, buf: &mut Buffer) {
        if self.size != (p.cols, p.rows) {
            self.size = (p.cols, p.rows);
            self.shown = vec![None; p.cols * p.rows];
        }
        if p.cols == 0 {
            return;
        }
        let tol = (tolerance as f32 * 1.6 / 255.0).powi(2);
        let snap = |v: f32| (v.clamp(0.0, 1.0) * (SHADES - 1) as f32).round() / (SHADES - 1) as f32;
        self.shown.par_chunks_mut(p.cols).enumerate().for_each(|(y, row)| {
            for (x, old) in row.iter_mut().enumerate() {
                let s: [f32; 8] = std::array::from_fn(|i| p.v[(y * 4 + i / 2) * p.w + x * 2 + i % 2].clamp(0.0, 1.0));
                let mut new = fit(&s);
                (new.fg, new.bg) = (snap(new.fg), snap(new.bg));
                if old.is_none_or(|o| error(&s, o) > error(&s, new) + tol) {
                    *old = Some(new);
                }
            }
        });
        let shades: Vec<Color> = (0..SHADES).map(|i| mode.shade(ramp.at(i as f32 / (SHADES - 1) as f32))).collect();
        let shade = |v: f32| shades[(v * (SHADES - 1) as f32).round() as usize];
        let area = buf.area;
        for y in 0..p.rows.min(area.height as usize) {
            for x in 0..p.cols.min(area.width as usize) {
                let s = self.shown[y * p.cols + x].unwrap();
                let cell = &mut buf[(area.x + x as u16, area.y + y as u16)];
                if let Some(t) = text.get(x, y) {
                    let n = GLYPHS[s.glyph as usize].1.count_ones() as f32 / 8.0;
                    let back = snap(s.fg * n + s.bg * (1.0 - n));
                    cell.bg = shade(back);
                    cell.fg = mode.shade(mix(ramp.at(back), t.fg, t.alpha.min(1.0)));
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

    #[test]
    fn glyphs_match_the_shapes_they_stand_for() {
        for (i, (_, mask)) in GLYPHS.iter().enumerate() {
            let s: [f32; 8] = std::array::from_fn(|b| if mask >> b & 1 == 1 { 0.9 } else { 0.1 });
            let c = fit(&s);
            assert!(error(&s, c) < 1e-6, "glyph {i}: {c:?}");
            let inverse = s.map(|v| 1.0 - v);
            assert!(error(&inverse, fit(&inverse)) < 1e-6, "inverse of glyph {i}");
        }
    }

    #[test]
    fn sprites_keep_their_place_and_brightness() {
        // Left half white, right half black.
        let s = Sprite::new(64, 32, (0..64 * 32).map(|i| [if i % 64 < 32 { 255 } else { 0 }, 255]));
        let mut p = Plate::default();
        p.resize(20, 10);
        let place = Place { x: 20.0, y: 20.0, size: 16.0, angle: 0.0, flip: false };
        p.v.fill(0.5);
        p.sprite(&s, place, 1.0, |v| v);
        assert!((p.v[20 * 40 + 8] - 1.0).abs() < 0.02 && p.v[20 * 40 + 32] < 0.02);
        assert_eq!((p.v[20 * 40 + 1], p.v[5 * 40 + 20]), (0.5, 0.5), "outside is untouched");
        p.sprite(&s, Place { flip: true, ..place }, 1.0, |v| v);
        assert!(p.v[20 * 40 + 8] < 0.02);
        p.sprite(&s, Place { angle: std::f32::consts::FRAC_PI_2, ..place }, 1.0, |v| v);
        assert!(p.v[8 * 40 + 20] > 0.98, "a quarter turn clockwise puts the left side on top");
    }

    #[test]
    fn still_pictures_send_nothing_new() {
        let (mut p, mut w) = (Plate::default(), PlateWriter::default());
        p.resize(8, 4);
        let ramp = Ramp([[0.0; 3], [0.5; 3], [1.0; 3]]);
        let area = ratatui::layout::Rect::new(0, 0, 8, 4);
        let mut shot = |p: &Plate| {
            let mut b = Buffer::empty(area);
            let mut t = TextLayer::default();
            t.reset(8, 4);
            w.write(p, &t, &ramp, ColorMode::TrueColor, 3, &mut b);
            b
        };
        p.map(|x, y, _| ((x * 7 + y * 3) % 11) as f32 / 11.0);
        let a = shot(&p);
        p.map(|_, _, v| v + 0.006);
        assert!(a.diff(&shot(&p)).is_empty());
        p.map(|_, _, v| 1.0 - v);
        assert!(a.diff(&shot(&p)).len() > 20);
    }

    #[test]
    fn tiny_and_offscreen_drawing_is_safe() {
        for (c, r) in [(0, 0), (1, 1), (3, 40)] {
            let mut p = Plate::default();
            p.resize(c, r);
            let s = Sprite::new(1, 1, std::iter::once([200, 255]));
            p.sprite(&s, Place { x: -50.0, y: 900.0, size: 30.0, angle: 1.0, flip: true }, 1.0, |v| v);
            p.line((-9.0, -9.0), (99.0, 99.0), 2.0, 1.0, 1.0);
            p.ring(0.0, 0.0, 5.0, 1.0, 1.0, 1.0);
            p.scrim((0.0, 0.0), (4.0, 4.0), 0.8, 3.0);
            p.smear(40.0, -3.0);
            p.slip(0, 9, -13);
            assert!(p.v.iter().all(|v| v.is_finite()));
        }
    }
}
