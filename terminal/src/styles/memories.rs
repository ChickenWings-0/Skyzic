//! Twenty-four more moments for style 3. They share the puppets, skies and
//! plants of `scenery`.

use super::{
    couple::{Cast, Eye, LEG, Light, P, Pen, Pose, Stand, Who, add, lerp, stride, turn},
    scenery::{Hour, Moment, birds, canopy, flowers, grass, heart, hills, light, nestled, person, petals, sky},
};
use crate::{
    beat_detector::SPECTRUM,
    renderer::{fbm, hash2, noise2, smoothstep},
};
use std::f32::consts::{PI, TAU};

/// Feet of someone standing, and a hip that goes with them.
const STAND: [P; 2] = [(0.050, -0.022), (-0.040, -0.022)];
const HIP: P = (0.0, -LEG * 2.0 - 0.010);
/// Lit from above, for rooms and nights.
const LAMP: Light = Light { from: (0.1, -1.0), fill: 0.95, rim: 0.8 };

fn standing(hands: [P; 2], lean: f32, nod: f32, wind: f32, m: &Moment) -> Pose {
    Pose { hip: add(HIP, (0.0, 0.003 * (m.t * 1.8).sin())), lean, nod, feet: STAND, hands, wind, flutter: m.t }
}

/// On a chair or a bench; the origin is where the hip rests.
fn seated(hands: [P; 2], lean: f32, nod: f32, wind: f32, m: &Moment) -> Pose {
    Pose { hip: (0.0, 0.0), lean, nod, feet: [(0.25, 0.225), (0.21, 0.230)], hands, wind, flutter: m.t }
}

/// On the ground with knees drawn up.
fn resting(hands: [P; 2], lean: f32, nod: f32, wind: f32, m: &Moment) -> Pose {
    Pose { hip: (0.0, -0.050), lean, nod, feet: [(0.330, -0.022), (0.275, -0.022)], hands, wind, flutter: m.t }
}

/// A place in the scene, as someone standing at `at` sees it.
fn reach(p: P, at: P, size: f32, face: f32) -> P {
    ((p.0 - at.0) / size * face, (p.1 - at.1) / size)
}

fn shadow(pen: &mut Pen, at: P, wide: f32) {
    pen.patch((at.0 - wide, at.1 - 0.02), (at.0 + wide, at.1 + 0.03), |x, y, old| {
        old * (1.0 - 0.55 * (1.0 - ((x - at.0) / wide).powi(2) - ((y - at.1) / 0.020).powi(2)).max(0.0))
    });
}

fn stars(pen: &mut Pen, m: &Moment, low: f32, n: i32) {
    let (a, b) = pen.eye.span();
    for i in 0..n {
        let p = (a + (b - a) * m.r(i, 201), low * m.r(i, 202));
        let blink = 0.55 + 0.45 * (m.t * (0.7 + m.r(i, 203)) + i as f32).sin();
        pen.disc(p, 0.0022 + 0.003 * m.r(i, 204), 0.98, blink * 0.9);
    }
}

fn night(pen: &mut Pen, top: f32, low: f32, horizon: f32) {
    pen.wash(|x, y, _| {
        let u = (y / horizon).clamp(0.0, 1.0);
        top + (low - top) * u.powf(1.6) + 0.05 * smoothstep(0.5, 0.8, fbm(x * 1.2, y * 4.0, 2))
    });
}

fn bokeh(pen: &mut Pen, m: &Moment, low: f32, high: f32, n: i32) {
    let (a, b) = pen.eye.span();
    for i in 0..n {
        let p = (a + (b - a) * m.r(i, 211), high + (low - high) * m.r(i, 212));
        let level = m.bars[(i as usize * 5) % SPECTRUM].min(1.0);
        pen.disc(p, 0.018 + 0.040 * m.r(i, 213), 0.85, 0.12 + 0.28 * level);
    }
}

/// A row of houses or towers, some windows lit.
fn skyline(pen: &mut Pen, m: &Moment, base: f32, high: f32, go: f32, tone: f32, lit: f32) {
    let (a, b) = pen.eye.span();
    let wide = 0.125;
    let first = ((a + go) / wide).floor() as i32;
    for i in first..first + ((b - a) / wide) as i32 + 2 {
        let x = i as f32 * wide - go;
        let top = base - high * (0.35 + 0.65 * hash2(i, 221));
        pen.poly(&[(x, base), (x, top), (x + wide * 0.94, top), (x + wide * 0.94, base)], tone, 1.0);
        if hash2(i, 222) > 0.6 {
            pen.poly(&[(x, top), (x + wide * 0.47, top - 0.045), (x + wide * 0.94, top)], tone, 1.0);
        }
        let floors = ((base - top) / 0.050) as i32;
        for f in 0..floors {
            for k in 0..3 {
                if hash2(i * 31 + f * 7 + k, 223) > 0.52 {
                    let p = (x + wide * (0.20 + 0.27 * k as f32), top + 0.022 + f as f32 * 0.050);
                    let glow = 0.75 + 0.25 * (m.t * 0.6 + hash2(i + f, k) * 9.0).sin();
                    pen.poly(&[p, (p.0 + 0.015, p.1), (p.0 + 0.015, p.1 + 0.021), (p.0, p.1 + 0.021)], lit, glow);
                }
            }
        }
    }
}

/// Everything outside a window with round corners.
fn wall(pen: &mut Pen, mid: P, half: P, tone: impl Fn(f32, f32) -> f32 + Sync) {
    let k = pen.eye.len(1.0);
    let r = 0.05;
    pen.wash(|x, y, old| {
        let q = ((x - mid.0).abs() - half.0 + r, (y - mid.1).abs() - half.1 + r);
        let d = q.0.max(0.0).hypot(q.1.max(0.0)) + q.0.max(q.1).min(0.0) - r;
        let a = (d * k + 0.5).clamp(0.0, 1.0);
        let frame = 1.0 - smoothstep(0.012, 0.022, d);
        old + (tone(x, y) + (0.80 - tone(x, y)) * frame - old) * a
    });
}

fn two(pen: &mut Pen, l: Light, f: impl FnOnce(&mut Cast, &Eye)) {
    let e = pen.eye;
    let mut c = Cast::new();
    f(&mut c, &e);
    c.show(pen, l);
}

// ---- nights and cities

pub fn rooftop(pen: &mut Pen, m: &Moment) {
    night(pen, 0.07, 0.42, 0.75);
    stars(pen, m, 0.50, 60);
    let moon = (-0.06, 0.300);
    pen.glow(moon, 0.42, 0.55 + 0.15 * m.bass);
    pen.disc(moon, 0.175, 0.95, 1.0);
    for (x, y, r) in [(-0.07, -0.05, 0.035), (0.05, 0.03, 0.045), (-0.03, 0.09, 0.022)] {
        pen.disc((moon.0 + x, moon.1 + y), r, 0.84, 0.8);
    }
    let u = (m.t * 0.42).fract() * 2.2;
    if u < 1.0 {
        let p = (0.55 - 0.75 * u, 0.05 + 0.22 * u);
        pen.line(p, (p.0 + 0.13, p.1 - 0.038), 0.006, 0.99, (u * PI).sin());
    }
    skyline(pen, m, 0.86, 0.34, 0.0, 0.17, 0.80);
    pen.land(|_| 0.795, |x, y, d| if d < 0.022 { 0.50 } else { 0.14 + 0.05 * (((x * 14.0 + ((y * 26.0).floor() % 2.0) * 0.5).rem_euclid(1.0) - 0.5).abs() > 0.46) as i32 as f32 });
    nestled(pen, m, (0.0, 0.815), 0.44, Light { from: (-0.05, -0.8), fill: 0.80, rim: 0.95 });
    // A cat keeps them company.
    let c = (-0.42, 0.800);
    let tail = 0.03 * (m.t * 2.2).sin();
    pen.blob(&[(c.0 - 0.032, c.1), (c.0 - 0.030, c.1 - 0.060), (c.0, c.1 - 0.088), (c.0 + 0.030, c.1 - 0.050), (c.0 + 0.036, c.1)], 0.05, 1.0);
    pen.disc((c.0, c.1 - 0.100), 0.024, 0.05, 1.0);
    for s in [-1.0, 1.0] {
        pen.poly(&[(c.0 + s * 0.022, c.1 - 0.108), (c.0 + s * 0.020, c.1 - 0.138), (c.0 + s * 0.004, c.1 - 0.118)], 0.05, 1.0);
    }
    pen.path(&[(c.0 + 0.03, c.1 - 0.01), (c.0 + 0.065, c.1 - 0.02), (c.0 + 0.075 + tail, c.1 - 0.065)], 0.011, 0.05, 1.0);
}

pub fn fireworks(pen: &mut Pen, m: &Moment) {
    night(pen, 0.07, 0.34, 0.80);
    stars(pen, m, 0.55, 30);
    let (a, b) = pen.eye.span();
    for i in 0..6 {
        let clock = m.t * 0.42 + i as f32 * 0.37;
        let (n, u) = (clock.floor() as i32, clock.fract());
        let r = |k| hash2(n * 7 + i * 31, k);
        let p = (a + (b - a) * (0.08 + 0.84 * r(231)), 0.10 + 0.30 * r(232));
        if u < 0.22 {
            // On its way up.
            let q = u / 0.22;
            let y = 0.8 + (p.1 - 0.8) * (1.0 - (1.0 - q) * (1.0 - q));
            pen.line((p.0, y), (p.0, y + 0.04), 0.005, 0.95, 0.9);
            continue;
        }
        let q = (u - 0.22) / 0.78;
        let open = 1.0 - (1.0 - q).powi(3);
        let size = 0.16 + 0.13 * r(233);
        let fade = (1.0 - q * q).powf(1.3) * smoothstep(0.0, 0.08, q);
        pen.glow(p, size * 2.0, 0.60 * fade);
        let hearts = r(234) > 0.55;
        for k in 0..26 {
            let t = k as f32 / 26.0 * TAU;
            let d = if hearts {
                (0.90 * t.sin().powi(3), -(0.80 * t.cos() - 0.31 * (2.0 * t).cos() - 0.12 * (3.0 * t).cos() - 0.06 * (4.0 * t).cos()))
            } else {
                (t.cos(), t.sin())
            };
            let far = |z: f32| (p.0 + d.0 * size * z, p.1 + d.1 * size * z + 0.07 * q * q);
            pen.line(far(open * if hearts { 0.90 } else { 0.62 }), far(open), 0.0085, 0.98, fade);
            if !hearts && k % 2 == 0 {
                pen.disc(far(open * 0.45), 0.007, 0.90, fade);
            }
        }
    }
    skyline(pen, m, 0.80, 0.15, 0.0, 0.13, 0.70);
    let hill = |x: f32| 0.835 - 0.045 * (x * 1.5).cos();
    pen.land(hill, |x, _, d| 0.12 + 0.07 * noise2(x * 44.0, d * 60.0));
    grass(pen, m, hill, a, b, 60, 0.045, 0.07, 0.0);
    nestled(pen, m, (0.0, hill(0.0) + 0.030), 0.43, Light { from: (-0.1, -0.8), fill: 0.80, rim: 0.95 });
}

pub fn pier(pen: &mut Pen, m: &Moment) {
    night(pen, 0.08, 0.46, 0.52);
    stars(pen, m, 0.44, 55);
    hills(pen, 5.0 + m.seed as f32, 0.52, 0.13, 1.6, 0.17, 0.04);
    let moon = (-0.30, 0.21);
    pen.glow(moon, 0.26, 0.50);
    pen.disc(moon, 0.062, 0.98, 1.0);
    pen.water(0.52, m.t * 0.8, 0.45 + 0.4 * m.bass, |x, d| 0.7 * (-((x - moon.0) / (0.05 + d * 0.30)).powi(2)).exp());
    // Planks running out into the lake.
    let deck = |y: f32| 0.16 + (y - 0.76) * 1.5;
    pen.patch((-0.9, 0.76), (0.9, 1.05), |x, y, old| {
        let a = ((deck(y) - (x - 0.02).abs()) * 160.0).clamp(0.0, 1.0);
        let gap = ((y - 0.76).sqrt() * 17.0).fract();
        old + (if gap < 0.13 { 0.08 } else { 0.40 + 0.14 * noise2(x * 8.0, y * 60.0) } - old) * a
    });
    for (x, y) in [(-0.165, 0.80), (0.205, 0.80), (-0.33, 0.92), (0.37, 0.92)] {
        pen.line((x, y - 0.09), (x, y + 0.07), 0.030, 0.10, 1.0);
        pen.line((x - 0.004, y - 0.095), (x + 0.004, y - 0.095), 0.026, 0.62, 1.0);
    }
    nestled(pen, m, (0.02, 0.845), 0.42, Light { from: (-0.3, -0.6), fill: 0.82, rim: 0.95 });
    let (a, b) = pen.eye.span();
    for i in 0..22 {
        let p = (a + (b - a) * m.r(i, 241) + 0.05 * (m.t * 0.6 + i as f32 * 2.0).sin(), 0.44 + 0.42 * m.r(i, 242) + 0.03 * (m.t * 0.9 + i as f32).cos());
        let on = (m.t * (0.9 + m.r(i, 243)) + i as f32 * 1.7).sin().max(0.0);
        pen.glow(p, 0.040, 0.60 * on);
        pen.disc(p, 0.006, 0.99, on);
    }
}

pub fn ferris(pen: &mut Pen, m: &Moment) {
    night(pen, 0.10, 0.52, 0.95);
    stars(pen, m, 0.6, 26);
    skyline(pen, m, 1.02, 0.24, 0.0, 0.15, 0.72);
    let hub = (-0.34, 0.52);
    let turn_by = m.t * 0.16;
    for r in [0.56, 0.50] {
        pen.ring(hub, r, 0.008, 0.62, 0.9);
    }
    for i in 0..16 {
        let a = turn_by + i as f32 * TAU / 16.0;
        let p = add(hub, turn((0.56, 0.0), a));
        pen.line(hub, p, 0.0035, 0.45, 0.7);
        let level = m.bars[(i * 3) as usize % SPECTRUM].min(1.0);
        pen.glow(p, 0.05 + 0.03 * level, 0.30 + 0.40 * level);
        pen.disc(p, 0.009, 0.99, 1.0);
        let q = (p.0, p.1 + 0.045);
        pen.blob(&[(q.0 - 0.034, q.1 - 0.018), (q.0, q.1 - 0.030), (q.0 + 0.034, q.1 - 0.018), (q.0 + 0.026, q.1 + 0.028), (q.0 - 0.026, q.1 + 0.028)], 0.70, 1.0);
    }
    // Their cabin, close by.
    let sway = 0.030 * (m.t * 1.2).sin();
    let top = (0.02, 0.115);
    let to = |x: f32, y: f32| add(top, turn((x, y), sway));
    pen.line(to(0.0, -0.20), to(0.0, 0.02), 0.022, 0.08, 1.0);
    pen.poly(&[to(-0.30, 0.13), to(0.30, 0.13), to(0.30, 0.62), to(-0.30, 0.62)], 0.24, 0.55);
    let hold = to(0.0, 0.455);
    let size = 0.56;
    two(pen, Light { from: (-0.5, -0.4), fill: 0.95, rim: 0.85 }, |c, e| {
        for (who, x, face, k) in [(Who::Boy, -0.205, 1.0, 1.0), (Who::Girl, 0.205, -1.0, 0.95)] {
            let at = to(x, 0.565);
            let s = size * k;
            let hand = reach(hold, at, s, face);
            person(c, e, who, seated([hand, add(hand, (0.0, 0.015))], 0.10, 0.06, 0.05, m), at, s, face);
        }
    });
    for x in [-0.30, 0.30] {
        pen.line(to(x, 0.13), to(x, 0.62), 0.020, 0.08, 1.0);
        pen.line(to(x, 0.13), to(x, 0.62), 0.009, 0.85, 1.0);
    }
    let shell = [to(-0.335, 0.555), to(0.0, 0.548), to(0.335, 0.555), to(0.315, 0.735), to(0.20, 0.815), to(-0.20, 0.815), to(-0.315, 0.735)];
    pen.blob(&shell, 0.62, 1.0);
    pen.path(&[to(-0.325, 0.562), to(0.0, 0.556), to(0.325, 0.562)], 0.018, 0.95, 1.0);
    heart(pen, to(0.0, 0.685), 0.055, 0.97, 1.0);
    pen.blob(&[to(-0.345, 0.150), to(-0.22, 0.045), to(0.0, 0.0), to(0.22, 0.045), to(0.345, 0.150), to(0.0, 0.132)], 0.80, 1.0);
    for i in 0..7 {
        let x = -0.30 + 0.10 * i as f32;
        pen.disc(to(x, 0.152 - 0.012 * (1.0 - (x / 0.30).powi(2))), 0.011, 0.99, 0.6 + 0.4 * m.bars[(i * 6) as usize % SPECTRUM].min(1.0));
    }
}

pub fn call(pen: &mut Pen, m: &Moment) {
    // Two houses, two windows, one long call.
    night(pen, 0.07, 0.36, 0.9);
    stars(pen, m, 0.6, 40);
    pen.disc((-0.02, 0.13), 0.045, 0.96, 1.0);
    pen.disc((0.012, 0.118), 0.040, 0.10, 1.0);
    skyline(pen, m, 1.02, 0.30, 0.0, 0.12, 0.45);
    let size = 0.60;
    for (who, x, face) in [(Who::Boy, -0.345, 1.0), (Who::Girl, 0.345, -1.0)] {
        pen.poly(&[(x - 0.235, 1.1), (x - 0.235, 0.20), (x + 0.235, 0.20), (x + 0.235, 1.1)], 0.17, 1.0);
        pen.poly(&[(x - 0.275, 0.21), (x, 0.055), (x + 0.275, 0.21)], 0.10, 1.0);
        pen.poly(&[(x - 0.165, 0.77), (x - 0.165, 0.29), (x + 0.165, 0.29), (x + 0.165, 0.77)], 0.05, 1.0);
        pen.poly(&[(x - 0.150, 0.76), (x - 0.150, 0.305), (x + 0.150, 0.305), (x + 0.150, 0.76)], 0.86, 1.0);
        let at = (x - face * 0.050, 0.72 + 0.30 * size);
        let lamp = 0.10 + 0.02 * (m.t * 1.5 + x).sin();
        two(pen, Light { from: (face, -0.4), fill: 0.98, rim: 0.5 }, |c, e| {
            let ear = (0.085, -0.875);
            person(c, e, who, standing([(0.16, -0.50), ear], 0.02, lamp, 0.05, m), at, size, face);
            let s = |p: P| (at.0 + p.0 * size * face, at.1 + p.1 * size);
            c.limb(e, s(add(ear, (0.004, 0.012))), s(add(ear, (-0.012, -0.055))), 0.009, 0.009, 0.10);
        });
        for s in [-1.0, 1.0] {
            let fold = 0.008 * (m.t * 1.1 + s).sin();
            pen.blob(&[(x + s * 0.155, 0.295), (x + s * 0.075, 0.295), (x + s * (0.105 + fold), 0.45), (x + s * (0.135 + fold), 0.60), (x + s * 0.158, 0.60)], 0.55, 1.0);
        }
        pen.poly(&[(x - 0.185, 0.80), (x - 0.185, 0.755), (x + 0.185, 0.755), (x + 0.185, 0.80)], 0.62, 1.0);
        pen.poly(&[(x - 0.236, 1.1), (x - 0.236, 0.80), (x + 0.236, 0.80), (x + 0.236, 1.1)], 0.17, 1.0);
        flowers(pen, m, |_| 0.758, x - 0.15, x + 0.15, 7, 0.0);
    }
    // Words on their way as hearts.
    for i in 0..5 {
        let u = (m.t * 0.22 + i as f32 / 5.0).fract();
        let p = lerp((-0.17, 0.44), (0.17, 0.44), u);
        heart(pen, (p.0, p.1 - 0.12 * (u * PI).sin()), 0.017 + 0.010 * (u * PI).sin(), 0.96, (u * PI).sin().powf(0.6));
    }
}

pub fn lantern(pen: &mut Pen, m: &Moment) {
    night(pen, 0.08, 0.40, 0.88);
    stars(pen, m, 0.6, 30);
    hills(pen, 2.0 + m.seed as f32, 0.86, 0.17, 1.4, 0.18, 0.05);
    let (a, b) = pen.eye.span();
    let draw = |pen: &mut Pen, x: f32, y: f32, s: f32, k: f32| {
        pen.glow((x, y), s * 4.0, 0.50 * k);
        pen.blob(&[(x - s * 0.62, y + s), (x - s * 0.95, y - s * 0.3), (x - s * 0.5, y - s * 1.15), (x + s * 0.5, y - s * 1.15), (x + s * 0.95, y - s * 0.3), (x + s * 0.62, y + s)], 0.92, k);
        pen.blob(&[(x - s * 0.35, y + s * 0.95), (x, y - s * 0.1), (x + s * 0.35, y + s * 0.95)], 0.99, k);
    };
    for i in 0..26 {
        let near = m.r(i, 251);
        let y = 0.92 - (m.r(i, 252) + m.t * (0.020 + 0.022 * near)).fract() * 1.0;
        let x = a + (b - a) * m.r(i, 253) + 0.02 * (m.t * 0.6 + i as f32).sin();
        draw(pen, x, y, 0.009 + 0.020 * near * near, smoothstep(0.92, 0.80, y));
    }
    let ground = |x: f32| 0.885 + 0.012 * (x * 3.0).sin();
    pen.land(ground, |x, _, d| 0.12 + 0.07 * noise2(x * 40.0, d * 60.0));
    // Theirs is still between their hands, and then it is not.
    let up = smoothstep(1.0, 3.4, m.age);
    let l = (0.0, 0.415 - 0.30 * up + 0.006 * (m.t * 2.0).sin());
    let size = 0.66;
    two(pen, Light { from: (0.0, -0.4), fill: 0.95, rim: 0.95 }, |c, e| {
        for (who, x, face, k) in [(Who::Boy, -0.185, 1.0, 1.0), (Who::Girl, 0.180, -1.0, 0.94)] {
            let (at, s) = ((x, ground(x) + 0.01), size * k);
            let h = (-face * 0.055, 0.455 - 0.02 * up);
            person(c, e, who, standing([reach((h.0, h.1 - 0.012), at, s, face), reach(h, at, s, face)], 0.03, -0.12 - 0.20 * up, 0.15, m), at, s, face);
        }
    });
    draw(pen, l.0, l.1, 0.075, 1.0);
    grass(pen, m, |x| ground(x) + 0.03, a, b, 50, 0.045, 0.08, 0.0);
}

pub fn proposal(pen: &mut Pen, m: &Moment) {
    let sun = (0.0, 0.40);
    sky(pen, m, 0.80, sun, 0.12);
    hills(pen, 4.0 + m.seed as f32, 0.84, 0.14, 1.5, 0.42, 0.10);
    let ground = 0.875;
    pen.land(|_| ground, |x, _, d| 0.20 + 0.10 * noise2(x * 40.0, d * 60.0));
    // A heart of flowers behind them.
    let spot = |t: f32, s: f32| (0.98 * s * t.sin().powi(3), 0.45 - s * (0.80 * t.cos() - 0.31 * (2.0 * t).cos() - 0.12 * (3.0 * t).cos() - 0.06 * (4.0 * t).cos()));
    for i in 0..70 {
        let t = i as f32 / 70.0 * TAU;
        let p = add(spot(t, 0.415), (0.022 * (m.r(i, 261) - 0.5), 0.022 * (m.r(i, 262) - 0.5)));
        pen.disc(p, 0.026, 0.16, 1.0);
    }
    for i in 0..56 {
        let t = i as f32 / 56.0 * TAU;
        let p = add(spot(t, 0.415), (0.030 * (m.r(i, 263) - 0.5), 0.030 * (m.r(i, 264) - 0.5)));
        let r = 0.013 + 0.010 * m.r(i, 265);
        pen.disc(p, r, [0.95, 0.68, 0.84][i as usize % 3], 1.0);
        pen.disc(p, r * 0.35, 0.35, 0.9);
    }
    shadow(pen, (0.0, ground + 0.012), 0.34);
    let size = 0.70;
    let ring = (0.015, 0.565);
    two(pen, Light { from: (0.0, -0.4), fill: 0.98, rim: 0.85 }, |c, e| {
        let at = (0.170, ground + 0.010);
        let s = size * 0.94;
        let gasp = 0.006 * (m.t * 2.4).sin();
        person(c, e, Who::Girl, standing([(0.095, -0.700 + gasp), (0.085, -0.715 + gasp)], 0.06, 0.16, 0.25, m), at, s, -1.0);
        let at = (-0.215, ground + 0.010);
        let hand = reach(ring, at, size, 1.0);
        let kneel = Pose { hip: (0.0, -0.262), lean: 0.02, nod: -0.22, feet: [(-0.215, -0.030), (0.165, -0.022)], hands: [add(hand, (0.0, 0.02)), hand], wind: 0.1, flutter: m.t };
        person(c, e, Who::Boy, kneel, at, size, 1.0);
    });
    let shine = 0.6 + 0.4 * (m.t * 3.0).sin();
    pen.glow((ring.0 + 0.012, ring.1 - 0.030), 0.07, 0.6 * shine);
    pen.ring((ring.0 + 0.012, ring.1 - 0.024), 0.013, 0.005, 0.99, 1.0);
    for k in 0..4 {
        let d = turn((0.035 * shine, 0.0), k as f32 * PI / 2.0 + 0.4);
        let p = (ring.0 + 0.012, ring.1 - 0.042);
        pen.line(p, add(p, d), 0.004, 0.99, shine);
    }
    petals(pen, m, 18, 0.95);
}

// ---- on the move

pub fn scooter(pen: &mut Pen, m: &Moment) {
    let sun = (0.40, 0.42);
    sky(pen, m, 0.72, sun, 0.11);
    let go = m.t * 0.42;
    skyline(pen, m, 0.80, 0.30, go * 0.22, 0.46, 0.80);
    skyline(pen, m, 0.80, 0.17, go * 0.55 + 3.0, 0.26, 0.86);
    pen.land(|_| 0.795, |_, _, d| if d < 0.014 { 0.74 } else { 0.40 - 0.5 * d });
    let (a, b) = pen.eye.span();
    let first = ((a + go) / 0.34).floor() as i32;
    for i in first..first + ((b - a) / 0.34) as i32 + 2 {
        let x = i as f32 * 0.34 - go;
        pen.line((x, 0.945), (x + 0.15, 0.945), 0.010, 0.86, 0.9);
    }
    let bob = 0.004 * (m.t * 9.0).sin();
    let o = (0.0, 0.905 + bob);
    let to = |x: f32, y: f32| (o.0 + x, o.1 + y);
    shadow(pen, (0.0, 0.912), 0.34);
    let spin = go / 0.072;
    let size = 0.62;
    let (bs, gs) = (to(0.020, -0.250), to(-0.130, -0.262));
    two(pen, light(sun, (0.0, 0.5), m), |c, e| {
        // She holds on tight.
        let waist = add(bs, (0.050, -0.100));
        let girl = Pose { hip: (0.0, 0.0), lean: 0.20, nod: -0.02, feet: [(0.210, 0.215), (0.180, 0.225)], hands: [reach(waist, gs, size * 0.94, 1.0), reach(add(waist, (0.012, 0.012)), gs, size * 0.94, 1.0)], wind: 1.25 + 0.2 * (m.t * 1.5).sin(), flutter: m.t * 1.6 };
        let boy = Pose { hip: (0.0, 0.0), lean: 0.06, nod: -0.02, feet: [(0.245, 0.235), (0.215, 0.240)], hands: [reach(to(0.225, -0.420), bs, size, 1.0), reach(to(0.215, -0.415), bs, size, 1.0)], wind: 0.8, flutter: m.t * 1.6 };
        person(c, e, Who::Boy, boy, bs, size, 1.0);
        person(c, e, Who::Girl, girl, gs, size * 0.94, 1.0);
    });
    for x in [-0.215, 0.245] {
        let p = to(x, -0.072);
        pen.disc(p, 0.076, 0.05, 1.0);
        pen.ring(p, 0.050, 0.010, 0.75, 1.0);
        for i in 0..3 {
            let d = turn((0.046, 0.0), spin + i as f32 * PI / 3.0);
            pen.line((p.0 - d.0, p.1 - d.1), add(p, d), 0.005, 0.70, 0.9);
        }
    }
    let body = [to(-0.300, -0.200), to(-0.200, -0.245), to(-0.020, -0.235), to(0.020, -0.120), to(0.120, -0.090), to(0.165, -0.200), to(0.195, -0.330), to(0.232, -0.330), to(0.240, -0.180), to(0.215, -0.075), to(0.120, -0.040), to(-0.100, -0.040), to(-0.120, -0.110), to(-0.215, -0.150), to(-0.300, -0.115)];
    pen.blob(&body.map(|p| add(p, (0.004, 0.006))), 0.05, 1.0);
    pen.blob(&body, 0.90, 1.0);
    pen.blob(&[to(-0.260, -0.205), to(-0.170, -0.222), to(-0.060, -0.200), to(-0.080, -0.150), to(-0.200, -0.165)], 0.58, 1.0);
    pen.line(to(-0.215, -0.250), to(0.030, -0.244), 0.022, 0.10, 1.0);
    pen.line(to(0.213, -0.325), to(0.205, -0.435), 0.014, 0.10, 1.0);
    pen.line(to(0.180, -0.440), to(0.228, -0.428), 0.013, 0.80, 1.0);
    pen.disc(to(0.236, -0.385), 0.024, 0.98, 1.0);
    pen.glow(to(0.30, -0.385), 0.12, 0.5);
    petals(pen, m, 8, 0.95);
}

pub fn balloon(pen: &mut Pen, m: &Moment) {
    let sun = (0.48, 0.62);
    sky(pen, m, 0.92, sun, 0.085);
    let go = m.t * 0.03;
    hills(pen, 7.0 + go, 0.96, 0.18, 1.3, 0.44, 0.10);
    hills(pen, 3.0 + go * 2.0, 1.00, 0.12, 2.3, 0.28, 0.06);
    let skin = |pen: &mut Pen, o: P, r: f32| {
        let at = |x: f32, y: f32| (o.0 + x * r, o.1 + y * r);
        let half = |w: f32| [at(0.0, -1.0), at(0.62 * w, -0.80), at(0.98 * w, -0.25), at(0.80 * w, 0.40), at(0.28 * w, 1.02), at(-0.28 * w, 1.02), at(-0.80 * w, 0.40), at(-0.98 * w, -0.25), at(-0.62 * w, -0.80)];
        pen.blob(&half(1.02), 0.05, 1.0);
        for (i, w) in [1.0, 0.74, 0.46, 0.17].into_iter().enumerate() {
            pen.blob(&half(w), [0.60, 0.93, 0.52, 0.97][i], 1.0);
        }
    };
    for (x, y, r, k) in [(-0.62, 0.30, 0.060, 0.5), (0.52, 0.22, 0.045, 0.9), (-0.40, 0.58, 0.034, 1.4)] {
        let o = (x + 0.02 * (m.t * 0.3 * k).sin(), y + 0.012 * (m.t * 0.7 * k).sin());
        skin(pen, o, r);
        pen.poly(&[(o.0 - r * 0.2, o.1 + r * 1.3), (o.0 + r * 0.2, o.1 + r * 1.3), (o.0 + r * 0.16, o.1 + r * 1.6), (o.0 - r * 0.16, o.1 + r * 1.6)], 0.12, 1.0);
    }
    let sway = 0.018 * (m.t * 0.8).sin();
    let o = (0.0, 0.215 + 0.010 * (m.t * 0.9).cos());
    let to = |x: f32, y: f32| add(o, turn((x, y), sway));
    skin(pen, o, 0.285);
    pen.glow(to(0.0, 0.33), 0.12, 0.45 + 0.35 * m.bass);
    for x in [-0.115, -0.04, 0.04, 0.115] {
        pen.line(to(x * 0.62, 0.285), to(x, 0.590), 0.004, 0.10, 1.0);
    }
    two(pen, light(sun, (0.0, 0.5), m), |c, e| {
        let size = 0.52;
        for (who, x, face, k) in [(Who::Boy, -0.070, 1.0, 1.0), (Who::Girl, 0.066, 1.0, 0.94)] {
            let at = to(x, 0.590 + 0.43 * size);
            let hands = if who == Who::Boy { [(0.10, -0.60), (-0.02, -0.50)] } else { [(0.12, -0.52), (0.23, -0.74 + 0.02 * (m.t * 3.0).sin())] };
            person(c, e, who, standing(hands, 0.04, -0.06, 0.45, m), at, size * k, face);
        }
    });
    let basket = [to(-0.140, 0.590), to(0.140, 0.590), to(0.118, 0.745), to(-0.118, 0.745)];
    pen.poly(&basket.map(|p| add(p, (0.0, 0.004))), 0.05, 1.0);
    pen.poly(&[to(-0.132, 0.594), to(0.132, 0.594), to(0.110, 0.738), to(-0.110, 0.738)], 0.50, 1.0);
    for i in 0..5 {
        let y = 0.622 + 0.024 * i as f32;
        pen.line(to(-0.122, y), to(0.122, y), 0.005, 0.24, 0.9);
    }
    pen.line(to(-0.138, 0.592), to(0.138, 0.592), 0.020, 0.88, 1.0);
    birds(pen, m, (0.24, 0.10), 4);
}

pub fn train(pen: &mut Pen, m: &Moment) {
    let sun = (0.16, 0.30);
    sky(pen, m, 0.56, sun, 0.085);
    let go = m.t * 0.55;
    hills(pen, 1.0 + go * 0.12, 0.56, 0.17, 1.2, 0.46, 0.10);
    hills(pen, 5.0 + go * 0.40, 0.60, 0.10, 2.0, 0.30, 0.07);
    pen.land(|_| 0.585, |x, _, d| 0.34 + 0.22 * noise2((x + go * 1.4) * 12.0, d * 40.0));
    // Poles rush past, the wire between them rising and falling.
    let (a, b) = pen.eye.span();
    let first = ((a + go * 1.6) / 0.9).floor() as i32;
    for i in first..first + ((b - a) / 0.9) as i32 + 2 {
        let x = i as f32 * 0.9 - go * 1.6;
        pen.line((x, 0.64), (x, 0.13), 0.014, 0.12, 1.0);
        let wire: Vec<P> = (0..=12).map(|k| (x + 0.075 * k as f32, 0.17 + 0.22 * (k as f32 / 12.0) * (1.0 - k as f32 / 12.0))).collect();
        pen.path(&wire, 0.004, 0.15, 0.9);
    }
    let rock = 0.003 * (m.t * 7.0).sin();
    wall(pen, (0.0, 0.365 + rock), (0.465, 0.265), |x, y| 0.16 + 0.05 * y + 0.03 * ((x * 11.0).rem_euclid(1.0) < 0.06) as i32 as f32);
    let size = 0.66;
    let seat = 0.735 + rock;
    for s in [-1.0f32, 1.0] {
        pen.blob(&[(s * 0.62, 1.02), (s * 0.60, 0.50), (s * 0.55, 0.42), (s * 0.485, 0.46), (s * 0.470, 0.72), (s * 0.25, 0.755), (s * 0.235, 0.82), (s * 0.27, 1.02)], 0.05, 1.0);
        pen.blob(&[(s * 0.62, 1.02), (s * 0.595, 0.505), (s * 0.55, 0.43), (s * 0.492, 0.47), (s * 0.478, 0.728), (s * 0.255, 0.763), (s * 0.243, 0.82), (s * 0.275, 1.02)], 0.48, 1.0);
    }
    let hold = (0.0, 0.640 + rock);
    two(pen, Light { from: (0.0, -0.4), fill: 0.95, rim: 0.85 }, |c, e| {
        for (who, x, face, k) in [(Who::Boy, -0.375, 1.0, 1.0), (Who::Girl, 0.370, -1.0, 0.95)] {
            let (at, s) = ((x, seat), size * k);
            let hand = reach((hold.0 - face * 0.03, hold.1), at, s, face);
            person(c, e, who, seated([add(hand, (-0.01, 0.0)), hand], 0.24, -0.02, 0.05, m), at, s, face);
        }
    });
    pen.poly(&[(-0.145, 0.660), (0.145, 0.660), (0.145, 0.684), (-0.145, 0.684)], 0.86, 1.0);
    pen.line((0.0, 0.684), (0.0, 1.0), 0.020, 0.30, 1.0);
    pen.poly(&[(0.075, 0.660), (0.115, 0.660), (0.110, 0.615), (0.080, 0.615)], 0.97, 1.0);
    petals(pen, m, 5, 0.95);
}

pub fn beach(pen: &mut Pen, m: &Moment) {
    let sun = (-0.16, 0.40);
    sky(pen, m, 0.47, sun, 0.10);
    pen.water(0.47, m.t * 1.2, 0.9 + 0.6 * m.bass, |x, d| 0.8 * (-((x - sun.0) / (0.08 + d * 0.5)).powi(2)).exp());
    let edge = |x: f32| 0.735 + 0.016 * (m.t * 0.9).sin() + 0.016 * (x * 4.0 + m.t * 0.5).sin();
    pen.land(edge, |x, y, d| {
        let foam = (1.0 - (d / 0.018)).max(0.0);
        let wet = smoothstep(0.10, 0.0, d);
        (0.70 - 0.22 * wet - 0.30 * (y - 0.74) + 0.05 * noise2(x * 60.0, y * 90.0)).max(foam)
    });
    for (dy, k) in [(0.055, 0.7), (0.120, 0.45)] {
        let (a, b) = pen.eye.span();
        let line: Vec<P> = (0..=40).map(|i| { let x = a + (b - a) * i as f32 / 40.0; (x, edge(x + 0.3) - dy + 0.006 * (x * 9.0 - m.t * 1.4).sin()) }).collect();
        pen.path(&line, 0.006, 0.97, k);
    }
    birds(pen, m, (0.10, 0.15), 5);
    let step = m.t * 3.6;
    let ground = 0.885;
    for i in 0..9 {
        let x = -0.24 - 0.085 * i as f32 - (m.t * 0.06) % 0.17;
        pen.disc((x, ground + 0.020 + 0.012 * (i % 2) as f32), 0.010, 0.34, 0.75);
    }
    shadow(pen, (0.0, ground + 0.006), 0.26);
    let size = 0.66;
    let joined = (0.010, ground - 0.445 * size);
    two(pen, light(sun, (0.0, 0.5), m), |c, e| {
        for (who, x, k, lag) in [(Who::Girl, -0.115, 0.94, 0.5), (Who::Boy, 0.130, 1.0, 0.0)] {
            let (feet, bob) = stride(step + lag, 0.105, 0.055);
            let (at, s) = ((x, ground), size * k);
            let swing = 0.06 * (step + lag).sin();
            let hand = reach(joined, at, s, 1.0);
            let hands = if who == Who::Girl { [hand, (0.02 - swing, -0.45)] } else { [hand, (0.02 + swing, -0.45)] };
            let pose = Pose { hip: (0.0, HIP.1 + 0.022 + bob), lean: 0.03, nod: if who == Who::Girl { -0.04 } else { 0.06 }, feet: feet.map(|f| add(f, (0.0, -0.022))), hands, wind: 0.65 + 0.2 * (m.t * 1.3).sin(), flutter: m.t };
            person(c, e, who, pose, at, s, 1.0);
        }
    });
    // A palm leans into the picture.
    let top = (0.44, 0.17);
    pen.path(&[(0.56, 1.0), (0.545, 0.72), (0.505, 0.42), top], 0.026, 0.10, 1.0);
    for i in 0..8 {
        let a = -PI + i as f32 * 0.46 - 0.05 + 0.05 * (m.t * 1.2 + i as f32).sin();
        let tip = add(top, (0.27 * a.cos(), 0.17 * a.sin() + 0.10));
        let mid = add(lerp(top, tip, 0.5), (0.0, -0.055));
        pen.blob(&[top, add(mid, (0.0, -0.018)), tip, add(mid, (0.0, 0.020))], 0.10, 1.0);
    }
}

pub fn skate(pen: &mut Pen, m: &Moment) {
    night(pen, 0.14, 0.56, 0.75);
    stars(pen, m, 0.4, 26);
    let go = m.t * 0.26;
    let (a, b) = pen.eye.span();
    for layer in 0..2 {
        let (gap, tall, tone) = ([0.19, 0.30][layer], [0.26, 0.40][layer], [0.32, 0.16][layer]);
        let shift = go * [0.25, 0.6][layer];
        let first = ((a + shift) / gap).floor() as i32;
        for i in first..first + ((b - a) / gap) as i32 + 3 {
            let x = i as f32 * gap - shift + 0.05 * hash2(i, 271 + layer as i32);
            let h = tall * (0.7 + 0.5 * hash2(i, 273 + layer as i32));
            for k in 0..3 {
                let y = 0.755 - h * 0.30 * k as f32;
                let w = h * (0.30 - 0.075 * k as f32);
                pen.poly(&[(x - w, y), (x, y - h * 0.46), (x + w, y)], tone, 1.0);
                pen.poly(&[(x - w * 0.5, y - h * 0.23), (x, y - h * 0.46), (x + w * 0.5, y - h * 0.23)], 0.88, 0.55);
            }
        }
    }
    let floor = 0.75;
    pen.land(|_| floor, |x, _, d| 0.62 + 0.22 * noise2((x + go) * 5.0, d * 30.0) - 0.4 * d);
    for i in 0..7 {
        let x = a + ((b - a) * m.r(i, 281) - go).rem_euclid(b - a);
        let y = floor + 0.03 + 0.20 * m.r(i, 282);
        pen.path(&[(x, y), (x + 0.12, y + 0.010), (x + 0.26, y + 0.004)], 0.004, 0.96, 0.7);
    }
    for i in 0..16 {
        let u = (i as f32 + 0.5) / 16.0;
        let x = a + (b - a) * u;
        let y = 0.16 + 0.10 * (1.0 - ((u * 2.0).fract() * 2.0 - 1.0).powi(2));
        let level = m.bars[(i * 4) as usize % SPECTRUM].min(1.0);
        pen.glow((x, y), 0.05, 0.35 + 0.4 * level);
        pen.disc((x, y), 0.010, 0.99, 1.0);
    }
    let ground = 0.880;
    shadow(pen, (0.0, ground + 0.006), 0.30);
    let push = (m.t * 2.3).sin();
    let size = 0.65;
    let joined = (0.015, ground - 0.63 * size);
    two(pen, LAMP, |c, e| {
        for (who, x, k, lag) in [(Who::Girl, -0.175, 0.94, 0.4), (Who::Boy, 0.160, 1.0, 0.0)] {
            let p = (m.t * 2.3 + lag).sin();
            let (at, s) = ((x + 0.01 * push, ground), size * k);
            let feet = [(-0.17 - 0.09 * p, -0.045 - 0.075 * p.max(0.0)), (0.050 + 0.03 * p, -0.035)];
            let hand = reach(joined, at, s, 1.0);
            let hands = if who == Who::Girl { [hand, (-0.22, -0.60 + 0.03 * p)] } else { [hand, (0.25, -0.62 - 0.03 * p)] };
            person(c, e, who, Pose { hip: (-0.02, HIP.1 + 0.030), lean: 0.24, nod: -0.24, feet, hands, wind: 1.05 + 0.2 * p, flutter: m.t * 1.3 }, at, s, 1.0);
            for f in feet {
                let q = (at.0 + (f.0 + 0.025) * s, at.1 + (f.1 + 0.042) * s);
                c.limb(e, (q.0 - 0.030, q.1), (q.0 + 0.036, q.1), 0.0025, 0.0025, 0.98);
            }
        }
    });
    snowfall(pen, m, 34);
}

fn snowfall(pen: &mut Pen, m: &Moment, n: i32) {
    let (a, b) = pen.eye.span();
    for i in 0..n {
        let near = m.r(i, 291);
        let y = (m.r(i, 292) + m.t * (0.07 + 0.09 * near)).fract() * 1.1 - 0.05;
        let x = a + (b - a) * (m.r(i, 293) + 0.02 * (m.t * 0.8 + i as f32).sin()).rem_euclid(1.0);
        pen.disc((x, y), 0.004 + 0.007 * near, 0.98, 0.55 + 0.4 * near);
    }
}

pub fn snow(pen: &mut Pen, m: &Moment) {
    night(pen, 0.20, 0.62, 0.85);
    hills(pen, 6.0 + m.seed as f32, 0.84, 0.16, 1.4, 0.60, 0.10);
    for i in 0..9 {
        let x = -1.0 + 0.24 * i as f32 + 0.08 * m.r(i, 301);
        if x.abs() < 0.30 {
            continue;
        }
        let h = 0.30 + 0.18 * m.r(i, 302);
        for k in 0..3 {
            let (y, w) = (0.845 - h * 0.30 * k as f32, h * (0.30 - 0.075 * k as f32));
            pen.poly(&[(x - w, y), (x, y - h * 0.46), (x + w, y)], 0.20, 1.0);
            pen.poly(&[(x - w * 0.62, y - h * 0.17), (x, y - h * 0.46), (x + w * 0.62, y - h * 0.17), (x, y - h * 0.24)], 0.95, 0.9);
        }
    }
    let ground = |x: f32| 0.865 + 0.014 * (x * 4.0).sin();
    pen.land(ground, |x, _, d| 0.93 - 0.55 * d + 0.03 * noise2(x * 30.0, d * 40.0));
    let o = (0.43, 0.875);
    for (y, r) in [(-0.060, 0.078), (-0.170, 0.057), (-0.250, 0.040)] {
        pen.disc((o.0, o.1 + y), r + 0.006, 0.12, 1.0);
        pen.disc((o.0, o.1 + y), r, 0.96, 1.0);
    }
    pen.poly(&[(o.0 - 0.045, o.1 - 0.280), (o.0 + 0.045, o.1 - 0.280), (o.0 + 0.030, o.1 - 0.345), (o.0 - 0.030, o.1 - 0.345)], 0.10, 1.0);
    for (x, y) in [(-0.015, -0.258), (0.010, -0.258), (0.0, -0.185), (0.0, -0.155)] {
        pen.disc((o.0 + x, o.1 + y), 0.006, 0.05, 1.0);
    }
    pen.line((o.0 - 0.005, o.1 - 0.246), (o.0 - 0.040, o.1 - 0.240), 0.010, 0.45, 1.0);
    shadow(pen, (0.0, 0.880), 0.24);
    let size = 0.68;
    let near = 0.012 * (m.t * 1.2).sin();
    two(pen, Light { from: (0.0, -1.0), fill: 1.0, rim: 0.7 }, |c, e| {
        let (b, g) = ((-0.105 + near, 0.885), (0.105 + near, 0.885));
        let heads = |p: P, s: f32| (p.0, p.1 - 0.795 * s);
        person(c, e, Who::Boy, standing([(0.23, -0.62), (0.21, -0.70)], 0.06, 0.12, 0.05, m), b, size, 1.0);
        person(c, e, Who::Girl, standing([(0.19, -0.56), (0.17, -0.62)], 0.05, -0.04, 0.10, m), g, size * 0.94, -1.0);
        // One scarf for two.
        let (p, q) = (heads(b, size), heads(g, size * 0.94));
        c.limb(e, (p.0 - 0.018, p.1), (p.0 + 0.034, p.1 + 0.006), 0.019, 0.019, 0.50);
        c.limb(e, (q.0 - 0.034, q.1 + 0.004), (q.0 + 0.018, q.1), 0.019, 0.019, 0.50);
        c.limb(e, (p.0 + 0.034, p.1 + 0.008), (0.0 + near, p.1 + 0.050), 0.015, 0.015, 0.50);
        c.limb(e, (0.0 + near, p.1 + 0.050), (q.0 - 0.034, q.1 + 0.006), 0.015, 0.015, 0.50);
        let flap = 0.02 * (m.t * 2.0).sin();
        c.limb(e, (q.0 + 0.016, q.1 + 0.004), (q.0 + 0.075 + flap, q.1 + 0.095), 0.015, 0.017, 0.50);
    });
    snowfall(pen, m, 70);
}

// ---- quiet places

pub fn cafe(pen: &mut Pen, m: &Moment) {
    pen.wash(|x, y, _| 0.30 + 0.35 * (-(x * x * 2.0 + (y - 0.35).powi(2) * 5.0)).exp());
    bokeh(pen, m, 0.60, 0.12, 20);
    skyline(pen, m, 0.70, 0.22, 0.0, 0.24, 0.85);
    wall(pen, (0.0, 0.365), (0.50, 0.255), |x, y| 0.15 + 0.04 * (((y * 24.0).fract() < 0.10) || ((x * 9.0 + (y * 24.0).floor() * 0.5).rem_euclid(1.0) < 0.05)) as i32 as f32);
    for x in [-0.17, 0.17] {
        pen.line((x, 0.11), (x, 0.62), 0.012, 0.78, 1.0);
    }
    pen.line((0.0, -0.05), (0.0, 0.10), 0.005, 0.60, 1.0);
    pen.glow((0.0, 0.16), 0.50, 0.40 + 0.15 * m.bass);
    pen.blob(&[(-0.085, 0.155), (-0.045, 0.100), (0.045, 0.100), (0.085, 0.155), (0.0, 0.165)], 0.12, 1.0);
    pen.disc((0.0, 0.158), 0.022, 0.99, 1.0);
    pen.land(|_| 0.93, |x, _, _| 0.30 + 0.06 * ((x * 5.0).rem_euclid(1.0) < 0.5) as i32 as f32);
    let size = 0.68;
    for s in [-1.0f32, 1.0] {
        pen.line((s * 0.400, 0.47), (s * 0.385, 0.95), 0.020, 0.09, 1.0);
        pen.line((s * 0.395, 0.735), (s * 0.235, 0.735), 0.024, 0.09, 1.0);
        pen.line((s * 0.245, 0.735), (s * 0.225, 0.95), 0.016, 0.09, 1.0);
    }
    let hold = (0.0, 0.612);
    two(pen, Light { from: (0.0, -1.0), fill: 0.98, rim: 0.85 }, |c, e| {
        for (who, x, face, k) in [(Who::Boy, -0.310, 1.0, 1.0), (Who::Girl, 0.310, -1.0, 0.95)] {
            let (at, s) = ((x, 0.700), size * k);
            let hand = reach((-face * 0.022, hold.1), at, s, face);
            person(c, e, who, seated([add(hand, (-0.02, 0.005)), hand], 0.18, 0.02, 0.05, m), at, s, face);
        }
    });
    pen.blob(&[(-0.205, 0.640), (0.0, 0.622), (0.205, 0.640), (0.0, 0.662)], 0.05, 1.0);
    pen.blob(&[(-0.198, 0.638), (0.0, 0.624), (0.198, 0.638), (0.0, 0.654)], 0.92, 1.0);
    pen.line((0.0, 0.660), (0.0, 0.945), 0.020, 0.10, 1.0);
    pen.line((-0.075, 0.948), (0.075, 0.948), 0.016, 0.10, 1.0);
    for s in [-1.0f32, 1.0] {
        let x = s * 0.115;
        pen.poly(&[(x - 0.024, 0.588), (x + 0.024, 0.588), (x + 0.017, 0.632), (x - 0.017, 0.632)], 0.05, 1.0);
        pen.poly(&[(x - 0.020, 0.591), (x + 0.020, 0.591), (x + 0.014, 0.628), (x - 0.014, 0.628)], 0.70, 1.0);
        for k in 0..2 {
            let steam: Vec<P> = (0..=8).map(|i| {
                let u = i as f32 / 8.0;
                (x + (k as f32 - 0.5) * 0.018 + 0.010 * (u * 6.0 - m.t * 2.2 + s + k as f32).sin(), 0.580 - 0.085 * u)
            }).collect();
            pen.path(&steam, 0.0045, 0.97, 0.50);
        }
    }
}

pub fn library(pen: &mut Pen, m: &Moment) {
    pen.wash(|x, y, _| {
        // Shelves with books of all heights.
        let (sy, sx) = (y / 0.168, x / 0.026);
        let (row, col) = (sy.floor(), (sx + sy.floor() * 3.7).floor());
        let (fy, fx) = (sy.fract(), (sx + row * 3.7).rem_euclid(1.0));
        let tall = 0.60 + 0.28 * hash2(col as i32, row as i32);
        let glow = 0.75 + 0.45 * (-(x * x * 1.6 + (y - 0.35).powi(2) * 2.5)).exp();
        if fy > 0.93 {
            0.52 * glow
        } else if 0.93 - fy < tall && hash2(col as i32 + 77, row as i32) > 0.07 {
            let v = 0.16 + 0.42 * hash2(col as i32 + 13, row as i32 + 5);
            let band = if (0.12..0.18).contains(&(fy - (0.93 - tall))) { 0.18 } else { 0.0 };
            (if !(0.10..0.92).contains(&fx) { v * 0.5 } else { v + band }) * glow
        } else {
            0.07
        }
    });
    let floor = 0.905;
    pen.land(|_| floor, |x, _, d| 0.36 + 0.08 * ((x * 4.0 + d * 6.0).rem_euclid(1.0) < 0.5) as i32 as f32 - d);
    pen.glow((0.0, 0.30), 0.55, 0.22 + 0.12 * m.bass);
    pen.patch((-0.44, 0.10), (0.44, floor), |x, y, old| old * (1.0 - 0.45 * (1.0 - (x / 0.42).powi(2)).max(0.0) * smoothstep(0.15, 0.45, y)));
    let size = 0.70;
    let near = smoothstep(0.0, 1.4, m.age);
    let book = (0.010, 0.330);
    shadow(pen, (0.0, floor + 0.012), 0.30);
    two(pen, Light { from: (0.0, -1.0), fill: 1.0, rim: 0.8 }, |c, e| {
        let (b, g) = ((-0.200, floor + 0.010), (0.195, floor + 0.010));
        let far = 0.055 * (1.0 - near);
        person(c, e, Who::Girl, standing([(0.06, -0.50), reach((book.0 + 0.022 + far, book.1 + 0.045), g, size * 0.94, -1.0)], 0.03, -0.08, 0.05, m), g, size * 0.94, -1.0);
        c.limb(e, (book.0 - 0.012, book.1 - 0.035), (book.0 - 0.012, book.1 + 0.035), 0.016, 0.016, 0.97);
        c.limb(e, (book.0 + 0.012, book.1 - 0.035), (book.0 + 0.012, book.1 + 0.035), 0.016, 0.016, 0.97);
        person(c, e, Who::Boy, standing([(0.10, -0.55), reach((book.0 - 0.022 - far, book.1 + 0.045), b, size, 1.0)], 0.03, 0.02, 0.05, m), b, size, 1.0);
    });
    for i in 0..3 {
        let u = (m.t * 0.30 + i as f32 / 3.0).fract();
        heart(pen, (0.012 + 0.03 * (u * 7.0 + i as f32).sin(), 0.27 - 0.16 * u), 0.014 + 0.012 * u, 0.97, near * (u * PI).sin());
    }
}

pub fn picnic(pen: &mut Pen, m: &Moment) {
    let sun = (-0.44, 0.34);
    sky(pen, m, 0.72, sun, 0.085);
    hills(pen, 8.0 + m.seed as f32, 0.74, 0.15, 1.5, 0.46, 0.10);
    let ground = |x: f32| 0.735 - 0.018 * (x * 1.6).cos();
    pen.land(ground, |x, _, d| 0.30 + 0.12 * noise2(x * 36.0, d * 50.0) - 0.25 * d);
    pen.blob(&[(0.50, 0.90), (0.53, 0.60), (0.48, 0.36), (0.52, 0.18), (0.64, 0.20), (0.62, 0.40), (0.655, 0.62), (0.70, 0.90)], 0.11, 1.0);
    pen.line((0.55, 0.36), (0.30, 0.17), 0.026, 0.11, 1.0);
    canopy(pen, m, (0.44, 0.10), 0.52, 0.15, 46, 0.34, 0.97);
    // A checked blanket, seen at a slant.
    let k = pen.eye.len(1.0);
    pen.patch((-0.56, 0.79), (0.56, 0.99), |x, y, old| {
        let v = (y - 0.885) / 0.085;
        let u = (x - 0.10 * v) / 0.46;
        let d = (1.0 - u.abs()).min(1.0 - v.abs());
        let check = ((u * 6.0).floor() + (v * 3.0).floor()).rem_euclid(2.0);
        old + (0.60 + 0.34 * check - old) * (d * 0.085 * k + 0.5).clamp(0.0, 1.0)
    });
    let size = 0.66;
    two(pen, light(sun, (0.0, 0.5), m), |c, e| {
        let bite = 0.5 + 0.5 * (m.t * 1.3).sin();
        let b = (-0.225, 0.890);
        let g = (0.245, 0.890);
        let give = (0.010, 0.660 - 0.015 * bite);
        person(c, e, Who::Girl, resting([reach((give.0 + 0.02, give.1 + 0.02), g, size * 0.95, -1.0), (0.17, -0.18)], 0.04, 0.02, 0.15, m), g, size * 0.95, -1.0);
        person(c, e, Who::Boy, resting([(-0.13, -0.03), reach(give, b, size, 1.0)], 0.0, 0.02, 0.15, m), b, size, 1.0);
        c.limb(e, add(give, (0.006, -0.020)), add(give, (0.008, -0.020)), 0.017, 0.017, 0.55);
    });
    let o = (0.0, 0.930);
    pen.poly(&[(o.0 - 0.080, o.1 - 0.055), (o.0 + 0.080, o.1 - 0.055), (o.0 + 0.064, o.1 + 0.024), (o.0 - 0.064, o.1 + 0.024)], 0.05, 1.0);
    pen.poly(&[(o.0 - 0.074, o.1 - 0.050), (o.0 + 0.074, o.1 - 0.050), (o.0 + 0.059, o.1 + 0.018), (o.0 - 0.059, o.1 + 0.018)], 0.52, 1.0);
    let handle: Vec<P> = (0..=10).map(|i| { let a = PI + PI * i as f32 / 10.0; (o.0 + 0.060 * a.cos(), o.1 - 0.052 + 0.075 * a.sin()) }).collect();
    pen.path(&handle, 0.009, 0.10, 1.0);
    petals(pen, m, 30, 0.96);
}

pub fn camp(pen: &mut Pen, m: &Moment) {
    night(pen, 0.06, 0.28, 0.80);
    stars(pen, m, 0.55, 65);
    hills(pen, 2.5 + m.seed as f32, 0.80, 0.22, 1.7, 0.13, 0.03);
    let ground = 0.815;
    let fire = (0.215, 0.880);
    // The fire breathes; it does not flicker hard.
    let glow = 0.55 + 0.10 * (m.t * 3.1).sin() + 0.06 * (m.t * 5.3).sin() + 0.18 * m.bass;
    pen.land(|_| ground, |x, _, d| 0.10 + 0.05 * noise2(x * 40.0, d * 60.0) + 0.50 * glow * (-((x - fire.0) * 2.2).powi(2) - (d - 0.05).powi(2) * 30.0).exp());
    let t = (-0.58, 0.850);
    pen.poly(&[(t.0 - 0.24, t.1), (t.0 + 0.02, t.1 - 0.36), (t.0 + 0.27, t.1)], 0.44, 1.0);
    pen.poly(&[(t.0 + 0.02, t.1 - 0.36), (t.0 + 0.27, t.1), (t.0 + 0.10, t.1)], 0.62, 1.0);
    pen.poly(&[(t.0 + 0.02, t.1 - 0.30), (t.0 + 0.08, t.1), (t.0 - 0.05, t.1)], 0.07, 1.0);
    pen.glow((fire.0, fire.1 - 0.06), 0.55, 0.45 * glow);
    let size = 0.68;
    two(pen, Light { from: (1.0, 0.15), fill: 0.85, rim: 0.95 }, |c, e| {
        let (b, g) = ((-0.290, 0.885), (-0.130, 0.892));
        let stick = (0.085, 0.725 + 0.006 * (m.t * 1.4).sin());
        person(c, e, Who::Boy, resting([(0.17, -0.27), (0.21, -0.25)], 0.06, 0.02, 0.0, m), b, size, 1.0);
        c.limb(e, (stick.0 - 0.09, stick.1 + 0.022), (stick.0 + 0.105, stick.1 + 0.030), 0.0035, 0.0035, 0.55);
        c.limb(e, (stick.0 + 0.100, stick.1 + 0.030), (stick.0 + 0.125, stick.1 + 0.031), 0.012, 0.012, 0.98);
        person(c, e, Who::Girl, resting([(0.16, -0.20), reach((stick.0 - 0.055, stick.1 + 0.024), g, size * 0.94, 1.0)], -0.10, 0.04, 0.0, m), g, size * 0.94, 1.0);
    });
    for (p, q) in [((-0.075, 0.010), (0.070, 0.035)), ((0.075, 0.010), (-0.070, 0.035))] {
        pen.line(add(fire, p), add(fire, q), 0.026, 0.07, 1.0);
        pen.line(add(fire, p), add(fire, q), 0.013, 0.34, 1.0);
    }
    for (w, h, v) in [(0.062, 0.175, 0.60), (0.046, 0.128, 0.86), (0.026, 0.078, 0.99)] {
        let lick = |k: f32| 0.016 * (m.t * 4.2 + k).sin();
        pen.blob(&[add(fire, (-w, 0.005)), add(fire, (-w * 0.80 + lick(1.0) * 0.5, -h * 0.45)), add(fire, (lick(0.0), -h - lick(2.0))), add(fire, (w * 0.80 + lick(3.0) * 0.5, -h * 0.40)), add(fire, (w, 0.005)), add(fire, (0.0, 0.022))], v, 0.95);
    }
    for i in 0..16 {
        let u = (m.t * (0.25 + 0.2 * m.r(i, 311)) + m.r(i, 312)).fract();
        let p = (fire.0 + 0.10 * (m.r(i, 313) - 0.5) + 0.05 * (u * 6.0 + i as f32).sin() * u, fire.1 - 0.10 - 0.62 * u);
        pen.disc(p, 0.005, 0.98, (1.0 - u) * 0.9);
    }
}

pub fn guitar(pen: &mut Pen, m: &Moment) {
    let sun = (0.40, 0.36);
    sky(pen, m, 0.74, sun, 0.10);
    hills(pen, 1.5 + m.seed as f32, 0.76, 0.17, 1.4, 0.44, 0.10);
    let ground = |x: f32| 0.885 - 0.015 * (x * 1.4).cos();
    pen.land(ground, |x, _, d| 0.17 + 0.09 * noise2(x * 42.0, d * 60.0));
    // A bench under the evening sky.
    for y in [0.520, 0.565] {
        pen.line((-0.43, y), (0.43, y), 0.030, 0.06, 1.0);
        pen.line((-0.425, y), (0.425, y), 0.020, 0.42, 1.0);
    }
    for x in [-0.36, 0.36] {
        pen.line((x, 0.50), (x, 0.89), 0.018, 0.08, 1.0);
    }
    pen.line((-0.45, 0.695), (0.45, 0.695), 0.036, 0.06, 1.0);
    pen.line((-0.445, 0.695), (0.445, 0.695), 0.024, 0.50, 1.0);
    let size = 0.67;
    let strum = (m.beat * PI).sin();
    let (b, g) = ((-0.190, 0.655), (0.225, 0.655));
    two(pen, light(sun, (0.0, 0.5), m), |c, e| {
        person(c, e, Who::Girl, seated([(0.20, 0.0), (0.15, -0.015)], 0.10 + 0.02 * strum, 0.10 + 0.05 * (m.beat * PI * 0.5).sin(), 0.15, m), g, size * 0.95, -1.0);
        let boy = seated([(0.245, -0.175), (0.045, -0.085 + 0.022 * strum)], 0.08, 0.12, 0.10, m);
        // Body first, so his near arm rests on the guitar.
        person(c, e, Who::Boy, boy, b, size, 1.0);
        let to = |x: f32, y: f32| (b.0 + x * size, b.1 + y * size);
        c.limb(e, to(0.075, -0.085), to(0.330, -0.215), 0.0105, 0.0085, 0.40);
        c.limb(e, to(0.320, -0.210), to(0.365, -0.235), 0.015, 0.015, 0.20);
        c.shape(e, &[to(-0.075, -0.090), to(-0.050, -0.005), to(0.025, 0.010), to(0.065, -0.045), to(0.120, -0.050), to(0.140, -0.115), to(0.085, -0.165), to(0.030, -0.140), to(-0.025, -0.165)], 0.62);
        let hole = to(0.045, -0.090);
        c.mark(e, hole, hole, 0.018, 0.10);
        let (p, q) = (to(0.055, -0.150 - 0.02 * strum), to(0.020, -0.075 + 0.022 * strum));
        c.limb(e, p, q, 0.015, 0.013, 0.78);
    });
    for i in 0..6 {
        let u = (m.t * 0.24 + i as f32 / 6.0).fract();
        let p = (-0.08 + 0.30 * u + 0.025 * (u * 9.0 + i as f32).sin(), 0.50 - 0.38 * u);
        let a = (u * PI).sin();
        if i % 2 == 0 {
            heart(pen, p, 0.020, 0.97, a);
        } else {
            pen.disc(p, 0.013, 0.97, a);
            pen.line((p.0 + 0.011, p.1), (p.0 + 0.011, p.1 - 0.052), 0.005, 0.97, a);
            pen.line((p.0 + 0.011, p.1 - 0.052), (p.0 + 0.032, p.1 - 0.040), 0.007, 0.97, a);
        }
    }
    let (a, b) = pen.eye.span();
    grass(pen, m, |x| ground(x) + 0.02, a, b, 56, 0.05, 0.08, 0.0);
    flowers(pen, m, |x| ground(x) + 0.045, a, b, 20, 0.0);
}

pub fn field(pen: &mut Pen, m: &Moment) {
    let sun = (0.20, 0.32);
    sky(pen, m, 0.66, sun, 0.115);
    let go = m.t * 0.10;
    hills(pen, 9.0 + go * 0.2, 0.68, 0.12, 1.5, 0.44, 0.10);
    let (a, b) = pen.eye.span();
    // Rows of sunflowers, larger towards the viewer.
    let row = |pen: &mut Pen, y: f32, s: f32, n: i32, k: i32, v: f32| {
        pen.land(|x| y + 0.02 + 0.010 * (x * 20.0 / s.max(0.3)).sin(), |_, _, _| v * 0.30);
        for i in 0..n {
            let x = a + ((b - a) * (i as f32 + 0.6 * m.r(i, k)) / n as f32 - go * s).rem_euclid(b - a);
            let sway = 0.012 * s * (m.t * 1.2 + x * 4.0).sin();
            let c = (x + sway, y - 0.10 * s - 0.05 * s * m.r(i, k + 1));
            pen.line((x, y + 0.12 * s), c, 0.013 * s, v * 0.42, 1.0);
            pen.blob(&[(x, y + 0.03 * s), (x + 0.045 * s, y - 0.015 * s), (x + 0.075 * s, y - 0.005 * s), (x + 0.040 * s, y + 0.025 * s)], v * 0.45, 1.0);
            for p in 0..10 {
                let d = turn((0.056 * s, 0.0), p as f32 * TAU / 10.0 + i as f32);
                pen.line(add(c, turn((0.02 * s, 0.0), p as f32 * TAU / 10.0 + i as f32)), add(c, d), 0.026 * s, v, 1.0);
            }
            pen.disc(c, 0.030 * s, 0.14, 1.0);
            pen.disc((c.0 - 0.005 * s, c.1 - 0.005 * s), 0.017 * s, 0.30, 1.0);
        }
    };
    row(pen, 0.690, 0.42, 34, 321, 0.68);
    row(pen, 0.745, 0.70, 22, 323, 0.80);
    let step = m.t * 3.2;
    let size = 0.72;
    let ground = 0.985;
    let joined = (0.0, ground - 0.50 * size);
    two(pen, light(sun, (0.0, 0.5), m), |c, e| {
        for (who, x, k, lag) in [(Who::Girl, -0.125, 0.94, 0.5), (Who::Boy, 0.130, 1.0, 0.0)] {
            let (feet, bob) = stride(step + lag, 0.10, 0.05);
            let (at, s) = ((x, ground), size * k);
            let hand = reach(joined, at, s, 1.0);
            let free = if who == Who::Girl { (-0.17, -0.52 + 0.03 * step.sin()) } else { (0.08, -0.47) };
            person(c, e, who, Pose { hip: (0.0, HIP.1 + 0.02 + bob), lean: 0.02, nod: if who == Who::Girl { -0.10 } else { 0.08 }, feet: feet.map(|f| add(f, (0.0, -0.022))), hands: [hand, free], wind: 0.4, flutter: m.t }, at, s, 1.0);
        }
    });
    row(pen, 0.915, 1.15, 13, 325, 0.96);
    petals(pen, m, 8, 0.96);
}

pub fn bridge(pen: &mut Pen, m: &Moment) {
    let sun = (-0.02, 0.33);
    sky(pen, m, 0.60, sun, 0.12);
    hills(pen, 4.5 + m.seed as f32, 0.62, 0.14, 1.6, 0.40, 0.10);
    canopy(pen, m, (-0.78, 0.36), 0.24, 0.17, 26, 0.26, 0.92);
    canopy(pen, m, (0.80, 0.34), 0.24, 0.19, 26, 0.26, 0.92);
    let deck = |x: f32| 0.655 + 0.135 * (x / 0.62).powi(2);
    let size = 0.50;
    let near = 0.02 * smoothstep(0.0, 2.0, m.age);
    let hold = (0.0, deck(0.0) - 0.50 * size);
    two(pen, light(sun, (0.0, 0.3), m), |c, e| {
        for (who, x, face, k) in [(Who::Boy, -0.118 + near, 1.0, 1.0), (Who::Girl, 0.118 - near, -1.0, 0.94)] {
            let (at, s) = ((x, deck(x) + 0.004), size * k);
            let hand = reach(hold, at, s, face);
            person(c, e, who, standing([hand, add(hand, (0.0, 0.02))], 0.05, 0.08, 0.15, m), at, s, face);
        }
    });
    // Stone arch, with the river showing through.
    let k = pen.eye.len(1.0);
    pen.patch((-0.95, 0.60), (0.95, 0.84), |x, y, old| {
        let hole = ((x / 0.335).powi(2) + ((y - 0.84) / 0.120).powi(2)).sqrt();
        let a = ((y - deck(x)) * k + 0.5).clamp(0.0, 1.0) * ((hole - 1.0) * 0.12 * k + 0.5).clamp(0.0, 1.0);
        let stone = 0.34 + 0.12 * noise2(x * 18.0, y * 34.0) + if y - deck(x) < 0.022 { 0.36 } else { 0.0 } + if (1.0..1.14).contains(&hole) { 0.16 } else { 0.0 };
        old + (stone - old) * a
    });
    for i in 0..12 {
        let x = -0.58 + 0.1055 * i as f32;
        pen.line((x, deck(x)), (x, deck(x) - 0.082), 0.009, 0.72, 1.0);
    }
    let rail: Vec<P> = (0..=24).map(|i| { let x = -0.62 + 1.24 * i as f32 / 24.0; (x, deck(x) - 0.085) }).collect();
    pen.path(&rail, 0.015, 0.06, 1.0);
    pen.path(&rail, 0.009, 0.92, 1.0);
    for x in [-0.42, 0.42] {
        let p = (x, deck(x) - 0.235);
        pen.line((x, deck(x)), p, 0.010, 0.08, 1.0);
        pen.glow(p, 0.13, 0.50 + 0.25 * m.bass);
        pen.disc(p, 0.020, 0.99, 1.0);
    }
    pen.water(0.84, m.t, 0.6 + 0.4 * m.bass, |x, d| 0.6 * (-((x - sun.0) / (0.10 + d * 0.6)).powi(2)).exp());
    // Two swans pass below.
    for (x, face) in [(-0.10, 1.0), (0.12, -1.0)] {
        let o = (x + 0.02 * (m.t * 0.5).sin(), 0.915 + 0.004 * (m.t * 1.7 + x).sin());
        let at = |a: f32, b: f32| (o.0 + a * face, o.1 + b);
        pen.blob(&[at(-0.062, -0.022), at(-0.025, -0.040), at(0.030, -0.026), at(0.040, 0.004), at(0.0, 0.014), at(-0.044, 0.006)], 0.98, 1.0);
        pen.path(&[at(0.032, -0.010), at(0.050, -0.045), at(0.036, -0.076), at(0.052, -0.088)], 0.013, 0.98, 1.0);
        pen.line(at(0.056, -0.088), at(0.072, -0.082), 0.009, 0.25, 1.0);
    }
    petals(pen, m, 12, 0.96);
}

pub fn cliff(pen: &mut Pen, m: &Moment) {
    let sun = (-0.36, 0.50);
    sky(pen, m, 0.60, sun, 0.085);
    // The beam goes round slowly.
    let lamp = (0.52, 0.185);
    let a = (m.t * 0.55).sin();
    let dir = turn((-1.0, 0.0), 0.16 * a);
    let end = add(lamp, (dir.0 * 3.2, dir.1 * 3.2));
    for i in 0..6 {
        // Wide and faint, narrow and bright: together a beam with soft edges.
        let side = turn((0.0, 0.44 - 0.065 * i as f32), 0.16 * a);
        pen.poly(&[lamp, add(end, side), add(end, (-side.0, -side.1))], 0.96, 0.07);
    }
    pen.water(0.60, m.t * 1.1, 1.0 + 0.5 * m.bass, |x, d| 0.8 * (-((x - sun.0) / (0.07 + d * 0.45)).powi(2)).exp());
    birds(pen, m, (-0.30, 0.14), 6);
    let rock = |x: f32| {
        let edge = smoothstep(-0.42, -0.30, x);
        1.12 - edge * (0.355 + 0.06 * (x + 0.3)) + 0.008 * (x * 23.0).sin()
    };
    pen.land(rock, |x, y, d| if d < 0.018 { 0.42 } else { 0.13 + 0.14 * noise2(x * 13.0, y * 30.0) });
    pen.poly(&[(0.445, rock(0.45) + 0.02), (0.475, 0.235), (0.565, 0.235), (0.595, rock(0.59) + 0.02)], 0.92, 1.0);
    for i in 0..3 {
        let (y0, y1) = (0.30 + 0.17 * i as f32, 0.375 + 0.17 * i as f32);
        let w = |y: f32| 0.045 + 0.030 * (y - 0.235) / 0.55;
        pen.poly(&[(0.52 - w(y0), y0), (0.52 + w(y0), y0), (0.52 + w(y1), y1), (0.52 - w(y1), y1)], 0.44, 1.0);
    }
    pen.poly(&[(0.462, 0.236), (0.578, 0.236), (0.578, 0.216), (0.462, 0.216)], 0.10, 1.0);
    pen.poly(&[(0.485, 0.216), (0.555, 0.216), (0.555, 0.155), (0.485, 0.155)], 0.70, 1.0);
    pen.poly(&[(0.475, 0.157), (0.565, 0.157), (0.52, 0.100)], 0.10, 1.0);
    pen.glow(lamp, 0.16, 0.7);
    pen.disc(lamp, 0.024, 0.99, 1.0);
    let size = 0.60;
    let y = rock(0.0) + 0.012;
    two(pen, light(sun, (0.0, 0.5), m), |c, e| {
        let (g, b) = ((-0.030, y), (0.105, y));
        let gust = 1.0 + 0.25 * (m.t * 1.7).sin();
        // Both look out to sea; his arm lies round her shoulders.
        person(c, e, Who::Girl, standing([(0.03, -0.45), (0.10, -0.52)], 0.02, -0.10, gust, m), g, size * 0.94, -1.0);
        person(c, e, Who::Boy, standing([reach((g.0 - 0.02, y - 0.70 * size), b, size, -1.0), reach((g.0 + 0.012, y - 0.665 * size), b, size, -1.0)], 0.03, 0.02, gust * 0.6, m), b, size, -1.0);
    });
    let (_, end) = pen.eye.span();
    grass(pen, m, |x| rock(x) + 0.02, -0.28, end, 40, 0.05, 0.07, 0.0);
}

pub fn carousel(pen: &mut Pen, m: &Moment) {
    night(pen, 0.14, 0.46, 0.9);
    bokeh(pen, m, 0.75, 0.15, 24);
    let turn_by = m.t * 0.40;
    pen.glow((0.0, 0.50), 0.70, 0.40 + 0.12 * m.bass);
    pen.poly(&[(-0.155, 0.90), (-0.155, 0.27), (0.155, 0.27), (0.155, 0.90)], 0.46, 1.0);
    for i in 0..7 {
        let a = turn_by + i as f32 * TAU / 7.0;
        if a.cos() > 0.0 {
            let x = 0.155 * a.sin();
            pen.line((x, 0.27), (x, 0.90), 0.020 * a.cos().max(0.2), 0.88, 0.9);
        }
    }
    let horse = |pen: &mut Pen, o: P, s: f32, v: f32| {
        let at = |x: f32, y: f32| (o.0 + x * s, o.1 + y * s);
        pen.line((o.0, 0.26), (o.0, 0.905), 0.012 * s / 0.5, 0.96, 1.0);
        for (x, dx, dy) in [(-0.150, -0.050, 0.150), (-0.110, 0.020, 0.170), (0.120, 0.090, 0.120), (0.150, 0.120, 0.075)] {
            pen.line(at(x, 0.02), at(x + dx * 0.4, 0.10), 0.036 * s, v * 0.9, 1.0);
            pen.line(at(x + dx * 0.4, 0.10), at(x + dx, dy), 0.026 * s, v * 0.9, 1.0);
        }
        let body = [at(-0.200, -0.040), at(-0.100, -0.075), at(0.060, -0.060), at(0.150, -0.120), at(0.205, -0.245), at(0.250, -0.270), at(0.340, -0.200), at(0.325, -0.165), at(0.255, -0.175), at(0.215, -0.050), at(0.160, 0.045), at(0.0, 0.055), at(-0.130, 0.055), at(-0.200, 0.020)];
        pen.blob(&body.map(|p| add(p, (0.003, 0.006))), 0.05, 1.0);
        pen.blob(&body, v, 1.0);
        pen.blob(&[at(0.225, -0.275), at(0.165, -0.230), at(0.110, -0.110), at(0.140, -0.105), at(0.205, -0.200)], 0.30, 1.0);
        pen.blob(&[at(-0.195, -0.040), at(-0.270, -0.020), at(-0.290, 0.100), at(-0.245, 0.070), at(-0.215, 0.020)], 0.30, 1.0);
        pen.disc(at(0.268, -0.225), 0.010 * s, 0.05, 1.0);
        pen.blob(&[at(-0.055, -0.080), at(0.055, -0.075), at(0.050, 0.010), at(-0.045, 0.010)], 0.55, 1.0);
    };
    for i in 0..3 {
        let a = turn_by * 0.6 + i as f32 * 2.1;
        horse(pen, (0.55 * a.sin(), 0.58 + 0.03 * (m.t * 1.6 + i as f32 * 2.0).sin()), 0.38, 0.52);
    }
    let size = 0.56;
    for (who, x, lag) in [(Who::Girl, -0.235, 0.0f32), (Who::Boy, 0.225, 1.6)] {
        let o = (x, 0.745 + 0.030 * (m.t * 1.7 + lag).sin());
        horse(pen, o, 0.62, 0.95);
        two(pen, LAMP, |c, e| {
            let s = if who == Who::Girl { size * 0.95 } else { size };
            let at = (o.0 - 0.005, o.1 - 0.075);
            let hands = if who == Who::Girl { [(0.10, -0.20), (0.20, -0.42 + 0.02 * (m.t * 3.0).sin())] } else { [(0.055, -0.24), (0.040, -0.31)] };
            person(c, e, who, Pose { hip: (0.0, 0.0), lean: 0.02, nod: if who == Who::Girl { -0.02 } else { -0.06 }, feet: [(0.120, 0.265), (0.095, 0.275)], hands, wind: 0.5, flutter: m.t }, at, s, 1.0);
        });
    }
    pen.poly(&[(-0.66, 0.905), (0.66, 0.905), (0.62, 0.965), (-0.62, 0.965)], 0.70, 1.0);
    pen.line((-0.66, 0.905), (0.66, 0.905), 0.012, 0.97, 1.0);
    // A striped roof with bulbs that follow the music.
    let n = 14;
    for i in 0..n {
        let (x0, x1) = (-0.66 + 1.32 * i as f32 / n as f32, -0.66 + 1.32 * (i + 1) as f32 / n as f32);
        let v = if i % 2 == 0 { 0.96 } else { 0.50 };
        pen.poly(&[(0.0, -0.02), (x0, 0.205), (x1, 0.205)], v, 1.0);
        let mid = (x0 + x1) * 0.5;
        pen.blob(&[(x0, 0.200), (x1, 0.200), (x1, 0.235), (mid, 0.268), (x0, 0.235)], v, 1.0);
        let level = m.bars[(i * 4) as usize % SPECTRUM].min(1.0);
        pen.glow((x0, 0.210), 0.045, 0.3 + 0.4 * level);
        pen.disc((x0, 0.210), 0.010, 0.99, 1.0);
    }
}

pub fn hug(pen: &mut Pen, m: &Moment) {
    let sun = (0.0, 0.46);
    sky(pen, m, 0.80, sun, 0.17);
    for i in 0..14 {
        let a = i as f32 * TAU / 14.0 + m.t * 0.05;
        let (p, q) = (turn((1.6, 0.0), a - 0.09), turn((1.6, 0.0), a + 0.09));
        pen.poly(&[sun, add(sun, p), add(sun, q)], 0.96, 0.13);
    }
    hills(pen, 6.5 + m.seed as f32, 0.84, 0.12, 1.5, 0.44, 0.10);
    let ground = |x: f32| 0.875 - 0.020 * (x * 1.5).cos();
    pen.land(ground, |x, _, d| 0.18 + 0.10 * noise2(x * 42.0, d * 60.0));
    // He lifts her off her feet and turns.
    let spin = (m.t * 1.55).cos();
    let face = if spin.abs() < 0.35 { 0.35 * if spin < 0.0 { -1.0 } else { 1.0 } } else { spin };
    let size = 0.68;
    let b = (-0.075 * face, ground(0.0) + 0.012);
    let g = (0.115 * face, b.1 - 0.120);
    shadow(pen, (0.0, b.1), 0.20);
    let s = size * 0.94;
    two(pen, Light { from: (0.0, -0.3), fill: 0.88, rim: 0.95 }, |c, e| {
        let girl = Pose { hip: (0.02, HIP.1), lean: 0.10, nod: 0.22, feet: [(-0.225, -0.170), (-0.170, -0.110)], hands: [(0.250, -0.610), (0.235, -0.590)], wind: 0.9, flutter: m.t * 1.5 };
        c.person(e, Who::Girl, &girl, Stand { at: g, size: s, face: -face, turn: 0.06 * face });
        let boy = Pose { hip: HIP, lean: -0.10, nod: 0.16, feet: STAND, hands: [(0.265, -0.690), (0.255, -0.660)], wind: 0.3, flutter: m.t };
        person(c, e, Who::Boy, boy, b, size, face);
    });
    let (a, z) = pen.eye.span();
    grass(pen, m, |x| ground(x) + 0.02, a, z, 60, 0.055, 0.08, 0.0);
    flowers(pen, m, |x| ground(x) + 0.045, a, z, 28, 0.0);
    petals(pen, m, 26, 0.96);
}

pub fn palace(pen: &mut Pen, m: &Moment) {
    let sun = (0.02, 0.33);
    sky(pen, m, 0.60, sun, 0.13);
    let v = if m.hour == Hour::Dusk { 0.86 } else { 0.93 };
    let dome = |pen: &mut Pen, x: f32, y: f32, r: f32| {
        pen.blob(&[(x - r * 0.86, y), (x - r, y - r * 0.55), (x - r * 0.55, y - r * 1.15), (x, y - r * 1.62), (x + r * 0.55, y - r * 1.15), (x + r, y - r * 0.55), (x + r * 0.86, y)], v, 1.0);
        pen.line((x, y - r * 1.55), (x, y - r * 2.05), 0.006, v, 1.0);
        pen.blob(&[(x - r * 0.80, y - r * 0.05), (x - r * 0.72, y - r * 0.60), (x - r * 0.38, y - r * 1.02), (x - r * 0.52, y - r * 0.4), (x - r * 0.45, y - r * 0.05)], v * 0.80, 0.8);
    };
    let base = 0.600;
    for x in [-0.56f32, -0.40, 0.40, 0.56] {
        let h = if x.abs() > 0.5 { 0.36 } else { 0.31 };
        pen.poly(&[(x - 0.016, base), (x - 0.011, base - h), (x + 0.011, base - h), (x + 0.016, base)], v * 0.92, 1.0);
        dome(pen, x, base - h, 0.019);
    }
    pen.poly(&[(-0.275, base), (-0.275, 0.435), (0.275, 0.435), (0.275, base)], v, 1.0);
    dome(pen, 0.0, 0.415, 0.118);
    pen.poly(&[(-0.105, 0.436), (-0.105, 0.405), (0.105, 0.405), (0.105, 0.436)], v * 0.9, 1.0);
    for x in [-0.175, 0.175] {
        dome(pen, x, 0.437, 0.044);
    }
    let arch = |pen: &mut Pen, x: f32, w: f32, h: f32| {
        pen.poly(&[(x - w, base), (x - w, base - h * 0.62), (x - w * 0.6, base - h * 0.86), (x, base - h), (x + w * 0.6, base - h * 0.86), (x + w, base - h * 0.62), (x + w, base)], 0.42, 1.0);
    };
    arch(pen, 0.0, 0.052, 0.135);
    for x in [-0.215, -0.130, 0.130, 0.215] {
        arch(pen, x, 0.024, 0.066);
        pen.poly(&[(x - 0.018, base - 0.085), (x - 0.018, base - 0.115), (x, base - 0.132), (x + 0.018, base - 0.115), (x + 0.018, base - 0.085)], 0.50, 1.0);
    }
    canopy(pen, m, (-0.92, 0.55), 0.22, 0.07, 14, 0.30, 0.60);
    canopy(pen, m, (0.92, 0.55), 0.22, 0.07, 14, 0.30, 0.60);
    pen.patch((-2.5, base), (2.5, base + 0.014), |_, _, _| 0.55);
    pen.water(base + 0.014, m.t * 0.7, 0.35 + 0.3 * m.bass, |x, _| 0.25 * (-(x * 3.0).powi(2)).exp());
    // The bank on the near side, and the two of them hand in hand.
    let ground = |x: f32| 0.880 + 0.008 * (x * 5.0).sin();
    pen.land(ground, |x, _, d| if d < 0.012 { 0.62 } else { 0.17 + 0.08 * noise2(x * 42.0, d * 60.0) });
    let size = 0.56;
    let hold = (0.0, 0.888 - 0.50 * size);
    shadow(pen, (0.0, 0.892), 0.24);
    two(pen, light(sun, (0.0, 0.5), m), |c, e| {
        for (who, x, face, k) in [(Who::Boy, -0.135, 1.0, 1.0), (Who::Girl, 0.135, -1.0, 0.94)] {
            let (at, s) = ((x, 0.890), size * k);
            let hand = reach(hold, at, s, face);
            person(c, e, who, standing([hand, add(hand, (0.0, 0.02))], 0.04, 0.08, 0.2, m), at, s, face);
        }
    });
    let (a, b) = pen.eye.span();
    flowers(pen, m, |x| ground(x) + 0.050, a, b, 24, 0.0);
    birds(pen, m, (-0.62, 0.14), 5);
}
