//! Turns PCM into band levels, beat impulses, tempo and tone features.
//!
//! Each hop runs one FFT. A band's onset is a jump in its spectral flux above
//! 1.4x the recent average (plus a margin for how much it normally wobbles). An onset sets that band's impulse, which then decays
//! smoothly to zero, so visuals react to hits and not to raw volume.

use rustfft::{Fft, FftPlanner, num_complex::Complex};
use std::{collections::VecDeque, sync::Arc};

pub const HOP: usize = 512;
const FFT: usize = 2048;
pub const BANDS: [(f32, f32); 4] = [(20.0, 90.0), (90.0, 250.0), (250.0, 2000.0), (4000.0, 16000.0)];
pub const SUB: usize = 0;
pub const KICK: usize = 1;
pub const MID: usize = 2;
pub const HIGH: usize = 3;

pub const SPECTRUM: usize = 64;
pub const WAVE: usize = 512;

const THRESHOLD: f32 = 1.4;
/// Extra margin in standard deviations, so steady noise does not count as beats.
const MARGIN: [f32; 4] = [2.5, 2.3, 2.0, 1.0];
/// A band this far below the loudest partial only holds leakage from other bands.
const PRESENCE: [f32; 4] = [0.10, 0.08, 0.03, 0.004];
/// Decay time constants per band, seconds. Low drums ring longer than hats.
const DECAY: [f32; 4] = [0.24, 0.18, 0.14, 0.09];
/// Shortest gap between two onsets in one band, seconds.
const REFRACTORY: [f32; 4] = [0.14, 0.12, 0.10, 0.07];
/// Below this RMS (about -86 dBFS) the output counts as silent.
const SILENCE: f32 = 5e-5;

/// Slowly averaged tone features used to guess a genre.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Features {
    pub bpm: Option<f32>,
    /// Share of the spectrum below 250 Hz.
    pub bass_ratio: f32,
    /// Spectral centroid, 0 = dark, 1 = 8 kHz and up.
    pub brightness: f32,
    /// Drum-like onsets per second.
    pub onset_rate: f32,
    /// 0 = pure tones, 1 = noise.
    pub flatness: f32,
}

/// Snapshot the renderer reads every frame.
#[derive(Clone, Debug)]
pub struct AudioFrame {
    /// Beat impulses per band, 1.0 on a strong hit and decaying to 0.0.
    pub impulse: [f32; 4],
    /// Onsets seen so far per band. A change means "a hit just happened".
    pub onsets: [u64; 4],
    /// Smoothed band levels, 0..=1, independent of the system volume.
    pub level: [f32; 4],
    /// Log-spaced spectrum, 0..=1.
    pub spectrum: [f32; SPECTRUM],
    /// Latest waveform, scaled to roughly -1..=1.
    pub wave: Vec<f32>,
    /// Slow loudness envelope for swells and crescendos, 0..=1.
    pub swell: f32,
    /// Set to 1.0 when the bass slams back in after a quieter part, then decays.
    pub drop: f32,
    pub bpm: Option<f32>,
    pub features: Features,
    /// Seconds since anything was audible.
    pub silence: f32,
    /// Seconds of audible sound since the last real silence.
    pub audible: f32,
}

impl Default for AudioFrame {
    fn default() -> Self {
        Self {
            impulse: [0.0; 4],
            onsets: [0; 4],
            level: [0.0; 4],
            spectrum: [0.0; SPECTRUM],
            wave: vec![0.0; WAVE],
            swell: 0.0,
            drop: 0.0,
            bpm: None,
            features: Features::default(),
            silence: 1e6,
            audible: 0.0,
        }
    }
}

struct Band {
    bins: std::ops::Range<usize>,
    history: VecDeque<f32>,
    last_flux: f32,
    since: f32,
    peak: f32,
}

pub struct BeatDetector {
    rate: f32,
    fft: Arc<dyn Fft<f32>>,
    window: Vec<f32>,
    input: VecDeque<f32>,
    buf: Vec<Complex<f32>>,
    scratch: Vec<Complex<f32>>,
    mag: Vec<f32>,
    /// Log magnitudes of the last two frames, newest first.
    prev: [Vec<f32>; 2],
    /// Slow peak follower that makes everything volume-independent.
    peak: f32,
    bands: [Band; 4],
    spec_bins: Vec<(f32, f32)>,
    spec_peak: f32,
    tempo: Tempo,
    fast: f32,
    slow: f32,
    since_drop: f32,
    onset_times: VecDeque<f32>,
    time: f32,
    frame: AudioFrame,
}

impl BeatDetector {
    pub fn new(rate: f32) -> Self {
        let fft = FftPlanner::new().plan_fft_forward(FFT);
        let hz = rate / FFT as f32;
        let bins = |lo: f32, hi: f32| {
            let a = ((lo / hz).ceil() as usize).max(1);
            a..((hi / hz).floor() as usize + 1).clamp(a + 1, FFT / 2)
        };
        let window: Vec<f32> =
            (0..FFT).map(|i| 0.5 - 0.5 * (std::f32::consts::TAU * i as f32 / FFT as f32).cos()).collect();
        let spec_bins = (0..SPECTRUM)
            .map(|i| {
                let f = |k: f32| 40.0 * (14_000.0f32 / 40.0).powf(k / SPECTRUM as f32) / hz;
                (f(i as f32), f(i as f32 + 1.0))
            })
            .collect();
        Self {
            rate,
            scratch: vec![Complex::default(); fft.get_inplace_scratch_len()],
            fft,
            window,
            input: VecDeque::from(vec![0.0; FFT]),
            buf: vec![Complex::default(); FFT],
            mag: vec![0.0; FFT / 2],
            prev: [vec![0.0; FFT / 2], vec![0.0; FFT / 2]],
            peak: 1e-4,
            bands: BANDS.map(|(lo, hi)| Band {
                bins: bins(lo, hi),
                history: VecDeque::new(),
                last_flux: 0.0,
                since: 1.0,
                peak: 1e-3,
            }),
            spec_bins,
            spec_peak: 1e-3,
            tempo: Tempo::new(rate / HOP as f32),
            fast: 0.0,
            slow: 0.0,
            since_drop: 0.0,
            onset_times: VecDeque::new(),
            time: 0.0,
            frame: AudioFrame::default(),
        }
    }

    pub fn frame(&self) -> &AudioFrame {
        &self.frame
    }

    /// Consume exactly one hop of mono samples.
    pub fn process(&mut self, hop: &[f32]) {
        debug_assert_eq!(hop.len(), HOP);
        let dt = HOP as f32 / self.rate;
        self.time += dt;
        self.input.drain(..HOP);
        self.input.extend(hop);

        let rms = (hop.iter().map(|s| s * s).sum::<f32>() / HOP as f32).sqrt();
        let f = &mut self.frame;
        if rms > SILENCE {
            if f.silence > 1.5 {
                f.audible = 0.0;
            }
            f.silence = 0.0;
            f.audible += dt;
        } else {
            f.silence += dt;
        }

        for (o, (s, w)) in self.buf.iter_mut().zip(self.input.iter().zip(&self.window)) {
            *o = Complex::new(s * w, 0.0);
        }
        self.fft.process_with_scratch(&mut self.buf, &mut self.scratch);
        let norm = 4.0 / FFT as f32;
        let mut loudest = 0.0f32;
        for (m, c) in self.mag.iter_mut().zip(&self.buf) {
            *m = c.norm() * norm;
            loudest = loudest.max(*m);
        }
        // Rise at once, fall over ~8 s, so quiet passages stay quiet.
        self.peak = loudest.max(self.peak * (-dt / 8.0).exp()).max(1e-4);

        let logmag: Vec<f32> = self.mag.iter().map(|m| (1.0 + 40.0 * m / self.peak).ln()).collect();
        self.detect_onsets(&logmag, dt);
        self.update_levels(dt, rms);
        self.update_spectrum(dt);
        self.update_features(dt);
        self.prev.swap(0, 1);
        self.prev[0] = logmag;

        let gain = 0.8 / self.input.iter().skip(FFT - WAVE * 2).fold(self.peak, |m, s| m.max(s.abs()));
        for (i, w) in self.frame.wave.iter_mut().enumerate() {
            *w = self.input[FFT - WAVE * 2 + i * 2] * gain;
        }
    }

    fn detect_onsets(&mut self, now: &[f32], dt: f32) {
        let mut weighted = 0.0;
        let quiet = self.frame.silence > 0.05;
        for (i, b) in self.bands.iter_mut().enumerate() {
            let n = b.bins.len() as f32;
            let flux = b
                .bins
                .clone()
                .map(|k| {
                    let p = &self.prev[1];
                    // Comparing with neighbouring bins too hides vibrato in the
                    // upper bands. The low bands are too narrow for that.
                    let before = if i >= MID { p[k - 1].max(p[k]).max(p[(k + 1).min(p.len() - 1)]) } else { p[k] };
                    (now[k] - before).max(0.0)
                })
                .sum::<f32>()
                / n;

            let count = b.history.len().max(1) as f32;
            let mean = b.history.iter().sum::<f32>() / count;
            let var = b.history.iter().map(|x| (x - mean) * (x - mean)).sum::<f32>() / count;
            let floor = [0.16, 0.14, 0.07, 0.06][i];
            let threshold = (mean * THRESHOLD + var.sqrt() * MARGIN[i]).max(floor);
            let loudest = self.mag[b.bins.clone()].iter().fold(0.0f32, |m, x| m.max(*x));
            let present = loudest > self.peak * PRESENCE[i];
            b.since += dt;
            let imp = &mut self.frame.impulse[i];
            *imp *= (-dt / DECAY[i]).exp();
            if *imp < 0.004 {
                *imp = 0.0;
            }
            let strength = (0.45 + 0.28 * (flux / threshold - 1.0)).clamp(0.45, 1.0);
            if !quiet && present && flux > threshold && flux > b.last_flux && b.since > REFRACTORY[i] {
                b.since = 0.0;
                self.frame.onsets[i] += 1;
                *imp = imp.max(strength);
                if i != HIGH {
                    self.onset_times.push_back(self.time);
                }
            } else if b.since < 0.035 && flux > threshold {
                // The attack is still building: let the impulse reach its peak.
                *imp = imp.max(strength);
            }
            b.last_flux = flux;
            // Clip hits, otherwise one loud beat hides the next few.
            b.history.push_back(flux.min(threshold * 1.2));
            if b.history.len() as f32 * dt > 1.2 {
                b.history.pop_front();
            }
            weighted += flux * [1.0, 1.0, 0.7, 0.35][i];
        }
        self.tempo.push(if quiet { 0.0 } else { weighted });
        self.frame.bpm = self.tempo.bpm;
    }

    fn update_levels(&mut self, dt: f32, rms: f32) {
        for (i, b) in self.bands.iter_mut().enumerate() {
            let e = (self.mag[b.bins.clone()].iter().map(|m| m * m).sum::<f32>()).sqrt();
            b.peak = e.max(b.peak * (-dt / 10.0).exp()).max(self.peak * 0.05);
            let target = (e / b.peak).powf(0.7);
            let l = &mut self.frame.level[i];
            let tau = if target > *l { 0.03 } else { 0.22 };
            *l += (target - *l) * (1.0 - (-dt / tau).exp());
        }
        let follow = |x: &mut f32, tau: f32| *x += (rms - *x) * (1.0 - (-dt / tau).exp());
        follow(&mut self.fast, 0.35);
        follow(&mut self.slow, 5.0);
        let f = &mut self.frame;
        let target = (rms / (self.peak * 0.9)).clamp(0.0, 1.0).powf(0.8);
        f.swell += (target - f.swell) * (1.0 - (-dt / 0.6).exp());
        f.drop *= (-dt / 0.7).exp();
        self.since_drop += dt;
        let slam = f.impulse[SUB].max(f.impulse[KICK]) > 0.7;
        if slam && self.time > 6.0 && self.since_drop > 6.0 && self.fast > self.slow * 1.45 {
            f.drop = 1.0;
            self.since_drop = 0.0;
        }
    }

    fn update_spectrum(&mut self, dt: f32) {
        let mut raw = [0.0f32; SPECTRUM];
        for (i, (lo, hi)) in self.spec_bins.iter().enumerate() {
            let (a, b) = (lo.floor() as usize, (hi.ceil() as usize).min(self.mag.len()));
            raw[i] = if hi - lo < 1.5 {
                // Narrower than an FFT bin: interpolate so bass bars stay smooth.
                let c = ((lo + hi) * 0.5).max(1.0);
                let k = c as usize;
                self.mag[k] + (self.mag[k + 1] - self.mag[k]) * c.fract()
            } else {
                self.mag[a.max(1)..b].iter().fold(0.0f32, |m, x| m.max(*x))
            };
            // Music falls off toward the treble; tilt it back to look balanced.
            raw[i] *= 1.0 + 5.0 * (i as f32 / SPECTRUM as f32).powi(2);
        }
        let top = raw.iter().fold(0.0f32, |m, x| m.max(*x));
        self.spec_peak = top.max(self.spec_peak * (-dt / 6.0).exp()).max(1e-4);
        for (s, r) in self.frame.spectrum.iter_mut().zip(raw) {
            let db = 20.0 * (r / self.spec_peak).max(1e-4).log10();
            let target = ((db + 48.0) / 48.0).clamp(0.0, 1.0).powf(1.3);
            let tau = if target > *s { 0.02 } else { 0.16 };
            *s += (target - *s) * (1.0 - (-dt / tau).exp());
        }
    }

    fn update_features(&mut self, dt: f32) {
        while self.onset_times.front().is_some_and(|t| self.time - t > 6.0) {
            self.onset_times.pop_front();
        }
        if self.frame.silence > 0.1 {
            return;
        }
        let hz = self.rate / FFT as f32;
        let top = ((16_000.0 / hz) as usize).min(self.mag.len());
        let (mut sum, mut low, mut weighted, mut logs) = (1e-9, 0.0, 0.0, 0.0);
        for (k, m) in self.mag[1..top].iter().enumerate() {
            let f = (k + 1) as f32 * hz;
            sum += m;
            weighted += m * f;
            logs += (m + 1e-9).ln();
            if f < 250.0 {
                low += m;
            }
        }
        let n = (top - 1) as f32;
        let ft = &mut self.frame.features;
        // Settle quickly at first, then average over about 8 s.
        let k = 1.0 - (-dt / self.frame.audible.clamp(0.3, 8.0)).exp();
        ft.bass_ratio += (low / sum - ft.bass_ratio) * k;
        ft.brightness += ((weighted / sum / 8000.0).min(1.0) - ft.brightness) * k;
        ft.flatness += (((logs / n).exp() / (sum / n)).min(1.0) - ft.flatness) * k;
        ft.onset_rate = self.onset_times.len() as f32 / 6.0f32.min(self.time.max(1.0));
        ft.bpm = self.tempo.bpm;
    }
}

/// Tempo from the autocorrelation of the onset envelope.
struct Tempo {
    hz: f32,
    env: VecDeque<f32>,
    until_next: usize,
    candidate: f32,
    votes: u32,
    bpm: Option<f32>,
}

impl Tempo {
    const SECS: f32 = 10.0;

    fn new(hz: f32) -> Self {
        Self { hz, env: VecDeque::new(), until_next: 0, candidate: 0.0, votes: 0, bpm: None }
    }

    fn push(&mut self, x: f32) {
        self.env.push_back(x);
        if self.env.len() as f32 > Self::SECS * self.hz {
            self.env.pop_front();
        }
        if self.until_next > 0 {
            self.until_next -= 1;
            return;
        }
        self.until_next = (self.hz * 0.5) as usize;
        if self.env.len() as f32 >= self.hz * 4.0 {
            self.settle();
        }
    }

    /// Require agreement between estimates before switching tempo.
    fn settle(&mut self) {
        let Some(new) = self.estimate() else {
            // No pulse for a while, e.g. silence between tracks.
            self.votes = 0;
            if self.env.iter().all(|x| *x < 0.02) {
                self.bpm = None;
            }
            return;
        };
        if let Some(b) = &mut self.bpm
            && (new / *b - 1.0).abs() < 0.04 {
                *b += (new - *b) * 0.25;
                self.votes = 0;
                return;
            }
        if (new / self.candidate - 1.0).abs() < 0.04 {
            self.votes += 1;
        } else {
            (self.candidate, self.votes) = (new, 1);
        }
        if self.votes >= if self.bpm.is_some() { 5 } else { 2 } {
            self.bpm = Some(new);
            self.votes = 0;
        }
    }

    fn estimate(&self) -> Option<f32> {
        let n = self.env.len();
        let mean = self.env.iter().sum::<f32>() / n as f32;
        let x: Vec<f32> = self.env.iter().map(|v| (v - mean).max(-mean * 0.5)).collect();
        let energy = x.iter().map(|v| v * v).sum::<f32>() / n as f32;
        if energy < 1e-5 {
            return None;
        }
        let max_lag = (n / 2).min((self.hz * 60.0 / 55.0 * 4.0) as usize + 2);
        let ac: Vec<f32> = (0..max_lag)
            .map(|lag| {
                let m = n - lag;
                x[..m].iter().zip(&x[lag..]).map(|(a, b)| a * b).sum::<f32>() / m as f32 / energy
            })
            .collect();
        let at = |lag: f32| {
            let i = lag as usize;
            if i + 1 >= ac.len() { 0.0 } else { ac[i] + (ac[i + 1] - ac[i]) * lag.fract() }
        };
        let mut best = (0.0f32, 0.0f32);
        let mut bpm = 60.0f32;
        while bpm <= 200.0 {
            let lag = self.hz * 60.0 / bpm;
            // Real beats repeat at 2x and 4x the period as well.
            let comb = at(lag) + 0.6 * at(lag * 2.0) + 0.4 * at(lag * 4.0);
            let prior = (-0.5 * ((bpm / 118.0).log2() / 0.75).powi(2)).exp();
            let s = comb * prior;
            if s > best.0 {
                best = (s, bpm);
            }
            bpm += 0.25;
        }
        (best.0 > 0.18).then_some(best.1)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::demo::{Synth, noise};

    fn run(rate: f32, secs: f32, mut f: impl FnMut(f32) -> f32, mut each: impl FnMut(f32, &AudioFrame)) -> BeatDetector {
        let mut d = BeatDetector::new(rate);
        let hops = (secs * rate) as usize / HOP;
        for h in 0..hops {
            let hop: Vec<f32> = (0..HOP).map(|i| f((h * HOP + i) as f32 / rate)).collect();
            d.process(&hop);
            each((h + 1) as f32 * HOP as f32 / rate, d.frame());
        }
        d
    }

    fn kick(t: f32) -> f32 {
        (std::f32::consts::TAU * (52.0 * t + 4.0 * (1.0 - (-t * 30.0).exp()))).sin() * (-t * 9.0).exp()
    }

    #[test]
    fn finds_every_kick_and_the_tempo() {
        for bpm in [90.0f32, 128.0, 150.0] {
            let period = 60.0 / bpm;
            let mut hits = Vec::new();
            let mut seen = 0;
            let d = run(48_000.0, 16.0, |t| 0.5 * kick(t % period), |t, f| {
                if f.onsets[SUB] > seen {
                    seen = f.onsets[SUB];
                    hits.push(t);
                }
            });
            let expected = (16.0 / period) as i32;
            assert!((hits.len() as i32 - expected).abs() <= 1, "{bpm}: {} hits, wanted {expected}", hits.len());
            for h in &hits[1..] {
                let late = h % period;
                assert!(late < 0.045 || period - late < 0.02, "{bpm}: hit {late:.3}s after the beat");
            }
            let got = d.frame().bpm.expect("tempo");
            assert!((got - bpm).abs() < 2.5, "wanted {bpm}, got {got}");
        }
    }

    #[test]
    fn steady_sound_has_no_beats() {
        let d = run(48_000.0, 6.0, |t| 0.3 * (std::f32::consts::TAU * 440.0 * t).sin(), |_, _| {});
        assert!(d.frame().onsets.iter().sum::<u64>() <= 4, "{:?}", d.frame().onsets);
        assert!(d.frame().impulse.iter().all(|i| *i < 0.01));
        let mut i = 0;
        let d = run(48_000.0, 8.0, |_| { i += 1; 0.2 * noise(i) }, |_, _| {});
        // Noise wobbles at random; an odd false hit is fine, a rhythm is not.
        assert!(d.frame().onsets.iter().all(|o| *o < 16), "{:?}", d.frame().onsets);
    }

    #[test]
    fn full_mix_keeps_its_beats() {
        // Drums play on every beat until bar 8, at 13.5 s.
        let mut s = Synth::default();
        let spb = 60.0 / crate::demo::BPM;
        let (mut kicks, mut snares) = (vec![false; 28], vec![false; 28]);
        let mut seen = [0; 4];
        let d = run(48_000.0, 13.5, |t| s.sample(t), |t, f| {
            let beat = (t / spb) as usize;
            if t - beat as f32 * spb < 0.06 && beat < 28 {
                kicks[beat] |= f.onsets[SUB] > seen[SUB] || f.onsets[KICK] > seen[KICK];
                snares[beat] |= f.onsets[MID] > seen[MID];
            }
            seen = f.onsets;
        });
        let caught = |v: &[bool]| v.iter().filter(|x| **x).count();
        assert!(caught(&kicks) >= 26, "{kicks:?}");
        assert!(snares.iter().skip(1).step_by(2).filter(|x| **x).count() >= 12, "{snares:?}");
        assert!(d.frame().onsets[HIGH] >= 20, "hats {:?}", d.frame().onsets);
        assert!((d.frame().bpm.unwrap() - 124.0).abs() < 2.5, "{:?}", d.frame().bpm);
    }

    #[test]
    fn volume_does_not_matter() {
        let count = |gain: f32| {
            let mut s = Synth::default();
            run(48_000.0, 10.0, |t| gain * s.sample(t), |_, _| {}).frame().onsets
        };
        assert_eq!(count(1.0), count(0.01));
    }

    #[test]
    fn hats_land_in_the_high_band() {
        let mut i = 0;
        let mut last = 0.0;
        let d = run(44_100.0, 6.0, |t| {
            i += 1;
            let x = noise(i);
            let hp = x - last;
            last = x;
            0.2 * hp * (-(t % 0.25) * 60.0).exp()
        }, |_, _| {});
        let o = d.frame().onsets;
        assert!((20..=26).contains(&o[HIGH]), "{o:?}");
        assert!(o[SUB] <= 3, "{o:?}");
    }

    #[test]
    fn impulses_decay_smoothly_and_silence_is_noticed() {
        let mut prev = 0.0;
        let mut peak = 0.0f32;
        let d = run(48_000.0, 3.0, |t| if t < 0.4 { kick(t) } else { 0.0 }, |t, f| {
            if t > 0.1 {
                assert!(f.impulse[SUB] <= prev + 1e-6);
            }
            prev = f.impulse[SUB];
            peak = peak.max(prev);
        });
        assert!(peak > 0.8 && peak <= 1.0, "{peak}");
        assert_eq!(d.frame().impulse, [0.0; 4]);
        assert!((d.frame().silence - 2.6).abs() < 0.1);
    }
}
