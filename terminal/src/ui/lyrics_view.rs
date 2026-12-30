//! Lyrics overlay: the active line in large type with a karaoke sweep, and its
//! neighbours dimmed above and below.

use super::{text, truncate, width};
use crate::{
    beat_detector::{AudioFrame, KICK, SUB},
    figlet::{Font, asciify, fonts},
    lyrics::{Line, Lyrics, Word},
    renderer::{Canvas, Rgb, TextLayer, glow, gradient, hash2, mix, scale, smoothstep},
    scenes::{SceneKind, TextFx},
    styles::shape::joins,
};
use compact_str::CompactString;
use unicode_segmentation::UnicodeSegmentation;
use unicode_width::UnicodeWidthStr;

/// Lines move into place slightly early, so they are readable when sung.
const LEAD: f64 = 0.18;
const SLIDE_SECS: f64 = 0.38;
/// A break at least this long clears the old line and shows a countdown.
const BREAK_SECS: f64 = 6.0;

struct HeroCell {
    x: usize,
    y: usize,
    sym: CompactString,
    width: usize,
    /// Moment this cell is sung.
    time: f64,
    /// Drop-shadow stroke of the block font.
    shadow: bool,
}

struct Hero {
    key: (String, usize, usize, bool, u64),
    cells: Vec<HeroCell>,
    width: usize,
    height: usize,
}

#[derive(Default)]
pub struct LyricsView {
    hero: Option<Hero>,
    /// Active line and the time it became active, for the slide.
    active: Option<usize>,
    changed: f64,
}

pub struct ViewCtx<'a> {
    pub audio: &'a AudioFrame,
    pub scene: SceneKind,
    /// Wall-clock seconds, for animation.
    pub t: f64,
    /// Song position with the lyric offset applied.
    pub pos: f64,
    /// Rows at the bottom taken by the HUD.
    pub reserved: usize,
    /// Overall opacity.
    pub alpha: f32,
    /// Slanted outline letters instead of solid ones.
    pub slant: bool,
}

impl LyricsView {
    pub fn reset(&mut self) {
        *self = Self::default();
    }

    pub fn draw(&mut self, canvas: &mut Canvas, layer: &mut TextLayer, lyrics: &Lyrics, v: &ViewCtx) {
        let rows = layer.rows.saturating_sub(v.reserved);
        if rows < 3 || layer.cols < 10 || v.alpha <= 0.02 || lyrics.lines.is_empty() {
            return;
        }
        let active = lyrics.index_at(v.pos + LEAD);
        if active != self.active {
            // A seek jumps several lines: skip the slide.
            let adjacent = matches!((self.active, active), (Some(a), Some(b)) if b == a + 1) || self.active.is_none();
            self.changed = if adjacent { v.t } else { v.t - SLIDE_SECS };
            self.active = active;
        }
        let k = ((v.t - self.changed) / SLIDE_SECS).clamp(0.0, 1.0) as f32;
        let ease = 1.0 - (1.0 - k).powi(3);

        let line = active.map(|i| &lyrics.lines[i]);
        let next = lyrics.lines[active.map_or(0, |i| i + 1)..].iter().find(|l| !l.text.is_empty());
        let sung = line.is_none_or(|l| l.text.is_empty() || v.pos > l.end + 0.6);
        let gap = next.map_or(f64::MAX, |n| n.start - line.map_or(0.0, |l| if l.text.is_empty() { l.start } else { l.end }));
        let in_break = sung && gap > BREAK_SECS;

        let mid = rows as f32 * 0.5;
        let mut half = 1.0;
        match line.filter(|l| !l.text.is_empty()) {
            Some(l) if !in_break => {
                self.layout(l, layer.cols, rows, v.slant);
                let hero = self.hero.as_ref().unwrap();
                half = hero.height as f32 * 0.5;
                let shift = ((1.0 - ease) * (half + 1.5)).round() as i32;
                draw_hero(hero, canvas, layer, v, mid, shift, v.alpha * (0.25 + 0.75 * ease));
            }
            _ => {
                if let Some(n) = next.filter(|n| gap > BREAK_SECS || n.start - v.pos < BREAK_SECS) {
                    countdown(canvas, layer, v, n.start - v.pos, mid as i32);
                }
            }
        }

        let slide = ((1.0 - ease) * 2.0).round() as i32;
        let above = (mid - half - 2.0).floor() as i32 + slide;
        let below = (mid + half + 1.0).ceil() as i32 + slide;
        let past = active.map_or(&[][..], |i| &lyrics.lines[..if in_break { i + 1 } else { i }]);
        let mut y = above;
        for (i, l) in past.iter().rev().filter(|l| !l.text.is_empty()).take(2).enumerate() {
            // The line that was just sung fades down from full brightness.
            let a = if i == 0 { 0.52 + 0.4 * (1.0 - ease) } else { 0.24 };
            if y >= 0 && (i == 0 || rows >= 18) {
                context_line(canvas, layer, l, y, a * v.alpha, v);
            }
            y -= 2;
        }
        let from = active.map_or(0, |i| i + 1);
        let mut y = below;
        for (i, l) in lyrics.lines[from..].iter().filter(|l| !l.text.is_empty()).take(2).enumerate() {
            let a = [0.62, 0.32 * ease][i];
            if (y as usize) < rows && (i == 0 || rows >= 18) {
                context_line(canvas, layer, l, y, a * v.alpha, v);
            }
            y += 2;
        }
    }

    /// Title card for the first seconds of a track, or while it has no lyrics.
    pub fn draw_title(&mut self, canvas: &mut Canvas, layer: &mut TextLayer, title: &str, artist: &str, v: &ViewCtx) {
        let rows = layer.rows.saturating_sub(v.reserved);
        if rows < 3 || layer.cols < 10 || v.alpha <= 0.02 || title.is_empty() {
            return;
        }
        // Fully "sung", so the whole title shows in the sweep colours.
        let word = Word { start: -1e6, end: -1e6 + 1.0, text: title.into() };
        let line = Line { start: -1e6, end: -1e6 + 1.0, text: title.into(), words: vec![word] };
        self.layout(&line, layer.cols, rows, v.slant);
        let hero = self.hero.as_ref().unwrap();
        let mid = rows as f32 * 0.5 - 1.0;
        draw_hero(hero, canvas, layer, v, mid, 0, v.alpha);
        let below = (mid + hero.height as f32 * 0.5 + 1.0).ceil() as i32;
        let l = Line { start: 0.0, end: 0.0, text: artist.into(), words: vec![] };
        if !artist.is_empty() && (below as usize) < rows {
            context_line(canvas, layer, &l, below, 0.85 * v.alpha, v);
        }
    }

    fn layout(&mut self, line: &Line, cols: usize, rows: usize, slant: bool) {
        let key = (line.text.clone(), cols, rows, slant, line.start.to_bits());
        if self.hero.as_ref().is_some_and(|h| h.key == key) {
            return;
        }
        let max_w = cols * 9 / 10;
        // Leave room for the lines above and below.
        let max_h = (rows * 45 / 100).max(3);
        let f = fonts();
        let styles = [if slant { &f.slant } else { &f.block }, &f.compact];
        let (cells, width, height) = styles
            .iter()
            .find_map(|font| figlet_layout(line, font, max_w, max_h))
            .unwrap_or_else(|| plain_layout(line, max_w));
        self.hero = Some(Hero { key, cells, width, height });
    }
}

type Layout = (Vec<HeroCell>, usize, usize);

/// Large type, or `None` if the line does not fit or has unsupported letters.
fn figlet_layout(line: &Line, font: &Font, max_w: usize, max_h: usize) -> Option<Layout> {
    let max_rows = ((max_h + 1) / font.height).min(3);
    if max_rows == 0 {
        return None;
    }
    // Word tokens may lack spaces between them (syllable timing), so regroup.
    let words = visual_words(line);
    let mut laid = Vec::new();
    for w in &words {
        let ascii = asciify(&w.iter().map(|(c, ..)| c.as_str()).collect::<String>());
        laid.push((font.layout(&ascii)?, w));
    }
    // Reject glyph sets the font maps to nothing, e.g. a line of only spaces.
    if laid.iter().all(|((_, w), _)| *w == 0) {
        return None;
    }
    let widths: Vec<usize> = laid.iter().map(|((_, w), _)| *w).collect();
    let rows = wrap(&widths, font.space(), max_w)?;
    if rows.len() > max_rows {
        return None;
    }
    let row_width = |r: &std::ops::Range<usize>| widths[r.clone()].iter().sum::<usize>() + font.space() * (r.len() - 1);
    let total_w = rows.iter().map(row_width).max()?;
    let mut cells = Vec::new();
    for (ri, r) in rows.iter().enumerate() {
        let mut x0 = (total_w - row_width(r)) / 2;
        for ((glyphs, w), graphemes) in &laid[r.clone()] {
            let (start, end) = (graphemes[0].1, graphemes[graphemes.len() - 1].2);
            for (gx, g) in glyphs {
                for (y, row) in g.rows.iter().enumerate() {
                    for (x, ch) in row.iter().enumerate().filter(|(_, c)| **c != ' ') {
                        // Sweep by column across the word, which stays smooth even
                        // where the ASCII form has a different letter count.
                        let frac = (gx + x) as f64 / (*w).max(1) as f64;
                        cells.push(HeroCell {
                            x: x0 + gx + x,
                            y: ri * font.height + y,
                            sym: ch.to_string().into(),
                            width: 1,
                            time: start + (end - start) * frac,
                            shadow: "╔╗╚╝═║".contains(*ch) && font.name == "block",
                        });
                    }
                }
            }
            x0 += w + font.space();
        }
    }
    Some((cells, total_w, rows.len() * font.height))
}

/// Bold text with spaced letters, for small terminals and other scripts.
fn plain_layout(line: &Line, max_w: usize) -> Layout {
    let words = whole_words(visual_words(line));
    let whole = words.iter().flatten().any(|(g, ..)| g.chars().any(joins));
    for spacing in if whole { [0, 0] } else { [1, 0] } {
        let widths: Vec<usize> = words
            .iter()
            .map(|w| w.iter().map(|(g, ..)| g.width() + spacing).sum::<usize>() - spacing)
            .collect();
        // Terminals let some letters of joined scripts run past their cells.
        let space = 1 + 2 * spacing + whole as usize;
        let rows = match wrap(&widths, space, max_w) {
            Some(r) if r.len() <= 2 || spacing == 0 => r,
            _ if spacing == 1 => continue,
            // A single word wider than the terminal: let it run off the edges.
            _ => std::iter::once(0..words.len()).collect(),
        };
        let row_width = |r: &std::ops::Range<usize>| widths[r.clone()].iter().sum::<usize>() + space * r.len().saturating_sub(1);
        let total = rows.iter().map(row_width).max().unwrap_or(0);
        let mut cells = Vec::new();
        for (y, r) in rows.iter().enumerate() {
            let mut x = (total - row_width(r)) / 2;
            for word in &words[r.clone()] {
                for (g, start, _) in word {
                    cells.push(HeroCell { x, y, sym: g.clone(), width: g.width(), time: *start, shadow: false });
                    x += g.width() + spacing;
                }
                x = x - spacing + space;
            }
        }
        return (cells, total, rows.len());
    }
    (Vec::new(), 0, 1)
}

/// Graphemes with their sung times, grouped at spaces.
pub(crate) fn visual_words(line: &Line) -> Vec<Vec<(CompactString, f64, f64)>> {
    let mut out: Vec<Vec<(CompactString, f64, f64)>> = vec![vec![]];
    for w in &line.words {
        let n = w.text.trim_end().graphemes(true).filter(|g| g.width() > 0).count().max(1) as f64;
        let mut i = 0.0;
        for g in w.text.graphemes(true) {
            if g.trim().is_empty() {
                if !out.last().unwrap().is_empty() {
                    out.push(vec![]);
                }
            } else if g.width() > 0 {
                let at = |k: f64| w.start + (w.end - w.start) * (k / n).min(1.0);
                out.last_mut().unwrap().push((g.into(), at(i), at(i + 1.0)));
                i += 1.0;
            }
        }
    }
    out.retain(|w| !w.is_empty());
    out
}

/// The same with the letters of joined scripts in one piece per word: a terminal
/// can only shape what it is given whole.
pub(crate) fn whole_words(mut words: Vec<Vec<(CompactString, f64, f64)>>) -> Vec<Vec<(CompactString, f64, f64)>> {
    for w in &mut words {
        w.dedup_by(|b, a| {
            let join = a.0.chars().any(joins) && b.0.chars().any(joins);
            if join {
                a.0.push_str(&b.0);
                a.2 = b.2;
            }
            join
        });
    }
    words
}

/// Break into the fewest rows that fit, then balance their lengths.
pub(crate) fn wrap(widths: &[usize], space: usize, max: usize) -> Option<Vec<std::ops::Range<usize>>> {
    let greedy = |limit: usize| -> Option<Vec<std::ops::Range<usize>>> {
        let mut rows = Vec::new();
        let (mut start, mut used) = (0, 0);
        for (i, w) in widths.iter().enumerate() {
            if *w > limit {
                return None;
            }
            let need = if i == start { *w } else { used + space + w };
            if need > limit {
                rows.push(start..i);
                (start, used) = (i, *w);
            } else {
                used = need;
            }
        }
        rows.push(start..widths.len());
        Some(rows)
    };
    if widths.is_empty() {
        return None;
    }
    let best = greedy(max)?;
    let (mut lo, mut hi) = (1, max);
    while lo < hi {
        let m = (lo + hi) / 2;
        if greedy(m).is_some_and(|r| r.len() <= best.len()) { hi = m } else { lo = m + 1 }
    }
    greedy(hi)
}

fn draw_hero(hero: &Hero, canvas: &mut Canvas, layer: &mut TextLayer, v: &ViewCtx, mid: f32, shift: i32, alpha: f32) {
    let palette = v.scene.palette();
    let x0 = (layer.cols as i32 - hero.width as i32) / 2;
    let y0 = (mid - hero.height as f32 * 0.5).round() as i32 + shift;
    let (w, h) = (hero.width as f32, hero.height as f32);
    canvas.scrim(x0 as f32, y0 as f32, w, h, 0.80 * alpha, 9.0);

    let kick = v.audio.impulse[SUB].max(v.audio.impulse[KICK]);
    let fx = v.scene.text_fx();
    let pulse = match fx {
        TextFx::Pulse => 0.55 * kick,
        TextFx::Glitch => 0.35 * kick,
        TextFx::Wave => 0.0,
    };
    // Glitch frames only on a drop, or for an instant on the hardest hits.
    let glitch = if fx == TextFx::Glitch { v.audio.drop.max(smoothstep(0.93, 1.0, kick) * 0.35) } else { 0.0 };
    let tick = (v.t * 24.0) as i32;

    // Halo of coloured light behind the letters on a kick.
    if pulse > 0.05 {
        let (cols, _) = canvas.size();
        for cell in hero.cells.iter().filter(|c| !c.shadow && c.time <= v.pos) {
            let (x, y) = (x0 + cell.x as i32, (y0 + cell.y as i32) * 2);
            if x >= 0 && (x as usize) < cols {
                let c = scale(gradient(&palette.sweep, cell.x as f32 / w.max(1.0)), 0.16 * pulse * alpha);
                canvas.add_px(x, y, c);
                canvas.add_px(x, y + 1, c);
            }
        }
    }

    for cell in &hero.cells {
        let u = cell.x as f32 / w.max(1.0);
        // Soft edge about 0.12 s wide at the front of the sweep.
        let done = smoothstep(-0.02, 0.12, (v.pos - cell.time) as f32);
        let front = (1.0 - ((v.pos - cell.time) as f32 / 0.16).abs()).max(0.0);
        let mut lit: Rgb = gradient(&palette.sweep, u);
        let mut rest: Rgb = mix([0.62, 0.64, 0.72], palette.accent, 0.12);
        if fx == TextFx::Wave {
            let wave = 0.5 + 0.5 * (u * 7.0 - v.t as f32 * 1.6 + cell.y as f32 * 0.35).sin();
            lit = scale(lit, 0.82 + 0.26 * wave);
            rest = scale(rest, 0.85 + 0.2 * wave);
        }
        lit = glow(lit, [1.0, 1.0, 1.0], 0.45 * front + 0.4 * pulse);
        let mut color = mix(rest, lit, done);
        if cell.shadow {
            color = scale(color, 0.42);
        }
        let (mut x, y) = (x0 + cell.x as i32, y0 + cell.y as i32);
        let mut sym = cell.sym.clone();
        if glitch > 0.08 {
            let band = hash2(cell.y as i32, tick);
            if band < glitch * 0.6 {
                x += ((hash2(cell.y as i32 + 50, tick) - 0.5) * 9.0 * glitch).round() as i32;
                color = if band < glitch * 0.3 { [0.2, 1.0, 1.0] } else { [1.0, 0.25, 0.7] };
            }
            if cell.width == 1 && hash2(cell.x as i32 * 31 + cell.y as i32, tick) < glitch * 0.06 {
                sym = ["▓", "▒", "░", "█"][(hash2(cell.x as i32, tick + 9) * 4.0) as usize % 4].into();
            }
        }
        layer.put(x, y, sym, cell.width, color, alpha, true);
    }
}

fn context_line(canvas: &mut Canvas, layer: &mut TextLayer, l: &Line, y: i32, alpha: f32, v: &ViewCtx) {
    let s = truncate(&l.text, layer.cols * 9 / 10);
    let w = width(&s);
    let x = (layer.cols as i32 - w as i32) / 2;
    canvas.scrim(x as f32, y as f32, w as f32, 1.0, (0.40 + 0.35 * alpha) * smoothstep(0.0, 0.25, alpha), 5.0);
    let color = mix([0.93, 0.94, 0.98], v.scene.palette().accent, 0.18);
    text(layer, x, y, &s, color, alpha, false);
}

/// Dots that go out one by one until the singing resumes.
fn countdown(canvas: &mut Canvas, layer: &mut TextLayer, v: &ViewCtx, left: f64, y: i32) {
    let on = left.ceil().clamp(0.0, 4.0) as usize;
    let s = if left > 4.0 { "♪".to_owned() } else { (0..4).map(|i| if i < on { "●" } else { "·" }).collect::<Vec<_>>().join("  ") };
    let x = (layer.cols as i32 - width(&s) as i32) / 2;
    canvas.scrim(x as f32, y as f32, width(&s) as f32, 1.0, 0.6 * v.alpha, 7.0);
    let beat = v.audio.impulse[KICK].max(v.audio.impulse[SUB]);
    text(layer, x, y, &s, v.scene.palette().accent, v.alpha * (0.55 + 0.45 * beat), true);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lyrics::fill_words;

    fn line(s: &str) -> Line {
        let mut l = vec![Line { start: 10.0, end: 14.0, text: s.into(), words: vec![] }];
        fill_words(&mut l);
        l.remove(0)
    }

    #[test]
    fn hindi_words_go_to_the_terminal_whole() {
        let l = line("ओ देखे crowd");
        let words = whole_words(visual_words(&l));
        let syms: Vec<Vec<&str>> = words.iter().map(|w| w.iter().map(|c| c.0.as_str()).collect()).collect();
        assert_eq!(syms, [vec!["ओ"], vec!["देखे"], vec!["c", "r", "o", "w", "d"]]);
        assert!(words[1][0].1 < words[1][0].2 && words[1][0].2 <= words[2][0].1 + 1e-9);
    }

    #[test]
    fn wrapping_is_minimal_and_balanced() {
        assert_eq!(wrap(&[5, 5, 5, 5], 1, 100).unwrap().len(), 1);
        assert_eq!(wrap(&[5, 5, 5, 5], 1, 18).unwrap(), [0..2, 2..4]);
        assert!(wrap(&[30], 1, 18).is_none());
        assert!(wrap(&[], 1, 18).is_none());
    }

    #[test]
    fn type_size_falls_back_with_the_terminal() {
        let l = line("We are made of sound and light");
        let pick = |cols, rows| {
            let mut v = LyricsView::default();
            v.layout(&l, cols, rows, false);
            let h = v.hero.unwrap();
            assert!(h.width <= cols, "{} > {cols}", h.width);
            h
        };
        let big = pick(240, 60);
        assert!(big.cells.iter().any(|c| c.shadow));
        let medium = pick(120, 30);
        assert!(medium.cells.iter().all(|c| !c.shadow) && medium.height >= 3);
        assert!(pick(40, 12).height <= 2);
    }

    #[test]
    fn sweep_moves_forward_through_the_line() {
        for slant in [false, true] {
            let mut v = LyricsView::default();
            v.layout(&line("hold on tonight"), 300, 60, slant);
            let h = v.hero.unwrap();
            assert!(h.cells.iter().all(|c| (10.0..=14.0).contains(&c.time)));
            let mut by_x: Vec<_> = h.cells.iter().map(|c| (c.x, c.time)).collect();
            by_x.sort_by_key(|a| a.0);
            assert!(by_x.last().unwrap().1 > by_x[0].1 + 3.0);
        }
    }

    #[test]
    fn other_scripts_use_plain_text() {
        let mut v = LyricsView::default();
        v.layout(&line("केसरिया तेरा इश्क़ है पिया"), 160, 50, false);
        let h = v.hero.take().unwrap();
        assert!(h.height == 1 && h.cells.iter().any(|c| c.sym.chars().count() > 1), "clusters stay whole");
        v.layout(&line("사랑을 했다"), 160, 50, false);
        assert!(v.hero.unwrap().cells.iter().all(|c| c.width == 2));
    }

    #[test]
    fn draws_every_moment_at_every_size() {
        let lyrics = crate::demo::lyrics();
        let audio = AudioFrame { impulse: [1.0; 4], drop: 1.0, ..Default::default() };
        for (cols, rows) in [(200, 50), (80, 24), (12, 5), (3, 2), (0, 0)] {
            let mut v = LyricsView::default();
            for i in 0..200 {
                let mut c = Canvas::new(cols, rows);
                let mut t = TextLayer::default();
                t.reset(cols, rows);
                let ctx = ViewCtx { audio: &audio, scene: SceneKind::Rock, t: i as f64 * 0.5, pos: i as f64 * 0.5, reserved: 2, alpha: 1.0, slant: i % 2 == 0 };
                v.draw(&mut c, &mut t, &lyrics, &ctx);
                v.draw_title(&mut c, &mut t, "Title", "Artist", &ctx);
            }
        }
    }
}
