//! Style 8, "Aria": classical music, film scores, sufi and devotional songs. A
//! grand concert house at night, and what its music dreams. The lyrics are gold
//! leaf; it shows places, instruments and ornament, never deities or scripture.

use super::{
    actor::{self, Body, Hat, Lit, Wear},
    couple::{Eye, P, smooth},
    film::{Door, Film, Hero, Layer, Look, Moment, Set, Spot, clearer, ground},
    groove::{Groove, Tempo},
    lettering::Put,
    paint::{Paint, light},
    props::{around, cone, enter, face, hang, heads, lean, pick, shadow, shot, stars, thread, tones},
};
use crate::renderer::{Rgb, gradient, hash2, hex, mix, noise2, scale, smoothstep};
use std::f32::consts::{PI, TAU};

const NIGHT: Rgb = hex(0x0A0E26);
const GOLD: Rgb = hex(0xE0AC48);
const PALE: Rgb = hex(0xFFEBB8);
const IVORY: Rgb = hex(0xF6EEDC);
const WINE: Rgb = hex(0x7A1E30);
const WOOD: Rgb = hex(0x8A4A26);
const BLACK: Rgb = hex(0x120E16);
const LEAF: [Rgb; 5] = [hex(0xFFF8E0), hex(0xFFE9AE), hex(0xF6CF70), hex(0xFFE09A), hex(0xE0A83E)];

/// Top and foot of the sky, lamps, shade, and the walls.
const MOODS: [[Rgb; 5]; 3] = [
    // Midnight, rose, candlelight.
    [hex(0x0C1236), hex(0x2E4486), hex(0xFFD890), hex(0x101638), hex(0x34406E)],
    [hex(0x1E1238), hex(0x8A4470), hex(0xFFC890), hex(0x24143A), hex(0x5E3558)],
    [hex(0x1C1220), hex(0x7A4630), hex(0xFFC468), hex(0x24141C), hex(0x643A32)],
];

const STAGE: usize = 0;
const PIANO: usize = 1;
const HARP: usize = 2;
const BALLET: usize = 3;
const ROSE: usize = 4;
const HEAVEN: usize = 5;
const STATUE: usize = 6;
const VIOLIN: usize = 7;
const FOYER: usize = 8;
const LAKE: usize = 9;
const ORGAN: usize = 10;

/// The map: the house below, its dreams above.
const HOUSE: [Spot; 12] = [
    Spot { name: "orchestra", at: (1, 1), shots: &[shot(0.0, 0.50, 1.0), shot(0.0, 0.54, 1.12), shot(0.12, 0.46, 1.06)], doors: &[] },
    Spot { name: "piano", at: (2, 1), shots: &[shot(0.0, 0.50, 1.0), shot(0.10, 0.52, 1.12), shot(-0.12, 0.48, 1.05)], doors: &[] },
    Spot { name: "harp", at: (3, 1), shots: &[shot(0.0, 0.50, 1.0), shot(0.10, 0.50, 1.12), shot(-0.12, 0.48, 1.05)], doors: &[] },
    Spot { name: "ballet", at: (4, 1), shots: &[shot(0.0, 0.50, 1.0), shot(0.0, 0.54, 1.12), shot(-0.12, 0.48, 1.05)], doors: &[] },
    Spot { name: "cathedral", at: (2, 0), shots: &[shot(0.0, 0.50, 1.0), shot(0.10, 0.46, 1.10), shot(-0.10, 0.52, 1.05)], doors: &[Door { to: HEAVEN, at: (0.44, 0.375), size: (0.215, 0.215), round: true }] },
    Spot { name: "heaven", at: (3, 0), shots: &[shot(0.0, 0.50, 1.0), shot(0.10, 0.50, 1.12), shot(-0.10, 0.48, 1.05)], doors: &[] },
    Spot { name: "statue", at: (0, 0), shots: &[shot(0.0, 0.50, 1.0), shot(0.12, 0.46, 1.12), shot(-0.10, 0.52, 1.05)], doors: &[] },
    Spot { name: "violin", at: (0, 1), shots: &[shot(0.0, 0.50, 1.0), shot(0.12, 0.54, 1.10), shot(-0.10, 0.48, 1.05)], doors: &[] },
    Spot { name: "foyer", at: (0, 2), shots: &[shot(0.0, 0.50, 1.0), shot(-0.08, 0.54, 1.12), shot(0.10, 0.46, 1.05)], doors: &[] },
    Spot { name: "lake", at: (1, 0), shots: &[shot(0.0, 0.50, 1.0), shot(0.10, 0.54, 1.12), shot(-0.10, 0.48, 1.05)], doors: &[] },
    Spot { name: "organ", at: (1, 2), shots: &[shot(0.0, 0.50, 1.0), shot(0.12, 0.46, 1.10), shot(-0.08, 0.52, 1.05)], doors: &[] },
    Spot { name: "hall", at: (2, 2), shots: &[shot(0.0, 0.50, 1.0), shot(-0.08, 0.54, 1.12), shot(0.10, 0.46, 1.05)], doors: &[] },
];

/// What the leading figure is.
const BATON: usize = 1;
const TUTU: usize = 2;
const GOWN: usize = 3;
const KEYS: usize = 4;
const GUEST: usize = 5;

pub struct Aria {
    seed: i32,
    mood: [f32; 3],
    c: [Rgb; 5],
}

/// How far the music has opened up, without any jumps.
fn open(m: &Moment) -> f32 {
    (0.35 + 0.50 * m.g.warm + 0.30 * m.g.swell).min(1.0)
}

/// A heavy cloth in folds.
fn curtain(p: &mut Paint, a: P, b: P, c: Rgb, m: &Moment) {
    p.patch(a, b, |x, y, _| {
        let sway = 0.05 * (y * 3.0 + m.t * 0.25).sin();
        let f = (x * 34.0 + sway * 9.0).sin() * 0.6 + (x * 13.0 + 1.0).sin() * 0.4;
        let hem = b.1 - y;
        if (0.012..0.034).contains(&hem) { mix(GOLD, scale(c, 0.5), 0.35 - 0.35 * f) } else { scale(c, 0.62 + 0.36 * f) }
    });
}

/// A fluted pillar with a gilded head.
fn column(p: &mut Paint, x: f32, (y0, y1): P, r: f32, c: Rgb) {
    p.patch((x - r, y0), (x + r, y1), |i, _, _| {
        let u = ((i - x) / r).clamp(-1.0, 1.0);
        let flute = 0.90 + 0.12 * (u.asin() * 9.0).cos();
        scale(c, (1.05 - 0.55 * (u + 0.25).powi(2)) * flute)
    });
    for (y, k, h) in [(y0, 1.35, 0.022), (y0 + 0.030, 1.18, 0.012), (y1 - 0.022, 1.30, 0.022)] {
        p.slab((x - r * k, y), (x + r * k, y + h), 0.006, 1.0, |i, _| mix(GOLD, scale(c, 0.8), 0.45 + 0.3 * (i - x) / r));
    }
}

/// Arms of brass in three rings, each candle with its own band of sound.
fn chandelier(p: &mut Paint, at: P, s: f32, m: &Moment, lamp: Rgb) {
    let q = |x: f32, y: f32| (at.0 + x * s, at.1 + y * s);
    p.line((at.0, -0.3), q(0.0, -0.6), 0.006, GOLD, 1.0);
    p.limb(q(0.0, -0.6), q(0.0, 0.40), 0.035 * s, 0.075 * s, GOLD, 1.0);
    p.disc(q(0.0, 0.46), 0.10 * s, mix(GOLD, PALE, 0.4), 1.0);
    for (ring, (r, y, n)) in [(0.42f32, -0.28f32, 5), (0.80, 0.02, 7), (1.05, 0.30, 9)].into_iter().enumerate() {
        p.path(&(0..=14).map(|i| { let a = PI * i as f32 / 14.0; q(-a.cos() * r, y + 0.17 * a.sin()) }).collect::<Vec<P>>(), 0.035 * s, GOLD, 1.0);
        for i in 0..n {
            let u = -1.0 + 2.0 * i as f32 / (n - 1) as f32;
            let c = q(u * r, y + 0.17 * (1.0 - u * u).sqrt() - 0.02);
            let v = 0.55 + 0.45 * m.g.bars[(i * 6 + ring as i32 * 5) as usize];
            p.line(c, (c.0, c.1 - 0.10 * s), 0.040 * s, IVORY, 1.0);
            p.limb((c.0, c.1 - 0.12 * s), (c.0, c.1 - (0.17 + 0.05 * v) * s), 0.042 * s, 0.010 * s, mix(lamp, PALE, v), 1.0);
            // Drops of glass.
            p.disc((c.0, c.1 + 0.09 * s), 0.024 * s, mix(hex(0x9AB8D8), IVORY, v), 0.9);
        }
    }
}

fn flame(p: &mut Paint, at: P, s: f32, k: f32, m: &Moment) {
    let f = 1.0 + 0.10 * (m.t * 6.3 + k * 5.0).sin() + 0.08 * (m.t * 9.7 + k).sin();
    p.limb((at.0, at.1 - 0.30 * s), (at.0, at.1 - 1.5 * s * f), 0.36 * s, 0.05 * s, hex(0xFFA83A), 1.0);
    p.limb((at.0, at.1 - 0.25 * s), (at.0, at.1 - 0.95 * s * f), 0.22 * s, 0.05 * s, PALE, 1.0);
}

/// A swan on the water that looks to the right (or left, with `way` -1).
fn swan(p: &mut Paint, at: P, s: f32, way: f32, c: Rgb) {
    let q = |x: f32, y: f32| (at.0 + x * s * way, at.1 + y * s);
    p.blob(&[q(-0.62, -0.30), q(-0.30, -0.36), q(0.10, -0.30), q(0.42, -0.20), q(0.40, 0.02), q(-0.20, 0.06), q(-0.48, -0.04)], c, 1.0);
    p.blob(&[q(-0.66, -0.36), q(-0.20, -0.46), q(0.16, -0.26), q(-0.10, -0.08), q(-0.44, -0.12)], scale(c, 0.86), 1.0);
    let neck: Vec<P> = [(0.32, -0.12), (0.50, -0.30), (0.42, -0.52), (0.34, -0.70), (0.46, -0.84), (0.58, -0.78)].iter().map(|v| q(v.0, v.1)).collect();
    for i in 0..neck.len() - 1 {
        let r = 0.085 - 0.009 * i as f32;
        p.limb(neck[i], neck[i + 1], r * s, (r - 0.009) * s, c, 1.0);
    }
    p.disc(q(0.56, -0.80), 0.066 * s, c, 1.0);
    p.limb(q(0.62, -0.78), q(0.76, -0.72), 0.034 * s, 0.012 * s, hex(0xE8883A), 1.0);
    p.disc(q(0.59, -0.81), 0.014 * s, BLACK, 1.0);
}

/// Stained glass: petals in lead. `None` outside the wheel.
fn glass(u: f32, v: f32, bars: &[f32; 64]) -> Option<Rgb> {
    let (d, a) = (u.hypot(v), v.atan2(u));
    if d > 1.0 {
        return None;
    }
    const TONES: [Rgb; 5] = [hex(0x2A5AD8), hex(0xD83A4A), hex(0xF0B83A), hex(0x2A9A8A), hex(0x7A3AC0)];
    let lead = hex(0x140E1C);
    if d > 0.93 || (d - 0.16).abs() < 0.018 {
        return Some(if d > 0.955 { GOLD } else { lead });
    }
    if d < 0.16 {
        return Some(PALE);
    }
    // Two rings of petals and small rounds between them.
    let (n, r0, r1, k) = if d < 0.55 { (8.0, 0.16, 0.55, 0) } else { (16.0, 0.50, 0.93, 1) };
    let w = a / TAU * n + 0.5 * k as f32;
    let (i, f) = (w.floor(), w - w.floor() - 0.5);
    let along = (d - r0) / (r1 - r0);
    let half = 0.46 * (1.0 - ((along - 0.55) / 0.55).powi(2)).max(0.0).sqrt();
    let edge = (half - f.abs()) * d * TAU / n;
    let i = i as i32;
    let level = bars[(i.rem_euclid(n as i32) * 3 + k * 7) as usize % 64];
    let sweet = 0.60 + 0.55 * level;
    if edge > 0.030 {
        let c = TONES[((i.rem_euclid(n as i32)) as usize + k as usize * 2) % 5];
        let c = if (along * 4.0).fract() < 0.07 { scale(c, 0.35) } else { c };
        Some(scale(mix(c, PALE, 0.35 * smoothstep(0.3, 1.0, 1.0 - f.abs() * 2.5) * (0.4 + level)), sweet))
    } else if edge > 0.0 {
        Some(lead)
    } else {
        Some(scale(TONES[(i.rem_euclid(2) * 2) as usize], 0.45 + 0.3 * level))
    }
}

/// A black coat or a gown, by number.
fn formal(k: i32) -> Wear {
    let gown = k.rem_euclid(2) == 1;
    let top = if gown { pick(&[hex(0x9A2A44), hex(0x2A5A6A), hex(0x5A3A7A)], k / 2) } else { hex(0x1C1A26) };
    Wear {
        skin: pick(&[hex(0xD8A482), hex(0x7A4E3A), hex(0xB07A5A), hex(0xF0C8A8)], k),
        top,
        legs: if gown { top } else { hex(0x1C1A26) },
        hair: pick(&[hex(0x2A1C1C), hex(0x5A3A24), hex(0x1A141C), hex(0xA8783A)], k / 2),
        shoe: BLACK,
        trim: if gown { GOLD } else { hex(0x4E4A5C) },
        loose: 1.0,
        hat: if gown { Hat::Bun } else { Hat::None },
        coat: if gown { (0.40, 0.085) } else { (0.10, 0.012) },
    }
}

impl Aria {
    pub fn new() -> Self {
        Self { seed: 0, mood: [1.0, 0.0, 0.0], c: MOODS[0] }
    }

    fn lit(&self, side: f32) -> Lit {
        Lit { edge: NIGHT, rim: ((side, -0.6), self.c[2], 0.85), veil: (self.c[3], 0.08) }
    }

    /// Panelled walls, darker towards the ceiling; every room has its own silk.
    fn wall(&self, p: &mut Paint, m: &Moment, tint: Rgb) {
        let (c, shade, lamp, k) = (mix(self.c[4], tint, 0.55), self.c[3], self.c[2], open(m));
        p.wash(|x, y, _| {
            let u = (x / 0.42 - (x / 0.42).floor() - 0.5).abs();
            let line = (u - 0.42).abs() < 0.008 && (0.10..0.72).contains(&y);
            let c = mix(c, shade, (0.75 - y).clamp(0.05, 0.75));
            let c = scale(c, 0.93 + 0.12 * noise2(x * 3.0, y * 3.0));
            mix(c, lamp, if line { 0.16 } else { 0.0 } + 0.07 * k * smoothstep(0.2, 0.8, y))
        });
    }

    /// Boards that shine a little.
    fn boards(&self, p: &mut Paint, line: f32) {
        let (shade, lamp) = (self.c[3], self.c[2]);
        p.land(|_| line, |x, _, d| {
            let z = 0.2 / (d + 0.05);
            let u = x * z * 3.0;
            let c = scale(mix(hex(0x9A5A34), hex(0x5A2E22), d * 3.5), 0.92 + 0.14 * hash2(u.floor() as i32, 5));
            let c = if u.rem_euclid(1.0) < 0.05 { scale(c, 0.72) } else { c };
            light(mix(c, shade, 0.30), lamp, 0.16 * (1.0 - d * 7.0).max(0.0))
        });
    }

    // ---- the scenes

    fn orchestra(&self, l: Layer, p: &mut Paint, m: &Moment) {
        let line = 0.80;
        match l {
            Layer::Sky => self.wall(p, m, hex(0x6A4A3A)),
            Layer::Far => {
                // The shell behind them, in ribs of light.
                let (lamp, shade, c) = (self.c[2], self.c[3], self.c[4]);
                p.wash(|x, y, old| {
                    let d = x.hypot((y - 0.92) * 1.15);
                    if d > 0.98 { return old }
                    let rib = (d * 7.0).fract();
                    mix(mix(c, lamp, 0.18 + 0.10 * rib), shade, if rib < 0.05 { 0.65 } else { 0.40 })
                });
            }
            Layer::Base => {
                self.boards(p, line);
                p.glow((0.0, 0.70), 0.80, self.c[2], 0.20 * open(m));
            }
            Layer::Things => {
                let bow = (m.g.beat * PI).sin();
                for (row, (y, n, s)) in [(0.630f32, 8, 0.036f32), (0.740, 7, 0.044)].into_iter().enumerate() {
                    for i in 0..n {
                        // Two rows of strings, all bows in one direction.
                        let u = (i as f32 + 0.5 * (row as f32)) / (n - 1) as f32 * 2.0 - 1.0;
                        if row == 1 && u.abs() < 0.30 {
                            continue;
                        }
                        let k = i + row as i32 * 10 + m.seed;
                        let c = (u * (1.02 + 0.10 * row as f32), y + 0.040 * (1.0 - u * u) + 0.004 * (m.g.beat * PI + i as f32).sin());
                        let w = formal(k);
                        let q = |x: f32, v: f32| (c.0 + x * s, c.1 + v * s);
                        p.limb(q(-0.7, 2.0), q(0.7, 2.0), 0.95 * s, 0.95 * s, NIGHT, 1.0);
                        p.limb(q(-0.6, 2.1), q(0.6, 2.1), 0.80 * s, 0.80 * s, mix(w.top, self.c[2], 0.10), 1.0);
                        p.poly(&[q(-0.3, 1.0), q(0.3, 1.0), q(0.0, 2.3)], IVORY, 1.0);
                        p.disc(c, 1.12 * s, NIGHT, 1.0);
                        p.disc(q(0.0, -0.18), 1.0 * s, w.hair, 1.0);
                        p.disc(q(0.0, 0.10), 0.82 * s, w.skin, 1.0);
                        let side = if u < 0.0 { 1.0 } else { -1.0 };
                        p.limb(q(0.5 * side, 1.35), q(2.1 * side, 1.95), 0.46 * s, 0.30 * s, mix(WOOD, GOLD, 0.25), 1.0);
                        p.line(q(2.0 * side, 1.95), q(3.2 * side, 2.35), 0.18 * s, BLACK, 1.0);
                        let v = 1.1 * bow;
                        p.line(q((0.7 + 0.5 * v) * side, 3.1 + 0.4 * v), q((2.2 + 0.5 * v) * side, 0.0 + 0.4 * v), 0.14 * s, IVORY, 1.0);
                    }
                }
                // The podium.
                p.slab((-0.20, 0.915), (0.20, 1.02), 0.010, 1.0, |_, y| if y < 0.926 { GOLD } else { WINE });
            }
            Layer::Glaze => {
                for s in [-1.0, 1.0] {
                    cone(p, (s * 0.95, -0.15), (s * 0.30, 0.90), (0.03, 0.34), self.c[2], 0.12 + 0.12 * open(m));
                }
            }
        }
    }

    fn piano(&self, l: Layer, p: &mut Paint, m: &Moment) {
        match l {
            Layer::Sky => self.wall(p, m, hex(0x6A2438)),
            Layer::Far => curtain(p, (-9.0, -0.2), (-0.86, 0.86), mix(WINE, self.c[3], 0.35), m),
            Layer::Base => {
                self.boards(p, 0.82);
                p.glow((0.30, 0.45), 0.85, self.c[2], 0.22 * open(m));
            }
            Layer::Things => {
                shadow(p, (0.38, 0.925), 0.60, 0.6);
                let shine = |c: Rgb, k: f32| mix(c, self.c[2], k);
                // The lid stands open; its inside mirrors the strings.
                let lid = smooth(&[(-0.02, 0.590), (0.12, 0.360), (0.42, 0.175), (0.86, 0.160), (0.96, 0.300), (0.88, 0.590)]);
                let lid = &lid[..];
                p.poly_by(lid, 1.0, |x, y| {
                    let k = smoothstep(0.03, 0.0, ((x * 0.8 + y - 0.75).rem_euclid(0.42) - 0.10).abs());
                    shine(hex(0x241A24), 0.10 + 0.20 * k)
                });
                p.path(lid, 0.010, shine(BLACK, 0.45), 1.0);
                p.line((0.62, 0.590), (0.70, 0.220), 0.010, GOLD, 1.0);
                // The harp of strings inside, played by the song.
                p.poly_by(&[(0.0, 0.592), (0.86, 0.592), (0.80, 0.560), (0.06, 0.560)], 1.0, |x, _| {
                    let v = m.g.bars[(((x - 0.02) * 70.0) as usize).min(63)];
                    mix(hex(0x8A5A20), PALE, 0.10 + 0.8 * v)
                });
                p.blob(&[(-0.10, 0.600), (0.40, 0.590), (0.90, 0.592), (0.965, 0.640), (0.90, 0.705), (0.40, 0.712), (-0.10, 0.712)], BLACK, 1.0);
                p.slab((-0.16, 0.588), (0.90, 0.712), 0.016, 1.0, |_, y| if y < 0.600 { shine(BLACK, 0.55) } else { shine(BLACK, 0.16 * (1.0 - (y - 0.60) * 8.0).max(0.0)) });
                // Keys, seen from the side of the player.
                p.slab((-0.235, 0.655), (-0.10, 0.688), 0.005, 1.0, |x, y| if y < 0.668 && (x * 90.0).rem_euclid(1.0) < 0.45 { BLACK } else { IVORY });
                p.slab((-0.245, 0.688), (-0.09, 0.715), 0.006, 1.0, |_, _| shine(BLACK, 0.12));
                for x in [-0.06, 0.40, 0.84] {
                    p.limb((x, 0.71), (x, 0.900), 0.026, 0.014, BLACK, 1.0);
                    p.disc((x, 0.910), 0.014, GOLD, 1.0);
                }
                p.line((0.36, 0.71), (0.30, 0.90), 0.008, GOLD, 1.0);
                // Sheets on the desk, and the stool.
                p.poly(&[(0.0, 0.500), (0.115, 0.492), (0.120, 0.590), (0.005, 0.594)], IVORY, 1.0);
                for i in 0..4 {
                    p.line((0.015, 0.516 + 0.020 * i as f32), (0.105, 0.510 + 0.020 * i as f32), 0.003, hex(0x5A4A4A), 0.8);
                }
                p.slab((-0.56, 0.735), (-0.30, 0.765), 0.010, 1.0, |_, _| WINE);
                for x in [-0.54, -0.32] {
                    p.line((x, 0.765), (x, 0.905), 0.010, GOLD, 1.0);
                }
            }
            Layer::Glaze => {
                cone(p, (0.62, -0.2), (0.20, 0.92), (0.03, 0.52), self.c[2], 0.14 + 0.14 * open(m));
                self.dust(p, m, 18);
            }
        }
    }

    /// Gold motes in the light.
    fn dust(&self, p: &mut Paint, m: &Moment, n: i32) {
        let (a, b) = p.eye.span();
        for i in 0..n {
            let r = |k| hash2(i, k + 12);
            let u = (m.t * 0.04 * (0.5 + r(1)) + r(2)).fract();
            let q = (a + (b - a) * r(3) + 0.03 * (m.t * 0.5 + r(4) * 9.0).sin(), 1.0 - u);
            p.disc(q, 0.0032, PALE, 0.75 * (u * PI).sin() * open(m));
        }
    }

    fn harp(&self, l: Layer, p: &mut Paint, m: &Moment) {
        match l {
            Layer::Sky => self.wall(p, m, hex(0x2A5E58)),
            Layer::Far => {}
            Layer::Base => {
                self.boards(p, 0.83);
                p.glow((0.32, 0.45), 0.75, self.c[2], 0.26 * open(m));
            }
            Layer::Things => {
                shadow(p, (0.34, 0.92), 0.34, 0.6);
                column(p, -1.02, (0.06, 0.84), 0.060, mix(self.c[4], IVORY, 0.35));
                // Neck, pillar and sound box.
                let neck: Vec<P> = [(0.02, 0.330), (0.12, 0.300), (0.24, 0.345), (0.36, 0.320), (0.46, 0.210), (0.555, 0.150)].to_vec();
                let foot = (0.430, 0.880);
                let head = (0.575, 0.165);
                p.limb(foot, head, 0.024, 0.024, NIGHT, 1.0);
                p.limb(neck[0], foot, 0.036, 0.062, NIGHT, 1.0);
                // Strings from the neck down to the box.
                for i in 0..16 {
                    let u = (i as f32 + 0.7) / 16.5;
                    let n = u * (neck.len() - 1) as f32;
                    let (k, f) = (n as usize, n.fract());
                    let top = (neck[k].0 + (neck[k + 1].0 - neck[k].0) * f, neck[k].1 + (neck[k + 1].1 - neck[k].1) * f);
                    let low = (neck[0].0 + (foot.0 - neck[0].0) * (0.10 + 0.86 * u), neck[0].1 + (foot.1 - neck[0].1) * (0.10 + 0.86 * u));
                    let v = m.g.bars[2 + i * 3];
                    let c = if i % 7 == 0 { hex(0xE85A4A) } else if i % 7 == 3 { hex(0x6A9AE8) } else { PALE };
                    let bend = 0.012 * v * (m.t * (17.0 + i as f32)).sin();
                    let mid = ((top.0 + low.0) * 0.5 + bend, (top.1 + low.1) * 0.5);
                    p.path(&[top, mid, low], 0.0035, c, 0.45 + 0.55 * v);
                }
                p.limb(neck[0], foot, 0.028, 0.054, mix(WOOD, GOLD, 0.35), 1.0);
                p.limb((neck[0].0 - 0.008, neck[0].1 + 0.02), (foot.0 - 0.030, foot.1 - 0.04), 0.006, 0.012, mix(GOLD, PALE, 0.4), 0.9);
                p.limb(foot, head, 0.018, 0.018, GOLD, 1.0);
                p.line((foot.0 - 0.006, foot.1), (head.0 - 0.006, head.1), 0.006, PALE, 0.9);
                for w in smooth(&neck)[..(neck.len() - 1) * 6 + 1].windows(2) {
                    p.limb(w[0], w[1], 0.024, 0.024, NIGHT, 1.0);
                }
                for w in smooth(&neck)[..(neck.len() - 1) * 6 + 1].windows(2) {
                    p.limb(w[0], w[1], 0.017, 0.017, GOLD, 1.0);
                }
                // Its crown, a scroll and leaves.
                for i in 0..5 {
                    let a = -PI / 2.0 + (i as f32 - 2.0) * 0.42;
                    p.limb(head, (head.0 + a.cos() * 0.065, head.1 + a.sin() * 0.065), 0.020, 0.006, mix(GOLD, PALE, 0.25), 1.0);
                }
                p.slab((0.33, 0.880), (0.53, 0.915), 0.012, 1.0, |_, _| GOLD);
            }
            Layer::Glaze => {
                cone(p, (-0.10, -0.2), (0.24, 0.92), (0.03, 0.46), self.c[2], 0.13 + 0.14 * open(m));
                self.dust(p, m, 22);
            }
        }
    }

    fn ballet(&self, l: Layer, p: &mut Paint, m: &Moment) {
        match l {
            Layer::Sky => {
                let s = [self.c[0], self.c[1], mix(self.c[1], self.c[2], 0.45)];
                p.wash(|_, y, _| gradient(&s, (y / 0.8).clamp(0.0, 1.0)));
            }
            Layer::Far => {
                // A painted wood and its moon.
                for i in 0..12 {
                    let x = -1.7 + 0.31 * i as f32;
                    let c = mix(self.c[3], self.c[1], 0.30);
                    let h = 0.40 + 0.22 * hash2(i, 5);
                    p.limb((x, 0.82), (x + 0.03, 0.82 - h), 0.020, 0.008, c, 1.0);
                    for k in 0..3 {
                        p.puff((x + 0.02 + 0.05 * (k as f32 - 1.0), 0.80 - h * (0.75 + 0.12 * k as f32)), 0.085, c, 0.9);
                    }
                }
            }
            Layer::Base => {
                let (lamp, shade) = (self.c[2], self.c[3]);
                p.land(|_| 0.80, |x, y, d| {
                    let pool = (1.0 - (x + 0.02).hypot((y - 0.91) * 4.2) * 1.8).max(0.0);
                    light(mix(hex(0x5A5A86), shade, (d * 3.0 + 0.25).min(0.9)), lamp, 0.65 * pool)
                });
            }
            Layer::Things => {
                let moon = (-0.46, 0.20);
                p.glow(moon, 0.34, PALE, 0.40);
                p.disc(moon, 0.085, PALE, 1.0);
                for (x, s, k) in [(-0.74, 0.44, 1.0), (0.66, 0.44, 2.0)] {
                    shadow(p, (x, 0.885), 0.10, 0.5);
                    let w = Wear { hat: Hat::Bun, coat: (0.11, 0.150), top: IVORY, legs: hex(0xE0C8B8), trim: hex(0xD8D8F0), shoe: hex(0xE8A8A0), ..formal(m.seed + k as i32) };
                    actor::draw(p, (x, 0.885), s, &actor::ballet(m.g.beat * 0.5 + k * 2.0), &w, &self.lit(-k.signum()));
                }
                // The wings of the stage.
                curtain(p, (0.96, -0.2), (1.9, 0.90), mix(WINE, hex(0xA82A3A), 0.35), m);
            }
            Layer::Glaze => {
                cone(p, (0.05, -0.2), (-0.02, 0.92), (0.03, 0.30), PALE, 0.20 + 0.14 * open(m));
                self.dust(p, m, 26);
            }
        }
    }

    fn rose(&self, l: Layer, p: &mut Paint, m: &Moment) {
        let c = (0.44, 0.375);
        match l {
            Layer::Sky | Layer::Far => {}
            Layer::Base => {
                let (stone, shade) = (mix(self.c[4], hex(0x5A5A78), 0.4), self.c[3]);
                p.wash(|x, y, _| {
                    let row = (y / 0.075).floor();
                    let u = (x / 0.17 + 0.5 * (row as i32 % 2) as f32).rem_euclid(1.0);
                    let joint = u < 0.030 || (y / 0.075).fract() < 0.06;
                    let d = (x - c.0).hypot(y - c.1);
                    let base = mix(stone, shade, (0.40 + 0.45 * d).min(0.85));
                    scale(base, if joint { 0.86 } else { 0.95 + 0.10 * noise2(x * 12.0, y * 12.0) })
                });
                p.land(|_| 0.86, |x, y, d| {
                    let z = 0.2 / (d + 0.06);
                    let on = ((x * z * 3.0).floor() as i32 + (z * 6.0).floor() as i32) % 2 == 0;
                    let floor = scale(mix(stone, shade, 0.45), if on { 1.15 } else { 0.85 });
                    // The colours of the glass on the flags.
                    glass((x + 0.10) / 0.42, (y - 0.94) / 0.085, &m.g.bars).map_or(floor, |t| light(floor, t, 0.55 * open(m)))
                });
            }
            Layer::Things => {
                p.ring(c, 0.258, 0.034, mix(self.c[4], IVORY, 0.30), 1.0);
                p.ring(c, 0.282, 0.008, NIGHT, 1.0);
                let (bars, k) = (&m.g.bars, 0.75 + 0.35 * open(m));
                p.patch((c.0 - 0.25, c.1 - 0.25), (c.0 + 0.25, c.1 + 0.25), |x, y, old| glass((x - c.0) / 0.245, (y - c.1) / 0.245, bars).map_or(old, |t| scale(t, k)));
                // Candles in tall holders.
                for (i, (x, y)) in [(0.02f32, 0.690f32), (0.10, 0.730), (0.80, 0.730), (0.88, 0.690)].into_iter().enumerate() {
                    p.limb((x, y), (x, 0.905), 0.007, 0.010, GOLD, 1.0);
                    p.limb((x - 0.022, y), (x + 0.022, y), 0.008, 0.008, GOLD, 1.0);
                    p.limb((x, y - 0.010), (x, y - 0.070), 0.013, 0.012, IVORY, 1.0);
                    flame(p, (x, y - 0.075), 0.026, i as f32, m);
                }
            }
            Layer::Glaze => {
                let k = open(m);
                for (i, t) in [hex(0x6A8AF0), hex(0xF0C060), hex(0xE8708A)].into_iter().enumerate() {
                    let u = i as f32 * 0.10 - 0.10;
                    cone(p, (c.0 + u * 0.6, c.1), (-0.30 + u * 2.4, 0.98), (0.10, 0.15), t, 0.16 * k);
                }
                for x in [0.06, 0.84] {
                    p.glow((x, 0.60), 0.22, self.c[2], 0.35);
                }
                self.dust(p, m, 24);
            }
        }
    }

    fn heaven(&self, l: Layer, p: &mut Paint, m: &Moment) {
        let c = (0.40, 0.47);
        match l {
            Layer::Sky => {
                let (a, b) = (self.c[0], self.c[1]);
                p.wash(|x, y, _| {
                    let n = noise2(x * 1.6 + 3.0, y * 2.2 + m.t * 0.01) * 0.65 + noise2(x * 5.0, y * 5.0) * 0.35;
                    mix(scale(a, 0.55), mix(b, hex(0xB86A9A), 0.25), smoothstep(0.42, 0.85, n) * 0.70)
                });
                stars(p, m, 1.0, 130, IVORY);
            }
            Layer::Far => {
                for i in 0..5 {
                    // Constellations, drawn as in an old atlas.
                    let o = (-1.5 + 0.75 * i as f32, 0.16 + 0.5 * hash2(i, 2));
                    let q = |k: i32| (o.0 + 0.24 * hash2(i, k * 2 + 5), o.1 + 0.22 * hash2(i, k * 2 + 6));
                    for k in 0..4 {
                        p.line(q(k), q(k + 1), 0.0025, GOLD, 0.35);
                    }
                }
            }
            Layer::Base => p.glow(c, 0.55, self.c[2], 0.30 + 0.25 * open(m)),
            Layer::Things => {
                // A clockwork of planets in rings of brass.
                const WORLDS: [(f32, f32, f32, Rgb); 5] = [
                    (0.125, 2.10, 0.017, hex(0xC8A890)), (0.195, 1.35, 0.026, hex(0x6AB0D8)), (0.275, 0.90, 0.022, hex(0xE07A50)),
                    (0.375, 0.55, 0.046, hex(0xE0C088)), (0.480, 0.34, 0.036, hex(0x9A88D8)),
                ];
                let tilt = |r: f32, a: f32| (c.0 + r * a.cos() * 1.12, c.1 + r * a.sin() * 0.62 - r * a.cos() * 0.16);
                for (r, ..) in WORLDS {
                    let q: Vec<P> = (0..=48).map(|i| tilt(r, i as f32 * TAU / 48.0)).collect();
                    p.path(&q, 0.0045, GOLD, 0.80);
                }
                around(c, (0.085, 0.085), 12, m.t * 0.15, |q, a, i| {
                    let long = 0.018 + 0.030 * m.g.bars[(i * 5) as usize];
                    p.limb(q, (q.0 + a.cos() * long, q.1 + a.sin() * long), 0.007, 0.002, GOLD, 1.0);
                });
                p.oval(c, (0.076, 0.076), 0.0, 1.0, |u, v| mix(PALE, GOLD, (u.hypot(v)).powi(2) * 0.9));
                for (i, (r, w, s, t)) in WORLDS.into_iter().enumerate() {
                    let q = tilt(r, m.t * 0.10 * w + m.g.beat * 0.035 * w + i as f32 * 2.2 + m.seed as f32);
                    let s = s * (1.0 + 0.12 * m.g.bars[i * 9 + 2]);
                    if i == 3 {
                        p.oval(q, (s * 1.9, s * 0.42), -0.3, 1.0, |u, v| if u.hypot(v) > 0.66 { mix(t, IVORY, 0.4) } else { NIGHT });
                    }
                    let (dx, dy) = (c.0 - q.0, c.1 - q.1);
                    let d = dx.hypot(dy).max(0.01);
                    p.oval(q, (s, s), 0.0, 1.0, |u, v| {
                        let day = (u * dx + v * dy) / d;
                        let band = 0.90 + 0.14 * ((v * 6.0 + 0.6 * u).sin() * (i % 2 == 1) as i32 as f32);
                        scale(mix(t, PALE, 0.35 * smoothstep(0.3, 1.0, day)), band * (0.30 + 0.75 * smoothstep(-0.7, 0.4, day)))
                    });
                    if i == 3 {
                        p.path(&(0..=10).map(|k| { let a = PI * k as f32 / 10.0; let (x, y) = (a.cos() * s * 1.6, a.sin() * s * 0.32); (q.0 + x * 0.955 + y * 0.295, q.1 - x * 0.295 + y * 0.955) }).collect::<Vec<P>>(), s * 0.20, mix(t, IVORY, 0.5), 1.0);
                    }
                }
            }
            Layer::Glaze => {
                // One falling star for every few bars.
                let u = (m.g.beat * 0.0625).fract() * 5.0;
                if u < 1.0 {
                    let r = hash2((m.g.beat * 0.0625) as i32, 4);
                    let q = (-0.9 + r + 0.7 * u, 0.06 + 0.22 * u);
                    p.limb((q.0 - 0.16, q.1 - 0.05), q, 0.0005, 0.004, IVORY, (u * PI).sin());
                }
            }
        }
    }

    fn statue(&self, l: Layer, p: &mut Paint, m: &Moment) {
        let marble = mix(IVORY, self.c[1], 0.22);
        match l {
            Layer::Sky => self.wall(p, m, hex(0x4A5A80)),
            Layer::Far => {
                for i in 0..5 {
                    // Tall windows on the night between the pillars.
                    let x = -1.62 + 0.80 * i as f32;
                    let (sky, foot) = (self.c[0], mix(self.c[1], self.c[2], 0.25));
                    p.slab((x - 0.11, 0.16), (x + 0.11, 0.66), 0.10, 1.0, |u, y| {
                        let bar = (u - x).abs() < 0.005 || ((y - 0.16) * 8.0).fract() < 0.045;
                        if bar { hex(0x2A2030) } else { gradient(&[sky, foot], (y - 0.16) * 2.0) }
                    });
                }
            }
            Layer::Base => {
                let (shade, k) = (self.c[3], open(m));
                p.land(|_| 0.80, |x, y, d| {
                    let z = 0.2 / (d + 0.06);
                    let on = ((x * z * 2.2).floor() as i32 + (z * 5.0).floor() as i32) % 2 == 0;
                    let vein = noise2(x * 9.0 + noise2(y * 30.0, x * 3.0) * 3.0, y * 40.0);
                    let c = if on { mix(IVORY, hex(0x9A90A8), vein * 0.7) } else { mix(hex(0x4A4460), hex(0x2E2A44), vein) };
                    light(mix(c, shade, 0.38 + d), PALE, 0.10 * k)
                });
            }
            Layer::Things => {
                column(p, -1.0, (0.03, 0.83), 0.060, marble);
                column(p, 1.02, (0.03, 0.83), 0.060, marble);
                let (x, y) = (0.44, 0.735);
                let pop = enter(m, 0.0);
                shadow(p, (x, 0.915), 0.24, 0.6);
                p.slab((x - 0.150, y), (x + 0.150, 0.915), 0.006, 1.0, |i, j| {
                    let rim = j < y + 0.022 || j > 0.890;
                    let vein = noise2(i * 14.0 + 4.0, j * 22.0);
                    scale(mix(marble, hex(0x8A84A0), vein * 0.5), if rim { 1.0 } else { 0.74 } * (1.0 - 0.7 * (i - x)))
                });
                p.slab((x - 0.060, 0.805), (x + 0.060, 0.845), 0.004, 1.0, |_, _| GOLD);
                // Stone that listens: it breathes with the held notes.
                let u = m.g.beat * 0.125 * PI;
                let b = Body { lean: 0.03 * u.sin(), nod: 0.10 + 0.05 * u.cos(), hands: [(-0.10, -0.60), (0.150, -1.00 - 0.02 * u.sin())], look: -0.7, ..actor::standing() };
                let w = Wear { skin: marble, top: mix(marble, hex(0x9A94B0), 0.22), legs: marble, hair: mix(marble, hex(0x8A84A0), 0.45), shoe: marble, trim: marble, loose: 0.95, hat: Hat::Bun, coat: (0.385, 0.060) };
                actor::draw(p, (x, y + 0.004), 0.60 * pop, &b, &w, &Lit { edge: hex(0x2A2440), rim: ((-1.0, -0.4), PALE, 0.9), veil: (self.c[1], 0.10) });
                // Folds of the robe, cut in stone.
                for i in 0..5 {
                    let a = -0.07 + 0.035 * i as f32;
                    p.line((x + a * 0.55 * 0.60, y - 0.40 * 0.60), (x + a * 1.55 * 0.60, y - 0.07 * 0.60), 0.004, hex(0x8A84A0), 0.75);
                }
                p.oval((x + 0.150 * 0.6, y - 1.045 * 0.60), (0.030, 0.030), 0.0, 1.0, |u, v| mix(GOLD, PALE, (0.6 - (u + 0.3).hypot(v + 0.3)).max(0.0)));
            }
            Layer::Glaze => {
                cone(p, (-0.20, -0.2), (0.46, 0.92), (0.03, 0.28), PALE, 0.18 + 0.14 * open(m));
                self.dust(p, m, 22);
            }
        }
    }

    fn violin(&self, l: Layer, p: &mut Paint, m: &Moment) {
        match l {
            Layer::Sky => {
                let c = [scale(self.c[1], 0.70), mix(self.c[0], WINE, 0.30), self.c[3]];
                p.wash(|x, y, _| {
                    // Velvet.
                    let d = (x - 0.40).hypot((y - 0.6) * 1.2);
                    let fold = 0.90 + 0.14 * ((x * 5.0 + y * 7.0).sin() + (x * 11.0 - y * 4.0).sin()) * 0.5;
                    scale(gradient(&c, (d * 0.85).min(1.0)), fold)
                });
            }
            Layer::Far => {}
            Layer::Base => p.glow((0.42, 0.62), 0.85, self.c[2], 0.20 * open(m)),
            Layer::Things => {
                let (x, y) = (0.46, 0.635);
                let half = [(-0.44, 0.085), (-0.40, 0.170), (-0.27, 0.205), (-0.15, 0.175), (-0.085, 0.118), (0.02, 0.112), (0.085, 0.165), (0.20, 0.250), (0.36, 0.262), (0.50, 0.200), (0.545, 0.080)];
                let mut out: Vec<P> = half.iter().map(|v| (x + v.0, y - v.1)).collect();
                out.extend(half.iter().rev().map(|v| (x + v.0, y + v.1)));
                let line = smooth(&out);
                let big: Vec<P> = line.iter().map(|v| (x + (v.0 - x) * 1.025, y + (v.1 - y) * 1.045 + 0.012)).collect();
                p.poly(&big, BLACK, 0.75);
                let lamp = self.c[2];
                p.poly_by(&line, 1.0, |i, j| {
                    let grain = noise2(i * 3.0, j * 90.0);
                    let u = ((j - y) / 0.27).abs();
                    let c = mix(mix(hex(0xD07A30), hex(0xF0A850), grain * 0.6), hex(0x6A2A14), u.powi(3) * 0.8 + 0.12);
                    light(c, lamp, 0.30 * smoothstep(0.16, 0.0, ((i - j * 0.5 - 0.02).rem_euclid(0.62) - 0.2).abs()))
                });
                p.path(&line, 0.010, hex(0x4A1C10), 1.0);
                for s in [-1.0, 1.0] {
                    // The two f-shaped holes.
                    let q: Vec<P> = [(0.10, 0.092), (0.075, 0.108), (0.050, 0.095), (-0.010, 0.080), (-0.070, 0.066), (-0.095, 0.078), (-0.118, 0.062)].iter().map(|v| (x + 0.075 + v.0, y + s * v.1)).collect();
                    p.path(&q, 0.012, BLACK, 1.0);
                    p.disc(q[0], 0.013, BLACK, 1.0);
                    p.disc(q[6], 0.013, BLACK, 1.0);
                }
                // Fingerboard, tailpiece, bridge.
                p.poly_by(&[(-1.9, y - 0.020), (x - 0.06, y - 0.038), (x - 0.06, y + 0.038), (-1.9, y + 0.020)], 1.0, |_, j| mix(hex(0x34262A), BLACK, ((j - y) * 26.0).abs()));
                p.poly(&[(x + 0.27, y - 0.030), (x + 0.56, y - 0.016), (x + 0.56, y + 0.016), (x + 0.27, y + 0.030)], BLACK, 1.0);
                p.slab((x + 0.108, y - 0.062), (x + 0.128, y + 0.062), 0.008, 1.0, |_, _| hex(0xF0CC90));
                for i in 0..4 {
                    let u = i as f32 - 1.5;
                    let v = m.g.bars[3 + i * 12];
                    let ends = (-1.9, x + 0.118);
                    let at = |k: f32| (ends.0 + (ends.1 - ends.0) * k, y + u * (0.009 + 0.0085 * k) + 0.016 * v * (k * PI * 3.0).sin() * (m.t * (15.0 + 3.0 * i as f32)).sin() * (1.0 - k).min(k * 4.0).min(1.0));
                    let q: Vec<P> = (0..=36).map(|k| at(k as f32 / 36.0)).collect();
                    p.path(&q, 0.0045 - 0.0006 * i as f32, mix(hex(0xC8C0B0), PALE, v), 0.95);
                    p.line((x + 0.118, y + u * 0.030 * 0.6), (x + 0.28, y + u * 0.011), 0.003, IVORY, 0.9);
                }
                // The bow goes up and down with the bars.
                let s = 0.20 * (m.g.beat * PI * 0.5).sin();
                let (a, b) = ((x + 0.070 + s * 0.24, y - 0.60 + s), (x - 0.055 + s * 0.24, y + 0.46 + s));
                p.line((a.0 + 0.030, a.1), (b.0 + 0.034, b.1), 0.013, hex(0x5A2414), 1.0);
                p.line(a, b, 0.013, IVORY, 0.95);
                p.slab((b.0 - 0.012, b.1 - 0.075), (b.0 + 0.044, b.1 - 0.010), 0.008, 1.0, |_, _| BLACK);
            }
            Layer::Glaze => {
                for i in 0..12 {
                    // Rosin flies off the bow.
                    let u = (m.t * 0.35 + hash2(i, 3)).fract();
                    p.disc((0.44 + 0.20 * (hash2(i, 5) - 0.5) - 0.05 * u, 0.60 - 0.12 * u), 0.0035, PALE, 0.7 * (1.0 - u) * open(m));
                }
            }
        }
    }

    fn foyer(&self, l: Layer, p: &mut Paint, m: &Moment) {
        let marble = mix(IVORY, self.c[4], 0.40);
        match l {
            Layer::Sky => self.wall(p, m, hex(0x8A5A48)),
            Layer::Far => {}
            Layer::Base => {
                self.boards(p, 0.86);
                // The stairs come down from the left and widen.
                for i in 0..11 {
                    let k = i as f32 / 10.0;
                    let y = 0.40 + 0.048 * i as f32;
                    let (a, b) = (-0.62 - 0.26 * k * k, 0.04 + 0.22 * k * k);
                    p.bar((a, y), (b, y + 0.050), mix(scale(marble, 0.62), self.c[3], 0.25), 1.0);
                    p.bar((a, y), (b, y + 0.012), scale(marble, 0.95), 1.0);
                    let (u, v) = (a + (b - a) * 0.24, a + (b - a) * 0.76);
                    p.bar((u, y), (v, y + 0.050), scale(hex(0x9A2434), 0.72), 1.0);
                    p.bar((u, y), (v, y + 0.013), hex(0xB8303E), 1.0);
                }
            }
            Layer::Things => {
                for s in [-1.0, 1.0] {
                    // The hand rail on both sides.
                    let x = |k: f32| -0.29 + s * (0.35 + 0.25 * k * k) + 0.02 * k;
                    for i in 0..9 {
                        let k = i as f32 / 8.0;
                        let y = 0.40 + 0.48 * k;
                        p.limb((x(k), y - 0.10), (x(k), y + 0.02), 0.009, 0.013, marble, 1.0);
                    }
                    let q: Vec<P> = (0..=12).map(|i| { let k = i as f32 / 12.0; (x(k), 0.29 + 0.48 * k) }).collect();
                    p.path(&q, 0.026, NIGHT, 1.0);
                    p.path(&q, 0.017, GOLD, 1.0);
                    let e = *q.last().unwrap();
                    p.slab((e.0 - 0.030, e.1 - 0.02), (e.0 + 0.030, 0.90), 0.008, 1.0, |_, _| marble);
                    p.disc((e.0, e.1 - 0.050), 0.034, mix(self.c[2], PALE, 0.4), 1.0);
                }
                chandelier(p, (0.66, 0.26), 0.20 * enter(m, 0.0), m, self.c[2]);
            }
            Layer::Glaze => {
                p.glow((0.66, 0.26), 0.50, self.c[2], 0.28 + 0.25 * open(m));
                self.dust(p, m, 16);
            }
        }
    }

    fn lake(&self, l: Layer, p: &mut Paint, m: &Moment) {
        let line = 0.58;
        match l {
            Layer::Sky => {
                let s = [self.c[0], mix(self.c[0], self.c[1], 0.6), self.c[1]];
                p.wash(|x, y, _| mix(gradient(&s, (y / line).clamp(0.0, 1.0)), IVORY, 0.10 * smoothstep(0.55, 0.8, noise2(x * 1.6 + m.t * 0.01, y * 7.0))));
                stars(p, m, 0.45, 80, IVORY);
            }
            Layer::Far => {
                for (k, (h, f)) in [(0.20, 1.1), (0.11, 2.0)].into_iter().enumerate() {
                    let c = mix(self.c[3], self.c[1], 0.45 - 0.25 * k as f32);
                    p.wash(|x, y, old| if y < line && y > line - h * (0.3 + noise2(x * f + 9.0 * k as f32, 4.0)) { c } else { old });
                }
            }
            Layer::Base => {
                p.mirror(line, m.t * 0.6, 0.9, |_, d, crest, c| light(mix(mix(self.c[0], NIGHT, 0.4), c, 0.80 * (1.0 - d * 0.9)), PALE, crest * 0.08));
                for i in 0..14 {
                    // The moon's road.
                    let y = line + 0.02 + 0.028 * i as f32;
                    let w = 0.030 + 0.012 * i as f32;
                    let s = w * (0.6 + 0.4 * (m.t * 1.4 + i as f32 * 1.9).sin());
                    p.line((0.50 - s, y), (0.50 + s, y), 0.005, PALE, 0.40);
                }
            }
            Layer::Things => {
                let moon = (0.50, 0.22);
                p.glow(moon, 0.42, PALE, 0.40 + 0.15 * open(m));
                p.oval(moon, (0.095, 0.095), 0.0, 1.0, |u, v| mix(PALE, hex(0xC8C0B0), 0.7 * smoothstep(0.55, 0.75, noise2(u * 2.4 + 5.0, v * 2.4))));
                let go = 0.030 * (m.t * 0.10).sin();
                for (i, (x, y, s, way)) in [(-0.44f32, 0.800f32, 0.185f32, 1.0f32), (0.16, 0.835, 0.205, -1.0), (0.80, 0.720, 0.120, -1.0)].into_iter().enumerate() {
                    let at = (x + go * way * (1.0 + i as f32), y + 0.004 * (m.t * 0.9 + i as f32).sin());
                    for k in 0..4 {
                        let u = k as f32;
                        let w = s * (0.60 - 0.09 * u) * (0.85 + 0.15 * (m.t * 1.6 + u * 1.7).sin());
                        p.line((at.0 - w, at.1 + 0.020 + 0.018 * u), (at.0 + w, at.1 + 0.020 + 0.018 * u), 0.007, IVORY, 0.45 - 0.10 * u);
                    }
                    swan(p, at, s, way, mix(IVORY, self.c[1], 0.12));
                }
            }
            Layer::Glaze => {
                for i in 0..12 {
                    // Reeds at the near bank.
                    let x = -1.25 + 0.05 * i as f32 + 1.95 * (i > 5) as i32 as f32;
                    let h = 0.10 + 0.08 * hash2(i, 4);
                    let sway = 0.015 * (m.t * 0.8 + i as f32).sin();
                    p.line((x, 1.0), (x + sway, 0.97 - h), 0.006, NIGHT, 1.0);
                    p.limb((x + sway, 0.97 - h), (x + sway, 0.93 - h), 0.008, 0.008, hex(0x3A2430), 1.0);
                }
                self.dust(p, m, 20);
            }
        }
    }

    fn organ(&self, l: Layer, p: &mut Paint, m: &Moment) {
        match l {
            Layer::Sky => self.wall(p, m, hex(0x5A3A2E)),
            Layer::Far => {}
            Layer::Base => {
                self.boards(p, 0.86);
                p.glow((0.50, 0.40), 0.80, self.c[2], 0.24 * open(m));
            }
            Layer::Things => {
                column(p, -1.04, (0.03, 0.86), 0.070, mix(self.c[4], IVORY, 0.35));
                // The case, then pipes in three towers; the light in them is the song.
                p.slab((-0.02, 0.610), (1.04, 0.870), 0.010, 1.0, |x, y| {
                    let u = ((x + 0.02) / 0.265).rem_euclid(1.0);
                    if y < 0.628 { GOLD } else if !(0.07..0.93).contains(&u) || y > 0.845 { mix(WOOD, BLACK, 0.40) } else { mix(WOOD, BLACK, 0.62) }
                });
                for i in 0..21 {
                    let u = i as f32 / 20.0;
                    let x = 0.02 + 0.98 * u;
                    let tower = ((u * 3.0).fract() - 0.5).abs() * 2.0;
                    let mid = 1.0 - ((u - 0.5) * 2.0).abs();
                    let top = 0.36 - 0.16 * (1.0 - tower) - 0.10 * mid;
                    let v = m.g.bars[2 + i * 2];
                    let r = 0.0205;
                    p.slab((x - r - 0.003, top - 0.003), (x + r + 0.003, 0.612), 0.010, 1.0, |_, _| BLACK);
                    p.slab((x - r, top), (x + r, 0.610), 0.009, 1.0, |a, y| {
                        let k = (a - x) / r;
                        let shine = (1.0 - ((k + 0.35) / 0.30).abs()).max(0.0);
                        let c = mix(hex(0x8A7A78), IVORY, 0.25 + 0.65 * shine);
                        let on = smoothstep(0.02, -0.02, (0.61 - (0.61 - top) * v) - y);
                        mix(scale(mix(c, GOLD, 0.35), 1.0 - 0.45 * k.abs()), PALE, 0.35 * on)
                    });
                    // The mouth of the pipe glows with its note.
                    p.poly(&[(x - r * 0.8, 0.560), (x + r * 0.8, 0.560), (x, 0.530)], mix(BLACK, self.c[2], v), 1.0);
                }
                for (i, x) in [0.0f32, 0.345, 0.675, 1.02].into_iter().enumerate() {
                    p.bar((x - 0.014, 0.19 + 0.05 * (i == 0 || i == 3) as i32 as f32), (x + 0.014, 0.615), mix(WOOD, BLACK, 0.35), 1.0);
                    p.disc((x, 0.180 + 0.05 * (i == 0 || i == 3) as i32 as f32), 0.024, GOLD, 1.0);
                }
                // Three rows of keys.
                for i in 0..3 {
                    let y = 0.665 + 0.030 * i as f32;
                    p.slab((0.31, y), (0.71, y + 0.022), 0.003, 1.0, |x, v| if v < y + 0.012 && (x * 60.0).rem_euclid(1.0) < 0.45 { BLACK } else { IVORY });
                }
            }
            Layer::Glaze => {
                cone(p, (-0.20, -0.2), (0.44, 0.90), (0.03, 0.34), self.c[2], 0.10 + 0.14 * open(m));
                self.dust(p, m, 20);
            }
        }
    }

    fn hall(&self, l: Layer, p: &mut Paint, m: &Moment) {
        match l {
            Layer::Sky => {
                let (c, shade, lamp, k) = (self.c[4], self.c[3], self.c[2], open(m));
                // The dome over the seats.
                p.wash(|x, y, _| {
                    let d = (x * 0.62).hypot((y - 0.50) * 1.2);
                    let ring = (d * 9.0).fract();
                    let c = mix(mix(c, lamp, 0.10 * k), shade, (d * 0.7).min(0.8));
                    if ring < 0.05 { mix(c, lamp, 0.14) } else { c }
                });
            }
            Layer::Far => {}
            Layer::Base => p.land(|_| 0.885, |x, _, d| {
                let z = 0.2 / (d + 0.05);
                let c = mix(hex(0xA8683C), hex(0x6A3826), d * 5.0);
                light(if (x * z * 3.0).rem_euclid(1.0) < 0.05 { scale(c, 0.7) } else { c }, self.c[2], 0.15 * open(m))
            }),
            Layer::Things => {
                // Three balconies, their lamps in time with the song.
                for i in 0..3 {
                    let y = 0.525 + 0.098 * i as f32;
                    let c = mix(WINE, self.c[3], 0.42 - 0.10 * i as f32);
                    let (lamp, bars) = (self.c[2], &m.g.bars);
                    p.wash(|x, v, old| {
                        let top = y + 0.030 * (x * 0.9).powi(2);
                        let e = v - top;
                        if !(0.0..0.098).contains(&e) {
                            return old;
                        }
                        if e < 0.052 {
                            let j = (x / 0.13).floor();
                            let u = (x / 0.13 - j - 0.5) * 0.13;
                            let on = bars[((j as i32 * 5 + i * 11).rem_euclid(56)) as usize];
                            let c = if e < 0.007 { mix(GOLD, c, 0.25) } else { c };
                            return if u.hypot(e - 0.028) < 0.010 { mix(lamp, PALE, on) } else { light(c, lamp, 0.35 * (0.045 - u.hypot(e - 0.028)).max(0.0) * 20.0 * (0.4 + on)) };
                        }
                        // Dark boxes with people in them.
                        let j = (x / 0.052).floor();
                        let u = (x / 0.052 - j - 0.5) * 0.052;
                        if u.hypot(e - 0.090) < 0.014 { scale(c, 0.75) } else { scale(c, 0.30) }
                    });
                }
                heads(p, m, 0.845, 0.022, (-1.9, 1.9), mix(NIGHT, WINE, 0.15), self.c[2], 0.0);
                for i in 0..13 {
                    // Footlights along the edge.
                    let x = -1.2 + 0.2 * i as f32;
                    p.limb((x - 0.014, 0.892), (x + 0.014, 0.892), 0.012, 0.012, mix(self.c[2], PALE, m.g.bars[(i * 4) as usize]), 1.0);
                }
                curtain(p, (0.93, -0.2), (2.0, 0.93), hex(0xA02438), m);
            }
            Layer::Glaze => {
                cone(p, (0.40, -0.2), (-0.22, 0.94), (0.03, 0.26), PALE, 0.16 + 0.16 * open(m));
                self.dust(p, m, 18);
            }
        }
    }
}

/// Gold leaf: ivory where the light falls, deeper at the foot, never flat.
fn leaf(x: f32, y: f32, v: f32, cap: f32) -> Rgb {
    let n = noise2(x / cap * 3.1, y / cap * 3.1);
    gradient(&LEAF, (v * 0.80 + n * 0.28 - 0.08).clamp(0.0, 1.0))
}

impl Film for Aria {
    fn look(&self) -> Look {
        Look {
            face: || {
                let mut t = face(include_bytes!("../../assets/fonts/VesperLibre-Heavy.ttf"));
                t.caps = false;
                t
            },
            tempo: Tempo { range: (50.0, 140.0), steps: &[(70.0, 32.0), (100.0, 16.0), (f32::MAX, 8.0)], free: true, calm: true },
            size: 0.165,
            gap: 0.075,
            even: true,
            flow: 5.0,
            leave: 1.1,
            tilt: 0.0,
            whip: false,
            night: NIGHT,
            ink: PALE,
            soft: hex(0xD8CCB0),
            upper: false,
            ready: "The house lights dim",
            paused: "Interval",
        }
    }

    fn song(&mut self, seed: i32) {
        self.seed = seed;
    }

    fn hear(&mut self, _g: &Groove, dt: f32) {
        lean(&mut self.mood, self.seed.rem_euclid(3) as usize, dt);
        self.c = tones(&MOODS, &self.mood);
    }

    fn spots(&self) -> &'static [Spot] {
        &HOUSE
    }

    fn paint(&self, scene: usize, layer: Layer, p: &mut Paint, m: &Moment) {
        match scene {
            STAGE => self.orchestra(layer, p, m),
            PIANO => self.piano(layer, p, m),
            HARP => self.harp(layer, p, m),
            BALLET => self.ballet(layer, p, m),
            ROSE => self.rose(layer, p, m),
            HEAVEN => self.heaven(layer, p, m),
            STATUE => self.statue(layer, p, m),
            VIOLIN => self.violin(layer, p, m),
            FOYER => self.foyer(layer, p, m),
            LAKE => self.lake(layer, p, m),
            ORGAN => self.organ(layer, p, m),
            _ => self.hall(layer, p, m),
        }
    }

    fn hero(&self, scene: usize, m: &Moment) -> Option<Hero> {
        // Half the tempo where the song is fast.
        let beat = m.g.beat * if m.g.step == 0 { 1.0 } else { 0.5 };
        let run = 0.025 * (m.g.beat * PI).sin();
        let (at, size, body, prop) = match scene {
            STAGE => ((0.0, 0.925), 0.60, Body { look: actor::AWAY, ..actor::conduct(beat, open(m)) }, BATON),
            PIANO => ((-0.42, 0.915), 0.60, Body { look: 0.9, lean: 0.06 + 0.03 * (beat * PI).sin(), ..actor::sit(beat, 0.27, (0.24 + run, -0.45), (0.31 - run, -0.45)) }, KEYS),
            HARP => ((-0.06, 0.925), 0.60, Body { look: 0.8, ..actor::play(beat, 0.5, (0.17 + run, -0.60), (0.34 - run, -0.66)) }, GOWN),
            BALLET => ((-0.02, 0.930), 0.60, actor::ballet(beat), TUTU),
            ROSE => ((-0.42, 0.930), 0.54, Body { look: actor::AWAY, ..actor::standing() }, GUEST),
            STATUE => ((-0.18, 0.925), 0.58, Body { look: 0.9, nod: -0.10, ..actor::standing() }, GUEST),
            FOYER => ((-0.27, 0.910), 0.56, Body { look: 0.5 * (m.t * 0.4).sin(), ..actor::rock(beat, 0.35) }, GOWN),
            ORGAN => ((0.51, 0.935), 0.52, Body { look: actor::AWAY, ..actor::sit(beat, 0.24, (-0.17 + run, -0.50), (0.17 - run, -0.50)) }, KEYS),
            HEAVEN | VIOLIN | LAKE => return None,
            _ => {
                // The singer opens the arms with the music.
                let k = open(m);
                ((-0.22, 0.945), 0.60, Body { look: actor::AWAY, hands: [(-0.18 - 0.08 * k, -0.55 - 0.20 * k), (0.18 + 0.08 * k, -0.55 - 0.20 * k)], ..actor::rock(beat, 0.3) }, GOWN)
            }
        };
        Some(Hero { at, size, body, prop })
    }

    fn cast(&self, p: &mut Paint, h: &Hero, m: &Moment) {
        let s = h.size;
        let to = |q: P| (h.at.0 + q.0 * s, h.at.1 + q.1 * s);
        let n = self.seed * 2;
        let w = match h.prop {
            TUTU => Wear { hat: Hat::Bun, coat: (0.115, 0.165), top: pick(&[hex(0xE8A0B0), hex(0xA8C8F0), IVORY], self.seed), legs: hex(0xE8CCBC), trim: IVORY, shoe: hex(0xF0B0A8), ..formal(n + 1) },
            GOWN | 0 => formal(n + 1),
            _ => formal(n),
        };
        shadow(p, (h.at.0, h.at.1 + 0.004), 0.20 * s, 0.5);
        actor::draw(p, h.at, s, &h.body, &w, &self.lit(if h.at.0 < 0.0 { 0.8 } else { -0.8 }));
        if h.prop == BATON {
            let v = to(h.body.hands[1]);
            p.limb(v, (v.0 + 0.055, v.1 - 0.060), 0.004, 0.002, IVORY, 1.0);
            // The music follows the baton as a trail of gold.
            for k in 1..14 {
                let u = k as f32 / 14.0;
                let q = actor::conduct((m.g.beat - k as f32 * 0.045) * if m.g.step == 0 { 1.0 } else { 0.5 }, open(m)).hands[1];
                let q = to(q);
                p.disc((q.0 + 0.055, q.1 - 0.060), 0.006 * (1.0 - u) + 0.001, PALE, 0.8 * (1.0 - u));
            }
        }
    }

    fn camera(&self, e: &mut Eye, m: &Moment) {
        e.pan.0 += 0.007 * (m.t * 0.19).sin();
        e.zoom *= 1.0 + 0.018 * m.g.warm;
    }

    /// Between two rooms a pillar and a curtain; between house and dream, a frame.
    fn seam(&self, p: &mut Paint, at: f32, upright: bool, seed: i32, m: &Moment) {
        let (w, h) = p.size();
        let half = h * if upright { 0.12 } else { 0.075 };
        let marble = mix(IVORY, self.c[4], 0.40);
        let (a, b) = if upright { ((at - half, 0.0), (at + half, h)) } else { ((0.0, at - half), (w, at + half)) };
        p.map_rect(a, b, |x, y, _| {
            let (u, v) = if upright { ((x - at) / half, y / h) } else { ((y - at) / half, x / h) };
            if upright {
                // A pillar in the middle, cloth on both sides.
                if u.abs() < 0.46 {
                    let k = u / 0.46;
                    if v < 0.05 || v > 0.95 || (0.065..0.080).contains(&v) { return scale(GOLD, 1.0 - 0.5 * k.abs()) }
                    return scale(marble, (1.05 - 0.55 * (k + 0.25).powi(2)) * (0.90 + 0.12 * (k.asin() * 9.0).cos()));
                }
                let f = ((u + 0.04 * (v * 5.0 + m.t * 0.3).sin()) * 22.0).sin();
                return if u.abs() > 0.95 { GOLD } else { scale(hex(0xA02438), 0.62 + 0.34 * f) };
            }
            // A gilded cornice with a row of eggs and darts.
            let e = ((v * 14.0).fract() - 0.5) * 2.0;
            let egg = 1.0 - (e * 1.3).hypot(u / 0.42);
            let c = if u.abs() > 0.86 { PALE } else if egg > 0.0 { mix(GOLD, PALE, egg) } else { mix(scale(GOLD, 0.55), WINE, 0.35) };
            scale(c, 1.0 - 0.25 * u)
        });
        if upright {
            // Tassels.
            for s in [-1.0, 1.0] {
                let q = (at + s * half * 0.72, h * (0.62 + 0.02 * hash2(seed, 3)));
                p.limb_px((at + s * half * 0.98, q.1 - h * 0.10), q, h * 0.006, h * 0.008, GOLD, 1.0);
                p.limb_px(q, (q.0, q.1 + h * 0.06), h * 0.009, h * 0.015, GOLD, 1.0);
            }
        }
    }

    fn passer(&self, p: &mut Paint, x: f32, seed: i32, m: &Moment) {
        let (w, h) = p.size();
        p.eye = Eye { w, h, zoom: 1.0, pan: (0.0, 0.0), at: x / w.max(1.0), mirror: seed % 2 == 0 };
        match seed.rem_euclid(3) {
            0 => {
                for i in 0..6 {
                    // Pages of a score on the wind.
                    let r = |k| hash2(seed + i * 5, k);
                    let c = (-0.55 + 1.1 * r(1), 0.10 + 0.75 * r(2) + 0.03 * (m.t * 1.6 + r(3) * 6.0).sin());
                    let a = r(4) * 2.0 - 1.0 + 0.4 * (m.t * 1.2 + r(5) * 6.0).sin();
                    let (s, co) = a.sin_cos();
                    let q = |u: f32, v: f32| (c.0 + (u * co - v * s) * 0.10, c.1 + (u * s + v * co) * 0.13);
                    p.poly(&[q(-0.7, -0.8), q(0.7, -0.8), q(0.7, 0.8), q(-0.7, 0.8)], IVORY, 1.0);
                    for k in 0..4 {
                        let v = -0.55 + 0.36 * k as f32;
                        p.line(q(-0.55, v), q(0.55, v), 0.0035, hex(0x5A4A5A), 0.8);
                        p.disc(q(-0.4 + 0.8 * r(k + 9), v), 0.010, BLACK, 1.0);
                    }
                }
            }
            1 => column(p, 0.0, (-0.1, 1.1), 0.12, mix(IVORY, self.c[3], 0.45)),
            _ => {
                hang((-0.6, -0.02), (0.6, -0.02), 0.24, 11, |q, _| p.limb(q, (q.0, q.1 + 0.05), 0.014, 0.022, GOLD, 1.0));
                heads(p, m, 0.86, 0.070, (-0.5, 0.5), NIGHT, self.c[2], 0.0);
            }
        }
    }

    /// Three lines of a stave run from the words to the player, with notes on them.
    fn tie(&self, p: &mut Paint, s: &Set, to: P, m: &Moment) {
        let cap = s.l.cap * s.put.k;
        let q = thread(s, to);
        let wave = |u: f32| cap * 0.07 * (u * 11.0 - m.t * 1.2).sin() * (u * PI).sin();
        let gap = |u: f32| cap * 0.085 * (1.0 - u * 0.9);
        for v in q.windows(2) {
            for k in -1..=1 {
                let at = |i: usize| (v[i].0.0, v[i].0.1 + wave(v[i].1) + k as f32 * gap(v[i].1));
                p.limb_px(at(0), at(1), 0.45, 0.45, mix(GOLD, PALE, 0.4), 0.80);
            }
        }
        for i in 0..if q.is_empty() { 0 } else { 4 } {
            // Notes travel along it.
            let u = 0.08 + 0.84 * (m.g.beat * 0.0625 + i as f32 * 0.25).fract();
            let v = q[((u * (q.len() - 1) as f32) as usize).min(q.len() - 1)];
            let c = (v.0.0, v.0.1 + wave(v.1) + gap(v.1) * ((i % 3) as f32 - 1.0));
            let r = (cap * 0.050).max(1.2);
            p.limb_px((c.0 - r * 0.4, c.1), (c.0 + r * 0.4, c.1), r, r, PALE, (u * PI).sin());
            p.limb_px((c.0 + r * 1.1, c.1), (c.0 + r * 1.1, c.1 - r * 4.2), r * 0.25, r * 0.25, PALE, (u * PI).sin());
        }
    }

    fn write(&self, p: &mut Paint, s: &Set, m: &Moment) {
        let cap = s.l.cap * s.put.k;
        // A note that is held leaves light behind it, under the word.
        if let Some(i) = s.l.parts.iter().rposition(|q| q.start <= s.pos) {
            let q = &s.l.parts[i];
            let held = (s.pos - q.last()) as f32 - 0.45;
            let next = s.l.parts.get(i + 1).map_or(9.0, |n| (n.start - s.pos) as f32);
            if held > 0.0 && held < 5.0 && next > 0.05 {
                let k = smoothstep(0.0, 0.4, held) * smoothstep(5.0, 2.5, held) * smoothstep(0.0, 0.3, next) * (0.35 + 0.65 * m.g.warm) * s.alpha;
                let (a, b) = q.ends();
                let (a, b) = (s.put.out((a.0, q.base + cap * 0.17)), s.put.out((b.0, q.base + cap * 0.17)));
                p.beam_px(a, b, 1.0, cap * 0.16, GOLD, 0.60 * k);
            }
        }
        let puts: Vec<Put> = vec![s.put; s.l.parts.len()];
        ground(p, s, &puts, NIGHT, mix(NIGHT, IVORY, 0.48));
        let sweep = s.pos as f32 * 0.16;
        for q in &s.l.parts {
            q.draw(p, s.put, s.pos, |d, old| {
                let u = (d.since + 0.06) / 0.34;
                if u <= 0.0 {
                    return old;
                }
                // The leaf is laid on in flakes, then rubbed bright.
                let grain = 0.6 * hash2((d.x / 2.0) as i32, (d.y / 2.0) as i32) + 0.4 * noise2(d.x / cap * 5.0, d.y / cap * 5.0);
                let on = smoothstep(0.0, 0.12, u * 1.15 - grain);
                let slow = (1.0 - (((d.x + d.y * 0.6) / cap * 0.10 - sweep).rem_euclid(1.0) - 0.5).abs() / 0.08).max(0.0);
                let c = mix(leaf(d.x, d.y, d.v, cap), hex(0xFFFDF4), 0.65 * (1.0 - smoothstep(0.1, 0.9, d.since)) + 0.35 * slow);
                mix(old, clearer(s, c), d.ink(0.0) * on * s.alpha)
            });
        }
    }

    fn leave(&self, p: &mut Paint, s: &Set, u: f32, m: &Moment) {
        // The leaf comes loose and drifts upwards.
        let cap = s.l.cap;
        let far = cap * 1.4;
        for q in s.l.parts.iter().filter(|q| q.start <= s.pos) {
            let lift = |x: f32, y: f32| {
                let r = hash2((x / 2.0).floor() as i32, (y / 2.0).floor() as i32);
                let k = ((u - 0.35 * r) / 0.65).max(0.0);
                (k * k * far * (0.35 + 0.65 * r), (noise2(x / cap * 1.5, y / cap * 1.5 - m.t * 0.4) - 0.5) * k * far * 0.9)
            };
            q.warp(p, s.put, s.pos, far, |x, y| {
                let (up, side) = lift(x, y);
                (x + side, y + up)
            }, |d, old| {
                let stay = hash2((d.x / 1.5) as i32 + 5, (d.y / 1.5) as i32) > u * 1.1;
                if stay { mix(old, mix(leaf(d.x, d.y, d.v, cap), PALE, 0.5 * u), d.ink(0.0) * (1.0 - u * u) * s.alpha) } else { old }
            });
        }
    }

    fn bar(&self, p: &mut Paint, a: P, b: P, u: f32, m: &Moment) {
        // A string; notes sit on the part that has been played.
        let x = a.0 + (b.0 - a.0) * u;
        p.limb_px(a, b, 0.4, 0.4, hex(0x8A84A0), 0.55);
        p.limb_px(a, (x, a.1), 0.7, 0.7, GOLD, 0.95);
        let mut i = a.0 + 6.0;
        while i < x - 4.0 {
            let up = 2.0 * hash2(i as i32, 3);
            p.limb_px((i, a.1 - up * 0.5), (i, a.1 - up * 0.5), 1.4, 1.4, GOLD, 1.0);
            p.limb_px((i + 1.2, a.1 - up * 0.5), (i + 1.2, a.1 - 4.0 - up * 0.5), 0.35, 0.35, GOLD, 0.9);
            i += 14.0;
        }
        p.glow_px(x, a.1, 14.0, self.c[2], 0.45 + 0.25 * m.g.warm);
        p.limb_px((x, a.1), (x, a.1), 2.4, 2.4, IVORY, 1.0);
    }
}

#[cfg(test)]
mod tests {
    use super::{super::film::rules, Aria};

    rules!("aria", Aria::new);
}
