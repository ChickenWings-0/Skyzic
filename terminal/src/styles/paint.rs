//! A full-colour canvas of 2x4 samples per cell, drawn in scene units or pixels.
//! Styles 4 to 9 paint on it; `TintWriter` puts it on the screen.

use super::{
    couple::{Eye, P},
    plate::{Place, Sprite},
};
use crate::renderer::{Rgb, mix, noise2};
use rayon::prelude::*;

#[derive(Clone, Default)]
pub struct Paint {
    pub cols: usize,
    pub rows: usize,
    pub w: usize,
    pub h: usize,
    pub px: Vec<Rgb>,
    pub eye: Eye,
    /// Only pixels in this box are drawn: left, top, right, bottom.
    view: [usize; 4],
}

impl Paint {
    pub fn resize(&mut self, cols: usize, rows: usize) {
        if (cols, rows) != (self.cols, self.rows) {
            (self.cols, self.rows, self.w, self.h) = (cols, rows, cols * 2, rows * 4);
            self.px = vec![[0.0; 3]; self.w * self.h];
            self.view = [0, 0, self.w, self.h];
        }
    }

    /// Draw only inside a box from now on, or everywhere again.
    pub fn clip(&mut self, view: Option<[f32; 4]>) {
        let (w, h) = self.size();
        let [x0, y0, x1, y1] = view.unwrap_or([0.0, 0.0, w, h]);
        self.view = [x0.round().clamp(0.0, w) as usize, y0.round().clamp(0.0, h) as usize, x1.round().clamp(0.0, w) as usize, y1.round().clamp(0.0, h) as usize];
    }

    pub fn size(&self) -> P {
        (self.w as f32, self.h as f32)
    }

    // ---- in pixels

    /// Replace each pixel by `f(x, y, old)`, measured at its middle.
    pub fn map(&mut self, f: impl Fn(f32, f32, Rgb) -> Rgb + Sync) {
        self.map_rect((0.0, 0.0), self.size(), f);
    }

    pub fn map_rect(&mut self, a: P, b: P, f: impl Fn(f32, f32, Rgb) -> Rgb + Sync) {
        self.spans(a.1, b.1, |_| Some((a.0, b.0)), f);
    }

    /// `map` for the rows from `y0` to `y1`, each from and to the x that `span`
    /// gives for it.
    fn spans(&mut self, y0: f32, y1: f32, span: impl Fn(f32) -> Option<P> + Sync, f: impl Fn(f32, f32, Rgb) -> Rgb + Sync) {
        let w = self.w;
        let [left, top, right, bottom] = self.view;
        let clip = |v: f32, a: usize, b: usize| v.clamp(a as f32, b.max(a) as f32) as usize;
        let (y0, y1) = (clip(y0.floor(), top, bottom), clip(y1.ceil(), top, bottom));
        if w == 0 || y0 >= y1 {
            return;
        }
        let run = |(j, row): (usize, &mut [Rgb])| {
            let y = (y0 + j) as f32 + 0.5;
            let Some((a, b)) = span(y) else { return };
            let (x0, x1) = (clip(a.floor(), left, right), clip(b.ceil(), left, right));
            if x0 < x1 {
                for (i, p) in row[x0..x1].iter_mut().enumerate() {
                    *p = f((x0 + i) as f32 + 0.5, y, *p);
                }
            }
        };
        let wide = span((y0 + y1) as f32 * 0.5).map_or(0.0, |(a, b)| (b.min(w as f32) - a.max(0.0)).max(0.0));
        let rows = &mut self.px[y0 * w..y1 * w];
        // Handing small areas to other threads costs more than drawing them.
        if wide * ((y1 - y0) as f32) < 2500.0 {
            rows.chunks_mut(w).enumerate().for_each(run);
        } else {
            rows.par_chunks_mut(w).enumerate().for_each(run);
        }
    }

    pub fn blend(&mut self, x: i32, y: i32, c: Rgb, alpha: f32) {
        let [left, top, right, bottom] = self.view;
        if x >= left as i32 && y >= top as i32 && x < right as i32 && y < bottom as i32 {
            let p = &mut self.px[y as usize * self.w + x as usize];
            *p = mix(*p, c, alpha.clamp(0.0, 1.0));
        }
    }

    /// Colour at a pixel, or at the nearest one inside.
    pub fn at(&self, x: f32, y: f32) -> Rgb {
        let x = x.clamp(0.0, self.w as f32 - 1.0) as usize;
        let y = y.clamp(0.0, self.h as f32 - 1.0) as usize;
        self.px[y * self.w + x]
    }

    /// Visit the pixels within `r` of a line: `f(distance, along, old)`.
    fn near(&mut self, a: P, b: P, r: f32, f: impl Fn(f32, f32, Rgb) -> Rgb + Sync) {
        let (dx, dy) = (b.0 - a.0, b.1 - a.1);
        let len2 = (dx * dx + dy * dy).max(1e-6);
        let span = move |y: f32| {
            // The part of the line that is close enough to this row.
            let (t0, t1) = if dy.abs() < 1e-3 { (0.0, 1.0) } else {
                let (u, v) = ((y - r - a.1) / dy, (y + r - a.1) / dy);
                (u.min(v).clamp(0.0, 1.0), u.max(v).clamp(0.0, 1.0))
            };
            let (x0, x1) = (a.0 + dx * t0, a.0 + dx * t1);
            Some((x0.min(x1) - r, x0.max(x1) + r))
        };
        self.spans(a.1.min(b.1) - r, a.1.max(b.1) + r, span, |x, y, old| {
            let (px, py) = (x - a.0, y - a.1);
            let t = ((px * dx + py * dy) / len2).clamp(0.0, 1.0);
            f((px - dx * t).hypot(py - dy * t), t, old)
        });
    }

    /// Smooth limb in pixels that tapers from `ra` to `rb`.
    pub fn limb_px(&mut self, a: P, b: P, ra: f32, rb: f32, c: Rgb, alpha: f32) {
        self.near(a, b, ra.max(rb) + 1.0, |d, t, old| {
            let k = (0.5 - d + ra + (rb - ra) * t).clamp(0.0, 1.0) * alpha;
            if k > 0.0 { mix(old, c, k) } else { old }
        });
    }

    /// Light around a line, added to what is there: a hot core of `width` and a
    /// glow that reaches `far`.
    pub fn beam_px(&mut self, a: P, b: P, width: f32, far: f32, c: Rgb, strength: f32) {
        if strength <= 0.004 {
            return;
        }
        let r = width * 0.5;
        self.near(a, b, far.max(r + 1.0), |d, _, old| {
            let core = (r + 0.5 - d).clamp(0.0, 1.0);
            let soft = (1.0 - d / far.max(1.0)).max(0.0);
            let k = strength * (0.36 * soft * soft + core * 0.64);
            // A core bright enough turns white.
            let white = core * (strength - 0.55).max(0.0) * 0.9;
            std::array::from_fn(|i| old[i] + (c[i] * k + white) * (1.0 - old[i] * 0.55))
        });
    }

    pub fn glow_px(&mut self, x: f32, y: f32, r: f32, c: Rgb, strength: f32) {
        if strength <= 0.004 || r < 0.5 {
            return;
        }
        self.map_rect((x - r, y - r), (x + r, y + r), |i, j, old| {
            let k = (1.0 - (i - x).hypot(j - y) / r).max(0.0);
            light(old, c, strength * k * k)
        });
    }

    /// Dim a rectangle towards `c` with soft edges, so type on it can be read.
    pub fn dusk(&mut self, a: P, b: P, c: Rgb, strength: f32, feather: f32) {
        self.map_rect((a.0 - feather, a.1 - feather), (b.0 + feather, b.1 + feather), |x, y, old| {
            let d = (a.0 - x).max(x - b.0).max(0.0).hypot((a.1 - y).max(y - b.1).max(0.0)) / feather.max(1.0);
            let k = (1.0 - d).max(0.0);
            mix(old, c, strength * k * k * (3.0 - 2.0 * k))
        });
    }

    /// Fill an outline given in pixels. Overlapping parts stay solid.
    pub fn fill_px(&mut self, p: &[P], alpha: f32, shade: impl Fn(f32, f32) -> Rgb) {
        const SUB: i32 = 3;
        let (w, h) = self.size();
        let ends = |k: fn(&P) -> f32| p.iter().map(k).fold((f32::MAX, f32::MIN), |s, v| (s.0.min(v), s.1.max(v)));
        let ((x0, x1), (y0, y1)) = (ends(|p| p.0), ends(|p| p.1));
        let (x0, x1, y0, y1) = (x0.max(0.0), x1.min(w), y0.max(0.0), y1.min(h));
        if p.len() < 3 || !(x0 < x1 && y0 < y1) {
            return;
        }
        let left = x0.floor() as i32;
        let mut cover = vec![0.0f32; (x1.ceil() as i32 - left) as usize + 1];
        let mut cuts: Vec<(f32, i32)> = Vec::new();
        for y in y0.floor() as i32..y1.ceil() as i32 {
            cover.fill(0.0);
            for s in 0..SUB {
                let sy = y as f32 + (s as f32 + 0.5) / SUB as f32;
                cuts.clear();
                for i in 0..p.len() {
                    let (a, b) = (p[i], p[(i + 1) % p.len()]);
                    if (a.1 <= sy) != (b.1 <= sy) {
                        cuts.push((a.0 + (sy - a.1) / (b.1 - a.1) * (b.0 - a.0), if a.1 < b.1 { 1 } else { -1 }));
                    }
                }
                cuts.sort_by(|a, b| a.0.total_cmp(&b.0));
                let mut wind = 0;
                for k in 0..cuts.len().saturating_sub(1) {
                    wind += cuts[k].1;
                    let (a, b) = (cuts[k].0.max(x0) - left as f32, cuts[k + 1].0.min(x1) - left as f32);
                    if wind == 0 || a >= b {
                        continue;
                    }
                    for (x, c) in cover.iter_mut().enumerate().take(b.ceil() as usize).skip(a as usize) {
                        *c += (b.min(x as f32 + 1.0) - a.max(x as f32)).max(0.0) / SUB as f32;
                    }
                }
            }
            for (x, c) in cover.iter().enumerate().filter(|(_, c)| **c > 0.0) {
                let x = left + x as i32;
                self.blend(x, y, shade(x as f32 + 0.5, y as f32 + 0.5), c.min(1.0) * alpha);
            }
        }
    }

    /// Motion blur along (`dx`, `dy`), which is a move sideways or up and down.
    pub fn smear(&mut self, dx: f32, dy: f32) {
        let n = ((dx.abs().max(dy.abs())) * 0.5).round().clamp(0.0, 14.0) as i32;
        if n == 0 || self.w == 0 {
            return;
        }
        let (w, h) = (self.w, self.h as i32);
        let share = 1.0 / (2 * n + 1) as f32;
        let old = std::mem::take(&mut self.px);
        let mut new = old.clone();
        let sum = |a: Rgb, b: Rgb, k: f32| std::array::from_fn(|i| a[i] + b[i] * k);
        if dx.abs() >= dy.abs() {
            new.par_chunks_mut(w).zip(old.par_chunks(w)).for_each(|(to, from)| {
                let at = |x: i32| from[x.clamp(0, w as i32 - 1) as usize];
                let mut s = (-n..=n).fold([0.0; 3], |s, k| sum(s, at(k), 1.0));
                for (x, p) in to.iter_mut().enumerate() {
                    *p = s.map(|v| v * share);
                    s = sum(sum(s, at(x as i32 + n + 1), 1.0), at(x as i32 - n), -1.0);
                }
            });
        } else {
            // Every other row in reach is enough to look smooth.
            new.par_chunks_mut(w).enumerate().for_each(|(y, to)| {
                let rows: Vec<usize> = (-n..=n).step_by(2).map(|k| (y as i32 + k).clamp(0, h - 1) as usize * w).collect();
                let share = 1.0 / rows.len() as f32;
                for (x, p) in to.iter_mut().enumerate() {
                    *p = rows.iter().fold([0.0; 3], |s, r| sum(s, old[r + x], share));
                }
            });
        }
        self.px = new;
    }

    // ---- in scene units, through `eye`

    /// Shade every pixel: `f(x, y, old)`.
    pub fn wash(&mut self, f: impl Fn(f32, f32, Rgb) -> Rgb + Sync) {
        let e = self.eye;
        self.map(|x, y, old| {
            let p = e.back(x, y);
            f(p.0, p.1, old)
        });
    }

    pub fn patch(&mut self, a: P, b: P, f: impl Fn(f32, f32, Rgb) -> Rgb + Sync) {
        let e = self.eye;
        let (a, b) = (e.px(a), e.px(b));
        self.map_rect((a.0.min(b.0), a.1.min(b.1)), (a.0.max(b.0), a.1.max(b.1)), |x, y, old| {
            let p = e.back(x, y);
            f(p.0, p.1, old)
        });
    }

    /// Everything below the line `top(x)`; `tone(x, y, depth)` colours it.
    pub fn land(&mut self, top: impl Fn(f32) -> f32 + Sync, tone: impl Fn(f32, f32, f32) -> Rgb + Sync) {
        let k = self.eye.len(1.0);
        self.wash(|x, y, old| {
            let d = y - top(x);
            let a = (d * k + 0.5).clamp(0.0, 1.0);
            if a > 0.0 { mix(old, tone(x, y, d.max(0.0)), a) } else { old }
        });
    }

    pub fn line(&mut self, a: P, b: P, width: f32, c: Rgb, alpha: f32) {
        let r = self.eye.len(width * 0.5).max(0.5);
        self.limb_px(self.eye.px(a), self.eye.px(b), r, r, c, alpha);
    }

    pub fn path(&mut self, p: &[P], width: f32, c: Rgb, alpha: f32) {
        for q in p.windows(2) {
            self.line(q[0], q[1], width, c, alpha);
        }
    }

    pub fn limb(&mut self, a: P, b: P, ra: f32, rb: f32, c: Rgb, alpha: f32) {
        let e = self.eye;
        self.limb_px(e.px(a), e.px(b), e.len(ra), e.len(rb), c, alpha);
    }

    pub fn beam(&mut self, a: P, b: P, width: f32, far: f32, c: Rgb, strength: f32) {
        let e = self.eye;
        self.beam_px(e.px(a), e.px(b), e.len(width).max(1.0), e.len(far), c, strength);
    }

    pub fn disc(&mut self, at: P, r: f32, c: Rgb, alpha: f32) {
        let p = self.eye.px(at);
        let r = self.eye.len(r).max(0.6);
        self.limb_px(p, p, r, r, c, alpha);
    }

    pub fn ring(&mut self, at: P, r: f32, width: f32, c: Rgb, alpha: f32) {
        let (x, y) = self.eye.px(at);
        let (r, half) = (self.eye.len(r), self.eye.len(width * 0.5).max(0.5));
        let e = r + half + 1.0;
        self.map_rect((x - e, y - e), (x + e, y + e), |i, j, old| {
            let d = ((i - x).hypot(j - y) - r).abs();
            mix(old, c, (half + 0.5 - d).clamp(0.0, 1.0) * alpha)
        });
    }

    /// An ellipse, shaded by `f(u, v)` from -1 to 1 across it.
    pub fn oval(&mut self, at: P, (rx, ry): P, angle: f32, alpha: f32, f: impl Fn(f32, f32) -> Rgb + Sync) {
        let r = rx.max(ry);
        let (s, c) = angle.sin_cos();
        let soft = self.eye.len(rx.min(ry)).max(0.5);
        self.patch((at.0 - r, at.1 - r), (at.0 + r, at.1 + r), |x, y, old| {
            let (x, y) = (x - at.0, y - at.1);
            let (u, v) = ((x * c + y * s) / rx, (-x * s + y * c) / ry);
            let a = ((1.0 - u.hypot(v)) * soft + 0.5).clamp(0.0, 1.0) * alpha;
            if a > 0.0 { mix(old, f(u, v), a) } else { old }
        });
    }

    /// Light that fades out over `r`, added to what is there.
    pub fn glow(&mut self, at: P, r: f32, c: Rgb, strength: f32) {
        let p = self.eye.px(at);
        self.glow_px(p.0, p.1, self.eye.len(r), c, strength);
    }

    /// A box with corners rounded by `r`.
    pub fn slab(&mut self, a: P, b: P, r: f32, alpha: f32, f: impl Fn(f32, f32) -> Rgb + Sync) {
        let k = self.eye.len(1.0);
        let (mid, half) = (((a.0 + b.0) * 0.5, (a.1 + b.1) * 0.5), ((b.0 - a.0).abs() * 0.5, (b.1 - a.1).abs() * 0.5));
        let r = r.min(half.0).min(half.1);
        let pad = 1.0 / k.max(1.0);
        self.patch((mid.0 - half.0 - pad, mid.1 - half.1 - pad), (mid.0 + half.0 + pad, mid.1 + half.1 + pad), |x, y, old| {
            let (dx, dy) = ((x - mid.0).abs() - half.0 + r, (y - mid.1).abs() - half.1 + r);
            let d = dx.max(0.0).hypot(dy.max(0.0)) + dx.max(dy).min(0.0) - r;
            let a = (0.5 - d * k).clamp(0.0, 1.0) * alpha;
            if a > 0.0 { mix(old, f(x, y), a) } else { old }
        });
    }

    pub fn bar(&mut self, a: P, b: P, c: Rgb, alpha: f32) {
        self.slab(a, b, 0.0, alpha, |_, _| c);
    }

    pub fn poly(&mut self, p: &[P], c: Rgb, alpha: f32) {
        self.poly_by(p, alpha, |_, _| c);
    }

    pub fn poly_by(&mut self, p: &[P], alpha: f32, f: impl Fn(f32, f32) -> Rgb) {
        let e = self.eye;
        let q: Vec<P> = p.iter().map(|p| e.px(*p)).collect();
        self.fill_px(&q, alpha, |x, y| {
            let p = e.back(x, y);
            f(p.0, p.1)
        });
    }

    /// Smooth closed outline through the points, filled.
    pub fn blob(&mut self, p: &[P], c: Rgb, alpha: f32) {
        self.poly(&super::couple::smooth(p), c, alpha);
    }

    /// A soft puff of powder, smoke or steam.
    pub fn puff_px(&mut self, at: P, r: f32, c: Rgb, alpha: f32) {
        if alpha <= 0.004 || r < 0.5 {
            return;
        }
        self.map_rect((at.0 - r, at.1 - r), (at.0 + r, at.1 + r), |x, y, old| {
            let (u, v) = ((x - at.0) / r, (y - at.1) / r);
            let d = 1.0 - u * u - v * v;
            if d <= 0.0 {
                return old;
            }
            let n = noise2(u * 2.6 + at.0 * 0.11, v * 2.6 + at.1 * 0.07);
            mix(old, c, (d * (0.55 + 0.9 * n)).min(1.0) * alpha)
        });
    }

    pub fn puff(&mut self, at: P, r: f32, c: Rgb, alpha: f32) {
        self.puff_px(self.eye.px(at), self.eye.len(r), c, alpha);
    }

    /// Paste a cut-out by its middle; `tone` colours it by brightness.
    pub fn sprite(&mut self, s: &Sprite, at: P, size: f32, angle: f32, alpha: f32, tone: impl Fn(f32) -> Rgb + Sync) {
        let (x, y) = self.eye.px(at);
        let p = Place { x, y, size: self.eye.len(size), angle, flip: self.eye.mirror };
        if p.size < 1.0 || alpha <= 0.0 {
            return;
        }
        let (sw, sh) = (s.w as f32, s.h as f32);
        let k = sh / p.size;
        let (sin, cos) = p.angle.sin_cos();
        let (hw, hh) = (p.size * sw / sh * 0.5, p.size * 0.5);
        let (ex, ey) = (hw * cos.abs() + hh * sin.abs() + 1.0, hw * sin.abs() + hh * cos.abs() + 1.0);
        let level = k.log2().max(0.0);
        self.map_rect((x - ex, y - ey), (x + ex, y + ey), |i, j, old| {
            let (dx, dy) = (i - x, j - y);
            let (u, v) = (dx * cos + dy * sin, -dx * sin + dy * cos);
            let u = if p.flip { -u } else { u };
            let [lum, a] = s.sample(u * k + sw * 0.5, v * k + sh * 0.5, level);
            if a * alpha <= 0.004 { old } else { mix(old, tone(lum), a * alpha) }
        });
    }

    /// The picture above `line`, upside down in water or on a wet street below
    /// it. `swell` is the size of the waves; `f(x, depth, crest, seen)` colours it.
    pub fn mirror(&mut self, line: f32, t: f32, swell: f32, f: impl Fn(f32, f32, f32, Rgb) -> Rgb + Sync) {
        let (e, w, h) = (self.eye, self.w, self.h);
        let edge = e.px((0.0, line)).1.max(0.0);
        if edge as usize >= h || w == 0 {
            return;
        }
        let above = self.px[..(edge.ceil() as usize).max(1) * w].to_vec();
        let rows = above.len() / w;
        self.map_rect((0.0, edge), (w as f32, h as f32), |x, y, _| {
            let d = (y - edge).max(0.0) / e.len(1.0);
            let sx = e.back(x, 0.0).0;
            // Waves look longer and slower the closer they are.
            let far = 1.0 / (d + 0.035);
            let wave = (far * 1.9 + t * 2.1 + sx * 2.0).sin() * 0.6 + (far * 3.7 - t * 1.6 - sx * 5.0).sin() * 0.4;
            let dx = wave * swell * (0.012 + d * 0.16) * e.len(1.0);
            let up = edge - (d * 0.92 + wave * swell * 0.03 * d) * e.len(1.0) - 1.0;
            let ix = (x + dx).clamp(0.0, w as f32 - 1.0) as usize;
            let iy = (up.max(0.0) as usize).min(rows - 1);
            f(sx, d, wave.max(0.0).powi(3), above[iy * w + ix])
        });
    }
}

/// Add light of colour `c` without washing out what is already bright.
pub fn light(old: Rgb, c: Rgb, k: f32) -> Rgb {
    std::array::from_fn(|i| old[i] + c[i] * k * (1.0 - old[i] * 0.6).max(0.0))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn canvas() -> Paint {
        let mut p = Paint::default();
        p.resize(30, 10);
        p.eye = Eye { w: 60.0, h: 40.0, zoom: 1.0, pan: (0.0, 0.0), at: 0.5, mirror: false };
        p
    }

    #[test]
    fn slanted_lines_are_whole() {
        let mut p = canvas();
        p.limb_px((5.0, 5.0), (50.0, 33.0), 1.0, 1.0, [1.0; 3], 1.0);
        for i in 0..=20 {
            let u = i as f32 / 20.0;
            assert!(p.at(5.0 + 45.0 * u, 5.0 + 28.0 * u)[0] > 0.7, "gap at {u}");
        }
        assert_eq!(p.at(50.0, 5.0), [0.0; 3]);
        p.beam_px((40.0, 2.0), (12.0, 39.0), 1.0, 6.0, [1.0, 0.0, 0.0], 0.5);
        assert!(p.at(26.0, 20.5)[0] > 0.3 && p.at(2.0, 2.0)[0] == 0.0);
    }

    #[test]
    fn drawing_outside_is_safe() {
        let mut p = canvas();
        for size in [(30, 10), (0, 0), (1, 1)] {
            p.resize(size.0, size.1);
            p.line((-9.0, -9.0), (9.0, 9.0), 0.1, [1.0; 3], 1.0);
            p.disc((40.0, 0.5), 0.2, [1.0; 3], 1.0);
            p.poly(&[(-9.0, 0.0), (9.0, 0.2), (0.0, 9.0)], [1.0; 3], 1.0);
            p.slab((-1.0, 0.2), (3.0, 0.4), 0.05, 1.0, |_, _| [0.5; 3]);
            p.mirror(0.5, 1.0, 1.0, |_, _, _, c| c);
            p.oval((0.0, 0.5), (0.3, 0.1), 0.4, 1.0, |_, _| [1.0; 3]);
        }
    }
}
