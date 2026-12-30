//! Hip-hop: a pulsing bass ring. 808 hits throw shockwaves and gold sparks.

use super::{FrameCtx, Rng, Scene};
use crate::{
    beat_detector::{KICK, MID, SUB},
    renderer::{Canvas, glow, gradient, hex, mix, scale, smoothstep},
};
use std::f32::consts::{PI, TAU};

struct Spark {
    pos: (f32, f32),
    vel: (f32, f32),
    life: f32,
    max: f32,
    tint: f32,
}

#[derive(Default)]
pub struct Radial {
    rng: Rng,
    spin: f32,
    flow: f32,
    size: f32,
    waves: Vec<(f32, f32)>,
    sparks: Vec<Spark>,
}

impl Scene for Radial {
    fn render(&mut self, c: &mut Canvas, f: &FrameCtx) {
        let a = f.audio;
        let boom = a.impulse[SUB];
        self.spin += f.dt * (0.08 + 0.5 * a.impulse[MID]);
        self.flow += f.dt * (0.5 + 1.0 * a.swell + 3.0 * boom);
        let target = 0.36 + 0.06 * a.level[SUB] + 0.13 * boom;
        self.size += (target - self.size) * (1.0 - (-f.dt * 22.0).exp());

        let hit = f.hit[SUB].max(f.hit[KICK] * 0.8);
        if hit > 0.45 && self.waves.last().is_none_or(|w| w.0 > 0.6) {
            self.waves.push((self.size, hit));
            let n = (40.0 + 90.0 * hit + 120.0 * a.drop) as usize;
            for _ in 0..n {
                let ang = self.rng.range(0.0, TAU);
                let v = self.rng.range(0.5, 2.1) * (0.6 + 0.6 * hit);
                let max = self.rng.range(0.5, 1.3);
                self.sparks.push(Spark {
                    pos: (ang.cos() * self.size, ang.sin() * self.size),
                    vel: (ang.cos() * v, ang.sin() * v),
                    life: max,
                    max,
                    tint: self.rng.next(),
                });
            }
        }
        for w in &mut self.waves {
            w.0 += f.dt * (1.3 + w.0 * 0.9);
            w.1 *= (-f.dt * 1.7).exp();
        }
        self.waves.retain(|w| w.0 < 4.0 && w.1 > 0.03);
        for s in &mut self.sparks {
            s.pos.0 += s.vel.0 * f.dt;
            s.pos.1 += s.vel.1 * f.dt;
            let drag = (-f.dt * 1.4).exp();
            s.vel = (s.vel.0 * drag, s.vel.1 * drag + f.dt * 0.25);
            s.life -= f.dt;
        }
        self.sparks.retain(|s| s.life > 0.0);
        let extra = self.sparks.len().saturating_sub(1200);
        self.sparks.drain(..extra);

        let (w, h) = c.size();
        let half = (h as f32 * 0.5).max(1.0);
        let (cx, cy) = (w as f32 * 0.5, half);
        let (gold, crimson, purple) = (hex(0xFFB72B), hex(0xE0123C), hex(0x5A17B8));
        let (size, spin, flow) = (self.size, self.spin, self.flow);
        let waves = &self.waves;

        c.shade(|x, y| {
            let dx = (x as f32 + 0.5 - cx) / half;
            let dy = (y as f32 + 0.5 - cy) / half;
            let r = (dx * dx + dy * dy).sqrt();
            let ang = dy.atan2(dx);
            // The spectrum, mirrored left and right, bass at the bottom.
            let fold = ((ang - PI / 2.0).rem_euclid(TAU) / PI - 1.0).abs();
            let bars = f.spectrum(1.0 - fold);
            let rim = size + 0.34 * bars * bars;

            // Deep background with slow rotating rays.
            let rays = 0.5 + 0.5 * ((ang + spin) * 9.0 + (r * 3.0 - flow * 0.4).sin() * 0.7).sin();
            let base = mix(hex(0x12041F), hex(0x2B0716), smoothstep(0.2, 1.6, r));
            let mut p = scale(base, 0.55 + 0.35 * rays + 0.5 * boom);
            p = glow(p, purple, 0.22 * rays * (-r * 0.9).exp() * (0.6 + a.swell));

            // Bass ripples travelling outward.
            let ripple = 0.5 + 0.5 * ((r - size) * 19.0 - flow * 4.0).sin();
            if r > rim {
                let k = ripple.powi(4) * (-(r - rim) * 1.9).exp();
                p = glow(p, mix(crimson, purple, smoothstep(0.3, 1.4, r)), k * (0.35 + 0.8 * a.level[SUB]));
            }
            // Spectrum petals between the core and the rim.
            if r < rim && r > size {
                let k = (r - size) / (rim - size).max(1e-3);
                p = glow(p, mix(gold, crimson, k), 0.85 - 0.45 * k);
            }
            if r < size {
                let k = r / size;
                let groove = 0.5 + 0.5 * (r * 70.0).sin();
                let disc = gradient(&[hex(0x3A0A2E), hex(0x1A0618), hex(0x5A1020)], k);
                p = scale(disc, 0.55 + 0.25 * groove + 0.9 * boom * (1.0 - k));
                p = glow(p, gold, (-(r / (size * 0.33)).powi(2)).exp() * (0.25 + 1.0 * boom));
            }
            let edge = (r - size) / (0.016 + 0.02 * boom);
            p = glow(p, gold, (-edge * edge).exp() * (0.8 + 0.9 * boom));
            for (radius, k) in waves {
                let d = (r - radius) / (0.035 + 0.05 * radius);
                p = glow(p, mix(gold, crimson, smoothstep(0.4, 1.8, *radius)), (-d * d).exp() * k * 1.1);
            }
            p
        });
        for s in &self.sparks {
            let k = s.life / s.max;
            let color = scale(mix(hex(0xFFE9A8), mix(gold, crimson, s.tint), 1.0 - k), 0.3 + 1.1 * k);
            let (x, y) = (cx + s.pos.0 * half, cy + s.pos.1 * half);
            c.dot(x, y, color);
            c.dot(x - s.vel.0 * 0.6, y - s.vel.1 * 0.6, scale(color, 0.7));
        }
    }
}
