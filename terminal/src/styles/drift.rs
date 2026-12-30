//! Style 6, "Drift": lo-fi, jazz, R&B, soul and ambient. One quiet neighbourhood
//! through an evening, drawn by hand, and someone with headphones on their way
//! through it. The camera only floats; lyrics are written with a pen.

use super::{
    actor::{self, Body, Hat, Lit, Wear},
    couple::{Eye, P, add, smooth, turn},
    film::{Door, Film, Hero, Layer, Look, Moment, Set, Spot, clearer, ground},
    groove::{Groove, Tempo},
    lettering::Put,
    paint::{Paint, light},
    props::{around, bulbs, cone, enter, face, hang, lean, pick, shadow, shot, stars, steam, thread, tones, town},
};
use crate::renderer::{Rgb, gradient, hash2, hex, mix, noise2, scale, smoothstep};
use std::f32::consts::{PI, TAU};

const INK: Rgb = hex(0x1B2238);
const NIGHT: Rgb = hex(0x0E1222);
const SAGE: Rgb = hex(0x7F9A82);
const ROSE: Rgb = hex(0xC98A8E);
const CREAM: Rgb = hex(0xFFF3DC);
const WOOD: Rgb = hex(0x7A4E3A);
const BLUE: Rgb = hex(0x4A628A);
const DARKWOOD: Rgb = hex(0x4A3230);

/// Lamp light, haze, the top and the foot of the sky, and the shade in rooms.
const MOODS: [[Rgb; 5]; 3] = [
    // Rain at dusk, a rosy evening, late at night.
    [hex(0xF5B971), hex(0x6A7AA0), hex(0x1E2A4A), hex(0x5A6488), hex(0x2C3450)],
    [hex(0xFFB07A), hex(0xC88A9A), hex(0x3A3462), hex(0xE09A88), hex(0x44304A)],
    [hex(0xFFC86A), hex(0x3E6A78), hex(0x101A34), hex(0x2E5068), hex(0x24303E)],
];

const DESK: usize = 0;
const LAUNDRY: usize = 1;
const TRAM: usize = 2;
const SHOP: usize = 3;
const RECORD: usize = 4;
const CLUB: usize = 5;
const GARDEN: usize = 6;
const CAR: usize = 7;
const VIADUCT: usize = 8;
const SEAT: usize = 9;
const BOOKS: usize = 10;

/// The map of the neighbourhood: roofs, street, and what lies below it.
const QUARTER: [Spot; 12] = [
    Spot { name: "window", at: (0, 1), shots: &[shot(0.0, 0.50, 1.0), shot(0.12, 0.52, 1.14), shot(-0.12, 0.48, 1.05)], doors: &[] },
    Spot { name: "laundry", at: (1, 1), shots: &[shot(0.0, 0.50, 1.0), shot(0.14, 0.54, 1.16), shot(-0.14, 0.50, 1.08)], doors: &[Door { to: RECORD, at: (0.36, 0.690), size: (0.098, 0.098), round: true }] },
    Spot { name: "tram stop", at: (2, 1), shots: &[shot(0.0, 0.50, 1.0), shot(0.12, 0.52, 1.14), shot(-0.12, 0.46, 1.06)], doors: &[] },
    Spot { name: "record shop", at: (3, 1), shots: &[shot(0.0, 0.50, 1.0), shot(-0.10, 0.52, 1.14), shot(0.12, 0.48, 1.06)], doors: &[] },
    Spot { name: "record", at: (2, 2), shots: &[shot(0.0, 0.50, 1.0), shot(0.12, 0.50, 1.18), shot(-0.10, 0.54, 1.06)], doors: &[Door { to: CLUB, at: (0.36, 0.500), size: (0.108, 0.108), round: true }] },
    Spot { name: "club", at: (3, 2), shots: &[shot(0.0, 0.50, 1.0), shot(0.08, 0.50, 1.16), shot(-0.10, 0.48, 1.06)], doors: &[] },
    Spot { name: "garden", at: (2, 0), shots: &[shot(0.0, 0.50, 1.0), shot(-0.10, 0.52, 1.14), shot(0.12, 0.46, 1.06)], doors: &[] },
    Spot { name: "car", at: (5, 1), shots: &[shot(0.0, 0.50, 1.0), shot(0.08, 0.46, 1.12), shot(-0.10, 0.50, 1.05)], doors: &[] },
    Spot { name: "viaduct", at: (6, 1), shots: &[shot(0.0, 0.50, 1.0), shot(0.14, 0.46, 1.12), shot(-0.12, 0.52, 1.05)], doors: &[] },
    Spot { name: "train", at: (7, 1), shots: &[shot(0.0, 0.50, 1.0), shot(0.12, 0.52, 1.14), shot(-0.10, 0.48, 1.05)], doors: &[Door { to: VIADUCT, at: (-0.27, 0.335), size: (0.46, 0.215), round: false }] },
    Spot { name: "books", at: (4, 1), shots: &[shot(0.0, 0.50, 1.0), shot(0.10, 0.52, 1.16), shot(-0.12, 0.48, 1.06)], doors: &[] },
    Spot { name: "river", at: (1, 2), shots: &[shot(0.0, 0.50, 1.0), shot(0.10, 0.50, 1.14), shot(-0.12, 0.54, 1.06)], doors: &[] },
];

/// What the figure holds.
const SAX: usize = 1;
const UMBRELLA: usize = 2;
const BOOK: usize = 3;
const CUP: usize = 4;

pub struct Drift {
    seed: i32,
    mood: [f32; 3],
    c: [Rgb; 5],
}

/// The glow of a lamp follows the bass, slowly.
fn warmth(m: &Moment) -> f32 {
    0.62 + 0.38 * m.g.bass
}

/// Rain on a pane: streaks that follow the treble.
fn wet(p: &mut Paint, a: P, b: P, m: &Moment, n: i32) {
    let k = 0.30 + 0.70 * m.g.air;
    for i in 0..n {
        let r = |k| hash2(i, k + 300);
        let u = (m.t * (0.10 + 0.16 * r(1)) + r(2)).fract();
        let x = a.0 + (b.0 - a.0) * r(3) + 0.004 * (u * 30.0 + r(4) * 9.0).sin();
        let y = a.1 + (b.1 - a.1) * u;
        p.limb((x, (y - (0.03 + 0.06 * r(5)) * k).max(a.1)), (x, y), 0.0006, 0.0028, hex(0xC8D8F0), 0.34 * k);
        p.disc((x, y), 0.0042, CREAM, 0.45 * k);
    }
}

/// Rain in the street.
fn rain(p: &mut Paint, m: &Moment, k: f32) {
    let (a, b) = p.eye.span();
    for i in 0..110 {
        let r = |k| hash2(i, k + 500);
        let u = (m.t * (0.9 + 0.5 * r(1)) + r(2)).fract();
        let (x, y) = (a + (b - a) * r(3) - 0.05 * u, -0.1 + 1.2 * u);
        p.line((x, y), (x - 0.006, y + 0.045), 0.002, hex(0xB8C8E4), (0.10 + 0.22 * m.g.air) * k);
    }
}

fn cat(p: &mut Paint, at: P, s: f32, m: &Moment, c: Rgb, lamp: Rgb) {
    let q = |x: f32, y: f32| (at.0 + x * s, at.1 + y * s);
    let wag = 0.16 * (m.t * 0.9).sin() + 0.05 * (m.g.beat * PI).sin();
    let tail = smooth(&[q(0.26, -0.04), q(0.50, 0.0), q(0.62 + wag * 0.4, 0.16), q(0.60 + wag, 0.36), q(0.52 + wag, 0.36), q(0.52 + wag * 0.4, 0.18), q(0.42, 0.08), q(0.24, 0.06)]);
    p.poly(&tail, c, 1.0);
    let breath = 0.012 * (m.t * 1.4).sin();
    p.blob(&[q(-0.26 - breath, 0.02), q(-0.27 - breath, -0.25), q(-0.13, -0.52), q(0.12, -0.52), q(0.28 + breath, -0.22), q(0.30 + breath, 0.02), q(0.0, 0.045)], c, 1.0);
    p.disc(q(0.0, -0.62), 0.185 * s, c, 1.0);
    let flick = 0.05 * smoothstep(0.93, 1.0, (m.t * 0.37).sin());
    for d in [-1.0, 1.0] {
        p.poly(&[q(d * 0.17, -0.62), q(d * (0.165 + flick), -0.90 + flick), q(d * 0.03, -0.77)], c, 1.0);
    }
    p.line(q(0.27, -0.22), q(0.13, -0.50), 0.018 * s, lamp, 0.45);
}

fn mug(p: &mut Paint, at: P, s: f32, c: Rgb) {
    let q = |x: f32, y: f32| (at.0 + x * s, at.1 + y * s);
    p.ring(q(0.56, -0.42), 0.25 * s, 0.10 * s, scale(c, 0.8), 1.0);
    p.slab(q(-0.5, -0.92), q(0.5, 0.0), 0.12 * s, 1.0, |x, _| mix(c, scale(c, 0.55), ((x - at.0) / s + 0.5) * 0.9));
    p.oval(q(0.0, -0.92), (0.5 * s, 0.13 * s), 0.0, 1.0, |u, v| if u.hypot(v) > 0.82 { mix(c, CREAM, 0.4) } else { hex(0x4A2A20) });
}

/// A plant with leaves on long stems in a pot.
fn plant(p: &mut Paint, m: &Moment, at: P, s: f32, k: i32) {
    let pot = pick(&[hex(0xB0604A), hex(0x8A9AA8), hex(0xC89A6A)], k);
    for i in 0..9 {
        let a = -PI * (0.12 + 0.76 * i as f32 / 8.0) + 0.03 * (m.t * 0.8 + i as f32).sin();
        let l = (0.12 + 0.07 * hash2(i, 6 + k)) * s;
        let q = (at.0 + a.cos() * l, at.1 - 0.08 * s + a.sin() * l);
        p.line((at.0, at.1 - 0.07 * s), q, 0.005, hex(0x3A5A48), 1.0);
        p.oval(q, (0.034 * s, 0.014 * s), a, 1.0, |u, _| mix(SAGE, hex(0x4A6E58), u * 0.5 + 0.5));
    }
    p.poly(&[(at.0 - 0.050 * s, at.1 - 0.10 * s), (at.0 + 0.050 * s, at.1 - 0.10 * s), (at.0 + 0.036 * s, at.1), (at.0 - 0.036 * s, at.1)], pot, 1.0);
}

fn stranger(k: i32) -> Wear {
    Wear {
        skin: pick(&[hex(0xB07A5E), hex(0x7A4E3A), hex(0xE0B090), hex(0x946248)], k),
        top: pick(&[SAGE, BLUE, hex(0xB86A5E), hex(0xC8A070), hex(0x5A5470)], k),
        legs: pick(&[hex(0x34405E), hex(0x4A3E42)], k),
        hair: pick(&[hex(0x1E1A28), hex(0x5A3828), hex(0x8A6A50)], k / 2),
        shoe: hex(0x2A2430),
        trim: hex(0xD8C0A0),
        loose: 1.12,
        hat: pick(&[Hat::None, Hat::Beanie, Hat::Long, Hat::Bun], k),
        coat: if k % 2 == 0 { (0.16, 0.02) } else { (0.0, 0.0) },
    }
}

impl Drift {
    pub fn new() -> Self {
        Self { seed: 0, mood: [1.0, 0.0, 0.0], c: MOODS[0] }
    }

    fn lit(&self, side: f32, k: f32) -> Lit {
        Lit { edge: INK, rim: ((side, -0.6), self.c[0], k), veil: (self.c[4], 0.16) }
    }

    fn sky(&self, p: &mut Paint, line: f32) {
        let s = [self.c[2], mix(self.c[2], self.c[3], 0.35), self.c[3], mix(self.c[3], self.c[0], 0.35)];
        let haze = self.c[1];
        p.wash(|x, y, _| mix(gradient(&s, (y / line).clamp(0.0, 1.0)), haze, 0.30 * smoothstep(0.55, 0.75, noise2(x * 1.6, y * 7.0))));
    }

    /// A wall in the shade of the room, lighter round a lamp.
    fn wall(&self, p: &mut Paint, m: &Moment, c: Rgb, lamp: P) {
        let (shade, warm, k) = (self.c[4], self.c[0], warmth(m));
        p.wash(|x, y, _| {
            let d = (x - lamp.0).hypot((y - lamp.1) * 1.1);
            light(scale(mix(shade, c, 0.45), 0.92 + 0.12 * noise2(x * 4.0, y * 4.0)), warm, 0.34 * k * (1.0 - d * 0.85).max(0.0).powi(2))
        });
    }

    fn boards(&self, p: &mut Paint, line: f32, c: Rgb) {
        p.land(|_| line, |x, y, d| scale(mix(c, scale(c, 0.45), (d * 3.8).min(1.0)), 0.90 + 0.22 * noise2(x * 3.0, y * 70.0)));
    }

    fn lamp(&self, p: &mut Paint, at: P, r: f32, m: &Moment) {
        let c = self.c[0];
        p.poly(&[(at.0 - r * 0.45, at.1 - r), (at.0 + r * 0.45, at.1 - r), (at.0 + r, at.1 + r * 0.35), (at.0 - r, at.1 + r * 0.35)], mix(c, CREAM, 0.40 * warmth(m)), 1.0);
        p.line((at.0 - r, at.1 + r * 0.35), (at.0 + r, at.1 + r * 0.35), r * 0.10, scale(c, 0.7), 1.0);
    }

    /// Lights out of focus.
    #[allow(clippy::too_many_arguments)]
    fn bokeh(&self, p: &mut Paint, m: &Moment, a: P, b: P, n: i32, r0: f32, k: f32) {
        for i in 0..n {
            let r = |k| hash2(i + 11, k);
            let at = (a.0 + (b.0 - a.0) * r(1), a.1 + (b.1 - a.1) * r(2));
            p.disc(at, r0 * (0.7 + 0.7 * r(3)), pick(&[self.c[0], ROSE, hex(0x8AB0D0), self.c[0]], i), k * (0.35 + 0.65 * m.g.bars[(r(4) * 50.0) as usize]));
        }
    }

    // ---- the scenes

    fn window(&self, l: Layer, p: &mut Paint, m: &Moment) {
        let (y0, y1, floor) = (0.06, 0.665, 0.83);
        match l {
            Layer::Sky => self.sky(p, 0.8),
            Layer::Far => {
                town(p, m, 0.74, 0.40, 0.17, mix(self.c[4], self.c[1], 0.30), self.c[0], 0.65);
                self.bokeh(p, m, (-1.2, 0.36), (0.9, 0.64), 14, 0.026, 0.30);
            }
            Layer::Base => {
                wet(p, (-0.95, y0), (0.95, y1), m, 56);
                let (shade, warm, k) = (self.c[4], self.c[0], warmth(m));
                p.wash(|x, y, c| {
                    let pane = x > -0.92 && x < 0.92 && y > y0 && y < y1;
                    let bar = ((x + 0.30).abs() < 0.010 || (x - 0.34).abs() < 0.010) || y < y0 + 0.012;
                    if pane && !bar { return c }
                    if pane || (x > -0.95 && x < 0.95 && y > y0 - 0.03 && y < y1) { return DARKWOOD }
                    light(scale(shade, 0.9 + 0.1 * (x * 22.0).sin().signum()), warm, 0.22 * k * (1.0 - (x + 0.8).hypot(y - 0.6) * 0.8).max(0.0))
                });
                self.boards(p, floor, WOOD);
            }
            Layer::Things => {
                // The bench under the window.
                p.slab((-0.36, y1), (1.02, y1 + 0.030), 0.008, 1.0, |_, _| hex(0x9A6A50));
                p.bar((-0.33, y1 + 0.030), (0.99, floor + 0.01), hex(0x5A3C34), 1.0);
                for (i, x) in [0.02f32, 0.78].into_iter().enumerate() {
                    p.slab((x - 0.09, y1 - 0.065), (x + 0.09, y1 + 0.006), 0.03, 1.0, |_, y| mix(pick(&[ROSE, SAGE], i as i32), INK, (y - y1 + 0.065) * 4.0));
                }
                cat(p, (0.20, y1 + 0.004), 0.20, m, hex(0x20243A), self.c[0]);
                // A small desk with the lamp.
                let x = -0.72;
                p.slab((x - 0.26, 0.700), (x + 0.24, 0.725), 0.006, 1.0, |_, _| hex(0x9A6A50));
                for d in [-0.23, 0.21] {
                    p.bar((x + d - 0.010, 0.725), (x + d + 0.010, 0.930), hex(0x5A3C34), 1.0);
                }
                for i in 0..4 {
                    let (k, off) = (i as f32, 0.014 * hash2(i, 2));
                    p.slab((x + 0.04 + off, 0.672 - 0.026 * k), (x + 0.20 + off, 0.698 - 0.026 * k), 0.003, 1.0, |_, _| scale(pick(&[ROSE, SAGE, BLUE, hex(0xD0A070)], i), 0.9));
                }
                mug(p, (x - 0.07, 0.700), 0.062, SAGE);
                p.limb((x - 0.20, 0.698), (x - 0.13, 0.56), 0.007, 0.007, INK, 1.0);
                p.limb((x - 0.13, 0.56), (x - 0.17, 0.47), 0.007, 0.007, INK, 1.0);
                self.lamp(p, (x - 0.17, 0.485), 0.058, m);
            }
            Layer::Glaze => {
                p.glow((-0.89, 0.50), 0.55, self.c[0], 0.30 * warmth(m));
                steam(p, (-0.79, 0.64), m, 0.16, CREAM, 0.20);
            }
        }
    }

    fn laundry(&self, l: Layer, p: &mut Paint, m: &Moment) {
        let floor = 0.86;
        match l {
            Layer::Sky => self.sky(p, 0.8),
            Layer::Far => {
                town(p, m, 0.70, 0.42, 0.15, mix(self.c[4], self.c[1], 0.25), self.c[0], 0.7);
                self.bokeh(p, m, (-1.4, 0.35), (0.2, 0.60), 9, 0.030, 0.30);
            }
            Layer::Base => {
                let (shade, k) = (self.c[4], warmth(m));
                p.wash(|x, y, c| {
                    if (-1.10..-0.14).contains(&x) && (0.12..0.60).contains(&y) {
                        let bar = (x + 0.62).abs() < 0.008;
                        return if bar { hex(0x8AA0A8) } else { c };
                    }
                    let tile = (x * 16.0).rem_euclid(1.0) < 0.07 || (y * 16.0).rem_euclid(1.0) < 0.07;
                    let c = if y > 0.44 { mix(hex(0x7AA8A0), shade, 0.35) } else { mix(hex(0xC8C8B8), shade, 0.40) };
                    light(scale(c, if tile { 0.62 } else { 0.74 }), CREAM, 0.10 * k * (1.0 - y))
                });
                wet(p, (-1.10, 0.12), (-0.14, 0.60), m, 26);
                p.land(|_| floor, |x, _, d| {
                    let z = 0.22 / (d + 0.05);
                    let on = ((x * z * 3.0).floor() as i32 + (z * 5.0).floor() as i32) % 2 == 0;
                    scale(if on { hex(0xA8A898) } else { hex(0x6A7A80) }, 0.75 - d)
                });
            }
            Layer::Things => {
                for i in 0..4 {
                    let x = 0.36 + 0.29 * i as f32;
                    let (a, b) = ((x - 0.135, 0.515), (x + 0.135, floor + 0.01));
                    p.slab(a, b, 0.014, 1.0, |_, y| mix(hex(0xE4E4DC), hex(0x9AA4A8), (y - 0.515) * 2.6));
                    p.slab((x - 0.115, 0.530), (x + 0.115, 0.565), 0.006, 1.0, |_, _| hex(0x5A6A78));
                    for k in 0..4 {
                        let on = m.g.bars[(i * 12 + k * 4) as usize] > 0.45;
                        p.disc((x - 0.09 + 0.030 * k as f32, 0.548), 0.007, if on { self.c[0] } else { hex(0x3A4654) }, 1.0);
                    }
                    p.disc((x + 0.085, 0.548), 0.012, CREAM, 1.0);
                    let c = (x, 0.690);
                    p.disc(c, 0.108, hex(0x8A98A0), 1.0);
                    p.disc(c, 0.094, hex(0x2A3A4E), 1.0);
                    // The wash goes round on the beat.
                    let spin = m.g.beat * (0.55 + 0.15 * (i % 2) as f32) + i as f32;
                    for k in 0..6 {
                        let r = |n| hash2(i * 9 + k, n);
                        let a = spin + k as f32 * 1.05 + 0.4 * (spin * 1.3 + r(1) * 6.0).sin();
                        let far = 0.030 + 0.032 * r(2);
                        let q = |a: f32, f: f32| (c.0 + a.cos() * f, c.1 + a.sin() * f);
                        p.limb(q(a, far), q(a + 0.8, far * 1.1), 0.026, 0.016, pick(&[ROSE, CREAM, SAGE, BLUE, hex(0xD8A860), hex(0xB86A5E)], k + i), 1.0);
                    }
                    p.oval((c.0, c.1 + 0.055), (0.075, 0.032), 0.0, 0.30, |_, _| hex(0xA8D0E0));
                    p.path(&[(c.0 - 0.055, c.1 - 0.035), (c.0 - 0.030, c.1 - 0.062), (c.0 + 0.005, c.1 - 0.072)], 0.010, CREAM, 0.55);
                }
                // A basket on top, and folded towels.
                let (x, y) = (0.98, 0.515);
                p.poly(&[(x - 0.10, y - 0.085), (x + 0.10, y - 0.085), (x + 0.085, y), (x - 0.085, y)], hex(0xC8A070), 1.0);
                p.blob(&[(x - 0.09, y - 0.08), (x - 0.05, y - 0.13), (x + 0.03, y - 0.12), (x + 0.09, y - 0.08)], CREAM, 1.0);
                p.bar((-0.96, 0.725), (-0.24, 0.750), hex(0xB07A50), 1.0);
                for d in [-0.90, -0.30] {
                    p.bar((d - 0.010, 0.75), (d + 0.010, 0.90), hex(0x5A6A78), 1.0);
                }
            }
            Layer::Glaze => {
                p.beam((-0.05, 0.045), (1.2, 0.045), 0.012, 0.09, CREAM, 0.50);
                p.patch((-0.4, 0.05), (1.7, 0.6), |_, y, c| light(c, CREAM, 0.10 * (1.0 - (y - 0.05) / 0.55)));
            }
        }
    }

    fn tram(&self, l: Layer, p: &mut Paint, m: &Moment) {
        let line = 0.78;
        match l {
            Layer::Sky => self.sky(p, 0.9),
            Layer::Far => {
                town(p, m, line, 0.46, 0.21, mix(self.c[4], self.c[1], 0.22), self.c[0], 0.6);
                self.bokeh(p, m, (-1.6, 0.48), (1.6, 0.70), 16, 0.026, 0.26);
            }
            Layer::Base => {
                for y in [0.20, 0.215] {
                    p.line((-4.0, y), (4.0, y), 0.002, INK, 0.8);
                }
                p.mirror(line, m.t, 0.45, |_, d, crest, c| light(mix(hex(0x1C2234), c, 0.50 * (1.0 - d * 1.5).max(0.1)), CREAM, crest * 0.06));
                for y in [0.835, 0.875] {
                    p.line((-4.0, y), (4.0, y), 0.006, hex(0x9AA0B0), 0.6);
                }
            }
            Layer::Things => {
                // The tram waits with lit windows, in time with the song.
                let x = -0.50 - 1.2 * (1.0 - enter(m, 0.0));
                p.line((x - 0.40, 0.205), (x - 0.34, 0.475), 0.008, hex(0x2A3048), 1.0);
                for car in 0..2 {
                    let a = x - 0.84 - car as f32 * 0.86;
                    p.slab((a, 0.475), (a + 0.84, 0.795), 0.03, 1.0, |_, y| if y < 0.505 { hex(0xE0D0B0) } else if y > 0.700 { hex(0x8A3A3E) } else { hex(0xB85A50) });
                    for i in 0..5 {
                        let q = a + 0.035 + 0.160 * i as f32;
                        let v = m.g.bars[(car * 5 + i) as usize * 5];
                        p.slab((q, 0.530), (q + 0.130, 0.675), 0.008, 1.0, |_, _| mix(scale(self.c[0], 0.78), CREAM, 0.55 * v));
                        if hash2(i, car + 3) > 0.45 {
                            p.disc((q + 0.06, 0.620), 0.022, INK, 0.75);
                            p.limb((q + 0.06, 0.665), (q + 0.06, 0.670), 0.030, 0.030, INK, 0.75);
                        }
                    }
                    for i in [0.16, 0.68] {
                        p.disc((a + i, 0.800), 0.036, INK, 1.0);
                    }
                }
                p.disc((x - 0.022, 0.735), 0.016, CREAM, 1.0);
                // The shelter with its lit poster.
                let (a, b, top) = (0.24, 0.98, 0.335);
                p.poly(&[(a - 0.06, top), (b + 0.06, top - 0.03), (b + 0.06, top - 0.005), (a - 0.06, top + 0.028)], hex(0x2A3048), 1.0);
                for x in [a, b] {
                    p.bar((x - 0.008, top), (x + 0.008, 0.90), hex(0x2A3048), 1.0);
                }
                p.slab((0.72, 0.42), (0.95, 0.80), 0.010, 1.0, |x, y| {
                    let d = (x - 0.835).hypot(y - 0.56);
                    if d < 0.055 { ROSE } else if y > 0.66 && y < 0.68 || y > 0.70 && y < 0.715 { INK } else { mix(CREAM, self.c[0], (y - 0.42) * 1.5) }
                });
                p.bar((0.30, 0.755), (0.66, 0.775), hex(0xA87A58), 1.0);
                for x in [0.34, 0.62] {
                    p.bar((x - 0.006, 0.775), (x + 0.006, 0.900), hex(0x2A3048), 1.0);
                }
                // The sign, and a lamp on the corner.
                p.bar((-0.846, 0.23), (-0.834, 0.90), hex(0x2A3048), 1.0);
                p.disc((-0.84, 0.24), 0.052, hex(0x2A3048), 1.0);
                p.disc((-0.84, 0.24), 0.043, CREAM, 1.0);
                p.slab((-0.862, 0.218), (-0.818, 0.258), 0.008, 1.0, |_, _| hex(0xB85A50));
            }
            Layer::Glaze => {
                p.glow((0.835, 0.58), 0.34, self.c[0], 0.22 * warmth(m));
                rain(p, m, 1.0);
            }
        }
    }

    fn shop(&self, l: Layer, p: &mut Paint, m: &Moment) {
        let floor = 0.88;
        match l {
            Layer::Sky | Layer::Far => {}
            Layer::Base => {
                self.wall(p, m, hex(0x8A7A5A), (-0.42, 0.20));
                for y in [0.355, 0.0] {
                    p.bar((0.12, y), (3.0, y + 0.010), WOOD, 0.0);
                }
                self.boards(p, floor, WOOD);
            }
            Layer::Things => {
                // New arrivals on the wall.
                for j in 0..2 {
                    for i in 0..5 {
                        let n = i + j * 7 + m.seed;
                        let (x, y) = (0.40 + 0.235 * i as f32, 0.105 + 0.245 * j as f32);
                        let r = |k| hash2(n, k);
                        let (a, b) = (pick(&[ROSE, SAGE, BLUE, hex(0xE0A050), hex(0x3A3450), hex(0xB86A5E)], n), pick(&[CREAM, hex(0xE0A050), INK, ROSE], n / 2 + j));
                        let v = m.g.bars[(r(5) * 50.0) as usize];
                        p.slab((x - 0.094, y - 0.004), (x + 0.094, y + 0.198), 0.002, 1.0, |u, w| {
                            let (u, w) = ((u - x) / 0.094, (w - y - 0.097) / 0.097);
                            let on = match n.rem_euclid(5) { 0 => u.hypot(w) < 0.55 + 0.12 * v, 1 => (w * 4.0 + (u * 3.0).sin()).rem_euclid(2.0) < 1.0, 2 => w > 0.1 + 0.4 * u, 3 => u.abs() < 0.5 && w.abs() < 0.5, _ => (u * 5.0).rem_euclid(2.0) < 1.0 && w > -0.2 };
                            if on { b } else { a }
                        });
                        p.bar((x - 0.11, y + 0.198), (x + 0.11, y + 0.208), hex(0xA87A58), 1.0);
                    }
                }
                // Crates full of records, all along the shop.
                for i in 0..6 {
                    let x = -1.50 + 0.56 * i as f32;
                    for k in 0..16 {
                        let n = i * 20 + k;
                        let q = x - 0.225 + 0.029 * k as f32;
                        let up = 0.018 * hash2(n, 1) + 0.028 * (m.g.bars[(n * 3 % 60) as usize] - 0.2).max(0.0);
                        p.poly(&[(q, 0.665 - up), (q + 0.024, 0.660 - up), (q + 0.030, 0.74), (q + 0.004, 0.74)], pick(&[ROSE, CREAM, SAGE, BLUE, hex(0xE0A050), INK, hex(0xB86A5E)], n * 3 + k), 1.0);
                    }
                    p.slab((x - 0.25, 0.710), (x + 0.25, 0.835), 0.006, 1.0, |_, y| mix(hex(0xB07E58), hex(0x7A5038), (y - 0.71) * 7.0));
                    p.slab((x - 0.07, 0.745), (x + 0.07, 0.775), 0.012, 1.0, |_, _| hex(0x4A3230));
                }
                p.bar((-3.0, 0.835), (3.0, 0.90), hex(0x4A3230), 1.0);
                p.line((-0.42, -0.1), (-0.42, 0.10), 0.005, INK, 1.0);
                self.lamp(p, (-0.42, 0.15), 0.070, m);
            }
            Layer::Glaze => p.glow((-0.42, 0.18), 0.60, self.c[0], 0.22 * warmth(m)),
        }
    }

    fn record(&self, l: Layer, p: &mut Paint, m: &Moment) {
        let c = (0.36, 0.50);
        let r = 0.335;
        match l {
            Layer::Sky | Layer::Far => {}
            Layer::Base => {
                p.wash(|x, y, _| {
                    let plank = (y * 5.0 + 0.02 * (x * 2.0).sin()).floor();
                    let grain = noise2(x * 2.2 + plank * 7.0, y * 55.0);
                    let c = scale(mix(hex(0x5A3A30), hex(0x74503E), hash2(plank as i32, 4)), 0.72 + 0.30 * grain);
                    if (y * 5.0).rem_euclid(1.0) < 0.03 { scale(c, 0.5) } else { c }
                });
                p.glow((-0.30, 0.05), 1.15, self.c[0], 0.26 * warmth(m));
            }
            Layer::Things => {
                p.slab((c.0 - 0.40, c.1 - 0.395), (c.0 + 0.47, c.1 + 0.415), 0.035, 0.45, |_, _| hex(0x20141A));
                p.slab((c.0 - 0.41, c.1 - 0.41), (c.0 + 0.46, c.1 + 0.40), 0.030, 1.0, |x, y| mix(hex(0xD8C4A4), hex(0xB89C80), (x - c.0 + y - c.1) * 0.6 + 0.4));
                p.disc(c, r + 0.012, hex(0x3A3440), 1.0);
                // One turn in 1.8 seconds, as it should be.
                let spin = m.t * TAU / 1.8;
                let warm = self.c[0];
                p.oval(c, (r, r), 0.0, 1.0, |u, v| {
                    let (d, a) = (u.hypot(v), v.atan2(u));
                    if d < 0.33 {
                        let s = a - spin;
                        let ring = ((d - 0.27).abs() < 0.012 || d < 0.035) as i32 as f32;
                        return mix(mix(ROSE, hex(0xB87478), (s.sin() > 0.0) as i32 as f32), CREAM, ring.max(if s.cos() > 0.75 && (0.12..0.18).contains(&d) { 1.0 } else { 0.0 }));
                    }
                    let groove = 0.5 + 0.5 * (d * 230.0 + 0.5 * (a * 3.0).sin()).sin();
                    let gap = ((d - 0.55).abs() < 0.008 || (d - 0.78).abs() < 0.008) as i32 as f32;
                    let sheen = (a * 2.0 + 0.9 + 0.05 * spin.sin()).cos().max(0.0).powi(7);
                    // The music itself, engraved.
                    let v = m.g.bars[(((d - 0.33) * 90.0) as usize).min(63)];
                    light(mix(hex(0x16141E), hex(0x2A2832), groove * 0.7 + gap * 0.6), warm, sheen * (0.34 + 0.30 * v))
                });
                let head = (c.0 + 0.395, c.1 - 0.31);
                let tip = (c.0 + 0.175 + 0.004 * spin.sin(), c.1 + 0.185);
                p.disc(head, 0.046, hex(0x5A5460), 1.0);
                p.disc(head, 0.032, hex(0xA8A0A8), 1.0);
                let bend = (c.0 + 0.330, c.1 + 0.08);
                p.limb(head, bend, 0.008, 0.007, hex(0xE0D8D8), 1.0);
                p.limb(bend, tip, 0.007, 0.007, hex(0xE0D8D8), 1.0);
                p.limb(tip, (tip.0 - 0.016, tip.1 + 0.030), 0.015, 0.013, hex(0x3A3440), 1.0);
                // Coffee from above.
                let k = (-0.66, 0.78);
                p.disc((k.0 + 0.012, k.1 + 0.018), 0.135, hex(0x20141A), 0.4);
                p.disc(k, 0.130, CREAM, 1.0);
                p.ring(k, 0.100, 0.006, hex(0xD8C0A0), 1.0);
                p.limb((k.0 + 0.07, k.1), (k.0 + 0.115, k.1 - 0.03), 0.014, 0.014, SAGE, 1.0);
                p.disc(k, 0.083, SAGE, 1.0);
                p.oval(k, (0.071, 0.071), 0.0, 1.0, |u, v| {
                    let leaf = ((u.abs() * 1.4 + (v * 9.0 + u.abs() * 5.0 + m.t * 0.05).sin() * 0.20) < 0.55 - 0.5 * v.abs()) as i32 as f32;
                    mix(hex(0x8A5636), hex(0xEED2A8), leaf * 0.85)
                });
            }
            Layer::Glaze => steam(p, (-0.66, 0.72), m, 0.24, CREAM, 0.16),
        }
    }

    fn club(&self, l: Layer, p: &mut Paint, m: &Moment) {
        let floor = 0.86;
        match l {
            Layer::Sky | Layer::Far => {}
            Layer::Base => {
                let top = mix(hex(0x5A2A3E), self.c[4], 0.25);
                p.wash(|x, y, _| scale(mix(top, scale(top, 0.40), y * 0.9), 0.75 + 0.28 * (x * 19.0 + (x * 6.0).sin()).sin()));
                self.boards(p, floor, hex(0x6A4038));
                p.oval((-0.16, 0.915), (0.36, 0.045), 0.0, 0.5, |u, v| mix(self.c[0], WOOD, u.hypot(v)));
            }
            Layer::Things => {
                self.bass(p, m);
                // The piano looks on from the dark.
                p.slab((-1.60, 0.54), (-0.74, 0.90), 0.012, 1.0, |_, y| mix(hex(0x2A2234), hex(0x120E1A), (y - 0.54) * 3.0));
                p.patch((-1.55, 0.665), (-0.76, 0.705), |x, y, _| {
                    let k = ((x + 1.55) * 48.0).floor() as i32;
                    let v = m.g.bars[(k * 2).rem_euclid(60) as usize];
                    if [1, 3, 6, 8, 10].contains(&(k % 12)) && y < 0.688 { INK } else { mix(scale(CREAM, 0.62), self.c[0], 0.7 * v) }
                });
                let x = 0.98;
                p.oval((x, 0.965), (0.13, 0.024), 0.0, 1.0, |_, v| mix(hex(0x5A3840), hex(0x2C1E2C), v * 0.5 + 0.5));
                p.slab((x - 0.015, 0.930), (x + 0.015, 0.965), 0.004, 1.0, |_, _| ROSE);
                p.limb((x, 0.926), (x + 0.003 * (m.t * 3.0).sin(), 0.910), 0.008, 0.003, CREAM, 1.0);
            }
            Layer::Glaze => {
                // One warm spotlight, thick with smoke.
                cone(p, (0.12, -0.10), (-0.18, 0.95), (0.04, 0.30), self.c[0], 0.26 * warmth(m));
                for i in 0..7 {
                    let r = |k| hash2(i, k + 90);
                    let u = (m.t * 0.035 + r(1)).fract();
                    p.puff((-0.8 + 1.5 * u + 0.3 * r(2), 0.75 - 0.5 * r(3)), 0.13 + 0.12 * u, hex(0xB89AA0), 0.12 * (u * PI).sin());
                }
                p.glow((0.98, 0.91), 0.16, self.c[0], 0.5 * warmth(m));
            }
        }
    }

    /// A double bass, taller than anyone, and the hands that play it.
    fn bass(&self, p: &mut Paint, m: &Moment) {
        let lean = 0.10 + 0.008 * (m.g.beat * PI).sin();
        let c = (0.54, 0.645);
        let q = |x: f32, y: f32| add(c, turn((x * 0.92, y * 0.92), lean));
        let w = Wear { hat: Hat::Brim, ..stranger(m.seed + 1) };
        let b = actor::play(m.g.beat * 0.5, 0.6, (-0.02, -0.72 + 0.03 * (m.g.beat * PI).sin()), (0.10, -0.40 + 0.03 * (m.g.beat * TAU).sin()));
        actor::draw(p, (0.66, 0.935), 0.64, &b, &w, &self.lit(-1.0, 0.6));
        let half = [(0.0, -0.245), (0.050, -0.225), (0.112, -0.165), (0.118, -0.095), (0.078, -0.040), (0.080, 0.005), (0.128, 0.060), (0.150, 0.130), (0.118, 0.205), (0.0, 0.232)];
        let mut body: Vec<P> = half.to_vec();
        body.extend(half[1..9].iter().rev().map(|k| (-k.0, k.1)));
        let shape = |grow: f32| -> Vec<P> { smooth(&body).iter().map(|k| q(k.0 * grow, k.1 * grow)).collect() };
        p.limb(q(0.0, 0.22), q(0.0, 0.285), 0.006, 0.004, hex(0xC8B8A8), 1.0);
        p.poly(&shape(1.055), hex(0x2A1418), 1.0);
        let warm = self.c[0];
        p.poly_by(&shape(1.0), 1.0, |x, y| {
            let d = turn((x - c.0, y - c.1), -lean);
            let c = mix(hex(0xC87A3A), hex(0x6A2E1E), (d.0.abs() * 5.0 + 0.3 * noise2(d.0 * 45.0, d.1 * 5.0) + 0.25 * d.1).clamp(0.0, 1.0));
            light(c, warm, 0.38 * (1.0 - ((d.0 + 0.055) / 0.030).abs()).max(0.0))
        });
        for s in [-1.0, 1.0] {
            // The holes shaped like an f.
            p.path(&smooth(&[q(s * 0.045, -0.02), q(s * 0.056, 0.010), q(s * 0.052, 0.045), q(s * 0.068, 0.080)]), 0.007, hex(0x20100E), 1.0);
            p.disc(q(s * 0.047, -0.022), 0.008, hex(0x20100E), 1.0);
            p.disc(q(s * 0.066, 0.082), 0.009, hex(0x20100E), 1.0);
        }
        p.limb(q(0.0, -0.20), q(0.0, -0.545), 0.020, 0.014, hex(0x5A2A1C), 1.0);
        p.limb(q(0.0, -0.01), q(0.0, -0.545), 0.015, 0.011, hex(0x1A1216), 1.0);
        p.limb(q(0.0, -0.545), q(0.0, -0.605), 0.014, 0.018, hex(0x5A2A1C), 1.0);
        p.ring(q(0.0, -0.622), 0.017, 0.011, hex(0x7A3E26), 1.0);
        p.poly(&[q(-0.022, 0.10), q(0.022, 0.10), q(0.012, 0.215), q(-0.012, 0.215)], hex(0x1A1216), 1.0);
        p.line(q(-0.030, 0.052), q(0.030, 0.052), 0.010, hex(0xE0C08A), 1.0);
        for i in 0..4 {
            // Strings swing with the four lowest notes.
            let k = i as f32 - 1.5;
            let v = m.g.bars[i * 3 + 1] * 0.013;
            let q: Vec<P> = (0..=12).map(|j| {
                let u = j as f32 / 12.0;
                q(k * (0.0055 + 0.0075 * u) + v * (u * PI).sin() * (m.t * (17.0 + 3.0 * k)).sin(), -0.545 + 0.65 * u)
            }).collect();
            p.path(&q, 0.0032, hex(0xF0DCC0), 0.9);
        }
        for h in b.hands {
            p.disc((0.66 + h.0 * 0.64, 0.935 + h.1 * 0.64), 0.017, w.skin, 1.0);
        }
    }

    fn garden(&self, l: Layer, p: &mut Paint, m: &Moment) {
        let floor = 0.84;
        match l {
            Layer::Sky => {
                self.sky(p, 0.75);
                stars(p, m, 0.30, 40, CREAM);
            }
            Layer::Far => {
                town(p, m, 0.82, 0.30, 0.13, mix(self.c[4], self.c[3], 0.35), self.c[0], 0.45);
                town(p, m, 0.86, 0.24, 0.20, mix(self.c[4], self.c[3], 0.10), self.c[0], 0.75);
            }
            Layer::Base => {
                p.land(|_| floor, |x, y, d| scale(mix(hex(0x5A4A56), hex(0x2A2434), (d * 6.0).min(1.0)), 0.9 + 0.2 * noise2(x * 4.0, y * 60.0)));
                for y in [0.700, 0.740, 0.780] {
                    p.line((-4.0, y), (4.0, y), 0.004, hex(0x2A2438), 0.9);
                }
                for i in -8..9 {
                    p.bar((i as f32 * 0.34 - 0.007, 0.665), (i as f32 * 0.34 + 0.007, floor + 0.01), hex(0x2A2438), 1.0);
                }
                p.line((-4.0, 0.665), (4.0, 0.665), 0.014, hex(0x5A4650), 1.0);
            }
            Layer::Things => {
                let c = [self.c[0], CREAM, self.c[0]];
                bulbs(p, m, (-1.6, 0.03), (0.0, 0.06), 0.045, 11, &c, 0.010);
                bulbs(p, m, (0.0, 0.06), (1.6, 0.03), 0.045, 11, &c, 0.010);
                // Beds and pots.
                for (i, (x, y, s)) in [(0.50f32, 0.900f32, 1.35f32), (0.72, 0.915, 1.6), (0.94, 0.90, 1.2), (-0.86, 0.905, 1.5), (-1.12, 0.90, 1.3)].into_iter().enumerate() {
                    plant(p, m, (x, y), s, i as i32);
                }
                for i in 0..7 {
                    // Tomatoes on canes.
                    let (x, h) = (0.42 + 0.10 * i as f32, 0.30 + 0.05 * hash2(i, 3));
                    p.line((x, 0.86), (x + 0.004, 0.86 - h), 0.005, hex(0xA87A58), 1.0);
                    for k in 0..4 {
                        let q = (x + 0.022 * if (i + k) % 2 == 0 { 1.0 } else { -1.0 }, 0.80 - 0.062 * k as f32);
                        p.oval(q, (0.028, 0.016), 0.4, 1.0, |_, _| hex(0x4A6E58));
                        if (i + k) % 3 == 0 {
                            p.disc((q.0, q.1 + 0.020), 0.012, hex(0xD85A44), 1.0);
                        }
                    }
                }
                cat(p, (-0.62, 0.664), 0.17, m, hex(0x2A2434), self.c[0]);
            }
            Layer::Glaze => {
                for i in 0..10 {
                    let r = |k| hash2(i, k + 77);
                    let q = (-1.2 + 2.4 * r(1) + 0.05 * (m.t * 0.4 + r(2) * 9.0).sin(), 0.45 + 0.35 * r(3) + 0.03 * (m.t * 0.5 + r(4) * 9.0).cos());
                    p.glow(q, 0.022, self.c[0], (m.t * 0.7 + r(5) * 9.0).sin().max(0.0));
                }
            }
        }
    }

    fn car(&self, l: Layer, p: &mut Paint, m: &Moment) {
        let dash = 0.70;
        match l {
            Layer::Sky => self.sky(p, 0.8),
            Layer::Far => {
                town(p, m, 0.72, 0.42, 0.24, mix(self.c[4], self.c[1], 0.18), self.c[0], 0.4);
                // Lights come closer and pass.
                for i in 0..16 {
                    let r = |k| hash2(i, k + 31);
                    let u = (m.t * 0.07 + r(1)).fract();
                    let far = 0.06 + 1.5 * u * u;
                    let q = (far * if i % 2 == 0 { 1.0 } else { -1.0 } * (0.7 + 0.6 * r(2)), 0.58 - 0.38 * u * u * r(3));
                    p.disc(q, 0.012 + 0.048 * u, pick(&[self.c[0], ROSE, hex(0x8AB0D0), hex(0xE06A5A)], i), 0.42 * smoothstep(0.0, 0.2, u) * (1.0 - u) * (0.5 + 0.5 * m.g.bass));
                }
            }
            Layer::Base => {
                wet(p, (-1.4, 0.02), (1.4, dash), m, 80);
                // The wipers sweep twice in a bar.
                let a = (m.g.beat * PI * 0.25).sin().abs().powf(0.7) * 1.35;
                for x in [-0.62, 0.18] {
                    let (s, c) = (PI + 0.25 + a).sin_cos();
                    p.line((x, dash + 0.02), (x - c * -0.50, dash + 0.02 + s * 0.50), 0.010, INK, 0.75);
                }
            }
            Layer::Things => {
                let shade = scale(self.c[4], 0.55);
                p.wash(|x, y, c| {
                    let top = dash + 0.045 * x * x - 0.02 * smoothstep(0.25, 0.0, (x - 0.52).abs());
                    if y > top { mix(mix(shade, hex(0x5A4A4A), 0.35), scale(shade, 0.35), ((y - top) * 5.0).min(1.0)) } else { c }
                });
                // The radio glows and shows the music.
                p.slab((-0.17, 0.795), (0.17, 0.890), 0.012, 1.0, |_, _| hex(0x120E16));
                for i in 0..14 {
                    let v = m.g.bars[i * 4 + 1];
                    let x = -0.145 + 0.0215 * i as f32;
                    p.bar((x, 0.868 - 0.050 * v), (x + 0.014, 0.872), mix(self.c[0], CREAM, v * 0.6), 0.95);
                }
                for x in [-0.215, 0.215] {
                    p.disc((x, 0.842), 0.026, hex(0x6A5A58), 1.0);
                    p.line((x, 0.842), (x + 0.012, 0.822), 0.006, CREAM, 1.0);
                }
                let c = (0.56, 0.925);
                p.ring(c, 0.205, 0.026, hex(0x2A2028), 1.0);
                p.ring(c, 0.210, 0.006, hex(0x6A5458), 0.8);
                p.disc(c, 0.055, hex(0x2A2028), 1.0);
                for a in [0.15f32, PI - 0.15, PI * 0.5] {
                    p.limb(c, (c.0 + a.cos() * 0.19, c.1 + a.sin() * 0.19), 0.020, 0.014, hex(0x2A2028), 1.0);
                }
                // The mirror, with a charm that swings along.
                p.line((0.03, -0.1), (0.03, 0.06), 0.014, INK, 1.0);
                p.slab((-0.125, 0.045), (0.185, 0.115), 0.028, 1.0, |x, y| mix(mix(self.c[3], self.c[1], (y - 0.045) * 12.0), CREAM, (0.10 - (x - 0.10).abs()).max(0.0)));
                let s = 0.022 * (m.g.beat * PI * 0.5).sin();
                p.line((0.03, 0.115), (0.03 + s, 0.200), 0.004, CREAM, 0.9);
                p.poly(&(0..10).map(|i| { let (sn, co) = (i as f32 * PI / 5.0 - PI / 2.0).sin_cos(); let r = if i % 2 == 0 { 0.026 } else { 0.011 }; (0.03 + s + co * r, 0.222 + sn * r) }).collect::<Vec<P>>(), self.c[0], 1.0);
            }
            Layer::Glaze => p.glow((0.0, 0.85), 0.40, self.c[0], 0.16 * warmth(m)),
        }
    }

    fn viaduct(&self, l: Layer, p: &mut Paint, m: &Moment) {
        let water = 0.80;
        let top = 0.620;
        let far = |x: f32, k: f32| 0.50 + 0.075 * k - 0.13 * noise2(x * (1.3 + 0.5 * k) + 9.0 * k, k) - 0.02 * noise2(x * 11.0, k + 4.0);
        match l {
            Layer::Sky => {
                self.sky(p, water);
                stars(p, m, 0.36, 50, CREAM);
            }
            Layer::Far => {
                for (k, a) in [(0.0, 0.55), (1.0, 0.30)] {
                    let c = mix(self.c[4], self.c[3], a);
                    p.wash(|x, y, old| if y > far(x, k) { mix(c, self.c[3], 0.35 * smoothstep(0.0, 0.25, y - far(x, k))) } else { old });
                }
            }
            Layer::Base => {
                let c = mix(self.c[4], self.c[3], 0.08);
                p.wash(|x, y, old| if y > far(x, 2.0) + 0.05 && y < water { c } else { old });
            }
            Layer::Things => {
                let moon = (0.62, 0.185);
                p.oval(moon, (0.072, 0.072), 0.0, 1.0, |u, v| mix(CREAM, hex(0xD8C8B8), smoothstep(0.45, 0.7, noise2(u * 2.0 + 5.0, v * 2.0 + 3.0)) * 0.6));
                let (a, b) = p.eye.span();
                let wide = 0.20;
                p.patch((a, top), (b, water + 0.005), |x, y, old| {
                    let u = ((x / wide).rem_euclid(1.0) - 0.5).abs() * 2.0;
                    let spring = top + 0.045 + 0.080 * (1.0 - (1.0 - (u / 0.80).min(1.0).powi(2)).sqrt());
                    if u < 0.80 && y > spring { old } else { scale(if y < top + 0.018 { hex(0x7A7488) } else { hex(0x50506C) }, 0.88 + 0.2 * noise2(x * 40.0, y * 70.0)) }
                });
                // It crosses at walking pace; every window is a note.
                let long = 1.35;
                let x = 1.7 - (m.t * 0.085 + m.seed as f32 * 0.31).rem_euclid(1.0) * (3.4 + long);
                let y = top - 0.002 * (m.t * 5.0).sin().abs();
                for car in 0..5 {
                    let l = x + 0.27 * car as f32;
                    let c = if car == 0 { hex(0x8A4650) } else { hex(0x3E5E8A) };
                    p.slab((l, y - 0.088), (l + 0.258, y - 0.010), 0.014, 1.0, |_, j| if j < y - 0.072 { hex(0x20243C) } else if (j - y + 0.022).abs() < 0.004 { self.c[0] } else { c });
                    for k in 0..6 {
                        let q = l + 0.020 + 0.039 * k as f32;
                        let v = m.g.bars[((car * 6 + k) * 2).min(63) as usize];
                        p.slab((q, y - 0.063), (q + 0.027, y - 0.034), 0.004, 1.0, |_, _| mix(scale(self.c[0], 0.78), CREAM, 0.7 * v));
                    }
                }
            }
            Layer::Glaze => {
                p.glow((0.62, 0.185), 0.34, CREAM, 0.24 + 0.08 * m.g.bass);
                p.mirror(water, m.t * 0.6, 0.8, |_, d, crest, c| light(mix(scale(self.c[2], 0.8), c, 0.72 * (1.0 - d * 0.8)), CREAM, crest * 0.10));
                let (a, b) = p.eye.span();
                for i in 0..26 {
                    let x = a + (b - a) * hash2(i, 70);
                    let h = 0.05 + 0.07 * hash2(i, 71);
                    let s = 0.012 * (m.t * 0.7 + i as f32).sin();
                    p.limb((x, 1.05), (x + s, 1.0 - h), 0.004, 0.0015, hex(0x10142A), 1.0);
                }
            }
        }
    }

    fn seat(&self, l: Layer, p: &mut Paint, m: &Moment) {
        let (y0, y1) = (0.12, 0.55);
        match l {
            Layer::Sky => self.sky(p, 0.62),
            Layer::Far => {
                // The country goes by, the near part faster.
                for (k, a, v) in [(0.0, 0.50, 0.03), (1.0, 0.28, 0.09), (2.0, 0.05, 0.24)] {
                    let go = m.t * v;
                    let c = mix(self.c[4], self.c[3], a);
                    p.wash(|x, y, old| if y > 0.40 + 0.05 * k - 0.11 * noise2((x + go) * (1.4 + k) + 9.0 * k, k) { c } else { old });
                }
                for i in 0..7 {
                    let x = 2.4 - (m.t * 0.32 + i as f32 * 0.69).rem_euclid(4.8);
                    let v = m.g.bars[(i * 8 + 2) as usize];
                    p.poly(&[(x, 0.52), (x, 0.46), (x + 0.04, 0.425), (x + 0.08, 0.46), (x + 0.08, 0.52)], scale(self.c[4], 0.6), 1.0);
                    p.bar((x + 0.028, 0.475), (x + 0.050, 0.500), mix(self.c[0], CREAM, v), 1.0);
                }
            }
            Layer::Base => {
                wet(p, (-0.80, y0), (0.95, y1), m, 30);
                let shade = self.c[4];
                p.wash(|x, y, c| {
                    let (dx, dy) = (((x + 0.27).abs() - 0.48).min((x - 0.86).abs() - 0.48), (y - 0.335).abs() - 0.215);
                    let d = dx.max(dy);
                    if d < 0.0 { return c }
                    if d < 0.018 { return hex(0xB8A890) }
                    if y > 0.70 { mix(hex(0x5A3A38), hex(0x2A2028), (y - 0.70) * 4.0) } else { scale(mix(shade, hex(0xC8A888), 0.42), 0.80 + 0.10 * noise2(x * 5.0, y * 5.0)) }
                });
                p.bar((-4.0, 0.045), (4.0, 0.060), hex(0x8A7060), 1.0);
            }
            Layer::Things => {
                // Two seats that face each other, and a small table.
                for (x, s) in [(0.46f32, 1.0f32), (-1.02, -1.0)] {
                    p.slab((x - 0.19, 0.44), (x + 0.19, 0.82), 0.05, 1.0, |i, y| scale(mix(hex(0x5E8478), hex(0x34504E), (y - 0.44) * 2.4), if ((i - x) * 18.0).rem_euclid(1.0) < 0.08 { 0.8 } else { 1.0 }));
                    p.slab((x - 0.15, 0.415), (x + 0.15, 0.490), 0.02, 1.0, |_, _| hex(0xE8DCC8));
                    p.slab((x - 0.20 - 0.04 * s, 0.735), (x + 0.20 - 0.04 * s, 0.820), 0.03, 1.0, |_, _| hex(0x456A62));
                }
                p.slab((-0.34, 0.690), (0.10, 0.712), 0.008, 1.0, |_, _| hex(0xB07E58));
                p.bar((-0.14, 0.712), (-0.12, 0.93), hex(0x6A5048), 1.0);
                mug(p, (-0.02, 0.690), 0.060, ROSE);
                p.slab((-0.30, 0.674), (-0.16, 0.690), 0.003, 1.0, |_, _| BLUE);
            }
            Layer::Glaze => steam(p, (-0.02, 0.635), m, 0.15, CREAM, 0.20),
        }
    }

    fn books(&self, l: Layer, p: &mut Paint, m: &Moment) {
        let floor = 0.84;
        let lamp = (0.70, 0.40);
        match l {
            Layer::Sky | Layer::Far => {}
            Layer::Base => {
                let warm = self.c[0];
                p.wash(|x, y, _| {
                    let shelf = 0.155;
                    let (i, v) = ((y / shelf).floor(), (y / shelf).fract());
                    let d = (x - lamp.0).hypot((y - lamp.1) * 1.1);
                    let k = 0.30 + 0.42 * warmth(m) * (1.0 - d * 0.75).max(0.0);
                    if y > floor || v > 0.90 || (x / 0.62 + 0.27).rem_euclid(1.0) < 0.045 {
                        return scale(hex(0x6A4636), k);
                    }
                    // Books of every width.
                    let b = x * 34.0 + i * 11.3;
                    let n = b.floor() as i32 * 5 + i as i32;
                    let tall = 0.24 + 0.22 * hash2(n, 1);
                    if v < tall { return scale(hex(0x2A1C20), k) }
                    let c = pick(&[ROSE, SAGE, BLUE, warm, hex(0x8A4A4A), hex(0x5A6A5A), hex(0xC8A888), hex(0x3E4A6E)], (hash2(n, 2) * 8.0) as i32);
                    let band = ((v - 0.52).abs() < 0.025 || (v - 0.80).abs() < 0.018) && hash2(n, 3) > 0.4;
                    let glow = m.g.bars[(hash2(n, 4) * 55.0) as usize];
                    scale(if band { mix(c, CREAM, 0.4) } else { c }, k * (0.80 + 0.45 * glow) * if (0.10..0.92).contains(&(b - b.floor())) { 1.0 } else { 0.55 })
                });
                self.boards(p, floor, hex(0x7A4A3A));
                p.oval((0.34, 0.925), (0.56, 0.060), 0.0, 1.0, |u, v| { let d = u.hypot(v); if (d - 0.82).abs() < 0.05 { scale(warm, 0.8) } else { mix(hex(0x8A4E54), hex(0x6A3A48), d) } });
            }
            Layer::Things => {
                // A ladder on its rail.
                let sl = |u: f32| (-0.96 + 0.10 * u, 0.90 - 0.84 * u);
                for d in [0.0, 0.13] {
                    p.line((sl(0.0).0 + d, sl(0.0).1), (sl(1.0).0 + d, sl(1.0).1), 0.013, hex(0xB07E58), 1.0);
                }
                for k in 1..9 {
                    let q = sl(k as f32 / 9.0);
                    p.line(q, (q.0 + 0.13, q.1), 0.010, hex(0xC89468), 1.0);
                }
                p.bar((lamp.0 - 0.007, lamp.1), (lamp.0 + 0.007, 0.90), INK, 1.0);
                p.oval((lamp.0, 0.905), (0.06, 0.012), 0.0, 1.0, |_, _| INK);
                self.lamp(p, lamp, 0.085, m);
                // An armchair.
                let c = (0.34, 0.905);
                let q = |x: f32, y: f32| (c.0 + x * 1.2, c.1 + y * 1.2);
                let cloth = hex(0x4E7068);
                p.blob(&[q(-0.17, -0.08), q(-0.18, -0.34), q(-0.10, -0.43), q(0.10, -0.43), q(0.18, -0.34), q(0.17, -0.08)], cloth, 1.0);
                p.slab(q(-0.17, -0.165), q(0.17, -0.015), 0.03, 1.0, |_, y| mix(mix(cloth, CREAM, 0.12), scale(cloth, 0.6), (y - c.1 + 0.20) * 5.0));
                for d in [-1.0, 1.0] {
                    p.slab(q(d * 0.185 - 0.040, -0.24), q(d * 0.185 + 0.040, -0.005), 0.035, 1.0, |_, y| mix(mix(cloth, self.c[0], 0.22), scale(cloth, 0.55), (y - c.1 + 0.29) * 3.6));
                }
                cat(p, (-0.20, 0.925), 0.17, m, hex(0xC88A50), CREAM);
                for i in 0..5 {
                    p.slab((0.87 + 0.01 * (i % 2) as f32, 0.880 - 0.030 * i as f32), (1.06, 0.908 - 0.030 * i as f32), 0.003, 1.0, |_, _| pick(&[ROSE, BLUE, SAGE], i));
                }
            }
            Layer::Glaze => {
                p.glow(lamp, 0.60, self.c[0], 0.26 * warmth(m));
                for i in 0..14 {
                    let r = |k| hash2(i, k + 5);
                    p.disc((lamp.0 - 0.4 + 0.8 * r(1) + 0.03 * (m.t * 0.3 + r(2) * 9.0).sin(), 0.35 + 0.5 * (r(3) + m.t * 0.01).fract()), 0.0025, CREAM, 0.4 * r(4));
                }
            }
        }
    }

    fn river(&self, l: Layer, p: &mut Paint, m: &Moment) {
        let line = 0.60;
        match l {
            Layer::Sky => {
                self.sky(p, line);
                stars(p, m, 0.32, 60, CREAM);
            }
            Layer::Far => town(p, m, line, 0.20, 0.15, mix(self.c[4], self.c[1], 0.25), self.c[0], 0.7),
            Layer::Base => {
                // A stone bridge with lamps, twice: once in the water.
                let c = mix(self.c[4], self.c[1], 0.10);
                p.patch((-4.0, 0.40), (4.0, line + 0.002), |x, y, old| {
                    let deck = 0.505 + 0.012 * (x * 1.3).cos();
                    let u = (((x + 0.10) / 0.62).rem_euclid(1.0) - 0.5) * 2.0;
                    if y > deck && !(u.abs() < 0.78 && y > line - 0.075 * (1.0 - (u / 0.78).powi(2)).sqrt()) { if y < deck + 0.012 { mix(c, CREAM, 0.25) } else { c } } else { old }
                });
                for i in 0..9 {
                    let x = -2.17 + 0.62 * i as f32 - 0.10 + 0.31;
                    let v = m.g.bars[(i * 6 + 3) as usize];
                    p.line((x, 0.51), (x, 0.435), 0.006, INK, 1.0);
                    p.glow((x, 0.430), 0.09, self.c[0], 0.45 + 0.45 * v);
                    p.disc((x, 0.430), 0.012, mix(self.c[0], CREAM, 0.5), 1.0);
                }
                p.mirror(line, m.t * 0.7, 0.9, |_, d, crest, c| light(mix(scale(self.c[2], 0.9), c, 0.78 * (1.0 - d * 0.8)), CREAM, crest * 0.08));
                p.land(|_| 0.845, |x, y, d| {
                    let u = (x * 5.0 + 0.5 * ((d * 16.0).floor() as i32 % 2) as f32).rem_euclid(1.0);
                    scale(mix(hex(0x5A5468), hex(0x2C2A3C), d * 5.0), if u < 0.05 || (d * 16.0).fract() < 0.10 { 0.72 } else { 0.95 + 0.1 * noise2(x * 20.0, y * 20.0) })
                });
            }
            Layer::Things => {
                let moon = (0.52, 0.170);
                p.oval(moon, (0.060, 0.060), 0.0, 1.0, |u, v| mix(CREAM, hex(0xD8C8B8), smoothstep(0.45, 0.7, noise2(u * 2.0 + 5.0, v * 2.0 + 3.0)) * 0.6));
                // A willow over the quay.
                let root = (0.98, 0.90);
                p.limb(root, (0.90, 0.40), 0.030, 0.016, hex(0x2A2434), 1.0);
                for i in 0..13 {
                    let a = i as f32 / 12.0;
                    let from = (0.70 + 0.40 * a, 0.36 - 0.10 * (a * PI).sin());
                    p.line((0.90, 0.41), from, 0.010, hex(0x2A2434), 1.0);
                    let long = 0.24 + 0.20 * hash2(i, 5);
                    let s = 0.020 * (m.t * 0.6 + i as f32 * 0.7).sin();
                    p.path(&[from, (from.0 + s * 0.4, from.1 + long * 0.5), (from.0 + s, from.1 + long)], 0.014, mix(SAGE, self.c[4], 0.35), 0.95);
                }
                // A bench.
                p.bar((-0.96, 0.795), (-0.56, 0.812), hex(0x9A6A50), 1.0);
                p.bar((-0.96, 0.720), (-0.56, 0.745), hex(0x9A6A50), 1.0);
                for x in [-0.92, -0.60] {
                    p.bar((x - 0.008, 0.715), (x + 0.008, 0.890), INK, 1.0);
                }
            }
            Layer::Glaze => p.glow((0.52, 0.17), 0.28, CREAM, 0.22),
        }
    }
}

impl Film for Drift {
    fn look(&self) -> Look {
        Look {
            face: || {
                let mut t = face(include_bytes!("../../assets/fonts/Kalam-Bold.ttf"));
                t.caps = false;
                t
            },
            tempo: Tempo { range: (50.0, 100.0), steps: &[(70.0, 32.0), (85.0, 16.0), (f32::MAX, 8.0)], free: false, calm: true },
            size: 0.155,
            gap: 0.075,
            even: true,
            flow: 4.6,
            leave: 1.0,
            tilt: 0.05,
            whip: false,
            night: NIGHT,
            ink: CREAM,
            soft: hex(0xD8C8C0),
            upper: false,
            ready: "Put a record on",
            paused: "Back in a moment",
        }
    }

    fn song(&mut self, seed: i32) {
        self.seed = seed;
    }

    fn hear(&mut self, g: &Groove, dt: f32) {
        let want = if g.step == 0 { 0 } else { (self.seed % 3) as usize };
        lean(&mut self.mood, want, dt);
        self.c = tones(&MOODS, &self.mood);
    }

    fn spots(&self) -> &'static [Spot] {
        &QUARTER
    }

    fn paint(&self, scene: usize, layer: Layer, p: &mut Paint, m: &Moment) {
        match scene {
            DESK => self.window(layer, p, m),
            LAUNDRY => self.laundry(layer, p, m),
            TRAM => self.tram(layer, p, m),
            SHOP => self.shop(layer, p, m),
            RECORD => self.record(layer, p, m),
            CLUB => self.club(layer, p, m),
            GARDEN => self.garden(layer, p, m),
            CAR => self.car(layer, p, m),
            VIADUCT => self.viaduct(layer, p, m),
            SEAT => self.seat(layer, p, m),
            BOOKS => self.books(layer, p, m),
            _ => self.river(layer, p, m),
        }
        if layer == Layer::Glaze {
            // Crayon strokes in the shadows, paper in the lights.
            p.map(|x, y, c| {
                let lum = c[0] * 0.3 + c[1] * 0.6 + c[2] * 0.1;
                let line = ((x * 0.8 + y + noise2(x * 0.05, y * 0.05) * 5.0) * 0.42).sin();
                let grain = hash2(x as i32, y as i32) - 0.5;
                scale(c, 1.0 + 0.045 * grain - 0.10 * smoothstep(0.35, 0.9, line) * (1.0 - lum * 1.6).max(0.0))
            });
        }
    }

    fn hero(&self, scene: usize, m: &Moment) -> Option<Hero> {
        let beat = m.g.beat * 0.5;
        let (at, size, body, prop) = match scene {
            DESK => ((0.52, 0.850), 0.60, actor::sit(beat, 0.30, (-0.115, -0.275), (0.115, -0.275)), 0),
            LAUNDRY => ((-0.58, 0.900), 0.56, actor::sit(beat, 0.31, (-0.055, -0.46), (0.055, -0.46)), BOOK),
            TRAM => ((-0.18, 0.905), 0.60, actor::play(beat, 0.5, (-0.13, -0.47), (0.08, -0.60)), UMBRELLA),
            SHOP => ((-0.38, 0.940), 0.66, Body { look: 0.4, ..actor::play(beat, 0.8, (-0.10, -0.42), (0.10, -0.44 - 0.03 * (beat * TAU).sin().max(0.0))) }, 0),
            CLUB => ((-0.16, 0.925), 0.64, actor::play(beat, 1.0, (0.030, -0.60), (0.085, -0.47)), SAX),
            GARDEN => ((0.06, 0.915), 0.60, actor::play(beat, 0.6, (-0.15, -0.46), (0.105, -0.62)), CUP),
            SEAT => ((0.46, 0.975), 0.62, actor::sit(beat, 0.34, (-0.110, -0.315), (0.110, -0.315)), 0),
            BOOKS => ((0.34, 0.960), 0.60, actor::sit(beat, 0.32, (-0.055, -0.47), (0.055, -0.47)), BOOK),
            RECORD | CAR | VIADUCT => return None,
            _ => ((-0.14 + 0.05 * (m.t * 0.05).sin(), 0.925), 0.56, actor::walk(m.g.beat * 0.75, 1.0), 0),
        };
        Some(Hero { at, size, body, prop })
    }

    fn cast(&self, p: &mut Paint, h: &Hero, m: &Moment) {
        let n = self.seed;
        let to = |q: P| (h.at.0 + q.0 * h.size, h.at.1 + q.1 * h.size);
        let s = h.size;
        if h.prop == UMBRELLA {
            let hand = to(h.body.hands[1]);
            let top = (hand.0 - 0.03 * s, hand.1 - 0.56 * s);
            p.limb(hand, top, 0.006 * s, 0.006 * s, INK, 1.0);
            let c = pick(&[hex(0xC85A50), hex(0xE0A050), hex(0x5A8A9A)], n);
            let q = |u: f32, v: f32| (top.0 + u * 0.30 * s, top.1 + v * s);
            let rim: Vec<P> = (0..=16).map(|i| { let u = i as f32 / 8.0 - 1.0; q(u, 0.145 - 0.030 * (u * PI * 2.0).cos().abs()) }).collect();
            let mut shape: Vec<P> = (0..=16).map(|i| { let a = PI + PI * i as f32 / 16.0; q(a.cos(), 0.14 + 0.16 * a.sin()) }).collect();
            shape.extend(rim.iter().rev());
            p.poly_by(&shape, 1.0, |x, _| mix(c, scale(c, 0.6), ((x - top.0) / (0.30 * s) * 0.5 + 0.5).clamp(0.0, 1.0)));
            for u in [-0.5, 0.0, 0.5] {
                p.line(top, q(u, 0.130), 0.003, scale(c, 0.5), 0.8);
            }
        }
        let w = Wear {
            skin: pick(&[hex(0xB07A5E), hex(0x7A4E3A), hex(0xE0B090)], n / 3),
            top: pick(&[hex(0xD88A5A), hex(0xE0B45A), hex(0x8AAE9A), hex(0xC87A80)], n),
            legs: hex(0x3C4868),
            hair: hex(0x241C28),
            shoe: CREAM,
            trim: CREAM,
            hat: if h.prop == SAX { Hat::Brim } else { pick(&[Hat::Bun, Hat::Beanie, Hat::Long, Hat::None], n / 2) },
            loose: 1.16,
            coat: (0.07, 0.015),
        };
        shadow(p, (h.at.0, h.at.1 + 0.006), 0.20 * s, 0.45);
        actor::draw(p, h.at, s, &h.body, &w, &self.lit(0.8, 0.70));
        let neck = add(h.body.hip, turn((0.0, -0.325), h.body.lean));
        match h.prop {
            SAX => {
                // Gold, from the mouth down to the hip and up again.
                let mouth = add(neck, (h.body.look * 0.02, -0.052));
                let q: Vec<P> = [(mouth.0, mouth.1), (0.030, -0.690), (0.052, -0.630), (0.080, -0.480), (0.098, -0.385), (0.135, -0.350), (0.172, -0.385), (0.185, -0.465)].iter().map(|v| to((v.0 + if v.1 == mouth.1 { 0.0 } else { h.body.hip.0 }, v.1))).collect();
                let gold = mix(hex(0xE8A83A), self.c[0], 0.3);
                for i in 0..q.len() - 1 {
                    let r = [0.007, 0.010, 0.016, 0.022, 0.028, 0.030, 0.034, 0.052];
                    p.limb(q[i], q[i + 1], (r[i] + 0.007) * s, (r[i + 1] + 0.007) * s, INK, 1.0);
                }
                for i in 0..q.len() - 1 {
                    let r = [0.007, 0.010, 0.016, 0.022, 0.028, 0.030, 0.034, 0.052];
                    p.limb(q[i], q[i + 1], r[i] * s, r[i + 1] * s, gold, 1.0);
                }
                for i in 0..5 {
                    let u = i as f32 / 4.0;
                    p.disc(to((0.058 + 0.030 * u + h.body.hip.0, -0.60 + 0.19 * u)), 0.009 * s, CREAM, 1.0);
                }
                p.oval(q[7], (0.050 * s, 0.018 * s), -0.1, 1.0, |_, _| hex(0x7A4A1A));
                for v in h.body.hands {
                    p.disc(to(v), 0.022 * s, w.skin, 1.0);
                }
                // Notes rise from the bell.
                for i in 0..4 {
                    let u = (m.g.beat * 0.125 + i as f32 * 0.25).fract();
                    let c = (q[7].0 + 0.05 * s + 0.10 * u + 0.02 * (u * 9.0).sin(), q[7].1 - 0.04 - 0.22 * u);
                    let a = (u * PI).sin();
                    p.disc(c, 0.011, self.c[0], a);
                    p.line((c.0 + 0.009, c.1), (c.0 + 0.009, c.1 - 0.042), 0.005, self.c[0], a);
                    p.line((c.0 + 0.009, c.1 - 0.042), (c.0 + 0.026, c.1 - 0.030), 0.006, self.c[0], a);
                }
                return;
            }
            BOOK => {
                let (a, b) = (h.body.hands[0], h.body.hands[1]);
                let y = (a.1 + b.1) * 0.5;
                p.poly(&[to((a.0 - 0.03, y - 0.085)), to((0.0, y - 0.065)), to((0.0, y + 0.030)), to((a.0 - 0.03, y + 0.010))], hex(0xB85A50), 1.0);
                p.poly(&[to((b.0 + 0.03, y - 0.085)), to((0.0, y - 0.065)), to((0.0, y + 0.030)), to((b.0 + 0.03, y + 0.010))], hex(0x9A4844), 1.0);
            }
            CUP => mug(p, to(add(h.body.hands[1], (0.01, 0.0))), 0.085 * s, CREAM),
            _ => {}
        }
        // Headphones, always.
        let c = add(neck, turn((0.0, -0.086), h.body.lean * 0.5 + h.body.nod));
        let q = |d: P| to(add(c, turn(d, h.body.lean * 0.5 + h.body.nod)));
        let band: Vec<P> = (0..=8).map(|i| { let a = PI + PI * i as f32 / 8.0; q((a.cos() * 0.086, -0.004 + a.sin() * 0.104)) }).collect();
        p.path(&band, 0.018 * s, hex(0x3A3648), 1.0);
        for d in [-1.0, 1.0] {
            p.limb(q((d * 0.080, -0.018)), q((d * 0.080, 0.018)), 0.021 * s, 0.021 * s, hex(0xE0785A), 1.0);
        }
    }

    fn camera(&self, e: &mut Eye, m: &Moment) {
        e.pan.0 += 0.006 * (m.t * 0.21).sin();
        e.pan.1 += 0.003 * (m.t * 0.17).sin();
    }

    /// Walls of the houses with ivy on them; between the floors, earth and roots.
    fn seam(&self, p: &mut Paint, at: f32, upright: bool, seed: i32, m: &Moment) {
        let (w, h) = p.size();
        let half = h * 0.10;
        let (shade, warm) = (self.c[4], self.c[0]);
        let (a, b) = if upright { ((at - half, 0.0), (at + half, h)) } else { ((0.0, at - half), (w, at + half)) };
        p.map_rect(a, b, |x, y, _| {
            let (u, v) = if upright { ((x - at) / half, y / h) } else { ((y - at) / half, x / h) };
            let c = scale(mix(hex(0x8A6A58), shade, 0.45), (0.80 + 0.30 * noise2(x / h * 24.0, y / h * 24.0)) * (1.0 - 0.25 * u.abs()));
            let c = if (v * 9.0).rem_euclid(1.0) < 0.05 { scale(c, 0.7) } else { c };
            mix(c, mix(warm, CREAM, 0.2), 0.40 * smoothstep(0.90, 1.0, u.abs()))
        });
        for i in 0..46 {
            let r = |k| hash2(i + seed * 5, k);
            let along = (i as f32 + r(1)) / 46.0 * if upright { h } else { w };
            let off = half * (0.9 * (along / h * 7.0 + seed as f32).sin() * 0.5 + (r(2) - 0.5) * 0.9);
            let q = if upright { (at + off, along) } else { (along, at + off) };
            let s = h * 0.013 * (0.7 + 0.6 * r(3));
            let sway = 0.8 * (m.t * 0.8 + i as f32).sin();
            p.limb_px((q.0 - s, q.1), (q.0 + s + sway, q.1 + s * (r(4) - 0.5) * 2.0), s * 0.9, s * 0.2, mix(SAGE, hex(0x3E5E4E), r(5)), 1.0);
        }
    }

    fn passer(&self, p: &mut Paint, x: f32, seed: i32, m: &Moment) {
        let (w, h) = p.size();
        p.eye = Eye { w, h, zoom: 1.0, pan: (0.0, 0.0), at: x / w.max(1.0), mirror: seed % 2 == 0 };
        match seed.rem_euclid(3) {
            0 => {
                // A lamp post.
                p.line((0.0, 0.16), (0.0, 1.1), 0.030, INK, 1.0);
                p.glow((0.0, 0.12), 0.40, self.c[0], 0.7 * warmth(m));
                p.disc((0.0, 0.12), 0.062, mix(self.c[0], CREAM, 0.5), 1.0);
                p.poly(&[(-0.09, 0.07), (0.0, 0.005), (0.09, 0.07)], INK, 1.0);
            }
            1 => {
                for i in 0..12 {
                    // Leaves on the wind.
                    let r = |k| hash2(seed + i * 5, k);
                    let c = (-0.5 + r(1), 0.08 + 0.80 * r(2) + 0.04 * (m.t * 2.0 + r(3) * 6.0).sin());
                    p.oval(c, (0.040, 0.016), r(4) * 6.0 + m.t * 1.5, 1.0, |u, _| mix(pick(&[hex(0xD88A4A), ROSE, SAGE], i), INK, 0.25 * (u + 1.0)));
                }
            }
            _ => {
                p.line((-0.02, -0.1), (0.06, 1.1), 0.050, hex(0x2A2434), 1.0);
                hang((-0.55, 0.05), (0.55, 0.10), 0.10, 9, |q, i| {
                    p.oval((q.0, q.1 + 0.04), (0.030, 0.050), 0.2 * (m.t + i as f32).sin(), 1.0, |_, _| mix(SAGE, hex(0x3E5E4E), hash2(i, 2)));
                });
            }
        }
    }

    /// The pen does not stop at the end of the line.
    fn tie(&self, p: &mut Paint, s: &Set, to: P, _m: &Moment) {
        let cap = s.l.cap * s.put.k;
        let q = thread(s, to);
        for v in q.windows(2) {
            let wob = |u: f32| cap * 0.03 * (u * 23.0 + s.seed as f32).sin();
            let r = (cap * 0.022 * (1.0 + 0.6 * (v[1].1 * PI).sin())).max(0.6);
            p.limb_px((v[0].0.0, v[0].0.1 + wob(v[0].1)), (v[1].0.0, v[1].0.1 + wob(v[1].1)), r, r, mix(self.c[0], CREAM, 0.35), 0.70);
        }
    }

    fn write(&self, p: &mut Paint, s: &Set, _m: &Moment) {
        let cap = s.l.cap * s.put.k;
        let puts: Vec<Put> = vec![s.put; s.l.parts.len()];
        ground(p, s, &puts, NIGHT, mix(NIGHT, CREAM, 0.46));
        let mut tip: Option<P> = None;
        for q in &s.l.parts {
            let (a, b) = q.ends();
            let secs = ((q.last() - q.start) as f32).max(0.0) + 0.16;
            let u = (s.pos - q.start) as f32 / secs + 0.12;
            let pad = cap * 0.12;
            let front = a.0 - pad + (b.0 - a.0 + 2.0 * pad) * u.clamp(0.0, 1.0);
            if u <= 0.0 {
                continue;
            }
            if u < 1.0 {
                tip = Some(s.put.out((front, q.base - (q.base - q.top) * (0.42 + 0.40 * (u * 21.0).sin()))));
            }
            let fresh = 1.0 - smoothstep(0.0, 1.2, (s.pos - q.last()) as f32);
            let c = clearer(s, mix(CREAM, self.c[0], 0.40 * fresh));
            q.draw(p, s.put, s.pos, |d, old| {
                // Slanted strokes: the pen leans a little.
                let on = if u >= 1.0 { 1.0 } else { smoothstep(1.5, -1.5, d.x - (d.v - 0.5) * cap * 0.25 - front) };
                mix(old, c, d.ink(0.15) * on * s.alpha)
            });
        }
        if let Some(t) = tip {
            let r = (cap * 0.04).max(1.0);
            p.limb_px(t, (t.0 + cap * 0.16, t.1 - cap * 0.22), r * 0.4, r * 1.3, INK, s.alpha);
            p.limb_px((t.0 + cap * 0.16, t.1 - cap * 0.22), (t.0 + cap * 0.62, t.1 - cap * 0.85), r * 1.3, r * 1.6, ROSE, s.alpha);
        }
    }

    fn leave(&self, p: &mut Paint, s: &Set, u: f32, m: &Moment) {
        // Ink in water: it swells, curls and thins out.
        let cap = s.l.cap;
        let far = cap * 0.9;
        let k = u.powf(1.3);
        let t = m.t * 0.25;
        for q in s.l.parts.iter().filter(|q| q.start <= s.pos) {
            q.warp(p, s.put, s.pos, far, |x, y| {
                let n = |a: f32, f: f32| noise2(x * f / cap + a, y * f / cap - t + a) - 0.5;
                (x + k * far * (1.1 * n(3.0, 1.1) + 0.5 * n(9.0, 3.0)), y + k * far * (0.30 + 1.1 * n(31.0, 1.1) + 0.5 * n(47.0, 3.0)))
            }, |d, old| {
                let soft = (0.5 + (cap * 0.10 * k - d.sd) / (1.0 + cap * 0.22 * k)).clamp(0.0, 1.0);
                mix(old, mix(CREAM, ROSE, u * 0.7), soft * (1.0 - u).powf(1.4) * s.alpha)
            });
        }
    }

    fn bar(&self, p: &mut Paint, a: P, b: P, u: f32, m: &Moment) {
        // A pencil line, inked as the song goes by.
        let x = a.0 + (b.0 - a.0) * u;
        let warm = self.c[0];
        p.map_rect((a.0, a.1 - 3.0), (b.0, a.1 + 3.0), |i, j, old| {
            let y = a.1 + 1.6 * (noise2(i * 0.05, 3.0) - 0.5);
            let done = i < x;
            mix(old, if done { warm } else { CREAM }, (if done { 1.45 } else { 0.85 } - (j - y).abs()).clamp(0.0, 1.0) * if done { 0.95 } else { 0.40 })
        });
        p.glow_px(x, a.1, 13.0, warm, 0.5 * warmth(m));
        around((x, a.1), (0.0, 0.0), 1, 0.0, |q, _, _| p.limb_px(q, q, 2.4, 2.4, CREAM, 1.0));
    }
}

#[cfg(test)]
mod tests {
    use super::{super::film::rules, Drift};

    rules!("drift", Drift::new);
}
