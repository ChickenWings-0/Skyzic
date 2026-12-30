//! Playback clock: turns the sparse position reports an OS media session gives
//! us into a smooth position that can be sampled every frame.

use std::time::{Duration, Instant};

/// Reports further than this from our own estimate are treated as a seek.
const SEEK_THRESHOLD: f64 = 0.75;
/// A timeline this recent when the title changes belongs to the new track.
const SAME_CHANGE: Duration = Duration::from_millis(1500);
/// Time constant for blending in small corrections. It must be larger than
/// `SEEK_THRESHOLD` so a negative correction never makes the clock run backwards.
const SLEW_TAU: f64 = 1.0;

/// One timeline report: `position` seconds, valid at instant `at`.
#[derive(Clone, Copy, Debug)]
pub struct Report {
    pub position: Option<f64>,
    pub at: Instant,
    pub rate: f64,
    pub playing: bool,
    pub duration: Option<f64>,
    /// Changes whenever the player publishes a new timeline.
    pub stamp: u64,
}

#[derive(Clone, Debug)]
pub struct PlaybackClock {
    base: f64,
    at: Instant,
    rate: f64,
    playing: bool,
    /// Correction still being blended in, relative to `base`/`at`.
    slew: f64,
    duration: Option<f64>,
    /// Latest timeline stamp and when we first saw it.
    stamp: Option<(u64, Instant)>,
}

impl PlaybackClock {
    pub fn new(now: Instant) -> Self {
        Self { base: 0.0, at: now, rate: 1.0, playing: false, slew: 0.0, duration: None, stamp: None }
    }

    pub fn position(&self, now: Instant) -> f64 {
        let mut p = self.base;
        if self.playing {
            let dt = now.saturating_duration_since(self.at).as_secs_f64();
            p += dt * self.rate + self.slew * (1.0 - (-dt / SLEW_TAU).exp());
        }
        match self.duration {
            Some(d) if d > 0.0 => p.clamp(0.0, d),
            _ => p.max(0.0),
        }
    }

    /// Seconds of song in a second.
    pub fn rate(&self) -> f64 {
        self.rate.clamp(0.1, 10.0)
    }

    pub fn is_playing(&self) -> bool {
        self.playing
    }

    fn rebase(&mut self, position: f64, now: Instant) {
        self.base = position;
        self.at = now;
        self.slew = 0.0;
    }

    /// Hard-set the position (track identified by fingerprint, for example).
    pub fn set(&mut self, position: f64, now: Instant) {
        self.rebase(position.max(0.0), now);
    }

    /// Stop now, taking back `rewind` seconds that ran past the real stop.
    pub fn freeze(&mut self, rewind: f64, now: Instant) {
        if self.playing {
            let p = (self.position(now) - rewind).max(0.0);
            self.rebase(p, now);
            self.playing = false;
        }
    }

    pub fn resume(&mut self, now: Instant) {
        if !self.playing {
            self.rebase(self.base, now);
            self.playing = true;
        }
    }

    /// A different track started. Players publish title and timeline separately,
    /// in either order. A timeline we have had for a while still describes the
    /// previous song, so start from zero; the new one will follow.
    pub fn start_track(&mut self, r: &Report, now: Instant) {
        let seen = self.stamp.filter(|(s, _)| *s == r.stamp).map(|(_, t)| t);
        let stale = seen.is_some_and(|t| now.saturating_duration_since(t) > SAME_CHANGE);
        self.duration = r.duration;
        self.rate = r.rate;
        self.playing = r.playing;
        let p = if stale { 0.0 } else { reported_now(r, now).unwrap_or(0.0) };
        self.stamp = Some((r.stamp, seen.unwrap_or(now)));
        self.rebase(p, now);
    }

    /// Feed the latest report for the current track.
    pub fn update(&mut self, r: &Report, now: Instant) {
        let estimate = self.position(now);
        let fresh = self.stamp.is_none_or(|(s, _)| s != r.stamp);
        let toggled = self.playing != r.playing;
        if !fresh && !toggled && self.rate == r.rate && self.duration == r.duration {
            return;
        }
        self.duration = r.duration;
        self.rate = r.rate;
        if fresh {
            self.stamp = Some((r.stamp, now));
        }
        self.playing = r.playing;
        self.rebase(estimate, now);

        if let (true, Some(target)) = (fresh, reported_now(r, now)) {
            let diff = target - estimate;
            if !r.playing || diff.abs() > SEEK_THRESHOLD {
                self.base = target;
            } else {
                self.slew = diff;
            }
        }
    }
}

fn reported_now(r: &Report, now: Instant) -> Option<f64> {
    let mut p = r.position?;
    if r.playing {
        p += now.saturating_duration_since(r.at).min(Duration::from_secs(86_400)).as_secs_f64() * r.rate;
    }
    Some(match r.duration {
        Some(d) if d > 0.0 => p.clamp(0.0, d),
        _ => p.max(0.0),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rep(position: f64, at: Instant, playing: bool, stamp: u64) -> Report {
        Report { position: Some(position), at, rate: 1.0, playing, duration: Some(200.0), stamp }
    }
    fn s(x: f64) -> Duration {
        Duration::from_secs_f64(x)
    }

    #[test]
    fn interpolates_between_reports() {
        let t = Instant::now();
        let mut c = PlaybackClock::new(t);
        c.start_track(&rep(10.0, t, true, 1), t);
        assert!((c.position(t + s(2.5)) - 12.5).abs() < 1e-6);
        // The same stale report arriving again must not pull the clock back.
        c.update(&rep(10.0, t, true, 1), t + s(3.0));
        assert!((c.position(t + s(3.0)) - 13.0).abs() < 1e-6);
    }

    #[test]
    fn small_errors_slew_monotonically() {
        let t = Instant::now();
        let mut c = PlaybackClock::new(t);
        c.start_track(&rep(0.0, t, true, 1), t);
        c.update(&rep(4.3, t + s(5.0), true, 2), t + s(5.0));
        let mut last = c.position(t + s(5.0));
        assert!((last - 5.0).abs() < 1e-6, "no visible jump");
        for i in 1..600 {
            let p = c.position(t + s(5.0 + i as f64 / 60.0));
            assert!(p > last);
            last = p;
        }
        assert!((last - (4.3 + 599.0 / 60.0)).abs() < 0.01);
    }

    #[test]
    fn seek_snaps_and_pause_freezes() {
        let t = Instant::now();
        let mut c = PlaybackClock::new(t);
        c.start_track(&rep(0.0, t, true, 1), t);
        c.update(&rep(90.0, t + s(1.0), true, 2), t + s(1.0));
        assert!((c.position(t + s(1.0)) - 90.0).abs() < 1e-6);
        // Paused without a new timeline: hold the interpolated position.
        c.update(&rep(90.0, t + s(1.0), false, 2), t + s(3.0));
        assert!((c.position(t + s(50.0)) - 92.0).abs() < 1e-6);
        c.update(&rep(90.0, t + s(1.0), true, 2), t + s(60.0));
        assert!((c.position(t + s(61.0)) - 93.0).abs() < 1e-6);
    }

    #[test]
    fn late_timeline_after_track_change_starts_at_zero() {
        let t = Instant::now();
        let mut c = PlaybackClock::new(t);
        c.start_track(&rep(150.0, t, true, 1), t);
        c.start_track(&rep(150.0, t, true, 1), t + s(10.0));
        assert!(c.position(t + s(10.0)) < 0.01);
        c.update(&rep(1.5, t + s(11.0), true, 2), t + s(11.0));
        assert!((c.position(t + s(11.0)) - 1.0).abs() < 0.51);
    }

    #[test]
    fn timeline_just_before_the_title_is_kept() {
        let t = Instant::now();
        let mut c = PlaybackClock::new(t);
        c.start_track(&rep(100.0, t, true, 1), t);
        c.update(&rep(30.0, t + s(10.0), true, 2), t + s(10.0));
        c.start_track(&rep(30.0, t + s(10.0), true, 2), t + s(10.3));
        assert!((c.position(t + s(10.3)) - 30.3).abs() < 1e-6);
    }

    #[test]
    fn never_runs_past_the_end() {
        let t = Instant::now();
        let mut c = PlaybackClock::new(t);
        c.start_track(&rep(199.0, t, true, 1), t);
        assert_eq!(c.position(t + s(30.0)), 200.0);
    }
}
