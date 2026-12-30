//! Pixel canvas and its conversion to terminal cells.
//!
//! Scenes draw into a float RGB buffer with two pixels per cell (half blocks)
//! plus a Braille layer with 2x4 dots per cell. `compose` applies bloom and tone
//! mapping, lays text on top and writes the result into a Ratatui buffer.
//! `FrameWriter` then sends only the cells and colours that changed.

use compact_str::CompactString;
use ratatui::{
    buffer::Buffer,
    layout::Rect,
    style::{Color, Modifier},
};
use rayon::prelude::*;
use std::io::Write;
use unicode_width::UnicodeWidthStr;

pub type Rgb = [f32; 3];

pub const fn hex(c: u32) -> Rgb {
    [((c >> 16) & 255) as f32 / 255.0, ((c >> 8) & 255) as f32 / 255.0, (c & 255) as f32 / 255.0]
}
pub fn mix(a: Rgb, b: Rgb, t: f32) -> Rgb {
    [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t, a[2] + (b[2] - a[2]) * t]
}
pub fn scale(a: Rgb, k: f32) -> Rgb {
    [a[0] * k, a[1] * k, a[2] * k]
}
pub fn add(a: Rgb, b: Rgb) -> Rgb {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}
/// `a + b * k`
pub fn glow(a: Rgb, b: Rgb, k: f32) -> Rgb {
    [a[0] + b[0] * k, a[1] + b[1] * k, a[2] + b[2] * k]
}
/// Sample a gradient of evenly spaced stops at `t` in 0..=1.
pub fn gradient(stops: &[Rgb], t: f32) -> Rgb {
    let x = t.clamp(0.0, 1.0) * (stops.len() - 1) as f32;
    let i = (x as usize).min(stops.len() - 2);
    mix(stops[i], stops[i + 1], x - i as f32)
}
pub fn smoothstep(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Unicode Braille bit for dot (x, y) inside a 2x4 cell.
const DOTS: [[u8; 4]; 2] = [[0x01, 0x02, 0x04, 0x40], [0x08, 0x10, 0x20, 0x80]];

#[derive(Clone, Default)]
pub struct Canvas {
    pub cols: usize,
    pub rows: usize,
    /// `cols * rows * 2` pixels, roughly square on screen.
    pub px: Vec<Rgb>,
    dots: Vec<u8>,
    dot_color: Vec<Rgb>,
}

impl Canvas {
    pub fn new(cols: usize, rows: usize) -> Self {
        let mut c = Self::default();
        c.resize(cols, rows);
        c
    }

    pub fn resize(&mut self, cols: usize, rows: usize) {
        if (cols, rows) != (self.cols, self.rows) {
            (self.cols, self.rows) = (cols, rows);
            self.px = vec![[0.0; 3]; cols * rows * 2];
            self.dots = vec![0; cols * rows];
            self.dot_color = vec![[0.0; 3]; cols * rows];
        }
    }

    /// Pixel width and height.
    pub fn size(&self) -> (usize, usize) {
        (self.cols, self.rows * 2)
    }

    pub fn clear_dots(&mut self) {
        self.dots.fill(0);
        self.dot_color.fill([0.0; 3]);
    }

    /// Fill every pixel in parallel. The closure gets pixel coordinates.
    pub fn shade(&mut self, f: impl Fn(usize, usize) -> Rgb + Sync) {
        let w = self.cols.max(1);
        self.px.par_chunks_mut(w).enumerate().for_each(|(y, row)| {
            for (x, p) in row.iter_mut().enumerate() {
                *p = f(x, y);
            }
        });
    }

    pub fn add_px(&mut self, x: i32, y: i32, c: Rgb) {
        let (w, h) = self.size();
        if x >= 0 && y >= 0 && (x as usize) < w && (y as usize) < h {
            let p = &mut self.px[y as usize * w + x as usize];
            *p = add(*p, c);
        }
    }

    /// Light one Braille dot, in pixel units (each pixel is 2x2 dots).
    pub fn dot(&mut self, x: f32, y: f32, c: Rgb) {
        let (dx, dy) = ((x * 2.0).floor(), (y * 2.0).floor());
        if dx < 0.0 || dy < 0.0 {
            return;
        }
        let (dx, dy) = (dx as usize, dy as usize);
        let (cx, cy) = (dx / 2, dy / 4);
        if cx >= self.cols || cy >= self.rows {
            return;
        }
        let i = cy * self.cols + cx;
        self.dots[i] |= DOTS[dx % 2][dy % 4];
        // One colour per cell: keep the brightest.
        let old = &mut self.dot_color[i];
        if luma(c) > luma(*old) {
            *old = c;
        }
    }

    /// Braille line in pixel units.
    pub fn line(&mut self, a: (f32, f32), b: (f32, f32), c: Rgb) {
        let n = ((b.0 - a.0).abs().max((b.1 - a.1).abs()) * 2.0).ceil().clamp(1.0, 4000.0);
        for i in 0..=n as usize {
            let t = i as f32 / n;
            self.dot(a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t, c);
        }
    }

    /// Blend `other` over this canvas. Braille cannot be alpha-blended, so its
    /// cells dissolve across in a fixed pseudo-random order.
    pub fn crossfade(&mut self, other: &Canvas, t: f32) {
        debug_assert_eq!((self.cols, self.rows), (other.cols, other.rows));
        self.px.par_iter_mut().zip(&other.px).for_each(|(a, b)| *a = mix(*a, *b, t));
        for i in 0..self.dots.len() {
            let order = hash2(i as i32, 77);
            let (keep, k) = if order < t { (other, t) } else { (&*self, 1.0 - t) };
            let (d, c) = (keep.dots[i], scale(keep.dot_color[i], k.max(0.25)));
            self.dots[i] = d;
            self.dot_color[i] = c;
        }
    }

    pub fn dim(&mut self, k: f32) {
        self.px.par_iter_mut().for_each(|p| *p = scale(*p, k));
        self.dot_color.iter_mut().for_each(|p| *p = scale(*p, k));
    }

    /// Darken an area with soft edges so text on it stays readable.
    /// The rectangle is in cells; `feather` is in pixels.
    pub fn scrim(&mut self, x: f32, y: f32, w: f32, h: f32, strength: f32, feather: f32) {
        let (y, h) = (y * 2.0, h * 2.0);
        let shade = |px: f32, py: f32| {
            let dx = (x - px).max(px - (x + w)).max(0.0) * 0.6;
            let dy = (y - py).max(py - (y + h)).max(0.0);
            1.0 - strength * (1.0 - smoothstep(0.0, feather, (dx * dx + dy * dy).sqrt()))
        };
        let cols = self.cols.max(1);
        self.px.par_chunks_mut(cols).enumerate().for_each(|(j, row)| {
            let fy = j as f32 + 0.5;
            if fy < y - feather || fy > y + h + feather {
                return;
            }
            for (i, p) in row.iter_mut().enumerate() {
                let k = shade(i as f32 + 0.5, fy);
                if k < 1.0 {
                    // Over-bright areas would shrug off a plain multiply.
                    *p = scale(mix(tonemap(*p), *p, k), k);
                }
            }
        });
        for j in 0..self.rows {
            for i in 0..self.cols {
                let k = shade(i as f32 + 0.5, j as f32 * 2.0 + 1.0);
                if k < 1.0 {
                    let c = &mut self.dot_color[j * self.cols + i];
                    *c = scale(*c, k * k);
                }
            }
        }
    }

    /// Shift the picture by whole pixels, repeating the edges (screen shake).
    pub fn shake(&mut self, dx: i32, dy: i32) {
        if dx == 0 && dy == 0 {
            return;
        }
        let (w, h) = self.size();
        let src = self.px.clone();
        self.shade(|x, y| {
            let sx = (x as i32 - dx).clamp(0, w as i32 - 1) as usize;
            let sy = (y as i32 - dy).clamp(0, h as i32 - 1) as usize;
            src[sy * w + sx]
        });
    }

    /// Add a blurred copy of the bright parts back onto the image.
    pub fn bloom(&mut self, amount: f32) {
        const K: usize = 3;
        let (w, h) = self.size();
        let (sw, sh) = (w.div_ceil(K), h.div_ceil(K));
        if sw < 2 || sh < 2 {
            return;
        }
        let mut small = vec![[0.0f32; 3]; sw * sh];
        for (sy, row) in small.chunks_mut(sw).enumerate() {
            for (sx, out) in row.iter_mut().enumerate() {
                let (mut acc, mut n) = ([0.0; 3], 0.0);
                for y in sy * K..((sy + 1) * K).min(h) {
                    for x in sx * K..((sx + 1) * K).min(w) {
                        let p = self.px[y * w + x];
                        acc = glow(acc, p, (luma(p) - 0.42).clamp(0.0, 0.8));
                        n += 1.0;
                    }
                }
                *out = scale(acc, 1.0 / n);
            }
        }
        let mut tmp = small.clone();
        for _ in 0..2 {
            blur_rows(&small, &mut tmp, sw, sh);
            blur_cols(&tmp, &mut small, sw, sh);
        }
        self.px.par_chunks_mut(w).enumerate().for_each(|(y, row)| {
            let fy = ((y as f32 + 0.5) / K as f32 - 0.5).clamp(0.0, (sh - 1) as f32);
            let (y0, ty) = (fy as usize, fy.fract());
            let y1 = (y0 + 1).min(sh - 1);
            for (x, p) in row.iter_mut().enumerate() {
                let fx = ((x as f32 + 0.5) / K as f32 - 0.5).clamp(0.0, (sw - 1) as f32);
                let (x0, tx) = (fx as usize, fx.fract());
                let x1 = (x0 + 1).min(sw - 1);
                let a = mix(small[y0 * sw + x0], small[y0 * sw + x1], tx);
                let b = mix(small[y1 * sw + x0], small[y1 * sw + x1], tx);
                *p = glow(*p, mix(a, b, ty), amount);
            }
        });
    }
}

fn blur_rows(src: &[Rgb], dst: &mut [Rgb], w: usize, _h: usize) {
    for (s, d) in src.chunks(w).zip(dst.chunks_mut(w)) {
        for x in 0..w {
            let at = |o: isize| s[(x as isize + o).clamp(0, w as isize - 1) as usize];
            d[x] = kernel(at(-2), at(-1), at(0), at(1), at(2));
        }
    }
}
fn blur_cols(src: &[Rgb], dst: &mut [Rgb], w: usize, h: usize) {
    for y in 0..h {
        for x in 0..w {
            let at = |o: isize| src[(y as isize + o).clamp(0, h as isize - 1) as usize * w + x];
            dst[y * w + x] = kernel(at(-2), at(-1), at(0), at(1), at(2));
        }
    }
}
fn kernel(a: Rgb, b: Rgb, c: Rgb, d: Rgb, e: Rgb) -> Rgb {
    std::array::from_fn(|i| (a[i] + e[i] + 4.0 * (b[i] + d[i]) + 6.0 * c[i]) / 16.0)
}

pub fn luma(c: Rgb) -> f32 {
    0.3 * c[0] + 0.59 * c[1] + 0.11 * c[2]
}

/// Repeatable pseudo-random value in 0..1 for a lattice point.
pub fn hash2(x: i32, y: i32) -> f32 {
    let mut h = (x as u32).wrapping_mul(0x27d4_eb2d) ^ (y as u32).wrapping_mul(0x1656_67b1);
    h = (h ^ (h >> 15)).wrapping_mul(0x85eb_ca77);
    h = (h ^ (h >> 13)).wrapping_mul(0xc2b2_ae3d);
    ((h ^ (h >> 16)) >> 8) as f32 / 16_777_216.0
}

/// Smooth value noise, 0..1.
pub fn noise2(x: f32, y: f32) -> f32 {
    let (xi, yi) = (x.floor(), y.floor());
    let (fx, fy) = (x - xi, y - yi);
    let (u, v) = (fx * fx * (3.0 - 2.0 * fx), fy * fy * (3.0 - 2.0 * fy));
    let (xi, yi) = (xi as i32, yi as i32);
    let a = hash2(xi, yi) + (hash2(xi + 1, yi) - hash2(xi, yi)) * u;
    let b = hash2(xi, yi + 1) + (hash2(xi + 1, yi + 1) - hash2(xi, yi + 1)) * u;
    a + (b - a) * v
}

pub fn fbm(mut x: f32, mut y: f32, octaves: u32) -> f32 {
    let (mut sum, mut amp, mut total) = (0.0, 0.5, 0.0);
    for _ in 0..octaves {
        sum += amp * noise2(x, y);
        total += amp;
        (x, y) = (x * 2.03 + 17.1, y * 2.01 + 9.7);
        amp *= 0.5;
    }
    sum / total
}

#[derive(Clone, Debug)]
pub struct TextCell {
    pub sym: CompactString,
    pub fg: Rgb,
    /// 0 = invisible, 1 = solid.
    pub alpha: f32,
    pub bold: bool,
    /// Second half of a wide character: drawn by its neighbour.
    pub tail: bool,
}

/// Text that sits above the visuals, one optional glyph per cell.
#[derive(Clone, Default)]
pub struct TextLayer {
    pub cols: usize,
    pub rows: usize,
    cells: Vec<Option<TextCell>>,
}

impl TextLayer {
    pub fn reset(&mut self, cols: usize, rows: usize) {
        (self.cols, self.rows) = (cols, rows);
        self.cells.clear();
        self.cells.resize(cols * rows, None);
    }

    #[allow(clippy::too_many_arguments)]
    pub fn put(&mut self, x: i32, y: i32, sym: impl Into<CompactString>, width: usize, fg: Rgb, alpha: f32, bold: bool) {
        if y < 0 || y as usize >= self.rows || x < 0 || x as usize + width > self.cols || width == 0 || alpha <= 0.02 {
            return;
        }
        let i = y as usize * self.cols + x as usize;
        // Overwriting half of a wide character must not leave the other half.
        if self.cells[i].as_ref().is_some_and(|c| c.tail) {
            self.cells[i - 1] = None;
        }
        self.cells[i] = Some(TextCell { sym: sym.into(), fg, alpha, bold, tail: false });
        for k in 1..width {
            self.cells[i + k] = Some(TextCell { sym: "".into(), fg, alpha, bold, tail: true });
        }
    }

    pub fn get(&self, x: usize, y: usize) -> Option<&TextCell> {
        self.cells.get(y * self.cols + x)?.as_ref()
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ColorMode {
    TrueColor,
    Ansi256,
}

type Rgb8 = [u8; 3];

/// Turns canvases into cells, holding on to colours that barely changed so far
/// fewer bytes reach the terminal.
pub struct Compositor {
    pub mode: ColorMode,
    shown: Vec<(Rgb8, Rgb8)>,
    size: (u16, u16),
    /// Largest per-channel difference (0-255) that is left alone.
    pub tolerance: u8,
}

impl Compositor {
    pub fn new(mode: ColorMode) -> Self {
        Self { mode, shown: Vec::new(), size: (0, 0), tolerance: 3 }
    }

    pub fn compose(&mut self, canvas: &Canvas, text: &TextLayer, buf: &mut Buffer) {
        let area: Rect = buf.area;
        let (cols, rows) = (canvas.cols.min(area.width as usize), canvas.rows.min(area.height as usize));
        if self.size != (area.width, area.height) {
            self.size = (area.width, area.height);
            self.shown = vec![([0; 3], [0; 3]); area.width as usize * area.height as usize];
        }
        let tol = self.tolerance;
        for y in 0..rows {
            for x in 0..cols {
                let i = y * canvas.cols + x;
                let top = canvas.px[2 * y * canvas.cols + x];
                let bottom = canvas.px[(2 * y + 1) * canvas.cols + x];
                let cell = &mut buf[(area.x + x as u16, area.y + y as u16)];
                let mut bold = false;
                let (fg, bg);
                if let Some(t) = text.get(x, y) {
                    let back = tonemap(mix(top, bottom, 0.5));
                    bg = back;
                    fg = mix(back, t.fg, t.alpha.min(1.0));
                    bold = t.bold;
                    // Ratatui skips the cell after a wide symbol by itself.
                    cell.set_symbol(if t.tail { " " } else { &t.sym });
                } else if canvas.dots[i] != 0 && luma(canvas.dot_color[i]) > 0.02 {
                    bg = tonemap(mix(top, bottom, 0.5));
                    let c = tonemap(canvas.dot_color[i]);
                    fg = std::array::from_fn(|k| c[k].max(bg[k]));
                    cell.set_char(char::from_u32(0x2800 + canvas.dots[i] as u32).unwrap_or(' '));
                } else {
                    (fg, bg) = (tonemap(top), tonemap(bottom));
                    cell.set_symbol("▀");
                }
                let shown = &mut self.shown[y * area.width as usize + x];
                shown.0 = settle(shown.0, to8(fg), tol);
                shown.1 = settle(shown.1, to8(bg), tol);
                cell.fg = self.mode.color(shown.0);
                cell.bg = self.mode.color(shown.1);
                cell.modifier = if bold { Modifier::BOLD } else { Modifier::empty() };
            }
        }
    }
}

/// Writes the difference between frames as terminal escape codes.
///
/// A full-screen animation is limited by how fast the terminal can parse, so this
/// sends a colour only when it differs from the one already set, and skips the
/// foreground entirely when both halves of a cell match.
#[derive(Default)]
pub struct FrameWriter {
    prev: Buffer,
    out: Vec<u8>,
}

impl FrameWriter {
    pub fn write(&mut self, next: &mut Buffer, to: &mut impl Write) -> std::io::Result<()> {
        let out = &mut self.out;
        out.clear();
        // Hold the picture back until the whole frame has arrived.
        out.extend(b"\x1b[?2026h\x1b[0m");
        if self.prev.area != next.area {
            self.prev = Buffer::empty(next.area);
            out.extend(b"\x1b[2J");
        }
        let (mut fg, mut bg, mut bold) = (Color::Reset, Color::Reset, false);
        let mut expected = None;
        for (x, y, cell) in self.prev.diff(next) {
            if expected != Some((x, y)) {
                write!(out, "\x1b[{};{}H", y + 1, x + 1)?;
            }
            let solid = cell.symbol() == "▀" && cell.fg == cell.bg;
            let sym = if solid { " " } else { cell.symbol() };
            expected = Some((x + sym.width() as u16, y));
            let want_bold = cell.modifier.contains(Modifier::BOLD);
            if want_bold != bold {
                bold = want_bold;
                out.extend(if bold { &b"\x1b[1m"[..] } else { b"\x1b[22m" });
            }
            if sym != " " && cell.fg != fg {
                fg = cell.fg;
                write_color(out, 38, fg)?;
            }
            if cell.bg != bg {
                bg = cell.bg;
                write_color(out, 48, bg)?;
            }
            out.extend(sym.as_bytes());
        }
        out.extend(b"\x1b[0m\x1b[?2026l");
        std::mem::swap(&mut self.prev, next);
        to.write_all(out)?;
        to.flush()
    }
}

fn write_color(out: &mut Vec<u8>, base: u8, c: Color) -> std::io::Result<()> {
    match c {
        Color::Rgb(r, g, b) => write!(out, "\x1b[{base};2;{r};{g};{b}m"),
        Color::Indexed(i) => write!(out, "\x1b[{base};5;{i}m"),
        _ => write!(out, "\x1b[{}m", base + 1),
    }
}

fn settle(old: Rgb8, new: Rgb8, tol: u8) -> Rgb8 {
    // Fewer distinct colours means more neighbours share one and need no code.
    let step = tol.max(2) as u16 - 1;
    let new = new.map(|v| ((v as u16 + step / 2) / step * step).min(255) as u8);
    if (0..3).all(|i| old[i].abs_diff(new[i]) <= tol) { old } else { new }
}

fn to8(c: Rgb) -> Rgb8 {
    c.map(|v| (v.clamp(0.0, 1.0) * 255.0 + 0.5) as u8)
}

/// Soft shoulder: colours above 1.0 roll off toward white instead of clipping.
pub fn tonemap(c: Rgb) -> Rgb {
    let peak = c[0].max(c[1]).max(c[2]);
    if peak <= 0.7 {
        return c.map(|v| v.max(0.0));
    }
    let new_peak = 0.7 + 0.3 * (1.0 - (-(peak - 0.7) / 0.3 * 0.75).exp());
    let k = new_peak / peak;
    let white = smoothstep(1.0, 3.5, peak) * 0.7;
    c.map(|v| (v.max(0.0) * k) * (1.0 - white) + new_peak * white)
}

impl ColorMode {
    /// Apple's Terminal before macOS 26 is the main holdout without TrueColor.
    pub fn detect() -> Self {
        let has = |k: &str, v: &str| std::env::var(k).is_ok_and(|x| x.to_lowercase().contains(v));
        if has("COLORTERM", "truecolor") || has("COLORTERM", "24bit") {
            Self::TrueColor
        } else if has("TERM_PROGRAM", "apple_terminal") || has("TERM", "linux") {
            Self::Ansi256
        } else {
            Self::TrueColor
        }
    }

    /// Terminal colour for a display-ready value.
    pub fn shade(self, c: Rgb) -> Color {
        self.color(to8(c))
    }

    fn color(self, c: Rgb8) -> Color {
        match self {
            Self::TrueColor => Color::Rgb(c[0], c[1], c[2]),
            Self::Ansi256 => Color::Indexed(ansi256(c)),
        }
    }
}

fn ansi256(c: Rgb8) -> u8 {
    const STEPS: [i32; 6] = [0, 95, 135, 175, 215, 255];
    let near = |v: u8| (0..6).min_by_key(|i| (STEPS[*i] - v as i32).abs()).unwrap();
    let idx = c.map(near);
    let cube = idx.map(|i| STEPS[i]);
    let avg = c.iter().map(|v| *v as i32).sum::<i32>() / 3;
    let g = ((avg - 3) / 10).clamp(0, 23);
    let grey = 8 + 10 * g;
    let dist = |p: [i32; 3]| (0..3).map(|i| (p[i] - c[i] as i32).pow(2)).sum::<i32>();
    if dist([grey; 3]) < dist(cube) { 232 + g as u8 } else { (16 + 36 * idx[0] + 6 * idx[1] + idx[2]) as u8 }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn braille_dots_land_in_the_right_place() {
        let mut c = Canvas::new(2, 1);
        c.dot(0.0, 0.0, [1.0; 3]);
        c.dot(0.5, 1.5, [1.0; 3]);
        c.dot(1.0, 0.0, [1.0; 3]);
        c.dot(-1.0, 0.0, [1.0; 3]);
        c.dot(9.0, 0.0, [1.0; 3]);
        assert_eq!(c.dots, [0x01 | 0x80, 0x01]);
    }

    #[test]
    fn small_changes_send_nothing() {
        let (mut c, t) = (Canvas::new(4, 2), TextLayer::default());
        let mut comp = Compositor::new(ColorMode::TrueColor);
        c.px.fill([0.5; 3]);
        let area = Rect::new(0, 0, 4, 2);
        let mut a = Buffer::empty(area);
        comp.compose(&c, &t, &mut a);
        c.px.fill([0.505; 3]);
        let mut b = Buffer::empty(area);
        comp.compose(&c, &t, &mut b);
        assert!(a.diff(&b).is_empty());
        c.px.fill([0.6; 3]);
        let mut d = Buffer::empty(area);
        comp.compose(&c, &t, &mut d);
        assert_eq!(b.diff(&d).len(), 8);
    }

    #[test]
    fn writer_sends_each_colour_once() {
        let area = Rect::new(0, 0, 4, 1);
        let mut w = FrameWriter::default();
        let frame = |syms: [&str; 4], fg: u8| {
            let mut b = Buffer::empty(area);
            for (i, s) in syms.iter().enumerate() {
                b[(i as u16, 0)].set_symbol(s).set_fg(Color::Rgb(fg, 0, 0)).set_bg(Color::Rgb(9, 9, 9));
            }
            b
        };
        let mut send = |mut b: Buffer| {
            let mut out = Vec::new();
            w.write(&mut b, &mut out).unwrap();
            let s = String::from_utf8(out).unwrap();
            s.replace("\x1b[?2026h\x1b[0m", "").replace("\x1b[0m\x1b[?2026l", "").replace('\x1b', "^")
        };
        assert_eq!(send(frame(["▀", "▀", "a", "b"], 5)), "^[2J^[1;1H^[38;2;5;0;0m^[48;2;9;9;9m▀▀ab");
        assert_eq!(send(frame(["▀", "▀", "a", "b"], 5)), "");
        assert_eq!(send(frame(["▀", "x", "a", "y"], 5)), "^[1;2H^[38;2;5;0;0m^[48;2;9;9;9mx^[1;4Hy");
        // A wide character moves the cursor two cells.
        assert_eq!(send(frame(["▀", "한", " ", "z"], 5)), "^[1;2H^[38;2;5;0;0m^[48;2;9;9;9m한z");
    }

    #[test]
    fn tonemap_is_bounded_and_monotonic() {
        let mut last = 0.0;
        for i in 0..200 {
            let v = tonemap([i as f32 * 0.05, 0.0, 0.0]);
            assert!(v.iter().all(|x| (0.0..=1.0).contains(x)));
            assert!(v[0] >= last - 1e-4);
            last = v[0];
        }
    }

    #[test]
    fn ansi_colours() {
        assert_eq!(ansi256([255, 0, 0]), 196);
        assert_eq!(ansi256([0, 0, 0]), 16);
        assert_eq!(ansi256([128, 128, 128]), 244);
    }

    #[test]
    fn tiny_sizes_do_not_panic() {
        for (w, h) in [(0, 0), (1, 1), (3, 1), (1, 40)] {
            let mut c = Canvas::new(w, h);
            c.shade(|_, _| [2.0; 3]);
            c.bloom(0.5);
            c.scrim(0.0, 0.0, 1.0, 1.0, 0.5, 4.0);
            c.shake(2, -1);
            c.line((-5.0, -5.0), (50.0, 50.0), [1.0; 3]);
        }
    }
}
