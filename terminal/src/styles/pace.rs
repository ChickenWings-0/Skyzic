//! Decides when style 3 changes its picture. Every change falls on a beat: fast
//! strong beats give a rush of memories, small ones leave the picture alone.

use super::Frame;
use crate::beat_detector::{KICK, MID, SUB};
use std::collections::VecDeque;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Mood {
    /// Small or few beats: flowers grow over a picture that hardly changes.
    Soft,
    /// A new picture every four beats.
    Steady,
    /// Fast beats: a flashback, one picture per beat.
    Flash,
}

/// Never more than three pictures a second, however fast the song is.
pub const MIN_GAP: f64 = 0.34;
/// Seconds over which beats are counted.
const WINDOW: f64 = 4.0;

#[derive(Clone)]
pub struct Pace {
    pub mood: Mood,
    /// Since when, and since when something else has fitted better.
    since: f64,
    doubt: (Mood, f64),
    /// Real beats of the last seconds with their strength.
    hits: VecDeque<(f64, f32)>,
    last_low: f64,
    last_beat: f64,
    last_cut: f64,
    /// Beats since the last change, and since this mood began.
    count: usize,
    run: usize,
    level: f32,
}

impl Pace {
    pub fn new() -> Self {
        Self {
            mood: Mood::Steady,
            since: 0.0,
            doubt: (Mood::Steady, 0.0),
            hits: VecDeque::new(),
            last_low: -9.0,
            last_beat: 0.0,
            last_cut: 0.0,
            count: 0,
            run: 0,
            level: 0.4,
        }
    }

    /// Listen to one frame. Gives the strength of a beat that falls on it.
    pub fn hear(&mut self, f: &Frame) -> Option<f32> {
        let (t, a) = (f.t, f.audio);
        let live = f.idle < 0.5;
        let low = f.hit[KICK].max(f.hit[SUB]);
        if low > 0.0 {
            self.last_low = t;
        }
        // Songs without drums are led by their strings and voices.
        let hit = if t - self.last_low < 2.5 { low } else { f.hit[MID] * 0.8 };
        let level = a.level[SUB].max(a.level[KICK]);
        self.level += (level - self.level) * (1.0 - (-f.dt * 0.9).exp());

        let period = a.features.bpm.map_or(0.75, |b| 60.0 / b as f64).clamp(0.34, 1.0);
        let gap = t - self.last_beat;
        let beat = if live && hit > 0.0 && gap > 0.28 {
            self.hits.push_back((t, hit));
            Some(hit)
        } else if gap > if live { period * 1.4 } else { 1.6 } {
            // A beat the ear missed, so the picture never waits for ever.
            Some(0.4)
        } else {
            None
        };
        while self.hits.front().is_some_and(|h| t - h.0 > WINDOW) {
            self.hits.pop_front();
        }
        if beat.is_some() {
            self.last_beat = t;
            self.count += 1;
            self.run += 1;
        }
        self.judge(t, a.features.bpm, a.drop > 0.9 && live, live);
        beat
    }

    fn judge(&mut self, t: f64, bpm: Option<f32>, drop: bool, live: bool) {
        let n = self.hits.len() as f64;
        let rate = n / WINDOW.min(t.max(1.0));
        let force = self.hits.iter().map(|h| h.1).sum::<f32>() / self.hits.len().max(1) as f32;
        let quick = rate >= 1.8 || rate >= 1.45 && bpm.is_some_and(|b| b >= 112.0);
        let fits = if !live {
            Mood::Soft
        } else if quick && force >= 0.55 && self.level >= 0.30 {
            Mood::Flash
        } else if rate < 1.15 || force < 0.56 || self.level < 0.22 {
            Mood::Soft
        } else {
            Mood::Steady
        };
        if fits != self.doubt.0 {
            self.doubt = (fits, t);
        }
        // Moods last a while, and one odd bar changes nothing.
        let sure = t - self.doubt.1 > 1.6 && t - self.since > 4.0;
        if fits != self.mood && (sure || drop && fits == Mood::Flash) {
            self.mood = fits;
            self.since = t;
            self.run = 0;
        }
    }

    /// Whether this beat brings a new picture, and how long the change takes.
    /// `asked` makes it the next possible beat.
    pub fn cut(&mut self, t: f64, asked: bool) -> Option<f32> {
        let gap = t - self.last_cut;
        let (due, secs) = match self.mood {
            // Thirteen quick ones, then one that stays for three beats.
            Mood::Flash => ((self.run % 16 < 13 || self.run < 2) && gap >= MIN_GAP, 0.17),
            Mood::Steady => ((self.count >= 4 && gap >= 1.5) || gap > 4.5, 0.60),
            Mood::Soft => (self.count >= 8 && gap >= 5.0, 1.30),
        };
        if !(due || asked && gap >= 0.8) {
            return None;
        }
        self.last_cut = t;
        self.count = 0;
        Some(secs)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{beat_detector::AudioFrame, renderer::ColorMode};

    /// Cuts and beats of 40 seconds with a kick at `bpm`.
    fn listen(bpm: f64, strength: f32) -> (Pace, Vec<f64>, Vec<f64>) {
        let mut audio = AudioFrame { level: [strength * 0.7; 4], ..Default::default() };
        audio.features.bpm = Some(bpm as f32);
        let (mut p, mut cuts, mut beats, mut n) = (Pace::new(), Vec::new(), Vec::new(), 0);
        for i in 0..60 * 40 {
            let t = i as f64 / 60.0;
            let mut hit = [0.0; 4];
            if t * bpm / 60.0 >= n as f64 {
                n += 1;
                hit[KICK] = strength;
                beats.push(t);
            }
            let f = Frame {
                t, dt: 1.0 / 60.0, audio: &audio, hit, idle: 0.0, track: None, lyrics_alpha: 1.0, hud_alpha: 1.0,
                toast: None, warning: None, mode: ColorMode::TrueColor, tolerance: 3,
            };
            if p.hear(&f).is_some() && p.cut(t, false).is_some() {
                cuts.push(t);
            }
        }
        (p, cuts, beats)
    }

    #[test]
    fn pictures_change_on_beats_at_the_pace_of_the_song() {
        let late = |cuts: &[f64]| cuts.iter().filter(|t| **t > 10.0).count() as f64 / 30.0;
        for (bpm, strength, mood, least, most) in
            [(128.0, 0.9, Mood::Flash, 1.5, 2.2), (170.0, 0.9, Mood::Flash, 1.8, 2.95), (92.0, 0.8, Mood::Steady, 0.3, 0.6), (56.0, 0.7, Mood::Soft, 0.05, 0.2), (120.0, 0.45, Mood::Soft, 0.05, 0.25)]
        {
            let (p, cuts, beats) = listen(bpm, strength);
            assert_eq!(p.mood, mood, "{bpm} bpm at {strength}");
            assert!((least..=most).contains(&late(&cuts)), "{bpm} bpm: {} a second", late(&cuts));
            assert!(cuts.iter().all(|c| beats.contains(c)), "{bpm} bpm: a change beside the beat");
            assert!(cuts.windows(2).all(|w| w[1] - w[0] >= MIN_GAP), "{bpm} bpm: too fast for the eye");
        }
    }

    /// The ear itself, not made-up hits: a dance track with a quiet break.
    #[test]
    fn the_demo_song_is_a_flashback_except_in_its_break() {
        let (mut p, mut song) = (Pace::new(), crate::demo::DemoAudio::default());
        let (mut onsets, mut moods) = ([0; 4], Vec::new());
        for i in 0..60 * 62 {
            let t = i as f64 / 60.0;
            let a = song.advance(t);
            let hit = std::array::from_fn(|k| if a.onsets[k] != onsets[k] { a.impulse[k].max(0.3) } else { 0.0 });
            onsets = a.onsets;
            let f = Frame {
                t, dt: 1.0 / 60.0, audio: &a, hit, idle: 0.0, track: None, lyrics_alpha: 1.0, hud_alpha: 1.0,
                toast: None, warning: None, mode: ColorMode::TrueColor, tolerance: 3,
            };
            p.hear(&f);
            if i % 60 == 0 {
                moods.push(p.mood);
            }
        }
        let fast = moods[10..38].iter().filter(|m| **m == Mood::Flash).count();
        assert!(fast >= 22, "{moods:?}");
        assert!(moods[38..62].iter().any(|m| *m != Mood::Flash), "{moods:?}");
    }
}
