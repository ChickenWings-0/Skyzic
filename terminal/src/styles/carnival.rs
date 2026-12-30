//! Style 7, "Carnival": Latin, reggae, Afrobeats, Punjabi and every other music
//! made for dancing in the street. One long party, from the parade down to the
//! beach and up to the fair; the words jump in like dancers and burst into confetti.

use super::{
    actor::{self, Body, Hat, Lit, Wear},
    couple::{Eye, P, add},
    film::{Door, Film, Hero, Layer, Look, Moment, Set, Spot, clearer, ground},
    groove::{Groove, Tempo},
    lettering::{Part, Put},
    paint::{Paint, light},
    props::{around, bulbs, bunting, cone, enter, face, hang, heads, lean, pick, shadow, shot, speaker, stars, steam, thread, tones},
};
use crate::renderer::{Rgb, gradient, hash2, hex, mix, noise2, scale, smoothstep};
use std::f32::consts::{PI, TAU};

const NIGHT: Rgb = hex(0x1C0A2A);
const CREAM: Rgb = hex(0xFFF6DE);
const YELLOW: Rgb = hex(0xFFD93B);
const PINK: Rgb = hex(0xF0308A);
const TEAL: Rgb = hex(0x12B8AC);
const ORANGE: Rgb = hex(0xFF7A2A);
const RED: Rgb = hex(0xE0303A);
const BLUE: Rgb = hex(0x2F6AE0);
const GREEN: Rgb = hex(0x2FB65A);
const GOLD: Rgb = hex(0xF4B83A);
const PARTY: [Rgb; 7] = [PINK, YELLOW, TEAL, ORANGE, hex(0x8A4AE0), GREEN, BLUE];

/// Top and foot of the sky, the light, shade, and the ground.
const MOODS: [[Rgb; 5]; 3] = [
    // Noon, golden hour, night.
    [hex(0x1E8ACC), hex(0x9ADCE0), hex(0xFFF2B0), hex(0x3A4A8A), hex(0xC8905A)],
    [hex(0x5A3A9A), hex(0xFF9A5A), hex(0xFFD070), hex(0x5A2A6A), hex(0xB0644A)],
    [hex(0x120E3A), hex(0x5A2A7A), hex(0xFFC05A), hex(0x1E1440), hex(0x5A3A5A)],
];

const PARADE: usize = 0;
const BEACH: usize = 1;
const SALSA: usize = 2;
const BRASS: usize = 3;
const MARKET: usize = 4;
const LANTERNS: usize = 5;
const DRUMS: usize = 6;
const MASKS: usize = 7;
const FAIR: usize = 8;
const BUS: usize = 9;
const FIRE: usize = 10;

/// The map of the party: the hill, the streets, the shore.
const TOWN: [Spot; 12] = [
    Spot { name: "parade", at: (0, 1), shots: &[shot(0.0, 0.50, 1.0), shot(0.0, 0.54, 1.18), shot(0.12, 0.46, 1.08)], doors: &[] },
    Spot { name: "beach", at: (0, 2), shots: &[shot(0.0, 0.50, 1.0), shot(0.14, 0.52, 1.14), shot(-0.12, 0.48, 1.06)], doors: &[Door { to: DRUMS, at: (0.62, 0.715), size: (0.120, 0.120), round: true }] },
    Spot { name: "salsa", at: (1, 1), shots: &[shot(0.0, 0.50, 1.0), shot(-0.08, 0.54, 1.18), shot(0.12, 0.48, 1.08)], doors: &[] },
    Spot { name: "brass", at: (2, 1), shots: &[shot(0.0, 0.50, 1.0), shot(0.10, 0.50, 1.16), shot(-0.12, 0.48, 1.06)], doors: &[Door { to: BUS, at: (0.655, 0.270), size: (0.118, 0.118), round: true }] },
    Spot { name: "market", at: (3, 1), shots: &[shot(0.0, 0.50, 1.0), shot(-0.10, 0.54, 1.16), shot(0.12, 0.48, 1.06)], doors: &[] },
    Spot { name: "lanterns", at: (1, 0), shots: &[shot(0.0, 0.50, 1.0), shot(-0.08, 0.52, 1.14), shot(0.12, 0.46, 1.06)], doors: &[] },
    Spot { name: "drums", at: (1, 2), shots: &[shot(0.0, 0.50, 1.0), shot(0.10, 0.54, 1.14), shot(-0.12, 0.48, 1.06)], doors: &[] },
    Spot { name: "masks", at: (4, 1), shots: &[shot(0.0, 0.50, 1.0), shot(0.12, 0.46, 1.16), shot(-0.12, 0.52, 1.06)], doors: &[Door { to: FIRE, at: (0.350, 0.375), size: (0.070, 0.042), round: true }] },
    Spot { name: "fair", at: (2, 0), shots: &[shot(0.0, 0.50, 1.0), shot(0.12, 0.46, 1.14), shot(-0.12, 0.52, 1.06)], doors: &[] },
    Spot { name: "bus", at: (5, 1), shots: &[shot(0.0, 0.50, 1.0), shot(0.10, 0.52, 1.12), shot(-0.10, 0.46, 1.05)], doors: &[] },
    Spot { name: "fire", at: (2, 2), shots: &[shot(0.0, 0.50, 1.0), shot(0.0, 0.52, 1.16), shot(0.12, 0.46, 1.06)], doors: &[] },
    Spot { name: "finale", at: (3, 0), shots: &[shot(0.0, 0.50, 1.0), shot(0.0, 0.46, 1.14), shot(-0.10, 0.54, 1.06)], doors: &[] },
];

/// What the leader wears or holds in some scenes.
const PLUME: usize = 1;
const TRUMPET: usize = 2;
const PAN: usize = 3;
const LANTERN: usize = 4;
const STICKS: usize = 5;
const BALLOONS: usize = 6;
const POI: usize = 7;

pub struct Carnival {
    seed: i32,
    mood: [f32; 3],
    c: [Rgb; 5],
}

/// Bodies move more the faster the song is.
fn dance(m: &Moment, k: i32) -> Body {
    let beat = m.g.beat + k as f32 * 0.5;
    match m.g.step {
        0 => actor::disco(beat, 0.8),
        1 => if k % 2 == 0 { actor::samba(m.g.beat * 0.5, 1.0) } else { actor::disco(beat, 1.0) },
        2 => actor::bhangra(m.g.beat, 0.95, k % 2 == 0),
        _ => if k % 2 == 0 { actor::jump(m.g.beat, 0.8) } else { actor::bhangra(m.g.beat, 1.1, false) },
    }
}

fn wear(k: i32) -> Wear {
    let c = pick(&PARTY, k * 3 + 1);
    let skirt = k.rem_euclid(2) == 0;
    Wear {
        skin: pick(&[hex(0x7A4A30), hex(0xC88A60), hex(0x5A3422), hex(0xE0AA80), hex(0xA06840)], k),
        top: c,
        legs: if skirt { scale(c, 0.85) } else { pick(&[CREAM, hex(0x3A4A8A), hex(0xE8D0A0)], k) },
        hair: pick(&[hex(0x20141A), hex(0x4A2A1A), YELLOW, hex(0x20141A)], k / 2),
        shoe: pick(&[CREAM, GOLD, RED], k),
        trim: pick(&[YELLOW, CREAM, TEAL], k),
        loose: 1.05,
        hat: pick(&[Hat::Long, Hat::Brim, Hat::Bun, Hat::None, Hat::Long], k),
        coat: if skirt { (0.20, 0.110) } else { (0.05, 0.012) },
    }
}

/// Paper in the air, tumbling down.
fn confetti(p: &mut Paint, m: &Moment, n: i32, k: f32) {
    let (a, b) = p.eye.span();
    for i in 0..n {
        let r = |k| hash2(i, k + 200);
        let u = (m.t * (0.10 + 0.12 * r(1)) + r(2)).fract();
        let q = (a + (b - a) * r(3) + 0.05 * (m.t * 1.3 + r(4) * 9.0).sin(), -0.05 + 1.1 * u);
        let turn = (m.t * (3.0 + 4.0 * r(5)) + r(6) * 6.0).sin();
        p.line((q.0 - 0.008, q.1 - 0.005 * turn), (q.0 + 0.008, q.1 + 0.005 * turn), 0.004 + 0.007 * turn.abs(), pick(&PARTY, i), k);
    }
}

/// A burst in the sky for every few beats.
fn fireworks(p: &mut Paint, m: &Moment, n: i32, at: P, size: P) {
    for i in 0..n {
        let clock = m.g.beat * 0.25 + i as f32 / n as f32;
        let (u, round) = (clock.fract(), clock.floor() as i32);
        let r = |k| hash2(round * 11 + i * 3 + m.seed, k);
        let c = (at.0 + size.0 * (2.0 * r(1) - 1.0), at.1 + size.1 * (2.0 * r(2) - 1.0));
        let tone = pick(&PARTY, round + i * 2);
        let far = (0.10 + 0.10 * r(3)) * (1.0 - (1.0 - u).powi(3));
        let k = (1.0 - u).powf(1.4);
        around(c, (far, far), 14, r(4) * 3.0, |q, a, _| {
            let fall = 0.06 * u * u;
            let q = (q.0, q.1 + fall);
            let from = (c.0 + a.cos() * far * 0.72, c.1 + a.sin() * far * 0.72 + fall * 0.6);
            p.line(from, q, 0.004, mix(tone, CREAM, 0.3), k);
            p.disc(q, 0.006, CREAM, k);
        });
    }
}

fn palm(p: &mut Paint, at: P, tall: f32, t: f32, c: Rgb, leaf: Rgb) {
    let top = (at.0 + 0.16 * tall + 0.012 * t.sin(), at.1 - tall);
    let mid = (at.0 + 0.02 * tall, at.1 - tall * 0.5);
    p.limb(at, mid, 0.030 * tall, 0.022 * tall, c, 1.0);
    p.limb(mid, top, 0.022 * tall, 0.015 * tall, c, 1.0);
    for k in 0..9 {
        let (s, co) = (PI + PI * k as f32 / 8.0).sin_cos();
        let mid = (top.0 + co * 0.22 * tall, top.1 + s * 0.13 * tall - 0.03 * tall);
        let tip = (top.0 + co * 0.38 * tall, top.1 + s * 0.02 * tall + 0.17 * tall * co.abs() + 0.01 * (t * 1.3 + k as f32).sin());
        let c = scale(leaf, 0.8 + 0.05 * k as f32);
        p.limb(top, mid, 0.012 * tall, 0.034 * tall, c, 1.0);
        p.limb(mid, tip, 0.034 * tall, 0.002, c, 1.0);
    }
}

/// A horn: a tube along `q` that widens to its bell.
fn horn(p: &mut Paint, q: &[P], r0: f32, r1: f32, c: Rgb) {
    let n = (q.len() - 1) as f32;
    let r = |i: usize| r0 + (r1 - r0) * (i as f32 / n).powi(3);
    for (grow, tone) in [(0.005, hex(0x3A1A1A)), (0.0, c)] {
        for i in 0..q.len() - 1 {
            p.limb(q[i], q[i + 1], r(i) + grow, r(i + 1) + grow, tone, 1.0);
        }
    }
    for i in 0..q.len() - 1 {
        let up = r(i) * 0.4;
        p.line((q[i].0, q[i].1 - up), (q[i + 1].0, q[i + 1].1 - up), 0.004, CREAM, 0.7);
    }
}

impl Carnival {
    pub fn new() -> Self {
        Self { seed: 0, mood: [0.0, 1.0, 0.0], c: MOODS[1] }
    }

    fn lit(&self, side: f32) -> Lit {
        Lit { edge: NIGHT, rim: ((side, -0.6), self.c[2], 0.85), veil: (self.c[3], 0.10) }
    }

    fn sky(&self, p: &mut Paint, line: f32) {
        let s = [self.c[0], mix(self.c[0], self.c[1], 0.55), self.c[1]];
        let (light_, k) = (self.c[2], 0.22);
        p.wash(|x, y, _| mix(gradient(&s, (y / line).clamp(0.0, 1.0)), light_, k * smoothstep(0.58, 0.75, noise2(x * 1.7, y * 6.0))));
    }

    fn dark(&self) -> f32 {
        self.mood[2]
    }

    /// Painted houses, wall to wall, with shutters and balconies.
    #[allow(clippy::too_many_arguments)]
    fn houses(&self, p: &mut Paint, m: &Moment, base: f32, tall: f32, wide: f32, k: f32, seed: i32) {
        let (a, b) = p.eye.span();
        let (shade, lamp, night) = (self.c[3], self.c[2], self.dark());
        let bars = &m.g.bars;
        p.patch((a, base - tall * 1.25), (b, base), |x, y, old| {
            let i = (x / wide).floor();
            let n = i as i32 + seed;
            let top = base - tall * (0.80 + 0.40 * hash2(n, 3));
            if y < top {
                return old;
            }
            let wall = pick(&[hex(0xF0A0A0), hex(0xF4D070), hex(0x7AC8C0), hex(0xF09050), hex(0xA8C878), hex(0x9AA8E0), hex(0xF0C0D0)], n * 3);
            let u = (x / wide - i) * 2.0;
            let (cu, v) = (u.floor(), (y - top - 0.030) / 0.185);
            let (du, dv) = (u - cu - 0.5, v - v.floor());
            let edge = (x / wide - i).min(1.0 - x / wide + i) < 0.012;
            let c = if y < top + 0.022 || edge {
                mix(wall, CREAM, 0.6)
            } else if v > 0.0 && (0.16..0.78).contains(&dv) && du.abs() < 0.20 {
                let on = bars[((hash2(n, cu as i32 + v.floor() as i32 * 3) * 50.0) as usize).min(63)];
                if du.abs() < 0.010 { CREAM } else { mix(hex(0x3A5A7A), lamp, (0.20 + 0.75 * night) * (0.35 + 0.65 * on)) }
            } else if v > 0.0 && (0.16..0.78).contains(&dv) && du.abs() < 0.33 {
                let slat = (y * 70.0).rem_euclid(1.0) < 0.4;
                scale(pick(&[hex(0x2A7A6A), hex(0x3A5AA0), hex(0x9A3A3A)], n), if slat { 0.75 } else { 1.0 })
            } else if v > 0.0 && (0.80..0.90).contains(&dv) && du.abs() < 0.36 {
                if (x * 60.0).rem_euclid(1.0) < 0.4 || dv < 0.82 { hex(0x2A2030) } else { wall }
            } else {
                scale(wall, 0.92 + 0.10 * noise2(x * 9.0, y * 9.0))
            };
            mix(c, shade, k + 0.42 * night)
        });
    }

    fn street(&self, p: &mut Paint, line: f32) {
        let (c, shade) = (self.c[4], self.c[3]);
        p.land(|_| line, |x, y, d| {
            let z = 0.16 / (d + 0.04);
            let (u, v) = (x * z * 7.0 + 0.5 * ((z * 9.0).floor() as i32 % 2) as f32, z * 9.0);
            let stone = if u.rem_euclid(1.0) < 0.10 || v.fract() < 0.14 { 0.72 } else { 0.94 + 0.12 * hash2(u.floor() as i32, v.floor() as i32) };
            scale(mix(c, shade, (d * 2.2).min(0.6)), 1.0 + (stone - 1.0) * smoothstep(2.6, 1.0, z) + 0.05 * noise2(x * 20.0, y * 20.0))
        });
    }

    fn sea(&self, p: &mut Paint, m: &Moment, line: f32) {
        let (sky, glint) = (mix(self.c[1], hex(0x1AA0B0), 0.60), self.c[2]);
        p.patch((-9.0, line), (9.0, line + 0.17), |x, y, _| {
            let d = y - line;
            let w = (1.0 / (d + 0.03) * 1.6 + x * 5.0 + m.t * 1.1).sin() * (x * 11.0 - m.t * 0.7 + 30.0 * d).sin();
            let c = mix(sky, mix(self.c[0], hex(0x0E5A7A), 0.5), d * 5.0);
            light(c, glint, 0.34 * smoothstep(0.55, 0.95, w))
        });
    }

    // ---- the scenes

    fn parade(&self, l: Layer, p: &mut Paint, m: &Moment) {
        let line = 0.70;
        match l {
            Layer::Sky => self.sky(p, 0.8),
            Layer::Far => self.houses(p, m, line + 0.01, 0.46, 0.34, 0.16, 3),
            Layer::Base => {
                self.street(p, line);
                bunting(p, m, (-1.7, 0.05), (0.0, 0.09), 0.055, 13, &PARTY, 0.021);
                bunting(p, m, (0.0, 0.09), (1.7, 0.05), 0.055, 13, &PARTY, 0.021);
            }
            Layer::Things => {
                for (x, y, s, k) in [(-0.70, 0.865, 0.50, 1), (0.70, 0.865, 0.50, 2), (0.42, 0.835, 0.44, 5)] {
                    shadow(p, (x, y), 0.14, 0.5);
                    let w = Wear { hat: Hat::Plume, hair: pick(&PARTY, m.seed + k), trim: pick(&PARTY, m.seed + k + 3), top: pick(&PARTY, m.seed + k * 2), coat: (0.10, 0.05), ..wear(m.seed + k) };
                    actor::draw(p, (x, y), s, &actor::samba(m.g.beat * 0.5 + 0.12 * k as f32, 1.0), &w, &self.lit(if x < 0.0 { 1.0 } else { -1.0 }));
                }
            }
            Layer::Glaze => confetti(p, m, 46, 0.9),
        }
    }

    fn beach(&self, l: Layer, p: &mut Paint, m: &Moment) {
        let line = 0.60;
        let sun = (-0.75, 0.50);
        // Hills of an island.
        let hill = |x: f32| line - 0.10 * noise2(x * 1.5 + 2.0, 3.0) + 0.02;
        match l {
            Layer::Sky => {
                self.sky(p, line);
                stars(p, m, 0.4 * self.dark(), 40, CREAM);
            }
            Layer::Far => {}
            Layer::Base => {
                p.glow(sun, 0.50, self.c[2], 0.45);
                self.sea(p, m, line);
                p.wash(|x, y, c| if y < line && y > hill(x) { mix(self.c[3], self.c[1], 0.45) } else { c });
                p.land(|x| 0.735 + 0.012 * (x * 4.0 + m.t * 0.5).sin(), |x, y, d| {
                    let c = mix(mix(hex(0xF4D8A0), self.c[4], 0.25), self.c[3], 0.15 + 0.35 * self.dark());
                    if d < 0.012 { mix(c, CREAM, 0.7) } else { scale(c, 0.90 + 0.16 * noise2(x * 14.0, y * 30.0)) }
                });
            }
            Layer::Things => {
                // It sets behind the island, so words keep off it.
                let r = 0.085;
                p.patch((sun.0 - r, sun.1 - r), (sun.0 + r, line), |x, y, c| if (x - sun.0).hypot(y - sun.1) < r && y < hill(x) { mix(self.c[2], CREAM, 0.4) } else { c });
                palm(p, (1.06, 0.90), 0.74, m.t, hex(0x7A4A34), mix(GREEN, hex(0x1A5A4A), 0.4));
                // Three stacks of loudspeakers, painted by hand.
                for (i, (x, w, top)) in [(0.30f32, 0.13f32, 0.50f32), (0.62, 0.165, 0.30), (0.92, 0.12, 0.54)].into_iter().enumerate() {
                    let pop = enter(m, i as f32);
                    let y1 = 0.885;
                    let top = y1 - (y1 - top) * pop;
                    shadow(p, (x, y1), w * 1.2, 0.5);
                    p.slab((x - w, top), (x + w, y1), 0.010, 1.0, |_, y| {
                        let band = ((y - top) * 9.0).floor() as i32 % 3;
                        if (y - top) < 0.045 { [GREEN, YELLOW, RED][((y - top) / 0.015) as usize % 3] } else { scale(hex(0x7A3A2A), 0.9 + 0.08 * band as f32) }
                    });
                    let kick = 0.8 * m.g.kick;
                    if i == 1 {
                        speaker(p, (x, 0.715), 0.128, kick, YELLOW);
                        speaker(p, (x - 0.075, top + 0.130), 0.062, m.g.snare, YELLOW);
                        speaker(p, (x + 0.075, top + 0.130), 0.062, m.g.snare, YELLOW);
                        for k in 0..5 {
                            p.disc((x - 0.11 + 0.055 * k as f32, top + 0.222), 0.013, hex(0x3A3A44), 1.0);
                        }
                    } else {
                        speaker(p, (x, 0.770), w * 0.78, kick, YELLOW);
                        speaker(p, (x, 0.612), w * 0.55, m.g.snare, YELLOW);
                    }
                }
            }
            Layer::Glaze => {}
        }
    }

    fn salsa(&self, l: Layer, p: &mut Paint, m: &Moment) {
        let line = 0.74;
        match l {
            Layer::Sky => self.sky(p, 0.8),
            Layer::Far => {}
            Layer::Base => {
                self.houses(p, m, line + 0.01, 0.66, 0.46, 0.10, m.seed % 5);
                self.street(p, line);
            }
            Layer::Things => {
                let c = [CREAM, self.c[2], CREAM];
                bulbs(p, m, (-1.7, 0.02), (0.1, 0.05), 0.040, 12, &c, 0.010);
                bulbs(p, m, (0.1, 0.05), (1.7, 0.02), 0.040, 12, &c, 0.010);
                // An old car at the kerb.
                let (x, y) = (0.76, 0.875);
                let q = |a: f32, b: f32| (x + a, y + b - 0.005 * m.g.kick);
                let paint = pick(&[TEAL, PINK, hex(0x4A8AE0)], m.seed);
                shadow(p, (x, y + 0.03), 0.42, 0.6);
                p.blob(&[q(-0.21, -0.11), q(-0.14, -0.215), q(0.08, -0.225), q(0.17, -0.11)], paint, 1.0);
                p.poly(&[q(-0.150, -0.120), q(-0.105, -0.195), q(-0.030, -0.200), q(-0.030, -0.120)], hex(0x2A4A6A), 1.0);
                p.poly(&[q(-0.010, -0.120), q(-0.010, -0.200), q(0.065, -0.200), q(0.125, -0.120)], hex(0x2A4A6A), 1.0);
                p.slab(q(-0.36, -0.125), q(0.35, 0.0), 0.045, 1.0, |_, j| mix(mix(paint, CREAM, 0.25), scale(paint, 0.55), (j - y + 0.125) * 8.0));
                p.line(q(-0.34, -0.055), q(0.33, -0.055), 0.010, CREAM, 0.95);
                for a in [-0.22, 0.21] {
                    p.disc(q(a, 0.0), 0.066, hex(0x1A1420), 1.0);
                    p.disc(q(a, 0.0), 0.044, CREAM, 1.0);
                    p.disc(q(a, 0.0), 0.026, hex(0xB8BCC8), 1.0);
                }
                p.disc(q(-0.345, -0.085), 0.024, CREAM, 1.0);
                p.slab(q(-0.375, -0.025), q(-0.29, 0.0), 0.008, 1.0, |_, _| hex(0xD8DCE8));
                // The partner; they hold each other by one hand.
                let h = self.hero(SALSA, m).unwrap();
                let mine = add(h.at, (h.body.hands[1].0 * h.size, h.body.hands[1].1 * h.size));
                let (at, s) = ((h.at.0 + 0.27, 0.900), 0.60);
                let step = actor::samba(m.g.beat * 0.5 + 0.5, 0.9);
                let hold = ((mine.0 - at.0) / s, (mine.1 - at.1) / s);
                let b = Body { hands: [hold, (0.24, -0.78 + 0.08 * (m.g.beat * PI).sin())], look: -0.8, ..step };
                shadow(p, at, 0.15, 0.5);
                let w = Wear { hat: Hat::Bun, coat: (0.24, 0.17), top: RED, legs: hex(0xB87850), trim: YELLOW, ..wear(m.seed * 2 + 2) };
                actor::draw(p, at, s, &b, &w, &self.lit(-0.8));
            }
            Layer::Glaze => {}
        }
    }

    fn brass(&self, l: Layer, p: &mut Paint, m: &Moment) {
        let line = 0.72;
        match l {
            Layer::Sky => self.sky(p, 0.8),
            Layer::Far => self.houses(p, m, line + 0.01, 0.54, 0.42, 0.22, 8),
            Layer::Base => {
                self.street(p, line);
                for i in 0..5 {
                    // Balloons tied to the lamps far behind.
                    let x = -1.4 + 0.7 * i as f32;
                    p.bar((x - 0.006, 0.40), (x + 0.006, line), hex(0x2A2030), 1.0);
                    p.disc((x, 0.395), 0.020, mix(self.c[2], CREAM, 0.4), 1.0);
                }
            }
            Layer::Things => {
                // The tuba: its bell looks at you.
                let (x, y, s) = (0.56, 0.905, 0.66);
                let puff = m.g.bass;
                let b = actor::play(m.g.beat, 0.9, (-0.10, -0.46), (0.05, -0.55));
                shadow(p, (x, y), 0.17, 0.5);
                actor::draw(p, (x, y), s, &b, &Wear { hat: Hat::Cap, top: RED, trim: GOLD, hair: RED, coat: (0.08, 0.02), legs: CREAM, ..wear(m.seed + 3) }, &self.lit(-1.0));
                let to = |q: P| (x + (q.0 + b.hip.0) * s, y + q.1 * s);
                let loop_: Vec<P> = [(-0.045, -0.78), (-0.13, -0.66), (-0.14, -0.46), (-0.04, -0.36), (0.09, -0.40), (0.14, -0.55), (0.145, -0.78), (0.145, -0.90)].iter().map(|q| to(*q)).collect();
                horn(p, &super::couple::smooth(&loop_)[..(loop_.len() - 1) * 6 + 1], 0.013, 0.046, GOLD);
                let c = (0.655, 0.270);
                p.disc(c, 0.140 + 0.008 * puff, hex(0x3A1A1A), 1.0);
                p.oval(c, (0.134 + 0.008 * puff, 0.134 + 0.008 * puff), 0.0, 1.0, |u, v| {
                    let d = u.hypot(v);
                    if d > 0.88 { mix(GOLD, CREAM, 0.5 - 0.5 * v) } else { mix(hex(0x5A2A0A), mix(GOLD, hex(0xC87A1A), 0.4 + 0.4 * v), smoothstep(0.10, 0.88, d)) }
                });
                // The trombone and its slide.
                let (x, y, s) = (-0.66, 0.895, 0.62);
                let slide = 0.5 + 0.5 * (m.g.beat * PI).sin();
                let b = actor::play(m.g.beat + 0.5, 0.9, (-0.16 - 0.13 * slide, -0.62), (0.04, -0.66));
                shadow(p, (x, y), 0.17, 0.5);
                actor::draw(p, (x, y), s, &b, &Wear { hat: Hat::Cap, top: RED, trim: GOLD, hair: RED, coat: (0.08, 0.02), legs: CREAM, ..wear(m.seed + 5) }, &self.lit(1.0));
                let to = |q: P| (x + (q.0 + b.hip.0) * s, y + q.1 * s);
                let end = -0.18 - 0.13 * slide;
                p.path(&[to((-0.01, -0.735)), to((end, -0.66)), to((end - 0.01, -0.625)), to((0.10, -0.690))], 0.011, GOLD, 1.0);
                horn(p, &[to((0.10, -0.690)), to((0.02, -0.72)), to((-0.10, -0.775)), to((-0.20, -0.825)), to((-0.25, -0.850))], 0.007, 0.052, GOLD);
            }
            Layer::Glaze => {
                for i in 0..6 {
                    let u = (m.g.beat * 0.25 + i as f32 / 6.0).fract();
                    p.ring((0.655, 0.27), 0.13 + 0.40 * u, 0.006, CREAM, 0.25 * (1.0 - u) * (i % 3 == 0) as i32 as f32);
                }
                confetti(p, m, 22, 0.8);
            }
        }
    }

    fn market(&self, l: Layer, p: &mut Paint, m: &Moment) {
        let line = 0.78;
        match l {
            Layer::Sky => self.sky(p, 0.8),
            Layer::Far => self.houses(p, m, line, 0.52, 0.38, 0.30, 12),
            Layer::Base => {
                self.street(p, line);
                for i in 0..3 {
                    // Awnings across the lane, far off.
                    p.poly(&[(-1.8 + 0.5 * i as f32, 0.60), (-1.5 + 0.5 * i as f32, 0.60), (-1.46 + 0.5 * i as f32, 0.66), (-1.84 + 0.5 * i as f32, 0.66)], mix(pick(&PARTY, i), self.c[3], 0.35), 1.0);
                }
            }
            Layer::Things => {
                for (i, x) in [0.62f32, -0.96].into_iter().enumerate() {
                    let i = i as i32;
                    let (w, top) = (0.36, 0.365);
                    for s in [-w + 0.02, w - 0.02] {
                        p.bar((x + s - 0.010, top), (x + s + 0.010, 0.90), hex(0x7A4A34), 1.0);
                    }
                    let (a, b) = (pick(&PARTY, i * 2 + m.seed), CREAM);
                    let sway = 0.006 * (m.t * 1.1 + i as f32).sin();
                    p.patch((x - w - 0.05, top - 0.06), (x + w + 0.05, top + 0.09), |u, v, old| {
                        let k = (v - top + 0.05) / 0.10;
                        let half = w - 0.02 + 0.05 * k;
                        if (u - x).abs() > half || k < 0.0 { return old }
                        let stripe = ((u - x) / half * 4.5).floor();
                        let hem = 1.0 + 0.22 * (((u - x) / half * 4.5).fract().abs() * PI).sin() + sway * 9.0;
                        if k > hem { old } else { scale(if stripe as i32 % 2 == 0 { a } else { b }, 1.05 - 0.25 * k) }
                    });
                    // Fruit in heaps on a slanted table.
                    p.poly(&[(x - w + 0.02, 0.690), (x + w - 0.02, 0.690), (x + w + 0.02, 0.905), (x - w - 0.02, 0.905)], hex(0x8A5638), 1.0);
                    for k in 0..4 {
                        let c = [ORANGE, GREEN, RED, YELLOW, PINK][((k + i * 2 + m.seed) as usize) % 5];
                        let cx = x - w * 0.70 + w * 0.47 * k as f32;
                        for j in 0..9 {
                            let row = if j < 4 { 0 } else if j < 7 { 1 } else { 2 };
                            let col = [0.0, 1.0, 2.0, 3.0, 0.5, 1.5, 2.5, 1.0, 2.0][j as usize] - 1.5;
                            let q = (cx + col * 0.036, 0.685 - 0.028 * row as f32);
                            p.disc(q, 0.021, scale(c, 0.80 + 0.10 * row as f32), 1.0);
                            p.disc((q.0 - 0.006, q.1 - 0.007), 0.006, mix(c, CREAM, 0.6), 1.0);
                        }
                    }
                    p.bar((x - w - 0.01, 0.700), (x + w + 0.01, 0.722), hex(0xB87A4A), 1.0);
                }
                // The pan sits on a fire.
                p.slab((-0.36, 0.735), (0.16, 0.905), 0.012, 1.0, |_, y| mix(hex(0x5A5A68), hex(0x24242E), (y - 0.735) * 6.0));
                for i in 0..7 {
                    let x = -0.30 + 0.065 * i as f32;
                    let f = 0.030 + 0.020 * (m.t * 9.0 + i as f32 * 2.0).sin() + 0.030 * m.g.kick;
                    p.limb((x, 0.735), (x + 0.004, 0.735 - f), 0.014, 0.003, mix(ORANGE, YELLOW, 0.4), 1.0);
                }
            }
            Layer::Glaze => {
                p.glow((-0.10, 0.72), 0.34, ORANGE, 0.35 + 0.25 * m.g.lamp);
                steam(p, (-0.10, 0.62), m, 0.34, CREAM, 0.16);
            }
        }
    }

    fn lanterns(&self, l: Layer, p: &mut Paint, m: &Moment) {
        let line = 0.66;
        let deep = [hex(0x0E1238), hex(0x2A2060), hex(0x6A3A7A), hex(0xC86A6A)];
        match l {
            Layer::Sky => {
                p.wash(|_, y, _| gradient(&deep, (y / line).clamp(0.0, 1.0).powf(1.3)));
                stars(p, m, 0.45, 70, CREAM);
            }
            Layer::Far => {
                for i in 0..30 {
                    // Far lanterns are only sparks.
                    let r = |k| hash2(i, k + 20);
                    let u = (r(1) + m.t * (0.008 + 0.010 * r(2))).fract();
                    let q = (-1.8 + 3.6 * r(3) + 0.03 * (m.t * 0.3 + r(4) * 9.0).sin(), 0.62 - 0.62 * u);
                    let s = 0.006 + 0.010 * r(5);
                    p.glow(q, s * 5.0, ORANGE, 0.45);
                    p.limb((q.0, q.1 - s * 0.5), (q.0, q.1 + s * 0.5), s, s * 0.8, hex(0xFFC070), 1.0);
                }
                p.wash(|x, y, c| if y < line && y > line - 0.045 - 0.12 * noise2(x * 1.6 + 7.0, 2.0) { hex(0x241A48) } else { c });
            }
            Layer::Base => {
                p.mirror(line, m.t * 0.7, 0.9, |_, d, crest, c| light(mix(hex(0x161440), c, 0.78 * (1.0 - d * 0.8)), hex(0xFFB060), crest * 0.10));
                p.land(|_| 0.865, |x, _, d| {
                    // The planks of a pier.
                    let z = 0.2 / (d + 0.06);
                    scale(mix(hex(0x7A5048), hex(0x3A2838), d * 5.0), if (x * z * 4.0).rem_euclid(1.0) < 0.07 { 0.6 } else { 0.95 })
                });
            }
            Layer::Things => {
                for (i, (x, y, s)) in [(0.52f32, 0.22f32, 0.090f32), (0.86, 0.44, 0.072), (-0.86, 0.26, 0.082), (0.30, 0.50, 0.052)].into_iter().enumerate() {
                    // Large paper lanterns drift close by.
                    let c = (x + 0.020 * (m.t * 0.4 + i as f32 * 2.0).sin(), y + 0.014 * (m.t * 0.5 + i as f32).sin());
                    let glow = 0.7 + 0.3 * m.g.bars[i * 12 + 4];
                    let q = |u: f32, v: f32| (c.0 + u * s, c.1 + v * s);
                    p.poly_by(&[q(-0.62, -1.0), q(0.62, -1.0), q(0.82, 0.2), q(0.55, 0.95), q(-0.55, 0.95), q(-0.82, 0.2)], 1.0, |_, v| gradient(&[hex(0xE86A3A), hex(0xFFA850), hex(0xFFF0B0)], ((v - c.1) / s * 0.5 + 0.5) * glow));
                    for u in [-0.35, 0.35] {
                        p.line(q(u * 0.85, -1.0), q(u, 0.95), 0.003, hex(0xB84A2A), 0.8);
                    }
                    p.line(q(-0.55, 0.97), q(0.55, 0.97), 0.007, hex(0x8A3A24), 1.0);
                }
            }
            Layer::Glaze => {
                for (x, y) in [(0.52, 0.24), (0.86, 0.46), (-0.86, 0.28)] {
                    p.glow((x, y), 0.26, ORANGE, 0.26 + 0.12 * m.g.bass);
                }
            }
        }
    }

    fn drums(&self, l: Layer, p: &mut Paint, m: &Moment) {
        let line = 0.70;
        match l {
            Layer::Sky => p.wash(|x, y, _| {
                // Rays turn behind the drums.
                let (dx, dy) = (x - 0.10, y - 0.72);
                let k = ((dy.atan2(dx) / TAU + m.g.beat * 0.010) * 18.0).rem_euclid(1.0);
                let c = mix(self.c[0], self.c[1], smoothstep(0.0, 0.9, y));
                mix(c, self.c[2], 0.20 * (smoothstep(0.20, 0.26, k) - smoothstep(0.70, 0.76, k)))
            }),
            Layer::Far => {
                for i in 0..6 {
                    palm(p, (-1.7 + 0.62 * i as f32, line + 0.02), 0.36 + 0.10 * hash2(i, 3), m.t * 0.7 + i as f32, scale(self.c[3], 0.8), mix(self.c[3], GREEN, 0.25));
                }
            }
            Layer::Base => p.land(|_| line, |x, y, d| scale(mix(mix(hex(0xF0C888), self.c[4], 0.4), self.c[3], d * 1.2 + 0.25 * self.dark()), 0.92 + 0.14 * noise2(x * 12.0, y * 26.0))),
            Layer::Things => {
                // Tall drums with cords; each head has its own band of sound.
                for (i, (x, y, r, h)) in [(-0.84f32, 0.865f32, 0.115f32, 0.27f32), (0.66, 0.865, 0.125, 0.30), (0.98, 0.885, 0.115, 0.24)].into_iter().enumerate() {
                    let v = m.g.bars[i * 14 + 3];
                    let pop = enter(m, i as f32);
                    let top = y - h * pop;
                    let c = pick(&PARTY, i as i32 * 2 + m.seed);
                    shadow(p, (x, y + 0.01), r * 1.3, 0.5);
                    p.poly_by(&[(x - r, top), (x + r, top), (x + r * 0.62, y), (x - r * 0.62, y)], 1.0, |u, _| mix(mix(c, CREAM, 0.15), scale(c, 0.45), ((u - x) / r * 0.5 + 0.5).clamp(0.0, 1.0)));
                    for k in 0..6 {
                        let u = -1.0 + 0.4 * k as f32;
                        p.path(&[(x + u * r, top), (x + (u + 0.2) * r * 0.82, top + h * 0.5), (x + (u + 0.4).min(1.0) * r, top)], 0.006, CREAM, 0.95);
                    }
                    p.oval((x, top), (r, r * 0.30), 0.0, 1.0, |a, b| {
                        let d = a.hypot(b);
                        if d > 0.90 { hex(0x7A3A24) } else { mix(hex(0xF4E0C0), hex(0xD8B080), 0.5 + 0.5 * (d * 16.0 - m.t * 22.0).sin() * v) }
                    });
                }
            }
            Layer::Glaze => {}
        }
    }

    fn masks(&self, l: Layer, p: &mut Paint, m: &Moment) {
        match l {
            Layer::Sky | Layer::Far => {}
            Layer::Base => {
                let (a, b) = (mix(hex(0x5A1E6A), self.c[3], 0.35), mix(hex(0x2A1244), self.c[3], 0.35));
                p.wash(|x, y, _| {
                    // Silk with a pattern of diamonds.
                    let (u, v) = ((x + y * 0.6) * 5.0, (x - y * 0.6) * 5.0);
                    let on = (u.floor() as i32 + v.floor() as i32) % 2 == 0;
                    let fold = 0.85 + 0.22 * (x * 9.0 + 0.5 * (y * 4.0).sin()).sin();
                    scale(mix(a, b, if on { 0.35 } else { 0.85 }), fold)
                });
                self.street(p, 0.88);
            }
            Layer::Things => {
                // A giant mask, with a crown of feathers that beat time.
                let c = (0.52, 0.42 + 0.008 * (m.g.beat * PI).sin());
                let pop = enter(m, 0.0);
                for i in 0..15 {
                    let k = i as f32 / 14.0 * 2.0 - 1.0;
                    let a = k * 1.35 + 0.03 * (m.g.beat * PI + i as f32).sin();
                    let long = (0.40 - 0.09 * k * k + 0.03 * m.g.bars[i * 4]) * pop;
                    let from = (c.0 + a.sin() * 0.14, c.1 - 0.06 - a.cos() * 0.05);
                    let tip = (c.0 + a.sin() * long, c.1 - a.cos() * long * 0.92);
                    let t = pick(&PARTY, i as i32 + m.seed);
                    p.limb(from, tip, 0.016, 0.036, NIGHT, 1.0);
                    p.limb(from, tip, 0.011, 0.030, t, 1.0);
                    p.line(from, tip, 0.005, mix(t, CREAM, 0.6), 0.9);
                    p.disc(tip, 0.015, mix(t, NIGHT, 0.6), 1.0);
                }
                let q = |u: f32, v: f32| (c.0 + u, c.1 + v);
                let half = [(0.0, -0.105), (0.13, -0.120), (0.26, -0.150), (0.300, -0.060), (0.275, 0.040), (0.17, 0.085), (0.055, 0.050), (0.0, 0.015)];
                let mut out: Vec<P> = half.iter().map(|v| q(v.0, v.1)).collect();
                out.extend(half[1..7].iter().rev().map(|v| q(-v.0, v.1)));
                let smooth = super::couple::smooth(&out);
                p.poly_by(&smooth, 1.0, |x, y| {
                    let glitter = hash2((x * 150.0) as i32, (y * 150.0) as i32 + (m.t * 4.0) as i32) > 0.93;
                    if glitter { CREAM } else { mix(mix(GOLD, CREAM, 0.25), hex(0xC8781A), (y - c.1 + 0.15) * 4.0) }
                });
                p.path(&smooth, 0.010, hex(0x7A3A14), 1.0);
                for s in [-1.0, 1.0] {
                    p.blob(&[q(s * 0.075, -0.030), q(s * 0.130, -0.085), q(s * 0.215, -0.080), q(s * 0.250, -0.045), q(s * 0.180, 0.000), q(s * 0.110, 0.000)], NIGHT, 1.0);
                    p.path(&[q(s * 0.05, 0.02), q(s * 0.10, 0.045), q(s * 0.18, 0.045), q(s * 0.25, 0.0)], 0.007, PINK, 1.0);
                    for k in 0..3 {
                        p.disc(q(s * (0.12 + 0.05 * k as f32), -0.112), 0.010, pick(&[TEAL, PINK], k), 1.0);
                    }
                }
                p.disc(q(0.0, -0.075), 0.026, hex(0x7A3A14), 1.0);
                p.disc(q(0.0, -0.075), 0.020, RED, 1.0);
                p.disc(q(-0.006, -0.081), 0.006, CREAM, 1.0);
                // Two small ones hang next to it.
                for (i, x) in [(-0.96f32), 1.08].into_iter().enumerate() {
                    let y = 0.26 + 0.008 * (m.t * 0.8 + i as f32).sin();
                    p.line((x, -0.1), (x, y - 0.09), 0.004, GOLD, 1.0);
                    p.blob(&[(x, y - 0.10), (x + 0.075, y - 0.07), (x + 0.07, y + 0.03), (x, y + 0.115), (x - 0.07, y + 0.03), (x - 0.075, y - 0.07)], pick(&[CREAM, TEAL], i as i32), 1.0);
                    for s in [-1.0, 1.0] {
                        p.oval((x + s * 0.032, y - 0.015), (0.018, 0.010), 0.2 * s, 1.0, |_, _| NIGHT);
                    }
                    p.path(&[(x - 0.026, y + 0.046), (x, y + if i == 0 { 0.066 } else { 0.034 }), (x + 0.026, y + 0.046)], 0.008, RED, 1.0);
                }
            }
            Layer::Glaze => {
                cone(p, (-0.2, -0.1), (0.40, 0.90), (0.04, 0.42), self.c[2], 0.16 + 0.10 * m.g.lamp);
                confetti(p, m, 18, 0.7);
            }
        }
    }

    fn fair(&self, l: Layer, p: &mut Paint, m: &Moment) {
        let line = 0.80;
        match l {
            Layer::Sky => {
                self.sky(p, line);
                stars(p, m, 0.4 * self.dark(), 60, CREAM);
            }
            Layer::Far => {
                p.wash(|x, y, c| if y > line - 0.05 - 0.10 * noise2(x * 1.4 + 1.0, 6.0) { mix(self.c[3], self.c[1], 0.35) } else { c });
                for i in 0..6 {
                    // Tents with pennants.
                    let (x, w) = (-1.55 + 0.62 * i as f32, 0.17);
                    let c = mix(pick(&PARTY, i), self.c[3], 0.35);
                    p.poly_by(&[(x - w, line - 0.09), (x, line - 0.25), (x + w, line - 0.09)], 1.0, |u, _| if ((u - x) * 24.0).rem_euclid(2.0) < 1.0 { c } else { mix(CREAM, self.c[3], 0.35) });
                    p.bar((x - w * 0.94, line - 0.09), (x + w * 0.94, line), scale(c, 0.75), 1.0);
                }
            }
            Layer::Base => p.land(|_| line, |x, y, d| scale(mix(mix(hex(0x7AB05A), self.c[4], 0.45), self.c[3], (d * 2.5 + 0.35 * self.dark()).min(0.8)), 0.90 + 0.16 * noise2(x * 16.0, y * 40.0))),
            Layer::Things => {
                // The big wheel turns on the beat.
                let (c, r) = ((0.56, 0.42), 0.315);
                for s in [-1.0, 1.0] {
                    p.limb(c, (c.0 + s * 0.17, line + 0.05), 0.012, 0.016, hex(0x5A3A6A), 1.0);
                }
                let turn = m.g.beat * 0.055 + m.t * 0.03;
                p.ring(c, r, 0.012, CREAM, 0.95);
                p.ring(c, r * 0.80, 0.007, CREAM, 0.8);
                let bars = &m.g.bars;
                around(c, (r, r), 12, turn, |q, _, i| {
                    p.line(c, q, 0.006, mix(CREAM, self.c[3], 0.25), 0.9);
                    let on = bars[(i * 5 + 1) as usize];
                    p.disc((c.0 + (q.0 - c.0) * 0.5, c.1 + (q.1 - c.1) * 0.5), 0.008, mix(pick(&PARTY, i), CREAM, on), 1.0);
                });
                around(c, (r, r), 12, turn, |q, _, i| {
                    let t = pick(&PARTY, i);
                    p.slab((q.0 - 0.032, q.1 + 0.018), (q.0 + 0.032, q.1 + 0.052), 0.012, 1.0, |_, _| t);
                    p.poly(&[(q.0 - 0.036, q.1 + 0.002), (q.0, q.1 - 0.018), (q.0 + 0.036, q.1 + 0.002)], mix(t, CREAM, 0.4), 1.0);
                });
                p.disc(c, 0.036, GOLD, 1.0);
                p.disc(c, 0.018, CREAM, 1.0);
                // A stand with sweets.
                let (x, y) = (-0.90, 0.90);
                p.slab((x - 0.17, y - 0.17), (x + 0.17, y), 0.01, 1.0, |u, _| if ((u - x) * 18.0).rem_euclid(2.0) < 1.0 { PINK } else { CREAM });
                p.poly(&[(x - 0.20, y - 0.36), (x + 0.20, y - 0.36), (x + 0.23, y - 0.30), (x - 0.23, y - 0.30)], TEAL, 1.0);
                for s in [-0.17, 0.17] {
                    p.bar((x + s - 0.007, y - 0.32), (x + s + 0.007, y - 0.16), CREAM, 1.0);
                }
                for i in 0..3 {
                    let q = (x - 0.10 + 0.10 * i as f32, y - 0.215);
                    p.line(q, (q.0, y - 0.165), 0.006, CREAM, 1.0);
                    p.puff((q.0, q.1 - 0.01), 0.048, pick(&[hex(0xFF9AC8), hex(0x9AD8F0), YELLOW], i), 1.0);
                }
            }
            Layer::Glaze => {}
        }
    }

    fn bus(&self, l: Layer, p: &mut Paint, m: &Moment) {
        let line = 0.80;
        let go = m.t * 0.30 + m.g.way * 0.15;
        match l {
            Layer::Sky => self.sky(p, 0.85),
            Layer::Far => {
                let e = p.eye;
                p.eye.pan.0 += go * 0.5;
                self.houses(p, m, line - 0.02, 0.40, 0.36, 0.38, 20);
                p.eye = e;
            }
            Layer::Base => {
                self.street(p, line);
                for i in 0..5 {
                    // Trees and people at the kerb go by.
                    let x = 2.2 - (go + i as f32 * 0.9).rem_euclid(4.5);
                    p.bar((x - 0.010, 0.62), (x + 0.010, line + 0.01), hex(0x5A3A34), 1.0);
                    for k in 0..4 {
                        p.disc((x - 0.05 + 0.033 * k as f32, 0.585 - 0.02 * (k % 2) as f32), 0.050, mix(GREEN, self.c[3], 0.35 + 0.07 * k as f32), 1.0);
                    }
                }
            }
            Layer::Things => {
                let (x, y) = (0.42, 0.905 - 0.006 * m.g.kick);
                let q = |a: f32, b: f32| (x + a, y + b);
                let paint = pick(&[YELLOW, TEAL, PINK], m.seed);
                shadow(p, (x, 0.925), 0.62, 0.6);
                // The band on top.
                for (i, a) in [(0, 0.10), (1, 0.34)] {
                    let s = 0.42;
                    let b = if i == 0 { actor::jump(m.g.beat, 0.6) } else { actor::drum(m.g.beat * 2.0, -0.50, 0.10) };
                    actor::draw(p, q(a, -0.375), s, &b, &wear(m.seed + i * 3 + 1), &self.lit(-1.0));
                    if i == 1 {
                        p.slab(q(a - 0.070, -0.375 - 0.205), q(a + 0.070, -0.375 - 0.085), 0.012, 1.0, |_, _| RED);
                        p.oval(q(a, -0.375 - 0.205), (0.072, 0.018), 0.0, 1.0, |_, _| CREAM);
                    }
                }
                p.slab(q(-0.60, -0.425), q(0.60, -0.020), 0.045, 1.0, |_, j| {
                    let v = (j - y + 0.425) / 0.405;
                    if v < 0.24 { mix(paint, CREAM, 0.15) } else if (0.60..0.68).contains(&v) { CREAM } else { mix(paint, scale(paint, 0.65), v) }
                });
                for i in 0..5 {
                    let a = -0.52 + 0.205 * i as f32;
                    let on = m.g.bars[i * 10 + 3];
                    p.slab(q(a, -0.310), q(a + 0.170, -0.185), 0.014, 1.0, |_, _| mix(hex(0x3A5A7A), self.c[2], 0.25 + 0.6 * on));
                    p.disc(q(a + 0.085, -0.225), 0.030, mix(NIGHT, paint, 0.2), 0.85);
                }
                for i in 0..13 {
                    p.disc(q(-0.54 + 0.09 * i as f32, -0.375), 0.012, if (i + m.g.count as i32) % 2 == 0 { CREAM } else { ORANGE }, 1.0);
                }
                for a in [-0.36, 0.36] {
                    p.disc(q(a, -0.010), 0.072, hex(0x1A1420), 1.0);
                    p.disc(q(a, -0.010), 0.036, hex(0xC8CCD8), 1.0);
                    around(q(a, -0.010), (0.030, 0.030), 5, go * 9.0, |v, _, _| p.disc(v, 0.007, NIGHT, 1.0));
                }
                p.disc(q(-0.585, -0.090), 0.026, CREAM, 1.0);
            }
            Layer::Glaze => confetti(p, m, 26, 0.85),
        }
    }

    fn fire(&self, l: Layer, p: &mut Paint, m: &Moment) {
        let line = 0.62;
        match l {
            Layer::Sky => {
                p.wash(|_, y, _| gradient(&[hex(0x0C0C30), hex(0x2A1A5A), hex(0x7A3060), hex(0xE07048)], (y / line).clamp(0.0, 1.0).powf(1.5)));
                stars(p, m, 0.42, 80, CREAM);
            }
            Layer::Far => p.patch((-9.0, line), (9.0, 0.80), |x, y, _| {
                let d = y - line;
                let w = (1.0 / (d + 0.03) * 1.6 + x * 5.0 + m.t * 1.1).sin() * (x * 11.0 - m.t * 0.7 + 30.0 * d).sin();
                light(mix(hex(0x8A4060), hex(0x1A1444), d * 7.0), ORANGE, 0.30 * smoothstep(0.55, 0.95, w))
            }),
            Layer::Base => p.land(|x| 0.765 + 0.010 * (x * 4.0 + m.t * 0.5).sin(), |x, y, d| {
                let near = (1.0 - (x - 0.0).hypot((y - 0.90) * 2.0) * 0.9).max(0.0);
                let c = scale(mix(hex(0x7A4A4A), hex(0x2A1830), d * 4.0), 0.90 + 0.18 * noise2(x * 14.0, y * 30.0));
                light(c, ORANGE, 0.45 * near * (0.6 + 0.4 * m.g.lamp))
            }),
            Layer::Things => {
                // A fire of driftwood to one side.
                let c = (0.72, 0.895);
                for (a, b) in [((-0.12, 0.02), (0.08, -0.05)), ((0.12, 0.02), (-0.08, -0.05)), ((-0.10, -0.02), (0.12, 0.0))] {
                    p.limb(add(c, a), add(c, b), 0.018, 0.014, hex(0x4A2A24), 1.0);
                }
                for i in 0..9 {
                    let r = |k| hash2(i, k + 8);
                    let x = -0.075 + 0.019 * i as f32;
                    let f = (0.12 + 0.12 * r(1)) * (1.0 - (x * 9.0).powi(2) * 0.8).max(0.2) * (0.85 + 0.25 * (m.t * (6.0 + 3.0 * r(2)) + r(3) * 6.0).sin()) * (0.85 + 0.45 * m.g.kick);
                    let tip = add(c, (x * 0.5 + 0.010 * (m.t * 5.0 + i as f32).sin(), -0.03 - f));
                    p.limb(add(c, (x, -0.02)), tip, 0.030, 0.004, mix(RED, ORANGE, 0.5), 0.95);
                    p.limb(add(c, (x * 0.7, -0.02)), add(c, (x * 0.4, -0.02 - f * 0.55)), 0.020, 0.004, YELLOW, 0.95);
                }
                // People sit round it.
                for (x, s, k) in [(-0.86, 0.46, 1), (1.04, 0.44, 4)] {
                    let clap = 0.04 + 0.05 * (m.g.beat * PI).cos().abs();
                    actor::draw(p, (x, 0.925), s, &actor::sit(m.g.beat + k as f32, 0.22, (-clap, -0.56), (clap, -0.56)), &wear(m.seed + k), &Lit { edge: NIGHT, rim: ((if x < 0.7 { 1.0 } else { -1.0 }, -0.2), ORANGE, 0.95), veil: (hex(0x2A1A5A), 0.35) });
                }
            }
            Layer::Glaze => {
                p.glow((0.72, 0.82), 0.45, ORANGE, 0.35 + 0.25 * m.g.lamp);
                for i in 0..22 {
                    let r = |k| hash2(i, k + 66);
                    let u = (m.t * (0.16 + 0.12 * r(1)) + r(2)).fract();
                    p.disc((0.72 + (r(3) - 0.5) * 0.3 * (0.4 + u) + 0.03 * (u * 9.0 + r(4) * 6.0).sin(), 0.84 - 0.70 * u), 0.0035, YELLOW, (1.0 - u) * 0.9);
                }
            }
        }
    }

    fn finale(&self, l: Layer, p: &mut Paint, m: &Moment) {
        match l {
            Layer::Sky => {
                p.wash(|_, y, _| gradient(&[hex(0x100C38), hex(0x3A1A6A), hex(0x9A2A7A), hex(0xFF7A5A)], (y / 0.95).clamp(0.0, 1.0)));
                stars(p, m, 0.4, 60, CREAM);
            }
            Layer::Far => self.houses(p, m, 0.80, 0.26, 0.26, 0.55, 30),
            Layer::Base => {
                p.land(|_| 0.74, |x, y, d| mix(hex(0x4A1E5A), hex(0x1A0C2A), d * 4.0 + 0.15 * noise2(x * 9.0, y * 30.0)));
                for (i, x) in [(-1.0f32), -0.35, 0.35, 1.0].into_iter().enumerate() {
                    let s = 0.5 * (m.g.beat * PI * 0.25 + i as f32 * 1.7).sin();
                    cone(p, (x, 0.80), (x + s, -0.2), (0.02, 0.16), pick(&PARTY, i as i32), 0.20 + 0.25 * m.g.lamp);
                }
            }
            Layer::Things => {
                // The stage, two cannons, and everybody.
                p.slab((-0.40, 0.765), (0.40, 0.93), 0.012, 1.0, |x, y| if y < 0.780 { GOLD } else if ((x + 0.4) * 10.0).rem_euclid(2.0) < 1.0 { hex(0x8A2A6A) } else { hex(0x6A1E5A) });
                for s in [-1.0, 1.0] {
                    let c = (s * 0.56, 0.78);
                    let kick = 0.02 * m.g.kick;
                    p.limb((c.0, c.1 + 0.05), (c.0 + s * 0.075, c.1 - 0.12 + kick), 0.050, 0.040, NIGHT, 1.0);
                    p.limb((c.0, c.1 + 0.05), (c.0 + s * 0.075, c.1 - 0.12 + kick), 0.043, 0.034, GOLD, 1.0);
                    p.oval((c.0 + s * 0.078, c.1 - 0.127 + kick), (0.036, 0.020), s * 0.45, 1.0, |_, _| NIGHT);
                    p.disc((c.0, c.1 + 0.08), 0.045, hex(0x6A2A3A), 1.0);
                }
                heads(p, m, 0.900, 0.030, (-1.9, 1.9), hex(0x2A1238), ORANGE, 0.5);
            }
            Layer::Glaze => {
                fireworks(p, m, 3, (0.0, 0.16), (0.95, 0.10));
                for s in [-1.0, 1.0] {
                    // Every other bar the cannons go off.
                    let u = (m.g.beat * 0.125).fract() * 3.0;
                    for i in 0..26 {
                        let r = |k| hash2(i, k + 300);
                        let a = -PI / 2.0 + s * (0.25 + 0.5 * r(1));
                        let far = (0.35 + 0.55 * r(2)) * (1.0 - (1.0 - u.min(1.0)).powi(3));
                        let q = (s * 0.64 + a.cos() * far, 0.66 + a.sin() * far + 0.35 * u * u * 0.5);
                        if u < 2.0 {
                            p.disc(q, 0.008, pick(&PARTY, i), (1.0 - u * 0.5).max(0.0));
                        }
                    }
                }
                confetti(p, m, 50, 0.95);
            }
        }
    }
}

/// Where the cords of the balloons meet and what colour they have.
fn balloon(p: &mut Paint, hand: P, q: P, r: f32, c: Rgb) {
    p.line(hand, (q.0, q.1 + r), 0.003, CREAM, 0.8);
    p.oval(q, (r * 0.86, r), 0.0, 1.0, |u, v| mix(mix(c, scale(c, 0.6), (v + u) * 0.5), CREAM, smoothstep(0.45, 0.1, (u + 0.35).hypot(v + 0.40))));
    p.poly(&[(q.0 - r * 0.12, q.1 + r * 1.12), (q.0 + r * 0.12, q.1 + r * 1.12), (q.0, q.1 + r * 0.95)], c, 1.0);
}

/// Colours of the letters: the foot of the face, and the side.
const TYPE: [[Rgb; 2]; 6] = [[hex(0xFFC42E), PINK], [hex(0x7AF0D8), hex(0x1A6AC8)], [hex(0xFF9AC8), hex(0xC8206A)], [hex(0xFFA85A), hex(0xC82A3A)], [hex(0xC8F06A), hex(0x1A8A5A)], [hex(0xA8D8FF), hex(0x6A3AD0)]];

fn type_of(s: &Set) -> [Rgb; 2] {
    TYPE[(s.seed.unsigned_abs() % 6) as usize]
}

fn fill(v: f32, c: Rgb) -> Rgb {
    gradient(&[hex(0xFFFFFF), CREAM, mix(CREAM, c, 0.55), c], v.clamp(0.0, 1.0))
}

/// The put of a word: it jumps in, lands flat, and hops when its turn comes.
fn leap(q: &Part, s: &Set, m: &Moment) -> Put {
    let cap = s.l.cap;
    let t = (s.pos - q.start) as f32 + 0.04;
    let words = s.l.words.len().max(1);
    let mut put = Put { about: (q.mid.0, q.base), ..s.put };
    let (mut dy, mut squash) = (0.0, 0.0);
    if (0.0..0.55).contains(&t) {
        dy = -cap * 0.34 * (1.0 - (t / 0.11 - 1.0).abs()).max(0.0);
        squash = if t < 0.11 { -0.12 * (t / 0.11 * PI).sin() } else { 0.20 * (-(t - 0.11) * 8.0).exp() * ((t - 0.11) * 20.0).cos() };
    } else if t > 0.5 && m.g.count as usize % words == q.word % words {
        dy = -cap * 0.12 * ((m.g.since_hit / 0.26).min(1.0) * PI).sin();
    }
    // Stretching would blur the fine parts of Hindi.
    if !s.l.joined {
        (put.kx, put.ky) = (1.0 + squash * 0.7, 1.0 - squash);
    }
    put.by(0.0, dy)
}

impl Film for Carnival {
    fn look(&self) -> Look {
        Look {
            face: || face(include_bytes!("../../assets/fonts/LilitaOne-Regular.ttf")),
            tempo: Tempo { range: (80.0, 160.0), steps: &[(95.0, 8.0), (115.0, 4.0), (140.0, 2.0), (f32::MAX, 2.0)], free: false, calm: false },
            size: 0.180,
            gap: 0.045,
            even: false,
            flow: 3.8,
            leave: 0.65,
            tilt: 0.10,
            whip: true,
            night: NIGHT,
            ink: YELLOW,
            soft: hex(0xFFE0C0),
            upper: true,
            ready: "The street is ready",
            paused: "Water break",
        }
    }

    fn song(&mut self, seed: i32) {
        self.seed = seed;
    }

    fn hear(&mut self, g: &Groove, dt: f32) {
        // The party goes on for a whole day.
        let hour = ((g.beat / 96.0) as i32 + self.seed).rem_euclid(3) as usize;
        lean(&mut self.mood, hour, dt * 0.6);
        self.c = tones(&MOODS, &self.mood);
    }

    fn spots(&self) -> &'static [Spot] {
        &TOWN
    }

    fn paint(&self, scene: usize, layer: Layer, p: &mut Paint, m: &Moment) {
        match scene {
            PARADE => self.parade(layer, p, m),
            BEACH => self.beach(layer, p, m),
            SALSA => self.salsa(layer, p, m),
            BRASS => self.brass(layer, p, m),
            MARKET => self.market(layer, p, m),
            LANTERNS => self.lanterns(layer, p, m),
            DRUMS => self.drums(layer, p, m),
            MASKS => self.masks(layer, p, m),
            FAIR => self.fair(layer, p, m),
            BUS => self.bus(layer, p, m),
            FIRE => self.fire(layer, p, m),
            _ => self.finale(layer, p, m),
        }
    }

    fn hero(&self, scene: usize, m: &Moment) -> Option<Hero> {
        let beat = m.g.beat;
        let (at, size, body, prop) = match scene {
            PARADE => ((-0.10, 0.925), 0.64, actor::samba(beat * 0.5, 1.1), PLUME),
            BEACH => ((-0.24, 0.905), 0.60, dance(m, 0), 0),
            SALSA => ((-0.24, 0.915), 0.62, Body { hands: [(-0.24, -0.80 - 0.08 * (beat * PI).sin()), (0.20, -0.72 - 0.05 * (beat * PI).cos())], look: 0.8, ..actor::samba(beat * 0.5, 0.8) }, 0),
            BRASS => ((-0.06, 0.925), 0.64, actor::play(beat, 1.0, (0.010, -0.70), (0.045, -0.68)), TRUMPET),
            MARKET => ((-0.10, 0.930), 0.62, actor::play(beat, 0.8, (-0.17, -0.44), (0.17, -0.52 - 0.10 * (beat * PI).sin().max(0.0))), PAN),
            LANTERNS => ((-0.28, 0.905), 0.56, actor::play(beat * 0.5, 0.4, (-0.07, -0.60), (0.07, -0.60)), LANTERN),
            DRUMS => ((-0.06, 0.925), 0.62, actor::drum(beat * 2.0, -0.56, 0.12), STICKS),
            MASKS => ((-0.42, 0.935), 0.60, dance(m, 1), PLUME),
            FAIR => ((-0.32, 0.920), 0.56, Body { hands: [(-0.16, -0.60), (0.15, -0.92)], ..actor::disco(beat * 0.5, 0.7) }, BALLOONS),
            BUS => ((0.24 - 0.06, 0.905 - 0.375 - 0.006 * m.g.kick), 0.44, actor::jump(beat + 0.5, 0.7), 0),
            FIRE => ((0.02, 0.930), 0.62, Body { hands: [(-0.24, -0.72), (0.24, -0.72)], ..actor::rock(beat, 1.2) }, POI),
            _ => ((0.0, 0.775), 0.52, dance(m, 0), 0),
        };
        Some(Hero { at, size, body, prop })
    }

    fn cast(&self, p: &mut Paint, h: &Hero, m: &Moment) {
        let (n, s) = (self.seed, h.size);
        let to = |q: P| (h.at.0 + q.0 * s, h.at.1 + q.1 * s);
        let mut w = Wear { top: pick(&[YELLOW, TEAL, PINK, ORANGE], n), trim: pick(&[PINK, CREAM, YELLOW], n / 4), hat: pick(&[Hat::Long, Hat::Brim, Hat::Bun], n / 2), ..wear(n % 2 + 4) };
        if h.prop == PLUME {
            (w.hat, w.hair, w.coat) = (Hat::Plume, pick(&[PINK, TEAL, ORANGE], n), (0.12, 0.07));
        }
        shadow(p, (h.at.0, h.at.1 + 0.006), 0.22 * s, 0.50);
        let hands = [to(h.body.hands[0]), to(h.body.hands[1])];
        match h.prop {
            BALLOONS => {
                let from = hands[1];
                for (i, (x, y)) in [(-0.10f32, -0.30f32), (0.03, -0.37), (0.14, -0.28), (0.02, -0.22)].into_iter().enumerate() {
                    let q = (from.0 + (x + 0.02 * (m.t * 0.9 + i as f32).sin()) * s * 1.2, from.1 + y * s);
                    balloon(p, from, q, 0.085 * s, pick(&PARTY, i as i32 * 2 + n));
                }
            }
            POI => {
                // Two flames on chains, their trails close to a circle.
                for (i, hand) in hands.into_iter().enumerate() {
                    let way = if i == 0 { 1.0 } else { -1.0 };
                    let q = |k: f32| { let a = way * (m.g.beat * PI + i as f32 * 1.2 - k * 0.13); (hand.0 + a.cos() * 0.22 * s, hand.1 + a.sin() * 0.22 * s) };
                    for k in (0..14).rev() {
                        let u = k as f32 / 14.0;
                        p.line(q(k as f32), q(k as f32 + 1.0), 0.030 * (1.0 - u) + 0.004, mix(YELLOW, RED, u), 0.85 * (1.0 - u));
                    }
                    p.line(hand, q(0.0), 0.003, CREAM, 0.7);
                    p.disc(q(0.0), 0.024, CREAM, 1.0);
                }
            }
            _ => {}
        }
        actor::draw(p, h.at, s, &h.body, &w, &self.lit(0.8));
        let mouth = (h.body.hip.0 + h.body.lean * 0.42 + h.body.look * 0.02, -0.735);
        match h.prop {
            TRUMPET => {
                let up = 0.05 * (m.g.beat * PI).sin().max(0.0);
                let q = |d: f32, v: f32| to((mouth.0 + d, mouth.1 + v - up * d * 4.0));
                horn(p, &[q(0.0, 0.0), q(0.08, -0.004), q(0.16, -0.010), q(0.23, -0.016), q(0.28, -0.022)], 0.006 * s * 1.6, 0.062 * s, GOLD);
                p.path(&[q(0.06, 0.0), q(0.06, 0.045), q(0.17, 0.040), q(0.17, -0.008)], 0.011 * s, GOLD, 1.0);
                for k in 0..3 {
                    let press = 0.012 * (m.g.bars[k * 9 + 6] > 0.4) as i32 as f32;
                    p.line(q(0.085 + 0.025 * k as f32, 0.02), q(0.085 + 0.025 * k as f32, -0.040 + press), 0.012 * s, mix(GOLD, CREAM, 0.5), 1.0);
                }
                for v in h.body.hands {
                    p.disc(to((v.0 + 0.06, v.1 + 0.005)), 0.022 * s, w.skin, 1.0);
                }
            }
            PAN => {
                let hand = hands[1];
                p.limb(hand, (hand.0 + 0.06, hand.1 + 0.004), 0.007, 0.007, hex(0x2A2A34), 1.0);
                p.oval((hand.0 + 0.135, hand.1 - 0.002), (0.082, 0.020), 0.0, 1.0, |_, v| mix(hex(0x5A5A6A), hex(0x20202A), v * 0.5 + 0.5));
                let fly = (m.g.beat * PI).sin().max(0.0);
                for i in 0..6 {
                    let r = |k| hash2(i, k + 4);
                    p.disc((hand.0 + 0.09 + 0.018 * i as f32, hand.1 - 0.018 - (0.10 + 0.10 * r(1)) * fly), 0.012, pick(&[RED, GREEN, YELLOW], i), 1.0);
                }
            }
            LANTERN => {
                let c = ((hands[0].0 + hands[1].0) * 0.5, hands[0].1 - 0.035);
                p.slab((c.0 - 0.050, c.1 - 0.055), (c.0 + 0.050, c.1 + 0.045), 0.018, 1.0, |_, y| mix(hex(0xE86A3A), hex(0xFFF0B0), (y - c.1 + 0.055) * 9.0));
                p.glow(c, 0.16, ORANGE, 0.45);
            }
            STICKS => {
                let c = to((h.body.hip.0 * 0.5, -0.40));
                p.slab((c.0 - 0.125 * s, c.1 - 0.02), (c.0 + 0.125 * s, c.1 + 0.125), 0.016, 1.0, |x, _| if ((x - c.0) * 26.0).rem_euclid(2.0) < 1.0 { RED } else { CREAM });
                p.oval((c.0, c.1 - 0.02), (0.130 * s, 0.024), 0.0, 1.0, |u, v| if u.hypot(v) > 0.88 { GOLD } else { CREAM });
                for (i, v) in hands.into_iter().enumerate() {
                    let tip = (c.0 + if i == 0 { -0.02 } else { 0.02 }, (v.1 + 0.055).min(c.1 - 0.022));
                    p.limb(v, tip, 0.006, 0.008, hex(0xB87A4A), 1.0);
                    p.disc(tip, 0.012, CREAM, 1.0);
                }
            }
            _ => {}
        }
    }

    fn camera(&self, e: &mut Eye, m: &Moment) {
        let hard = [0.3, 0.6, 1.0, 1.1][m.g.step.min(3)];
        e.zoom *= 1.0 + 0.020 * m.g.kick * hard;
        e.pan.0 += 0.009 * hard * (m.g.beat * PI).sin();
    }

    /// A painted pole with ribbons; between hill, street and shore, a mosaic.
    fn seam(&self, p: &mut Paint, at: f32, upright: bool, seed: i32, m: &Moment) {
        let (w, h) = p.size();
        let half = h * 0.085;
        let (c, d) = (pick(&PARTY, seed), pick(&PARTY, seed + 2));
        let (a, b) = if upright { ((at - half, 0.0), (at + half, h)) } else { ((0.0, at - half), (w, at + half)) };
        p.map_rect(a, b, |x, y, _| {
            let (u, v) = if upright { ((x - at) / half, y / h) } else { ((y - at) / half, x / h) };
            if u.abs() > 0.80 { return if u.abs() > 0.93 { NIGHT } else { GOLD } }
            let t = if upright { v * 5.0 + u * 0.35 } else { ((v * 9.0).floor() * 0.37 + (u * 2.5).floor() * 0.61).fract() * 4.0 };
            let c = match (t.floor() as i32).rem_euclid(3) { 0 => c, 1 => CREAM, _ => d };
            scale(c, 1.05 - 0.40 * u * u)
        });
        if upright {
            hang((at - half * 1.6, h * 0.10), (at + half * 1.6, h * 0.12), h * 0.02, 6, |q, i| {
                let s = h * 0.05 * (m.t * 3.0 + i as f32).sin();
                p.limb_px(q, (q.0 + s, q.1 + h * 0.24), h * 0.010, h * 0.004, pick(&PARTY, i + seed), 0.95);
            });
        }
    }

    fn passer(&self, p: &mut Paint, x: f32, seed: i32, m: &Moment) {
        let (w, h) = p.size();
        p.eye = Eye { w, h, zoom: 1.0, pan: (0.0, 0.0), at: x / w.max(1.0), mirror: seed % 2 == 0 };
        match seed.rem_euclid(4) {
            0 => {
                for i in 0..7 {
                    // A fan of feathers.
                    let a = -0.9 + 0.3 * i as f32 + 0.04 * (m.t * 2.0).sin();
                    p.limb((0.0, 1.05), (a.sin() * 0.62, 1.05 - a.cos() * 0.85), 0.03, 0.085, pick(&PARTY, i + seed), 1.0);
                }
            }
            1 => {
                for i in 0..5 {
                    let q = (-0.30 + 0.15 * i as f32, 0.24 + 0.12 * hash2(i, seed));
                    balloon(p, (0.0, 1.1), q, 0.125, pick(&PARTY, i + seed));
                }
            }
            2 => palm(p, (-0.10, 1.12), 1.15, m.t, hex(0x4A2A34), hex(0x1E5A48)),
            _ => heads(p, m, 0.78, 0.075, (-0.5, 0.5), NIGHT, self.c[2], 0.8),
        }
    }

    /// A ribbon flies from the words to the dancer.
    fn tie(&self, p: &mut Paint, s: &Set, to: P, m: &Moment) {
        let (c, cap) = (type_of(s), s.l.cap * s.put.k);
        for v in thread(s, to).windows(2) {
            let wave = |u: f32| cap * 0.16 * (u * 13.0 - m.g.beat * PI * 0.5).sin() * u;
            let turn = (v[0].1 * 13.0 - m.g.beat * PI * 0.5).cos();
            let r = cap * (0.030 + 0.050 * turn.abs());
            p.limb_px((v[0].0.0, v[0].0.1 + wave(v[0].1)), (v[1].0.0, v[1].0.1 + wave(v[1].1)), r, r, if turn > 0.0 { c[0] } else { c[1] }, 0.95);
        }
    }

    fn write(&self, p: &mut Paint, s: &Set, m: &Moment) {
        let (c, cap) = (type_of(s), s.l.cap * s.put.k);
        let puts: Vec<Put> = s.l.parts.iter().map(|q| leap(q, s, m)).collect();
        let edge = ground(p, s, &puts, NIGHT, mix(NIGHT, CREAM, 0.52));
        // Large words have a side in a second colour.
        let deep = (cap * 0.055).round();
        let rich = smoothstep(18.0, 26.0, cap) * if s.l.joined { 0.0 } else { s.alpha };
        if rich > 0.0 {
            for (q, put) in s.l.parts.iter().zip(&puts).filter(|(q, _)| q.start <= s.pos) {
                for k in (1..=2).rev() {
                    let t = if k == 2 { NIGHT } else { c[1] };
                    q.draw(p, put.by(deep * k as f32, deep * k as f32), s.pos, |d, old| mix(old, t, d.ink(edge * 0.8) * smoothstep(0.0, 0.06, d.since) * rich));
                }
            }
            for (q, put) in s.l.parts.iter().zip(&puts) {
                q.draw(p, *put, s.pos, |d, old| mix(old, NIGHT, d.ink(edge * 0.8) * rich));
                q.draw(p, *put, s.pos, |d, old| mix(old, mix(NIGHT, CREAM, 0.52), d.ink(0.0) * rich));
            }
        }
        for (q, put) in s.l.parts.iter().zip(&puts) {
            q.draw(p, *put, s.pos, |d, old| {
                let on = smoothstep(-0.03, 0.03, d.since);
                mix(old, clearer(s, fill(d.v, c[0])), d.ink(0.0) * on * s.alpha)
            });
        }
    }

    fn leave(&self, p: &mut Paint, s: &Set, u: f32, _m: &Moment) {
        // The words burst into confetti in their own shape.
        let (c, cap) = (type_of(s), s.l.cap);
        let far = cap * 1.1;
        let burst = 1.0 - (1.0 - u).powi(3);
        let bit = (cap * 0.07).max(2.0);
        for (i, q) in s.l.parts.iter().enumerate().filter(|(_, q)| q.start <= s.pos) {
            q.warp(p, s.put, s.pos, far, |x, y| {
                let g = |k| hash2((x / bit) as i32 + k, (y / bit) as i32 + i as i32 * 7) - 0.5;
                (x + burst * far * 1.5 * g(1), y + burst * far * (1.5 * g(9) + 0.25 - 0.9 * u))
            }, |d, old| {
                let n = hash2((d.x / bit) as i32, (d.y / bit) as i32 + 3);
                if n > u * 1.05 { mix(old, mix(fill(d.v, c[0]), pick(&PARTY, (n * 70.0) as i32), smoothstep(0.0, 0.2, u)), d.ink(0.0) * (1.0 - u * u) * s.alpha) } else { old }
            });
        }
    }

    fn bar(&self, p: &mut Paint, a: P, b: P, u: f32, m: &Moment) {
        let x = a.0 + (b.0 - a.0) * u;
        p.limb_px(a, b, 0.5, 0.5, hex(0xFFD9B0), 0.45);
        let mut i = a.0;
        while i < x {
            // Beads on a string.
            p.limb_px((i, a.1), (i, a.1), 1.8, 1.8, pick(&PARTY, ((i - a.0) / 5.0) as i32), 1.0);
            i += 5.0;
        }
        let r = 3.6 + 1.2 * m.g.kick;
        p.limb_px((x, a.1), (x, a.1), r + 1.0, r + 1.0, NIGHT, 1.0);
        p.limb_px((x, a.1), (x, a.1), r, r, YELLOW, 1.0);
        p.limb_px((x - 1.0, a.1 - 1.0), (x - 1.0, a.1 - 1.0), r * 0.35, r * 0.35, CREAM, 1.0);
    }
}

#[cfg(test)]
mod tests {
    use super::{super::film::rules, Carnival};

    rules!("carnival", Carnival::new);
}
