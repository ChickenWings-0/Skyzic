//! Listens to the singer and puts the lyrics where the voice is.
//!
//! Lyrics from a database fit one recording. A video starts later, a player
//! reports its position late, and most lyrics have no times for their words.
//! [`Ear`] hears the song along with the listener: it finds out by how much the
//! lyrics are off, then places every word it hears. What it learned is kept, so
//! the next time all words are known before they are sung.

pub mod find;
pub mod net;
pub mod sounds;
pub mod voice;

use crate::{
    audio_loopback::Ring,
    clock::PlaybackClock,
    lyrics::Lyrics,
};
use find::{Found, ROW, Row, Tape, Wanted};
use net::{Net, STEP};
use serde::{Deserialize, Serialize};
use std::{
    sync::{Arc, Mutex, Weak},
    time::{Duration, Instant},
};

/// A shift is believed when it is this much more likely than any other, twice in
/// a row. Lyrics of other songs reach 10 at times, the right ones pass 20 soon.
const SURE: f32 = 9.0;
/// Lines that fit worse than this keep their guessed times.
const CLEAR: f32 = -4.8;
/// Seconds the net needs around what it hears.
const MARGIN: f64 = 1.6;
/// Seconds of music for one look: short while the shift is unknown.
const SHORT: f64 = 3.0;
const LONG: f64 = 7.0;
/// Shifts to look at: a video may have a long intro, but hardly starts early.
const REACH: (f64, f64) = (-30.0, 60.0);

/// Start and end of every word of a line.
pub type Spans = Vec<(f64, f64)>;

/// What was learned about one track. All times are the player's.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Heard {
    /// Seconds from the lyrics to the player.
    pub shift: f64,
    /// Start and end of the words of each line, and how well they fitted.
    pub lines: Vec<Option<(Spans, f32)>>,
    /// How much later than that the last lines came.
    pub drift: f64,
}

impl Heard {
    /// Share of the lines whose words were found.
    pub fn share(&self) -> f32 {
        self.lines.iter().flatten().count() as f32 / self.lines.len().max(1) as f32
    }
}

/// `lyrics` with the times that were heard, and better guesses for the rest.
/// Their clock stays that of the lyrics, moved by `heard.shift`.
fn retime(lyrics: &Lyrics, stretch: f64, heard: &Heard) -> Lyrics {
    let mut out = lyrics.clone();
    if heard.lines.len() != out.lines.len() {
        return out;
    }
    let back = |t: f64| (t - heard.shift) / stretch;
    // Lines nobody heard move along with the ones around them.
    let off: Vec<Option<f64>> = lyrics.lines.iter().zip(&heard.lines).map(|(l, h)| h.as_ref().map(|h| back(h.0[0].0) - l.start)).collect();
    let last = off.iter().rposition(Option::is_some);
    let mut before = None;
    for i in 0..out.lines.len() {
        before = off[i].or(before);
        let after = off[i..].iter().flatten().next().copied();
        let by = match (before, after) {
            _ if last.is_none_or(|l| i > l) => heard.drift / stretch,
            (Some(a), Some(b)) => if (a - b).abs() < 0.35 { 0.5 * (a + b) } else { heard.drift / stretch },
            (a, b) => a.or(b).unwrap_or(0.0),
        };
        let l = &mut out.lines[i];
        if let Some((words, _)) = heard.lines[i].as_ref().filter(|h| h.0.len() == l.words.len()) {
            for (w, (a, b)) in l.words.iter_mut().zip(words) {
                (w.start, w.end) = (back(*a), back(*b));
            }
            (l.start, l.end) = (l.words[0].start, l.words[l.words.len() - 1].end);
        } else {
            (l.start, l.end) = (l.start + by, l.end + by);
            l.words.iter_mut().for_each(|w| (w.start, w.end) = (w.start + by, w.end + by));
        }
    }
    // Never out of order, whatever was heard.
    for i in (1..out.lines.len()).rev() {
        let next = out.lines[i].start;
        let l = &mut out.lines[i - 1];
        if l.start > next - 0.05 {
            l.start = next - 0.05;
            l.words.iter_mut().for_each(|w| (w.start, w.end) = (w.start.min(next - 0.05), w.end.min(next)));
        }
    }
    out.word_synced = lyrics.word_synced || heard.share() > 0.6;
    out
}

/// The lyrics on screen. News about their times must not disturb the line that
/// is being sung.
pub struct Timed {
    pub base: Arc<Lyrics>,
    pub shown: Arc<Lyrics>,
    best: Option<Arc<Lyrics>>,
    pub shift: f64,
    pub stretch: f64,
    /// Whether the singer was found at all.
    pub sure: bool,
    /// Whether most of the words were heard.
    pub known: bool,
    line: usize,
}

impl Timed {
    pub fn new(base: Arc<Lyrics>, stretch: f64, known: Option<&Heard>) -> Self {
        let mut t = Self { shown: base.clone(), base, best: None, shift: 0.0, stretch, sure: false, known: false, line: 0 };
        if let Some(h) = known.filter(|h| h.lines.len() == t.base.lines.len()) {
            t.news(h, 0.0);
        }
        t
    }

    /// From the player's time to that of the lyrics.
    pub fn at(&self, player: f64) -> f64 {
        (player - self.shift) / self.stretch
    }

    pub fn news(&mut self, h: &Heard, player: f64) {
        if h.lines.len() != self.base.lines.len() {
            return;
        }
        let mut best = retime(&self.base, self.stretch, h);
        best.edition = self.shown.edition + 1;
        if self.sure && (h.shift - self.shift).abs() < 1e-6 {
            // The lines up to the next one stay as they are.
            let keep = self.shown.index_at(self.at(player) + 0.5).map_or(0, |i| i + 2).min(best.lines.len());
            let mut shown = best.clone();
            shown.lines[..keep].clone_from_slice(&self.shown.lines[..keep]);
            // Styles cut lines differently once their words are known.
            shown.word_synced = self.shown.word_synced;
            let ordered = keep == 0 || keep == shown.lines.len() || shown.lines[keep - 1].start < shown.lines[keep].start;
            if ordered {
                self.shown = Arc::new(shown);
            }
        } else {
            self.shown = Arc::new(best.clone());
        }
        (self.shift, self.sure, self.known) = (h.shift, true, h.share() > 0.6);
        self.best = Some(Arc::new(best));
        self.line = self.shown.index_at(self.at(player)).unwrap_or(0);
    }

    /// Going back in the song shows lines again: now with their true times.
    pub fn follow(&mut self, player: f64) {
        let line = self.shown.index_at(self.at(player)).unwrap_or(0);
        if line < self.line
            && let Some(b) = self.best.take()
        {
            self.shown = b;
        }
        self.line = line;
    }
}

struct Song {
    lyrics: Arc<Lyrics>,
    stretch: f64,
    sounds: Vec<Vec<Vec<u8>>>,
    tape: Tape,
    loud: f32,
    heard: Heard,
    sure: bool,
    /// Where the length of the recording lets the shift be.
    likely: Option<(f64, f64)>,
    /// How much was on the tape at the last vote, and what it said.
    voted: usize,
    vote: Option<f64>,
    /// How much was on the tape when the shift was believed.
    since: usize,
    /// Lines that were tried already.
    tried: Vec<bool>,
    /// How late lines came that were known from an earlier time.
    astray: Vec<f64>,
}

#[derive(Default)]
pub struct Ear {
    net: Net,
    song: Option<Song>,
}

impl Ear {
    /// `length` is that of the recording that plays.
    pub fn song(&mut self, lyrics: Arc<Lyrics>, stretch: f64, length: Option<f64>, known: Option<Heard>, tape: Tape) {
        let words: Vec<Vec<&str>> = lyrics.lines.iter().map(|l| l.words.iter().map(|w| w.text.trim()).collect()).collect();
        let n = lyrics.lines.len();
        let known = known.filter(|k| k.lines.len() == n && k.lines.iter().zip(&words).all(|(a, b)| a.as_ref().is_none_or(|a| a.0.len() == b.len())));
        let sure = known.is_some();
        let heard = known.unwrap_or_else(|| Heard { lines: vec![None; n], ..Default::default() });
        // What is longer than the song comes before it or after it.
        let more = length.filter(|_| lyrics.duration > 0.0).map(|l| l - lyrics.duration * stretch).filter(|m| (-3.0..90.0).contains(m));
        self.song = Some(Song {
            sounds: sounds::read(&words),
            lyrics,
            stretch,
            tape,
            loud: 0.0,
            heard,
            sure,
            likely: more.map(|m| (-2.0, m.max(0.0) + 2.0)),
            voted: 0,
            vote: None,
            since: usize::MAX,
            tried: vec![false; n],
            astray: vec![],
        });
    }

    /// Seconds of music to wait for before the next look.
    pub fn span(&self) -> f64 {
        if self.song.as_ref().is_some_and(|s| s.sure) { LONG } else { SHORT }
    }

    /// Hear music that starts at row `from` of the player's time. Only what is
    /// `MARGIN` away from its ends counts.
    pub fn listen(&mut self, from: usize, mid: &[f32], side: &[f32]) {
        let Some(s) = &mut self.song else { return };
        let v = voice::isolate(mid, side);
        let rms = |x: &[f32]| (x.iter().map(|v| v * v).sum::<f32>() / x.len().max(1) as f32).sqrt();
        let loud = rms(&v.plain);
        s.loud = s.loud.max(loud);
        // The net was taught with voices of ordinary loudness.
        let level = |x: &[f32], to: f32| {
            let k = to / rms(x).max(0.5 * s.loud * rms(x) / loud.max(1e-9)).max(1e-6);
            x.iter().map(|v| v * k).collect::<Vec<f32>>()
        };
        let (soft, plain) = (level(&v.soft, 0.10), level(&v.plain, 0.03));
        let (a, b) = rayon::join(|| self.net.hear(&soft), || self.net.hear(&plain));
        self.note(from, &a.iter().zip(&b).map(|(a, b)| find::join(a, b)).collect::<Vec<Row>>());
    }

    /// Put on the tape what the net made of the music from row `from` on.
    fn note(&mut self, from: usize, rows: &[Row]) {
        let Some(s) = &mut self.song else { return };
        let edge = (MARGIN / ROW) as usize;
        let first = if from == 0 { 0 } else { edge };
        if rows.len() > first + edge {
            s.tape.put(from + first, &rows[first..rows.len() - edge]);
        }
    }

    /// Whether anything new is known.
    pub fn think(&mut self) -> Option<&Heard> {
        let s = self.song.as_mut()?;
        let sung = |s: &Song, i: usize| !s.lyrics.lines[i].words.is_empty();
        let n = s.lyrics.lines.len();
        let mut news = false;

        if s.tape.count() >= s.voted + (if s.sure { 14.0 } else { 2.5 } / ROW) as usize {
            s.voted = s.tape.count();
            let lines: Vec<Wanted> = (0..n).filter(|i| sung(s, *i)).map(|i| Wanted {
                words: s.sounds[i].clone(),
                starts: s.lyrics.lines[i].words.iter().map(|w| w.start * s.stretch).collect(),
            }).collect();
            let v = find::shift(&s.tape, &lines, REACH, s.likely);
            let fit = v.map_or(Fit::None, |v| s.fit(v.by));
            let clear = v.filter(|v| match fit {
                Fit::Clear => v.margin > 0.33 * SURE,
                Fit::Fair => v.margin > SURE,
                Fit::None => v.margin > 2.8 * SURE,
            });
            let again = fit == Fit::Clear || clear.zip(s.vote).is_some_and(|(v, before)| (v.by - before).abs() < 0.3);
            s.vote = clear.map(|v| v.by);
            let mut start = |s: &mut Song, by: f64| {
                s.heard = Heard { shift: by, lines: vec![None; n], ..Default::default() };
                s.tried.fill(false);
                s.astray.clear();
                news = true;
            };
            if let Some(v) = clear.filter(|_| again) {
                let off = s.heard.shift + s.heard.drift - v.by;
                if !s.sure || off.abs() > 0.8 {
                    start(s, v.by);
                    s.sure = true;
                }
                s.since = s.since.min(s.voted);
            } else if s.sure && s.voted > s.since.saturating_add((20.0 / ROW) as usize) && v.is_none_or(|v| v.margin < 0.3 * SURE) {
                // It was chance: with more music the right words only get clearer.
                start(s, 0.0);
                (s.sure, s.since) = (false, usize::MAX);
            }
        }
        if !s.sure {
            return news.then_some(&s.heard);
        }

        let better = retime(&s.lyrics, s.stretch, &s.heard);
        let time = |t: f64| t * s.stretch + s.heard.shift;
        for i in 0..n {
            if s.tried[i] || !sung(s, i) {
                continue;
            }
            let l = &better.lines[i];
            let next = better.lines[i + 1..].iter().find(|l| !l.words.is_empty()).map_or(f64::MAX, |l| time(l.start));
            let (from, to) = (time(l.start) - 0.6, (next + 0.5).min(time(l.end) + 2.5).min(time(l.start) + 20.0));
            if !s.tape.has((from / ROW).max(0.0) as usize, (to / ROW).max(1.0) as usize) {
                continue;
            }
            s.tried[i] = true;
            let w = Wanted { words: s.sounds[i].clone(), starts: l.words.iter().map(|w| time(w.start)).collect() };
            // Times from a person who tapped along are worth more than a guess.
            let old = s.heard.lines[i].clone();
            let (slack, pull) = if s.lyrics.word_synced || old.is_some() { (0.12, 2.0) } else { (0.4, 1.0) };
            let Some(Found { words, score }) = find::place(&s.tape, &w, from, to, slack, pull) else { continue };
            if score <= CLEAR {
                continue;
            }
            if let Some((before, _)) = &old {
                s.astray.push(median(words.iter().zip(before).map(|(a, b)| a.0 - b.0).collect()).unwrap_or(0.0));
            }
            if old.is_none_or(|h| score > h.1) {
                s.heard.lines[i] = Some((words, score));
                news = true;
            }
        }
        // A player can start a little later than the last time.
        let k = s.astray.len();
        if k >= 3 {
            let by = median(s.astray[k.saturating_sub(5)..].to_vec()).unwrap_or(0.0);
            if by.abs() > 0.03 {
                s.heard.shift += by;
                // What was heard today already has the right time.
                for (l, _) in s.heard.lines.iter_mut().zip(&s.tried).filter(|(_, tried)| !**tried) {
                    l.iter_mut().flat_map(|l| &mut l.0).for_each(|w| (w.0, w.1) = (w.0 + by, w.1 + by));
                }
                s.astray.clear();
                news = true;
            }
        }
        if news {
            s.learn();
        }
        news.then_some(&s.heard)
    }

    fn take(&mut self) -> Tape {
        self.song.take().map(|s| s.tape).unwrap_or_default()
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Fit {
    Clear,
    Fair,
    None,
}

impl Song {
    /// How well the lines that should have been sung by now can be heard.
    fn fit(&self, by: f64) -> Fit {
        let mut fits = Vec::new();
        for (l, sounds) in self.lyrics.lines.iter().zip(&self.sounds).filter(|(_, s)| !s.is_empty()) {
            let starts: Vec<f64> = l.words.iter().map(|w| w.start * self.stretch + by).collect();
            let (from, to) = (starts[0] - 0.6, starts[starts.len() - 1] + 1.0);
            if from < 0.0 {
                continue;
            }
            if let Some(f) = find::place(&self.tape, &Wanted { words: sounds.clone(), starts }, from, to, 0.4, 1.0) {
                fits.push(f.score as f64);
            }
        }
        let (all, clear) = (fits.len(), fits.iter().filter(|f| **f > CLEAR as f64).count());
        // Lines of other songs reach -3.8 on average when they are lucky.
        match median(fits) {
            Some(m) if m > -3.5 && all >= 3 => Fit::Clear,
            Some(_) if clear >= 3 && clear * 5 >= all * 2 => Fit::Fair,
            _ => Fit::None,
        }
    }

    /// Draw conclusions for the lines to come.
    fn learn(&mut self) {
        let found: Vec<(usize, &Spans)> = self.heard.lines.iter().enumerate().filter_map(|(i, h)| Some((i, &h.as_ref()?.0))).collect();
        // Recordings differ a little; the last few lines tell by how much. One
        // word alone may be mistaken, guessed times of late words are no help.
        let count = if self.lyrics.word_synced { usize::MAX } else { 3 };
        let late: Vec<f64> = found.iter().rev().take(7).map(|(i, w)| {
            median(w.iter().zip(&self.lyrics.lines[*i].words).take(count).map(|(a, b)| a.0 - b.start * self.stretch - self.heard.shift).collect()).unwrap_or(0.0)
        }).collect();
        let drift = if late.len() >= 3 { median(late).unwrap_or(0.0) } else { self.heard.drift };
        self.heard.drift = drift.clamp(-1.0, 1.0);
    }
}

fn median(mut v: Vec<f64>) -> Option<f64> {
    v.sort_by(f64::total_cmp);
    v.get(v.len() / 2).copied()
}

/// What the ear should follow right now.
#[derive(Default)]
pub struct Order {
    /// Changes with the track and its lyrics.
    pub id: String,
    pub words: Option<(Arc<Lyrics>, f64, Option<Heard>)>,
    /// Seconds from start to end of what plays.
    pub length: Option<f64>,
    pub clock: Option<PlaybackClock>,
    /// When the player last jumped, paused or went on.
    pub steady: Option<Instant>,
}

/// Listens in the background until `order` is dropped.
pub fn spawn(ring: Arc<Mutex<Ring>>, order: Weak<Mutex<Order>>, tell: impl Fn(String, Heard) + Send + 'static) {
    std::thread::Builder::new().name("ear".into()).spawn(move || attend(&ring, &order, tell)).expect("spawn listening thread");
}

fn attend(ring: &Mutex<Ring>, order: &Weak<Mutex<Order>>, tell: impl Fn(String, Heard)) {
    let mut ear: Option<Ear> = None;
    let mut id = String::new();
    let mut words: Option<Arc<Lyrics>> = None;
    // Everything before this row was heard, or cannot be any more.
    let mut done = 0usize;
    let mut steady = None;
    loop {
        std::thread::sleep(Duration::from_millis(250));
        let Some(order) = order.upgrade() else { return };
        let (clock, since) = {
            let o = order.lock().unwrap();
            let Some((l, stretch, known)) = &o.words else {
                (words, steady) = (None, None);
                continue;
            };
            let same = o.id == id && words.as_ref().is_some_and(|w| Arc::ptr_eq(w, l));
            if !same {
                let ear = ear.get_or_insert_default();
                // Better lyrics for the same song: what was heard still counts.
                let tape = if o.id == id { ear.take() } else { Tape::default() };
                ear.song(l.clone(), *stretch, o.length, known.clone(), tape);
                (id, words, steady) = (o.id.clone(), Some(l.clone()), None);
            }
            (o.clock.clone(), o.steady)
        };
        drop(order);
        let (Some(clock), Some(since), Some(ear)) = (clock, since, &mut ear) else { continue };
        if !clock.is_playing() {
            steady = None;
            continue;
        }
        let now = Instant::now();
        let place = |i: Instant| clock.position(i);
        if steady != Some(since) {
            steady = Some(since);
            // The sound follows the player a little later.
            done = (place(since + Duration::from_millis(300)) / ROW).ceil() as usize;
        }
        // A look starts on a row, and needs some music on both sides.
        let from = done.saturating_sub(2 * (MARGIN / ROW) as usize);
        let from = from.max((place(since + Duration::from_millis(300)) / ROW).ceil() as usize);
        let rows = ((ear.span() + 2.0 * MARGIN) / ROW) as usize;
        let ready = place(now - Duration::from_millis(60));
        if (from + rows) as f64 * ROW > ready {
            continue;
        }
        let rate = clock.rate();
        let at = now - Duration::from_secs_f64(((place(now) - from as f64 * ROW) / rate).max(0.0));
        let Some((mid, side)) = ring.lock().unwrap().stereo(at, rows * STEP, rate) else {
            // Older than the ring: go on from here.
            done = (ready / ROW) as usize;
            continue;
        };
        ear.listen(from, &mid, &side);
        done = from + rows;
        if let Some(h) = ear.think() {
            tell(id.clone(), h.clone());
        }
    }
}

/// The words of `l` with their times, for tests.
#[cfg(test)]
fn starts(l: &Lyrics) -> Vec<f64> {
    l.lines.iter().flat_map(|l| l.words.iter().map(|w| w.start)).collect()
}

#[cfg(test)]
mod tests;
