//! Procedural scenes, one per genre family, and the crossfade between them.

use crate::{
    beat_detector::AudioFrame,
    renderer::{Canvas, Rgb, hex, smoothstep},
};
use serde::{Deserialize, Serialize};

mod aurora;
mod fire;
mod radial;
mod ribbons;
mod standby;
mod sunset;
mod tunnel;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum SceneKind {
    Edm,
    HipHop,
    Lofi,
    Rock,
    Synthwave,
    Classical,
}

/// Colours the lyrics and HUD borrow from a scene.
#[derive(Clone, Copy, Debug)]
pub struct Palette {
    /// Karaoke sweep, left to right.
    pub sweep: [Rgb; 3],
    pub accent: Rgb,
}

/// How lyrics react to the beat.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TextFx {
    Pulse,
    Glitch,
    Wave,
}

impl SceneKind {
    pub const ALL: [Self; 6] = [Self::Edm, Self::HipHop, Self::Lofi, Self::Rock, Self::Synthwave, Self::Classical];

    pub fn name(self) -> &'static str {
        match self {
            Self::Edm => "EDM / Techno",
            Self::HipHop => "Hip-Hop / Trap",
            Self::Lofi => "Lo-Fi / Jazz",
            Self::Rock => "Rock / Metal",
            Self::Synthwave => "Synthwave / Pop",
            Self::Classical => "Classical / Acoustic",
        }
    }

    /// Short name used on the command line.
    pub fn id(self) -> &'static str {
        match self {
            Self::Edm => "edm",
            Self::HipHop => "hiphop",
            Self::Lofi => "lofi",
            Self::Rock => "rock",
            Self::Synthwave => "synthwave",
            Self::Classical => "classical",
        }
    }

    pub fn palette(self) -> Palette {
        let p = |a, b, c, accent| Palette { sweep: [hex(a), hex(b), hex(c)], accent: hex(accent) };
        match self {
            Self::Edm => p(0x4DF3FF, 0x9D8CFF, 0xFF5CF4, 0x4DF3FF),
            Self::HipHop => p(0xFFE08A, 0xFFB02E, 0xFF5A6E, 0xFFC247),
            Self::Lofi => p(0xFFD9A0, 0xFFB7C5, 0x9FE3E0, 0xFFCB8E),
            Self::Rock => p(0xFFF6D8, 0xFFC04A, 0xFF6A2B, 0xFF8A3C),
            Self::Synthwave => p(0xFFD36E, 0xFF6EC7, 0x59E8FF, 0xFF7AD0),
            Self::Classical => p(0xFFF8E7, 0xBFE6FF, 0xF2D58B, 0xD9ECFF),
        }
    }

    pub fn text_fx(self) -> TextFx {
        match self {
            Self::Edm | Self::Rock => TextFx::Glitch,
            Self::HipHop | Self::Synthwave => TextFx::Pulse,
            Self::Lofi | Self::Classical => TextFx::Wave,
        }
    }
}

pub struct FrameCtx<'a> {
    /// Seconds since start, and since the previous frame.
    pub t: f32,
    pub dt: f32,
    pub audio: &'a AudioFrame,
    /// Impulse strength on the frame an onset arrives, otherwise 0.
    pub hit: [f32; 4],
}

impl FrameCtx<'_> {
    /// Spectrum at 0..=1 across the frequency range, interpolated.
    pub fn spectrum(&self, x: f32) -> f32 {
        let s = &self.audio.spectrum;
        let p = x.clamp(0.0, 1.0) * (s.len() - 1) as f32;
        let i = (p as usize).min(s.len() - 2);
        s[i] + (s[i + 1] - s[i]) * (p - i as f32)
    }
}

pub trait Scene: Send {
    /// Draw a full frame. Every pixel must be written; dots start cleared.
    fn render(&mut self, c: &mut Canvas, f: &FrameCtx);
}

fn build(kind: SceneKind) -> Box<dyn Scene> {
    match kind {
        SceneKind::Edm => Box::new(tunnel::Tunnel::default()),
        SceneKind::HipHop => Box::new(radial::Radial::default()),
        SceneKind::Lofi => Box::new(aurora::Aurora::default()),
        SceneKind::Rock => Box::new(fire::Fire::default()),
        SceneKind::Synthwave => Box::new(sunset::Sunset::default()),
        SceneKind::Classical => Box::new(ribbons::Ribbons::default()),
    }
}

/// Tiny generator for particles; quality does not matter here.
#[derive(Clone)]
pub(crate) struct Rng(u32);
impl Default for Rng {
    fn default() -> Self {
        Self(0x1234_5678)
    }
}
impl Rng {
    pub fn next(&mut self) -> f32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        (self.0 >> 8) as f32 / 16_777_216.0
    }
    pub fn range(&mut self, a: f32, b: f32) -> f32 {
        a + (b - a) * self.next()
    }
}

const FADE_SECS: f32 = 1.4;

pub struct SceneManager {
    kind: SceneKind,
    scene: Box<dyn Scene>,
    outgoing: Option<(Box<dyn Scene>, f32)>,
    standby: standby::Standby,
    /// 0 = music, 1 = standby.
    idle: f32,
    back: Canvas,
}

impl SceneManager {
    pub fn new(kind: SceneKind) -> Self {
        Self { kind, scene: build(kind), outgoing: None, standby: Default::default(), idle: 1.0, back: Canvas::default() }
    }

    pub fn kind(&self) -> SceneKind {
        self.kind
    }

    pub fn switch(&mut self, kind: SceneKind) {
        if kind != self.kind {
            self.kind = kind;
            let old = std::mem::replace(&mut self.scene, build(kind));
            self.outgoing = Some((old, 0.0));
        }
    }

    /// 0 while music plays, 1 in full standby, in between while fading.
    pub fn idle(&self) -> f32 {
        smoothstep(0.0, 1.0, self.idle)
    }

    /// Wake quickly, drift off slowly.
    pub fn tick(&mut self, dt: f32, active: bool) {
        self.idle = (self.idle + dt * if active { -1.0 / 0.35 } else { 1.0 / 1.8 }).clamp(0.0, 1.0);
    }

    pub fn render(&mut self, c: &mut Canvas, f: &FrameCtx, active: bool) {
        self.tick(f.dt, active);
        c.clear_dots();
        if self.idle >= 1.0 {
            self.standby.render(c, f);
            return;
        }
        self.scene.render(c, f);
        self.back.resize(c.cols, c.rows);
        if let Some((old, t)) = &mut self.outgoing {
            *t += f.dt / FADE_SECS;
            if *t < 1.0 {
                self.back.clear_dots();
                old.render(&mut self.back, f);
                c.crossfade(&self.back, 1.0 - smoothstep(0.0, 1.0, *t));
            } else {
                self.outgoing = None;
            }
        }
        if self.idle > 0.0 {
            self.back.clear_dots();
            self.standby.render(&mut self.back, f);
            c.crossfade(&self.back, smoothstep(0.0, 1.0, self.idle));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::demo::DemoAudio;

    #[test]
    fn every_scene_draws_finite_pixels_at_any_size() {
        for kind in SceneKind::ALL {
            let mut s = build(kind);
            let mut audio = DemoAudio::default();
            for (i, (w, h)) in [(100, 30), (1, 1), (0, 0), (7, 60), (240, 4)].into_iter().cycle().take(40).enumerate() {
                let mut c = Canvas::new(w, h);
                let a = audio.advance(i as f64 * 0.07);
                s.render(&mut c, &FrameCtx { t: i as f32 * 0.07, dt: 0.07, audio: &a, hit: a.impulse });
                assert!(c.px.iter().flatten().all(|v| v.is_finite() && *v >= 0.0), "{kind:?} at {w}x{h}");
            }
        }
    }

    #[test]
    fn standby_fades_in_and_wakes_fast() {
        let mut m = SceneManager::new(SceneKind::Edm);
        let mut c = Canvas::new(20, 8);
        let a = AudioFrame::default();
        let mut run = |m: &mut SceneManager, secs: f32, active| {
            for i in 0..(secs * 50.0) as i32 {
                m.render(&mut c, &FrameCtx { t: i as f32 * 0.02, dt: 0.02, audio: &a, hit: [0.0; 4] }, active);
            }
        };
        assert_eq!(m.idle(), 1.0);
        run(&mut m, 0.5, true);
        assert_eq!(m.idle(), 0.0);
        run(&mut m, 0.9, false);
        assert!(m.idle() > 0.2 && m.idle() < 0.8);
        run(&mut m, 1.5, false);
        assert_eq!(m.idle(), 1.0);
    }
}
