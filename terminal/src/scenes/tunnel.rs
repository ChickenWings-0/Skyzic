//! EDM: flight through a neon tunnel. Kicks push the speed and send rings of
//! light rushing at the viewer.

use super::{FrameCtx, Scene};
use crate::{
    beat_detector::{HIGH, KICK, SUB},
    renderer::{Canvas, Rgb, add, glow, gradient, hash2, hex, scale, smoothstep},
};
use std::f32::consts::TAU;

const SECTORS: f32 = 18.0;

#[derive(Default)]
pub struct Tunnel {
    travel: f32,
    speed: f32,
    twist: f32,
    hue: f32,
    /// Depth and strength of each ring; depth shrinks as it approaches.
    rings: Vec<(f32, f32)>,
}

impl Scene for Tunnel {
    fn render(&mut self, c: &mut Canvas, f: &FrameCtx) {
        let a = f.audio;
        let kick = a.impulse[SUB].max(a.impulse[KICK]);
        let target = 0.7 + 1.2 * a.swell + 5.0 * kick * kick + 4.0 * a.drop;
        self.speed += (target - self.speed) * (1.0 - (-f.dt * 14.0).exp());
        self.travel += self.speed * f.dt;
        self.twist += f.dt * (0.12 + 0.25 * a.impulse[KICK]);
        self.hue += f.dt * (0.05 + 0.1 * a.swell);
        if f.hit[SUB].max(f.hit[KICK]) > 0.5 && self.rings.last().is_none_or(|r| r.0 < 5.0) {
            self.rings.push((6.5, f.hit[SUB].max(f.hit[KICK])));
        }
        for r in &mut self.rings {
            r.0 -= f.dt * (2.0 + r.0 * 3.2);
        }
        self.rings.retain(|r| r.0 > 0.25);

        let (w, h) = c.size();
        let half = (h as f32 * 0.5).max(1.0);
        let cx = w as f32 * 0.5 + (f.t * 0.37).sin() * half * 0.35;
        let cy = half + (f.t * 0.29).cos() * half * 0.22;
        // Wide terminals stretch the tunnel a little to fill the corners.
        let sx = 1.0 / (half * (w as f32 / (2.0 * half)).clamp(1.0, 2.2).sqrt());
        let stops = [hex(0x00E5FF), hex(0x5B3BFF), hex(0xFF2BD6), hex(0x7A1BFF), hex(0x00E5FF)];
        let (travel, twist, hue) = (self.travel, self.twist, self.hue);
        let rings = &self.rings;
        let hats = a.impulse[HIGH];

        c.shade(|x, y| {
            let dx = (x as f32 + 0.5 - cx) * sx;
            let dy = (y as f32 + 0.5 - cy) / half;
            let r = (dx * dx + dy * dy).sqrt().max(1e-3);
            let ang = dy.atan2(dx) / TAU + 0.5;
            let z = 0.62 / r;
            let u = z * 1.6 + travel;
            let v = (ang + twist * 0.1 + z * 0.035) * SECTORS;
            let near = smoothstep(0.03, 0.5, r);

            let color = gradient(&stops, (u * 0.045 + hue + ang * 0.2 * (ang * TAU).sin().abs()).rem_euclid(1.0));
            // Distance to the nearest grid line, widened with depth so the far
            // end melts into a glow instead of flickering.
            let (fu, fv) = (u - u.floor(), v - v.floor());
            let du = fu.min(1.0 - fu) / (0.045 + 0.05 * z);
            let dv = fv.min(1.0 - fv) * r / 0.055;
            let line = (-du * du).exp() * 0.9 + (-dv * dv).exp() * 0.55;

            // Wall panels light up with their slice of the spectrum.
            let sector = v.floor().rem_euclid(SECTORS);
            let mirrored = (sector / SECTORS * 2.0 - 1.0).abs();
            let level = f.spectrum(mirrored * 0.85);
            let pick = hash2(u.floor() as i32, sector as i32);
            let panel = smoothstep(0.35, 1.0, level + pick * 0.45 - 0.2) * (0.35 + 0.65 * pick);
            let sparkle = if pick > 0.86 { hats * 0.8 } else { 0.0 };

            let mut p = scale(color, (line * (0.35 + 0.5 * level + 0.7 * kick) + panel * 0.26 + sparkle * 0.5) * near);
            for (depth, strength) in rings {
                let d = (z - depth) / (0.10 + depth * 0.10);
                p = glow(p, add(color, [0.35; 3]), (-d * d).exp() * strength * 1.3 * near.max(0.3));
            }
            let core = (-r * r * 26.0).exp();
            p = glow(p, [0.75, 0.85, 1.0] as Rgb, core * (0.25 + 1.0 * kick + a.drop));
            let edge = 1.0 - 0.35 * smoothstep(0.9, 2.2, r);
            add(scale(p, edge), scale(hex(0x05030F), 1.0))
        });
    }
}
