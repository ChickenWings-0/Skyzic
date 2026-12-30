//! Style 5, "Neon": pop, synthwave, disco and funk. A strip of the eighties at
//! night, from the highway to the dance floor, and one dancer who is at home in
//! all of it. The lyrics are neon signs that flicker on as they are sung.

use super::{
    actor::{self, Body, Hat, Lit, Wear},
    couple::{Eye, P},
    film::{Door, Film, Hero, Layer, Look, Moment, Set, Spot, clearer, ground, halo},
    groove::{Groove, Tempo},
    lettering::Put,
    paint::{Paint, light},
    props::{cone, enter, face, heads, lean, mic, pick, shadow, shot, stars, thread, tones, town},
};
use crate::renderer::{Rgb, gradient, hash2, hex, mix, noise2, scale, smoothstep};
use std::f32::consts::{PI, TAU};

const NIGHT: Rgb = hex(0x0A0518);
const DEEP: Rgb = hex(0x0D0722);
const WHITE: Rgb = hex(0xFFF4FF);
const AMBER: Rgb = hex(0xFFB03A);
const TUBES: [Rgb; 5] = [hex(0xFF4FB0), hex(0x35E4FF), hex(0xFFC04A), hex(0xA878FF), hex(0x4CFFB4)];

/// Two neon colours, the middle of the sky, its foot, and the dark.
const MOODS: [[Rgb; 5]; 3] = [
    [hex(0xFF2FA0), hex(0x23E0FF), hex(0x4A1680), hex(0xFF6A6E), hex(0x120836)],
    [hex(0xFF8A2A), hex(0xFF3A8A), hex(0x6A1450), hex(0xFFB04A), hex(0x1C0A28)],
    [hex(0x3A8CFF), hex(0x4CFFD0), hex(0x1A2C80), hex(0x8A5AFF), hex(0x08102E)],
];

const ROAD: usize = 0;
const DRIVEIN: usize = 1;
const DINER: usize = 2;
const POOL: usize = 3;
const SET: usize = 4;
const ARCADE: usize = 5;
const GAME: usize = 6;
const FLOOR: usize = 7;
const RINK: usize = 8;
const KARAOKE: usize = 9;
const TAPE: usize = 10;

/// The map of the strip: roofs, street, and the rooms below the signs.
const STRIP: [Spot; 12] = [
    Spot { name: "road", at: (0, 1), shots: &[shot(0.0, 0.50, 1.0), shot(0.10, 0.54, 1.15), shot(-0.10, 0.46, 1.06)], doors: &[] },
    Spot { name: "drive-in", at: (1, 1), shots: &[shot(0.0, 0.50, 1.0), shot(0.12, 0.44, 1.15), shot(-0.20, 0.54, 1.10)], doors: &[Door { to: ROAD, at: (0.36, 0.325), size: (0.34, 0.190), round: false }] },
    Spot { name: "diner", at: (2, 1), shots: &[shot(0.0, 0.50, 1.0), shot(-0.15, 0.52, 1.18), shot(0.12, 0.48, 1.08)], doors: &[Door { to: POOL, at: (0.10, 0.30), size: (0.30, 0.150), round: false }] },
    Spot { name: "pool", at: (3, 1), shots: &[shot(0.0, 0.50, 1.0), shot(-0.10, 0.52, 1.16), shot(0.12, 0.46, 1.08)], doors: &[] },
    Spot { name: "video set", at: (4, 1), shots: &[shot(0.0, 0.50, 1.0), shot(0.08, 0.50, 1.20), shot(-0.14, 0.48, 1.08)], doors: &[Door { to: RINK, at: (-0.585, 0.445), size: (0.062, 0.062), round: true }] },
    Spot { name: "arcade", at: (0, 2), shots: &[shot(0.0, 0.50, 1.0), shot(0.14, 0.52, 1.16), shot(-0.10, 0.50, 1.06)], doors: &[Door { to: GAME, at: (0.36, 0.44), size: (0.118, 0.090), round: false }] },
    Spot { name: "game", at: (1, 2), shots: &[shot(0.0, 0.50, 1.0), shot(0.10, 0.52, 1.15), shot(-0.12, 0.46, 1.08)], doors: &[] },
    Spot { name: "dance floor", at: (2, 2), shots: &[shot(0.0, 0.50, 1.0), shot(0.05, 0.54, 1.20), shot(-0.10, 0.46, 1.08)], doors: &[Door { to: TAPE, at: (0.42, 0.215), size: (0.135, 0.135), round: true }] },
    Spot { name: "rink", at: (3, 2), shots: &[shot(0.0, 0.50, 1.0), shot(0.05, 0.54, 1.18), shot(-0.12, 0.48, 1.06)], doors: &[] },
    Spot { name: "karaoke", at: (4, 2), shots: &[shot(0.0, 0.50, 1.0), shot(0.08, 0.50, 1.18), shot(-0.12, 0.48, 1.08)], doors: &[Door { to: SET, at: (-0.60, 0.345), size: (0.215, 0.135), round: false }] },
    Spot { name: "cassette", at: (5, 2), shots: &[shot(0.0, 0.50, 1.0), shot(0.10, 0.46, 1.15), shot(-0.10, 0.54, 1.08)], doors: &[] },
    Spot { name: "skyline", at: (2, 0), shots: &[shot(0.0, 0.50, 1.0), shot(0.10, 0.44, 1.14), shot(-0.14, 0.52, 1.06)], doors: &[] },
];

/// What the dancer wears or does in some scenes.
const BEHIND: usize = 1;
const WHEELS: usize = 2;

pub struct Neon {
    seed: i32,
    mood: [f32; 3],
    /// The five colours of the moment, as in `MOODS`.
    c: [Rgb; 5],
}

fn wear(k: i32) -> Wear {
    let girl = k.rem_euclid(2) == 0;
    let tone = pick(&TUBES, k / 2 + k);
    Wear {
        skin: pick(&[hex(0xD99A78), hex(0x9A6246), hex(0xE8B493), hex(0x6E4230)], k / 3 + k),
        top: scale(tone, 0.90),
        legs: if girl { pick(&[hex(0xE8E4F4), hex(0x3A56C0), hex(0x2A2440)], k / 2) } else { hex(0xE8E4F4) },
        hair: pick(&[hex(0x5A1C40), hex(0xE8A83A), hex(0x20142C), hex(0xB03A5A)], k / 2),
        shoe: WHITE,
        trim: AMBER,
        loose: if girl { 0.95 } else { 1.15 },
        hat: if girl { Hat::Long } else { pick(&[Hat::None, Hat::Cap, Hat::None], k) },
        coat: if girl { (0.13, 0.045) } else { (0.0, 0.0) },
    }
}

fn palm(p: &mut Paint, at: P, tall: f32, t: f32, c: Rgb) {
    let top = (at.0 + 0.10 * tall + 0.012 * t.sin(), at.1 - tall);
    let mid = (at.0 + 0.01, at.1 - tall * 0.5);
    p.limb(at, mid, 0.024 * tall, 0.018 * tall, c, 1.0);
    p.limb(mid, top, 0.018 * tall, 0.013 * tall, c, 1.0);
    for k in 0..9 {
        let (s, co) = (PI + PI * k as f32 / 8.0).sin_cos();
        let mid = (top.0 + co * 0.20 * tall, top.1 + s * 0.12 * tall - 0.03 * tall);
        let tip = (top.0 + co * 0.36 * tall, top.1 + s * 0.02 * tall + 0.15 * tall * co.abs() + 0.01 * (t * 1.3 + k as f32).sin());
        p.limb(top, mid, 0.012 * tall, 0.030 * tall, c, 1.0);
        p.limb(mid, tip, 0.030 * tall, 0.002, c, 1.0);
    }
}

/// A floor of light panels in perspective. `f(column, row)` colours each.
fn tiles(p: &mut Paint, line: f32, size: f32, slide: f32, f: impl Fn(i32, i32) -> Rgb + Sync) {
    p.land(|_| line, |x, _, d| {
        let z = 0.22 / (d + 0.045);
        let (u, v) = (x * z / size, z * 1.6 / size + slide);
        let (i, j) = (u.floor(), v.floor());
        let gap = 0.035 + 0.020 * z;
        let edge = (u - i).min(1.0 - u + i).min((v - j).min(1.0 - v + j));
        let far = smoothstep(4.5, 1.2, z);
        mix(DEEP, scale(f(i as i32, j as i32), if edge < gap { 0.22 } else { 1.0 }), 0.15 + 0.85 * far)
    });
}

/// An open or closed glass tube.
fn tube(p: &mut Paint, q: &[P], c: Rgb, k: f32) {
    for w in q.windows(2) {
        p.beam(w[0], w[1], 0.008, 0.036, c, k);
    }
}

fn frame(p: &mut Paint, a: P, b: P, c: Rgb, k: f32) {
    tube(p, &[a, (b.0, a.1), b, (a.0, b.1), a], c, k);
}

fn heart(k: f32) -> P {
    let a = k * TAU;
    let s = a.sin();
    (s * s * s, -(0.8125 * a.cos() - 0.3125 * (2.0 * a).cos() - 0.125 * (3.0 * a).cos() - 0.0625 * (4.0 * a).cos()))
}

/// Shapes for signs: heart, star, bolt, music note, cocktail glass.
fn shape(kind: i32) -> Vec<P> {
    match kind.rem_euclid(5) {
        0 => (0..=28).map(|i| heart(i as f32 / 28.0)).collect(),
        1 => (0..=10).map(|i| { let (s, c) = (i as f32 * PI / 5.0 - PI / 2.0).sin_cos(); let r = if i % 2 == 0 { 1.0 } else { 0.45 }; (c * r, s * r) }).collect(),
        2 => vec![(0.15, -1.0), (-0.55, 0.12), (-0.05, 0.12), (-0.20, 1.0), (0.55, -0.22), (0.05, -0.22), (0.15, -1.0)],
        3 => vec![(-0.75, 0.75), (-0.45, 0.55), (-0.35, 0.85), (-0.75, 0.95), (-0.75, 0.75), (-0.35, 0.65), (-0.35, -0.85), (0.70, -1.0), (0.70, 0.55), (0.35, 0.85), (0.65, 0.90), (0.70, 0.55)],
        _ => vec![(-0.9, -0.8), (0.9, -0.8), (0.0, 0.2), (-0.9, -0.8), (0.0, 0.2), (0.0, 0.95), (-0.5, 0.95), (0.5, 0.95)],
    }
}

fn sign(p: &mut Paint, at: P, size: f32, kind: i32, c: Rgb, k: f32) {
    let q: Vec<P> = shape(kind).iter().map(|v| (at.0 + v.0 * size, at.1 + v.1 * size)).collect();
    tube(p, &q, c, k);
}

/// A car from behind, `s` as large as the one on the highway.
fn car(p: &mut Paint, m: &Moment, at: P, s: f32, body: Rgb) {
    let q = |a: f32, b: f32| (at.0 + a * s, at.1 + b * s);
    shadow(p, at, 0.26 * s, 0.8);
    for k in [-1.0, 1.0] {
        p.slab(q(k * 0.165 - 0.033, -0.055), q(k * 0.165 + 0.033, 0.012), 0.010 * s, 1.0, |_, _| hex(0x07040F));
    }
    p.poly(&[q(-0.135, -0.175), q(0.135, -0.175), q(0.185, -0.105), q(-0.185, -0.105)], hex(0x1A0C38), 1.0);
    p.poly_by(&[q(-0.118, -0.166), q(0.118, -0.166), q(0.150, -0.110), q(-0.150, -0.110)], 1.0, |_, j| mix(hex(0xFF8A7A), hex(0x3A1466), ((j - at.1) / s + 0.166) * 16.0));
    p.slab(q(-0.215, -0.115), q(0.215, -0.022), 0.022 * s, 1.0, |_, j| mix(body, scale(body, 0.30), ((j - at.1) / s + 0.115) * 12.0));
    p.slab(q(-0.225, -0.150), q(0.225, -0.138), 0.004 * s, 1.0, |_, _| scale(body, 0.5));
    for k in 0..5 {
        p.bar(q(-0.195, -0.090 + k as f32 * 0.0085), q(0.195, -0.086 + k as f32 * 0.0085), hex(0x0E0626), 0.9);
    }
    let brake = 0.75 + 0.45 * m.g.snare;
    for k in [-1.0, 1.0] {
        p.slab(q(k * 0.135 - 0.055, -0.088), q(k * 0.135 + 0.055, -0.058), 0.006 * s, 1.0, |_, _| mix(hex(0xFF1840), WHITE, 0.25 * brake));
        p.glow(q(k * 0.135, -0.073), 0.13 * s, hex(0xFF1840), brake * 0.6);
    }
}

/// A ball of mirrors.
fn mirrors(p: &mut Paint, m: &Moment, c: P, r: f32) {
    let turn = m.g.beat * 0.12 + m.t * 0.10;
    let bars = &m.g.bars;
    p.line((c.0, -0.3), (c.0, c.1 - r), 0.008, hex(0x9A8ACA), 1.0);
    p.oval(c, (r, r), 0.0, 1.0, |u, v| {
        let lat = v.clamp(-0.999, 0.999).asin();
        let lon = (u / (1.0 - v * v).max(0.02).sqrt()).clamp(-1.0, 1.0).asin();
        let (a, b) = (lat * 6.0, (lon + turn * 2.0) * 6.0 * lat.cos().max(0.25));
        let (i, j) = (a.floor(), b.floor());
        let h = hash2(i as i32 + 50, j as i32);
        let glint = (h + 0.35 * (m.t * 2.0 + h * 30.0).sin()).clamp(0.0, 1.0);
        let shade = 0.30 + 0.70 * (1.0 - (u + 0.35).hypot(v + 0.40) * 0.62).max(0.0);
        let c = mix(mix(hex(0x3A2A80), pick(&TUBES, (h * 97.0) as i32), 0.45), WHITE, (glint * glint * (0.55 + 0.6 * bars[(h * 60.0) as usize])).min(1.0));
        if (a - i).min(b - j) < 0.13 { scale(DEEP, 1.2) } else { scale(c, shade) }
    });
}

impl Neon {
    pub fn new() -> Self {
        Self { seed: 0, mood: [1.0, 0.0, 0.0], c: MOODS[0] }
    }

    fn lit(&self, side: f32, count: u32) -> Lit {
        Lit { edge: DEEP, rim: ((side, -0.7), if count.is_multiple_of(2) { self.c[1] } else { self.c[0] }, 0.95), veil: (self.c[2], 0.16) }
    }

    fn sky(&self, p: &mut Paint, line: f32) {
        let s = [self.c[4], scale(self.c[2], 0.62), self.c[2], mix(self.c[2], self.c[3], 0.6), self.c[3]];
        p.wash(|_, y, _| gradient(&s, (y / line).clamp(0.0, 1.0).powf(1.25)));
    }

    /// The low sun with its stripes; they drift down.
    fn sun(&self, p: &mut Paint, m: &Moment, at: P, r: f32) {
        let sink = m.g.way * 0.02;
        let [hot, _, mid, foot, _] = self.c;
        p.oval(at, (r, r), 0.0, 1.0, |_, v| {
            let w = ((v + 1.0) * 5.0 - sink * 20.0).rem_euclid(1.0);
            let gap = 0.10 + 0.42 * (v * 0.5 + 0.25).max(0.0);
            if v > -0.25 && w < gap { mix(mid, foot, 0.55 + 0.35 * v) } else { mix(hex(0xFFE88A), mix(hot, foot, 0.3), smoothstep(-0.8, 0.9, v)) }
        });
    }

    fn road(&self, l: Layer, p: &mut Paint, m: &Moment) {
        let line = 0.56;
        let [hot, cold, mid, foot, _] = self.c;
        let go = m.g.way * 0.55 + m.t * 0.35;
        match l {
            Layer::Sky => {
                self.sky(p, line);
                stars(p, m, 0.30, 70, WHITE);
            }
            Layer::Far => {
                p.glow((-0.45, 0.36), 0.60, foot, 0.30 + 0.15 * m.g.lamp);
                let hills = |x: f32| line - 0.045 - 0.10 * noise2(x * 2.3 + 11.0, 0.5) - 0.035 * noise2(x * 8.0, 4.0);
                p.wash(|x, y, c| if y > hills(x) && y < line { mix(scale(mid, 0.45), mix(mid, hot, 0.25), (y - hills(x)) * 7.0) } else { c });
            }
            Layer::Base => p.land(|_| line, |x, _, d| {
                let z = 0.10 / (d + 0.012);
                let bend = 0.10 + 0.10 * (z * 0.35).min(1.5) * (m.t * 0.23).sin();
                let u = (x - bend) / (d * 1.05 + 0.006);
                let v = z * 1.4 + go;
                let grid = |a: f32, w: f32| smoothstep(w, w * 0.3, (a - a.round()).abs());
                if u.abs() > 1.0 {
                    // The verge is a grid of light.
                    let k = grid(u * 2.6, 0.05 + 0.03 * z).max(grid(v * 1.2, 0.05 + 0.05 * z)) * smoothstep(3.6, 0.5, z);
                    return mix(scale(mid, 0.28), mix(hot, cold, 0.35 + 0.35 * m.g.lamp), k * (0.65 + 0.35 * m.g.lamp));
                }
                if u.abs() < 0.025 && v.rem_euclid(1.0) < 0.5 { AMBER } else if u.abs() > 0.94 { cold } else { mix(hex(0x170B33), hex(0x2A1452), z * 0.2) }
            }),
            Layer::Things => {
                self.sun(p, m, (-0.45, 0.345), 0.190);
                for i in 0..4 {
                    // Palms rush by on the right.
                    let z = (i as f32 * 0.9 - go * 0.55).rem_euclid(3.6) + 0.25;
                    let d = 0.10 / z;
                    if z < 3.0 {
                        palm(p, (0.62 + d * 0.9, line + d * 0.9), (0.30 / z).clamp(0.10, 0.62), m.t + i as f32, hex(0x12062C));
                    }
                }
                car(p, m, (0.16 + 0.03 * (m.t * 0.5).sin(), 0.865 - 0.006 * m.g.kick), 1.0, mix(hot, hex(0x6A2AC0), 0.5));
            }
            Layer::Glaze => {}
        }
    }

    fn drivein(&self, l: Layer, p: &mut Paint, m: &Moment) {
        let [hot, cold, mid, ..] = self.c;
        let line = 0.72;
        let (a, b) = ((0.02, 0.135), (0.70, 0.515));
        match l {
            Layer::Sky => {
                self.sky(p, 0.85);
                stars(p, m, 0.42, 90, WHITE);
            }
            Layer::Far => {
                let hills = |x: f32| line - 0.03 - 0.09 * noise2(x * 1.7 + 4.0, 0.5);
                p.wash(|x, y, c| if y > hills(x) { scale(mid, 0.42) } else { c });
                for i in 0..7 {
                    palm(p, (-1.7 + 0.52 * i as f32, line - 0.01), 0.17 + 0.06 * hash2(i, 2), m.t * 0.6 + i as f32, scale(mid, 0.24));
                }
            }
            Layer::Base => p.land(|_| line, |x, y, d| {
                let lane = ((y - line) * 16.0).fract() < 0.10;
                let c = mix(scale(mid, 0.45), DEEP, (d * 4.0).min(1.0));
                let near = (1.0 - (x - 0.36).abs() * 0.9).max(0.0) * (1.0 - d * 4.0).max(0.0);
                light(if lane { scale(c, 1.5) } else { c }, mix(hot, WHITE, 0.4), near * (0.25 + 0.20 * m.g.lamp))
            }),
            Layer::Things => {
                for x in [0.14, 0.58] {
                    p.bar((x - 0.014, b.1), (x + 0.014, line + 0.01), hex(0x150A2C), 1.0);
                }
                p.slab((a.0 - 0.025, a.1 - 0.025), (b.0 + 0.025, b.1 + 0.025), 0.01, 1.0, |_, _| hex(0x1C1036));
                let (bars, kind, mid) = (&m.g.bars, m.seed.rem_euclid(3), ((a.0 + b.0) * 0.5, (a.1 + b.1) * 0.5));
                let (count, beat) = (m.g.count, m.g.beat);
                p.patch(a, b, |x, y, _| {
                    let (u, v) = (x - mid.0, y - mid.1);
                    let grain = 0.94 + 0.10 * hash2((x * 160.0) as i32 + count as i32, (y * 160.0) as i32);
                    let d = u.hypot(v);
                    scale(match kind {
                        // The leader before the film, running backwards.
                        0 => {
                            let sweep = (u.atan2(-v) / TAU).rem_euclid(1.0) < (beat * 0.25).fract();
                            let ring = (d - 0.125).abs() < 0.006 || (d - 0.150).abs() < 0.005 || u.abs() < 0.004 || v.abs() < 0.004;
                            if ring { hex(0x2A1A3A) } else if sweep { hex(0xE8D8F0) } else { hex(0xB8A0CC) }
                        }
                        // A heart that beats in a sea of colour.
                        1 => {
                            let k = 0.120 + 0.016 * m.g.kick;
                            let (q, w) = (u / k, v / k);
                            let inside = (q * q + (w * -1.15 + 0.25 - q.abs().sqrt() * 0.62).powi(2)) < 0.72;
                            if inside { mix(hot, WHITE, 0.25) } else { gradient(&[cold, mid_of(cold, hot), hot], (d * 3.0 - beat * 0.25).rem_euclid(1.0)) }
                        }
                        _ => {
                            // The spectrum as a city.
                            let i = ((x - a.0) / (b.0 - a.0) * 24.0).floor();
                            let top = b.1 - 0.03 - 0.31 * bars[(i as usize * 2 + 2).min(63)];
                            if y > top { mix(hot, AMBER, (y - top) * 3.0) } else { mix(hex(0x1C1450), hex(0x6A2C90), (y - a.1) * 2.6) }
                        }
                    }, grain)
                });
                for (i, x) in [-0.30f32, 0.38, 1.02].into_iter().enumerate() {
                    car(p, m, (x, 0.895 + 0.02 * (i % 2) as f32), 0.95, pick(&[hex(0x3A56C0), hot, hex(0xD8A03A)], i as i32 + m.seed));
                }
            }
            Layer::Glaze => {
                // The projector, over everybody's heads.
                let k = 0.10 + 0.05 * m.g.hat + 0.04 * m.g.lamp;
                let from = (-1.5, 0.62);
                p.patch((-1.5, 0.0), (0.7, 0.9), |x, y, c| {
                    let u = (x - from.0) / (0.36 - from.0);
                    let d = (y - from.1 - (0.325 - from.1) * u).abs() / (0.01 + 0.18 * u);
                    let dust = 0.7 + 0.6 * noise2(x * 5.0 - m.t * 0.2, y * 9.0);
                    if u > 1.0 || (a.0..b.0).contains(&x) && (a.1..b.1).contains(&y) { c } else { light(c, WHITE, k * (1.0 - d).max(0.0) * dust) }
                });
            }
        }
    }

    fn diner(&self, l: Layer, p: &mut Paint, m: &Moment) {
        let [hot, cold, mid, ..] = self.c;
        let floor = 0.78;
        match l {
            Layer::Sky => self.sky(p, 0.7),
            Layer::Far => {
                town(p, m, 0.62, 0.30, 0.16, scale(mid, 0.42), AMBER, 0.9);
                for i in 0..5 {
                    // Headlights go by outside.
                    let x = 2.0 - (m.t * (0.35 + 0.2 * hash2(i, 1)) + hash2(i, 2) * 4.0).rem_euclid(4.0);
                    p.glow((x, 0.415), 0.07, WHITE, 0.8);
                }
            }
            Layer::Base => {
                // The wall with its long window.
                p.wash(|x, y, c| {
                    let pane = (-0.20..0.40).contains(&x) || (-1.05..-0.98).contains(&x);
                    if pane && (0.15..0.45).contains(&y) && (x - 0.10).abs() > 0.006 {
                        return c;
                    }
                    if y > floor { return c }
                    let base = if y > 0.56 { if (x * 22.0).rem_euclid(1.0) < 0.5 { hex(0xC8D0E4) } else { hex(0x8890B0) } } else { mix(hex(0x2A7A8A), hex(0x1E4A6A), y) };
                    let base = if (y - 0.56).abs() < 0.012 { hex(0xF4F8FF) } else { base };
                    scale(mix(base, mid, 0.25), 0.55 + 0.20 * (1.0 - x.abs() * 0.5))
                });
                tiles(p, floor, 0.40, 0.0, |i, j| if (i + j) % 2 == 0 { hex(0xD8D0E8) } else { hex(0x2A1C40) });
                tube(p, &[(-3.0, 0.085), (3.0, 0.085)], hot, 0.75 + 0.3 * m.g.lamp);
                tube(p, &[(-3.0, 0.115), (3.0, 0.115)], cold, 0.65);
            }
            Layer::Things => {
                p.slab((-0.22, 0.135), (0.42, 0.150), 0.005, 1.0, |_, _| hex(0xC8D0E4));
                p.slab((-0.22, 0.450), (0.42, 0.468), 0.005, 1.0, |_, _| hex(0xC8D0E4));
                // The jukebox plays what you hear.
                let (x, y) = (-0.62, 0.90);
                let pop = enter(m, 0.0);
                let q = |u: f32, v: f32| (x + u, y + v * pop);
                shadow(p, (x, y), 0.24, 0.7);
                p.slab(q(-0.165, -0.52), q(0.165, 0.0), 0.155, 1.0, |_, _| hex(0x7A3A28));
                p.slab(q(-0.165, -0.30), q(0.165, 0.0), 0.02, 1.0, |i, _| mix(hex(0xB86A3A), hex(0x5A2820), ((i - x) * 6.0).abs()));
                for (k, r) in [(0, 0.148), (1, 0.122)] {
                    let c = [hot, AMBER][k];
                    let arc: Vec<P> = (0..=16).map(|i| { let a = PI + PI * i as f32 / 16.0; q(a.cos() * r, -0.365 + a.sin() * r) }).collect();
                    tube(p, &arc, c, 0.75 + 0.35 * m.g.lamp);
                    for s in [-1.0, 1.0] {
                        // Bubbles rise in the tubes at its sides.
                        p.line(q(s * r, -0.365), q(s * r, -0.03), 0.018, mix(c, WHITE, 0.2), 1.0);
                        for i in 0..5 {
                            let u = (m.t * 0.5 + i as f32 * 0.2 + r * 9.0).fract();
                            p.disc(q(s * r, -0.03 - 0.33 * u), 0.005, WHITE, 0.9);
                        }
                    }
                }
                p.slab(q(-0.095, -0.44), q(0.095, -0.24), 0.02, 1.0, |_, _| hex(0x1C1030));
                for i in 0..9 {
                    let v = m.g.bars[i * 6 + 2];
                    let u = -0.080 + 0.0185 * i as f32;
                    p.bar(q(u, -0.25 - 0.17 * v), q(u + 0.013, -0.25), mix(cold, WHITE, v * 0.5), 1.0);
                }
                p.slab(q(-0.085, -0.19), q(0.085, -0.05), 0.02, 1.0, |i, _| if ((i - x) * 60.0).rem_euclid(1.0) < 0.5 { hex(0xE8C070) } else { hex(0x5A2820) });
                // Counter, stools, and a tall milkshake.
                p.slab((0.60, 0.585), (2.4, 0.625), 0.012, 1.0, |_, y| mix(hex(0xF4F8FF), hex(0x9098B8), (y - 0.585) * 25.0));
                p.slab((0.64, 0.625), (2.4, 0.86), 0.005, 1.0, |x, y| if ((y - 0.625) * 28.0).rem_euclid(1.0) < 0.3 { hex(0xE4E8F8) } else { mix(hex(0xC8304A), hex(0x7A1830), (x - 0.64) * 1.4) });
                for i in 0..3 {
                    let x = 0.74 + 0.25 * i as f32;
                    p.bar((x - 0.010, 0.76), (x + 0.010, 0.93), hex(0xC8D0E4), 1.0);
                    p.slab((x - 0.062, 0.735), (x + 0.062, 0.775), 0.018, 1.0, |_, _| hex(0xE8405A));
                    p.oval((x, 0.932), (0.055, 0.012), 0.0, 1.0, |_, _| hex(0xA8B0C8));
                }
                p.poly(&[(0.780, 0.440), (0.860, 0.440), (0.840, 0.580), (0.800, 0.580)], hex(0xFFB8D0), 1.0);
                p.blob(&[(0.772, 0.445), (0.790, 0.400), (0.820, 0.385), (0.850, 0.400), (0.868, 0.445)], WHITE, 1.0);
                p.disc((0.820, 0.378), 0.014, hex(0xE01838), 1.0);
                p.line((0.842, 0.40), (0.875, 0.345), 0.009, cold, 1.0);
            }
            Layer::Glaze => {}
        }
    }

    fn pool(&self, l: Layer, p: &mut Paint, m: &Moment) {
        let [hot, cold, mid, ..] = self.c;
        let line = 0.66;
        match l {
            Layer::Sky => {
                self.sky(p, 0.9);
                stars(p, m, 0.40, 70, WHITE);
            }
            Layer::Far => {
                for i in 0..6 {
                    palm(p, (-1.55 + 0.62 * i as f32, line), 0.34 + 0.12 * hash2(i, 4), m.t * 0.7 + i as f32, scale(mid, 0.28));
                }
            }
            Layer::Base => {
                // The motel: a door and a window, over and over.
                p.patch((-3.0, 0.44), (3.0, line), |x, y, _| {
                    let i = (x / 0.42).floor();
                    let u = x / 0.42 - i;
                    let on = m.g.bars[((i as i32 * 9).rem_euclid(50)) as usize];
                    if y < 0.462 { return mix(hot, WHITE, 0.2) }
                    if (0.10..0.30).contains(&u) && y > 0.495 { return mix(cold, hex(0x1A5A7A), 0.6) }
                    if (0.40..0.86).contains(&u) && (0.505..0.590).contains(&y) { return mix(hex(0x5A3050), hex(0xFFD090), 0.25 + 0.7 * on) }
                    scale(mix(hex(0xC87A9A), mid, 0.45), 0.72)
                });
                p.land(|_| line, |x, y, d| if d < 0.045 { if (x * 9.0).rem_euclid(1.0) < 0.05 { hex(0x8A7AA8) } else { hex(0xC8B8D8) } } else { mix(hex(0x1AA8C8), hex(0x0E3A7A), (y - 0.705) * 3.6) });
                p.wash(|x, y, c| {
                    if y < 0.707 { return c }
                    // Light from below plays on the water.
                    let z = 1.0 / (y - 0.62);
                    let n = noise2(x * z * 1.6 + m.t * 0.5, z * 3.0 - m.t * 0.4);
                    let web = smoothstep(0.10, 0.0, (n - 0.5).abs());
                    let ring = (((x + 0.35) * 0.55).hypot((y - 0.86) * 1.6) * 26.0 - m.g.beat * PI).sin().max(0.0).powi(4);
                    light(light(c, hex(0xB8FFFF), 0.42 * web), hot, (0.16 + 0.14 * m.g.lamp) * ring)
                });
            }
            Layer::Things => {
                // The sign on its pole, with an arrow of bulbs.
                let x = 0.66;
                p.bar((x - 0.012, 0.16), (x + 0.012, line + 0.01), hex(0x1A0C34), 1.0);
                p.slab((x - 0.19, 0.085), (x + 0.19, 0.255), 0.03, 1.0, |_, _| hex(0x1E1040));
                frame(p, (x - 0.175, 0.10), (x + 0.175, 0.24), cold, 0.75 + 0.3 * m.g.lamp);
                sign(p, (x - 0.095, 0.17), 0.050, 1, AMBER, 0.95);
                sign(p, (x + 0.075, 0.17), 0.052, m.seed, hot, if m.g.count.is_multiple_of(2) { 1.0 } else { 0.5 });
                for i in 0..9 {
                    let u = i as f32 / 8.0;
                    let q = if i < 6 { (x + 0.24 - 0.05 * u, 0.09 + 0.28 * u) } else { (x + 0.20 + 0.05 * (i - 7) as f32, 0.31) };
                    let on = m.g.count as i32 % 9 == i || i >= 6;
                    p.disc(q, 0.010, if on { WHITE } else { scale(AMBER, 0.6) }, 1.0);
                }
                // A flamingo keeps the beat on the water.
                let (fx, fy) = (0.52, 0.845 + 0.008 * (m.g.beat * PI).sin());
                let pink = hex(0xFF7AB4);
                p.oval((fx, fy), (0.140, 0.034), 0.0, 1.0, |_, v| mix(pink, hex(0xC83A7A), v * 0.5 + 0.5));
                p.path(&super::couple::smooth(&[(fx - 0.09, fy - 0.01), (fx - 0.13, fy - 0.07), (fx - 0.07, fy - 0.12), (fx - 0.10, fy - 0.17), (fx - 0.15, fy - 0.15), (fx - 0.11, fy - 0.17), (fx - 0.06, fy - 0.11), (fx - 0.11, fy - 0.06)]), 0.024, pink, 1.0);
                p.limb((fx - 0.145, fy - 0.152), (fx - 0.170, fy - 0.130), 0.011, 0.005, hex(0x1A0C20), 1.0);
                p.blob(&[(fx + 0.02, fy - 0.02), (fx + 0.10, fy - 0.09), (fx + 0.16, fy - 0.03), (fx + 0.08, fy)], mix(pink, WHITE, 0.2), 1.0);
            }
            Layer::Glaze => {}
        }
    }

    fn set(&self, l: Layer, p: &mut Paint, m: &Moment) {
        let [hot, cold, mid, foot, _] = self.c;
        let line = 0.70;
        match l {
            Layer::Sky => p.wash(|x, y, _| {
                // A painted backdrop without a corner.
                let d = (x - 0.05).hypot((y - 0.45) * 1.3);
                mix(mix(foot, mid, 0.35), scale(mid, 0.45), smoothstep(0.05, 1.1, d))
            }),
            Layer::Far => {
                for i in 0..9 {
                    // Loose shapes in the fashion of the time.
                    let r = |k| hash2(i + m.seed * 3, k);
                    let at = (-1.35 + 0.34 * i as f32 + 0.06 * r(1), 0.10 + 0.50 * r(2));
                    let (c, s) = (pick(&TUBES, i + m.seed), 0.030 + 0.022 * r(3));
                    let a = m.t * 0.2 * (r(4) - 0.5) + r(5) * 6.0;
                    let q = |k: f32| (at.0 + (a + k).cos() * s, at.1 + (a + k).sin() * s);
                    match i % 3 {
                        0 => p.path(&[q(0.0), q(TAU / 3.0), q(TAU / 1.5), q(0.0)], 0.007, c, 0.45),
                        1 => p.ring(at, s, 0.007, c, 0.45),
                        _ => p.path(&(0..6).map(|k| (at.0 + (k as f32 - 2.5) * s * 0.7, at.1 + if k % 2 == 0 { s * 0.4 } else { -s * 0.4 })).collect::<Vec<P>>(), 0.007, c, 0.45),
                    }
                }
            }
            Layer::Base => {
                p.mirror(line, m.t, 0.25, |x, d, _, c| light(mix(hex(0x120A28), c, 0.55 * (1.0 - d)), hot, 0.12 * (1.0 - (x - 0.05).abs()).max(0.0)));
                p.oval((0.06, 0.885), (0.34, 0.055), 0.0, 1.0, |u, v| if u.hypot(v) > 0.93 { mix(cold, WHITE, 0.5 * m.g.lamp) } else { mix(hex(0x2A1A50), hex(0x4A2C80), 0.5 - 0.5 * v) });
            }
            Layer::Things => {
                // The camera on its crane looks at the dancer.
                let bob = 0.012 * (m.g.beat * PI * 0.5).sin();
                let (x, y) = (-0.66, 0.445 + bob);
                p.limb((-1.50, 0.86), (x - 0.02, y + 0.06), 0.022, 0.012, hex(0x4A4468), 1.0);
                p.limb((-1.50, 0.80), (x - 0.02, y + 0.05), 0.006, 0.006, hex(0x6A6488), 1.0);
                p.slab((x - 0.15, y - 0.065), (x + 0.045, y + 0.065), 0.014, 1.0, |_, j| mix(hex(0x4A4660), hex(0x1C1830), (j - y + 0.065) * 7.0));
                for (dx, r) in [(-0.105, 0.052), (-0.015, 0.045)] {
                    p.disc((x + dx, y - 0.095), r, hex(0x2A2640), 1.0);
                    super::props::around((x + dx, y - 0.095), (r * 0.55, r * 0.55), 3, m.g.way * 1.2, |q, _, _| p.disc(q, r * 0.18, hex(0x8A86A8), 1.0));
                }
                let c = (-0.585, 0.445 + bob);
                p.disc(c, 0.070, hex(0x15121F), 1.0);
                p.oval(c, (0.060, 0.060), 0.0, 1.0, |u, v| mix(mix(cold, hex(0x201848), (u.hypot(v) * 1.2).min(1.0)), WHITE, smoothstep(0.30, 0.10, (u + 0.35).hypot(v + 0.35))));
                p.disc((x - 0.125, y - 0.035), 0.010, hex(0xFF2040), 0.4 + 0.6 * (m.g.count % 2) as f32);
                // A lamp with barn doors.
                let q = (0.80, 0.235);
                p.line((q.0 + 0.03, q.1), (q.0 + 0.10, 0.90), 0.012, hex(0x2A2640), 1.0);
                for d in [-0.10, 0.10] {
                    p.line((q.0 + 0.09, 0.78), (q.0 + 0.10 + d, 0.92), 0.010, hex(0x2A2640), 1.0);
                }
                p.poly(&[(q.0 - 0.03, q.1 - 0.075), (q.0 + 0.09, q.1 - 0.05), (q.0 + 0.09, q.1 + 0.05), (q.0 - 0.03, q.1 + 0.075)], hex(0x2A2640), 1.0);
                p.oval((q.0 - 0.03, q.1), (0.022, 0.066), 0.0, 1.0, |_, _| mix(AMBER, WHITE, 0.6 + 0.3 * m.g.lamp));
            }
            Layer::Glaze => cone(p, (0.77, 0.235), (0.02, 0.62), (0.05, 0.34), mix(AMBER, WHITE, 0.4), 0.16 + 0.12 * m.g.lamp),
        }
    }

    fn arcade(&self, l: Layer, p: &mut Paint, m: &Moment) {
        let [hot, cold, mid, ..] = self.c;
        let floor = 0.80;
        match l {
            Layer::Sky => {}
            Layer::Far => p.wash(|x, y, _| {
                let shade = smoothstep(0.0, floor, y) * (1.0 - 0.3 * x.abs());
                let star = hash2((x * 34.0).floor() as i32, (y * 34.0).floor() as i32) > 0.975;
                mix(scale(mid, 0.28), if star { pick(&TUBES, (x * 34.0) as i32) } else { mid }, if star { 0.5 } else { 0.55 * shade })
            }),
            Layer::Base => {
                for i in 0..3 {
                    let y = 0.050 + 0.040 * i as f32;
                    p.beam((-3.0, y), (3.0, y), 0.006, 0.04, pick(&TUBES, i + m.g.count as i32 / 2), 0.45 + 0.25 * m.g.lamp);
                }
                p.land(|_| floor, |x, y, d| {
                    // That carpet.
                    let z = 1.0 / (d + 0.16);
                    let (u, v) = (x * z * 2.1, z * 5.5);
                    let n = hash2(u.floor() as i32, v.floor() as i32);
                    let (a, b) = (u.rem_euclid(1.0) - 0.5, v.fract() - 0.5);
                    let mark = if n < 0.3 { (a.hypot(b) - 0.25).abs() < 0.08 } else if n < 0.6 { (a - b).abs() < 0.10 } else { a.abs() + b.abs() < 0.18 };
                    if mark { scale(pick(&TUBES, (n * 50.0) as i32), 0.62) } else { mix(hex(0x1E0A48), DEEP, (y - floor) * 4.0) }
                });
            }
            Layer::Things => {
                for i in 0..4 {
                    let x = 0.36 + 0.36 * i as f32;
                    let c = pick(&TUBES, i + m.seed);
                    let (w, top) = (0.148, 0.25);
                    p.poly(&[(x - w, top), (x + w, top), (x + w, floor + 0.03), (x - w, floor + 0.03)], hex(0x0C0522), 1.0);
                    p.slab((x - w + 0.01, top + 0.012), (x + w - 0.01, top + 0.075), 0.008, 1.0, |u, _| mix(c, WHITE, 0.35 + 0.35 * ((u - x) * 30.0 + m.t * 3.0).sin()));
                    let (bars, step, kind) = (&m.g.bars, m.g.count as i32, (i + m.seed) % 3);
                    p.slab((x - w + 0.022, top + 0.10), (x + w - 0.022, top + 0.285), 0.012, 1.0, |u, y| {
                        let (gx, gy) = (((u - x + w) * 110.0) as i32, ((y - top - 0.10) * 110.0) as i32);
                        let on = match kind {
                            0 => {
                                let (cx, cy) = ((gx + step % 4).rem_euclid(8), gy.rem_euclid(6));
                                gy < 14 && cy < 4 && cx < 6 && hash2((cx - 3).abs() * 5 + cy, 77) > 0.35 || gy == 18 && (gx - 14 - step % 6).abs() < 3
                            }
                            1 => gx % 3 != 0 && (20 - gy) as f32 <= bars[((gx * 2) as usize).min(63)] * 19.0,
                            _ => (gx + gy + step * 2).rem_euclid(9) < 3 && (gx - 15).abs() + (gy - 10).abs() < 13,
                        };
                        if on { mix(c, WHITE, 0.45) } else { scale(c, 0.13) }
                    });
                    p.poly(&[(x - w - 0.01, top + 0.325), (x + w + 0.01, top + 0.325), (x + w + 0.03, top + 0.375), (x - w - 0.03, top + 0.375)], hex(0x2E1470), 1.0);
                    p.disc((x - 0.06, top + 0.325), 0.014, hex(0xFF2A4A), 1.0);
                    for k in 0..3 {
                        p.disc((x + 0.02 + 0.035 * k as f32, top + 0.348), 0.009, if (step + k) % 3 == 0 { WHITE } else { AMBER }, 1.0);
                    }
                    for s in [-w, w] {
                        p.line((x + s, top), (x + s, floor), 0.006, c, 0.9);
                    }
                }
                // Prizes in the glass box.
                let (x, y) = (-0.72, 0.86);
                p.slab((x - 0.16, y - 0.50), (x + 0.16, y), 0.012, 1.0, |_, _| hex(0x8A2A6A));
                p.slab((x - 0.145, y - 0.44), (x + 0.145, y - 0.15), 0.006, 1.0, |_, j| mix(hex(0x4A3A9A), hex(0x1C1450), (j - y + 0.44) * 3.0));
                for i in 0..9 {
                    let r = |k| hash2(i, k + 3);
                    let q = (x - 0.115 + 0.029 * i as f32, y - 0.175 - 0.03 * r(1));
                    p.disc(q, 0.026, pick(&TUBES, i), 1.0);
                    p.disc((q.0 - 0.014, q.1 - 0.022), 0.009, pick(&TUBES, i), 1.0);
                    p.disc((q.0 + 0.014, q.1 - 0.022), 0.009, pick(&TUBES, i), 1.0);
                }
                let c = x + 0.09 * (m.g.beat * PI * 0.25).sin();
                p.line((c, y - 0.44), (c, y - 0.33), 0.006, hex(0xC8D0E4), 1.0);
                for s in [-1.0, 1.0] {
                    p.path(&[(c, y - 0.33), (c + s * 0.022, y - 0.305), (c + s * 0.012, y - 0.280)], 0.007, hex(0xC8D0E4), 1.0);
                }
                frame(p, (x - 0.16, y - 0.50), (x + 0.16, y - 0.455), hot, 0.6 + 0.3 * m.g.lamp);
            }
            Layer::Glaze => p.glow((0.36, 0.44), 0.40, cold, 0.10 + 0.12 * m.g.lamp),
        }
    }

    /// Inside the machine.
    fn game(&self, l: Layer, p: &mut Paint, m: &Moment) {
        let [hot, cold, mid, ..] = self.c;
        let line = 0.62;
        let px = |p: &mut Paint, at: P, s: f32, rows: &[u16], c: Rgb| {
            for (j, row) in rows.iter().enumerate() {
                for i in 0..11 {
                    if row >> (10 - i) & 1 == 1 {
                        let q = (at.0 + (i as f32 - 5.5) * s, at.1 + (j as f32 - rows.len() as f32 * 0.5) * s);
                        p.bar(q, (q.0 + s * 1.05, q.1 + s * 1.05), c, 1.0);
                    }
                }
            }
        };
        match l {
            Layer::Sky => {
                p.wash(|_, y, _| mix(hex(0x05030F), scale(mid, 0.55), smoothstep(0.2, line, y)));
                stars(p, m, 0.5, 60, WHITE);
            }
            Layer::Far => p.wash(|x, y, c| {
                // Mountains made of steps.
                let s = 0.035;
                let i = (x / s).floor();
                let top = line - ((0.10 + 0.20 * noise2(i * 0.13 + 3.0, 1.0)) / s).floor() * s;
                if y > top && y < line { if y < top + s * 0.4 { cold } else { mix(scale(mid, 0.7), hex(0x120A30), (y - top) * 5.0) } } else { c }
            }),
            Layer::Base => {
                let go = m.g.way * 0.6 + m.t * 0.25;
                p.land(|_| line, |x, _, d| {
                    let z = 0.10 / (d + 0.012);
                    let grid = |a: f32, w: f32| smoothstep(w, w * 0.3, (a - a.round()).abs());
                    let k = grid(x / (d + 0.02) * 1.3, 0.05 + 0.03 * z).max(grid(z * 1.5 + go, 0.05 + 0.05 * z)) * smoothstep(3.6, 0.5, z);
                    mix(hex(0x0A0520), mix(cold, hot, d * 2.0), k * (0.55 + 0.35 * m.g.lamp))
                });
            }
            Layer::Things => {
                const ALIEN: [&[u16]; 2] = [
                    &[0b00100000100, 0b00010001000, 0b00111111100, 0b01101110110, 0b11111111111, 0b10111111101, 0b10100000101, 0b00011011000],
                    &[0b00100000100, 0b10010001001, 0b10111111101, 0b11101110111, 0b11111111111, 0b00111111100, 0b00100000100, 0b01000000010],
                ];
                let step = (m.g.count % 4) as f32 * 0.02 - 0.03;
                for i in 0..3 {
                    px(p, (0.40 + 0.20 * i as f32 + step, 0.17), 0.0135, ALIEN[(m.g.count % 2) as usize], pick(&TUBES, i));
                }
                // Blocks to stand on, with a coin over each.
                for (i, (x, y)) in [(-0.95f32, 0.60f32), (0.62, 0.62)].into_iter().enumerate() {
                    for k in 0..4 {
                        let q = (x + 0.072 * k as f32, y);
                        p.bar(q, (q.0 + 0.068, q.1 + 0.066), hex(0xC85A2A), 1.0);
                        p.bar((q.0 + 0.004, q.1 + 0.004), (q.0 + 0.064, q.1 + 0.018), hex(0xFFA85A), 1.0);
                        p.bar((q.0 + 0.030, q.1 + 0.030), (q.0 + 0.038, q.1 + 0.062), hex(0x7A2A1A), 1.0);
                    }
                    let c = (x + 0.14, y - 0.075 - 0.02 * m.g.kick);
                    let turn = (m.g.beat * PI * 0.5 + i as f32).cos().abs().max(0.12);
                    p.oval(c, (0.030 * turn, 0.036), 0.0, 1.0, |u, _| if u.abs() < 0.3 { AMBER } else { hex(0xFFE070) });
                }
                // Life: hearts in a row.
                const HEART: &[u16] = &[0b01100011000, 0b11110111100, 0b11111111100, 0b01111111000, 0b00111110000, 0b00011100000, 0b00001000000];
                for i in 0..3 {
                    px(p, (-0.90 + 0.12 * i as f32, 0.085), 0.0085, HEART, if i < 2 || m.g.count.is_multiple_of(2) { hex(0xFF3A5A) } else { hex(0x4A1A3A) });
                }
            }
            Layer::Glaze => {
                let s = p.eye.len(1.0) / 90.0;
                p.map(|_, y, c| scale(c, if (y / s).rem_euclid(2.0) < 1.0 { 1.04 } else { 0.90 }));
            }
        }
    }

    fn floor(&self, l: Layer, p: &mut Paint, m: &Moment) {
        let [hot, cold, mid, ..] = self.c;
        let line = 0.56;
        let ball = (0.42, 0.215);
        match l {
            Layer::Sky => {}
            Layer::Far => {
                let turn = m.g.beat * 0.12 + m.t * 0.10;
                p.wash(|x, y, _| {
                    let c = mix(scale(mid, 0.38), scale(mid, 0.85), y / line);
                    let c = scale(c, 0.80 + 0.35 * ((x * 9.0).rem_euclid(1.0) - 0.5).abs());
                    // Spots of light wander over the walls.
                    let (dx, dy) = (x - ball.0, y - ball.1);
                    let d = dx.hypot(dy);
                    let (a, b) = (dy.atan2(dx) / TAU * 34.0 + turn * 9.0, (d + 0.02).ln() * 6.5);
                    let (i, j) = (a.floor(), b.floor());
                    let h = hash2((i as i32).rem_euclid(34), j as i32);
                    let k = smoothstep(0.34, 0.12, ((a - i - 0.5) * 1.1).hypot(b - j - 0.5)) * (h > 0.55) as i32 as f32;
                    light(c, pick(&TUBES, (h * 40.0) as i32), k * (0.20 + 0.25 * m.g.lamp))
                });
            }
            Layer::Base => {
                for i in 0..4 {
                    // Arches of light behind the dancers.
                    let k = i as f32;
                    let on = 0.18 + 0.50 * m.g.bars[(6 + i * 11) as usize];
                    let q: Vec<P> = (0..=20).map(|j| { let a = PI + PI * j as f32 / 20.0; (-0.10 + a.cos() * (0.18 + 0.115 * k), line + a.sin() * (0.15 + 0.085 * k)) }).collect();
                    tube(p, &q, pick(&TUBES, i + m.g.count as i32), on);
                }
                let (bars, flip) = (&m.g.bars, m.g.count as i32);
                tiles(p, line, 0.42, 0.0, |i, j| scale(pick(&TUBES, i * 3 + j * 5 + flip), 0.16 + 0.90 * bars[(i * 7 + j * 11).rem_euclid(56) as usize].powf(1.3)));
                p.patch((-3.0, line), (3.0, line + 0.16), |x, y, c| light(c, hot, 0.4 * (1.0 - (y - line) / 0.16) * (1.0 - x.abs() * 0.5).max(0.0)));
            }
            Layer::Things => {
                mirrors(p, m, ball, 0.135);
                for (x, y, k, s) in [(-0.66, 0.89, 1, 0.52), (0.62, 0.90, 3, 0.54)] {
                    shadow(p, (x, y), 0.15, 0.7);
                    actor::draw(p, (x, y), s, &actor::disco(m.g.beat + k as f32, 1.0), &wear(m.seed + k), &self.lit(if x < 0.0 { 1.0 } else { -1.0 }, m.g.count));
                }
            }
            Layer::Glaze => {
                for i in 0..5 {
                    // Rays thrown on the snare.
                    let (s, co) = (i as f32 * 1.1 + m.g.beat * 0.2).sin_cos();
                    let k = 0.05 + 0.20 * m.g.snare * (hash2(i, m.g.count as i32) > 0.4) as i32 as f32;
                    p.beam(ball, (ball.0 + co * 2.2, ball.1 + s.abs() * 1.6), 0.004, 0.05, if i % 2 == 0 { hot } else { cold }, k);
                }
            }
        }
    }

    fn rink(&self, l: Layer, p: &mut Paint, m: &Moment) {
        let [hot, cold, mid, ..] = self.c;
        let line = 0.62;
        match l {
            Layer::Sky => {}
            Layer::Far => p.wash(|x, y, _| {
                let brick = ((x * 8.0 + 0.5 * ((y * 18.0).floor() as i32 % 2) as f32).rem_euclid(1.0) < 0.05) || (y * 18.0).rem_euclid(1.0) < 0.10;
                scale(mix(scale(mid, 0.55), mid, y / line), if brick { 0.70 } else { 0.92 })
            }),
            Layer::Base => {
                p.land(|_| line, |x, y, d| {
                    let shine = noise2(x * 1.5, d * 7.0) * 0.4;
                    let c = light(mix(mix(mid, hex(0x7A4AB0), 0.5), scale(mid, 0.30), smoothstep(0.0, 0.42, d)), hot, 0.25 * shine);
                    let lane = ((x / (d + 0.35) * 0.9).powi(2) + ((y - 0.80) / 0.14).powi(2)).sqrt();
                    if (lane - 1.0).abs() < 0.035 { mix(c, cold, 0.8) } else { c }
                });
                p.beam((-3.0, line - 0.045), (3.0, line - 0.045), 0.009, 0.05, cold, 0.55 + 0.25 * m.g.lamp);
                p.beam((-3.0, line - 0.005), (3.0, line - 0.005), 0.007, 0.03, hot, 0.5);
            }
            Layer::Things => {
                let pulse = |k: u32| if m.g.count % 2 == k { 1.0 } else { 0.55 };
                sign(p, (0.66, 0.20), 0.110 + 0.010 * m.g.kick, m.seed, hot, pulse(0));
                sign(p, (0.40, 0.22), 0.080, m.seed + 2, AMBER, pulse(1));
                sign(p, (-0.86, 0.20), 0.095, m.seed + 1, cold, pulse(1));
                for i in 0..2 {
                    let a = m.g.beat * 0.20 + i as f32 * PI + 1.2;
                    let at = |a: f32| (0.04 + a.cos() * 0.74, 0.835 + a.sin() * 0.060);
                    let q = at(a);
                    let go = -a.sin();
                    let c = pick(&TUBES, i + 1);
                    // Light trails from the skates.
                    for k in 0..8 {
                        p.beam(at(a - 0.05 * k as f32), at(a - 0.05 * (k + 1) as f32), 0.005, 0.018, c, 0.7 * (1.0 - k as f32 / 8.0));
                    }
                    let size = 0.40 + (q.1 - 0.80) * 1.0;
                    let b = actor::skate(m.g.beat + i as f32, go);
                    actor::draw(p, q, size, &b, &wear(m.seed + i + 5), &self.lit(-go, m.g.count));
                    wheels(p, q, size, &b);
                }
            }
            Layer::Glaze => {}
        }
    }

    fn karaoke(&self, l: Layer, p: &mut Paint, m: &Moment) {
        let [hot, cold, mid, ..] = self.c;
        let floor = 0.80;
        let (a, b) = ((-0.815, 0.210), (-0.385, 0.480));
        match l {
            Layer::Sky => {}
            Layer::Far => p.wash(|x, y, _| {
                // Quilted walls.
                let (u, v) = ((x + y) * 7.0, (x - y) * 7.0);
                let k = (u.fract().abs() - 0.5).abs().max((v.fract().abs() - 0.5).abs());
                scale(mix(mix(mid, hot, 0.18), scale(mid, 0.35), y * 0.9), 0.62 + 0.45 * (0.5 - k) + 0.10)
            }),
            Layer::Base => {
                tube(p, &[(-3.0, 0.07), (3.0, 0.07)], cold, 0.55 + 0.3 * m.g.lamp);
                p.land(|_| floor, |x, y, d| mix(mix(hex(0x5A2A70), hex(0x1C0E34), d * 5.0), hot, 0.10 * noise2(x * 5.0, y * 40.0)));
                p.glow((-0.60, 0.35), 0.75, mix(cold, WHITE, 0.3), 0.16 + 0.12 * m.g.lamp);
            }
            Layer::Things => {
                p.slab((a.0 - 0.022, a.1 - 0.022), (b.0 + 0.022, b.1 + 0.022), 0.012, 1.0, |_, _| hex(0x0E0A18));
                let bars = &m.g.bars;
                let at = (m.g.beat * 0.25).fract();
                p.patch(a, b, |x, y, _| {
                    let (u, v) = ((x - a.0) / (b.0 - a.0), (y - a.1) / (b.1 - a.1));
                    let c = mix(mix(hot, hex(0xFFB86A), v), mix(cold, mid, v), u);
                    // Lines of a song, coloured as it goes.
                    for (j, y0) in [0.62, 0.80].into_iter().enumerate() {
                        let word = hash2((u * 9.0) as i32 + j as i32 * 20, 4) > 0.22;
                        if (0.10..0.90).contains(&u) && (v - y0).abs() < 0.045 && word && (u * 9.0).fract() < 0.82 {
                            return if (u - 0.10) / 0.80 < at * 2.0 - j as f32 { hex(0xFFE84A) } else { WHITE };
                        }
                    }
                    let top = 0.50 - 0.30 * bars[((u * 40.0) as usize).min(63)];
                    if v > top && v < 0.50 { mix(c, WHITE, 0.45) } else { c }
                });
                // Friends on the sofa.
                p.slab((0.46, 0.60), (1.9, 0.90), 0.05, 1.0, |_, y| mix(hex(0xB8305A), hex(0x5A1838), (y - 0.60) * 3.5));
                for i in 0..2 {
                    let x = 0.62 + 0.27 * i as f32;
                    let clap = 0.05 + 0.05 * (m.g.beat * PI).cos().abs();
                    let b = actor::sit(m.g.beat + i as f32 * 0.5, 0.30, (-clap, -0.66), (clap, -0.66));
                    actor::draw(p, (x, 0.955), 0.52, &b, &wear(m.seed + 7 + i * 3), &self.lit(-1.0, m.g.count));
                }
                p.slab((0.34, 0.835), (0.52, 0.855), 0.006, 1.0, |_, _| hex(0xC8D0E4));
                p.bar((0.42, 0.85), (0.44, 0.95), hex(0x8890B0), 1.0);
                p.poly(&[(0.38, 0.770), (0.42, 0.770), (0.412, 0.836), (0.388, 0.836)], mix(cold, WHITE, 0.3), 1.0);
                p.poly(&[(0.45, 0.785), (0.48, 0.785), (0.474, 0.836), (0.456, 0.836)], AMBER, 1.0);
            }
            Layer::Glaze => {
                for i in 0..26 {
                    let r = |k| hash2(i, k + 60);
                    let x = (r(1) * 2.6 + m.t * 0.05).rem_euclid(2.6) - 1.3;
                    p.disc((x, 0.12 + 0.62 * r(2)), 0.007, pick(&TUBES, i), 0.15 + 0.20 * m.g.lamp);
                }
            }
        }
    }

    /// A landscape of tape.
    fn tape(&self, l: Layer, p: &mut Paint, m: &Moment) {
        let [hot, cold, mid, foot, _] = self.c;
        match l {
            Layer::Sky => {
                self.sky(p, 1.15);
                stars(p, m, 0.6, 60, WHITE);
            }
            Layer::Far => {
                for i in 0..5 {
                    // Small cassettes drift like clouds.
                    let r = |k| hash2(i, k + 9);
                    let x = (r(1) * 4.0 + m.t * 0.03 * (0.5 + r(2))).rem_euclid(4.0) - 2.0;
                    let (y, s) = (0.12 + 0.40 * r(3), 0.05 + 0.03 * r(4));
                    let c = mix(mid, foot, 0.35 + 0.3 * r(5));
                    p.slab((x - s, y - s * 0.6), (x + s, y + s * 0.6), s * 0.15, 0.8, |_, _| c);
                    for d in [-0.4, 0.4] {
                        p.disc((x + d * s, y), s * 0.2, scale(c, 0.6), 0.8);
                    }
                }
            }
            Layer::Base => {
                // The ribbon it all runs on.
                for (k, (c, w)) in [(scale(mid, 0.35), 0.16), (hex(0x3A2430), 0.12)].into_iter().enumerate() {
                    let y = |x: f32| 0.875 + 0.035 * (x * 2.6 + m.t * 0.4).sin() + 0.012 * k as f32;
                    p.wash(|x, v, old| {
                        let d = (v - y(x)) / w;
                        if !(-0.25..1.6).contains(&d) { return old }
                        let shine = (1.0 - ((d - 0.10) / 0.12).abs()).max(0.0) * (0.5 + 0.5 * (x * 9.0 - m.g.way * 3.0).sin());
                        mix(old, light(c, mix(hot, WHITE, 0.3), 0.7 * shine), smoothstep(-0.25, -0.18, d) * smoothstep(1.6, 0.9, d))
                    });
                }
            }
            Layer::Things => {
                let pop = enter(m, 0.0).max(0.05);
                let turn: f32 = -0.08 + 0.02 * (m.t * 0.5).sin();
                let c = (0.44, 0.36 + 0.010 * (m.g.beat * PI).sin());
                let (s, co) = turn.sin_cos();
                let q = |x: f32, y: f32| (c.0 + (x * co - y * s) * pop, c.1 + (x * s + y * co) * pop);
                let quad = |a: P, b: P| [q(a.0, a.1), q(b.0, a.1), q(b.0, b.1), q(a.0, b.1)];
                p.poly(&quad((-0.40, -0.25), (0.40, 0.25)), hex(0x0C0618), 1.0);
                p.poly(&quad((-0.385, -0.235), (0.385, 0.235)), hex(0xE8E0F4), 1.0);
                p.poly(&quad((-0.345, -0.205), (0.345, 0.135)), hot, 1.0);
                for (i, t) in [mix(hot, foot, 0.5), AMBER, cold].into_iter().enumerate() {
                    let y = 0.020 + 0.035 * i as f32;
                    p.poly(&quad((-0.345, y), (0.345, y + 0.035)), t, 1.0);
                }
                p.poly(&quad((-0.320, -0.190), (0.320, -0.125)), WHITE, 1.0);
                for k in 0..2 {
                    let y = -0.172 + 0.024 * k as f32;
                    p.line(q(-0.29, y), q(0.10 + 0.12 * k as f32, y), 0.006, hex(0x4A3A80), 1.0);
                }
                p.poly(&quad((-0.235, -0.095), (0.235, 0.060)), hex(0x1A1030), 1.0);
                // One reel gives, the other takes.
                let u = (m.t * 0.02).fract();
                for (x, r) in [(-0.140, 0.095 - 0.045 * u), (0.140, 0.050 + 0.045 * u)] {
                    let at = q(x, -0.018);
                    p.disc(at, r.min(0.072), hex(0x4A2C30), 1.0);
                    p.disc(at, 0.036, WHITE, 1.0);
                    super::props::around(at, (0.024, 0.024), 6, m.g.way * 1.5, |v, _, _| p.line(at, v, 0.008, hex(0x1A1030), 1.0));
                }
                p.poly(&quad((-0.20, 0.165), (0.20, 0.235)), hex(0xB8A8D0), 1.0);
                for x in [-0.13, 0.0, 0.13] {
                    p.disc(q(x, 0.200), 0.013, hex(0x1A1030), 1.0);
                }
            }
            Layer::Glaze => {}
        }
    }

    fn skyline(&self, l: Layer, p: &mut Paint, m: &Moment) {
        let [hot, cold, mid, ..] = self.c;
        let line = 0.78;
        let (x0, x1, y0, y1) = (0.06, 0.74, 0.14, 0.50);
        match l {
            Layer::Sky => {
                self.sky(p, line);
                stars(p, m, 0.35, 70, WHITE);
            }
            Layer::Far => {
                town(p, m, line, 0.38, 0.13, scale(mid, 0.62), AMBER, 0.45);
                town(p, m, line, 0.24, 0.19, scale(mid, 0.26), AMBER, 0.9);
            }
            Layer::Base => {
                let (a, b) = p.eye.span();
                for i in (a / 0.21).floor() as i32..=(b / 0.21) as i32 {
                    // Tubes run along the edges of the houses in front.
                    let n = i * 3 + m.seed;
                    let (u, v, tall) = (i as f32 * 0.21 + 0.010, (i + 1) as f32 * 0.21 - 0.010, 0.07 + 0.13 * hash2(n, 2));
                    let k = 0.25 + 0.55 * m.g.bars[(n.rem_euclid(9) * 6) as usize];
                    p.bar((u, line - tall), (v, line), hex(0x100728), 1.0);
                    tube(p, &[(u, line), (u, line - tall), (v, line - tall), (v, line)], pick(&TUBES, n), k);
                }
                p.mirror(line, m.t, 0.8, |_, d, crest, c| light(mix(hex(0x0D0630), c, 0.70 * (1.0 - 0.6 * d)), cold, crest * 0.10));
            }
            Layer::Things => {
                for x in [0.20, 0.60] {
                    p.bar((x - 0.012, y1), (x + 0.012, line), hex(0x0A041C), 1.0);
                }
                p.slab((x0 - 0.02, y0 - 0.02), (x1 + 0.02, y1 + 0.02), 0.02, 1.0, |_, _| hex(0x0A041C));
                let bars = &m.g.bars;
                p.patch((x0, y0), (x1, y1), |x, y, c| {
                    let (u, v) = ((x - x0) / (x1 - x0) * 18.0, (y1 - y) / (y1 - y0) * 13.0);
                    let (i, j) = (u.floor(), v.floor());
                    if u - i < 0.16 || v - j < 0.22 {
                        return c;
                    }
                    let on = bars[((i as usize) * 3).min(63)] * 13.5 > j;
                    let c = gradient(&[cold, mix(cold, hot, 0.5), hot, AMBER], j / 12.0);
                    if on { mix(c, WHITE, 0.15) } else { scale(c, 0.13) }
                });
                frame(p, (x0 - 0.02, y0 - 0.02), (x1 + 0.02, y1 + 0.02), cold, 0.70 + 0.3 * m.g.lamp);
                // A monorail crosses in front.
                let x = 2.6 - (m.t * 0.42 + m.seed as f32).rem_euclid(5.0);
                p.bar((-4.0, 0.700), (4.0, 0.712), hex(0x0A041C), 1.0);
                p.slab((x, 0.655), (x + 0.75, 0.702), 0.02, 1.0, |i, _| if ((i - x) * 14.0).rem_euclid(1.0) < 0.65 { mix(AMBER, WHITE, 0.4) } else { hex(0x2A1258) });
            }
            Layer::Glaze => {}
        }
    }
}

fn mid_of(a: Rgb, b: Rgb) -> Rgb {
    mix(a, b, 0.5)
}

/// Rollers under both feet.
fn wheels(p: &mut Paint, at: P, size: f32, b: &Body) {
    for f in b.feet {
        for w in [-0.022, 0.022] {
            p.disc((at.0 + (f.0 + w) * size, at.1 + (f.1 + 0.036) * size), 0.012 * size, AMBER, 1.0);
        }
    }
}

fn tone_of(s: &Set) -> Rgb {
    pick(&TUBES, s.seed)
}

/// Brightness of a tube since it was switched on: two flickers, then it holds.
fn strike(t: f32) -> f32 {
    if t < -0.05 { 0.0 } else if t < 0.0 { 0.9 } else if t < 0.03 { 0.35 } else { 1.0 + 0.6 * (-(t - 0.03) * 6.0).exp() }
}

impl Film for Neon {
    fn look(&self) -> Look {
        Look {
            face: || face(include_bytes!("../../assets/fonts/Righteous-Regular.ttf")),
            tempo: Tempo { range: (80.0, 160.0), steps: &[(100.0, 16.0), (118.0, 8.0), (135.0, 4.0), (f32::MAX, 4.0)], free: false, calm: false },
            size: 0.165,
            gap: 0.055,
            even: false,
            flow: 4.0,
            leave: 0.70,
            tilt: 0.09,
            whip: true,
            night: NIGHT,
            ink: hex(0xFF9AD4),
            soft: hex(0xC9C4F4),
            upper: true,
            ready: "Press play",
            paused: "Be right back",
        }
    }

    fn song(&mut self, seed: i32) {
        self.seed = seed;
    }

    fn hear(&mut self, g: &Groove, dt: f32) {
        // Synthwave is slow, disco sits in the middle, pop comes in blue.
        let want = match g.step { 0 => 0, 1 => 1, _ => (self.seed % 3) as usize };
        lean(&mut self.mood, want, dt);
        self.c = tones(&MOODS, &self.mood);
    }

    fn spots(&self) -> &'static [Spot] {
        &STRIP
    }

    fn paint(&self, scene: usize, layer: Layer, p: &mut Paint, m: &Moment) {
        match scene {
            ROAD => self.road(layer, p, m),
            DRIVEIN => self.drivein(layer, p, m),
            DINER => self.diner(layer, p, m),
            POOL => self.pool(layer, p, m),
            SET => self.set(layer, p, m),
            ARCADE => self.arcade(layer, p, m),
            GAME => self.game(layer, p, m),
            FLOOR => self.floor(layer, p, m),
            RINK => self.rink(layer, p, m),
            KARAOKE => self.karaoke(layer, p, m),
            TAPE => self.tape(layer, p, m),
            _ => self.skyline(layer, p, m),
        }
    }

    fn hero(&self, scene: usize, m: &Moment) -> Option<Hero> {
        let beat = m.g.beat;
        let (at, size, body) = match scene {
            ROAD => return None,
            DRIVEIN => ((-0.72, 0.915), 0.52, actor::disco(beat * 0.5, 0.8)),
            DINER => ((-0.14, 0.915), 0.60, actor::disco(beat, 1.0)),
            POOL => ((-0.42, 0.720), 0.44, actor::disco(beat, 1.0)),
            SET => ((0.06, 0.885), 0.62, actor::disco(beat, 1.2)),
            ARCADE => ((0.36, 0.955), 0.60, actor::play(beat, 0.8, (-0.13, -0.60), (0.12 + 0.02 * m.g.snare, -0.61))),
            GAME => {
                let hop = ((beat * 0.5).fract() * PI).sin();
                let b = actor::walk(beat * 2.0, 1.0);
                ((0.06, 0.895 - 0.14 * hop), 0.44, Body { hands: [(-0.18, -0.62 - 0.2 * hop), (0.20, -0.70 - 0.2 * hop)], ..b })
            }
            FLOOR => ((-0.04, 0.955), 0.64, actor::disco(beat, 1.1)),
            RINK => {
                let a = beat * 0.20;
                ((0.04 + a.cos() * 0.30, 0.895 + a.sin() * 0.035), 0.50, actor::skate(beat, -a.sin()))
            }
            KARAOKE => ((-0.02, 0.930), 0.62, actor::rap(beat * 0.5, 0.9)),
            TAPE => ((-0.34, 0.905), 0.54, actor::disco(beat, 1.0)),
            _ => return None,
        };
        let prop = match scene { ARCADE => BEHIND, RINK => WHEELS, _ => 0 };
        Some(Hero { at, size, body, prop })
    }

    fn cast(&self, p: &mut Paint, h: &Hero, m: &Moment) {
        let n = self.seed;
        let w = Wear { top: pick(&TUBES, n / 5), hair: pick(&[hex(0x7A2050), hex(0xF0B040), hex(0x2A1838)], n / 7), ..wear(n % 2 + 8) };
        shadow(p, (h.at.0, h.at.1 + 0.008), 0.20 * h.size, 0.55);
        // At the machine only the back can be seen.
        let body = if h.prop == BEHIND { Body { look: actor::AWAY, ..h.body } } else { h.body };
        actor::draw(p, h.at, h.size, &body, &w, &self.lit(1.0, m.g.count));
        if h.prop == WHEELS {
            wheels(p, h.at, h.size, &h.body);
        }
        mic(p, h);
        // A visor in the colour of the night.
        let up = |d: P| (h.at.0 + (h.body.hip.0 + d.0) * h.size, h.at.1 + (h.body.hip.1 + d.1) * h.size);
        if h.prop != BEHIND {
            let x = h.body.look * 0.022 + h.body.lean * 0.42;
            p.limb(up((x - 0.040, -0.415)), up((x + 0.040, -0.415)), 0.013 * h.size, 0.013 * h.size, mix(self.c[1], WHITE, 0.35), 1.0);
        }
    }

    fn camera(&self, e: &mut Eye, m: &Moment) {
        // Funk sways, faster songs push forward.
        let sway = [0.004, 0.012, 0.007, 0.006][m.g.step.min(3)];
        e.pan.0 += sway * (m.g.beat * PI).sin();
        e.zoom *= 1.0 + 0.016 * m.g.kick;
    }

    /// The edge of a house with tubes along it; between the floors, a ceiling.
    fn seam(&self, p: &mut Paint, at: f32, upright: bool, seed: i32, m: &Moment) {
        let (w, h) = p.size();
        let (c, d) = (pick(&TUBES, seed), pick(&TUBES, seed + 1));
        let k = 0.8 + 0.4 * m.g.lamp;
        let half = h * if upright { 0.09 } else { 0.11 };
        let (a, b) = if upright { ((at - half, 0.0), (at + half, h)) } else { ((0.0, at - half), (w, at + half)) };
        p.map_rect(a, b, |x, y, _| {
            let (u, v) = if upright { ((x - at) / half, y / h) } else { ((y - at) / half, x / h) };
            let rib = (v * 14.0).rem_euclid(1.0) < 0.06;
            scale(mix(hex(0x3A2470), DEEP, u.abs() * 0.8), if rib { 0.5 } else { 1.0 })
        });
        for (o, c) in [(-0.55, c), (0.55, d), (0.0, WHITE)] {
            let v = at + o * half;
            let (a, b) = if upright { ((v, -9.0), (v, h + 9.0)) } else { ((-9.0, v), (w + 9.0, v)) };
            p.beam_px(a, b, 2.0, half * 0.7, c, if c == WHITE { 0.35 } else { k });
        }
    }

    fn passer(&self, p: &mut Paint, x: f32, seed: i32, m: &Moment) {
        let (w, h) = p.size();
        p.eye = Eye { w, h, zoom: 1.0, pan: (0.0, 0.0), at: x / w.max(1.0), mirror: seed % 2 == 0 };
        match seed.rem_euclid(4) {
            0 => palm(p, (0.0, 1.15), 1.25, m.t, hex(0x0A041C)),
            1 => {
                p.line((0.0, -0.1), (0.0, 1.1), 0.045, hex(0x0A041C), 1.0);
                sign(p, (0.0, 0.26), 0.17, seed / 4, pick(&TUBES, seed / 4), 1.2);
            }
            2 => car(p, m, (0.0, 0.98), 2.4, pick(&TUBES, seed / 4)),
            _ => {
                heads(p, m, 0.80, 0.08, (-0.5, 0.5), hex(0x0A041C), self.c[0], 0.6);
            }
        }
    }

    /// A cable of light from the words to the dancer; every beat runs along it.
    fn tie(&self, p: &mut Paint, s: &Set, to: P, m: &Moment) {
        let (c, cap) = (tone_of(s), s.l.cap * s.put.k);
        let run = (m.g.beat * 0.5).fract();
        let q = thread(s, to);
        for v in q.windows(2) {
            let near = (1.0 - (v[1].1 - run).abs() * 7.0).max(0.0);
            p.beam_px(v[0].0, v[1].0, (cap * 0.05).max(1.0), cap * 0.30, mix(c, WHITE, 0.5 * near), 0.45 + 0.6 * near);
        }
    }

    fn write(&self, p: &mut Paint, s: &Set, m: &Moment) {
        let (c, cap) = (tone_of(s), s.l.cap * s.put.k);
        let puts: Vec<Put> = vec![s.put; s.l.parts.len()];
        let edge = ground(p, s, &puts, NIGHT, mix(NIGHT, hex(0xB8B0E0), 0.62));
        let breath = 0.75 + 0.45 * m.g.bass;
        let glint = (m.g.beat * 0.25).fract() * 1.6 - 0.3;
        // The glow lies around the dark edge, never on it.
        let rim = (cap * 0.055).max(1.0);
        for q in &s.l.parts {
            q.draw(p, s.put, s.pos, |d, old| {
                let on = strike(d.since);
                if on <= 0.0 {
                    return old;
                }
                if d.sd > 0.5 {
                    let line = if cap > 15.0 { (0.5 + rim * 0.5 - (d.sd - edge - rim * 0.5).abs()).clamp(0.0, 1.0) } else { 0.0 };
                    let old = halo(old, c, d.sd - edge, cap * 0.22, (d.sd > edge) as i32 as f32 * 0.70 * on * breath * s.alpha);
                    return mix(old, c, line * on.min(1.0) * s.alpha);
                }
                let near = (1.0 - ((d.x / s.l.w.max(1) as f32 + 0.12 * d.v) - glint).abs() / 0.07).max(0.0);
                // Nearly white at the head, its own colour at the foot.
                let body = mix(mix(WHITE, c, 0.10), c, smoothstep(0.35, 1.0, d.v) * 0.72);
                mix(old, clearer(s, mix(body, WHITE, 0.8 * near)), d.ink(0.0) * on.min(1.0) * s.alpha)
            });
        }
    }

    fn leave(&self, p: &mut Paint, s: &Set, u: f32, _m: &Moment) {
        // The power goes: dark glass with an afterglow.
        let (c, cap) = (tone_of(s), s.l.cap * s.put.k);
        let left = if u < 0.06 { 0.3 } else if u < 0.12 { 0.9 } else { 0.8 * (-(u - 0.12) * 5.0).exp() };
        let glass = (1.0 - smoothstep(0.35, 1.0, u)) * s.alpha;
        for q in s.l.parts.iter().filter(|q| q.start <= s.pos) {
            q.draw(p, s.put, s.pos, |d, old| {
                let old = mix(old, NIGHT, d.ink((cap * 0.10).max(1.6)) * glass);
                let old = halo(old, c, d.sd, cap * 0.24, 0.7 * left * s.alpha);
                mix(old, mix(hex(0x5A5088), mix(c, WHITE, 0.4), left), d.stroke(cap * 0.04, (cap * 0.07).max(1.3)) * glass)
            });
        }
    }

    fn bar(&self, p: &mut Paint, a: P, b: P, u: f32, m: &Moment) {
        let x = a.0 + (b.0 - a.0) * u;
        p.limb_px(a, b, 0.5, 0.5, hex(0x4A3A88), 0.8);
        p.beam_px(a, (x, a.1), 1.6, 6.0, self.c[1], 0.85);
        p.beam_px((x, a.1 - 3.5), (x, a.1 + 3.0), 1.6, 9.0, self.c[0], 0.8 + 0.5 * m.g.lamp);
    }
}

#[cfg(test)]
mod tests {
    use super::{super::film::rules, Neon, heart};

    rules!("neon", Neon::new);

    #[test]
    fn hearts_are_closed() {
        let (a, b) = (heart(0.0), heart(1.0));
        assert!((a.0 - b.0).abs() < 1e-3 && (a.1 - b.1).abs() < 1e-3);
    }
}
