//! Synthwave: a striped sun over an endless neon grid. Bass drives the grid.

use super::{FrameCtx, Scene};
use crate::{
    beat_detector::{HIGH, KICK, SUB},
    renderer::{Canvas, glow, gradient, hash2, hex, mix, scale, smoothstep},
};

#[derive(Default)]
pub struct Sunset {
    travel: f32,
    speed: f32,
    bands: f32,
    pulse: f32,
    /// Depth of the light bars that kicks send down the road.
    bars: Vec<(f32, f32)>,
}

const HORIZON: f32 = 0.56;

impl Scene for Sunset {
    fn render(&mut self, c: &mut Canvas, f: &FrameCtx) {
        let a = f.audio;
        let kick = a.impulse[SUB].max(a.impulse[KICK]);
        self.speed += (0.7 + 0.8 * a.swell + 3.2 * kick + 2.0 * a.drop - self.speed) * (1.0 - (-f.dt * 12.0).exp());
        self.travel += self.speed * f.dt;
        self.bands += f.dt * (0.10 + 0.5 * kick);
        self.pulse += (kick - self.pulse) * (1.0 - (-f.dt * 25.0).exp());
        if f.hit[SUB].max(f.hit[KICK]) > 0.55 && self.bars.last().is_none_or(|b| b.0 < 9.0) {
            self.bars.push((12.0, f.hit[SUB].max(f.hit[KICK])));
        }
        for b in &mut self.bars {
            b.0 -= f.dt * (4.0 + b.0 * 2.0);
        }
        self.bars.retain(|b| b.0 > 0.9);

        let (w, h) = c.size();
        let (fw, fh) = ((w as f32).max(1.0), (h as f32).max(2.0));
        // On a cell boundary, so the horizon stays a clean edge.
        let (cx, hy) = (fw * 0.5, (fh * HORIZON * 0.5).round() * 2.0);
        let (travel, bands, pulse) = (self.travel, self.bands, self.pulse);
        let bars = &self.bars;
        let radius = fh * (0.33 + 0.018 * pulse);
        let sun_y = hy - radius * 0.58;
        let sky = [hex(0x0B0524), hex(0x2A0B52), hex(0x7A1670), hex(0xE8436E), hex(0xFF9A5A)];
        let sun = [hex(0xFFE36B), hex(0xFFA04D), hex(0xFF4F7E), hex(0xF22BA6)];
        let (cyan, pink) = (hex(0x2BE8FF), hex(0xFF3FD0));

        // Two mountain ranges whose peaks breathe with the spectrum.
        let ridge: Vec<f32> = (0..w)
            .map(|x| {
                let off = ((x as f32 + 0.5 - cx) / fh).abs();
                let side = smoothstep(0.30, 0.95, off);
                let rough = hash_ridge(x as f32 / fh * 7.0) * 0.6 + hash_ridge(x as f32 / fh * 17.0 + 9.0) * 0.4;
                let sound = f.spectrum((off / (fw / fh * 0.5)).min(1.0));
                hy - fh * side * (0.05 + 0.13 * rough + 0.10 * sound * rough)
            })
            .collect();

        c.shade(|x, y| {
            let (px, py) = (x as f32 + 0.5, y as f32 + 0.5);
            if py < hy {
                let v = py / hy;
                let mut p = scale(gradient(&sky, v.powf(1.5)), 0.62 + 0.18 * a.swell);
                let (dx, dy) = (px - cx, py - sun_y);
                let d = (dx * dx + dy * dy).sqrt();
                p = glow(p, hex(0xFF5A8A), (-((d - radius).max(0.0) / (radius * 0.42))).exp() * (0.28 + 0.5 * pulse));
                if d < radius + 0.8 {
                    let k = (dy / radius + 1.0) * 0.5;
                    // Gaps slide down and widen toward the bottom of the sun.
                    let gap = smoothstep(0.36, 0.80, k) * 0.60;
                    let band = (k * 8.0 - bands * 2.0).rem_euclid(1.0);
                    let cut = if gap < 0.03 { 1.0 } else { smoothstep(gap - 0.10, gap + 0.10, band) };
                    let edge = smoothstep(radius + 0.8, radius - 0.8, d);
                    let face = scale(gradient(&sun, k), 1.0 + 0.45 * pulse);
                    p = mix(p, mix(scale(hex(0x4A0E5C), 0.9), face, cut), edge);
                }
                let r = ridge[x];
                if py > r {
                    let lit = 1.0 - smoothstep(0.0, 1.6, py - r);
                    p = glow(mix(hex(0x0E0426), hex(0x2B0A48), (py - r) / (hy - r + 1.0)), cyan, lit * (0.55 + 0.6 * pulse));
                }
                p
            } else {
                let depth = (fh - hy) / (py - hy + 0.35);
                let wx = (px - cx) / fh * depth * 2.3;
                let wz = depth * 1.35 + travel;
                // Outer lines run almost level, so count their vertical slope too.
                let slope = wx / (py - hy + 0.35);
                let lx = grid_line(wx, 0.028, (depth * 2.3 / fh).hypot(slope * 0.8));
                let lz = grid_line(wz, 0.040, depth * depth * 1.35 / (fh - hy));
                let line = (lx + lz).min(1.2);
                let tint = mix(pink, cyan, smoothstep(0.3, 1.5, (px - cx).abs() / fh));
                let mut p = mix(hex(0x0A0322), hex(0x3B0B52), smoothstep(1.0, 12.0, depth));
                p = glow(p, tint, line * (0.55 + 0.75 * pulse));
                for (z, k) in bars {
                    let d = (depth - z) / (0.06 + 0.07 * z);
                    p = glow(p, cyan, (-d * d).exp() * k * 0.55);
                }
                // Reflection of the sun, broken up by the road.
                let refl = (-((px - cx) / (radius * 0.9)).powi(2)).exp() * smoothstep(1.0, 8.0, depth);
                glow(p, hex(0xFF6A7A), refl * (0.30 + 0.4 * pulse))
            }
        });

        for i in 0..(w * h / 160).min(260) as i32 {
            let (u, v) = (hash2(i, 1), hash2(i, 2));
            let (x, y) = (u * fw, v * v * hy * 0.8);
            let d = ((x - cx).powi(2) + (y - sun_y).powi(2)).sqrt();
            if d > radius * 1.08 && (x as usize) < w && y < ridge[x as usize] - 1.0 {
                let tw = 0.35 + 0.35 * (f.t * (1.0 + 2.0 * hash2(i, 3)) + i as f32).sin() + 0.6 * a.impulse[HIGH] * hash2(i, 4);
                c.dot(x, y, scale(hex(0xE9E2FF), tw.max(0.05)));
            }
        }
    }
}

/// Brightness of a line at every whole `x`. `step` is how far `x` moves per
/// pixel: once lines get thinner than a pixel they fade to their average, which
/// keeps the far end of the grid from flickering.
fn grid_line(x: f32, width: f32, step: f32) -> f32 {
    let g = x - x.round();
    let w = width.max(step * 0.6);
    let sharp = (-(g / w).powi(2)).exp() * (width / w).powf(0.6);
    let average = (width * 1.77).min(1.0) + 0.12;
    sharp + (average - sharp) * smoothstep(0.25, 0.7, step)
}

/// Jagged 1-D noise with straight slopes, for mountains.
fn hash_ridge(x: f32) -> f32 {
    let i = x.floor();
    let (a, b) = (hash2(i as i32, 31), hash2(i as i32 + 1, 31));
    a + (b - a) * (x - i)
}
