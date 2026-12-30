//! Classical: Braille ribbons riding on overlapping ripples. Crescendos in the
//! mids and treble make them bloom.

use super::{FrameCtx, Scene};
use crate::{
    beat_detector::{HIGH, MID},
    renderer::{Canvas, glow, gradient, hex, mix, scale, smoothstep},
};

#[derive(Default)]
pub struct Ribbons {
    phase: f32,
    bloom: f32,
}

const RIBBONS: usize = 5;
const STRANDS: usize = 7;

impl Scene for Ribbons {
    fn render(&mut self, c: &mut Canvas, f: &FrameCtx) {
        let a = f.audio;
        let push = 0.45 * a.swell + 0.35 * a.level[MID] * a.swell + 0.35 * a.impulse[MID].max(a.impulse[HIGH] * 0.7);
        // Opens fast enough to follow a crescendo and closes slowly.
        let rate = if push > self.bloom { 4.0 } else { 1.1 };
        self.bloom += (push - self.bloom) * (1.0 - (-f.dt * rate).exp());
        self.phase += f.dt * (0.28 + 0.55 * self.bloom);

        let (w, h) = c.size();
        let (fw, fh) = ((w as f32).max(1.0), (h as f32).max(1.0));
        let (t, bloom) = (self.phase, self.bloom);
        let aspect = fw / fh;
        let sources = [
            (aspect * (0.5 + 0.34 * (t * 0.31).sin()), 0.35 + 0.25 * (t * 0.23).cos()),
            (aspect * (0.5 + 0.40 * (t * 0.19 + 2.0).cos()), 0.60 + 0.22 * (t * 0.29).sin()),
            (aspect * (0.5 + 0.28 * (t * 0.27 + 4.0).sin()), 0.50 + 0.35 * (t * 0.17 + 1.0).cos()),
        ];
        let deep = [hex(0x050812), hex(0x0D1A33), hex(0x274A70), hex(0x8FB9D8)];
        c.shade(|x, y| {
            let (u, v) = ((x as f32 + 0.5) / fh, (y as f32 + 0.5) / fh);
            let mut wave = 0.0;
            let mut near = 0.0f32;
            for (i, (sx, sy)) in sources.iter().enumerate() {
                let d = ((u - sx).powi(2) + (v - sy).powi(2)).sqrt();
                wave += (d * (26.0 + 4.0 * i as f32) - t * 4.0).sin() / (1.0 + 0.9 * d);
                near = near.max((-d * d * 7.0).exp());
            }
            let k = smoothstep(-0.9, 1.7, wave);
            let mut p = gradient(&deep, k * (0.55 + 0.50 * bloom));
            p = glow(p, hex(0xE8C473), near * k * (0.14 + 0.60 * bloom));
            let edge = smoothstep(0.0, 0.25, v) * smoothstep(1.0, 0.75, v);
            scale(p, 0.55 + 0.45 * edge)
        });

        let colors = [hex(0xFFF6E0), hex(0xA9DBFF), hex(0xF0CF7E), hex(0xD8EAFF), hex(0xFFE3B0)];
        let steps = (w * 2).max(2);
        for r in 0..RIBBONS {
            let harmonic = (r + 1) as f32;
            let energy = f.spectrum(0.12 + 0.16 * r as f32);
            let amp = fh * (0.10 + 0.11 * bloom + 0.09 * energy) / harmonic.sqrt();
            // Spread over the full height, so some always clear the lyrics.
            let spread = [0.0, -0.30, 0.30, -0.16, 0.17][r];
            let base = fh * (0.5 + spread + 0.06 * (t * 0.4 + harmonic * 1.9).sin());
            for s in 0..STRANDS {
                let off = s as f32 / (STRANDS - 1) as f32 * 2.0 - 1.0;
                let mut last = None;
                for i in 0..=steps {
                    let u = i as f32 / steps as f32;
                    let env = (u * std::f32::consts::PI).sin().powf(0.6);
                    let a1 = u * 5.0 * harmonic.sqrt() + t * (0.9 + 0.13 * harmonic) + harmonic * 2.1;
                    let y = a1.sin() + 0.35 * (u * 11.0 - t * 1.3 + harmonic).sin();
                    // The ribbon turns over as its width passes through zero.
                    let twist = (u * 4.0 + t * 0.7 + harmonic).cos();
                    let p = (u * fw, base + amp * y * env + off * twist * fh * (0.022 + 0.03 * bloom));
                    if let Some(q) = last {
                        let light = (0.45 + 0.45 * twist.abs() + 0.65 * bloom) * (0.45 + 0.55 * env);
                        c.line(q, p, scale(mix(colors[r], hex(0xFFFFFF), 0.25 * bloom), light));
                    }
                    last = Some(p);
                }
            }
        }
    }
}
