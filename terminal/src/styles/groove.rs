//! The beat as styles 4 to 9 use it: a tempo folded into the style's own range,
//! a clock that counts beats, and the moments the picture may change.

use super::{
    Frame,
    pace::{MIN_GAP, Mood, Pace},
};
use crate::{
    beat_detector::{HIGH, KICK, MID, SPECTRUM, SUB, WAVE},
};

/// How a style reads the tempo.
#[derive(Clone, Copy)]
pub struct Tempo {
    /// Detected tempos are doubled or halved into this range.
    pub range: (f32, f32),
    /// Upper end of every step in beats per minute, and beats per picture.
    pub steps: &'static [(f32, f32)],
    /// The first step is for music without a beat.
    pub free: bool,
    /// Never cuts on a drop.
    pub calm: bool,
}

impl Tempo {
    /// The tempo in this style's range. Detectors often hear half or double.
    pub fn fold(&self, bpm: f32) -> f32 {
        let (lo, hi) = self.range;
        let mut b = bpm.max(1.0);
        while b < lo {
            b *= 2.0;
        }
        while b > hi {
            b *= 0.5;
        }
        b
    }

    /// Which step a folded tempo belongs to. Soft music counts as one slower.
    pub fn step(&self, bpm: Option<f32>, soft: bool) -> usize {
        let Some(b) = bpm else { return 0 };
        let first = self.free as usize;
        let i = self.steps[first..].iter().position(|s| b < s.0).unwrap_or(self.steps.len() - 1 - first) + first;
        if soft { i.saturating_sub(1) } else { i }
    }
}

/// Shortest time between two pulses of large lights: below three a second.
const LAMP_GAP: f32 = 0.36;

#[derive(Clone)]
pub struct Groove {
    tempo: Tempo,
    pace: Pace,
    pub step: usize,
    doubt: (usize, f64),
    pub bpm: f32,
    /// Beats so far, running smoothly.
    pub beat: f32,
    nudge: f32,
    /// Real hits so far, and seconds since the last one.
    pub count: u32,
    pub since_hit: f32,
    pub kick: f32,
    pub snare: f32,
    pub hat: f32,
    pub bass: f32,
    pub warm: f32,
    pub air: f32,
    pub swell: f32,
    pub drop: f32,
    /// The kick as large lights show it.
    pub lamp: f32,
    since_lamp: f32,
    pub bars: [f32; SPECTRUM],
    pub wave: Vec<f32>,
    /// Distance travelled: further on fast songs and on every kick.
    pub way: f32,
    cut_at: (f32, f64),
}

impl Groove {
    pub fn new(tempo: Tempo) -> Self {
        let bpm = (tempo.range.0 + tempo.range.1) * 0.42;
        Self {
            tempo,
            pace: Pace::new(),
            step: 0,
            doubt: (0, 0.0),
            bpm,
            beat: 0.0,
            nudge: 0.0,
            count: 0,
            since_hit: 9.0,
            kick: 0.0,
            snare: 0.0,
            hat: 0.0,
            bass: 0.0,
            warm: 0.0,
            air: 0.0,
            swell: 0.0,
            drop: 0.0,
            lamp: 0.0,
            since_lamp: 9.0,
            bars: [0.0; SPECTRUM],
            wave: vec![0.0; WAVE],
            way: 0.0,
            cut_at: (0.0, 0.0),
        }
    }

    /// Listen to one frame. True if the picture should change now; `asked` makes
    /// that the next possible beat.
    pub fn hear(&mut self, f: &Frame, asked: bool) -> bool {
        let a = f.audio;
        let live = 1.0 - f.idle;
        let ease = |old: &mut f32, to: f32, up: f32, down: f32| *old += (to - *old) * (1.0 - (-f.dt * if to > *old { up } else { down }).exp());
        ease(&mut self.kick, a.impulse[KICK].max(a.impulse[SUB]) * live, 40.0, 14.0);
        ease(&mut self.snare, a.impulse[MID] * live, 40.0, 14.0);
        ease(&mut self.hat, a.impulse[HIGH] * live, 50.0, 18.0);
        ease(&mut self.bass, a.level[SUB].max(a.level[KICK]) * live, 7.0, 2.6);
        ease(&mut self.warm, a.level[MID] * live, 6.0, 2.2);
        ease(&mut self.air, a.level[HIGH] * live, 6.0, 2.2);
        ease(&mut self.swell, a.swell * live, 2.0, 1.2);
        self.drop = a.drop * live;
        for (b, v) in self.bars.iter_mut().zip(&a.spectrum) {
            ease(b, v * live, 22.0, 6.0);
        }
        for (w, v) in self.wave.iter_mut().zip(&a.wave) {
            *w = v * live;
        }

        self.since_lamp += f.dt;
        if self.kick > self.lamp + 0.05 && self.since_lamp > LAMP_GAP {
            self.since_lamp = 0.0;
        }
        self.lamp = if self.since_lamp < 0.10 { self.lamp.max(self.kick) } else { self.lamp * (-f.dt * 6.0).exp() };

        let folded = a.features.bpm.map(|b| self.tempo.fold(b));
        if let Some(b) = folded {
            self.bpm += (b - self.bpm) * (1.0 - (-f.dt * 2.0).exp());
        }
        let hit = self.pace.hear(f);
        let fits = self.tempo.step(folded, self.pace.mood == Mood::Soft);
        if fits != self.doubt.0 {
            self.doubt = (fits, f.t);
        }
        // One odd bar changes nothing.
        if fits != self.step && f.t - self.doubt.1 > 1.5 {
            self.step = fits;
        }

        // Real hits pull the clock gently towards the beat.
        let low = f.hit[KICK].max(f.hit[SUB]) * live;
        self.since_hit += f.dt;
        if low > 0.45 && self.since_hit > 0.20 {
            self.count += 1;
            self.since_hit = 0.0;
            let off = self.beat - self.beat.round();
            // Hits far from a beat may be syncopation, so they pull less.
            self.nudge = -off * if off.abs() < 0.25 { 0.5 } else { 0.12 };
        }
        let run = f.dt * self.bpm / 60.0 * live.max(0.25);
        let pull = (self.nudge * (1.0 - (-f.dt * 8.0).exp())).max(-run * 0.6);
        self.nudge -= pull;
        self.beat += run + pull;
        self.way += run * (0.7 + 1.1 * self.kick);

        let gap = f.t - self.cut_at.1;
        let beats = self.beat - self.cut_at.0;
        let due = beats >= self.tempo.steps[self.step].1 - 0.35;
        let slam = !self.tempo.calm && a.drop > 0.9 && gap > 1.5 && live > 0.5;
        if slam || hit.is_some() && gap >= MIN_GAP && (due || asked && gap >= 0.8) {
            self.cut_at = (self.beat, f.t);
            return true;
        }
        false
    }
}

#[cfg(test)]
pub mod tests {
    use super::*;
    use crate::{beat_detector::AudioFrame, renderer::ColorMode};

    /// `secs` of a kick at `bpm`, given to `each` frame by frame.
    pub fn drum(bpm: f64, strength: f32, secs: usize, mut each: impl FnMut(&Frame)) {
        let mut n = 0;
        for i in 0..60 * secs {
            let t = i as f64 / 60.0;
            let phase = (t * bpm / 60.0).fract() as f32;
            let mut audio = AudioFrame { level: [strength * 0.7; 4], ..Default::default() };
            audio.features.bpm = Some(bpm as f32);
            audio.impulse[KICK] = strength * (-phase * 6.0).exp();
            let mut hit = [0.0; 4];
            if t * bpm / 60.0 >= n as f64 {
                n += 1;
                hit[KICK] = strength;
            }
            each(&Frame {
                t, dt: 1.0 / 60.0, audio: &audio, hit, idle: 0.0, track: None, lyrics_alpha: 1.0, hud_alpha: 1.0,
                toast: None, warning: None, mode: ColorMode::TrueColor, tolerance: 3,
            });
        }
    }

    const CLUB: Tempo = Tempo { range: (90.0, 180.0), steps: &[(110.0, 4.0), (128.0, 4.0), (150.0, 2.0), (f32::MAX, 2.0)], free: false, calm: false };

    #[test]
    fn tempos_fold_into_the_range_and_find_their_step() {
        assert_eq!((CLUB.fold(64.0), CLUB.fold(200.0), CLUB.fold(128.0)), (128.0, 100.0, 128.0));
        assert_eq!([100.0, 120.0, 140.0, 174.0].map(|b| CLUB.step(Some(b), false)), [0, 1, 2, 3]);
        assert_eq!((CLUB.step(Some(140.0), true), CLUB.step(None, false)), (1, 0));
        let free = Tempo { range: (50.0, 140.0), steps: &[(0.0, 20.0), (80.0, 16.0), (120.0, 8.0), (f32::MAX, 4.0)], free: true, calm: true };
        assert_eq!((free.step(None, false), free.step(Some(70.0), false), free.step(Some(130.0), false)), (0, 1, 3));
    }

    #[test]
    fn pictures_change_with_the_tempo_but_never_too_fast() {
        for (bpm, least, most) in [(100.0, 0.35, 0.50), (140.0, 1.0, 1.25), (174.0, 1.2, 1.6), (720.0, 0.2, 2.9)] {
            let mut g = Groove::new(CLUB);
            let mut cuts = Vec::new();
            drum(bpm, 0.9, 30, |f| if g.hear(f, false) { cuts.push(f.t) });
            let rate = cuts.iter().filter(|t| **t > 10.0).count() as f64 / 20.0;
            assert!((least..=most).contains(&rate), "{bpm} bpm: {rate} a second");
            assert!(cuts.windows(2).all(|w| w[1] - w[0] >= MIN_GAP), "{bpm} bpm: too fast for the eye");
        }
    }

    #[test]
    fn large_lights_never_strobe() {
        for bpm in [128.0, 300.0, 720.0] {
            let mut g = Groove::new(CLUB);
            let (mut last, mut rising, mut pulses) = (0.0, false, 0);
            drum(bpm, 1.0, 10, |f| {
                g.hear(f, false);
                if g.lamp > last + 1e-4 {
                    pulses += !rising as i32;
                    rising = true;
                } else if g.lamp < last - 1e-4 {
                    rising = false;
                }
                last = g.lamp;
            });
            assert!((10..=30).contains(&pulses), "{bpm} bpm: {pulses} pulses in ten seconds");
        }
    }

    #[test]
    fn the_beat_clock_runs_forwards_and_locks_on() {
        let mut g = Groove::new(CLUB);
        let mut last = 0.0;
        let mut off = 0.0f32;
        drum(126.0, 0.9, 20, |f| {
            g.hear(f, false);
            assert!(g.beat >= last);
            last = g.beat;
            if f.hit[KICK] > 0.0 && f.t > 12.0 {
                off = off.max((g.beat - g.beat.round()).abs());
            }
        });
        assert!(off < 0.12, "drifts by {off}");
    }
}
