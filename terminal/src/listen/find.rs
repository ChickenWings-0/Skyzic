//! Finds the words of a song in what the net has heard.

use super::{
    net::{BLANK, RATE, SOUNDS, STEP},
    sounds::SPACE,
};
use rayon::prelude::*;

/// Seconds from one row of sounds to the next.
pub const ROW: f64 = STEP as f64 / RATE as f64;
/// The net names a sound this long after it begins.
const LATE: f64 = 0.025;
const NEVER: f32 = -1e9;

pub type Row = [f32; SOUNDS];

/// What the net heard, by the time in the song as the player tells it.
#[derive(Default)]
pub struct Tape {
    rows: Vec<Row>,
    heard: Vec<bool>,
}

impl Tape {
    pub fn put(&mut self, at: usize, rows: &[Row]) {
        // Nobody listens to one track for longer than three hours.
        if at + rows.len() > (3.0 * 3600.0 / ROW) as usize {
            return;
        }
        if self.rows.len() < at + rows.len() {
            self.rows.resize(at + rows.len(), [0.0; SOUNDS]);
            self.heard.resize(at + rows.len(), false);
        }
        self.rows[at..at + rows.len()].copy_from_slice(rows);
        self.heard[at..at + rows.len()].fill(true);
    }

    #[cfg(test)]
    pub fn rows(&self) -> &[Row] {
        &self.rows
    }

    fn len(&self) -> usize {
        self.rows.len()
    }

    pub fn has(&self, a: usize, b: usize) -> bool {
        b <= self.heard.len() && a < b && self.heard[a..b].iter().all(|h| *h)
    }

    pub fn count(&self) -> usize {
        self.heard.iter().filter(|h| **h).count()
    }
}

/// Two rows from two views of the same voice, joined.
pub fn join(a: &Row, b: &Row) -> Row {
    let floor = |v: f32| (v.exp() + 1e-4).ln();
    std::array::from_fn(|i| 0.5 * (floor(a[i]) + floor(b[i])))
}

/// One line to look for: the sounds of its words and when each is expected.
pub struct Wanted {
    pub words: Vec<Vec<u8>>,
    pub starts: Vec<f64>,
}

impl Wanted {
    fn sounds(&self) -> Vec<u8> {
        let mut out = Vec::new();
        for w in &self.words {
            if !out.is_empty() {
                out.push(SPACE);
            }
            out.extend(w);
        }
        out
    }
}

/// How far the song in the player runs behind the lyrics, and how sure that is.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Shift {
    pub by: f64,
    /// How much better it explains what was heard than any other shift.
    pub margin: f32,
}

/// Every line is looked for everywhere; then all of them vote for one shift.
/// `likely` is where it should be, judging by the length of the recording.
pub fn shift(tape: &Tape, lines: &[Wanted], reach: (f64, f64), likely: Option<(f64, f64)>) -> Option<Shift> {
    let t = tape.len();
    let total = tape.count();
    if total < (8.0 / ROW) as usize {
        return None;
    }
    // What the net says all the time tells nothing: take half of its habit away.
    let mut habit = [0.0f32; SOUNDS];
    for (r, _) in tape.rows.iter().zip(&tape.heard).filter(|(_, h)| **h) {
        habit.iter_mut().zip(r).for_each(|(a, b)| *a += b.exp());
    }
    let habit = habit.map(|v| 0.5 * (v / total as f32 + 1e-7).ln());
    let odds: Vec<Row> = tape
        .rows
        .par_iter()
        .map(|r| {
            let r: Row = std::array::from_fn(|i| r[i] - habit[i]);
            let top = r.iter().fold(f32::MIN, |a, b| a.max(*b));
            let sum = top + r.iter().map(|v| (v - top).exp()).sum::<f32>().ln();
            let r = r.map(|v| ((v - sum).exp() + 1e-3).ln());
            let top = r.iter().fold(f32::MIN, |a, b| a.max(*b));
            r.map(|v| v - top)
        })
        .collect();
    let (lo, hi) = ((reach.0 / ROW).round() as isize, (reach.1 / ROW).round() as isize);
    let near = (0.3 / ROW).round() as usize;
    let votes: Vec<Vec<f32>> = lines
        .par_iter()
        .filter(|l| l.words.iter().map(Vec::len).sum::<usize>() >= 5)
        .map(|l| {
            let sounds = l.sounds();
            let fit = spot(&odds, &tape.heard, &sounds);
            let top = fit.iter().fold(NEVER, |a, b| a.max(*b));
            // Chance of each moment to be the start of this line.
            const TRUST: f32 = 0.45;
            let sum: f32 = fit.iter().map(|v| ((v - top) * TRUST).exp()).sum();
            let p: Vec<f32> = fit.iter().map(|v| if *v > NEVER * 0.5 { ((v - top) * TRUST).exp() / sum } else { 0.0 }).collect();
            let best = widest(&p, near);
            let at = (l.starts[0] / ROW).round() as isize;
            // At least this long must have been heard for the line to be missed.
            let long = ((l.starts[l.starts.len() - 1] - l.starts[0]) / ROW) as usize + (0.4 / ROW) as usize;
            (lo..=hi)
                .map(|d| {
                    let i = at + d;
                    if i < 0 || !tape.has(i as usize, i as usize + long) {
                        return 0.0;
                    }
                    // A line may well have been misheard.
                    (0.85 * best[i as usize] * total as f32 + 0.15).ln()
                })
                .collect()
        })
        .collect();
    if votes.is_empty() || t == 0 {
        return None;
    }
    let sums: Vec<f32> = (0..(hi - lo + 1) as usize)
        .map(|k| {
            let by = (k as isize + lo) as f64 * ROW;
            let odd = likely.is_some_and(|l| by < l.0 || by > l.1);
            votes.iter().map(|v| v[k]).sum::<f32>() - by.abs() as f32 / 15.0 - if odd { 4.0 } else { 0.0 }
        })
        .collect();
    let (k, best) = sums.iter().enumerate().max_by(|a, b| a.1.total_cmp(b.1))?;
    let far = (1.0 / ROW) as usize;
    let other = sums.iter().enumerate().filter(|(i, _)| i.abs_diff(k) > far).map(|(_, v)| *v).fold(f32::MIN, f32::max);
    // The middle of what is about equally good.
    let same: Vec<usize> = (0..sums.len()).filter(|i| i.abs_diff(k) <= near && sums[*i] > best - 0.7).collect();
    let mid = same.iter().sum::<usize>() as f64 / same.len() as f64;
    Some(Shift { by: (mid + lo as f64) * ROW, margin: best - other })
}

/// Largest value within `r` places of each.
fn widest(p: &[f32], r: usize) -> Vec<f32> {
    let mut out = vec![0.0; p.len()];
    let mut line = std::collections::VecDeque::<usize>::new();
    for i in 0..p.len() + r {
        if i < p.len() {
            while line.back().is_some_and(|j| p[*j] <= p[i]) {
                line.pop_back();
            }
            line.push_back(i);
        }
        if i >= r {
            while line.front().is_some_and(|j| j + 2 * r < i) {
                line.pop_front();
            }
            out[i - r] = line.front().map_or(0.0, |j| p[*j]);
        }
    }
    out
}

/// For every moment, how well `sounds` would fit if they began right there.
fn spot(odds: &[Row], heard: &[bool], sounds: &[u8]) -> Vec<f32> {
    let m = sounds.len() * 2 + 1;
    // Runs backwards in time, so the end of the path is the start of the line.
    let label: Vec<usize> = (0..m).map(|s| if s % 2 == 1 { sounds[sounds.len() - 1 - s / 2] as usize } else { BLANK }).collect();
    let mut s = vec![NEVER; m];
    let mut next = vec![NEVER; m];
    let mut out = vec![NEVER; odds.len()];
    for t in (0..odds.len()).rev() {
        if !heard[t] {
            s.fill(NEVER);
            continue;
        }
        let r = &odds[t];
        next[0] = NEVER;
        next[1] = s[1].max(0.0) + r[label[1]];
        for k in 2..m {
            let mut v = s[k].max(s[k - 1]);
            if k % 2 == 1 && label[k] != label[k - 2] {
                v = v.max(s[k - 2]);
            }
            next[k] = if v > NEVER * 0.5 { v + r[label[k]] } else { NEVER };
        }
        std::mem::swap(&mut s, &mut next);
        out[t] = s[m - 2];
    }
    out
}

/// A line whose words were found.
#[derive(Clone, Debug, PartialEq)]
pub struct Found {
    /// Start and end of every word in seconds.
    pub words: Vec<(f64, f64)>,
    /// Around -2 for clear singing; below -5 it is mostly luck.
    pub score: f32,
}

/// Place the words of one line between `from` and `to`. They may stray from where
/// they are expected, about `slack` seconds without much loss.
pub fn place(tape: &Tape, line: &Wanted, from: f64, to: f64, slack: f64, pull: f32) -> Option<Found> {
    let a = (from / ROW).max(0.0) as usize;
    let b = ((to / ROW).max(0.0) as usize).min(tape.len());
    let sounds = line.sounds();
    let n = sounds.len();
    if b <= a || !tape.has(a, b) || b - a < n + 2 {
        return None;
    }
    let rows = &tape.rows[a..b];
    let m = n * 2 + 1;
    let label: Vec<usize> = (0..m).map(|s| if s % 2 == 1 { sounds[s / 2] as usize } else { BLANK }).collect();
    // Which word a state belongs to, and whether it is the word's first sound.
    let (mut owner, mut first) = (vec![usize::MAX; m], vec![None; m]);
    let mut k = 0;
    for (i, w) in line.words.iter().enumerate() {
        first[k * 2 + 1] = Some((line.starts[i] + LATE) / ROW - a as f64);
        (0..w.len()).for_each(|j| owner[(k + j) * 2 + 1] = i);
        k += w.len() + 1;
    }
    let slack = (slack / ROW) as f32;
    let toll = |s: usize, t: usize| first[s].map_or(0.0, |g| -pull * (((t as f64 - g) as f32 / slack).powi(2)).ln_1p());
    let mut back = vec![0u8; rows.len() * m];
    let mut s = vec![NEVER; m];
    s[0] = rows[0][BLANK];
    s[1] = rows[0][label[1]] + toll(1, 0);
    let mut next = s.clone();
    for (t, r) in rows.iter().enumerate().skip(1) {
        for k in 0..m {
            let mut came = NEVER;
            let mut step = 0;
            let mut from = |d: usize, ok: bool| {
                if ok && k >= d && s[k - d] > came {
                    (came, step) = (s[k - d], d as u8);
                }
            };
            from(1, true);
            from(2, k % 2 == 1 && k >= 3 && label[k] != label[k - 2]);
            // Singers run words together: the space between them may be missing.
            let skip = k % 2 == 1 && k >= 5 && label[k - 2] == SPACE as usize;
            from(3, skip);
            from(4, skip && label[k] != label[k - 4]);
            came += toll(k, t);
            if s[k] >= came {
                (came, step) = (s[k], 0);
            }
            next[k] = if came > NEVER * 0.5 { came + r[label[k]] } else { NEVER };
            back[t * m + k] = step;
        }
        std::mem::swap(&mut s, &mut next);
    }
    let mut k = if s[m - 1] > s[m - 2] { m - 1 } else { m - 2 };
    let score = s[k] / n as f32;
    if s[k] < NEVER * 0.5 {
        return None;
    }
    let mut span = vec![(usize::MAX, 0usize); line.words.len()];
    for t in (0..rows.len()).rev() {
        if let Some(w) = span.get_mut(owner[k]) {
            (w.0, w.1) = (t, w.1.max(t + 1));
        }
        k -= back[t * m + k] as usize;
    }
    let time = |t: usize| (a + t) as f64 * ROW - LATE;
    span.iter().all(|w| w.0 != usize::MAX).then(|| Found { words: span.iter().map(|w| (time(w.0), time(w.1))).collect(), score })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A tape on which `lines` are sung clearly, 90 ms for each sound.
    fn sing(lines: &[(f64, &Vec<Vec<u8>>)], secs: f64) -> (Tape, Vec<Vec<f64>>) {
        let quiet: Row = std::array::from_fn(|i| if i == BLANK { -0.05 } else { -7.0 });
        let mut rows = vec![quiet; (secs / ROW) as usize];
        let mut starts = Vec::new();
        for (at, words) in lines {
            let mut t = ((at + LATE) / ROW).round() as usize;
            starts.push(words.iter().map(|w| {
                let from = t as f64 * ROW - LATE;
                for s in w {
                    rows[t] = std::array::from_fn(|i| if i == *s as usize { -0.1 } else { -6.0 });
                    t += 3;
                }
                t += 2;
                from
            }).collect());
        }
        let mut tape = Tape::default();
        tape.put(0, &rows);
        (tape, starts)
    }

    fn words(seed: usize) -> Vec<Vec<u8>> {
        (0..5).map(|w| (0..4).map(|k| ((seed * 31 + w * 7 + k * 13 + seed * w) % 68) as u8).collect()).collect()
    }

    #[test]
    fn lines_agree_on_the_shift_and_words_are_placed() {
        let songs: Vec<Vec<Vec<u8>>> = (1..7).map(words).collect();
        let at: Vec<f64> = (0..6).map(|i| 20.0 + 4.3 * i as f64 + 0.4 * (i % 2) as f64).collect();
        let (tape, sung) = sing(&at.iter().copied().zip(&songs).collect::<Vec<_>>(), 60.0);
        // The lyrics are for a version without the intro of 12.5 s, a little off.
        let lines: Vec<Wanted> = songs.iter().zip(&at).enumerate().map(|(i, (w, t))| {
            let from = t - 12.5 + if i % 2 == 0 { 0.1 } else { -0.1 };
            Wanted { words: w.clone(), starts: (0..5).map(|k| from + 0.3 * k as f64).collect() }
        }).collect();
        let s = shift(&tape, &lines, (-45.0, 45.0), None).unwrap();
        assert!((s.by - 12.5).abs() < 0.15 && s.margin > 10.0, "{s:?}");
        for (l, sung) in lines.iter().zip(&sung) {
            let l = Wanted { words: l.words.clone(), starts: l.starts.iter().map(|s| s + s_by(s_of(&tape, &lines))).collect() };
            let f = place(&tape, &l, l.starts[0] - 0.6, l.starts[0] + 3.4, 0.4, 1.0).unwrap();
            assert!(f.score > -2.0, "{}", f.score);
            for (a, b) in f.words.iter().zip(sung) {
                assert!((a.0 - b).abs() < 0.04, "{:?} is not at {b}", a);
            }
        }
        // Someone else's song fits nowhere.
        let other: Vec<Wanted> = lines.iter().enumerate().map(|(i, l)| {
            let words = (0..5).map(|w| (0..4).map(|k| ((i * 17 + w * w * 11 + k * k * 29 + 5) % 68) as u8).collect()).collect();
            Wanted { words, starts: l.starts.clone() }
        }).collect();
        let s = shift(&tape, &other, (-45.0, 45.0), None).unwrap();
        let fits = other.iter().filter_map(|l| {
            let starts: Vec<f64> = l.starts.iter().map(|t| t + s.by).collect();
            place(&tape, &Wanted { words: l.words.clone(), starts: starts.clone() }, starts[0] - 0.6, starts[4] + 1.0, 0.4, 1.0)
        });
        let fits: Vec<f32> = fits.map(|f| f.score).collect();
        assert!(fits.iter().all(|f| *f < -3.5), "{s:?} {fits:?}");
    }

    fn s_of(t: &Tape, l: &[Wanted]) -> Shift {
        shift(t, l, (-45.0, 45.0), None).unwrap()
    }
    fn s_by(s: Shift) -> f64 {
        s.by
    }

    #[test]
    fn gaps_and_edges_are_safe() {
        let mut tape = Tape::default();
        let l = Wanted { words: words(3), starts: vec![0.0, 0.3, 0.6, 0.9, 1.2] };
        assert!(shift(&tape, &[], (-1.0, 1.0), None).is_none() && place(&tape, &l, -3.0, 5.0, 0.4, 1.0).is_none());
        tape.put(400, &[[-4.0; SOUNDS]; 300]);
        assert!(!tape.has(399, 402) && tape.has(400, 700) && !tape.has(400, 701) && tape.count() == 300);
        assert!(place(&tape, &l, 11.0, 14.0, 0.4, 1.0).is_none());
        assert_eq!(widest(&[0.0, 3.0, 1.0, 0.0, 0.0], 1), [3.0, 3.0, 3.0, 1.0, 0.0]);
    }
}
