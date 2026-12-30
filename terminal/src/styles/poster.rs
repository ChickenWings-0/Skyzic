//! Sets a line of lyrics like a gig poster: every row is blown up until it fills
//! the column, so short rows shout and long ones hold the block together.

use super::{
    duo::{Duo, Tone},
    plate::{Place, Sprite},
    shape::{Cluster, Type},
    type_setter::{Block, Limits, Words, plain},
};
use crate::{lyrics::Line, ui::lyrics_view::visual_words};
use std::ops::Range;
use unicode_normalization::UnicodeNormalization;

/// Width of a space in letter sizes.
const SPACE: f32 = 0.20;
/// Hindi letters fill their width up to the headline's ends, so words need more.
const WIDE_SPACE: f32 = 0.32;

pub struct Glyph {
    /// Top left corner in pixels, relative to the block.
    pub x: i32,
    pub y: i32,
    pub w: usize,
    pub h: usize,
    ink: Vec<u8>,
    shape: Sprite,
    /// Moment it is sung.
    pub start: f64,
    pub row: usize,
    pub word: usize,
    /// Middle of its space.
    pub mid: f32,
    /// Shares a headline with its neighbours, so they have to move together.
    pub joined: bool,
}

/// `top` and `base` enclose the ink, with any signs above and below the letters.
pub struct Row {
    pub x1: i32,
    pub top: i32,
    pub base: i32,
}

#[derive(Default)]
pub struct Poster {
    pub glyphs: Vec<Glyph>,
    pub rows: Vec<Row>,
    pub w: i32,
    pub h: i32,
    /// The word that gets printed in reverse.
    pub star: Option<usize>,
    /// Terminal text, for scripts the font lacks and for small windows.
    pub cells: Option<Block>,
}

pub struct Column {
    pub width: f32,
    pub height: f32,
    /// Largest and smallest height of a capital.
    pub max: f32,
    pub min: f32,
    /// Space between rows.
    pub gap: f32,
    /// All rows in one size and centred, instead of each filling the column.
    pub even: bool,
}

/// Size of a word in heights of a capital: its width, and how far it reaches
/// above and below the capitals.
#[derive(Clone, Copy, Debug)]
pub struct Extent {
    pub wide: f32,
    pub up: f32,
    pub down: f32,
}

/// Sizes of the words of a line and the space between them, or `None` if the
/// font cannot draw it.
pub fn measure(face: &Type, line: &Line) -> Option<(Vec<Extent>, f32)> {
    let words: Vec<Vec<Cluster>> = Poster::words(face, line).iter().map(|w| face.shape(w)).collect::<Option<_>>()?;
    let space = if words.iter().flatten().any(|c| c.joined) { WIDE_SPACE } else { SPACE };
    let size = |w: &Vec<Cluster>| {
        let (up, down) = face.reach(w.iter());
        Extent { wide: w.iter().map(|c| c.wide).sum::<f32>() / face.cap, up: up / face.cap, down: down / face.cap }
    };
    Some((words.iter().map(size).collect(), space / face.cap))
}

impl Poster {
    fn words(face: &Type, line: &Line) -> Words {
        let mut words = visual_words(line);
        for w in &mut words {
            for (s, ..) in w.iter_mut() {
                *s = if face.caps { s.to_uppercase() } else { s.clone() }.nfc().map(plain).collect::<String>().into();
            }
        }
        words
    }

    pub fn set(face: &Type, line: &Line, c: &Column) -> Self {
        let words = Self::words(face, line);
        if words.is_empty() {
            return Self::default();
        }
        let shaped: Option<Vec<_>> = words.iter().map(|w| face.shape(w)).collect();
        if let Some(p) = shaped.and_then(|w| Self::drawn(face, &w, c)) {
            return p;
        }
        let b = Block::typed(&words, &Limits { width: c.width, height: c.height, max: 0.0, min: 0.0, lead: 1.0, right: false });
        Self { w: b.w, h: b.h, cells: Some(b), ..Self::default() }
    }

    fn drawn(face: &Type, words: &[Vec<Cluster>], c: &Column) -> Option<Self> {
        let wide: Vec<f32> = words.iter().map(|w| w.iter().map(|c| c.wide).sum()).collect();
        let reach: Vec<(f32, f32)> = words.iter().map(|w| face.reach(w.iter())).collect();
        let space = if words.iter().flatten().any(|c| c.joined) { WIDE_SPACE } else { SPACE };
        let len = |r: &Range<usize>| wide[r.clone()].iter().sum::<f32>() + space * (r.len() - 1) as f32;
        // Height of a row, as a multiple of its capitals.
        let tall = |r: &Range<usize>| {
            let (up, down) = reach[r.clone()].iter().fold((0.0, 0.0), |a: (f32, f32), b| (a.0.max(b.0), a.1.max(b.1)));
            (up / face.cap, down / face.cap)
        };
        let mut best: Option<(f32, Vec<Range<usize>>, Vec<f32>)> = None;
        for n in 1..=words.len().min(if c.even { 5 } else { 4 }) {
            let rows = split(&wide, n);
            let size: Vec<f32> = rows.iter().map(|r| 1.0 + tall(r).0 + tall(r).1).collect();
            // Fill the column, but keep any row from dwarfing the others.
            let mut caps: Vec<f32> = rows.iter().zip(&size).map(|(r, s)| (c.width / len(r) * face.cap).min(c.max / s)).collect();
            let low = caps.iter().copied().fold(f32::MAX, f32::min);
            let gaps = c.gap * (n - 1) as f32;
            for v in &mut caps {
                *v = v.min(if c.even { low } else { low * 2.3 });
            }
            let k = ((c.height - gaps) / caps.iter().zip(&size).map(|(v, s)| v * s).sum::<f32>()).min(1.0);
            // Even heights put baselines on the edge of a quarter block.
            let caps: Vec<f32> = caps.iter().map(|v| (v * k / 2.0).floor() * 2.0).collect();
            if caps.iter().any(|v| v.is_nan() || *v < c.min) {
                continue;
            }
            let area = rows.iter().zip(&caps).map(|(r, v)| len(r) * v * v).sum::<f32>();
            if best.as_ref().is_none_or(|b| area > b.0) {
                best = Some((area, rows, caps));
            }
        }
        let (_, rows, caps) = best?;
        // Scaled rows shrink together, so they still share both edges.
        let full = rows.iter().zip(&caps).map(|(r, v)| len(r) * v / face.cap).fold(0.0, f32::max);
        let mut p = Self { star: star(words), ..Self::default() };
        let mut top = 0;
        let mut widths = Vec::new();
        for (ri, (r, cap)) in rows.iter().zip(&caps).enumerate() {
            let em = cap / face.cap;
            let (up, down) = tall(r);
            let line = top + (cap * up) as i32 / 2 * 2 + *cap as i32;
            let joined = words[r.clone()].iter().flatten().any(|c| c.joined);
            let count = if joined { r.len() - 1 } else { words[r.clone()].iter().map(Vec::len).sum::<usize>() + r.len() - 1 };
            // Rounding losses go back between the letters, or only between the
            // words where a headline must not break.
            let spare = full - len(r) * em;
            let track = if count > 0 && spare < em * 0.05 * count as f32 { spare / count as f32 } else { 0.0 };
            let mut x = 0.0f32;
            for (wi, word) in r.clone().zip(&words[r.clone()]) {
                for c in word {
                    let d = face.draw(c, em);
                    let wide = c.wide * em;
                    if d.w > 0 {
                        let shape = Sprite::new(d.w, d.h, d.ink.iter().map(|a| [255, *a]));
                        p.glyphs.push(Glyph {
                            x: x.round() as i32 + d.x,
                            y: line - d.up,
                            w: d.w,
                            h: d.h,
                            ink: d.ink,
                            shape,
                            start: c.start,
                            row: ri,
                            word: wi,
                            mid: x + wide * 0.5,
                            joined: c.joined,
                        });
                    }
                    x += wide + if joined { 0.0 } else { track };
                }
                x += space * em + track;
            }
            let x1 = (x - space * em - track * if joined { 1.0 } else { 2.0 }).round() as i32;
            let base = line + (cap * down / 2.0).ceil() as i32 * 2;
            p.rows.push(Row { x1, top, base });
            widths.push(x1);
            p.w = p.w.max(x1);
            p.h = base;
            top = base + (c.gap / 2.0).round() as i32 * 2;
        }
        if c.even {
            for g in &mut p.glyphs {
                let shift = (p.w - widths[g.row]) / 2;
                g.x += shift;
                g.mid += shift as f32;
            }
        }
        Some(p)
    }
}

/// Cut words into `n` rows of similar length.
pub(super) fn split(wide: &[f32], n: usize) -> Vec<Range<usize>> {
    let m = wide.len();
    let cost = |a: usize, b: usize| (wide[a..b].iter().sum::<f32>() + SPACE * (b - a - 1) as f32).powi(2);
    // best[k][i]: cheapest way to set the first i words in k rows.
    let mut best = vec![vec![(f32::MAX, 0); m + 1]; n + 1];
    best[0][0].0 = 0.0;
    for k in 1..=n {
        for i in k..=m {
            for j in k - 1..i {
                let c = best[k - 1][j].0 + cost(j, i);
                if best[k - 1][j].0 < f32::MAX && c < best[k][i].0 {
                    best[k][i] = (c, j);
                }
            }
        }
    }
    let (mut rows, mut i) = (Vec::new(), m);
    for k in (1..=n).rev() {
        let j = best[k][i].1;
        rows.push(j..i);
        i = j;
    }
    rows.reverse();
    rows
}

/// The longest word of a line stands out, unless there is nothing to stand out from.
fn star(words: &[Vec<Cluster>]) -> Option<usize> {
    let len = |i: &usize| words[*i].len();
    // A Hindi syllable holds two or three Latin letters' worth.
    let long = |i: &usize| len(i) >= if words[*i].iter().any(|c| c.joined) { 3 } else { 4 };
    (0..words.len()).rev().max_by_key(len).filter(|i| words.len() >= 3 && long(i))
}

impl Glyph {
    /// Coverage of every pixel, `w` to a row, for canvases other than `Duo`.
    pub fn ink(&self) -> &[u8] {
        &self.ink
    }

    /// Print at its place in a block at (`ox`, `oy`), pixel for pixel.
    pub fn print(&self, d: &mut Duo, [ox, oy]: [i32; 2], t: Tone, alpha: f32) {
        for (i, a) in self.ink.iter().enumerate().filter(|(_, a)| **a > 0) {
            let a = (*a as f32 / 255.0 * 1.2).min(1.0) * alpha;
            let (x, y) = (ox + self.x + (i % self.w) as i32, oy + self.y + (i / self.w) as i32);
            d.v.blend(x, y, t.0, a);
            d.k.blend(x, y, t.1, a);
        }
    }

    /// Print enlarged by `k` about its middle.
    pub fn stamp(&self, d: &mut Duo, [ox, oy]: [i32; 2], k: f32, angle: f32, t: Tone, alpha: f32) {
        let (x, y) = self.middle();
        self.place(d, (ox as f32 + x, oy as f32 + y), k, angle, t, alpha);
    }

    /// The middle of its ink, relative to the block.
    pub fn middle(&self) -> (f32, f32) {
        (self.x as f32 + self.w as f32 * 0.5, self.y as f32 + self.h as f32 * 0.5)
    }

    /// Print anywhere, at any size, by its middle.
    pub fn place(&self, d: &mut Duo, (x, y): (f32, f32), k: f32, angle: f32, t: Tone, alpha: f32) {
        d.sprite(&self.shape, Place { x, y, size: self.h as f32 * k, angle, flip: false }, alpha, t.1, |_| t.0);
    }

    /// Print as shards of about `size` pixels, each moved by `f(shard)`.
    pub fn shatter(&self, d: &mut Duo, [ox, oy]: [i32; 2], size: usize, t: Tone, alpha: f32, f: impl Fn(i32) -> (i32, i32)) {
        let size = size.max(2);
        for (i, a) in self.ink.iter().enumerate().filter(|(_, a)| **a > 90) {
            let (x, y) = (i % self.w, i / self.w);
            // Slanted cuts look like broken glass rather than tiles.
            let shard = ((x + y / 2) / size) as i32 * 31 + ((y + 200 - x / 3) / size) as i32;
            let (dx, dy) = f(shard);
            let (x, y) = (ox + self.x + x as i32 + dx, oy + self.y + y as i32 + dy);
            let a = (*a as f32 / 255.0) * alpha;
            d.v.blend(x, y, t.0, a);
            d.k.blend(x, y, t.1, a);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lyrics::fill_words;

    fn poster(text: &str, width: f32, height: f32) -> Poster {
        let font = Type::new(include_bytes!("../../assets/fonts/Anton-Regular.ttf"), include_bytes!("../../assets/fonts/Khand-Bold.ttf"));
        let mut l = vec![Line { start: 10.0, end: 14.0, text: text.into(), words: vec![] }];
        fill_words(&mut l);
        Poster::set(&font, &l[0], &Column { width, height, max: height * 0.6, min: 10.0, gap: 6.0, even: false })
    }

    #[test]
    fn rows_fill_the_column() {
        for text in ["Jump", "We’re made of sound and light", "Around the world, around the world tonight, señor", "No"] {
            let p = poster(text, 220.0, 100.0);
            assert!(p.cells.is_none(), "{text}");
            assert!(p.w <= 222 && p.h <= 100, "{text}: {}x{}", p.w, p.h);
            assert!(p.glyphs.windows(2).all(|g| g[0].start <= g[1].start));
            assert!(p.w >= 200 || p.h >= 56, "{text}: {}x{} leaves the column empty", p.w, p.h);
        }
    }

    #[test]
    fn hindi_is_drawn_large_with_room_for_its_signs() {
        for text in ["ये हसीं रातें, दिल है जवाँ, तुम हो कहाँ?", "ये सारे TALK-TALK, SM करे KNOCK-KNOCK", "केसरिया तेरा इश्क़ है पिया"] {
            let p = poster(text, 220.0, 100.0);
            assert!(p.cells.is_none() && p.w <= 224 && p.h <= 100, "{text}: {}x{}", p.w, p.h);
            for g in &p.glyphs {
                let row = &p.rows[g.row];
                assert!(g.y >= row.top - 2 && g.joined <= (g.y + g.h as i32 <= row.base + 2), "{text}: ink leaves its row");
            }
        }
    }

    #[test]
    fn one_word_is_printed_in_reverse() {
        assert_eq!(poster("We are electric tonight", 220.0, 100.0).star, Some(2));
        assert_eq!(poster("Hey you", 220.0, 100.0).star, None);
    }

    #[test]
    fn other_scripts_and_small_windows_use_terminal_text() {
        assert!(poster("사랑해 널", 220.0, 100.0).cells.is_some());
        assert!(poster("We are made of sound and light", 40.0, 16.0).cells.is_some());
        assert!(poster("", 220.0, 100.0).glyphs.is_empty());
    }
}
