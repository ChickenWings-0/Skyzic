//! Rock: rising flames, lightning on the snare and a jagged live waveform.

use super::{FrameCtx, Rng, Scene};
use crate::{
    beat_detector::{HIGH, KICK, MID, SUB},
    renderer::{Canvas, Rgb, fbm, glow, gradient, hex, mix, scale, smoothstep},
};

struct Bolt {
    points: Vec<(f32, f32)>,
    life: f32,
}

#[derive(Default)]
pub struct Fire {
    rng: Rng,
    rise: f32,
    heat: f32,
    flash: f32,
    bolts: Vec<Bolt>,
    embers: Vec<(f32, f32, f32, f32)>,
    since_shake: f32,
}

impl Fire {
    fn strike(&mut self) {
        let mut x = self.rng.range(0.1, 0.9);
        let lean = self.rng.range(-0.02, 0.02);
        let mut points = vec![(x, 0.0)];
        let mut y = 0.0;
        while y < 0.85 {
            y += self.rng.range(0.03, 0.09);
            x += lean + self.rng.range(-0.035, 0.035);
            points.push((x, y));
        }
        self.bolts.push(Bolt { points, life: 1.0 });
    }
}

impl Scene for Fire {
    fn render(&mut self, c: &mut Canvas, f: &FrameCtx) {
        let a = f.audio;
        let kick = a.impulse[SUB].max(a.impulse[KICK]);
        let snare = f.hit[MID];
        self.rise += f.dt * (0.8 + 0.8 * a.swell + 2.2 * kick);
        let target = 0.26 + 0.24 * a.swell + 0.24 * kick + 0.25 * a.drop;
        self.heat += (target - self.heat) * (1.0 - (-f.dt * 12.0).exp());
        self.flash *= (-f.dt * 16.0).exp();
        self.since_shake += f.dt;
        if snare > 0.6 || (f.hit[HIGH] > 0.95 && snare > 0.0) {
            self.flash = self.flash.max(0.55 * snare);
            if self.bolts.len() < 3 {
                self.strike();
            }
            self.since_shake = 0.0;
        }
        self.bolts.retain_mut(|b| {
            b.life -= f.dt * 5.0;
            b.life > 0.0
        });

        let (w, h) = c.size();
        let (fw, fh) = ((w as f32).max(1.0), (h as f32).max(1.0));
        let ramp = [hex(0x07040A), hex(0x2A0508), hex(0x8E1406), hex(0xF04A0A), hex(0xFFB02A), hex(0xFFF3C8)];
        let (rise, heat, flash) = (self.rise, self.heat, self.flash);
        // Columns of flame follow the spectrum, tallest in the middle.
        let tall: Vec<f32> = (0..w)
            .map(|x| {
                let m = ((x as f32 + 0.5) / fw * 2.0 - 1.0).abs();
                0.75 + 0.75 * f.spectrum(m * 0.8)
            })
            .collect();

        c.shade(|x, y| {
            let up = 1.0 - (y as f32 + 0.5) / fh;
            let (u, v) = (x as f32 / fh * 3.2, up * 2.4);
            let warp = fbm(u * 0.9 + 4.0, v * 0.8 - rise * 0.8, 2) - 0.5;
            let n = fbm(u + warp * 1.6, v - rise * 1.7, 4);
            let height = heat * tall[x];
            let fuel = 1.0 - up / (height * 1.55 + 0.05);
            let k = (n * 1.25 + fuel.max(-1.5) * 0.55 - 0.40).clamp(0.0, 1.0);
            let mut p = gradient(&ramp, k * smoothstep(-0.35, 0.35, fuel + n * 0.5));
            // Smoke lit from below, so the top is never plain black.
            p = glow(p, hex(0x3A1210), 0.5 * n * (1.0 - up * 0.6));
            glow(p, [1.0, 0.93, 0.85], flash * (0.25 + 0.5 * up))
        });

        for b in &self.bolts {
            let color: Rgb = scale(mix(hex(0xFF9A3C), hex(0xF4F7FF), b.life), 0.5 + 1.2 * b.life);
            for p in b.points.windows(2) {
                let (p0, p1) = ((p[0].0 * fw, p[0].1 * fh), (p[1].0 * fw, p[1].1 * fh));
                c.line(p0, p1, color);
                let n = (p1.1 - p0.1).abs().max((p1.0 - p0.0).abs()).ceil().max(1.0);
                for i in 0..n as usize {
                    let t = i as f32 / n;
                    let (x, y) = (p0.0 + (p1.0 - p0.0) * t, p0.1 + (p1.1 - p0.1) * t);
                    for (dx, k) in [(-1, 0.35), (0, 0.9), (1, 0.35)] {
                        c.add_px(x as i32 + dx, y as i32, scale(color, k * b.life));
                    }
                }
            }
        }

        // Waveform: few points joined by straight lines keeps it spiky.
        let n = (w / 3).clamp(8, 160);
        let amp = fh * (0.05 + 0.13 * a.swell + 0.12 * a.impulse[MID]);
        let hot = mix(hex(0xFF7A1F), hex(0xFFF1D0), a.impulse[MID]);
        for (sign, k) in [(1.0, 1.0), (-1.0, 0.45)] {
            let mut last = None;
            for i in 0..=n {
                let s = a.wave[(i * (a.wave.len() - 1)) / n];
                let kink = if i % 2 == 0 { 1.25 } else { 0.75 };
                let p = (i as f32 / n as f32 * fw, fh * 0.5 + sign * s * kink * amp * 2.0);
                if let Some(q) = last {
                    c.line(q, p, scale(hot, k));
                }
                last = Some(p);
            }
        }

        let sparks = if f.hit[KICK] > 0.4 || f.hit[SUB] > 0.4 { 26 } else { usize::from(self.rng.next() < 0.5) };
        for _ in 0..sparks {
            let e = (self.rng.next(), 1.0, self.rng.range(-0.05, 0.05), self.rng.range(0.25, 0.8));
            self.embers.push(e);
        }
        for e in &mut self.embers {
            e.1 -= f.dt * e.3 * (1.0 + kick);
            e.0 += f.dt * (e.2 + 0.05 * (f.t * 3.0 + e.3 * 40.0).sin());
            c.dot(e.0 * fw, e.1 * fh, scale(mix(hex(0xFF5A14), hex(0xFFD27A), e.1), 0.4 + 0.8 * e.1));
        }
        self.embers.retain(|e| e.1 > 0.05);
        let extra = self.embers.len().saturating_sub(300);
        self.embers.drain(..extra);

        if self.since_shake < 0.09 {
            let k = 1.0 + 1.5 * a.drop;
            let (dx, dy) = (self.rng.range(-1.6, 1.6) * k, self.rng.range(-1.2, 1.2) * k);
            c.shake(dx.round() as i32, dy.round() as i32);
        }
    }
}
