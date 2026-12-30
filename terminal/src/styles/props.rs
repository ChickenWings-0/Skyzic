//! Things that several films need: lights, crowds, loudspeakers, a town at night,
//! and the thread that ties words to a figure.

use super::{
    couple::{P, lerp},
    film::{Hero, Moment, Set},
    paint::{Paint, light},
    place::Shot,
    shape::Type,
};
use crate::renderer::{Rgb, hash2, hex, mix, scale, smoothstep};
use std::f32::consts::{PI, TAU};

const INK: Rgb = hex(0x060509);

/// A Latin font with the clearest letters there are for Hindi and Punjabi.
pub fn face(latin: &'static [u8]) -> Type {
    Type::new(latin, include_bytes!("../../assets/fonts/Mukta-ExtraBold.ttf")).and_gurmukhi(include_bytes!("../../assets/fonts/MuktaMahee-ExtraBold.ttf"))
}

pub const fn shot(x: f32, y: f32, zoom: f32) -> Shot {
    Shot { at: (x, y), zoom }
}

pub fn pick<T: Copy>(v: &[T], k: i32) -> T {
    v[k.rem_euclid(v.len() as i32) as usize]
}

/// How far prop `k` has arrived: they drop in one after another, on half beats.
pub fn enter(m: &Moment, k: f32) -> f32 {
    let u = (m.age * m.g.bpm / 60.0 - k * 0.5 + 0.8).clamp(0.0, 1.0) - 1.0;
    1.0 + 2.7 * u * u * u + 1.7 * u * u
}

/// Let the light of a film lean towards mood `want`.
pub fn lean(mood: &mut [f32], want: usize, dt: f32) {
    for (i, v) in mood.iter_mut().enumerate() {
        *v += ((i == want) as i32 as f32 - *v) * (1.0 - (-dt * 0.5).exp());
    }
}

/// Colours of several moods, mixed by their shares.
pub fn tones<const N: usize>(moods: &[[Rgb; N]], share: &[f32]) -> [Rgb; N] {
    std::array::from_fn(|n| std::array::from_fn(|i| moods.iter().zip(share).map(|(t, k)| t[n][i] * k).sum()))
}

/// Darkness on the ground under something.
pub fn shadow(p: &mut Paint, (x, y): P, r: f32, k: f32) {
    p.patch((x - r, y - r * 0.2), (x + r, y + r * 0.2), |i, j, c| scale(c, 1.0 - k * (1.0 - ((i - x) / r).powi(2) - ((j - y) / (r * 0.18)).powi(2)).max(0.0)));
}

pub fn stars(p: &mut Paint, m: &Moment, low: f32, n: i32, c: Rgb) {
    let (a, b) = p.eye.span();
    for i in 0..n {
        let r = |k| hash2(i, k + 40);
        let at = (a + (b - a) * r(1), low * r(2) * r(2).sqrt());
        p.disc(at, 0.002, c, 0.30 + 0.50 * (m.t * (0.6 + r(3)) + r(4) * 9.0).sin().abs());
    }
}

/// Light from `a` to `b` that widens from `w.0` to `w.1`.
pub fn cone(p: &mut Paint, a: P, b: P, w: P, c: Rgb, k: f32) {
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let len2 = (dx * dx + dy * dy).max(1e-6);
    let far = w.0.max(w.1);
    p.patch((a.0.min(b.0) - far, a.1.min(b.1) - far), (a.0.max(b.0) + far, a.1.max(b.1) + far), |x, y, old| {
        let (px, py) = (x - a.0, y - a.1);
        let u = (px * dx + py * dy) / len2;
        if !(0.0..1.0).contains(&u) {
            return old;
        }
        let d = (px * dy - py * dx).abs() / len2.sqrt() / (w.0 + (w.1 - w.0) * u);
        light(old, c, k * (1.0 - d * d).max(0.0) * (1.0 - 0.8 * u))
    });
}

/// Rows of heads seen from behind, all across the window. `up` is the share that
/// holds a hand up, `x0` and `x1` where they stand.
#[allow(clippy::too_many_arguments)]
pub fn heads(p: &mut Paint, m: &Moment, y: f32, size: f32, (x0, x1): P, c: Rgb, rim: Rgb, up: f32) {
    let step = size * 2.1;
    for i in (x0 / step).floor() as i32..(x1 / step).ceil() as i32 {
        let r = |k| hash2(i * 7 + (y * 90.0) as i32, k);
        let hop = size * 0.5 * ((m.g.beat + r(2) * 0.25) * PI).sin().abs();
        let at = ((i as f32 + 0.35 + 0.3 * r(1)) * step, y - size * 0.8 * r(3) - hop);
        p.limb((at.0, at.1 + size * 2.4), (at.0, at.1 + size * 9.0), size * 1.7, size * 1.9, c, 1.0);
        p.disc((at.0, at.1 - size * 0.12), size * 1.02, rim, 0.8);
        p.disc(at, size, c, 1.0);
        if r(4) < up {
            let s = if r(5) > 0.5 { 1.0 } else { -1.0 };
            let top = (at.0 + s * size * (2.0 + 0.6 * (m.g.beat * PI + r(6) * 3.0).sin()), at.1 - size * 2.8);
            p.limb((at.0 + s * size * 1.3, at.1 + size * 2.0), top, size * 0.5, size * 0.36, c, 1.0);
            p.disc(top, size * 0.45, c, 1.0);
        }
    }
}

/// A loudspeaker that moves with the bass.
pub fn speaker(p: &mut Paint, c: P, r: f32, push: f32, tone: Rgb) {
    p.disc(c, r, hex(0x8A8C98), 1.0);
    p.oval(c, (r * 0.92, r * 0.92), 0.0, 1.0, |u, v| {
        let d = u.hypot(v);
        let ring = if d > 0.84 { 0.30 } else { 0.10 + 0.24 * (1.0 - d) + 0.05 * (d * 40.0).sin() };
        mix([ring; 3], tone, 0.12 * (1.0 - v) + 0.25 * push * (1.0 - d))
    });
    p.disc(c, r * (0.41 + 0.10 * push), hex(0x3C3C48), 1.0);
    p.disc((c.0 - r * 0.10, c.1 - r * 0.11), r * (0.18 + 0.04 * push), hex(0x8A8A9A), 0.8);
}

/// Houses along `base` with lit windows, some of them playing the spectrum.
#[allow(clippy::too_many_arguments)]
pub fn town(p: &mut Paint, m: &Moment, base: f32, high: f32, wide: f32, tone: Rgb, lamp: Rgb, lit: f32) {
    let (a, b) = p.eye.span();
    let bars = &m.g.bars;
    let seed = (wide * 1000.0) as i32;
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
        let on = hash2(n * 7 + cu as i32, cv as i32 + 5) < 0.20 + 0.50 * level * smoothstep(base, top, y);
        if pane && on { mix(tone, lamp, lit * (0.6 + 0.4 * hash2(cv as i32, n))) } else { scale(tone, 1.0 + 0.25 * hash2(n, 1)) }
    });
}

/// A string of bulbs or pennants from `a` to `b`: calls `each(at, i)`.
pub fn hang(a: P, b: P, sag: f32, n: i32, mut each: impl FnMut(P, i32)) {
    for i in 0..=n {
        let u = i as f32 / n as f32;
        each((a.0 + (b.0 - a.0) * u, a.1 + (b.1 - a.1) * u + sag * 4.0 * u * (1.0 - u)), i);
    }
}

#[allow(clippy::too_many_arguments)]
pub fn bulbs(p: &mut Paint, m: &Moment, a: P, b: P, sag: f32, n: i32, tone: &[Rgb], r: f32) {
    let mut last = a;
    hang(a, b, sag, n, |q, i| {
        p.line(last, q, 0.004, INK, 0.9);
        last = q;
        let v = m.g.bars[(i * 5 % 60) as usize];
        let c = pick(tone, i);
        p.glow((q.0, q.1 + r), r * 4.5, c, 0.22 + 0.40 * v);
        p.disc((q.0, q.1 + r), r, mix(c, [1.0; 3], 0.25 + 0.5 * v), 1.0);
    });
}

/// Pennants of every colour on a string.
#[allow(clippy::too_many_arguments)]
pub fn bunting(p: &mut Paint, m: &Moment, a: P, b: P, sag: f32, n: i32, tone: &[Rgb], r: f32) {
    let mut last = a;
    hang(a, b, sag, n, |q, i| {
        p.line(last, q, 0.004, INK, 0.7);
        last = q;
        let s = r * 0.35 * (m.t * 2.3 + i as f32 * 0.9).sin();
        p.poly(&[(q.0 - r * 0.8, q.1), (q.0 + r * 0.8, q.1), (q.0 + s, q.1 + r * 2.0)], pick(tone, i), 1.0);
    });
}

/// A microphone in the right hand, if that hand is at the mouth.
pub fn mic(p: &mut Paint, h: &Hero) {
    let hand = h.body.hands[1];
    if !(-0.80..-0.68).contains(&hand.1) || (hand.0 - h.body.hip.0).abs() > 0.13 {
        return;
    }
    let to = |q: P| (h.at.0 + q.0 * h.size, h.at.1 + q.1 * h.size);
    let tip = to((hand.0 - 0.050, hand.1 - 0.062));
    p.limb(to((hand.0 + 0.012, hand.1 + 0.030)), tip, 0.010 * h.size, 0.013 * h.size, hex(0x1A1A22), 1.0);
    p.disc(tip, 0.026 * h.size, INK, 1.0);
    p.disc(tip, 0.021 * h.size, hex(0xC9CCD6), 1.0);
    p.disc((tip.0 - 0.006 * h.size, tip.1 - 0.007 * h.size), 0.008 * h.size, [1.0; 3], 1.0);
}

/// Steam or smoke rising from `at`.
pub fn steam(p: &mut Paint, at: P, m: &Moment, size: f32, c: Rgb, k: f32) {
    for i in 0..9 {
        let u = (m.t * 0.14 + i as f32 / 9.0).fract();
        let x = at.0 + size * 0.22 * (u * 5.0 + m.t * 0.5).sin() * u;
        p.puff((x, at.1 - size * u), size * (0.10 + 0.16 * u), c, k * (1.0 - u) * smoothstep(0.0, 0.2, u) * (0.6 + 0.6 * m.g.bass));
    }
}

/// The way from under some words to a figure, as far as it has grown since they
/// began: places in pixels with the share of the way.
pub fn thread(s: &Set, to: P) -> Vec<(P, f32)> {
    let Some(last) = s.l.rows.last() else { return Vec::new() };
    let go = smoothstep(0.0, 0.9, (s.pos - s.l.parts.first().map_or(0.0, |q| q.start)) as f32);
    if go <= 0.0 {
        return Vec::new();
    }
    let cap = s.l.cap * s.put.k;
    let y = last[3] + s.l.cap * 0.30;
    let (a, b) = (s.put.out((last[0], y)), s.put.out((last[1], y)));
    // Leave from the end that is closer to the figure.
    let (a, b) = if (a.0 - to.0).abs() < (b.0 - to.0).abs() { (b, a) } else { (a, b) };
    let far = (to.0 - b.0) * 1.15;
    let bow = |u: f32| {
        let (p1, end) = ((b.0 + far * 0.55, b.1 + cap * 0.9), (b.0 + far, to.1));
        lerp(lerp(b, p1, u), lerp(p1, end, u), u)
    };
    (0..=24).map(|i| i as f32 / 24.0).take_while(|u| *u <= go).map(|u| (if u < 0.45 { lerp(a, b, u / 0.45) } else { bow((u - 0.45) / 0.55) }, u)).collect()
}

/// A wheel of spokes or bulbs: `each(place, angle, i)` for `n` places on a circle.
pub fn around(c: P, r: P, n: i32, turn: f32, mut each: impl FnMut(P, f32, i32)) {
    for i in 0..n {
        let a = i as f32 / n as f32 * TAU + turn;
        each((c.0 + a.cos() * r.0, c.1 + a.sin() * r.1), a, i);
    }
}
