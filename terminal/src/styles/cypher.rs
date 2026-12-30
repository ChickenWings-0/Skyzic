//! Style 4, "Cypher": hip-hop. One city at night, from the subway to the roofs,
//! and one MC who walks through it. The lyrics are fat graffiti, sprayed on as
//! they are rapped and rolled over with grey paint afterwards.

use super::{
    actor::{self, Body, Hat, Lit, Wear},
    couple::{Eye, P},
    ease_out,
    film::{Door, Film, Hero, Layer, Look, Moment, Set, Spot, clearer, ground},
    groove::{Groove, Tempo},
    lettering::{Dot, Put},
    paint::{Paint, light},
    plate::Sprite,
    props::{enter, face, mic, shot, speaker, thread},
};
use crate::renderer::{Rgb, gradient, hash2, hex, mix, noise2, scale, smoothstep};
use std::f32::consts::{PI, TAU};

const NIGHT: Rgb = hex(0x0B0A12);
const INK: Rgb = hex(0x060509);
const SODIUM: Rgb = hex(0xFF9A2E);
const COBALT: Rgb = hex(0x2F56FF);
const GOLD: Rgb = hex(0xF6BE3B);
const CREAM: Rgb = hex(0xFFF1D6);
const BUFF: Rgb = hex(0x8B8A8E);
const RED: Rgb = hex(0xFF2A2A);
/// Spray cans: bottom and top of the letters. Every line takes another.
const CANS: [[Rgb; 2]; 6] = [
    [hex(0x1F3FF0), hex(0x6FD6FF)],
    [hex(0xFF5A14), hex(0xFFD85A)],
    [hex(0xD81E44), hex(0xFFA04C)],
    [hex(0x0D9C86), hex(0xC4F56E)],
    [hex(0x7A1FE0), hex(0xFF7AD9)],
    [hex(0xE9E4DA), hex(0xFFFFFF)],
];

/// The light of a song: its lamps, the haze over the city, and the dark.
#[derive(Clone, Copy)]
struct Air {
    lamp: Rgb,
    haze: Rgb,
    dark: Rgb,
    fog: f32,
}

/// Warm sodium for boom bap, cold fog for drill, purple haze for trap.
const AIRS: [Air; 3] = [
    Air { lamp: SODIUM, haze: hex(0x8A4028), dark: hex(0x120C14), fog: 0.10 },
    Air { lamp: hex(0xA9CCFF), haze: hex(0x2C4E78), dark: hex(0x080E18), fog: 0.42 },
    Air { lamp: hex(0xE267FF), haze: hex(0x5E2390), dark: hex(0x100820), fog: 0.26 },
];

const PLATFORM: usize = 0;
const CAR: usize = 1;
const TUNNEL: usize = 2;
const CIRCLE: usize = 3;
const RIDER: usize = 4;
const SHOP: usize = 5;
const COURT: usize = 6;
const WRITER: usize = 7;
const BOOTH: usize = 8;
const DECKS: usize = 9;
const STAGE: usize = 10;

/// The map of the city: roofs, street, subway.
const CITY: [Spot; 12] = [
    Spot { name: "platform", at: (0, 2), shots: &[shot(0.0, 0.50, 1.0), shot(-0.30, 0.52, 1.18), shot(0.10, 0.44, 1.10)], doors: &[Door { to: CAR, at: (0.40, 0.55), size: (0.085, 0.175), round: false }] },
    Spot { name: "train", at: (1, 2), shots: &[shot(0.0, 0.50, 1.0), shot(0.10, 0.48, 1.22), shot(-0.25, 0.46, 1.12)], doors: &[Door { to: TUNNEL, at: (-0.32, 0.36), size: (0.30, 0.165), round: false }] },
    Spot { name: "tunnel", at: (2, 2), shots: &[shot(0.0, 0.50, 1.0), shot(0.24, 0.52, 1.25), shot(-0.20, 0.42, 1.10)], doors: &[] },
    Spot { name: "circle", at: (0, 1), shots: &[shot(0.0, 0.50, 1.0), shot(0.10, 0.52, 1.20), shot(0.46, 0.60, 1.45)], doors: &[Door { to: STAGE, at: (0.545, 0.772), size: (0.062, 0.062), round: true }] },
    Spot { name: "rider", at: (1, 1), shots: &[shot(0.0, 0.50, 1.0), shot(0.15, 0.56, 1.25), shot(-0.15, 0.48, 1.08)], doors: &[Door { to: BOOTH, at: (-0.74, 0.37), size: (0.115, 0.085), round: false }] },
    Spot { name: "shop", at: (2, 1), shots: &[shot(0.0, 0.50, 1.0), shot(-0.12, 0.54, 1.28), shot(0.12, 0.46, 1.10)], doors: &[] },
    Spot { name: "court", at: (3, 1), shots: &[shot(0.0, 0.50, 1.0), shot(0.12, 0.42, 1.25), shot(-0.10, 0.54, 1.12)], doors: &[] },
    Spot { name: "writer", at: (4, 1), shots: &[shot(0.0, 0.50, 1.0), shot(-0.05, 0.50, 1.18), shot(0.10, 0.55, 1.10)], doors: &[] },
    Spot { name: "booth", at: (5, 1), shots: &[shot(0.0, 0.50, 1.0), shot(0.10, 0.44, 1.20), shot(-0.10, 0.50, 1.08)], doors: &[] },
    Spot { name: "decks", at: (6, 1), shots: &[shot(0.0, 0.50, 1.0), shot(0.0, 0.52, 1.18), shot(-0.25, 0.56, 1.32)], doors: &[Door { to: CIRCLE, at: (-0.46, 0.735), size: (0.052, 0.052), round: true }] },
    Spot { name: "stage", at: (7, 1), shots: &[shot(0.0, 0.50, 1.0), shot(0.06, 0.50, 1.22), shot(-0.10, 0.46, 1.10)], doors: &[] },
    Spot { name: "roof", at: (2, 0), shots: &[shot(0.0, 0.50, 1.0), shot(-0.18, 0.52, 1.22), shot(0.12, 0.42, 1.10)], doors: &[] },
];

pub struct Cypher {
    wall: Sprite,
    mic: Sprite,
    tape: Sprite,
    seed: i32,
    air: Air,
    /// Share of each kind of light; it changes slowly with the song.
    mood: [f32; 3],
}

impl Cypher {
    pub fn new() -> Self {
        Self {
            wall: Sprite::from_png(include_bytes!("../../assets/relic/wall.png")),
            mic: Sprite::from_png(include_bytes!("../../assets/cypher/mic.png")),
            tape: Sprite::from_png(include_bytes!("../../assets/cypher/cassette.png")),
            seed: 0,
            air: AIRS[0],
            mood: [1.0, 0.0, 0.0],
        }
    }
}

/// Clothes of a stranger.
fn wear(k: i32) -> Wear {
    let n = k.unsigned_abs() as usize;
    Wear {
        skin: [hex(0x8A5232), hex(0xD09A6C), hex(0x6B3D26), hex(0xB87B50), hex(0xEBC09A)][n % 5],
        top: [hex(0xC8202F), hex(0x2B46D8), hex(0xE9E2D2), hex(0x1F8F6A), hex(0xE9A21E), hex(0x6A35C9)][n % 6],
        legs: [hex(0x2A2D3E), hex(0x4A4E5C), hex(0x5B4A36)][n % 3],
        hair: [hex(0xE9E2D2), hex(0x14141C), hex(0xC8202F)][n / 2 % 3],
        shoe: CREAM,
        trim: GOLD,
        loose: 1.28,
        hat: [Hat::Cap, Hat::Beanie, Hat::Long, Hat::Cap, Hat::None][n % 5],
        coat: (0.05, 0.012),
    }
}

/// Houses along `base` with windows that show the spectrum.
#[allow(clippy::too_many_arguments)]
fn blocks(p: &mut Paint, m: &Moment, air: &Air, base: f32, high: f32, wide: f32, tone: Rgb, lit: f32) {
    let (a, b) = p.eye.span();
    let bars = &m.g.bars;
    let seed = (wide * 1000.0) as i32;
    let tone = mix(tone, air.haze, 0.18 + air.fog * 0.5);
    p.patch((a, base - high * 1.3), (b, base), |x, y, old| {
        let i = (x / wide).floor();
        let n = i as i32 + seed;
        let top = base - high * (0.45 + 0.75 * hash2(n, 3));
        if y < top {
            return old;
        }
        let (u, v) = ((x / wide - i) * 5.0, (y - top) / (wide * 0.30));
        let (cu, cv) = (u.floor(), v.floor());
        let pane = (u - cu - 0.5).abs() < 0.28 && (v - cv - 0.5).abs() < 0.30 && u > 0.35 && u < 4.65 && v > 0.6;
        let level = bars[((hash2(n, 9) * 20.0) as usize + cu.max(0.0) as usize * 6) % 60];
        let on = hash2(n * 7 + cu as i32, cv as i32 + 5) < 0.12 + 0.60 * level * smoothstep(base, top, y);
        if pane && on { mix(tone, mix(air.lamp, CREAM, 0.4 * hash2(cv as i32, n)), lit * 0.75) } else { scale(tone, 1.0 + 0.25 * hash2(n, 1)) }
    });
}

/// A street lamp with its cone of light.
fn lamp(p: &mut Paint, m: &Moment, air: &Air, at: P, ground: f32) {
    let post = (at.0 + 0.07, at.1 - 0.01);
    p.limb((post.0, ground), post, 0.009, 0.006, INK, 1.0);
    p.line(post, at, 0.012, INK, 1.0);
    p.disc(at, 0.014, mix(CREAM, air.lamp, 0.3), 1.0);
    p.glow(at, 0.13, air.lamp, 0.7 + 0.4 * m.g.lamp);
}

/// The light under a lamp, for the layer behind the words.
fn cone(p: &mut Paint, m: &Moment, air: &Air, at: P, ground: f32) {
    let k = 0.22 + 0.16 * m.g.lamp;
    p.patch((at.0 - 0.5, at.1), (at.0 + 0.5, ground), |x, y, old| {
        let v = (y - at.1) / (ground - at.1);
        let d = (x - at.0).abs() / (0.03 + 0.34 * v);
        light(old, air.lamp, k * (1.0 - d).max(0.0) * (1.0 - 0.75 * v))
    });
}

fn bricks(x: f32, y: f32, tone: Rgb) -> Rgb {
    let row = (y * 30.0).floor();
    let (u, v) = ((x * 12.0 + 0.5 * (row as i32).rem_euclid(2) as f32).rem_euclid(1.0), (y * 30.0).rem_euclid(1.0));
    scale(tone, if u < 0.07 || v < 0.13 { 0.62 } else { 0.86 + 0.24 * hash2(row as i32, (x * 12.0 + 0.5 * (row as i32).rem_euclid(2) as f32).floor() as i32) })
}

/// Loose shapes of an unreadable piece of graffiti in a box.
fn piece(p: &mut Paint, a: P, b: P, seed: i32) {
    let (w, h) = (b.0 - a.0, b.1 - a.1);
    let can = CANS[(seed.unsigned_abs() % 5) as usize];
    for (grow, pass) in [(0.10, 0), (0.0, 1)] {
        for i in 0..5 {
            let r = |k| hash2(seed * 17 + i, k);
            let c = (a.0 + w * (0.12 + 0.19 * i as f32), a.1 + h * (0.5 + 0.12 * (r(1) - 0.5)));
            let (hw, hh) = (w * 0.125 + grow * h * 0.6, h * 0.40 + grow * h);
            let q: Vec<P> = (0..7)
                .map(|k| {
                    let t = k as f32 / 7.0 * TAU + r(9);
                    let far = 0.80 + 0.42 * r(20 + k);
                    (c.0 + t.cos() * hw * far, c.1 + t.sin() * hh * far)
                })
                .collect();
            p.blob(&q, if pass == 0 { NIGHT } else { mix(can[0], can[1], r(4)) }, 0.96);
            if pass == 1 {
                p.line((q[4].0 * 0.8 + q[5].0 * 0.2, q[4].1 + h * 0.10), (q[5].0, q[5].1 + h * 0.10), 0.008, CREAM, 0.8);
            }
        }
    }
}

/// A quick tag: one line of the marker.
fn tag(p: &mut Paint, at: P, size: f32, c: Rgb, seed: i32) {
    let q: Vec<P> = (0..9).map(|i| (at.0 + size * (i as f32 * 0.16 - 0.6 + 0.10 * hash2(seed, i)), at.1 + size * (0.32 * (hash2(seed + 3, i) - 0.5) + 0.12 * if i % 2 == 0 { 1.0 } else { -1.0 }))).collect();
    let s = super::couple::smooth(&q);
    p.path(&s[..s.len().saturating_sub(s.len() / 9)], size * 0.05, c, 0.85);
}

/// A pair of sneakers tied together over a wire.
fn kicks(p: &mut Paint, at: P, size: f32, swing: f32, c: Rgb) {
    for s in [-1.0f32, 1.0] {
        let a = swing + s * 0.16;
        let end = (at.0 + a.sin() * size * 1.1, at.1 + a.cos() * size * (1.0 + 0.12 * s));
        p.line(at, end, size * 0.03, CREAM, 0.9);
        let shoe = [(-0.10, -0.22), (0.10, -0.24), (0.14, -0.04), (0.42, 0.06), (0.46, 0.20), (-0.12, 0.20)].map(|q: P| (end.0 + q.0 * size * s, end.1 + (q.1 + 0.2) * size));
        p.blob(&shoe, c, 1.0);
        p.line((end.0 - 0.12 * size * s, end.1 + 0.39 * size), (end.0 + 0.45 * size * s, end.1 + 0.39 * size), size * 0.08, CREAM, 1.0);
    }
}

fn can(p: &mut Paint, at: P, size: f32, c: Rgb) {
    p.slab((at.0 - size * 0.18, at.1 - size * 0.72), (at.0 + size * 0.18, at.1), size * 0.05, 1.0, |x, _| scale(c, 1.15 - 0.55 * ((x - at.0) / (size * 0.18)).abs()));
    p.slab((at.0 - size * 0.12, at.1 - size * 0.84), (at.0 + size * 0.12, at.1 - size * 0.70), size * 0.03, 1.0, |_, _| hex(0xC9CCD6));
    p.slab((at.0 - size * 0.06, at.1 - size * 0.96), (at.0 + size * 0.06, at.1 - size * 0.82), size * 0.02, 1.0, |_, _| c);
}

/// A boombox, `size` wide, standing at `at`.
fn boombox(p: &mut Paint, m: &Moment, at: P, size: f32) {
    let k = size / 0.84;
    let jump = 0.016 * m.g.kick;
    let to = |x: f32, y: f32| (at.0 + x * k, at.1 + (y - jump) * k);
    let (x0, x1, y0, y1) = (-0.42, 0.42, -0.475, 0.0);
    p.path(&[to(x0 + 0.10, y0 + 0.01), to(x0 + 0.13, y0 - 0.085), to(x1 - 0.13, y0 - 0.085), to(x1 - 0.10, y0 + 0.01)], 0.026 * k, hex(0x6E7078), 1.0);
    let (a, b) = (to(x0, y0), to(x1, y1));
    p.slab(a, b, 0.026 * k, 1.0, |_, y| mix(hex(0xC9CCD6), hex(0x5A5C68), (y - a.1) / (b.1 - a.1)));
    p.slab(to(x0 + 0.014, y0 + 0.020), to(x1 - 0.014, y1 - 0.018), 0.018 * k, 1.0, |_, _| hex(0x1B1B22));
    for i in 0..20 {
        let v = m.g.bars[i * 3];
        let x = x0 + 0.040 + i as f32 * 0.0385;
        for j in 0..5 {
            let on = v * 5.6 > j as f32 + 0.6;
            let c = [hex(0x7BE04A), hex(0x7BE04A), hex(0x7BE04A), SODIUM, hex(0xFF3B30)][j];
            let y = y0 + 0.098 - j as f32 * 0.015;
            p.bar(to(x, y), to(x + 0.029, y + 0.010), if on { c } else { scale(c, 0.18) }, 1.0);
        }
    }
    for (i, x) in [x0 + 0.165, x1 - 0.165].into_iter().enumerate() {
        speaker(p, to(x, y0 + 0.285), 0.146 * k, m.g.kick + 0.7 * m.g.wave[(i * 90 + 40) % 512], SODIUM);
    }
    p.slab(to(-0.098, y0 + 0.150), to(0.098, y0 + 0.285), 0.010 * k, 1.0, |_, _| hex(0x3A3B46));
    p.slab(to(-0.082, y0 + 0.166), to(0.082, y0 + 0.268), 0.008 * k, 1.0, |_, _| hex(0xE9E2D2));
    for s in [-1.0, 1.0] {
        let c = to(s * 0.040, y0 + 0.225);
        p.disc(c, 0.024 * k, hex(0x17171D), 1.0);
        for j in 0..3 {
            let (sn, co) = (j as f32 * TAU / 3.0 + m.g.way * 1.6).sin_cos();
            p.line(c, (c.0 + co * 0.017 * k, c.1 + sn * 0.017 * k), 0.006 * k, CREAM, 1.0);
        }
    }
    for i in 0..5 {
        let on = m.g.count as usize % 5 == i;
        let x = -0.085 + 0.036 * i as f32;
        p.slab(to(x, y0 + 0.320), to(x + 0.027, y0 + 0.352), 0.004 * k, 1.0, |_, _| if on { SODIUM } else { hex(0xA9ACB8) });
    }
}

/// A record on its deck, seen from above at a slant.
fn deck(p: &mut Paint, m: &Moment, at: P, k: f32, label: Rgb, rub: f32) {
    let to = |x: f32, y: f32| (at.0 + x * k, at.1 + y * k);
    p.poly_by(&[to(-0.30, -0.13), to(0.30, -0.13), to(0.36, 0.17), to(-0.36, 0.17)], 1.0, |_, y| mix(hex(0xB9BDC9), hex(0x6B6E7C), ((y - at.1) / (0.3 * k) + 0.45).clamp(0.0, 1.0)));
    p.poly(&[to(-0.36, 0.17), to(0.36, 0.17), to(0.355, 0.215), to(-0.355, 0.215)], hex(0x33343F), 1.0);
    let c = to(-0.05, 0.012);
    p.oval(c, (0.252 * k, 0.142 * k), 0.0, 1.0, |_, v| scale(hex(0x8E92A0), 1.0 - 0.3 * v));
    let spin = m.g.way * 1.4 + rub;
    p.oval((c.0, c.1 - 0.008 * k), (0.236 * k, 0.130 * k), 0.0, 1.0, |u, v| {
        let (d, a) = (u.hypot(v), v.atan2(u));
        if d < 0.10 { return CREAM; }
        if d < 0.34 { return if ((a - spin).rem_euclid(TAU)) < 0.9 { CREAM } else { label }; }
        let gleam = ((a * 2.0 + 0.8).cos()).max(0.0).powi(8);
        let groove = 0.055 + 0.03 * (d * 60.0).sin();
        mix([groove; 3], hex(0xB9C4E0), 0.35 * gleam)
    });
    for i in 0..18 {
        let a = i as f32 / 18.0 * TAU + spin;
        p.disc((c.0 + a.cos() * 0.245 * k, c.1 + a.sin() * 0.138 * k), 0.004 * k, hex(0x2A2A33), 1.0);
    }
    let arm = to(0.27, -0.09);
    let head = to(0.10 + 0.012 * (m.t * 0.6).sin(), 0.055);
    p.disc(arm, 0.030 * k, hex(0x4A4C58), 1.0);
    p.path(&[arm, to(0.25, 0.03), head], 0.012 * k, hex(0xE4E7F0), 1.0);
    p.limb(head, (head.0 - 0.02 * k, head.1 + 0.012 * k), 0.013 * k, 0.010 * k, hex(0x15151B), 1.0);
    p.slab(to(0.265, 0.06), to(0.305, 0.14), 0.004 * k, 1.0, |_, _| hex(0x2A2A33));
    p.bar(to(0.27, 0.095), to(0.30, 0.108), CREAM, 1.0);
    let red = to(-0.30, 0.13);
    p.disc(red, 0.010 * k, RED, 1.0);
    p.glow(red, 0.06 * k, RED, 0.5 + 0.5 * m.g.kick);
}

/// People watching, seen from behind or the side.
fn crowd(p: &mut Paint, m: &Moment, air: &Air, at: &[(f32, f32, f32)]) {
    for (i, (x, y, s)) in at.iter().enumerate() {
        let i = i as i32;
        let mut b = actor::rock(m.g.beat * 0.5 + 0.17 * i as f32, 1.1);
        if (m.g.count as i32 / 4 + i) % 3 == 0 {
            b.hands[(i % 2) as usize].1 = -0.98 - 0.05 * m.g.kick;
        }
        actor::draw(p, (*x, *y), *s, &b, &wear(m.seed + i * 3), &lit(air, if *x < 0.0 { 1.0 } else { -1.0 }, 0.42));
    }
}

fn lit(air: &Air, side: f32, veil: f32) -> Lit {
    Lit { edge: INK, rim: ((side, -0.6), air.lamp, 0.9), veil: (mix(air.dark, air.haze, 0.35), veil) }
}

// ---- the scenes, layer by layer

impl Cypher {
    fn sky(&self, p: &mut Paint, low: f32) {
        let a = self.air;
        p.wash(|x, y, _| {
            let cloud = noise2(x * 1.7 + 3.0, y * 3.0) * 0.10;
            mix(a.dark, a.haze, smoothstep(0.0, 0.85, y + cloud) * low)
        });
    }

    fn concrete(&self, p: &mut Paint, a: P, b: P, size: f32, dark: Rgb, bright: Rgb) {
        let (wall, h) = (&self.wall, self.wall.h as f32 / size);
        let level = (h / p.eye.len(1.0)).log2().max(0.0);
        p.patch(a, b, |x, y, _| {
            let v = wall.tile((x + 9.0) * h, (y + 3.0) * h, level);
            scale(mix(dark, bright, v), 0.45 + 0.75 * v)
        });
    }

    /// The street all outdoor scenes share, wet and dark.
    fn street(&self, p: &mut Paint, top: f32) {
        let a = self.air;
        let (l, r) = p.eye.span();
        p.patch((l, top), (r, top + 0.030), |x, _, _| scale(mix(hex(0x4A4852), a.haze, 0.3), if (x * 2.2).rem_euclid(1.0) < 0.012 { 0.5 } else { 1.0 }));
        p.patch((l, top + 0.030), (r, top + 0.046), |_, _, _| mix(hex(0x24222A), a.dark, 0.3));
        p.patch((l, top + 0.046), (r, 9.0), |x, y, _| {
            let d = (y - top - 0.046) * 6.0;
            scale(mix(hex(0x25232C), a.dark, d.min(1.0) * 0.8), 0.86 + 0.28 * noise2(x * 26.0, y * 90.0))
        });
    }

    fn wet(&self, p: &mut Paint, m: &Moment, line: f32) {
        let a = self.air;
        // The deep bass shakes the puddles.
        let swell = 0.25 + 0.9 * m.g.kick;
        p.mirror(line, m.t * 0.5, swell, |x, d, crest, c| {
            let rough = 0.55 + 0.45 * noise2(x * 9.0, d * 40.0);
            let c = mix(mix(hex(0x15131B), a.dark, 0.5), c, 0.62 * rough * (1.0 - 0.6 * d));
            light(c, a.lamp, crest * (0.04 + 0.10 * m.g.kick))
        });
    }

    fn fog(&self, p: &mut Paint, m: &Moment, base: f32) {
        let a = self.air;
        let k = 0.16 + a.fog;
        p.patch((-9.0, base - 0.55), (9.0, base + 0.2), |x, y, c| {
            let n = noise2(x * 1.6 - m.t * 0.06, y * 3.4 + m.t * 0.02) * 0.65 + noise2(x * 4.0 + m.t * 0.05, y * 7.0) * 0.35;
            let v = 1.0 - ((y - base) / 0.5).abs();
            mix(c, mix(a.haze, a.lamp, 0.25), (k * n * n * 1.9 * v).clamp(0.0, 0.7))
        });
    }

    /// Steam from a hole in the street.
    fn steam(&self, p: &mut Paint, m: &Moment, at: P, high: f32) {
        for i in 0..6 {
            let u = (m.t * 0.16 + i as f32 / 6.0).fract();
            let x = at.0 + 0.05 * (u * 5.0 + i as f32).sin() + 0.06 * u;
            p.puff((x, at.1 - u * high), 0.035 + 0.12 * u, mix(CREAM, self.air.haze, 0.45), 0.22 * (1.0 - u) * smoothstep(0.0, 0.15, u));
        }
    }

    fn platform(&self, layer: Layer, p: &mut Paint, m: &Moment) {
        let a = self.air;
        let (l, r) = p.eye.span();
        match layer {
            Layer::Sky => p.wash(|_, y, _| mix(hex(0x0B0A0F), hex(0x1C1922), y)),
            Layer::Base => {
                // Tiled wall with a coloured band, dark track, platform edge.
                p.patch((l, -9.0), (r, 0.60), |x, y, _| {
                    let (u, v) = ((x * 11.0 + 0.5 * (((y * 17.0).floor()) as i32).rem_euclid(2) as f32).rem_euclid(1.0), (y * 17.0).rem_euclid(1.0));
                    let glow = (1.0 - ((y - 0.06) / 0.9).abs()).max(0.0);
                    let c = if (0.40..0.47).contains(&y) { mix(COBALT, a.lamp, 0.35) } else { mix(hex(0xB9B2A2), a.haze, 0.35) };
                    scale(c, (0.20 + 0.42 * glow) * if u < 0.06 || v < 0.09 { 0.55 } else { 0.92 + 0.12 * hash2((x * 11.0) as i32, (y * 17.0) as i32) } * (1.0 + 0.15 * m.g.lamp))
                });
                p.patch((l, 0.60), (r, 0.80), |_, y, _| scale(hex(0x17151C), 1.0 - (y - 0.6) * 2.5));
                p.land(|_| 0.80, |x, y, d| {
                    if (0.018..0.045).contains(&d) { mix(GOLD, NIGHT, 0.15 + 0.2 * hash2((x * 60.0) as i32, 3)) } else { scale(mix(hex(0x5A5560), hex(0x2A2730), d * 4.0), 0.9 + 0.2 * noise2(x * 30.0, y * 60.0)) }
                });
            }
            Layer::Things => {
                // The train rolls in as the camera arrives, and its doors open.
                let come = 1.0 - ease_out((m.age * 0.55 + 0.75).clamp(0.0, 1.0));
                let x0 = 0.02 + come * 2.6;
                let (top, end) = (0.27, 0.765);
                let body = mix(hex(0xB4B8C4), a.lamp, 0.10);
                let hull: Vec<P> = vec![(x0 + 0.10, top), (9.0, top), (9.0, end), (x0, end), (x0 - 0.015, 0.60), (x0 + 0.03, 0.36)];
                p.poly_by(&hull, 1.0, |_, y| scale(body, (0.55 + 0.42 * (1.0 - ((y - top) / (end - top) - 0.25).abs() * 1.3)) * (0.95 + 0.05 * (y * 210.0).sin())));
                p.poly(&[(x0 + 0.075, 0.33), (x0 + 0.125, 0.33), (x0 + 0.125, 0.50), (x0 + 0.030, 0.50)], hex(0x14161F), 1.0);
                p.disc((x0 + 0.045, 0.645), 0.018, CREAM, 1.0);
                p.beam((x0 + 0.03, 0.645), (x0 - 0.55, 0.69), 0.004, 0.09, CREAM, 0.42);
                for k in 0..5 {
                    let x = x0 + 0.20 + k as f32 * 0.36;
                    let v = m.g.bars[(k * 9 + 3) % 60];
                    let glass = mix(hex(0x8A5F2A), hex(0xFFE7AE), 0.45 + 0.55 * v);
                    p.slab((x - 0.02, 0.345), (x + 0.075, 0.50), 0.015, 1.0, |_, y| scale(glass, 1.1 - (y - 0.33) * 1.3));
                    let open = 0.045 * smoothstep(0.2, 0.7, m.age);
                    let c = x + 0.18;
                    p.slab((c - 0.09, 0.355), (c + 0.09, end), 0.006, 1.0, |_, y| scale(hex(0xFFE2A0), 1.05 - (y - 0.35) * 1.2));
                    for s in [-1.0, 1.0] {
                        let mid = c + s * (0.045 + open);
                        p.slab((mid - 0.044, 0.355), (mid + 0.044, end), 0.004, 1.0, |i, j| if (i - mid).abs() < 0.026 && (0.39..0.55).contains(&j) { glass } else { scale(body, 0.52) });
                    }
                }
                piece(p, (x0 + 0.62, 0.53), (x0 + 1.02, 0.745), m.seed);
                p.bar((x0, end), (9.0, end + 0.02), INK, 1.0);
                p.slab((-0.985, 0.13), (-0.70, 0.205), 0.01, enter(m, 1.0).clamp(0.0, 1.0), |x, _| if x < -0.92 { a.lamp } else { hex(0x101018) });
                p.disc((-0.952, 0.167), 0.018, INK, 1.0);
                for i in 0..4 {
                    p.bar((-0.90 + 0.046 * i as f32, 0.160), (-0.87 + 0.046 * i as f32, 0.176), CREAM, 0.7);
                }
            }
            Layer::Far => {}
            Layer::Glaze => self.fog(p, m, 0.80),
        }
    }

    fn train(&self, layer: Layer, p: &mut Paint, m: &Moment) {
        let a = self.air;
        let (l, r) = p.eye.span();
        let rush = m.g.way * 1.2 + m.t * 1.8;
        match layer {
            Layer::Sky => p.wash(|x, y, _| {
                // Lamps of the tunnel fly by behind the glass.
                let u = (x * 0.55 + rush * 0.5).rem_euclid(1.0);
                let streak = smoothstep(0.55, 1.0, u) * (1.0 - ((y - 0.30) / 0.05).abs()).max(0.0);
                let pipe = (1.0 - ((y - 0.44) / 0.012).abs()).max(0.0) * 0.3;
                light(mix(hex(0x050509), a.dark, 0.6), a.lamp, streak * 0.9 + pipe * (0.4 + 0.6 * noise2(x * 2.0 + rush * 2.0, 1.0)))
            }),
            Layer::Base => {
                let panel = mix(hex(0xCFC6B2), a.lamp, 0.12);
                let shake = 0.003 * m.g.kick * (m.t * 40.0).sin();
                p.patch((l, -9.0), (r, 9.0), |x, y, old| {
                    let y = y + shake;
                    let u = (x + 0.66).rem_euclid(0.68) - 0.34;
                    if (0.19..0.53).contains(&y) && u.abs() < 0.31 {
                        // Glass, with the lights of the car in it.
                        return light(old, CREAM, 0.05 + 0.05 * (1.0 - ((u + y * 0.6 - 0.2) * 14.0).sin().abs()));
                    }
                    let shade = if y < 0.19 { 0.62 - (0.19 - y) * 1.6 } else if y < 0.62 { 0.55 } else if y < 0.80 { 0.42 } else { 0.20 };
                    let c = if (0.62..0.80).contains(&y) { mix(hex(0xE2701E), a.lamp, 0.2) } else if y >= 0.80 { hex(0x7A7684) } else { panel };
                    let frame = (0.175..0.545).contains(&y) && u.abs() < 0.325;
                    scale(c, shade.max(0.12) * if frame { 0.5 } else { 1.0 } * if (0.62..0.80).contains(&y) && (x * 5.0).rem_euclid(1.0) < 0.05 { 0.6 } else { 1.0 })
                });
                p.patch((l, 0.02), (r, 0.075), |_, y, c| light(c, CREAM, (1.0 - ((y - 0.047) / 0.028).abs()).max(0.0) * (0.75 + 0.35 * m.g.lamp)));
            }
            Layer::Things => {
                let sway = 0.10 * (m.t * 1.3).sin() + 0.12 * m.g.kick;
                for x in [0.16, 0.90] {
                    p.line((x, -0.5), (x, 0.88), 0.020, hex(0xC9CCD6), 1.0);
                    p.line((x - 0.004, -0.5), (x - 0.004, 0.88), 0.005, CREAM, 0.9);
                }
                for i in 0..4 {
                    let x = 0.30 + i as f32 * 0.15;
                    let end = (x + (sway * (1.0 + 0.1 * i as f32)).sin() * 0.09, 0.105 + 0.09);
                    p.line((x, 0.09), end, 0.012, hex(0x2A2A33), 1.0);
                    p.ring((end.0, end.1 + 0.026), 0.024, 0.009, CREAM, 1.0);
                }
                for (i, x) in [0.64, 0.80].into_iter().enumerate() {
                    let b = Body { hip: (0.0, -0.27), feet: [(-0.07, 0.0), (0.07, 0.0)], hands: [(-0.10, -0.32), (0.10, -0.32)], ..actor::rock(m.g.beat * 0.5 + 0.3 * i as f32, 0.6) };
                    actor::draw(p, (x, 0.885), 0.56, &b, &wear(m.seed + 4 + i as i32 * 5), &lit(&a, -1.0, 0.18));
                }
                piece(p, (-1.02, 0.64), (-0.66, 0.79), m.seed + 2);
            }
            Layer::Far => {}
            Layer::Glaze => {}
        }
    }

    fn tunnel(&self, layer: Layer, p: &mut Paint, m: &Moment) {
        let a = self.air;
        match layer {
            Layer::Sky => p.wash(|_, _, _| hex(0x060509)),
            Layer::Base => {
                // A brick vault that runs into the dark.
                let eye = (-0.10, 0.52);
                p.wash(|x, y, _| {
                    let (dx, dy) = ((x - eye.0) / 1.15, (y - eye.1) / if y < eye.1 { 0.62 } else { 0.40 });
                    let d = if y < eye.1 { dx.hypot(dy) } else { dx.abs().max(dy.abs()) }.max(0.02);
                    let deep = 0.42 / d;
                    let along = if y < eye.1 { dy.atan2(dx) * 1.6 } else { dy / d * 0.7 };
                    let ring = (deep * 1.5 + m.g.way * 0.02).rem_euclid(1.0);
                    let near = smoothstep(0.05, 0.9, d);
                    let c = if y > eye.1 && dy.abs() >= dx.abs() { scale(hex(0x4A4652), 0.7 + 0.3 * noise2(x * 20.0, y * 50.0)) } else { bricks(along * 1.4, deep * 0.9, mix(hex(0x8A5138), a.haze, 0.35)) };
                    let rib = smoothstep(0.90, 0.97, ring) * 0.35;
                    light(scale(c, (0.10 + 0.78 * near) * (1.0 - rib)), a.lamp, 0.42 * (1.0 - d * 2.2).max(0.0) * (0.8 + 0.4 * m.g.lamp))
                });
            }
            Layer::Things => {
                piece(p, (0.36, 0.22), (1.02, 0.60), m.seed + 1);
                tag(p, (0.52, 0.69), 0.20, CANS[(m.seed.unsigned_abs() % 5) as usize][1], m.seed);
                p.glow((0.0, 0.055), 0.20, a.lamp, 0.8 + 0.5 * m.g.lamp);
                p.slab((-0.05, 0.03), (0.05, 0.062), 0.01, 1.0, |_, _| CREAM);
                for k in 0..4 {
                    can(p, (0.40 + 0.085 * k as f32, 0.905), 0.085 * enter(m, k as f32 * 0.5).max(0.05), CANS[(k + m.seed.unsigned_abs() as usize) % 5][0]);
                }
                // A rat minds its own business.
                let u = (m.t * 0.09).fract();
                let x = -1.1 + 0.5 * u;
                p.limb((x, 0.853), (x + 0.028, 0.851), 0.012, 0.007, INK, 1.0);
                p.line((x - 0.01, 0.857), (x - 0.055, 0.846), 0.004, INK, 1.0);
            }
            Layer::Far => {}
            Layer::Glaze => {
                self.wet(p, m, 0.925);
                self.fog(p, m, 0.72);
            }
        }
    }

    fn circle(&self, layer: Layer, p: &mut Paint, m: &Moment) {
        let a = self.air;
        let (l, r) = p.eye.span();
        match layer {
            Layer::Sky => self.sky(p, 0.9),
            Layer::Far => blocks(p, m, &a, 0.80, 0.70, 0.31, hex(0x14121C), 0.7),
            Layer::Base => {
                let tone = mix(hex(0x7A4030), a.haze, 0.35);
                p.patch((l, 0.115), (r, 0.80), |x, y, _| {
                    let near = (1.0 - (x * 0.85).hypot((y - 0.55) * 1.1)).max(0.0);
                    scale(bricks(x, y, tone), 0.24 + 0.85 * near * near + 0.10 * m.g.lamp * near)
                });
                p.patch((l, 0.095), (r, 0.118), |_, _, _| mix(hex(0x4A4650), a.lamp, 0.25));
                self.street(p, 0.80);
                p.oval((0.0, 0.865), (0.62, 0.085), 0.0, 0.45, |u, v| scale(a.lamp, 0.55 * (1.0 - u.hypot(v)).max(0.0) + 0.12));
                self.steam(p, m, (-0.55, 0.88), 0.5);
            }
            Layer::Things => {
                p.poly_by(&[(-0.34, 0.845), (0.34, 0.845), (0.40, 0.905), (-0.40, 0.905)], 1.0, |x, _| scale(hex(0xA9814F), if (x * 3.0).rem_euclid(1.0) < 0.03 { 0.7 } else { 1.0 }));
                crowd(p, m, &a, &[(-0.96, 0.875, 0.55), (-0.76, 0.885, 0.51), (1.00, 0.88, 0.55)]);
                boombox(p, m, (0.63, 0.905), 0.30);
            }
            Layer::Glaze => self.fog(p, m, 0.84),
        }
    }

    fn rider(&self, layer: Layer, p: &mut Paint, m: &Moment) {
        let a = self.air;
        let l = p.eye.span().0;
        match layer {
            Layer::Sky => self.sky(p, 1.0),
            Layer::Far => blocks(p, m, &a, 0.80, 0.42, 0.20, hex(0x1E1526), 0.75),
            Layer::Base => {
                p.patch((l.max(-9.0), 0.16), (-0.47, 0.80), |x, y, _| scale(bricks(x, y, mix(hex(0x5E3230), a.haze, 0.35)), 0.55));
                self.street(p, 0.775);
                cone(p, m, &a, (0.62, 0.12), 0.80);
            }
            Layer::Things => {
                // The studio upstairs: its window leads into the booth.
                let w = (-0.74, 0.37);
                p.slab((w.0 - 0.130, w.1 - 0.100), (w.0 + 0.130, w.1 + 0.100), 0.004, 1.0, |_, _| INK);
                p.slab((w.0 - 0.115, w.1 - 0.085), (w.0 + 0.115, w.1 + 0.085), 0.0, 1.0, |x, y| scale(hex(0xFFC36A), 0.75 + 0.25 * m.g.bars[(((x - w.0 + 0.12) * 120.0) as usize).min(50)] - (y - w.1)));
                p.limb((w.0 + 0.03, w.1 + 0.05), (w.0 + 0.03, w.1 + 0.085), 0.030, 0.045, INK, 1.0);
                p.disc((w.0 + 0.03 + 0.006 * (m.g.beat * PI).sin(), w.1 - 0.005), 0.026, INK, 1.0);
                p.slab((w.0 - 0.045, w.1 - 0.150), (w.0 + 0.045, w.1 - 0.115), 0.006, 1.0, |_, _| scale(RED, 0.6 + 0.4 * m.g.lamp));
                p.glow((w.0, w.1 - 0.13), 0.10, RED, 0.5 + 0.4 * m.g.lamp);
                lamp(p, m, &a, (0.62, 0.12), 0.79);
                self.lowrider(p, m, &a);
            }
            Layer::Glaze => self.wet(p, m, 0.862),
        }
    }

    fn lowrider(&self, p: &mut Paint, m: &Moment, a: &Air) {
        // The car jumps with the bass: nose and tail in turn.
        let k = m.g.kick.powf(1.3);
        let (front, rear) = if m.g.count.is_multiple_of(2) { (k * 0.095, k * 0.020) } else { (k * 0.020, k * 0.080) };
        let base = 0.800;
        let at = |x: f32, y: f32| (x + 0.05, base + y - (rear + (front - rear) * (x / 0.86 + 0.5)));
        let n = (m.seed.unsigned_abs() % 3) as usize;
        let under = [COBALT, hex(0xE0249A), hex(0x12C2A0)][n];
        p.patch((-0.75, 0.765), (0.70, 0.925), |x, y, c| {
            let d = ((x - 0.05) / 0.55).powi(2) + ((y - 0.825) / 0.075).powi(2);
            light(c, under, (1.0 - d).max(0.0) * (0.5 + 0.6 * m.g.lamp))
        });
        let paint = [hex(0xB4142C), hex(0x4A24AC), hex(0x0E7C5C)][n];
        let many = |q: &[P]| q.iter().map(|q| at(q.0, q.1)).collect::<Vec<P>>();
        p.poly(&many(&[(-0.27, -0.115), (-0.17, -0.215), (0.02, -0.222), (0.12, -0.200), (0.20, -0.112)]), scale(paint, 0.55), 1.0);
        p.poly_by(&many(&[(-0.235, -0.120), (-0.155, -0.200), (0.01, -0.206), (0.10, -0.188), (0.165, -0.118)]), 1.0, |x, y| mix(hex(0x141826), a.lamp, 0.30 * ((x * 9.0 + y * 14.0).sin() * 0.5 + 0.5)));
        p.line(at(-0.055, -0.205), at(-0.055, -0.118), 0.014, scale(paint, 0.55), 1.0);
        p.disc(at(0.045, -0.155), 0.026, hex(0x140C12), 1.0);
        p.limb(at(0.02, -0.175), at(0.075, -0.170), 0.014, 0.007, CREAM, 1.0);
        let body = many(&[(-0.47, -0.105), (-0.28, -0.122), (0.20, -0.118), (0.40, -0.100), (0.455, -0.080), (0.460, -0.030), (0.43, -0.012), (-0.46, -0.012), (-0.485, -0.040)]);
        p.poly_by(&body, 1.0, |x, y| {
            let u = (x - 0.05) / 0.86 + 0.5;
            let v = (y - base + rear + (front - rear) * u + 0.122) / 0.11;
            let shine = (1.0 - ((v - 0.22) / 0.10).abs()).max(0.0);
            let flame = v > 0.42 && v < 0.62 + 0.10 * (x * 30.0).sin();
            let c = scale(paint, 1.25 - 0.85 * v);
            mix(if flame { mix(c, GOLD, 0.55) } else { c }, CREAM, 0.75 * shine)
        });
        p.line(at(-0.47, -0.022), at(0.45, -0.022), 0.010, hex(0xD9DCE8), 0.95);
        for (x, up) in [(-0.29, rear), (0.28, front)] {
            let c = (x + 0.05, base + 0.004 - up * 0.25);
            p.disc(at(x, -0.018), 0.074, INK, 1.0);
            p.disc(c, 0.060, hex(0x0A0A0E), 1.0);
            p.ring(c, 0.049, 0.010, CREAM, 0.95);
            for k in 0..8 {
                let (s, co) = (k as f32 * TAU / 8.0 + m.g.way * 0.9).sin_cos();
                p.line(c, (c.0 + co * 0.036, c.1 + s * 0.036), 0.007, GOLD, 0.95);
            }
        }
        let eye = at(0.452, -0.070);
        p.glow(eye, 0.14, CREAM, 0.8);
        p.disc(eye, 0.016, CREAM, 1.0);
        p.disc(at(-0.475, -0.075), 0.013, RED, 1.0);
        p.glow(at(-0.475, -0.075), 0.10, RED, 0.6 + 0.6 * m.g.snare);
    }

    fn shop(&self, layer: Layer, p: &mut Paint, m: &Moment) {
        let a = self.air;
        let (l, r) = p.eye.span();
        let (x0, x1, floor) = (0.18, 0.98, 0.80);
        match layer {
            Layer::Sky => self.sky(p, 0.8),
            Layer::Far => blocks(p, m, &a, 0.82, 0.62, 0.30, hex(0x12121C), 0.7),
            Layer::Base => {
                p.patch((x0 - 0.16, 0.04), (r, floor), |x, y, _| scale(bricks(x, y, mix(hex(0x6A3632), a.haze, 0.30)), 0.62));
                p.patch((l, 0.60), (x0 - 0.16, floor), |x, y, c| {
                    // A fence of planks beside the shop.
                    let u = (x * 14.0).rem_euclid(1.0);
                    if y < 0.615 && !(0.1..0.9).contains(&u) { c } else { scale(mix(hex(0x3A3038), a.haze, 0.25), if u < 0.08 { 0.4 } else { 0.55 + 0.2 * hash2((x * 14.0).floor() as i32, 2) }) }
                });
                self.street(p, floor);
            }
            Layer::Things => {
                // A sign that crackles with the hats: a crown, no words.
                let buzz = 0.70 + 0.30 * m.g.lamp - 0.35 * (m.g.hat > 0.5 && hash2(m.g.count as i32, 8) > 0.6) as i32 as f32;
                let neon = [hex(0xFF3A6A), hex(0x35C8FF), hex(0x9BFF4A)][(m.seed.unsigned_abs() % 3) as usize];
                let c = (0.58, 0.155);
                let crown: Vec<P> = [(-0.10, 0.045), (-0.12, -0.045), (-0.055, 0.000), (0.0, -0.065), (0.055, 0.000), (0.12, -0.045), (0.10, 0.045), (-0.10, 0.045)].map(|q| (q.0 + c.0, q.1 + c.1)).to_vec();
                p.glow(c, 0.24, neon, 0.55 * buzz);
                for q in crown.windows(2) {
                    p.beam(q[0], q[1], 0.009, 0.050, neon, 0.95 * buzz);
                }
                p.slab((x0 + 0.05, 0.335), (0.68, 0.70), 0.008, 1.0, |x, y| {
                    let shelf = ((y - 0.335) * 9.0).rem_euclid(1.0);
                    let (i, j) = ((x * 30.0).floor() as i32, (y * 9.0 - 3.0) as i32);
                    let tall = 0.25 + 0.45 * hash2(i, j + 60);
                    let c = hex(0xFFD68A);
                    let c = if shelf > 0.90 { scale(c, 0.35) } else if shelf > 0.90 - tall && (x * 30.0).rem_euclid(1.0) > 0.15 { scale(CANS[(hash2(i, j) * 4.0) as usize % 4][0], 0.85) } else { c };
                    scale(c, 0.80 + 0.25 * m.g.bars[((x - x0) * 60.0).clamp(0.0, 40.0) as usize])
                });
                p.slab((0.73, 0.345), (0.92, floor), 0.006, 1.0, |x, y| if (0.755..0.895).contains(&x) && y < 0.66 { mix(hex(0xFFC56A), CREAM, 0.3) } else { hex(0x2A3A34) });
                p.poly_by(&[(x0 + 0.02, 0.255), (x1 - 0.02, 0.255), (x1 + 0.03, 0.335), (x0 - 0.03, 0.335)], 1.0, |x, y| {
                    let c = if (x / 0.066).floor() as i64 % 2 == 0 { hex(0xE8E0CC) } else { hex(0x1E7A5A) };
                    scale(c, 1.0 - (y - 0.255) * 4.0)
                });
                // A crate of bottles and a cat that dislikes the rain.
                p.slab((0.20, 0.745), (0.32, 0.815), 0.004, 1.0, |x, _| scale(COBALT, if (x * 60.0).rem_euclid(1.0) < 0.2 { 0.4 } else { 0.75 }));
                let c = (0.80 + 0.01 * (m.t * 0.8).sin(), 0.835);
                p.limb(c, (c.0 + 0.035, c.1 - 0.005), 0.018, 0.021, INK, 1.0);
                p.disc((c.0 - 0.012, c.1 - 0.030), 0.014, INK, 1.0);
                p.line((c.0 + 0.05, c.1), (c.0 + 0.085, c.1 - 0.05 - 0.01 * (m.t * 2.0).sin()), 0.008, INK, 1.0);
            }
            Layer::Glaze => {
                self.wet(p, m, 0.885);
                let (t, thick) = (m.t, 0.20 + 0.5 * m.g.air);
                p.wash(|x, y, c| {
                    let u = x * 46.0 + y * 7.0;
                    let i = u.floor();
                    let v = (y * 1.3 - t * (1.5 + hash2(i as i32, 2)) + hash2(i as i32, 1) * 7.0).rem_euclid(1.0);
                    let on = hash2(i as i32, 5) < thick && v < 0.10 && (u - i - 0.5).abs() < 0.22;
                    if on { light(c, mix(hex(0xA9C4FF), a.lamp, 0.3), 0.30) } else { c }
                });
            }
        }
    }

    fn court(&self, layer: Layer, p: &mut Paint, m: &Moment) {
        let a = self.air;
        let (hx, hy) = (0.42, 0.36);
        match layer {
            Layer::Sky => self.sky(p, 0.9),
            Layer::Far => blocks(p, m, &a, 0.80, 0.50, 0.24, hex(0x14131F), 0.8),
            Layer::Base => {
                p.patch((-9.0, 0.26), (9.0, 0.76), |x, y, c| {
                    let (u, v) = (((x + y) * 24.0).rem_euclid(1.0), ((x - y) * 24.0).rem_euclid(1.0));
                    if u < 0.13 || v < 0.13 { mix(c, mix(hex(0x77758A), a.haze, 0.4), 0.30) } else { c }
                });
                p.land(|_| 0.76, |x, y, d| {
                    let c = mix(mix(hex(0x7A352C), a.haze, 0.25), hex(0x2B1A22), (d * 2.6).min(1.0));
                    let (u, v) = (x - hx + 0.05, d / 0.28);
                    let w = 0.24 + 0.20 * v;
                    let arc = ((u / (w * 2.1)).powi(2) + (v * 0.95).powi(2)).sqrt();
                    let paint = (u.abs() - w).abs() < 0.008 + 0.006 * v || (arc - 0.88).abs() < 0.028;
                    if paint { mix(c, CREAM, 0.6) } else { scale(c, 0.92 + 0.16 * noise2(x * 40.0, y * 70.0)) }
                });
                cone(p, m, &a, (-0.88, 0.10), 0.90);
            }
            Layer::Things => {
                lamp(p, m, &a, (-0.88, 0.10), 0.80);
                p.line((hx + 0.21, 0.84), (hx + 0.21, 0.20), 0.024, hex(0x0B0A10), 1.0);
                p.line((hx + 0.21, 0.22), (hx + 0.04, 0.24), 0.016, hex(0x0B0A10), 1.0);
                p.slab((hx - 0.17, 0.11), (hx + 0.17, 0.345), 0.012, 1.0, |i, j| {
                    let edge = (i - hx).abs() > 0.155 || !(0.125..0.33).contains(&j);
                    let square = ((i - hx).abs() - 0.060).abs() < 0.006 && (0.22..0.32).contains(&j) || (j - 0.22).abs() < 0.005 && (i - hx).abs() < 0.064;
                    if edge || square { hex(0xE0342F) } else { hex(0xD9D3C6) }
                });
                // The ball drops through every four beats.
                let u = (m.g.beat * 0.25).fract();
                let swish = smoothstep(0.42, 0.50, u) * (1.0 - smoothstep(0.55, 0.85, u));
                for i in 0..7 {
                    let s = -1.0 + i as f32 / 3.0;
                    let sway = 0.02 * swish * (m.t * 26.0 + i as f32).sin();
                    p.line((hx + s * 0.072, hy), (hx + s * 0.040 + sway, hy + 0.115 + 0.02 * swish), 0.005, CREAM, 0.9);
                    if i < 6 {
                        p.line((hx + s * 0.055 + sway * 0.5, hy + 0.06), (hx + (s + 0.33) * 0.055, hy + 0.075), 0.004, CREAM, 0.7);
                    }
                }
                let ball = if u < 0.45 {
                    let v = u / 0.45;
                    let from = (hx - 0.34, 0.42);
                    (from.0 + (hx - from.0) * v, from.1 + (hy - 0.02 - from.1) * v - 1.0 * v * (1.0 - v))
                } else {
                    let v = (u - 0.45) / 0.55;
                    (hx - 0.30 * v * v, hy + 0.47 * (v * 2.2).min(1.0) - 0.16 * ((v - 0.45).max(0.0) * PI * 1.8).sin().abs())
                };
                p.oval(ball, (0.042, 0.042), m.t * 5.0, 1.0, |u, v| {
                    let seam = u.abs() < 0.09 || v.abs() < 0.09 || (u.abs() - 0.62 + 0.3 * v * v).abs() < 0.08;
                    if seam { hex(0x2A1208) } else { scale(hex(0xF0782A), 1.05 - 0.35 * (u * 0.4 + v * 0.6)) }
                });
                p.line((hx - 0.074, hy), (hx + 0.074, hy), 0.013, hex(0xFF5A2A), 1.0);
                actor::draw(p, (0.86, 0.89), 0.56, &actor::rock(m.g.beat * 0.5, 0.9), &wear(m.seed + 2), &lit(&a, -1.0, 0.22));
            }
            Layer::Glaze => self.fog(p, m, 0.80),
        }
    }

    fn writer(&self, layer: Layer, p: &mut Paint, m: &Moment) {
        let a = self.air;
        let (l, r) = p.eye.span();
        match layer {
            Layer::Sky => self.sky(p, 0.8),
            Layer::Base => {
                self.concrete(p, (l, 0.055), (r, 0.80), 1.5, mix(hex(0x4A444E), a.haze, 0.25), mix(hex(0xD9B898), a.lamp, 0.22));
                p.patch((l, -9.0), (r, 0.80), |x, y, c| {
                    let near = (1.0 - (x + 0.1).hypot(y - 0.35) * 0.62).max(0.0);
                    if y < 0.055 { return c; }
                    let c = if y < 0.075 { scale(c, 1.3) } else { c };
                    scale(c, 0.34 + 0.80 * near + 0.16 * m.g.lamp * near)
                });
                self.street(p, 0.80);
            }
            Layer::Things => {
                piece(p, (0.66, 0.20), (1.30, 0.66), m.seed + 3);
                for k in 0..5 {
                    can(p, (0.12 + 0.09 * k as f32 + 0.02 * hash2(k, m.seed), 0.905), 0.10 * enter(m, k as f32 * 0.4).max(0.05), CANS[(k + m.seed).unsigned_abs() as usize % 5][0]);
                }
                p.slab((0.80, 0.70), (1.02, 0.86), 0.01, 1.0, |x, y| scale(hex(0x3E6AB0), if (x * 40.0).rem_euclid(1.0) < 0.1 || y < 0.715 { 0.5 } else { 0.8 }));
                let k = self.hero(WRITER, m).map(|h| (h.at.0 + h.body.hands[0].0 * h.size, h.at.1 + h.body.hands[0].1 * h.size));
                if let Some(h) = k {
                    can(p, (h.0 - 0.01, h.1 + 0.035), 0.07, CANS[(m.seed.unsigned_abs() % 5) as usize][0]);
                    p.puff((h.0 - 0.055, h.1 - 0.03), 0.045, CANS[(m.seed.unsigned_abs() % 5) as usize][1], 0.30 + 0.3 * m.g.hat);
                }
            }
            Layer::Far => {}
            Layer::Glaze => self.fog(p, m, 0.86),
        }
    }

    fn booth(&self, layer: Layer, p: &mut Paint, m: &Moment) {
        let a = self.air;
        match layer {
            Layer::Sky => p.wash(|_, _, _| hex(0x0A080C)),
            Layer::Base => p.wash(|x, y, _| {
                // Foam wedges, lit from the side.
                let (cu, cv) = ((x * 7.0).floor(), (y * 7.0).floor());
                let (u, v) = (x * 7.0 - cu, y * 7.0 - cv);
                let turned = (cu + cv) as i32 % 2 == 0;
                let w = if turned { u } else { v };
                let ridge = ((w * 4.0).fract() - 0.5).abs() * 2.0;
                let side = if turned { 1.0 } else { 0.72 };
                let near = (1.0 - (x - 0.35).hypot((y - 0.40) * 1.2) * 0.72).max(0.0);
                let edge = if u < 0.03 || v < 0.03 { 0.4 } else { 1.0 };
                scale(mix(hex(0x5A3A54), a.lamp, 0.30), (0.10 + 0.55 * near * (0.35 + 0.65 * ridge) + 0.10 * m.g.lamp * near) * side * edge)
            }),
            Layer::Things => {
                let sway = 0.004 * (m.g.beat * PI).sin();
                let x = 0.30 + sway;
                p.limb((x - 0.03, 0.80), (x - 0.02, 1.3), 0.020, 0.020, hex(0x24242C), 1.0);
                p.glow((x, 0.45), 0.42, a.lamp, 0.28 + 0.25 * m.g.lamp);
                p.sprite(&self.mic, (x, 0.50 - 0.004 * m.g.kick), 0.70, 0.0, 1.0, |v| {
                    let v = (v * 1.15).min(1.0);
                    gradient(&[hex(0x07060B), mix(hex(0x4A3A5E), a.haze, 0.4), mix(hex(0xE9C48A), a.lamp, 0.25), CREAM], v)
                });
                // The lamp that says the tape is rolling.
                let on = 0.6 + 0.4 * m.g.lamp;
                p.slab((-0.98, 0.075), (-0.80, 0.135), 0.012, 1.0, |_, _| scale(RED, on));
                for i in 0..3 {
                    p.bar((-0.955 + 0.047 * i as f32, 0.098), (-0.925 + 0.047 * i as f32, 0.112), CREAM, 0.9);
                }
                p.glow((-0.89, 0.105), 0.20, RED, 0.45 * on);
            }
            Layer::Far => {}
            Layer::Glaze => {
                let a = self.air;
                p.patch((-9.0, 0.60), (9.0, 1.0), |x, y, c| {
                    let n = noise2(x * 2.0 - m.t * 0.05, y * 3.0);
                    light(c, a.lamp, 0.10 * n * (y - 0.6) * 2.5)
                });
            }
        }
    }

    fn decks(&self, layer: Layer, p: &mut Paint, m: &Moment) {
        let a = self.air;
        match layer {
            Layer::Sky => p.wash(|_, y, _| mix(a.dark, a.haze, 0.25 + 0.3 * y)),
            Layer::Base => {
                // The wall behind is the sound itself.
                p.wash(|x, y, c| {
                    let i = ((x + 3.0) * 16.0).floor();
                    let u = (x + 3.0) * 16.0 - i;
                    let v = m.g.bars[((i - 48.0).abs() as usize * 2 + 1).min(60)];
                    let cell = (y * 30.0).fract();
                    let on = 0.62 - y < v * 0.62 && y < 0.62;
                    let wall = scale(mix(c, a.haze, 0.2), 0.9);
                    if u > 0.14 && u < 0.86 && cell > 0.22 && y < 0.62 { mix(wall, mix(a.haze, a.lamp, (0.62 - y) * 1.3), if on { 0.42 } else { 0.10 }) } else { wall }
                });
            }
            Layer::Things => {
                p.slab((-0.99, 0.585), (0.99, 1.5), 0.0, 1.0, |_, y| scale(hex(0x2A2530), 1.0 - (y - 0.58) * 0.9));
                p.line((-0.99, 0.587), (0.99, 0.587), 0.008, a.lamp, 0.7);
                let rub = if (m.g.beat / 8.0).fract() > 0.75 { (m.g.beat * TAU * 2.0).sin() * 0.7 } else { 0.0 };
                deck(p, m, (-0.41, 0.725), 0.96, [hex(0xE0342F), COBALT, hex(0x12A07A)][(m.seed.unsigned_abs() % 3) as usize], rub);
                deck(p, m, (0.51, 0.725), 0.96, GOLD, 0.0);
                p.slab((0.02 - 0.075, 0.60), (0.02 + 0.115, 0.905), 0.008, 1.0, |_, y| scale(hex(0x3A3B48), 1.2 - (y - 0.6)));
                for i in 0..3 {
                    for j in 0..3 {
                        p.disc((-0.018 + 0.058 * i as f32, 0.635 + 0.045 * j as f32), 0.013, if (i + j) % 2 == 0 { CREAM } else { a.lamp }, 0.95);
                    }
                    let y = 0.80 + 0.06 * (m.g.bars[(i * 14 + 2) as usize] - 0.3);
                    p.line((-0.018 + 0.058 * i as f32, 0.775), (-0.018 + 0.058 * i as f32, 0.880), 0.006, INK, 1.0);
                    p.slab((-0.036 + 0.058 * i as f32, y), (0.058 * i as f32, y + 0.020), 0.003, 1.0, |_, _| CREAM);
                }
                let pop = enter(m, 1.0).clamp(0.0, 1.1);
                p.sprite(&self.tape, (0.90, 0.535), 0.115 * pop.max(0.02), -0.12, 1.0, |v| mix(scale(CREAM, v), a.lamp, 0.15));
            }
            Layer::Far => {}
            Layer::Glaze => {
                for (x, k) in [(-0.7, 1.0), (0.7, -1.0)] {
                    let s = 0.35 * (m.g.beat * PI * 0.25 + k).sin();
                    p.beam((x, -0.1), (x + s, 1.1), 0.02, 0.16, a.lamp, 0.10 + 0.14 * m.g.lamp);
                }
            }
        }
    }

    fn stage(&self, layer: Layer, p: &mut Paint, m: &Moment) {
        let a = self.air;
        match layer {
            Layer::Sky => p.wash(|x, y, _| {
                let far = (1.0 - x.hypot((y - 0.55) * 1.6) * 0.8).max(0.0);
                mix(a.dark, a.haze, 0.25 + 0.75 * far * far)
            }),
            Layer::Base => {
                // Lights at the back of the hall shine at the stage.
                for i in 0..7 {
                    let x = -1.05 + 0.35 * i as f32;
                    let turn = 0.25 * (m.g.beat * PI * 0.25 + i as f32 * 0.9).sin();
                    let k = 0.16 + 0.24 * m.g.bars[(i * 8 + 2) as usize] + 0.10 * m.g.lamp;
                    p.patch((x - 0.9, -0.05), (x + 0.9, 0.80), |u, v, c| {
                        let d = (u - x - turn * (v + 0.05)).abs() / (0.012 + 0.10 * (v + 0.05));
                        light(c, if i % 2 == 0 { a.lamp } else { mix(a.lamp, CREAM, 0.6) }, k * (1.0 - d).max(0.0) * (1.0 - v * 0.95).max(0.0))
                    });
                    p.glow((x, 0.0), 0.10, CREAM, 0.7);
                }
                // The far part of the crowd, up to the balcony.
                p.land(|x| 0.655 + 0.012 * (x * 38.0).sin().abs(), |x, y, d| {
                    let head = noise2(x * 34.0, y * 26.0 - m.g.beat.floor() * 0.1);
                    scale(mix(a.dark, a.haze, 0.55 - d * 1.2), 0.5 + 0.7 * head)
                });
            }
            Layer::Things => {
                let jump = 0.020 * m.g.kick;
                for i in 0..26 {
                    let r = |k| hash2(i * 13 + 5, k);
                    let x = -1.55 + i as f32 * 0.124 + 0.03 * r(1);
                    let y = 0.845 + 0.03 * r(2) - jump * r(3);
                    let c = mix(INK, a.haze, 0.10 + 0.15 * r(4));
                    p.disc((x, y), 0.034, c, 1.0);
                    p.limb((x, y + 0.075), (x, 1.2), 0.060, 0.07, c, 1.0);
                    if r(5) > 0.45 {
                        let w = 0.02 * (m.g.beat * PI + r(6) * 2.0).sin();
                        let top = (x + 0.045 + w, y - 0.115 - 0.03 * r(7));
                        p.limb((x + 0.04, y + 0.06), top, 0.016, 0.012, c, 1.0);
                        p.disc(top, 0.017, c, 1.0);
                        if r(8) > 0.6 {
                            p.disc((top.0, top.1 - 0.012), 0.010, CREAM, 1.0);
                            p.glow(top, 0.05, CREAM, 0.6);
                        }
                    }
                }
                for s in [-1.0f32, 1.0] {
                    let x = 0.02 + s * 1.02;
                    p.slab((x - 0.15, 0.40), (x + 0.15, 1.1), 0.01, 1.0, |_, _| hex(0x121118));
                    for j in 0..3 {
                        speaker(p, (x, 0.50 + 0.21 * j as f32), 0.088, m.g.kick, SODIUM);
                    }
                }
            }
            Layer::Far => {}
            Layer::Glaze => {
                p.patch((-9.0, 0.45), (9.0, 1.2), |x, y, c| {
                    let n = noise2(x * 1.8 - m.t * 0.10, y * 4.0);
                    light(c, a.lamp, 0.16 * n * n * (0.6 + 0.8 * m.g.lamp))
                });
            }
        }
    }

    fn roof(&self, layer: Layer, p: &mut Paint, m: &Moment) {
        let a = self.air;
        match layer {
            Layer::Sky => {
                self.sky(p, 1.0);
                p.wash(|x, y, c| {
                    let (i, j) = ((x * 60.0).floor() as i32, (y * 60.0).floor() as i32);
                    if y < 0.5 && hash2(i, j) > 0.992 { light(c, CREAM, 0.5 * (0.5 - y) * 2.0) } else { c }
                });
            }
            Layer::Far => {
                blocks(p, m, &a, 0.92, 0.40, 0.17, hex(0x2C1E33), 0.55);
                blocks(p, m, &a, 0.95, 0.52, 0.27, hex(0x17121F), 0.95);
            }
            Layer::Base => {
                p.land(|_| 0.83, |_, _, d| mix(mix(hex(0x4A3B46), a.haze, 0.3), hex(0x100D15), (d * 9.0).min(1.0)));
                p.line((-9.0, 0.832), (9.0, 0.832), 0.007, a.lamp, 0.45);
            }
            Layer::Things => {
                let c = (0.10, 0.175);
                p.glow(c, 0.24, a.lamp, 0.30 + 0.20 * m.g.lamp);
                p.oval(c, (0.095, 0.095), 0.0, 1.0, |u, v| scale(mix(CREAM, a.lamp, 0.25 + 0.2 * v), 0.94 + 0.10 * noise2(u * 3.0 + 5.0, v * 3.0)));
                let x = 0.70;
                for d in [-0.085, 0.0, 0.085] {
                    p.line((x + d * 0.9, 0.50), (x + d * 1.25, 0.835), 0.013, INK, 1.0);
                }
                p.line((x - 0.095, 0.74), (x + 0.095, 0.61), 0.007, INK, 1.0);
                p.line((x + 0.095, 0.74), (x - 0.095, 0.61), 0.007, INK, 1.0);
                p.slab((x - 0.115, 0.27), (x + 0.115, 0.52), 0.008, 1.0, |i, _| mix(scale(hex(0x5A3A40), 0.45 + 0.5 * ((i - x) * 80.0).sin().abs()), a.lamp, 0.22 * (0.5 - (i - x) * 4.0).clamp(0.0, 1.0)));
                p.poly(&[(x - 0.135, 0.28), (x, 0.17), (x + 0.135, 0.28)], hex(0x0D0A12), 1.0);
                // Pigeons on the ledge; a strong beat sends them up.
                for i in 0..5 {
                    let r = |k| hash2(i * 7 + 1, k);
                    let up = (1.0 - (m.g.since_hit * 1.2).min(1.0)) * smoothstep(0.75, 0.95, m.g.kick) * 0.05;
                    let q = (0.28 + 0.055 * i as f32, 0.812 - up * r(3));
                    p.limb(q, (q.0 - 0.018, q.1 + 0.008), 0.013, 0.006, mix(hex(0x5A6070), INK, 0.4 * r(2)), 1.0);
                    p.disc((q.0 + 0.012, q.1 - 0.013 - 0.004 * (m.g.beat * TAU + r(1) * 3.0).sin()), 0.008, hex(0x3E4450), 1.0);
                }
            }
            Layer::Glaze => {
                // The helicopter searches the streets.
                let u = (m.t * 0.035).sin();
                let (from, to) = ((u * 1.3, -0.1), (u * 1.3 + 0.5 * (m.t * 0.21).sin(), 1.1));
                p.beam(from, to, 0.01, 0.10, CREAM, 0.16);
                self.fog(p, m, 0.92);
            }
        }
    }
}

/// Paint of a letter: dark at the foot, light at the head, with a gleam.
/// Letters light up from their colour to nearly white: bright on every wall.
fn fill(d: &Dot, can: [Rgb; 2]) -> Rgb {
    mix(can[1], can[0], smoothstep(0.15, 0.95, d.v))
}

/// Colours of the letters, all much lighter than the city at night.
const TYPE: [[Rgb; 2]; 6] = [
    [hex(0x4DB8FF), hex(0xD2F2FF)],
    [hex(0xFF9430), hex(0xFFE89C)],
    [hex(0xFF6A74), hex(0xFFD0B4)],
    [hex(0x35E0A8), hex(0xE4FFA8)],
    [hex(0xC398FF), hex(0xFFC6F0)],
    [hex(0xFFEFD2), hex(0xFFFFFF)],
];

fn can_of(s: &Set) -> [Rgb; 2] {
    TYPE[(s.seed.unsigned_abs() % 6) as usize]
}

impl Film for Cypher {
    fn look(&self) -> Look {
        Look {
            face: || face(include_bytes!("../../assets/fonts/BowlbyOne-Regular.ttf")),
            tempo: Tempo { range: (60.0, 120.0), steps: &[(75.0, 8.0), (95.0, 4.0), (f32::MAX, 2.0)], free: false, calm: false },
            size: 0.165,
            gap: 0.050,
            even: false,
            flow: 3.6,
            leave: 0.70,
            tilt: 0.11,
            whip: true,
            night: NIGHT,
            ink: GOLD,
            soft: hex(0xD9CFC2),
            upper: true,
            ready: "Drop a beat",
            paused: "Hold up",
        }
    }

    fn song(&mut self, seed: i32) {
        self.seed = seed;
    }

    fn hear(&mut self, g: &Groove, dt: f32) {
        // Slow half-time drums: trap or drill. Head-nodding tempos: boom bap.
        let cold = 1 + (self.seed % 2) as usize;
        let want = match g.step {
            0 => cold,
            1 => 0,
            _ => (self.seed % 3) as usize,
        };
        for (i, v) in self.mood.iter_mut().enumerate() {
            *v += ((i == want) as i32 as f32 - *v) * (1.0 - (-dt * 0.5).exp());
        }
        let sum = |f: fn(&Air) -> Rgb| std::array::from_fn(|i| AIRS.iter().zip(&self.mood).map(|(a, k)| f(a)[i] * k).sum());
        self.air = Air { lamp: sum(|a| a.lamp), haze: sum(|a| a.haze), dark: sum(|a| a.dark), fog: AIRS.iter().zip(&self.mood).map(|(a, k)| a.fog * k).sum() };
    }

    fn spots(&self) -> &'static [Spot] {
        &CITY
    }

    fn paint(&self, scene: usize, layer: Layer, p: &mut Paint, m: &Moment) {
        match scene {
            PLATFORM => self.platform(layer, p, m),
            CAR => self.train(layer, p, m),
            TUNNEL => self.tunnel(layer, p, m),
            CIRCLE => self.circle(layer, p, m),
            RIDER => self.rider(layer, p, m),
            SHOP => self.shop(layer, p, m),
            COURT => self.court(layer, p, m),
            WRITER => self.writer(layer, p, m),
            BOOTH => self.booth(layer, p, m),
            DECKS => self.decks(layer, p, m),
            STAGE => self.stage(layer, p, m),
            _ => self.roof(layer, p, m),
        }
    }

    fn hero(&self, scene: usize, m: &Moment) -> Option<Hero> {
        let beat = m.g.beat;
        let (at, size, body) = match scene {
            PLATFORM => ((-0.12, 0.895), 0.58, actor::rock(beat * 0.5, 1.1)),
            CAR => ((0.36, 0.925), 0.72, Body { hands: [(-0.255, -0.80), (0.16, -0.50)], ..actor::rock(beat * 0.5, 0.8) }),
            TUNNEL => ((0.18, 0.905), 0.60, actor::rap(beat * 0.5, 1.0)),
            CIRCLE => ((0.0, 0.882), 0.60, actor::breaker(beat)),
            RIDER => ((0.76, 0.875), 0.56, actor::rap(beat * 0.5, 1.0)),
            SHOP => ((0.02, 0.89), 0.54, actor::rock(beat * 0.5, 0.9)),
            COURT => {
                // Up for the shot as the ball leaves the hand.
                let u = (beat * 0.25).fract();
                let up = smoothstep(0.86, 0.99, u) + (1.0 - smoothstep(0.03, 0.18, u)) * (u < 0.5) as i32 as f32;
                let b = actor::rock(beat * 0.5, 0.8);
                let high = Body { hands: [(-0.02, -1.02), (0.12, -1.04)], look: 0.8, ..actor::standing() };
                ((0.05, 0.89 - 0.05 * up), 0.56, actor::blend(&b, &high, up))
            }
            WRITER => ((0.42, 0.89), 0.62, actor::spray(beat * 0.5, (-0.27, -0.70 + 0.09 * (beat * PI * 0.5).sin()))),
            BOOTH => ((0.70, 1.19), 1.02, Body { hands: [(-0.115, -0.93), (0.20, -0.62 - 0.08 * (beat * PI).sin())], look: -0.9, ..actor::rock(beat * 0.5, 0.9) }),
            DECKS => ((0.04, 1.08), 0.86, actor::decks(beat * 0.5, 0.28, -0.505)),
            STAGE => ((0.05, 1.02), 0.74, actor::rap(beat * 0.5, 1.5)),
            _ => ((-0.24, 0.90), 0.62, actor::rap(beat * 0.5, 0.9)),
        };
        Some(Hero { at, size, body, prop: 0 })
    }

    fn cast(&self, p: &mut Paint, h: &Hero, _m: &Moment) {
        let n = self.seed;
        let w = Wear {
            hat: [Hat::Cap, Hat::Beanie][(n % 2) as usize],
            top: [hex(0xD8232F), hex(0xF0E7D4), hex(0xE9A21E), hex(0x2B56E8)][(n / 2 % 4) as usize],
            hair: [hex(0x14141C), hex(0xF0E7D4), hex(0xD8232F)][(n / 3 % 3) as usize],
            ..wear(n)
        };
        actor::draw(p, h.at, h.size, &h.body, &w, &lit(&self.air, 1.0, 0.10));
        mic(p, h);
        // A chain with a medallion, swinging with the shoulders.
        let to = |q: P| (h.at.0 + q.0 * h.size, h.at.1 + q.1 * h.size);
        let up = |d: P| to(super::couple::add(h.body.hip, super::couple::turn(d, h.body.lean)));
        let end = up((0.020 * h.body.sway, -0.165));
        for s in [-1.0, 1.0] {
            p.line(up((s * 0.040, -0.290)), end, 0.011 * h.size, GOLD, 1.0);
        }
        p.disc(end, 0.021 * h.size, GOLD, 1.0);
        p.disc((end.0 - 0.005 * h.size, end.1 - 0.006 * h.size), 0.008 * h.size, CREAM, 1.0);
    }

    fn camera(&self, e: &mut Eye, m: &Moment) {
        // The whole street nods along.
        e.pan.0 += 0.007 * (m.g.beat * PI).sin();
        e.pan.1 += 0.004 * (m.g.beat * TAU).cos();
        e.zoom *= 1.0 + 0.018 * m.g.kick;
    }

    fn seam(&self, p: &mut Paint, at: f32, upright: bool, seed: i32, _m: &Moment) {
        let (w, h) = p.size();
        let a = self.air;
        let edge = mix(a.lamp, CREAM, 0.2);
        if upright {
            let half = h * 0.10;
            p.map_rect((at - half, 0.0), (at + half, h), |x, y, _| {
                let u = (x - at) / half;
                let c = scale(bricks((x - at) / h, y / h, mix(hex(0x5A3A38), a.dark, 0.35)), 0.55 - 0.30 * u.abs());
                mix(c, edge, 0.55 * smoothstep(0.90, 1.0, u.abs()))
            });
            p.eye = Eye { w, h, zoom: 1.0, pan: (0.0, 0.0), at: at / w.max(1.0), mirror: false };
            tag(p, (0.0, 0.42), 0.16, CANS[(seed.unsigned_abs() % 5) as usize][1], seed);
            for i in 0..3 {
                let y = 0.56 + 0.10 * i as f32;
                let x = 0.05 * (hash2(seed, i) - 0.5);
                p.slab((x - 0.045, y), (x + 0.045, y + 0.075), 0.004, 0.9, |_, v| if v < y + 0.03 { CANS[((seed + i).unsigned_abs() % 5) as usize][0] } else { hex(0xD9D3C6) });
            }
            return;
        }
        // Asphalt, earth, pipes and brick between street and subway.
        let half = h * 0.14;
        p.map_rect((0.0, at - half), (w, at + half), |x, y, _| {
            let v = (y - at) / half;
            let (x, r) = (x / h, noise2(x / h * 30.0, y / h * 40.0));
            if v < -0.72 { scale(mix(hex(0x3A3842), edge, 0.55 * smoothstep(-0.90, -1.0, v)), 0.8 + 0.3 * r) }
            else if (-0.30..-0.02).contains(&v) { scale(hex(0x8A5A3A), (1.0 - ((v + 0.16) / 0.16).abs() * 0.7) * if (x * 1.4).rem_euclid(1.0) < 0.05 { 1.4 } else { 1.0 }) }
            else if (0.12..0.24).contains(&v) { scale(hex(0x4E7A78), 1.0 - ((v - 0.18) / 0.07).abs() * 0.7) }
            else if v > 0.55 { mix(bricks(x, y / h, scale(hex(0x7A5040), 0.7)), edge, 0.5 * smoothstep(0.93, 1.0, v)) }
            else { scale(hex(0x2A1F1E), 0.7 + 0.6 * r) }
        });
    }

    fn passer(&self, p: &mut Paint, x: f32, seed: i32, m: &Moment) {
        let (w, h) = p.size();
        p.eye = Eye { w, h, zoom: 1.0, pan: (0.0, 0.0), at: x / w.max(1.0), mirror: seed % 2 == 0 };
        match seed.unsigned_abs() % 4 {
            0 => {
                p.line((0.0, -0.1), (0.0, 1.1), 0.050, INK, 1.0);
                p.line((-0.7, 0.09), (0.7, 0.05), 0.010, INK, 1.0);
                kicks(p, (0.28, 0.065), 0.20, 0.35, CANS[(seed.unsigned_abs() / 4 % 5) as usize][0]);
            }
            1 => p.sprite(&self.tape, (0.0, 0.44), 0.52, 0.35 + m.t * 0.6, 1.0, |v| mix(scale(CREAM, v), self.air.lamp, 0.2)),
            2 => {
                for i in 0..7 {
                    let r = |k| hash2(seed + i * 5, k);
                    let c = (-0.35 + 0.7 * r(1), 0.12 + 0.6 * r(2));
                    let flap = (m.t * 16.0 + r(3) * 6.0).sin() * 0.07;
                    for s in [-1.0, 1.0] {
                        p.limb(c, (c.0 + s * 0.085, c.1 - 0.02 - flap), 0.022, 0.006, mix(hex(0x3E4450), CREAM, 0.3 * r(4)), 1.0);
                    }
                    p.limb((c.0 - 0.03, c.1 + 0.005), (c.0 + 0.045, c.1), 0.018, 0.013, hex(0x3E4450), 1.0);
                }
            }
            _ => can(p, (0.0, 0.92), 0.95, CANS[(seed.unsigned_abs() / 4 % 5) as usize][0]),
        }
    }

    /// Paint runs on from under the words, behind the figure and round it.
    fn tie(&self, p: &mut Paint, s: &Set, to: P, _m: &Moment) {
        let (cap, can) = (s.l.cap * s.put.k, can_of(s));
        let mut old = None;
        for (i, (q, u)) in thread(s, to).into_iter().enumerate() {
            let q = (q.0, q.1 + cap * 0.03 * (u * 19.0 + s.seed as f32).sin());
            let r = cap * (0.035 + 0.050 * (u * PI).sin());
            p.limb_px(old.unwrap_or(q), q, r, r, can[0], 0.62);
            if hash2(i as i32, s.seed) > 0.62 {
                let d = (q.0 + cap * 0.3 * (hash2(i as i32, 3) - 0.5), q.1 + cap * 0.35 * (hash2(i as i32, 4) - 0.4));
                p.limb_px(d, d, cap * 0.04, cap * 0.04, can[1], 0.6);
            }
            old = Some(q);
        }
    }

    fn write(&self, p: &mut Paint, s: &Set, m: &Moment) {
        let can = can_of(s);
        let cap = s.l.cap * s.put.k;
        let deep = (cap * 0.05).max(1.0).round();
        let bounce = |i: usize| {
            let turn = if (i as u32 + m.g.count).is_multiple_of(2) { 1.0 } else { 0.3 };
            Put { ky: 1.0 + if s.l.joined { 0.0 } else { 0.07 * m.g.kick * turn }, about: (0.0, s.l.parts[i].base), ..s.put }.by(0.0, -(cap * 0.05 * m.g.kick * turn))
        };
        let puts: Vec<Put> = (0..s.l.parts.len()).map(bounce).collect();
        let edge = ground(p, s, &puts, NIGHT, mix(NIGHT, CREAM, 0.50));
        // Large ones have a side and a light rim as well; small ones stay plain.
        let rich = smoothstep(22.0, 30.0, cap) * if s.l.joined { 0.0 } else { 1.0 };
        if rich > 0.0 {
            for (q, put) in s.l.parts.iter().zip(&puts) {
                q.draw(p, put.by(2.0 * deep, 2.0 * deep), s.pos, |d, old| mix(old, scale(can[0], 0.38), d.ink(edge) * smoothstep(0.0, 0.10, d.since) * rich * s.alpha));
            }
            for (q, put) in s.l.parts.iter().zip(&puts) {
                q.draw(p, *put, s.pos, |d, old| mix(old, CREAM, d.ink(edge + cap * 0.045) * smoothstep(0.0, 0.10, d.since) * rich * s.alpha));
            }
            for (q, put) in s.l.parts.iter().zip(&puts) {
                q.draw(p, *put, s.pos, |d, old| mix(old, NIGHT, d.ink(edge) * smoothstep(-0.02, 0.06, s.age) * s.alpha));
            }
        }
        for (i, (q, put)) in s.l.parts.iter().zip(&puts).enumerate() {
            q.draw(p, *put, s.pos, |d, old| {
                let old = if rich > 0.0 { mix(old, mix(NIGHT, CREAM, 0.50), d.ink(0.0) * s.alpha) } else { old };
                let u = d.since / 0.12 + 0.3;
                if u <= 0.0 {
                    return old;
                }
                let grain = hash2((d.x / 1.5) as i32 + i as i32 * 91, (d.y / 1.5) as i32 + s.seed);
                let body = if u > grain * 1.1 { d.ink(0.0) } else { 0.0 };
                // The can sprays past the edge while it is at work.
                let mist = (1.0 - smoothstep(0.7, 2.4, u)) * (1.0 - d.sd.max(0.0) / (cap * 0.22)).max(0.0) * (grain > 0.6) as i32 as f32;
                let old = mix(old, can[1], 0.55 * mist * s.alpha);
                mix(old, clearer(s, fill(d, can)), body * s.alpha)
            });
        }
        // Paint runs from the last row.
        let Some(last) = s.l.rows.len().checked_sub(1) else { return };
        for (i, q) in s.l.parts.iter().enumerate().filter(|(_, q)| q.row == last) {
            let r = |k| hash2(i as i32 * 7 + s.seed, k);
            let run = (s.pos - q.start) as f32 - 0.35 - 0.6 * r(2);
            if r(1) < 0.5 || run <= 0.0 {
                continue;
            }
            let (a, b) = q.ends();
            let (x, y) = s.put.out((a.0 + (b.0 - a.0) * (0.25 + 0.5 * r(3)), q.base - s.l.cap * 0.06));
            let len = cap * (0.18 + 0.40 * r(4)) * (1.0 - (-run * 0.8).exp());
            let w = (cap * 0.028).max(0.8);
            p.limb_px((x, y), (x, y + len), w, w * 0.8, can[0], s.alpha);
            p.limb_px((x, y + len), (x, y + len), w * 1.4, w * 1.4, can[0], s.alpha);
        }
    }

    fn leave(&self, p: &mut Paint, s: &Set, u: f32, _m: &Moment) {
        let can = can_of(s);
        let (cap, k) = (s.l.cap, s.put.k);
        let fade = 1.0 - smoothstep(0.62, 1.0, u);
        let n = s.l.rows.len() as f32;
        for (i, r) in s.l.rows.iter().enumerate() {
            // One roller per row, one after the other.
            let go = ease_out(((u / 0.55) * (1.0 + 0.25 * (n - 1.0)) - 0.25 * i as f32).clamp(0.0, 1.0));
            let pad = cap * 0.22;
            let (x0, x1) = (r[0] - pad, r[1] + pad);
            let front = x0 + (x1 - x0) * go;
            if go < 1.0 {
                for q in s.l.parts.iter().filter(|q| q.row == i && q.start <= s.pos) {
                    q.draw(p, s.put, s.pos, |d, old| {
                        if d.x < front {
                            return old;
                        }
                        let old = mix(old, NIGHT, d.ink(cap * 0.085 * k) * s.alpha);
                        mix(old, fill(d, can), d.ink(0.0) * s.alpha)
                    });
                }
            }
            let (y0, y1) = (r[2] - pad * 0.8, r[3] + pad * 0.8);
            let q = [(x0, y0), (front, y0), (x0, y1), (front, y1)].map(|c| s.put.out(c));
            let low = q.iter().fold((f32::MAX, f32::MAX), |a, b| (a.0.min(b.0), a.1.min(b.1)));
            let high = q.iter().fold((f32::MIN, f32::MIN), |a, b| (a.0.max(b.0), a.1.max(b.1)));
            p.map_rect(low, high, |x, y, old| {
                let (x, y) = s.put.back(x, y);
                if x < x0 || x > front {
                    return old;
                }
                let streak = noise2(x * 0.02 + i as f32 * 9.0, y * 0.8);
                let ragged = (y - y0).min(y1 - y) + streak * 5.0 - 2.0;
                let thin = smoothstep(0.15, 0.55, streak + (1.0 - (x - x0) / (x1 - x0).max(1.0)) * 0.5);
                mix(old, scale(BUFF, 0.62 + 0.30 * streak), ragged.clamp(0.0, 1.0) * (0.55 + 0.45 * thin) * fade * s.alpha)
            });
            if go > 0.0 && go < 1.0 {
                let r = (cap * 0.10).max(2.0);
                p.limb_px(s.put.out((front, y0 + r)), s.put.out((front, y1 - r)), r * k, r * k, hex(0xC9C7C2), s.alpha);
                p.limb_px(s.put.out((front, (y0 + y1) * 0.5)), s.put.out((front + cap * 0.8, y1 + cap * 0.7)), 1.0, 1.0, hex(0x3A3A42), s.alpha);
            }
        }
    }

    /// A gold chain with a medallion.
    fn bar(&self, p: &mut Paint, a: P, b: P, u: f32, m: &Moment) {
        let x = a.0 + (b.0 - a.0) * u;
        p.limb_px(a, b, 0.5, 0.5, hex(0x5A5058), 0.8);
        p.map_rect((a.0, a.1 - 2.0), (x, a.1 + 2.0), |i, j, old| {
            let v = ((i - a.0) / 4.0).fract();
            let link = (v - 0.5).hypot((j - a.1) / 3.4);
            let shine = 0.5 + 0.5 * ((i - a.0) * 0.05 - m.t * 3.0).sin();
            mix(old, gradient(&[hex(0x8A5A10), GOLD, CREAM], shine * 0.8 + 0.1), smoothstep(0.62, 0.48, link))
        });
        let r = 3.4 + 1.2 * m.g.kick;
        p.glow_px(x, a.1, 12.0, GOLD, 0.6);
        p.limb_px((x, a.1), (x, a.1), r, r, GOLD, 1.0);
        p.limb_px((x - 0.8, a.1 - 0.8), (x - 0.8, a.1 - 0.8), r * 0.35, r * 0.35, CREAM, 1.0);
    }
}

#[cfg(test)]
mod tests {
    use super::{super::film::rules, Cypher};

    rules!("cypher", Cypher::new);
}
