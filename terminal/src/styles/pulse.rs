//! Style 9, "Pulse": techno, house, phonk and drum and bass. One night of a rave,
//! from the queue at the door to the sunrise. Black rooms and two lasers; the
//! lyrics are sliced type that locks together on the beat.

use super::{
    actor::{self, Body, Hat, Lit, Wear},
    couple::{Eye, P, turn},
    film::{Door, Film, Hero, Layer, Look, Moment, Set, Spot, clearer, ground},
    groove::{Groove, Tempo},
    lettering::{Part, Put},
    paint::{Paint, light},
    props::{around, cone, enter, face, heads, pick, shadow, shot, stars, thread, town},
};
use crate::renderer::{Rgb, gradient, hash2, hex, mix, noise2, scale, smoothstep};
use std::f32::consts::{PI, TAU};

const VOID: Rgb = hex(0x03040B);
const WHITE: Rgb = hex(0xF6F8FF);
const STEEL: Rgb = hex(0x4A5068);
const DARK: Rgb = hex(0x11131E);
const PAIRS: [[Rgb; 2]; 5] = [
    [hex(0x7A3CFF), hex(0x7CFF4F)],
    [hex(0x00C8FF), hex(0xFF2E88)],
    [hex(0x2F6BFF), hex(0xFF7A1A)],
    [hex(0x00F0B0), hex(0xB03CFF)],
    [hex(0xFF3A9A), hex(0xFFD23A)],
];
/// Slow songs in this range are phonk, which is red.
const PHONK: [Rgb; 2] = [hex(0xFF1522), hex(0xFF7A4A)];
/// Slices to the height of a capital.
const CUTS: f32 = 6.0;

const QUEUE: usize = 0;
const CROWD: usize = 1;
const PORTAL: usize = 2;
const ARMS: usize = 3;
const HIGHWAY: usize = 4;
const SERVERS: usize = 5;
const WALL: usize = 6;
const SPHERE: usize = 7;
const MONOLITH: usize = 8;
const TERRAIN: usize = 9;
const TILES: usize = 10;

/// The map: the street, the building with its cellar, and what lies beyond.
const NIGHT: [Spot; 12] = [
    Spot { name: "queue", at: (0, 1), shots: &[shot(0.0, 0.50, 1.0), shot(-0.06, 0.54, 1.12), shot(0.10, 0.46, 1.06)], doors: &[Door { to: CROWD, at: (0.50, 0.735), size: (0.095, 0.140), round: false }] },
    Spot { name: "crowd", at: (1, 1), shots: &[shot(0.0, 0.50, 1.0), shot(0.10, 0.46, 1.14), shot(-0.10, 0.54, 1.06)], doors: &[] },
    Spot { name: "portal", at: (2, 2), shots: &[shot(0.0, 0.50, 1.0), shot(0.10, 0.50, 1.12), shot(-0.10, 0.48, 1.06)], doors: &[Door { to: HIGHWAY, at: (0.42, 0.440), size: (0.300, 0.300), round: true }] },
    Spot { name: "arms", at: (1, 2), shots: &[shot(0.0, 0.50, 1.0), shot(0.10, 0.50, 1.12), shot(-0.10, 0.48, 1.06)], doors: &[] },
    Spot { name: "highway", at: (4, 1), shots: &[shot(0.0, 0.50, 1.0), shot(0.10, 0.56, 1.14), shot(-0.08, 0.48, 1.05)], doors: &[] },
    Spot { name: "servers", at: (0, 2), shots: &[shot(0.0, 0.50, 1.0), shot(0.10, 0.50, 1.12), shot(-0.10, 0.48, 1.06)], doors: &[] },
    Spot { name: "wall", at: (2, 1), shots: &[shot(0.0, 0.50, 1.0), shot(0.12, 0.52, 1.14), shot(-0.10, 0.48, 1.05)], doors: &[] },
    Spot { name: "sphere", at: (2, 0), shots: &[shot(0.0, 0.50, 1.0), shot(0.12, 0.48, 1.12), shot(-0.10, 0.52, 1.05)], doors: &[] },
    Spot { name: "monolith", at: (3, 1), shots: &[shot(0.0, 0.50, 1.0), shot(0.10, 0.54, 1.14), shot(-0.10, 0.48, 1.05)], doors: &[Door { to: SPHERE, at: (0.50, 0.690), size: (0.125, 0.125), round: true }] },
    Spot { name: "terrain", at: (3, 0), shots: &[shot(0.0, 0.50, 1.0), shot(0.10, 0.54, 1.12), shot(-0.10, 0.46, 1.05)], doors: &[] },
    Spot { name: "tiles", at: (3, 2), shots: &[shot(0.0, 0.50, 1.0), shot(0.0, 0.54, 1.14), shot(0.10, 0.48, 1.05)], doors: &[] },
    Spot { name: "sunrise", at: (1, 0), shots: &[shot(0.0, 0.50, 1.0), shot(0.10, 0.52, 1.12), shot(-0.10, 0.46, 1.05)], doors: &[] },
];

const DECKS: usize = 1;

pub struct Pulse {
    seed: i32,
    c: [Rgb; 2],
}

/// 0 while the drums play, towards 1 while they are held back.
fn tight(m: &Moment) -> f32 {
    smoothstep(0.9, 4.5, m.g.since_hit) * smoothstep(0.05, 0.25, m.g.swell + m.g.warm)
}

fn fog(p: &mut Paint, m: &Moment, c: Rgb, at: P, k: f32) {
    p.wash(|x, y, old| {
        let d = (x - at.0).hypot((y - at.1) * 1.3);
        let n = noise2(x * 2.2 + m.t * 0.15, y * 3.0 - m.t * 0.08);
        light(old, c, k * (1.0 - d * 0.75).max(0.0) * (0.35 + 0.65 * n))
    });
}

/// A lattice of steel tubes from `a` to `b`.
fn truss(p: &mut Paint, a: P, b: P, w: f32, c: Rgb) {
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let len = dx.hypot(dy).max(1e-3);
    let (nx, ny) = (-dy / len * w, dx / len * w);
    let n = (len / (w * 2.2)).ceil() as i32;
    let q = |u: f32, s: f32| (a.0 + dx * u + nx * s, a.1 + dy * u + ny * s);
    for i in 0..n {
        let (u, v) = (i as f32 / n as f32, (i + 1) as f32 / n as f32);
        let s = if i % 2 == 0 { 1.0 } else { -1.0 };
        p.line(q(u, -s), q(v, s), w * 0.18, scale(c, 0.65), 1.0);
    }
    for s in [-1.0, 1.0] {
        p.line(q(0.0, s), q(1.0, s), w * 0.32, c, 1.0);
    }
}

fn ravers(k: i32) -> Wear {
    let trim = pick(&[hex(0x7CFF4F), hex(0xFF2E88), hex(0x00D5FF), hex(0xFFD23A)], k);
    Wear {
        skin: pick(&[hex(0xC89070), hex(0x7A4E3A), hex(0xE8B898), hex(0x9A6448)], k / 2),
        top: pick(&[hex(0x2A2C40), hex(0x3A2A50), hex(0x203448)], k),
        legs: hex(0x1C1E2C),
        hair: pick(&[hex(0x20202E), hex(0xE83A9A), hex(0x2AC8D8), hex(0xE8E0F0)], k / 3),
        shoe: WHITE,
        trim,
        loose: 1.14,
        hat: pick(&[Hat::Bun, Hat::Cap, Hat::Long, Hat::Beanie, Hat::None], k),
        coat: (0.07, 0.020),
    }
}

/// The dance of the hour: harder as the song gets faster, wild after a drop.
fn rave(m: &Moment, k: f32) -> Body {
    let calm = actor::rock(m.g.beat + k, 1.2);
    let up = actor::jump(m.g.beat + k, 0.9);
    let hard = actor::disco(m.g.beat + k, 1.0);
    let part = ((m.g.beat * 0.0625 + k * 0.3).fract() * 3.0) as usize;
    let b = match part {
        0 => calm,
        1 => hard,
        _ => up,
    };
    // Everybody holds both hands up while the drums are away.
    actor::blend(&b, &Body { hands: [(-0.20, -1.02), (0.20, -1.02)], ..calm }, tight(m).max(m.g.drop))
}

impl Pulse {
    pub fn new() -> Self {
        Self { seed: 0, c: PAIRS[0] }
    }

    fn lit(&self, side: f32) -> Lit {
        Lit { edge: VOID, rim: ((side, -0.4), mix(self.c[0], WHITE, 0.25), 1.0), veil: (self.c[0], 0.16) }
    }

    /// A black hall: pillars far away, haze in the colour of the lasers.
    fn hall(&self, p: &mut Paint, m: &Moment, at: P) {
        let [a, _] = self.c;
        p.wash(|x, y, _| {
            let rib = (x / 0.30).rem_euclid(1.0);
            let c = mix(scale(a, 0.10), VOID, (y * 0.9).min(1.0));
            if rib < 0.10 && y < 0.80 { scale(c, 1.7) } else { c }
        });
        fog(p, m, a, at, 0.22 + 0.20 * m.g.lamp);
    }

    /// A floor that mirrors a little.
    fn floor(&self, p: &mut Paint, m: &Moment, line: f32) {
        let [a, b] = self.c;
        p.mirror(line, m.t * 0.2, 0.18, |x, d, _, c| light(mix(scale(DARK, 0.8), c, 0.45 * (1.0 - d * 3.0).max(0.0)), mix(a, b, 0.5 + 0.5 * (x * 0.8).sin()), 0.07 + 0.10 * (1.0 - d * 7.0).max(0.0) * (0.5 + 0.5 * m.g.lamp)));
    }

    /// Lasers in a fan from `from`, between two angles; they open and close.
    #[allow(clippy::too_many_arguments)]
    fn fan(&self, p: &mut Paint, m: &Moment, from: P, mid: f32, wide: f32, n: i32, k: f32) {
        let open = 0.60 + 0.40 * (m.g.beat * PI * 0.125 + from.0 * 3.0).sin() - 0.40 * tight(m);
        for i in 0..n {
            let u = if n > 1 { i as f32 / (n - 1) as f32 * 2.0 - 1.0 } else { 0.0 };
            let (s, c) = (mid + u * wide * open).sin_cos();
            p.beam(from, (from.0 + c * 3.0, from.1 + s * 3.0), 0.0022, 0.014, self.c[(i % 2) as usize], k * (0.40 + 0.60 * m.g.lamp));
        }
    }

    // ---- the scenes

    fn queue(&self, l: Layer, p: &mut Paint, m: &Moment) {
        let [a, b] = self.c;
        let line = 0.865;
        match l {
            Layer::Sky => {
                p.wash(|x, y, _| light(gradient(&[hex(0x05060F), hex(0x0E1024), hex(0x1C1A38)], y), a, 0.16 * smoothstep(0.45, 0.8, noise2(x * 1.6 + m.t * 0.02, y * 5.0)) * y));
                stars(p, m, 0.45, 50, WHITE);
            }
            Layer::Far => town(p, m, line, 0.34, 0.20, hex(0x0C0E1C), mix(a, WHITE, 0.45), 0.55),
            Layer::Base => self.floor(p, m, line),
            Layer::Things => {
                // The warehouse, and what gets out through its windows.
                let (x0, y0) = (0.16, 0.285);
                p.patch((x0, y0), (1.9, line + 0.01), |x, y, _| {
                    let ridge = (x * 46.0).sin();
                    let c = scale(hex(0x2A2E44), 0.85 + 0.20 * ridge);
                    if y < y0 + 0.018 { STEEL } else { mix(c, VOID, (y - y0) * 0.7) }
                });
                for i in 0..5 {
                    let x = x0 + 0.05 + 0.185 * i as f32;
                    let v = m.g.bars[(i * 9 + 2) as usize];
                    p.slab((x, 0.335), (x + 0.150, 0.430), 0.004, 1.0, |u, y| {
                        let bar = ((u - x) / 0.050).fract() < 0.09 || (y - 0.380).abs() < 0.004;
                        if bar { DARK } else { mix(scale(a, 0.35), mix(if i % 2 == 0 { a } else { b }, WHITE, 0.35), v) }
                    });
                }
                // The sign: three bars of a level meter in a ring.
                let c = (0.50, 0.515);
                p.ring(c, 0.052, 0.009, b, 0.75 + 0.25 * m.g.lamp);
                for i in 0..3 {
                    let h = 0.010 + 0.020 * m.g.bars[i * 10 + 2];
                    let x = c.0 - 0.020 + 0.020 * i as f32;
                    p.line((x, c.1 - h), (x, c.1 + h), 0.009, mix(b, WHITE, 0.5), 1.0);
                }
                p.slab((0.385, 0.580), (0.615, line + 0.01), 0.004, 1.0, |_, _| STEEL);
                p.slab((0.405, 0.597), (0.595, line + 0.01), 0.002, 1.0, |x, y| {
                    let k = 1.0 - (x - 0.50).abs() * 6.0;
                    mix(mix(a, b, (y - 0.6) * 3.0), WHITE, (k * (0.35 + 0.40 * m.g.lamp)).clamp(0.0, 1.0))
                });
                // Ropes, and two who still wait.
                for (x, s, k) in [(-0.93, 0.44, 1), (-0.66, 0.46, 2), (0.80, 0.52, 7)] {
                    shadow(p, (x, 0.905), 0.10, 0.5);
                    let body = if k == 7 { Body { hands: [(0.05, -0.60), (-0.05, -0.57)], ..actor::standing() } } else { actor::rock(m.g.beat * 0.5 + k as f32 * 0.4, 0.8) };
                    let w = if k == 7 { Wear { top: hex(0x14151E), hat: Hat::None, trim: STEEL, ..ravers(k) } } else { ravers(m.seed + k) };
                    actor::draw(p, (x, 0.905), s, &body, &w, &self.lit(1.0));
                }
                for i in 0..2 {
                    let x = 0.10 + 0.20 * i as f32;
                    p.line((x, 0.745), (x, 0.915), 0.010, STEEL, 1.0);
                    p.disc((x, 0.740), 0.013, WHITE, 1.0);
                }
                p.path(&(0..=8).map(|i| { let u = i as f32 / 8.0; (0.10 + 0.20 * u, 0.765 + 0.035 * (u * PI).sin()) }).collect::<Vec<P>>(), 0.010, b, 1.0);
            }
            Layer::Glaze => {
                cone(p, (0.50, 0.70), (0.16, 1.02), (0.08, 0.24), mix(a, WHITE, 0.3), 0.20 + 0.25 * m.g.lamp);
                p.glow((0.50, 0.53), 0.26, b, 0.22 + 0.15 * m.g.lamp);
            }
        }
    }

    /// Pictures on a wall of lamps; `kind` picks one.
    fn screen(&self, p: &mut Paint, m: &Moment, a: P, b: P, size: f32, kind: i32) {
        let [ca, cb] = self.c;
        let (g, hold) = (m.g, tight(m));
        let c = ((a.0 + b.0) * 0.5, (a.1 + b.1) * 0.5);
        let half = ((b.0 - a.0) * 0.5, (b.1 - a.1) * 0.5);
        p.slab((a.0 - 0.012, a.1 - 0.012), (b.0 + 0.012, b.1 + 0.012), 0.006, 1.0, |_, _| STEEL);
        p.patch(a, b, |x, y, _| {
            let (i, j) = (((x - a.0) / size).floor(), ((y - a.1) / size).floor());
            let q = (a.0 + (i + 0.5) * size - c.0, a.1 + (j + 0.5) * size - c.1);
            let spot = (x - c.0 - q.0).hypot(y - c.1 - q.1) / size;
            let (u, v) = (q.0 / half.0, q.1 / half.1);
            let k = match kind.rem_euclid(4) {
                // Arrows running outwards.
                0 => ((q.0.abs() * 4.0 + q.1.abs() * 4.0 - g.beat * 0.5).rem_euclid(1.0) < 0.42) as i32 as f32 * (0.55 + 0.45 * g.lamp),
                // The spectrum from the middle.
                1 => (v.abs() < 0.06 + 0.90 * g.bars[((u.abs() * 54.0) as usize).min(63)]) as i32 as f32,
                // Rings on every kick.
                2 => {
                    let w = (q.0.hypot(q.1) - g.since_hit * 0.9).abs();
                    (1.0 - w * 14.0).max(0.0) + 0.5 * ((q.0.hypot(q.1) - 0.07).abs() < 0.02) as i32 as f32
                }
                // An eye that blinks with the hats.
                _ => {
                    let lid = 0.62 * (1.0 - 0.8 * g.snare) * (1.0 - u * u).max(0.0);
                    let d = (q.0 - 0.05 * (m.t * 0.6).sin()).hypot(q.1);
                    if v.abs() > lid { 0.0 } else if d < 0.035 { 1.0 } else if d < half.1 * 0.50 { 0.35 } else if v.abs() > lid - 0.16 { 0.9 } else { 0.0 }
                }
            };
            let k = k.max(hold * (hash2(i as i32, (j + (m.t * 9.0).floor()) as i32) > 0.85) as i32 as f32 * 0.6);
            let tone = mix(ca, cb, (v.abs() * 0.8 + 0.3 * u.abs()).min(1.0));
            light(scale(ca, 0.05), mix(tone, WHITE, 0.30 * k), (0.06 + k) * smoothstep(0.52, 0.22, spot) + 0.08 * k)
        });
    }

    fn crowd(&self, l: Layer, p: &mut Paint, m: &Moment) {
        let [a, b] = self.c;
        match l {
            Layer::Sky => self.hall(p, m, (0.45, 0.40)),
            Layer::Far => {
                truss(p, (-2.0, 0.050), (2.0, 0.050), 0.026, scale(STEEL, 0.7));
                for i in 0..9 {
                    let x = -1.6 + 0.4 * i as f32;
                    p.limb((x, 0.085), (x, 0.115), 0.018, 0.024, STEEL, 1.0);
                }
            }
            Layer::Base => {
                self.floor(p, m, 0.78);
                self.fan(p, m, (-0.62, 0.115), PI * 0.45, 0.62, 7, 0.55);
                self.fan(p, m, (0.98, 0.115), PI * 0.62, 0.50, 6, 0.55);
            }
            Layer::Things => {
                // The stage: a screen, the desk and somebody behind it.
                self.screen(p, m, (0.10, 0.175), (0.94, 0.560), 0.028, m.seed + (m.g.beat / 32.0) as i32);
                p.slab((0.02, 0.660), (1.02, 0.800), 0.006, 1.0, |x, y| if y < 0.668 { b } else { scale(DARK, 1.0 + 0.4 * ((x * 30.0).sin())) });
                actor::draw(p, (0.52, 0.800), 0.36, &Body { hands: [(-0.14, -0.62), (0.16, -0.62 - 0.36 * m.g.drop.max(tight(m)))], ..actor::rock(m.g.beat, 1.0) }, &Wear { hat: Hat::Cap, ..ravers(m.seed + 4) }, &self.lit(-1.0));
                p.slab((0.34, 0.640), (0.70, 0.700), 0.006, 1.0, |x, y| if y < 0.648 { WHITE } else { mix(DARK, a, 0.8 * m.g.bars[(((x - 0.34) * 160.0) as usize).min(63)]) });
                heads(p, m, 0.830, 0.026, (-1.9, 1.9), hex(0x0E1020), a, 0.38);
                heads(p, m, 0.905, 0.034, (-1.9, 1.9), hex(0x05060C), b, 0.30);
            }
            Layer::Glaze => p.glow((0.52, 0.40), 0.75, a, 0.16 + 0.16 * m.g.lamp),
        }
    }

    fn portal(&self, l: Layer, p: &mut Paint, m: &Moment) {
        let [a, b] = self.c;
        let c = (0.42, 0.440);
        match l {
            Layer::Sky => self.hall(p, m, c),
            Layer::Far => {}
            Layer::Base => {
                self.floor(p, m, 0.80);
                p.glow(c, 0.70, a, 0.35 + 0.30 * m.g.lamp);
            }
            Layer::Things => {
                let (way, spin, hold, burst) = (m.g.way * 0.55, m.t * 0.10 + m.g.beat * 0.02, tight(m), m.g.drop);
                let bars = &m.g.bars;
                let r = 0.355;
                p.ring(c, r, 0.040, STEEL, 1.0);
                p.patch((c.0 - r, c.1 - r), (c.0 + r, c.1 + r), |x, y, old| {
                    let (dx, dy) = turn((x - c.0, y - c.1), spin);
                    let far = dx.hypot(dy);
                    if far > r - 0.018 {
                        return old;
                    }
                    // A tunnel of six flat walls.
                    let ang = dy.atan2(dx);
                    let sector = (ang / (PI / 3.0)).round();
                    let off = ang - sector * PI / 3.0;
                    let r = far * off.cos();
                    let across = off.tan() / (PI / 6.0).tan();
                    let z = (0.13 - 0.05 * hold) / (r + 0.010);
                    let v = z * 2.2 + way;
                    let i = v.floor();
                    let near = smoothstep(5.5, 0.3, z);
                    let ring = (v - i).min(1.0 - v + i);
                    let level = bars[((i as i32 * 7 + sector as i32 * 11).rem_euclid(58)) as usize];
                    let frame = smoothstep(0.075 + 0.03 * z, 0.0, ring);
                    let edge = smoothstep(0.07, 0.0, 1.0 - across.abs());
                    let panel = (ring > 0.15 && across.abs() < 0.78 && hash2(i as i32, sector as i32) > 0.35) as i32 as f32 * level;
                    let tone = if (i as i32).rem_euclid(3) == 0 { b } else { a };
                    let c = light(VOID, tone, near * (frame * (0.65 + 0.5 * m.g.lamp) + 0.45 * panel));
                    let c = light(c, a, near * edge * 0.75);
                    let core = (1.0 - r / (0.075 + 0.15 * burst)).max(0.0);
                    light(c, mix(b, WHITE, 0.6), core * core * (0.7 + 0.7 * hold + burst))
                });
                // Lamps run round the frame.
                around(c, (r, r), 24, 0.0, |q, _, i| {
                    let on = (i as u32 + m.g.count * 3).is_multiple_of(6);
                    p.disc(q, 0.010, if on { WHITE } else { mix(a, VOID, 0.2) }, 1.0);
                });
                p.poly(&[(0.10, 0.865), (0.74, 0.865), (0.66, 0.775), (0.18, 0.775)], DARK, 1.0);
                for i in 0..3 {
                    p.bar((0.10 + 0.027 * (2 - i) as f32, 0.790 + 0.028 * i as f32), (0.74 - 0.027 * (2 - i) as f32, 0.796 + 0.028 * i as f32), b, 0.85);
                }
            }
            Layer::Glaze => cone(p, c, (-0.55, 1.05), (0.20, 0.36), a, 0.12 + 0.14 * m.g.lamp),
        }
    }

    fn arms(&self, l: Layer, p: &mut Paint, m: &Moment) {
        let [a, b] = self.c;
        let line = 0.83;
        match l {
            Layer::Sky => self.hall(p, m, (0.5, 0.45)),
            Layer::Far => {
                for i in 0..3 {
                    truss(p, (-1.6, 0.06 + 0.10 * i as f32), (1.8, 0.03 + 0.10 * i as f32), 0.020, scale(STEEL, 0.45));
                }
            }
            Layer::Base => {
                self.floor(p, m, line);
                p.patch((-9.0, line - 0.002), (9.0, line + 0.022), |x, y, _| if (x * 14.0 + y * 14.0).rem_euclid(1.0) < 0.5 { hex(0xE0B020) } else { hex(0x14141C) });
            }
            Layer::Things => {
                // Two machines from a car plant; they dance in turn.
                for (n, (x, s, way)) in [(0.24f32, 1.0f32, 1.0f32), (0.88, 0.92, -1.0)].into_iter().enumerate() {
                    let beat = m.g.beat * 0.5 + n as f32;
                    let snap = |v: f32| v.sin().signum() * v.sin().abs().powf(0.6);
                    let (u, w) = (snap(beat * PI), snap(beat * PI * 0.5 + 0.8));
                    let hold = tight(m);
                    let a0 = -PI / 2.0 - way * (0.24 + 0.16 * w) * (1.0 - hold);
                    let a1 = a0 + way * (0.85 + 0.30 * u) * (1.0 - 0.8 * hold);
                    let a2 = a1 + way * (0.80 - 0.50 * u) * (1.0 - hold);
                    let hop = 1.0 - enter(m, n as f32);
                    let foot = (x, line + 0.02 + hop * 0.5);
                    let go = |q: P, a: f32, l: f32| (q.0 + a.cos() * l * s, q.1 + a.sin() * l * s);
                    let q0 = (foot.0, foot.1 - 0.13);
                    let q1 = go(q0, a0, 0.25);
                    let q2 = go(q1, a1, 0.22);
                    let q3 = go(q2, a2, 0.10);
                    let paint = mix(hex(0xF08A20), b, 0.35);
                    shadow(p, (foot.0, line + 0.045), 0.17, 0.7);
                    p.slab((foot.0 - 0.105, foot.1 - 0.035), (foot.0 + 0.105, foot.1 + 0.025), 0.008, 1.0, |_, _| STEEL);
                    p.limb((foot.0, foot.1 - 0.03), q0, 0.066, 0.050, scale(paint, 0.72), 1.0);
                    for (i, (u, v, r0, r1)) in [(q0, q1, 0.046, 0.036), (q1, q2, 0.036, 0.026), (q2, q3, 0.024, 0.018)].into_iter().enumerate() {
                        p.limb(u, v, r0 * s + 0.005, r1 * s + 0.005, VOID, 1.0);
                        p.limb(u, v, r0 * s, r1 * s, scale(paint, 1.0 - 0.10 * i as f32), 1.0);
                        p.line((u.0 - 0.008, u.1 - 0.006), (v.0 - 0.008, v.1 - 0.006), 0.005, mix(paint, WHITE, 0.6), 0.9);
                    }
                    for (q, r) in [(q0, 0.040), (q1, 0.032), (q2, 0.023)] {
                        p.disc(q, r * s, DARK, 1.0);
                        p.ring(q, r * s * 0.6, 0.005, a, 0.6 + 0.4 * m.g.lamp);
                    }
                    // Each holds a tube of light.
                    let (sx, sy) = ((a2 + PI / 2.0).cos() * 0.15, (a2 + PI / 2.0).sin() * 0.15);
                    let tone = self.c[(n + 1) % 2];
                    p.line((q3.0 - sx, q3.1 - sy), (q3.0 + sx, q3.1 + sy), 0.026, tone, 0.9);
                    p.line((q3.0 - sx, q3.1 - sy), (q3.0 + sx, q3.1 + sy), 0.012, WHITE, 1.0);
                }
            }
            Layer::Glaze => {
                for i in 0..14 {
                    // Sparks on the snare.
                    let r = |k| hash2(i + m.g.count as i32 * 14, k);
                    let u = m.g.since_hit * (1.4 + r(1));
                    if u < 1.0 {
                        let q = (0.56 + (r(2) - 0.5) * 0.7 * u, 0.36 - 0.30 * u * r(3) + 0.55 * u * u);
                        p.disc(q, 0.004, mix(hex(0xFFD080), WHITE, r(4)), 1.0 - u);
                    }
                }
                p.glow((0.56, 0.35), 0.50, a, 0.14 + 0.16 * m.g.lamp);
            }
        }
    }

    fn highway(&self, l: Layer, p: &mut Paint, m: &Moment) {
        let [a, b] = self.c;
        let line = 0.56;
        let go = m.g.way * 0.8 + m.t * 0.9;
        let c = (0.36 + 0.03 * (m.t * 0.8).sin(), 0.760);
        match l {
            Layer::Sky => p.wash(|x, y, _| {
                let c = mix(VOID, scale(a, 0.42), smoothstep(0.1, line, y));
                light(c, a, 0.30 * smoothstep(0.5, 0.8, noise2(x * 1.5, y * 7.0)) * y)
            }),
            Layer::Far => {
                let e = p.eye;
                p.eye.pan.0 += (go * 0.10).rem_euclid(200.0);
                town(p, m, line + 0.005, 0.22, 0.15, hex(0x0A0914), mix(b, WHITE, 0.4), 0.8);
                p.eye = e;
            }
            Layer::Base => {
                p.land(|_| line, |x, _, d| {
                    let z = 0.09 / (d + 0.02);
                    let streak = noise2((x + go * 1.3) * 3.0 / (z + 0.2), d * 90.0);
                    let c = light(hex(0x0A0912), a, 0.16 * streak * (1.0 - d) + 0.24 * (1.0 - d * 6.0).max(0.0));
                    let mark = (d - 0.13).abs() < 0.008 && ((x + go) * 1.6).rem_euclid(1.0) < 0.55;
                    if mark { mix(c, a, 0.45) } else { c }
                });
                for i in 0..5 {
                    // Posts of the crash barrier fly past.
                    let x = 2.4 - (go * 0.8 + i as f32 * 0.95).rem_euclid(4.75);
                    p.bar((x - 0.006, line - 0.012), (x + 0.006, line + 0.030), hex(0x3A3848), 1.0);
                    p.glow((x, line - 0.010), 0.07, b, 0.55);
                }
            }
            Layer::Things => {
                // A coupe going sideways, nose down and tail out.
                let angle = -0.10 + 0.05 * (m.g.beat * PI * 0.5).sin() - 0.03 * m.g.kick;
                let at = |q: P| { let q = turn(q, angle); (c.0 + q.0, c.1 + q.1) };
                let shape = |q: &[P]| q.iter().map(|q| at(*q)).collect::<Vec<P>>();
                p.patch((c.0 - 0.5, 0.78), (c.0 + 0.5, 0.88), |x, y, o| scale(o, 1.0 - 0.8 * (1.0 - ((x - c.0) / 0.44).powi(2) - ((y - 0.840) / 0.035).powi(2)).max(0.0)));
                p.poly(&shape(&[(-0.24, -0.055), (-0.14, -0.150), (0.05, -0.155), (0.18, -0.060)]), hex(0x14121C), 1.0);
                p.poly_by(&shape(&[(-0.20, -0.062), (-0.125, -0.137), (0.04, -0.142), (0.140, -0.064)]), 1.0, |x, y| mix(hex(0x242030), a, 0.65 * smoothstep(0.55, 1.0, ((x * 9.0 - y * 12.0).sin() + 1.0) * 0.5)));
                p.line(at((-0.045, -0.145)), at((-0.045, -0.060)), 0.012, hex(0x14121C), 1.0);
                let body = shape(&[(-0.40, -0.075), (-0.22, -0.068), (0.18, -0.066), (0.36, -0.040), (0.405, -0.012), (0.395, 0.034), (-0.385, 0.040), (-0.415, -0.020)]);
                p.poly_by(&body, 1.0, |x, y| {
                    let q = turn((x - c.0, y - c.1), -angle);
                    let v = (q.1 + 0.075) / 0.115;
                    let shine = (1.0 - ((v - 0.18) / 0.10).abs()).max(0.0);
                    light(mix(hex(0x4A4458), hex(0x14121C), v), mix(a, WHITE, 0.5), 0.85 * shine + 0.25 * (v > 0.80) as i32 as f32)
                });
                p.line(at((-0.41, -0.115)), at((-0.29, -0.108)), 0.016, hex(0x2A2636), 1.0);
                p.line(at((-0.35, -0.110)), at((-0.34, -0.070)), 0.010, hex(0x2A2636), 1.0);
                p.beam(at((-0.38, 0.050)), at((0.37, 0.046)), 0.004, 0.05, a, 0.7 + 0.5 * m.g.lamp);
                for (x, spin) in [(-0.255, 2.4), (0.255, 1.3)] {
                    let w = at((x, 0.036));
                    p.disc(w, 0.066, hex(0x08080C), 1.0);
                    p.ring(w, 0.044, 0.007, WHITE, 0.9);
                    for k in 0..5 {
                        let (s, co) = (k as f32 * TAU / 5.0 + m.g.way * spin * 2.0).sin_cos();
                        p.line(w, (w.0 + co * 0.042, w.1 + s * 0.042), 0.009, hex(0xB9BCC8), 1.0);
                    }
                }
                p.disc(at((0.385, -0.018)), 0.014, WHITE, 1.0);
                p.limb(at((-0.405, -0.040)), at((-0.402, -0.010)), 0.010, 0.010, mix(hex(0xFF2030), WHITE, 0.4 * m.g.snare), 1.0);
            }
            Layer::Glaze => {
                let eye = (c.0 + 0.385, c.1 - 0.050);
                p.glow(eye, 0.14, WHITE, 0.8);
                p.beam(eye, (eye.0 + 0.6, eye.1 + 0.03), 0.003, 0.06, WHITE, 0.35);
                p.beam((c.0 - 0.41, c.1 + 0.010), (c.0 - 1.15, c.1 - 0.01), 0.004, 0.018, hex(0xFF2030), 0.7);
                for i in 0..22 {
                    // Smoke off the rear tyres.
                    let u = ((i as f32 / 22.0) + m.t * 0.55).fract();
                    let r = |k| hash2(i, k);
                    let q = (c.0 - 0.30 - 0.65 * u - 0.1 * r(1), 0.835 - 0.11 * u * (0.5 + r(2)) + 0.02 * r(3));
                    p.disc(q, 0.026 + 0.07 * u, mix(mix(a, WHITE, 0.45), hex(0x4A4458), 0.3 + 0.4 * u), 0.26 * (1.0 - u) * (0.55 + 0.45 * m.g.bass));
                }
            }
        }
    }

    fn servers(&self, l: Layer, p: &mut Paint, m: &Moment) {
        let [a, b] = self.c;
        let line = 0.86;
        match l {
            Layer::Sky => self.hall(p, m, (0.5, 0.5)),
            Layer::Far => {
                for i in 0..6 {
                    // Cables under the ceiling.
                    let y = 0.045 + 0.020 * i as f32;
                    p.path(&(0..=16).map(|k| { let u = k as f32 / 16.0; (-2.0 + 4.0 * u, y + 0.025 * (u * PI * 4.0 + i as f32).sin().abs()) }).collect::<Vec<P>>(), 0.007, if i % 3 == 0 { scale(b, 0.35) } else { scale(STEEL, 0.4) }, 1.0);
                }
            }
            Layer::Base => self.floor(p, m, line),
            Layer::Things => {
                for (n, x) in [0.06f32, 0.315, 0.57, 0.825, -1.12].into_iter().enumerate() {
                    let pop = enter(m, n as f32 * 0.6);
                    let (w, top) = (0.235, 0.215 + (1.0 - pop) * 0.6);
                    p.slab((x, top), (x + w, line + 0.012), 0.008, 1.0, |i, _| mix(hex(0x2C3044), DARK, ((i - x) / w).powi(2)));
                    let bars = &m.g.bars;
                    p.patch((x + 0.016, top + 0.020), (x + w - 0.016, line - 0.020), |i, j, _| {
                        // Units with lamps; every column is a band of the song.
                        let (u, v) = ((i - x - 0.016) / (w - 0.032), (line - 0.020 - j) / (line - 0.040 - top));
                        let row = (v * 12.0).floor();
                        let fv = (v * 12.0).fract();
                        if fv < 0.12 {
                            return VOID;
                        }
                        let col = (u * 9.0).floor();
                        let fu = (u * 9.0).fract();
                        let level = bars[((col as usize + n * 9) * 13 / 10).min(63)];
                        let busy = hash2(col as i32 + n as i32 * 9, row as i32 + (m.g.beat * 2.0) as i32 * 3) > 0.72;
                        let lamp = (0.25..0.75).contains(&fu) && (0.40..0.78).contains(&fv);
                        if !lamp {
                            return hex(0x14161F);
                        }
                        if v < level { mix(mix(a, b, v), WHITE, 0.25) } else if busy { mix(a, VOID, 0.45) } else { hex(0x232738) }
                    });
                    p.bar((x + w - 0.012, top + 0.2), (x + w - 0.006, top + 0.32), STEEL, 1.0);
                }
            }
            Layer::Glaze => {
                p.glow((0.55, 0.60), 0.70, a, 0.12 + 0.14 * m.g.lamp);
                for i in 0..10 {
                    // Data on its way.
                    let u = (m.g.beat * 0.25 + i as f32 * 0.1).fract();
                    let y = 0.050 + 0.020 * (i % 6) as f32;
                    p.limb((-1.6 + 3.2 * u, y + 0.02), (-1.54 + 3.2 * u, y + 0.02), 0.004, 0.004, if i % 2 == 0 { a } else { b }, 0.9);
                }
            }
        }
    }

    fn wall(&self, l: Layer, p: &mut Paint, m: &Moment) {
        match l {
            Layer::Sky => self.hall(p, m, (0.46, 0.35)),
            Layer::Far => {}
            Layer::Base => {
                self.floor(p, m, 0.84);
                self.fan(p, m, (0.46, 0.10), PI * 0.5, 1.25, 9, 0.40);
            }
            Layer::Things => {
                self.screen(p, m, (-0.10, 0.075), (1.02, 0.560), 0.032, m.seed + 1 + (m.g.beat / 32.0) as i32);
                truss(p, (-0.155, 0.02), (-0.155, 0.86), 0.022, STEEL);
                truss(p, (1.075, 0.02), (1.075, 0.86), 0.022, STEEL);
            }
            Layer::Glaze => p.glow((0.46, 0.33), 0.75, self.c[0], 0.14 + 0.16 * m.g.lamp),
        }
    }

    fn sphere(&self, l: Layer, p: &mut Paint, m: &Moment) {
        let [a, b] = self.c;
        let c = (0.42, 0.45);
        match l {
            Layer::Sky => {
                p.wash(|x, y, _| light(VOID, a, 0.10 * smoothstep(0.4, 0.8, noise2(x * 1.4, y * 2.0 + m.t * 0.03))));
                stars(p, m, 1.0, 90, WHITE);
            }
            Layer::Far => {}
            Layer::Base => {
                fog(p, m, a, c, 0.30 + 0.20 * m.g.lamp);
                for i in 0..3 {
                    let u = ((m.g.beat * 0.5 + i as f32) / 3.0).fract();
                    p.ring(c, 0.34 + 0.75 * u, 0.004, b, 0.45 * (1.0 - u) * (1.0 - u));
                }
            }
            Layer::Things => {
                let hold = tight(m);
                let r = 0.285 * (1.0 - 0.35 * hold) + 0.030 * m.g.kick + 0.06 * m.g.drop;
                let (sy, cy) = (m.t * 0.35 + m.g.beat * 0.10).sin_cos();
                let (sx, cx) = (0.4f32 + 0.2 * (m.t * 0.3).sin()).sin_cos();
                const N: i32 = 900;
                for i in 0..N {
                    // Evenly spread over the ball, then pushed out by the sound.
                    let h = 1.0 - 2.0 * (i as f32 + 0.5) / N as f32;
                    let round = (1.0 - h * h).sqrt();
                    let (s, co) = (i as f32 * 2.399_963).sin_cos();
                    let (x, y, z) = (co * round, h, s * round);
                    let v = m.g.bars[((h.abs() * 40.0) as usize + (i as usize % 5) * 3).min(63)];
                    let n = noise2(x * 2.2 + 8.0, y * 2.2 + z * 1.7 + m.t * 0.6);
                    let far = 1.0 + 0.42 * v * n + 0.5 * m.g.drop * hash2(i, 3);
                    let (x, z) = (x * cy + z * sy, -x * sy + z * cy);
                    let (y, z) = (y * cx - z * sx, y * sx + z * cx);
                    let depth = 1.0 / (1.0 - 0.28 * z);
                    let near = 0.5 + 0.5 * z;
                    let at = (c.0 + x * r * far * depth, c.1 + y * r * far * depth);
                    p.disc(at, 0.0026 + 0.0040 * near * near, mix(mix(a, b, (far - 1.0) * 3.2), WHITE, 0.55 * near * v), 0.22 + 0.78 * near * near);
                }
            }
            Layer::Glaze => {}
        }
    }

    fn monolith(&self, l: Layer, p: &mut Paint, m: &Moment) {
        let [a, b] = self.c;
        let x = 0.50;
        match l {
            Layer::Sky => self.hall(p, m, (x, 0.42)),
            Layer::Far => {}
            Layer::Base => {
                self.floor(p, m, 0.86);
                self.fan(p, m, (x, 0.30), -PI / 2.0, 1.45, 13, 0.50);
            }
            Layer::Things => {
                let (w, y0, y1) = (0.215, 0.10, 0.885);
                p.slab((x - w - 0.008, y0 - 0.008), (x + w + 0.008, y1), 0.012, 1.0, |_, y| mix(mix(b, WHITE, 0.4), scale(a, 0.6), (y - y0) * 1.4));
                p.slab((x - w, y0), (x + w, y1), 0.010, 1.0, |i, y| scale(hex(0x1C1E2A), 0.75 + 0.5 * noise2(i * 60.0, y * 60.0)));
                for (i, (y, r)) in [(0.205, 0.070), (0.405, 0.105), (0.690, 0.155)].into_iter().enumerate() {
                    let c = (x, y);
                    let push = [0.5 * m.g.hat, 0.8 * m.g.snare, m.g.kick][i];
                    p.disc(c, r + 0.010, STEEL, 1.0);
                    p.oval(c, (r, r), 0.0, 1.0, |u, v| {
                        let d = u.hypot(v);
                        let cone = 0.07 + 0.22 * d * d + 0.035 * (d * 34.0 - push * 5.0).sin();
                        light([cone, cone, cone * 1.15], a, (0.14 + 0.55 * push) * (1.0 - d) * (1.0 - 0.6 * v))
                    });
                    p.disc(c, r * (0.32 + 0.09 * push), hex(0x3C3E50), 1.0);
                    p.disc((c.0 - r * 0.08, c.1 - r * 0.10), r * 0.13, hex(0x9A9AB0), 0.8);
                    p.ring(c, r + 0.004 + 0.012 * push, 0.005, mix(a, b, i as f32 * 0.5), 0.45 + 0.55 * push);
                }
                // Smaller stacks behind it.
                for s in [x + 0.40, -1.02] {
                    p.slab((s - 0.105, 0.52), (s + 0.105, 0.875), 0.008, 1.0, |_, _| hex(0x181A26));
                    for (y, r) in [(0.600, 0.052), (0.755, 0.082)] {
                        p.disc((s, y), r, STEEL, 1.0);
                        p.disc((s, y), r * 0.86, hex(0x0C0D14), 1.0);
                        p.disc((s, y), r * (0.36 + 0.10 * m.g.kick), hex(0x3C3E50), 1.0);
                    }
                }
            }
            Layer::Glaze => {
                let u = (m.g.since_hit * 1.6).min(1.0);
                p.ring((x, 0.690), 0.18 + 0.7 * u, 0.006, b, 0.45 * (1.0 - u));
                p.glow((x, 0.690), 0.45, a, 0.14 + 0.20 * m.g.kick);
            }
        }
    }

    fn terrain(&self, l: Layer, p: &mut Paint, m: &Moment) {
        let [a, b] = self.c;
        match l {
            Layer::Sky => {
                p.wash(|_, y, _| mix(VOID, scale(a, 0.25), smoothstep(0.05, 0.55, y)));
                stars(p, m, 0.50, 90, WHITE);
            }
            Layer::Far => {}
            Layer::Base => p.glow((0.52, 0.36), 0.60, a, 0.35 + 0.30 * m.g.lamp),
            Layer::Things => {
                let sun = (0.52, 0.31);
                p.ring(sun, 0.165 + 0.010 * m.g.kick, 0.010, mix(b, WHITE, 0.45), 1.0);
                p.disc(sun, 0.150, scale(a, 0.22), 1.0);
                p.ring(sun, 0.200, 0.010, b, 0.8);
                let (x0, x1) = p.eye.span();
                let go = m.g.way * 0.9;
                const ROWS: i32 = 20;
                const N: i32 = 90;
                let hold = tight(m);
                for i in 0..ROWS {
                    // From the horizon to the viewer; each ridge hides those behind.
                    let k = (i as f32 + go.fract()) / ROWS as f32;
                    let row = i - go.floor() as i32;
                    let y = 0.60 + 0.46 * k * k;
                    let q: Vec<P> = (0..=N)
                        .map(|j| {
                            let x = x0 + (x1 - x0) * j as f32 / N as f32;
                            let u = x / (0.35 + k);
                            let band = (u.abs() * 26.0).min(62.0);
                            let v = m.g.bars[band as usize] * (1.0 - band.fract()) + m.g.bars[(band as usize + 1).min(63)] * band.fract();
                            let rough = noise2(u * 5.0 + 40.0, row as f32 * 0.7);
                            (x, y - (0.02 + 0.13 * k) * (0.35 * rough + 1.05 * v * rough + 0.10 * hold))
                        })
                        .collect();
                    let mut under = q.clone();
                    under.extend([(x1, y + 0.2), (x0, y + 0.2)]);
                    p.poly(&under, scale(a, 0.07), 1.0);
                    let tone = mix(a, b, smoothstep(0.35, 1.0, k));
                    for w in q.windows(2) {
                        let high = ((y - w[0].1) / (0.03 + 0.11 * k)).clamp(0.0, 1.0);
                        p.line(w[0], w[1], 0.0045 + 0.004 * k, mix(tone, WHITE, 0.65 * high), (0.40 + 0.60 * k) * (0.80 + 0.20 * m.g.lamp));
                    }
                }
            }
            Layer::Glaze => {}
        }
    }

    fn tiles(&self, l: Layer, p: &mut Paint, m: &Moment) {
        let [a, b] = self.c;
        let line = 0.74;
        match l {
            Layer::Sky => self.hall(p, m, (0.0, 0.4)),
            Layer::Far => {
                for i in 0..13 {
                    // Tubes along the back wall, a meter of the whole song.
                    let x = -1.5 + 0.25 * i as f32;
                    let v = m.g.bars[(i * 5) as usize];
                    p.bar((x - 0.008, 0.60 - 0.0), (x + 0.008, line), scale(STEEL, 0.5), 1.0);
                    p.bar((x - 0.006, line - 0.14 * v), (x + 0.006, line), if i % 2 == 0 { a } else { b }, 0.9);
                }
            }
            Layer::Base => {
                let bars = &m.g.bars;
                let step = (m.g.beat * 0.5).floor() as i32;
                p.land(|_| line, |x, _, d| {
                    let z = 0.16 / (d + 0.035);
                    let (u, v) = (x * z * 2.6, z * 5.0);
                    let (i, j) = (u.floor() as i32, v.floor() as i32);
                    let (fu, fv) = (u - u.floor(), v.fract());
                    if fu < 0.05 || fv < 0.07 {
                        return VOID;
                    }
                    let on = hash2(i + step * 3, j) > 0.62;
                    let level = bars[(i.rem_euclid(12) * 5) as usize];
                    let tone = if (i + j) % 2 == 0 { a } else { b };
                    light(DARK, tone, smoothstep(2.6, 0.8, z) * if on { 0.45 + 0.45 * level } else { 0.08 } * (1.0 - 0.5 * (fu - 0.5).hypot(fv - 0.5)))
                });
            }
            Layer::Things => {
                // What the eye keeps: the dancer half a beat, one beat and more ago.
                for k in (1..=3).rev() {
                    let then = Moment { g: m.g, ..*m };
                    let b_ = rave(&then, -0.35 * k as f32);
                    let tone = mix(self.c[(k % 2) as usize], VOID, 0.16 * k as f32);
                    let w = Wear { skin: tone, top: tone, legs: tone, hair: tone, shoe: tone, trim: tone, loose: 1.14, hat: pick(&[Hat::Bun, Hat::Cap, Hat::Long, Hat::Beanie, Hat::None], self.seed), coat: (0.07, 0.02) };
                    let x = -0.02 + 0.155 * k as f32;
                    actor::draw(p, (x, 0.930 - 0.012 * k as f32), 0.62, &b_, &w, &Lit { edge: VOID, rim: ((-1.0, 0.0), tone, 0.0), veil: (tone, 0.9) });
                }
            }
            Layer::Glaze => {
                cone(p, (0.05, -0.2), (0.05, 1.0), (0.03, 0.46), a, 0.12 + 0.14 * m.g.lamp);
            }
        }
    }

    fn sunrise(&self, l: Layer, p: &mut Paint, m: &Moment) {
        let sky = [hex(0x241A52), hex(0x7A3A80), hex(0xE8706A), hex(0xFFC070)];
        let sun = (0.46, 0.560);
        match l {
            Layer::Sky => p.wash(|x, y, _| mix(gradient(&sky, (y / 0.72).clamp(0.0, 1.0)), hex(0xFFD8B0), 0.22 * smoothstep(0.55, 0.8, noise2(x * 1.4 + m.t * 0.015, y * 9.0)))),
            Layer::Far => {}
            Layer::Base => {
                p.wash(|x, y, c| if y > 0.665 - 0.07 * noise2(x * 1.3 + 4.0, 3.0) { hex(0x5A3466) } else { c });
                p.glow(sun, 0.85, hex(0xFFC880), 0.40 + 0.25 * m.g.lamp);
                p.land(|_| 0.745, |x, y, d| scale(mix(hex(0x5A2E54), hex(0x1E1430), d * 4.5), 0.9 + 0.2 * noise2(x * 10.0, y * 36.0)));
            }
            Layer::Things => {
                // It stands behind the hills.
                let r = 0.150 + 0.006 * m.g.kick;
                p.patch((sun.0 - r, sun.1 - r), (sun.0 + r, 0.70), |x, y, c| if (x - sun.0).hypot(y - sun.1) < r && y < 0.665 - 0.07 * noise2(x * 1.3 + 4.0, 3.0) { mix(hex(0xFFF6D8), hex(0xFFD080), (y - sun.1 + r) * 3.0) } else { c });
                // A stage in a field, seen against the light.
                let ink = hex(0x24163A);
                truss(p, (0.90, 0.30), (0.90, 0.80), 0.022, ink);
                truss(p, (0.90, 0.30), (1.9, 0.30), 0.022, ink);
                p.slab((0.94, 0.42), (1.9, 0.62), 0.004, 1.0, |x, _| mix(ink, self.c[0], 0.7 * m.g.bars[(((x - 0.94) * 60.0) as usize).min(63)]));
                p.bar((0.84, 0.735), (1.9, 0.80), ink, 1.0);
                heads(p, m, 0.835, 0.025, (-1.9, 1.9), hex(0x35204A), hex(0xFFB870), 0.45);
                heads(p, m, 0.910, 0.034, (-1.9, 1.9), hex(0x1A1028), hex(0xFFA060), 0.25);
                for i in 0..7 {
                    let u = (m.t * 0.022 + i as f32 * 0.031).fract();
                    let c = (0.95 - 1.9 * u + 0.03 * i as f32, 0.115 + 0.028 * (i as f32 * 2.1).sin() + 0.010 * (m.t + i as f32).sin());
                    let f = 0.012 * (m.t * 5.0 + i as f32).sin();
                    p.line((c.0 - 0.020, c.1 - f), c, 0.005, ink, 1.0);
                    p.line(c, (c.0 + 0.020, c.1 - f), 0.005, ink, 1.0);
                }
            }
            Layer::Glaze => {}
        }
    }
}

/// Draw one slice of a letter, moved sideways.
fn slice(q: &Part, p: &mut Paint, s: &Set, n: i32, dx: f32, c: Rgb, alpha: f32) {
    q.draw(p, s.put.by(dx, 0.0), s.pos, |d, old| if (d.v * CUTS).floor() as i32 == n { mix(old, c, d.ink(0.0) * alpha) } else { old });
}

impl Film for Pulse {
    fn look(&self) -> Look {
        Look {
            face: || face(include_bytes!("../../assets/fonts/RussoOne-Regular.ttf")),
            tempo: Tempo { range: (90.0, 180.0), steps: &[(110.0, 4.0), (128.0, 4.0), (150.0, 2.0), (f32::MAX, 2.0)], free: false, calm: false },
            size: 0.185,
            gap: 0.050,
            even: false,
            flow: 3.6,
            leave: 0.55,
            tilt: 0.0,
            whip: true,
            night: VOID,
            ink: WHITE,
            soft: hex(0xB4BCD0),
            upper: true,
            ready: "Doors open",
            paused: "Standby",
        }
    }

    fn song(&mut self, seed: i32) {
        self.seed = seed;
    }

    fn hear(&mut self, g: &Groove, dt: f32) {
        // Two lasers for every eight phrases, and red for phonk.
        let n = (self.seed.unsigned_abs() as usize + (g.beat / 64.0) as usize) % PAIRS.len();
        let want = if g.step == 0 { PHONK } else { PAIRS[n] };
        let k = 1.0 - (-dt * 1.5).exp();
        for (c, w) in self.c.iter_mut().zip(want) {
            *c = mix(*c, w, k);
        }
    }

    fn spots(&self) -> &'static [Spot] {
        &NIGHT
    }

    fn paint(&self, scene: usize, layer: Layer, p: &mut Paint, m: &Moment) {
        match scene {
            QUEUE => self.queue(layer, p, m),
            CROWD => self.crowd(layer, p, m),
            PORTAL => self.portal(layer, p, m),
            ARMS => self.arms(layer, p, m),
            HIGHWAY => self.highway(layer, p, m),
            SERVERS => self.servers(layer, p, m),
            WALL => self.wall(layer, p, m),
            SPHERE => self.sphere(layer, p, m),
            MONOLITH => self.monolith(layer, p, m),
            TERRAIN => self.terrain(layer, p, m),
            TILES => self.tiles(layer, p, m),
            _ => self.sunrise(layer, p, m),
        }
    }

    fn hero(&self, scene: usize, m: &Moment) -> Option<Hero> {
        let away = |b: Body| Body { look: actor::AWAY, ..b };
        let (at, size, body, prop) = match scene {
            QUEUE => ((-0.28, 0.925), 0.56, actor::rock(m.g.beat * 0.5, 1.0), 0),
            CROWD => ((-0.34, 0.960), 0.60, away(rave(m, 0.0)), 0),
            PORTAL => ((-0.30, 0.930), 0.56, away(actor::rock(m.g.beat, 0.8)), 0),
            ARMS => ((-0.28, 0.925), 0.58, rave(m, 0.0), 0),
            SERVERS => ((-0.30, 0.930), 0.58, rave(m, 0.5), 0),
            WALL => ((0.46, 0.930), 0.60, Body { hands: [(-0.17 + 0.02 * (m.g.beat * TAU).sin(), -0.50), (0.18, -0.50 - 0.50 * tight(m).max(m.g.drop))], ..actor::rock(m.g.beat, 1.0) }, DECKS),
            MONOLITH => ((-0.12, 0.930), 0.60, rave(m, 0.0), 0),
            TILES => ((-0.02, 0.930), 0.62, rave(m, 0.0), 0),
            HIGHWAY | SPHERE | TERRAIN => return None,
            _ => ((-0.26, 0.945), 0.60, away(actor::jump(m.g.beat, 0.7)), 0),
        };
        Some(Hero { at, size, body, prop })
    }

    fn cast(&self, p: &mut Paint, h: &Hero, m: &Moment) {
        let s = h.size;
        let [a, b] = self.c;
        let w = Wear { trim: mix(b, WHITE, 0.15), hat: pick(&[Hat::Bun, Hat::Cap, Hat::Long, Hat::Beanie, Hat::None], self.seed), ..ravers(self.seed) };
        shadow(p, (h.at.0, h.at.1 + 0.004), 0.20 * s, 0.6);
        actor::draw(p, h.at, s, &h.body, &w, &self.lit(if h.at.0 < 0.2 { 0.9 } else { -0.9 }));
        // Bands of light round the wrists.
        for v in h.body.hands {
            let v = (h.at.0 + v.0 * s, h.at.1 + v.1 * s);
            p.ring((v.0, v.1 + 0.020 * s), 0.024 * s, 0.012 * s, mix(b, WHITE, 0.4), 1.0);
        }
        if h.prop == DECKS {
            let (x, y) = (h.at.0, h.at.1 - 0.48 * s);
            p.slab((x - 0.36, y), (x + 0.36, h.at.1 + 0.02), 0.008, 1.0, |i, j| {
                let v = m.g.bars[(((i - x + 0.36) * 85.0) as usize).min(63)];
                let k = (h.at.1 - 0.02 - j) / (0.40 * s);
                if j < y + 0.010 { b } else if (i * 38.0).rem_euclid(1.0) < 0.72 && k < v && k > 0.0 { mix(a, b, k) } else { DARK }
            });
            for u in [-0.22, 0.22] {
                p.oval((x + u, y + 0.002), (0.090, 0.020), 0.0, 1.0, |i, j| if i.hypot(j) > 0.8 { WHITE } else { hex(0x1C1E2A) });
                let (s, c) = (m.g.beat * PI).sin_cos();
                p.line((x + u, y + 0.002), (x + u + c * 0.075, y + 0.002 + s * 0.016), 0.005, b, 1.0);
            }
            for i in 0..5 {
                p.disc((x - 0.06 + 0.03 * i as f32, y + 0.002), 0.007, if i % 2 == 0 { a } else { WHITE }, 1.0);
            }
        }
    }

    fn camera(&self, e: &mut Eye, m: &Moment) {
        e.zoom *= 1.0 + 0.032 * m.g.kick + 0.040 * m.g.drop - 0.02 * tight(m);
        let r = |k| hash2(m.g.count as i32, k) - 0.5;
        let k = m.g.kick.powi(2) * 0.010;
        e.pan = (e.pan.0 + r(1) * k, e.pan.1 + r(2) * k);
    }

    /// Steel frames with tubes of light; between the floors, concrete and cables.
    fn seam(&self, p: &mut Paint, at: f32, upright: bool, seed: i32, m: &Moment) {
        let (w, h) = p.size();
        let half = h * 0.085;
        let [a, b] = self.c;
        let (lo, hi) = if upright { ((at - half, 0.0), (at + half, h)) } else { ((0.0, at - half), (w, at + half)) };
        p.map_rect(lo, hi, |x, y, _| {
            let (u, v) = if upright { ((x - at) / half, y / h) } else { ((y - at) / half, x / h) };
            if u.abs() > 0.88 {
                return if (v * 9.0 + u.signum() * 0.25).rem_euclid(1.0) < 0.5 { hex(0xE0B020) } else { hex(0x14141C) };
            }
            let c = scale(hex(0x30344A), 0.75 + 0.35 * noise2(x / h * 40.0, y / h * 40.0));
            // Three tubes; a light runs along them with the beat.
            let t = [-0.5, 0.0, 0.5].iter().map(|o| (u - o).abs()).fold(1.0, f32::min);
            let run = smoothstep(0.25, 0.0, ((v * 1.2 - m.g.beat * 0.5 + seed as f32 * 0.3).rem_euclid(1.0) - 0.5).abs());
            let tone = if u.abs() < 0.25 { b } else { a };
            if t < 0.045 { mix(tone, WHITE, 0.25 + 0.6 * run) } else { light(c, tone, (0.30 + 0.5 * run) * (1.0 - t * 5.0).max(0.0)) }
        });
    }

    fn passer(&self, p: &mut Paint, x: f32, seed: i32, m: &Moment) {
        let (w, h) = p.size();
        p.eye = Eye { w, h, zoom: 1.0, pan: (0.0, 0.0), at: x / w.max(1.0), mirror: seed % 2 == 0 };
        match seed.rem_euclid(3) {
            0 => {
                for i in 0..4 {
                    // Raised hands, right before the lens.
                    let x = -0.42 + 0.28 * i as f32;
                    let top = 0.34 + 0.16 * hash2(i, seed) - 0.05 * (m.g.beat * PI + i as f32).sin().abs();
                    p.limb((x, 1.1), (x + 0.03, top), 0.060, 0.034, VOID, 1.0);
                    p.disc((x + 0.03, top - 0.030), 0.048, VOID, 1.0);
                    for k in 0..4 {
                        p.limb((x + 0.03, top - 0.03), (x - 0.02 + 0.033 * k as f32, top - 0.115), 0.013, 0.010, VOID, 1.0);
                    }
                    p.ring((x + 0.025, top + 0.08), 0.040, 0.014, self.c[(i % 2) as usize], 1.0);
                }
            }
            1 => truss(p, (0.0, -0.05), (0.10, 1.1), 0.075, hex(0x1C1E2C)),
            _ => {
                p.slab((-0.20, 0.16), (0.20, 1.1), 0.02, 1.0, |_, _| hex(0x0C0D14));
                for (y, r) in [(0.36, 0.12), (0.74, 0.17)] {
                    p.disc((0.0, y), r, hex(0x30344A), 1.0);
                    p.disc((0.0, y), r * 0.9, hex(0x08090E), 1.0);
                    p.disc((0.0, y), r * (0.36 + 0.08 * m.g.kick), hex(0x30344A), 1.0);
                }
            }
        }
    }

    /// A laser from the words to the dancer; pulses run along it.
    fn tie(&self, p: &mut Paint, s: &Set, to: P, m: &Moment) {
        let cap = s.l.cap * s.put.k;
        let [a, b] = self.c;
        for v in thread(s, to).windows(2) {
            let run = smoothstep(0.16, 0.0, ((v[0].1 - m.g.beat * 0.5).rem_euclid(1.0) - 0.5).abs());
            p.beam_px(v[0].0, v[1].0, 0.7 + 0.5 * run, cap * 0.12, mix(a, b, v[0].1), 0.45 + 0.30 * run);
            p.limb_px(v[0].0, v[1].0, 0.55 + 0.6 * run, 0.55 + 0.6 * run, mix(mix(a, b, v[0].1), WHITE, 0.35 + 0.5 * run), 0.95);
        }
    }

    fn write(&self, p: &mut Paint, s: &Set, m: &Moment) {
        let [a, b] = self.c;
        let cap = s.l.cap * s.put.k;
        let puts: Vec<Put> = vec![s.put; s.l.parts.len()];
        ground(p, s, &puts, VOID, mix(VOID, WHITE, 0.46));
        // Fine strokes suffer from colour fringes, so Hindi goes without them.
        let split = if s.l.joined { 0.0 } else { (cap * (0.016 + 0.035 * m.g.kick)).round() };
        let loose = (hash2(m.g.count as i32, 9) * CUTS) as i32;
        let slip = if s.l.joined { 0.0 } else { cap * 0.16 * m.g.kick.powi(2) * if m.g.count.is_multiple_of(4) { 1.0 } else if m.g.count % 4 == 2 { -1.0 } else { 0.0 } };
        for (i, q) in s.l.parts.iter().enumerate() {
            let since = (s.pos - q.last()) as f32;
            let first = (s.pos - q.start) as f32;
            if first < -0.08 {
                continue;
            }
            if first < 0.08 {
                // Slices arrive from both sides and lock as the voice comes in.
                let u = ((first + 0.08) / 0.14).clamp(0.0, 1.0);
                for n in -2..CUTS as i32 + 2 {
                    let side = if (n + i as i32) % 2 == 0 { 1.0 } else { -1.0 };
                    let dx = side * cap * (0.9 + hash2(n, i as i32)) * (1.0 - u).powi(2);
                    slice(q, p, s, n, dx, if u < 1.0 { mix(if side > 0.0 { a } else { b }, WHITE, u) } else { WHITE }, (0.35 + 0.65 * u) * s.alpha);
                }
                continue;
            }
            if split > 0.0 {
                q.draw(p, s.put.by(-split, 0.0), s.pos, |d, old| light(old, a, 0.9 * d.ink(0.0) * s.alpha));
                q.draw(p, s.put.by(split, 0.0), s.pos, |d, old| light(old, b, 0.9 * d.ink(0.0) * s.alpha));
            }
            let hot = 1.0 - smoothstep(0.10, 0.5, since);
            q.draw(p, s.put, s.pos, |d, old| {
                if slip.abs() > 1.0 && (d.v * CUTS).floor() as i32 == loose {
                    return old;
                }
                let on = smoothstep(-0.03, 0.03, d.since);
                mix(old, clearer(s, mix(WHITE, b, 0.30 * hot)), d.ink(0.0) * on * s.alpha)
            });
            if slip.abs() > 1.0 {
                slice(q, p, s, loose, slip, WHITE, s.alpha);
            }
        }
    }

    fn leave(&self, p: &mut Paint, s: &Set, u: f32, _m: &Moment) {
        // Every column of pixels falls at its own moment.
        let [a, b] = self.c;
        let far = s.l.cap * 2.4;
        let fall = |x: f32| {
            let late = 0.45 * hash2((x / 2.0).floor() as i32 + s.seed, 4);
            let v = ((u - late) / 0.55).max(0.0);
            v * v * far
        };
        let fade = (1.0 - smoothstep(0.45, 1.0, u)) * s.alpha;
        for q in s.l.parts.iter().filter(|q| q.start <= s.pos) {
            q.warp(p, s.put, s.pos, far, |x, y| (x, y - fall(x)), |d, old| {
                let k = (fall(d.x) / (far * 0.3)).min(1.0);
                mix(old, mix(WHITE, if hash2((d.x / 2.0) as i32, 8) > 0.5 { a } else { b }, k), d.ink(0.0) * fade)
            });
        }
    }

    fn bar(&self, p: &mut Paint, a: P, b: P, u: f32, m: &Moment) {
        let c = self.c;
        let bars = &m.g.bars;
        let long = b.0 - a.0;
        p.map_rect((a.0, a.1 - 4.0), (b.0, a.1 + 3.0), |x, y, old| {
            if (x as i32) % 3 == 0 {
                return old;
            }
            let v = (x - a.0) / long;
            let now = (v - u).abs() * long < 2.0;
            let tall = if now { 3.5 } else if v < u { 0.7 + 2.6 * bars[((v * 60.0) as usize).min(63)] } else { 0.6 };
            if (y - a.1).abs() < tall { if now { WHITE } else if v < u { mix(c[0], c[1], v) } else { hex(0x3A3F52) } } else { old }
        });
    }
}

#[cfg(test)]
mod tests {
    use super::{super::film::rules, Pulse};

    rules!("pulse", Pulse::new);
}
