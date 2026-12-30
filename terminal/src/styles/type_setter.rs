//! Sets lines of large type from a real font, with the moment each letter is
//! sung. Scripts the font lacks, and small windows, use terminal text instead.

use super::{
    plate::Plate,
    shape::{Cluster, Type, joins},
};
use crate::{
    lyrics::Line,
    ui::lyrics_view::{visual_words, whole_words, wrap},
};
use compact_str::CompactString;
use fontdue::{Font, FontSettings};
use unicode_normalization::UnicodeNormalization;
use unicode_width::UnicodeWidthStr;

pub struct Letter {
    /// Top left corner in pixels, relative to the block.
    pub x: i32,
    pub y: i32,
    pub w: usize,
    /// Font coverage, or empty for a letter drawn by the terminal.
    ink: Vec<u8>,
    pub sym: CompactString,
    /// Moment it is sung.
    pub start: f64,
    /// Middle of its space, and its baseline.
    pub mid: i32,
    pub base: i32,
    pub word: usize,
    /// Where a caret stands after it.
    pub end: i32,
}

/// A line of type, ready to draw.
#[derive(Default)]
pub struct Block {
    pub letters: Vec<Letter>,
    pub w: i32,
    pub h: i32,
    /// Letter size in pixels.
    pub em: f32,
    /// How far vowel signs reach above the capitals and below the baseline, in
    /// letter sizes, for scripts that have them.
    pub signs: Option<(f32, f32)>,
    /// Uses terminal text rather than drawn letters.
    pub cells: bool,
}

pub struct Limits {
    pub width: f32,
    pub height: f32,
    /// Largest and smallest letter size, in pixels.
    pub max: f32,
    pub min: f32,
    /// Distance between rows, in letter sizes.
    pub lead: f32,
    pub right: bool,
}

pub fn load(bytes: &[u8]) -> Font {
    Font::from_bytes(bytes, FontSettings::default()).expect("bundled font")
}

pub(super) type Words = Vec<Vec<(CompactString, f64, f64)>>;

impl Block {
    pub fn set(face: &Type, line: &Line, l: &Limits) -> Self {
        let mut words = visual_words(line);
        for w in &mut words {
            for (s, ..) in w.iter_mut() {
                *s = s.to_uppercase().nfc().map(plain).collect::<String>().into();
            }
        }
        if words.is_empty() {
            return Self::default();
        }
        let shaped: Option<Vec<_>> = words.iter().map(|w| face.shape(w)).collect();
        shaped
            .and_then(|w| if w.iter().flatten().any(|c| c.joined) { Self::joined(face, &w, l) } else { Self::drawn(face, &w, l) })
            .unwrap_or_else(|| Self::typed(&words, l))
    }

    /// Lines with joined scripts: every syllable as wide as it is, no grid.
    fn joined(face: &Type, words: &[Vec<Cluster>], l: &Limits) -> Option<Self> {
        let wide: Vec<f32> = words.iter().map(|w| w.iter().map(|c| c.wide).sum()).collect();
        let (up, down) = face.reach(words.iter().flatten());
        const SPACE: f32 = 0.34;
        let mut em = (l.max / 2.0).floor() * 2.0;
        while em >= l.min {
            let count: Vec<usize> = wide.iter().map(|w| (w * em).ceil() as usize).collect();
            let space = (SPACE * em) as usize;
            let even = |v: f32| (v * em / 2.0).ceil() as i32 * 2;
            let (cap, over, under) = (even(face.cap), even(up), even(down));
            let lead = even(l.lead).max(cap + over + under + 2);
            if let Some(rows) = wrap(&count, space, l.width as usize).filter(|r| {
                r.len() <= 4 && ((r.len() as i32 - 1) * lead + cap + over + under) as f32 <= l.height
            }) {
                let len = |r: &std::ops::Range<usize>| count[r.clone()].iter().sum::<usize>() + space * (r.len() - 1);
                let widest = rows.iter().map(len).max()?;
                let h = (rows.len() as i32 - 1) * lead + cap + over + under;
                let mut b = Self { w: widest as i32, h, em, signs: Some((up, down)), ..Self::default() };
                for (ri, r) in rows.iter().enumerate() {
                    let mut left = if l.right { widest - len(r) } else { 0 };
                    let base = over + cap + ri as i32 * lead;
                    for wi in r.clone() {
                        let mut x = left as f32;
                        for c in &words[wi] {
                            let d = face.draw(c, em);
                            let next = x + c.wide * em;
                            b.letters.push(Letter {
                                x: x.round() as i32 + d.x,
                                y: base - d.up,
                                w: d.w,
                                ink: d.ink,
                                sym: c.sym.clone(),
                                start: c.start,
                                mid: ((x + next) * 0.5) as i32,
                                base,
                                word: wi,
                                end: next as i32 + 2,
                            });
                            x = next;
                        }
                        left += count[wi] + space;
                    }
                }
                return Some(b);
            }
            em -= 2.0;
        }
        None
    }

    /// The largest size whose rows fit.
    fn drawn(face: &Type, words: &[Vec<Cluster>], l: &Limits) -> Option<Self> {
        let count: Vec<usize> = words.iter().map(Vec::len).collect();
        // Whole cells per letter, so every copy of a letter looks the same.
        let ratio = words[0][0].wide;
        let mut step = (l.max * ratio / 2.0).floor() as usize * 2;
        while step as f32 / ratio >= l.min && step >= 2 {
            let em = step as f32 / ratio;
            let rows = wrap(&count, 1, (l.width / step as f32) as usize);
            let lead = (em * l.lead / 2.0).round() as i32 * 2;
            // Even, so baselines fall on the edge of a quarter block.
            let cap = (em * 0.30).ceil() as i32 * 2;
            if let Some(rows) = rows.filter(|r| r.len() <= 4 && ((r.len() as i32 - 1) * lead + cap) as f32 <= l.height) {
                let len = |r: &std::ops::Range<usize>| count[r.clone()].iter().sum::<usize>() + r.len() - 1;
                let widest = rows.iter().map(len).max()?;
                let mut b = Self { w: (widest * step) as i32, h: (rows.len() as i32 - 1) * lead + cap, em, ..Self::default() };
                for (ri, r) in rows.iter().enumerate() {
                    let mut x = if l.right { (widest - len(r)) * step } else { 0 } as i32;
                    let base = cap + ri as i32 * lead;
                    for (wi, word) in r.clone().zip(&words[r.clone()]) {
                        for c in word {
                            let d = face.draw(c, em);
                            let mid = x + step as i32 / 2;
                            b.letters.push(Letter {
                                x: x + d.x,
                                y: base - d.up,
                                w: d.w,
                                ink: d.ink,
                                sym: c.sym.clone(),
                                start: c.start,
                                mid,
                                base,
                                word: wi,
                                end: mid + (em * 0.36) as i32,
                            });
                            x += step as i32;
                        }
                        x += step as i32;
                    }
                }
                return Some(b);
            }
            step -= 2;
        }
        None
    }

    /// Terminal text, letterspaced when there is room.
    pub(super) fn typed(words: &Words, l: &Limits) -> Self {
        let words = &whole_words(words.clone());
        let max = (l.width / 2.0).max(1.0) as usize;
        let max_rows = (l.height / 8.0).max(1.0) as usize;
        // Spacing would tear joined scripts apart.
        let whole = words.iter().flatten().any(|(s, ..)| s.chars().any(joins));
        for gap in if whole { [0usize, 0] } else { [1, 0] } {
            let widths: Vec<usize> = words.iter().map(|w| w.iter().map(|(s, ..)| s.width() + gap).sum::<usize>() - gap).collect();
            // Terminals let some letters of these scripts run past their cells.
            let space = 1 + 2 * gap + whole as usize;
            let rows = match wrap(&widths, space, max) {
                Some(r) if r.len() <= max_rows.min(4) || gap == 0 => r,
                _ if gap == 1 => continue,
                _ => std::iter::once(0..words.len()).collect(),
            };
            let len = |r: &std::ops::Range<usize>| widths[r.clone()].iter().sum::<usize>() + space * r.len().saturating_sub(1);
            let widest = rows.iter().map(len).max().unwrap_or(0);
            let mut b = Self { w: widest as i32 * 2, h: rows.len() as i32 * 8 - 4, em: 15.0, cells: true, ..Self::default() };
            for (y, r) in rows.iter().enumerate() {
                let mut x = if l.right { widest - len(r) } else { 0 };
                for (wi, word) in r.clone().zip(&words[r.clone()]) {
                    for (s, start, _) in word {
                        let (w, sym) = (s.width(), s.clone());
                        let (x2, y2) = (x as i32 * 2, y as i32 * 8);
                        b.letters.push(Letter { x: x2, y: y2, w: w * 2, ink: Vec::new(), sym, start: *start, mid: x2 + w as i32, base: y2 + 4, word: wi, end: x2 + w as i32 * 2 });
                        x += w + gap;
                    }
                    x = x - gap + space;
                }
            }
            return b;
        }
        Self::default()
    }
}

impl Letter {
    /// Print the letter onto the plate at its place in a block at (`ox`, `oy`).
    pub fn print(&self, p: &mut Plate, ox: i32, oy: i32, value: f32, alpha: f32) {
        for (i, a) in self.ink.iter().enumerate().filter(|(_, a)| **a > 0) {
            // A little gain keeps thin strokes solid.
            let a = (*a as f32 / 255.0 * 1.25).min(1.0);
            p.blend(ox + self.x + (i % self.w) as i32, oy + self.y + (i / self.w) as i32, value, a * alpha);
        }
    }
}

pub(super) fn plain(c: char) -> char {
    match c {
        '\u{2019}' | '\u{2bc}' | '\u{2032}' => '\'',
        '\u{a0}' => ' ',
        c => c,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lyrics::fill_words;

    fn block(text: &str, width: f32, height: f32) -> Block {
        let font = Type::new(include_bytes!("../../assets/fonts/CourierPrime-Bold.ttf"), include_bytes!("../../assets/fonts/VesperLibre-Heavy.ttf"));
        let mut l = vec![Line { start: 10.0, end: 14.0, text: text.into(), words: vec![] }];
        fill_words(&mut l);
        Block::set(&font, &l[0], &Limits { width, height, max: 60.0, min: 20.0, lead: 0.86, right: true })
    }

    #[test]
    fn large_type_fits_and_follows_the_singing() {
        let b = block("We’re made of sound, señor", 220.0, 100.0);
        assert!(!b.cells && b.w <= 220 && b.h <= 100);
        assert_eq!(b.letters.len(), 22);
        assert!(b.letters.windows(2).all(|p| p[0].start <= p[1].start));
        assert!(b.letters.iter().all(|l| l.x >= -2 && l.x + l.w as i32 <= b.w + 2));
    }

    #[test]
    fn other_scripts_and_small_windows_use_terminal_text() {
        assert!(block("사랑해 널", 220.0, 100.0).cells);
        let hindi = block("केसरिया तेरा इश्क़ है पिया", 220.0, 100.0);
        assert!(!hindi.cells && hindi.w <= 220 && hindi.h <= 100);
        assert!(hindi.letters.iter().all(|l| l.y >= -2));
        let small = block("We are made of sound and light", 60.0, 30.0);
        assert!(small.cells && small.w <= 60);
        assert!(block("♪", 220.0, 100.0).letters.len() == 1);
    }
}
