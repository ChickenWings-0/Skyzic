//! Decides when the camera moves and where a song goes. Lyrics are known in
//! advance, so a move leaves early enough to land on the first word; without
//! lyrics it follows phrases of eight and sixteen beats.

use super::{LEAD, groove::Groove};
use crate::{
    lyrics::{Line, Lyrics, Word},
    renderer::hash2,
};

/// What is sung in one go: a line, or a few words of a fast one.
pub struct Say {
    pub line: Line,
    /// When its last word starts.
    pub last: f64,
    /// When it has been sung.
    pub end: f64,
    /// Words a second.
    pub rate: f32,
    /// Silence before it.
    pub gap: f64,
    /// The first part of its line.
    pub head: bool,
    /// The chorus it belongs to, by the words that open it.
    pub hook: Option<u32>,
    /// A chorus or a verse begins here.
    pub part: bool,
}

/// All phrases of a song. Lines with more than `flow` words a second come in
/// parts, and so do lines with more than `most` letters.
///
/// Where only the lines have times, the words are a guess. Then a line stays in
/// one piece if it can and is written quickly as it begins, never after the voice.
pub fn score(lyrics: &Lyrics, flow: f32, most: usize) -> Vec<Say> {
    let plain = |s: &str| s.chars().filter(|c| c.is_alphanumeric() || !c.is_ascii()).flat_map(char::to_lowercase).collect::<String>();
    let keys: Vec<String> = lyrics.lines.iter().map(|l| plain(&l.text)).collect();
    // Repeated with other lines in between: a chorus, not an echo.
    let sung = |i: usize| keys[i].chars().count() >= 6 && keys.iter().enumerate().any(|(j, k)| j.abs_diff(i) > 1 && *k == keys[i]);
    let (mut out, mut hook, mut end) = (Vec::<Say>::new(), None, 0.0);
    for (i, l) in lyrics.lines.iter().enumerate().filter(|(_, l)| !l.text.is_empty() && !l.words.is_empty()) {
        let gap = (l.start - end).max(0.0);
        let before = hook;
        hook = if !sung(i) { None } else if hook.is_some() && gap < 5.0 { hook } else {
            Some(keys[i].bytes().fold(7u32, |h, b| h.wrapping_mul(31).wrapping_add(b as u32)))
        };
        let n = l.words.len();
        let rate = n as f32 / (l.end - l.start).max(0.3) as f32;
        let fast = if flow > 0.0 && n >= 6 && rate >= flow && lyrics.word_synced { n.div_ceil(4) } else { 1 };
        // A cut inside a line whose words are guessed is a guess too.
        let most = if lyrics.word_synced { most.max(8) } else { most.max(8) * 3 / 2 };
        // Hindi and Punjabi letters have to be larger, so fewer of them fit.
        let most = if l.text.chars().any(super::shape::joins) { most * 5 / 6 } else { most };
        let need = l.text.chars().count().div_ceil(most).min(n);
        // Nobody can read a phrase that is gone in half a second.
        let next = lyrics.lines.get(i + 1).map_or(f64::MAX, |l| l.start);
        let short = |cuts: &[usize]| cuts.windows(2).any(|c| l.words.get(c[1]).map_or(next, |w| w.start) - l.words[c[0]].start < 0.55);
        let cuts = (1..=fast.max(need).min(n)).rev().map(|parts| cut(&l.words, parts)).find(|c| !short(c)).unwrap_or_else(|| vec![0, n]);
        for k in 0..cuts.len() - 1 {
            let mut words = l.words[cuts[k]..cuts[k + 1]].to_vec();
            let text = words.iter().map(|w| w.text.as_str()).collect::<String>().trim().to_owned();
            let (start, stop, last) = (words[0].start, words[words.len() - 1].end, words[words.len() - 1].start);
            if !lyrics.word_synced && stop > start {
                let quick = (0.45 * (stop - start)).min(0.8) / (stop - start);
                words.iter_mut().for_each(|w| (w.start, w.end) = (start + (w.start - start) * quick, start + (w.end - start) * quick));
            }
            out.push(Say {
                line: Line { start, end: stop, text, words },
                last,
                end: stop,
                rate,
                gap: if k == 0 { gap } else { 0.0 },
                head: k == 0,
                hook,
                part: k == 0 && (hook != before || gap > 5.0 || out.is_empty()),
            });
        }
        end = l.end;
    }
    out
}

/// Cut a line into `parts` of about the same length, after a comma if there is
/// one nearby. Returns where every part begins, and the end.
fn cut(words: &[Word], parts: usize) -> Vec<usize> {
    let n = words.len();
    let mut sum = vec![0.0f32];
    for w in words {
        sum.push(sum[sum.len() - 1] + w.text.chars().count() as f32);
    }
    let mut out = vec![0];
    for k in 1..parts {
        let ideal = sum[n] * k as f32 / parts as f32;
        let cost = |i: usize| {
            let pause = words[i - 1].text.trim_end().ends_with([',', '.', '!', '?', ')', ';', ':', '|']) || words[i].text.starts_with('(');
            (sum[i] - ideal).abs() - if pause { sum[n] / parts as f32 * 0.3 } else { 0.0 }
        };
        // Leave a word for each part still to come.
        let (lo, hi) = (out[k - 1] + 1, n - (parts - k));
        out.push((lo..=hi).min_by(|a, b| cost(*a).total_cmp(&cost(*b))).unwrap_or(lo));
    }
    out.push(n);
    out
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd)]
pub enum Force {
    Quiet,
    Normal,
    Strong,
}

/// A move of the camera, as wanted.
#[derive(Clone, Copy, Debug)]
pub struct Plan {
    /// When it leaves, in seconds of the clock it was planned with.
    pub depart: f64,
    pub secs: f32,
    /// To another scene, or only to another view of this one.
    pub travel: bool,
    pub force: Force,
    /// The camera rests; only the words change.
    pub still: bool,
}

/// Shortest move: at most two and a half changes a second.
pub const QUICK: f32 = 0.42;

pub struct Director {
    dice: i32,
    rolls: i32,
    /// Loudness now, on average, and how much it varies.
    loud: f32,
    mean: f32,
    vary: f32,
    heard: f32,
    drop: f32,
    /// Whip only when true; gentle styles never do.
    whip: bool,
    /// Lines since the scene began and lines it should last.
    lines: u32,
    stay: u32,
    /// Beat and moment the last move landed on.
    pub landed: (f32, f64),
    /// Moves without lyrics so far, and quick shots still to come.
    roams: u32,
    burst: u32,
}

impl Director {
    pub fn new(dice: i32, whip: bool) -> Self {
        Self { dice, rolls: 0, loud: 0.0, mean: 0.0, vary: 0.1, heard: 0.0, drop: 0.0, whip, lines: 0, stay: 2, landed: (0.0, 0.0), roams: 0, burst: 0 }
    }

    /// A new song: its loudness is unknown again.
    pub fn song(&mut self, beat: f32, now: f64) {
        *self = Self { rolls: self.rolls, landed: (beat, now), ..Self::new(self.dice, self.whip) };
    }

    /// A number from 0 to 1, different every time.
    pub fn roll(&mut self) -> f32 {
        self.rolls += 1;
        hash2(self.dice.wrapping_add(self.rolls * 53), self.rolls * 7 + 11)
    }

    pub fn hear(&mut self, g: &Groove, dt: f32) {
        let now = 0.45 * g.bass + 0.35 * g.warm + 0.2 * g.air;
        let ease = |old: &mut f32, to: f32, secs: f32| *old += (to - *old) * (1.0 - (-dt / secs).exp());
        ease(&mut self.loud, now, 1.2);
        // The first seconds count as they come; later the average is slow.
        self.heard += dt;
        let slow = self.heard.clamp(1.0, 35.0);
        ease(&mut self.mean, now, slow);
        ease(&mut self.vary, (self.loud - self.mean).abs(), slow);
        if g.drop > 0.9 && self.drop <= 0.9 {
            self.burst = 3;
        }
        self.drop = g.drop;
    }

    /// How strong this moment is compared with the rest of the song.
    pub fn force(&self, g: &Groove, say: Option<(&Say, f32)>) -> Force {
        let mut e = 0.5 + 0.28 * ((self.loud - self.mean) / (self.vary + 0.035)).clamp(-1.6, 1.6);
        if let Some((s, usual)) = say {
            e += 0.35 * (s.rate / usual.max(0.5) - 1.0).clamp(-0.6, 0.8) + if s.hook.is_some() { 0.14 } else { 0.0 };
        }
        // Slow songs without a strong beat stay gentle, fast loud ones lively.
        e += if g.bpm < 90.0 { 0.20 * ((g.bpm - 90.0) / 30.0).max(-1.0) } else { 0.10 * ((g.bpm - 90.0) / 30.0).min(1.0) } + 0.25 * (self.mean - 0.35).clamp(-0.4, 0.2);
        if g.drop > 0.3 {
            e += 0.4;
        }
        if e < 0.36 { Force::Quiet } else if e < 0.70 || !self.whip { Force::Normal } else { Force::Strong }
    }

    /// The move that brings `next`, with `prev` before it. Times are in seconds
    /// of the lyrics; `now` is the present.
    pub fn follow(&mut self, prev: Option<&Say>, next: &Say, now: f64, force: Force, g: &Groove) -> Plan {
        let land = next.line.start - 0.03;
        // The last word rings out if there is time; if not, the camera starts to
        // lean while it is still in the air.
        let free = prev.map_or(f64::MIN, |p| (p.last + 0.12).max(p.end.min(land - 0.7))).max(now);
        let room = (land - free) as f32;
        self.lines += next.head as u32;
        let turn = next.part || next.gap > 1.8;
        let due = self.lines >= self.stay || turn || self.drop > 0.3;
        let r = self.roll();
        // Slow journeys need a pause; without one they wait a line or two.
        let wait = force == Force::Quiet && room < 1.3 && self.lines < self.stay + 2;
        let travel = due && next.head && !wait && room > -0.1;
        let want = match (travel, force) {
            (true, Force::Quiet) => 2.5 + 1.5 * r,
            (true, Force::Normal) => 1.0 + 0.5 * r,
            (true, Force::Strong) => 0.46 + 0.24 * r,
            (false, Force::Quiet) => 1.0 + 0.5 * r,
            (false, Force::Normal) => 0.65 + 0.4 * r,
            (false, Force::Strong) => 0.45 + 0.2 * r,
        };
        let most = room.max(QUICK);
        let secs = self.on_beat(want.min(most), most, (land - now) as f32, g);
        // Rather a little late than away from the last word before it is out.
        let depart = (land - secs as f64).max((free - 0.12).min(land - 0.25));
        // The middle of a fast line does not need a move every time.
        Plan { depart, secs, travel, force, still: !next.head && (r < 0.6 || room < QUICK) }
    }

    /// Stretch or shorten a move that lands in `ahead` seconds, so it leaves on a beat.
    fn on_beat(&self, want: f32, most: f32, ahead: f32, g: &Groove) -> f32 {
        let beat = 60.0 / g.bpm.max(30.0);
        let first = (g.beat.ceil() - g.beat) * beat;
        let left = (0..24).map(|k| ahead - first - k as f32 * beat * 0.5);
        left.filter(|s| *s >= (want * 0.72).max(QUICK) && *s <= (want * 1.35).min(most + 0.05)).min_by(|a, b| (a - want).abs().total_cmp(&(b - want).abs())).unwrap_or(want.max(QUICK))
    }

    /// A move while nobody sings, if one is due. `room` is the time until the
    /// next planned one.
    pub fn roam(&mut self, now: f64, room: f64, force: Force, g: &Groove) -> Option<Plan> {
        let beat = 60.0 / g.bpm.max(30.0);
        let since = g.beat - self.landed.0;
        let quick = self.burst > 0 && self.whip;
        let (span, secs, travel) = if quick {
            // A shot on every beat, or on every other one if they are too close.
            let span = if beat >= QUICK { 1.0 } else { 2.0 };
            (span, QUICK.max(beat * span * 0.7).min(0.6), true)
        } else {
            // Short, long, short, long: a glance within the scene, then a journey.
            let glance = self.roams % 2 == 1;
            match force {
                Force::Quiet => (if glance { 6.0 } else { 10.0 }, if glance { 1.5 } else { 3.2 }, !glance),
                Force::Normal => (4.0, if glance { 0.9 } else { 1.3 }, !glance),
                Force::Strong => (if glance { 2.0 } else { 6.0 }, if glance { 0.5 } else { 0.62 }, !glance),
            }
        };
        let leave = span - secs / beat;
        let gone = (now - self.landed.1) as f32;
        // Not again before the last move has had a moment to rest.
        if since < leave || room < secs as f64 + 1.6 || gone < if quick { 0.0 } else { 0.6 } {
            return None;
        }
        let over = ((since - leave) * beat).max(0.0);
        let secs = if over < secs * 0.3 { (secs - over).max(QUICK) } else { secs };
        Some(Plan { depart: now, secs, travel, force, still: false })
    }

    /// A move was made: `secs` from now it lands.
    pub fn moved(&mut self, plan: &Plan, now: f64, sung: bool, g: &Groove) {
        self.landed = (g.beat + plan.secs * g.bpm / 60.0, now + plan.secs as f64);
        if plan.travel {
            self.lines = 0;
            let r = self.roll();
            self.stay = match plan.force {
                Force::Quiet => 3 + (r > 0.5) as u32,
                Force::Normal => 2 + (r > 0.55) as u32,
                Force::Strong => 1 + (r > 0.45) as u32,
            };
        }
        if sung {
            (self.roams, self.burst) = (0, 0);
            return;
        }
        self.roams += 1;
        if self.burst > 0 {
            self.burst -= 1;
            if self.burst == 0 {
                // The long hold after the quick shots.
                self.landed.0 += 8.0;
                self.roams = 1;
            }
        }
    }
}

/// The phrase that is due at `pos`, and the next one.
pub fn around(score: &[Say], pos: f64) -> (Option<usize>, Option<usize>) {
    let n = score.partition_point(|s| s.line.start <= pos + LEAD);
    (n.checked_sub(1), (n < score.len()).then_some(n))
}
