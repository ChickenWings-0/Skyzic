//! Writes a full-colour picture of 2x4 samples per cell, for styles that mix
//! several colour ramps.

use super::plate::GLYPHS;
use crate::renderer::{ColorMode, Rgb, TextLayer, mix};
use ratatui::{buffer::Buffer, style::Modifier};
use rayon::prelude::*;

/// Steps per channel. Coarser colours change less often, which saves output.
const STEPS: f32 = 72.0;

#[derive(Clone, Copy, PartialEq)]
struct Shown {
    glyph: u8,
    fg: [u8; 3],
    bg: [u8; 3],
}

fn snap(c: Rgb) -> [u8; 3] {
    c.map(|v| (v.clamp(0.0, 1.0) * STEPS).round() as u8)
}

fn level(c: [u8; 3]) -> Rgb {
    c.map(|v| v as f32 / STEPS)
}

fn error(s: &[Rgb; 8], c: Shown) -> f32 {
    let mask = GLYPHS[c.glyph as usize].1;
    let (fg, bg) = (level(c.fg), level(c.bg));
    s.iter().enumerate().map(|(i, p)| {
        let q = if mask >> i & 1 == 1 { fg } else { bg };
        (0..3).map(|k| (p[k] - q[k]).powi(2)).sum::<f32>()
    }).sum::<f32>() / 8.0
}

fn fit(s: &[Rgb; 8]) -> Shown {
    let sum = |mask: u8| (0..8).filter(|i| mask >> i & 1 == 1).fold([0.0; 3], |t: Rgb, i| std::array::from_fn(|k| t[k] + s[i][k]));
    let total = sum(0xFF);
    let mean = total.map(|v| v / 8.0);
    if s.iter().all(|p| (0..3).all(|k| (p[k] - mean[k]).abs() < 0.014)) {
        return Shown { glyph: 0, fg: snap(mean), bg: snap(mean) };
    }
    let sq = |p: Rgb| p.iter().map(|v| v * v).sum::<f32>();
    let mut best = (f32::MIN, Shown { glyph: 0, fg: [0; 3], bg: [0; 3] });
    for (g, (_, mask)) in GLYPHS.iter().enumerate() {
        let n = mask.count_ones() as f32;
        let on = sum(*mask);
        let off: Rgb = std::array::from_fn(|k| total[k] - on[k]);
        let score = sq(on) / n + sq(off) / (8.0 - n);
        if score > best.0 + 1e-6 {
            best = (score, Shown { glyph: g as u8, fg: snap(on.map(|v| v / n)), bg: snap(off.map(|v| v / (8.0 - n))) });
        }
    }
    best.1
}

#[derive(Default)]
pub struct TintWriter {
    shown: Vec<Option<Shown>>,
    size: (usize, usize),
}

impl TintWriter {
    /// `px` holds `cols * 2` by `rows * 4` colours.
    pub fn write(&mut self, px: &[Rgb], (cols, rows): (usize, usize), text: &TextLayer, mode: ColorMode, tolerance: u8, buf: &mut Buffer) {
        if self.size != (cols, rows) {
            self.size = (cols, rows);
            self.shown = vec![None; cols * rows];
        }
        if cols == 0 || px.len() < cols * rows * 8 {
            return;
        }
        let tol = (tolerance as f32 * 2.6 / 255.0).powi(2);
        self.shown.par_chunks_mut(cols).enumerate().for_each(|(y, row)| {
            for (x, old) in row.iter_mut().enumerate() {
                let s: [Rgb; 8] = std::array::from_fn(|i| px[(y * 4 + i / 2) * cols * 2 + x * 2 + i % 2]);
                let new = fit(&s);
                if old.is_none_or(|o| error(&s, o) > error(&s, new) + tol) {
                    *old = Some(new);
                }
            }
        });
        let area = buf.area;
        for y in 0..rows.min(area.height as usize) {
            for x in 0..cols.min(area.width as usize) {
                let s = self.shown[y * cols + x].unwrap();
                let cell = &mut buf[(area.x + x as u16, area.y + y as u16)];
                let (fg, bg) = (level(s.fg), level(s.bg));
                if let Some(t) = text.get(x, y) {
                    let back = mix(bg, fg, GLYPHS[s.glyph as usize].1.count_ones() as f32 / 8.0);
                    cell.bg = mode.shade(back);
                    cell.fg = mode.shade(mix(back, t.fg, t.alpha.min(1.0)));
                    cell.set_symbol(if t.tail { " " } else { &t.sym });
                    cell.modifier = if t.bold { Modifier::BOLD } else { Modifier::empty() };
                } else {
                    (cell.fg, cell.bg) = (mode.shade(fg), mode.shade(bg));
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
    use ratatui::layout::Rect;

    #[test]
    fn colours_reach_the_screen() {
        let mut buf = Buffer::empty(Rect::new(0, 0, 1, 1));
        let px: Vec<Rgb> = (0..8).map(|i| if i % 2 == 0 { [1.0, 0.0, 0.0] } else { [0.0, 0.0, 1.0] }).collect();
        TintWriter::default().write(&px, (1, 1), &TextLayer::default(), ColorMode::TrueColor, 0, &mut buf);
        let c = &buf[(0, 0)];
        assert_eq!(c.symbol(), "▌");
        assert_eq!((c.fg, c.bg), (ColorMode::TrueColor.shade([1.0, 0.0, 0.0]), ColorMode::TrueColor.shade([0.0, 0.0, 1.0])));
    }
}
