//! Standby: slow dark waves and a few drifting stars.

use super::{FrameCtx, Scene};
use crate::renderer::{Canvas, glow, hash2, hex, mix, scale, smoothstep};

#[derive(Default)]
pub struct Standby;

impl Scene for Standby {
    fn render(&mut self, c: &mut Canvas, f: &FrameCtx) {
        let (w, h) = c.size();
        let (fw, fh) = ((w as f32).max(1.0), (h as f32).max(1.0));
        let t = f.t;
        let breath = 0.75 + 0.25 * (t * 0.7).sin();
        let lines: Vec<[f32; 3]> = (0..w)
            .map(|x| {
                let u = x as f32 / fw;
                std::array::from_fn(|i| {
                    let k = i as f32;
                    0.62 + 0.10 * k + 0.05 * (u * (4.0 + 2.0 * k) + t * (0.22 + 0.06 * k) + k * 2.0).sin() + 0.02 * (u * 13.0 - t * 0.3).sin()
                })
            })
            .collect();
        c.shade(|x, y| {
            let v = (y as f32 + 0.5) / fh;
            let mut p = mix(hex(0x04060D), hex(0x0A1020), v);
            for (i, line) in lines[x].iter().enumerate() {
                let d = v - line;
                let body = smoothstep(0.0, 0.25, d) * 0.05 + (-(d * 34.0).powi(2)).exp() * 0.20;
                p = glow(p, [hex(0x3E6FA8), hex(0x5A5FB0), hex(0x2F8A94)][i], body * breath);
            }
            p
        });
        for i in 0..(w * h / 260).min(140) as i32 {
            let x = (hash2(i, 5) + t * 0.004 * (0.3 + hash2(i, 6))).fract() * fw;
            let tw = 0.5 + 0.5 * (t * (0.4 + hash2(i, 7)) + i as f32 * 1.7).sin();
            c.dot(x, hash2(i, 8) * fh * 0.6, scale(hex(0x9FB4D8), 0.10 + 0.35 * tw));
        }
    }
}
