//! Turns words into drawable letters. Latin letters stand alone. Devanagari has
//! to be shaped: its letters join under one headline, form conjuncts, and carry
//! vowel signs above, below and even in front of them.

use super::type_setter::load;
use compact_str::CompactString;
use fontdue::Font;
use rustybuzz::{Face, UnicodeBuffer};

/// The font for a script whose letters join.
struct Companion {
    covers: fn(char) -> bool,
    font: Font,
    shaper: Face<'static>,
    /// Size that puts its headline at the height of capitals.
    zoom: f32,
}

/// A Latin font with companions for joined scripts that line up with it.
pub struct Type {
    latin: Font,
    others: Vec<Companion>,
    /// Sets everything in capitals.
    pub caps: bool,
    /// Height of a capital in letter sizes.
    pub cap: f32,
}

/// One syllable or letter: the smallest part that is sung and drawn as a unit.
pub struct Cluster {
    pub sym: CompactString,
    pub start: f64,
    /// Width, in letter sizes.
    pub wide: f32,
    /// Glyph and offset from the start of the cluster, in letter sizes.
    glyphs: Vec<(u16, f32, f32)>,
    /// Joined to its neighbours by a headline.
    pub joined: bool,
    /// Companion that draws it, if joined.
    other: usize,
}

/// A drawn cluster. `x` counts from the pen, `up` from the baseline to the top.
pub struct Print {
    pub x: i32,
    pub up: i32,
    pub w: usize,
    pub h: usize,
    pub ink: Vec<u8>,
}

pub fn is_hindi(c: char) -> bool {
    matches!(c, '\u{900}'..='\u{97f}' | '\u{a8e0}'..='\u{a8ff}')
}

pub fn is_gurmukhi(c: char) -> bool {
    matches!(c, '\u{a00}'..='\u{a7f}')
}

/// Scripts whose letters join or stack, which letterspacing would tear apart.
pub fn joins(c: char) -> bool {
    matches!(c, '\u{590}'..='\u{109f}' | '\u{1780}'..='\u{17ff}' | '\u{a8e0}'..='\u{a8ff}' | '\u{fb50}'..='\u{fdff}' | '\u{fe70}'..='\u{feff}')
}

/// Height of a letter, in letter sizes.
fn top(f: &Font, c: char) -> f32 {
    let m = f.metrics(c, 200.0);
    (m.ymin + m.height as i32) as f32 / 200.0
}

impl Type {
    pub fn new(latin: &'static [u8], hindi: &'static [u8]) -> Self {
        let latin = load(latin);
        let cap = top(&latin, 'H');
        Self { latin, others: Vec::new(), caps: true, cap }.with(hindi, is_hindi, 'य')
    }

    /// Add Gurmukhi, the script of Punjabi.
    pub fn and_gurmukhi(self, font: &'static [u8]) -> Self {
        self.with(font, is_gurmukhi, 'ਯ')
    }

    /// `sample` is a letter that reaches up to the headline and no further.
    fn with(mut self, bytes: &'static [u8], covers: fn(char) -> bool, sample: char) -> Self {
        let font = load(bytes);
        let zoom = self.cap / top(&font, sample);
        self.others.push(Companion { covers, font, shaper: Face::from_slice(bytes, 0).expect("bundled font"), zoom });
        self
    }

    /// Whether some of the text needs a companion this type has.
    pub fn joins(&self, s: &str) -> bool {
        s.chars().any(|c| self.others.iter().any(|o| (o.covers)(c)))
    }

    /// `None` if neither font has all the letters.
    pub fn shape(&self, word: &[(CompactString, f64, f64)]) -> Option<Vec<Cluster>> {
        let mut out = Vec::new();
        let mut i = 0;
        while i < word.len() {
            let other = |i: usize| self.others.iter().position(|o| word[i].0.chars().any(o.covers));
            let Some(mine) = other(i) else {
                for c in word[i].0.chars() {
                    let g = self.latin.lookup_glyph_index(c);
                    if g == 0 {
                        return None;
                    }
                    let wide = self.latin.metrics_indexed(g, 100.0).advance_width / 100.0;
                    out.push(Cluster { sym: word[i].0.clone(), start: word[i].1, wide, glyphs: vec![(g, 0.0, 0.0)], joined: false, other: 0 });
                }
                i += 1;
                continue;
            };
            let end = (i..word.len()).find(|j| other(*j) != Some(mine)).unwrap_or(word.len());
            self.shape_run(&word[i..end], mine, &mut out)?;
            i = end;
        }
        Some(out)
    }

    fn shape_run(&self, run: &[(CompactString, f64, f64)], other: usize, out: &mut Vec<Cluster>) -> Option<()> {
        let by = &self.others[other];
        // Where each syllable starts in the text, to find it again afterwards.
        let (mut text, mut starts) = (String::new(), Vec::new());
        for (s, ..) in run {
            starts.push(text.len());
            text.push_str(s);
        }
        let mut b = UnicodeBuffer::new();
        b.push_str(&text);
        b.guess_segment_properties();
        let shaped = rustybuzz::shape(&by.shaper, &[], b);
        let k = by.zoom / by.shaper.units_per_em() as f32;
        let mut last = usize::MAX;
        for (g, p) in shaped.glyph_infos().iter().zip(shaped.glyph_positions()) {
            if g.glyph_id == 0 {
                return None;
            }
            let part = starts.partition_point(|s| *s <= g.cluster as usize) - 1;
            if part != last {
                let (sym, start, _) = &run[part];
                out.push(Cluster { sym: sym.clone(), start: *start, wide: 0.0, glyphs: Vec::new(), joined: true, other });
                last = part;
            }
            let c = out.last_mut()?;
            c.glyphs.push((g.glyph_id as u16, c.wide + p.x_offset as f32 * k, p.y_offset as f32 * k));
            c.wide += p.x_advance as f32 * k;
        }
        Some(())
    }

    /// Draw a cluster in letters of `em` pixels.
    pub fn draw(&self, c: &Cluster, em: f32) -> Print {
        let by = &self.others[c.other];
        let (font, px) = if c.joined { (&by.font, em * by.zoom) } else { (&self.latin, em) };
        let parts: Vec<_> = c
            .glyphs
            .iter()
            .map(|(g, x, y)| {
                let (m, ink) = font.rasterize_indexed(*g, px);
                let x = (x * em).round() as i32 + m.xmin;
                let up = (y * em).round() as i32 + m.ymin + m.height as i32;
                (x, up, m.width, m.height, ink)
            })
            .filter(|p| p.2 > 0 && p.3 > 0)
            .collect();
        let x = parts.iter().map(|p| p.0).min().unwrap_or(0);
        let up = parts.iter().map(|p| p.1).max().unwrap_or(0);
        let w = parts.iter().map(|p| p.0 + p.2 as i32).max().map_or(0, |r| (r - x) as usize);
        let h = parts.iter().map(|p| p.1 - p.3 as i32).min().map_or(0, |d| (up - d) as usize);
        let mut ink = vec![0u8; w * h];
        for (px, pu, pw, _, part) in &parts {
            for (i, a) in part.iter().enumerate() {
                let at = ((up - pu) as usize + i / pw) * w + (px - x) as usize + i % pw;
                ink[at] = ink[at].max(*a);
            }
        }
        Print { x, up, w, h, ink }
    }

    /// How far vowel signs reach above the capitals and below the baseline, in
    /// letter sizes. Latin capitals keep to the space between the two.
    pub fn reach<'a>(&self, clusters: impl Iterator<Item = &'a Cluster>) -> (f32, f32) {
        clusters.filter(|c| c.joined || !self.caps).fold((0.0, 0.0), |(up, down), c| {
            let p = self.draw(c, 100.0);
            let below = p.h as f32 - p.up as f32;
            (f32::max(up, p.up as f32 / 100.0 - self.cap), f32::max(down, below / 100.0))
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use unicode_segmentation::UnicodeSegmentation;

    fn word(s: &str) -> Vec<(CompactString, f64, f64)> {
        s.graphemes(true).enumerate().map(|(i, g)| (g.into(), i as f64, i as f64 + 1.0)).collect()
    }

    fn faces() -> [Type; 2] {
        [
            Type::new(include_bytes!("../../assets/fonts/Anton-Regular.ttf"), include_bytes!("../../assets/fonts/Khand-Bold.ttf")),
            Type::new(include_bytes!("../../assets/fonts/CourierPrime-Bold.ttf"), include_bytes!("../../assets/fonts/VesperLibre-Heavy.ttf")),
        ]
    }

    #[test]
    fn hindi_is_shaped_and_keeps_its_timing() {
        for t in faces() {
            for s in ["हसीं", "दिल", "क्योंकि", "ज़िंदगी", "कहाँ?", "रातें,", "प्रेम", "श्री", "है।", "TALK-रे", "ॐ", "१२३"] {
                let c = t.shape(&word(s)).unwrap_or_else(|| panic!("{s}"));
                assert!(c.windows(2).all(|p| p[0].start <= p[1].start), "{s}");
                assert!(c.iter().all(|c| c.wide >= 0.0) && c.iter().map(|c| c.wide).sum::<f32>() > 0.2, "{s}");
            }
            // The short i is written before the letter it follows in speech.
            let c = &t.shape(&word("दिल")).unwrap()[0];
            assert_eq!(c.sym, "दि");
            assert!(c.glyphs.len() == 2 && c.glyphs[0].1 < c.glyphs[1].1);
            assert!(t.shape(&word("사랑")).is_none());
        }
    }

    #[test]
    fn punjabi_is_shaped_where_there_is_a_font_for_it() {
        let mukta = include_bytes!("../../assets/fonts/Mukta-ExtraBold.ttf");
        let t = Type::new(mukta, mukta).and_gurmukhi(include_bytes!("../../assets/fonts/MuktaMahee-ExtraBold.ttf"));
        for s in ["ਦਿਲ", "ਪੰਜਾਬੀ", "ਨੱਚਦੀ", "ਗੱਡੀ,", "ਤੇਰੇ-दिल", "ਸੋਹਣੀਏ"] {
            let c = t.shape(&word(s)).unwrap_or_else(|| panic!("{s}"));
            assert!(c.windows(2).all(|p| p[0].start <= p[1].start) && c.iter().any(|c| c.joined), "{s}");
        }
        assert!(t.joins("oh ਦਿਲ") && !t.joins("oh dil"));
        assert!(faces()[0].shape(&word("ਦਿਲ")).is_none());
    }

    #[test]
    fn headlines_meet_without_gaps() {
        for t in faces() {
            for em in [24.0, 31.0, 47.0] {
                let c = t.shape(&word("रातमन")).unwrap();
                let mut pen = 0.0f32;
                let mut end = None;
                for c in &c {
                    let p = t.draw(c, em);
                    let x = pen.round() as i32 + p.x;
                    assert!(end.is_none_or(|e| x <= e), "gap before {} at {em}", c.sym);
                    end = Some(x + p.w as i32);
                    pen += c.wide * em;
                }
            }
        }
    }
}
