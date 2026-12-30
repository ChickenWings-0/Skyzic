//! A built-in song for `--demo`, previews and tests: a small drum-and-bass-line
//! synth plus original lyrics, so the visuals can run with nothing playing.

use crate::{
    beat_detector::{AudioFrame, BeatDetector, HOP},
    lyrics::{Line, Lyrics, fill_words},
};
use std::f32::consts::TAU;

pub const BPM: f32 = 124.0;
pub const DURATION: f64 = 96.0;
const RATE: f32 = 48_000.0;

/// Deterministic white noise, -1..=1.
pub fn noise(i: u32) -> f32 {
    let mut x = i.wrapping_mul(0x9E37_79B9) ^ 0x5bd1_e995;
    x ^= x >> 15;
    x = x.wrapping_mul(0x85eb_ca6b);
    x ^= x >> 13;
    x = x.wrapping_mul(0xc2b2_ae35);
    x ^= x >> 16;
    x as f32 / u32::MAX as f32 * 2.0 - 1.0
}

#[derive(Default)]
pub struct Synth {
    n: u32,
    last_noise: f32,
}

impl Synth {
    pub fn sample(&mut self, t: f32) -> f32 {
        self.n = self.n.wrapping_add(1);
        let beat = t * BPM / 60.0;
        let bar = (beat / 4.0) as u32;
        // Every eighth bar the drums sit out, which sets up a drop.
        let breakdown = bar % 8 == 7;
        let spb = 60.0 / BPM;
        let mut out = 0.0;

        if !breakdown {
            let k = beat.fract() * spb;
            out += 0.7 * (TAU * (50.0 * k + 3.5 * (1.0 - (-k * 35.0).exp()))).sin() * (-k * 8.0).exp();
        }
        let white = noise(self.n);
        let hiss = white - self.last_noise;
        self.last_noise = white;
        let sn = ((beat + 1.0) % 2.0) * spb;
        if !breakdown {
            out += (0.22 * white + 0.2 * (TAU * 190.0 * sn).sin()) * (-sn * 16.0).exp();
        }
        let hat = ((beat + 0.5) % 1.0) * spb;
        out += 0.09 * hiss * (-hat * 45.0).exp();

        let root = [55.0, 43.65, 65.41, 49.0][(bar % 4) as usize];
        let eighth = (beat * 2.0).fract() * spb / 2.0;
        out += 0.2 * ((TAU * root * t).sin() + 0.3 * (TAU * root * 2.0 * t).sin()) * (1.0 - (-eighth * 90.0).exp());
        for (i, ratio) in [4.0, 5.0, 6.0, 8.0].iter().enumerate() {
            let vib = 1.0 + 0.002 * (TAU * 5.0 * t).sin();
            let trem = 0.6 + 0.4 * (TAU * (beat / 8.0 + i as f32 * 0.25)).sin();
            out += 0.045 * trem * (TAU * root * ratio * vib * t).sin();
        }
        let step = [8.0, 12.0, 10.0, 16.0][((beat * 4.0) as usize) % 4];
        let s = (beat * 4.0).fract() * spb / 4.0;
        out += 0.06 * (TAU * root * step * t).sin() * (-s * 14.0).exp();
        out * 0.7
    }
}

/// Plays the synth straight into the beat detector, without a sound device.
pub struct DemoAudio {
    synth: Synth,
    detector: BeatDetector,
    samples: u64,
}

impl Default for DemoAudio {
    fn default() -> Self {
        Self { synth: Synth::default(), detector: BeatDetector::new(RATE), samples: 0 }
    }
}

impl DemoAudio {
    /// Run the song forward to `t` seconds.
    pub fn advance(&mut self, t: f64) -> AudioFrame {
        let mut hop = [0.0; HOP];
        while (self.samples + HOP as u64) as f64 <= t * RATE as f64 {
            for (i, s) in hop.iter_mut().enumerate() {
                *s = self.synth.sample((self.samples + i as u64) as f32 / RATE);
            }
            self.detector.process(&hop);
            self.samples += HOP as u64;
        }
        self.detector.frame().clone()
    }
}

pub fn lyrics() -> Lyrics {
    const TEXT: &[(f64, &str)] = &[
        (5.8, "City lights are waking slow"),
        (9.7, "Every window starts to glow"),
        (13.6, "Turn the volume up tonight"),
        (17.4, "We are made of sound and light"),
        (21.3, "Hold on"),
        (23.2, "Feel the bassline pull you under"),
        (27.1, "Heartbeat rolling in like thunder"),
        (31.0, "Color every part of me"),
        (34.8, "Paint it on the frequency"),
        (46.5, "Oh, we never touch the ground"),
        (50.3, "Falling upward into sound"),
        (54.2, "Turn the volume up tonight"),
        (58.1, "We are made of sound and light"),
        (62.0, "Stay a little longer now"),
        (65.8, "Let the echo show us how"),
        (77.4, "Turn the volume up tonight"),
        (81.3, "We are made of sound and light"),
    ];
    let mut lines: Vec<Line> =
        TEXT.iter().map(|(t, s)| Line { start: *t, end: 0.0, text: (*s).into(), words: vec![] }).collect();
    fill_words(&mut lines);
    Lyrics {
        lines,
        word_synced: true,
        title: "Sound and Light".into(),
        artist: "beatscope demo".into(),
        duration: DURATION,
        ..Default::default()
    }
}
