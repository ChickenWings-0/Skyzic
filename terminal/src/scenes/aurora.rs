//! Lo-fi: drifting aurora curtains over still water, with light rain. Nothing
//! jumps here; swells only warm the glow.

use super::{FrameCtx, Rng, Scene};
use crate::renderer::{Canvas, fbm, glow, gradient, hex, mix, noise2, scale, smoothstep};

#[derive(Default)]
pub struct Aurora {
    rng: Rng,
    drift: f32,
    warmth: f32,
    /// x and y in 0..1, plus a depth where 1 is closest.
    drops: Vec<(f32, f32, f32)>,
}

const CURTAINS: [(f32, f32, u32, u32); 3] = [(0.30, 1.1, 0x2FA7A0, 0x2B6F9E), (0.42, 1.7, 0xF2A65A, 0xE58FA8), (0.55, 2.3, 0x8FB8DE, 0xB79AD9)];

impl Scene for Aurora {
    fn render(&mut self, c: &mut Canvas, f: &FrameCtx) {
        let a = f.audio;
        self.drift += f.dt * (0.10 + 0.10 * a.swell);
        let soft = 0.55 * a.swell + 0.25 * a.level[1] + 0.2 * a.impulse[1];
        self.warmth += (soft - self.warmth) * (1.0 - (-f.dt * 2.2).exp());

        let (w, h) = c.size();
        let (fw, fh) = ((w as f32).max(1.0), (h as f32).max(1.0));
        let (drift, warmth) = (self.drift, self.warmth);
        // On a cell boundary, so text and rain cells never straddle it.
        let shore = (fh * 0.40).round() * 2.0 / fh;
        let sky = [hex(0x060B1E), hex(0x0D1B33), hex(0x23263F), hex(0x4A3240)];

        // The curtains only depend on x for their shape, so work that out once.
        let columns: Vec<[(f32, f32); 3]> = (0..w)
            .map(|x| {
                let u = x as f32 / fh;
                std::array::from_fn(|i| {
                    let (base, freq, ..) = CURTAINS[i];
                    let s = i as f32 * 13.7;
                    let y = base + 0.26 * (fbm(u * freq * 0.55 + drift * (0.5 + 0.2 * i as f32) + s, drift * 0.35 + s, 3) - 0.5) * 2.0;
                    let rays = fbm(u * freq * 4.5 - drift * 0.9 + s, drift * 0.8, 2);
                    (y, 0.25 + 1.1 * rays * rays)
                })
            })
            .collect();

        c.shade(|x, y| {
            let v0 = (y as f32 + 0.5) / fh;
            // Below the shoreline, mirror the sky with a slow ripple.
            let water = v0 > shore;
            let wobble = if water { (noise2(x as f32 * 0.09, v0 * 60.0 - drift * 6.0) - 0.5) * 6.0 } else { 0.0 };
            let v = if water { shore - (v0 - shore) * 2.6 } else { v0 };
            let col = &columns[(x as f32 + wobble).clamp(0.0, fw - 1.0) as usize];

            let mut p = gradient(&sky, v / shore);
            for (i, (cy, rays)) in col.iter().enumerate() {
                let d = v - cy;
                // Sharp lower hem, long fade upward.
                let shape = if d > 0.0 { (-d * d * 900.0).exp() } else { (d * 6.5).exp() };
                let (_, _, hem, top) = CURTAINS[i];
                let color = mix(hex(hem), hex(top), smoothstep(0.0, 0.3, -d));
                p = glow(p, color, shape * rays * (0.35 + 0.75 * warmth));
            }
            let amber = (-((v - shore) * 9.0).abs()).exp();
            p = glow(p, hex(0xD98A4E), amber * (0.22 + 0.45 * warmth));
            if water { scale(p, 0.55 * (1.0 - (v0 - shore) * 1.6).max(0.2)) } else { p }
        });

        let want = (w * h / 90).min(420);
        while self.drops.len() < want {
            let d = (self.rng.next(), self.rng.next(), self.rng.range(0.25, 1.0));
            self.drops.push(d);
        }
        self.drops.truncate(want);
        for d in &mut self.drops {
            d.1 += f.dt * (0.35 + 0.55 * d.2);
            if d.1 > 0.72 + 0.28 * d.2 {
                // A tiny splash where it lands, then start again at the top.
                let (x, y) = (d.0 * fw, d.1 * fh);
                c.dot(x - 0.8, y, scale(hex(0xCFE4F2), 0.5));
                c.dot(x + 0.8, y, scale(hex(0xCFE4F2), 0.5));
                *d = (self.rng.next(), self.rng.range(-0.15, 0.0), self.rng.range(0.25, 1.0));
            }
            let (x, y) = (d.0 * fw, d.1 * fh);
            let color = scale(mix(hex(0x7FA6C4), hex(0xFFD9B0), warmth * 0.5), 0.25 + 0.4 * d.2);
            c.line((x, y), (x - 0.25, y - 1.2 - 2.4 * d.2), color);
        }
    }
}
