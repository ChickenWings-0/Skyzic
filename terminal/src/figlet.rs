//! FIGlet font loader (`.flf`) with kerning.

use anyhow::{Context, Result};
use std::{collections::HashMap, sync::OnceLock};
use unicode_normalization::UnicodeNormalization;

#[derive(Debug, Clone)]
pub struct Glyph {
    pub width: usize,
    /// `height` rows of exactly `width` characters.
    pub rows: Vec<Vec<char>>,
}

#[derive(Debug, Clone)]
pub struct Font {
    pub name: String,
    pub height: usize,
    glyphs: HashMap<char, Glyph>,
    /// Slide letters together until they touch.
    kern: bool,
}

impl Font {
    pub fn parse(name: &str, src: &str) -> Result<Self> {
        let mut lines = src.lines();
        let header = lines.next().context("empty font")?;
        let rest = header.strip_prefix("flf2a").context("not a FIGlet font")?;
        let hardblank = rest.chars().next().context("bad header")?;
        let nums: Vec<i32> = rest[hardblank.len_utf8()..].split_whitespace().filter_map(|n| n.parse().ok()).collect();
        let [height, _, _, layout, comments, ..] = nums[..] else { anyhow::bail!("bad header") };
        let height = height.clamp(1, 64) as usize;
        let mut lines = lines.skip(comments.max(0) as usize);

        let mut read = |code: char| -> Option<(char, Glyph)> {
            let mut rows = Vec::with_capacity(height);
            for _ in 0..height {
                let l = lines.next()?.trim_end();
                let end = l.chars().next_back()?;
                rows.push(l.trim_end_matches(end).replace(hardblank, " ").chars().collect::<Vec<_>>());
            }
            let width = rows.iter().map(Vec::len).max().unwrap_or(0);
            rows.iter_mut().for_each(|r| r.resize(width, ' '));
            Some((code, Glyph { width, rows }))
        };
        let glyphs: HashMap<char, Glyph> = (32u8..=126).map_while(|c| read(c as char)).collect();
        anyhow::ensure!(glyphs.contains_key(&'A'), "font has no letters");
        let mut font = Self { name: name.into(), height, glyphs, kern: layout >= 0 };
        font.trim_blank_rows();
        Ok(font)
    }

    /// Drop rows that are empty in every glyph.
    fn trim_blank_rows(&mut self) {
        let used = |r: usize| self.glyphs.values().any(|g| g.rows[r].iter().any(|c| *c != ' '));
        let keep: Vec<usize> = (0..self.height).filter(|r| used(*r)).collect();
        let (Some(&a), Some(&b)) = (keep.first(), keep.last()) else { return };
        for g in self.glyphs.values_mut() {
            g.rows = g.rows[a..=b].to_vec();
        }
        self.height = b - a + 1;
    }

    pub fn glyph(&self, c: char) -> Option<&Glyph> {
        self.glyphs.get(&c)
    }

    pub fn space(&self) -> usize {
        self.glyphs.get(&' ').map_or(2, |g| g.width).clamp(2, 5)
    }

    /// Lay out a word: glyph x positions and the total width.
    /// `None` if any character is missing from the font.
    pub fn layout(&self, word: &str) -> Option<(Vec<(usize, &Glyph)>, usize)> {
        let mut out: Vec<(usize, &Glyph)> = Vec::new();
        // Right edge reached so far on each row.
        let mut edge = vec![0usize; self.height];
        let mut width = 0;
        for c in word.chars() {
            let g = self.glyph(c)?;
            let mut x = width;
            if self.kern && width > 0 {
                let gap = (0..self.height)
                    .filter_map(|r| g.rows[r].iter().position(|c| *c != ' ').map(|p| (width + p).saturating_sub(edge[r])))
                    .min()
                    .unwrap_or(0);
                x = width - gap.min(width).min(g.width);
            }
            for r in 0..self.height {
                if let Some(p) = g.rows[r].iter().rposition(|c| *c != ' ') {
                    edge[r] = edge[r].max(x + p + 1);
                }
            }
            width = width.max(x + g.width);
            out.push((x, g));
        }
        Some((out, width))
    }
}

/// Map text onto what FIGlet fonts contain: typographic punctuation to ASCII and
/// accented Latin letters to their base. Other scripts are left as they are.
pub fn asciify(s: &str) -> String {
    s.nfd()
        .filter(|c| !('\u{300}'..='\u{36f}').contains(c))
        .map(|c| match c {
            '‘' | '’' | '‛' | 'ʼ' | '′' => '\'',
            '“' | '”' | '″' | '«' | '»' => '"',
            '–' | '—' | '‐' | '−' => '-',
            '\u{a0}' => ' ',
            'ø' => 'o',
            'Ø' => 'O',
            'ı' => 'i',
            'ł' => 'l',
            'Ł' => 'L',
            '¿' => '?',
            '¡' => '!',
            c => c,
        })
        .collect::<String>()
        .replace('…', "...")
        .replace('ß', "ss")
        .replace('æ', "ae")
}

pub struct Fonts {
    pub block: Font,
    pub slant: Font,
    pub compact: Font,
}

pub fn fonts() -> &'static Fonts {
    static FONTS: OnceLock<Fonts> = OnceLock::new();
    FONTS.get_or_init(|| {
        let load = |n: &str, s: &str| Font::parse(n, s).expect("bundled font");
        Fonts {
            block: load("block", include_str!("../assets/fonts/ansi_shadow.flf")),
            slant: load("slant", include_str!("../assets/fonts/slant.flf")),
            compact: load("compact", include_str!("../assets/fonts/compact.flf")),
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn render(f: &Font, s: &str) -> Vec<String> {
        let (glyphs, w) = f.layout(s).unwrap();
        let mut rows = vec![vec![' '; w]; f.height];
        for (x, g) in glyphs {
            for (r, row) in g.rows.iter().enumerate() {
                for (i, c) in row.iter().enumerate().filter(|(_, c)| **c != ' ') {
                    assert_eq!(rows[r][x + i], ' ', "{}: glyphs overlap in {s}", f.name);
                    rows[r][x + i] = *c;
                }
            }
        }
        rows.into_iter().map(|r| r.into_iter().collect()).collect()
    }

    #[test]
    fn bundled_fonts_cover_ascii() {
        let f = fonts();
        for font in [&f.block, &f.slant, &f.compact] {
            for c in ' '..='~' {
                assert!(font.glyph(c).is_some(), "{} lacks {c:?}", font.name);
            }
            assert!(font.glyph('A').unwrap().width > 1);
            println!("{} (height {})\n{}", font.name, font.height, render(font, "Karaoke,isn't it?").join("\n"));
        }
        assert_eq!(f.compact.height, 3);
    }

    #[test]
    fn unknown_scripts_are_refused() {
        assert!(fonts().block.layout("केसरिया").is_none());
        assert!(fonts().block.layout(&asciify("Déjà—“vu”…")).is_some());
    }
}
