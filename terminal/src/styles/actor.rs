//! Dancers and players in full colour, seen from the front.

use super::{
    couple::{LEG, P, TORSO, add, joint, lerp, smooth, turn},
    paint::Paint,
};
use crate::renderer::{Rgb, mix, scale, smoothstep};
use std::f32::consts::{PI, TAU};

const ARM: f32 = 0.150;
pub const AWAY: f32 = 9.0;

#[derive(Clone, Copy, PartialEq)]
pub enum Hat {
    None,
    Cap,
    Beanie,
    Turban,
    Long,
    Bun,
    /// A crown of feathers in the colour of the trim.
    Plume,
    /// A hat with a brim.
    Brim,
}

#[derive(Clone, Copy)]
pub struct Wear {
    pub skin: Rgb,
    pub top: Rgb,
    pub legs: Rgb,
    pub hair: Rgb,
    pub shoe: Rgb,
    /// Belt, chain, border of the skirt.
    pub trim: Rgb,
    pub hat: Hat,
    /// Width of the clothes, from 1.
    pub loose: f32,
    /// Length of a shirt or skirt below the hip, 0 to 0.4, and how far it flares.
    pub coat: (f32, f32),
}

/// A pose. A standing figure is 1 high with its feet at 0; y runs downwards.
#[derive(Clone, Copy)]
pub struct Body {
    pub hip: P,
    pub lean: f32,
    pub nod: f32,
    pub feet: [P; 2],
    pub hands: [P; 2],
    /// Swing of the skirt.
    pub sway: f32,
    /// Where the face looks, -1 to 1. `AWAY` shows the back of the head.
    pub look: f32,
}

/// Light on a figure: colour of the edge, a rim from one side, and a veil of
/// colour over all of it.
#[derive(Clone, Copy)]
pub struct Lit {
    pub edge: Rgb,
    pub rim: (P, Rgb, f32),
    pub veil: (Rgb, f32),
}

enum Shape {
    Limb(P, P, f32, f32),
    Blob(Vec<P>),
}

pub fn standing() -> Body {
    Body { hip: (0.0, -2.0 * LEG + 0.01), lean: 0.0, nod: 0.0, feet: [(-0.07, 0.0), (0.07, 0.0)], hands: [(-0.14, -0.46), (0.14, -0.46)], sway: 0.0, look: 0.0 }
}

/// Nods and rocks from foot to foot, once per beat.
pub fn rock(beat: f32, hard: f32) -> Body {
    let side = (beat * PI).sin();
    let dip = (beat * TAU).cos().max(0.0) * 0.030 * hard;
    Body {
        hip: (side * 0.035 * hard, -2.0 * LEG + 0.012 + dip),
        lean: side * 0.07 * hard,
        nod: (beat * TAU).cos() * 0.16 * hard,
        feet: [(-0.09, 0.0), (0.09, 0.0)],
        hands: [(-0.17 - 0.03 * side, -0.52 - 0.05 * side), (0.17 - 0.03 * side, -0.52 + 0.05 * side)],
        sway: side,
        look: side * 0.6,
    }
}

/// Points at the ceiling and the floor in turn, hips the other way.
pub fn disco(beat: f32, hard: f32) -> Body {
    let side = (beat * PI).sin();
    let snap = side.signum() * side.abs().powf(0.35);
    let up = 0.5 + 0.5 * snap;
    Body {
        hip: (-snap * 0.05 * hard, -2.0 * LEG + 0.018 + 0.02 * (beat * TAU).cos().max(0.0)),
        lean: snap * 0.10,
        nod: -snap * 0.08,
        feet: [(-0.12, 0.0), (0.12 + 0.02 * snap, -0.02 * (1.0 - up))],
        hands: [(-0.12 - 0.03 * up, -0.50), (0.10 + 0.17 * up, -0.52 - 0.50 * up)],
        sway: snap,
        look: snap,
    }
}

/// Bhangra: arms high, shoulders bouncing, one knee up on every beat.
pub fn bhangra(beat: f32, hard: f32, odd: bool) -> Body {
    let side = if (beat.floor() as i64 % 2 == 0) != odd { 1.0 } else { -1.0 };
    let u = beat.fract();
    let hop = (u * PI).sin();
    let lift = hop * 0.17 * hard;
    let (l, r) = if side > 0.0 { (0.0, lift) } else { (lift, 0.0) };
    let wave = (beat * TAU).sin() * 0.045;
    let high = 0.80 + 0.22 * hard;
    Body {
        hip: (-side * 0.03 * hop, -2.0 * LEG + 0.035 * (1.0 - hop) - 0.05 * hop * hard),
        lean: side * 0.08 * hop,
        nod: -side * 0.10 * hop,
        feet: [(-0.10, -l - 0.04 * hop * hard), (0.10, -r - 0.04 * hop * hard)],
        hands: [(-0.21 + wave, -high - 0.05 * hop), (0.21 + wave, -high - 0.05 * hop)],
        sway: side * hop,
        look: side * 0.5,
    }
}

pub fn draw(p: &mut Paint, at: P, size: f32, b: &Body, w: &Wear, lit: &Lit) {
    let to = |q: P| (at.0 + q.0 * size, at.1 + q.1 * size);
    let up = |d: P| add(b.hip, turn(d, b.lean));
    let mut parts: Vec<(Shape, Rgb)> = Vec::new();
    let limb = |parts: &mut Vec<(Shape, Rgb)>, a: P, z: P, ra: f32, rb: f32, c: Rgb| parts.push((Shape::Limb(to(a), to(z), ra * size, rb * size), c));
    let hips = [up((-0.042, 0.0)), up((0.042, 0.0))];
    let arms = [up((-0.082, -TORSO + 0.012)), up((0.082, -TORSO + 0.012))];
    let dark = scale(w.top, 0.80);

    for i in 0..2 {
        let out = if i == 0 { 1.0 } else { -1.0 };
        // Who sits has the knees towards us, not out to the sides.
        let seated = b.hip.1 > -0.36 && b.feet.iter().all(|f| f.0.abs() < 0.13 && f.1 > -0.03);
        let knee = if seated { add(hips[i], (-out * 0.045, 0.055)) } else { joint(hips[i], b.feet[i], LEG, out) };
        limb(&mut parts, hips[i], knee, 0.050 * w.loose, 0.040 * w.loose, w.legs);
        limb(&mut parts, knee, b.feet[i], 0.040 * w.loose, 0.028 * w.loose, w.legs);
        limb(&mut parts, add(b.feet[i], (0.0, 0.004)), add(b.feet[i], (-out * 0.036, 0.014)), 0.026, 0.020, w.shoe);
    }
    // Long hair hangs behind the shoulders.
    let neck = up((0.0, -TORSO - 0.030));
    let head = |d: P| add(neck, turn(add(d, (0.0, -0.086)), b.lean * 0.5 + b.nod));
    if w.hat == Hat::Long {
        let s = -b.sway * 0.05;
        let lock = [(-0.050, -0.070), (0.050, -0.070), (0.088, 0.02), (0.086 + s, 0.20), (0.0 + s, 0.235), (-0.086 + s, 0.20), (-0.088, 0.02)];
        parts.push((Shape::Blob(smooth(&lock.map(|q| to(head(q))))), w.hair));
    }
    if w.coat.0 > 0.0 {
        let (long, flare) = (w.coat.0, w.coat.1);
        let s = b.sway * 0.05 * (0.4 + long * 2.0);
        let hem = |x: f32| add(b.hip, (x * (0.075 + flare) - s, long + 0.012 * (x * 5.0 + b.sway * 3.0).sin()));
        let p: Vec<P> = [up((-0.064, -0.10)), hem(-1.0), hem(-0.5), hem(0.0), hem(0.5), hem(1.0), up((0.064, -0.10))].iter().map(|q| to(*q)).collect();
        parts.push((Shape::Blob(p), w.top));
        for k in 0..4 {
            let x = -1.0 + 0.5 * k as f32;
            parts.push((Shape::Limb(to(hem(x)), to(hem(x + 0.5)), 0.011 * size, 0.011 * size), w.trim));
        }
        for x in [-0.45, 0.35] {
            limb(&mut parts, up((x * 0.10, -0.04)), hem(x), 0.004, 0.006, dark);
        }
    }
    let chest = [(-0.066, 0.015), (-0.060, -0.10), (-0.088, -TORSO + 0.005), (0.0, -TORSO - 0.020), (0.088, -TORSO + 0.005), (0.060, -0.10), (0.066, 0.015)];
    parts.push((Shape::Blob(smooth(&chest.map(|q| to(up((q.0 * w.loose.sqrt() * 1.08, q.1)))))), w.top));
    limb(&mut parts, up((-0.052, -0.020)), up((0.052, -0.020)), 0.014, 0.014, w.trim);
    limb(&mut parts, up((0.0, -TORSO)), head((0.0, 0.03)), 0.026, 0.024, scale(w.skin, 0.86));
    for i in 0..2 {
        let out = if i == 0 { -1.0 } else { 1.0 };
        // Elbows point outwards, with the hand above the shoulder or below it.
        let low = smoothstep(-0.05, 0.05, b.hands[i].1 - arms[i].1);
        let elbow = lerp(joint(arms[i], b.hands[i], ARM, out), joint(arms[i], b.hands[i], ARM, -out), low);
        limb(&mut parts, elbow, b.hands[i], 0.024, 0.019, w.skin);
        limb(&mut parts, b.hands[i], add(b.hands[i], (out * 0.006, -0.012)), 0.022, 0.018, w.skin);
        limb(&mut parts, arms[i], elbow, 0.036 * w.loose, 0.031 * w.loose, w.top);
        limb(&mut parts, lerp(elbow, b.hands[i], 0.18), lerp(elbow, b.hands[i], 0.24), 0.028, 0.027, w.trim);
    }
    let away = b.look > 2.0;
    limb(&mut parts, head((0.0, -0.010)), head((0.0, 0.026)), 0.068, 0.054, if away { scale(w.hair, 0.9) } else { w.skin });
    let x = if away { 0.0 } else { b.look * 0.022 };
    match w.hat {
        Hat::None | Hat::Long | Hat::Bun => {
            let cap = [(-0.074, 0.010), (-0.080, -0.046), (-0.040, -0.092), (0.040, -0.092), (0.080, -0.046), (0.074, 0.010), (0.050 + x, -0.034), (x, -0.050), (-0.050 + x, -0.034)];
            parts.push((Shape::Blob(smooth(&cap.map(|q| to(head(q))))), w.hair));
            if w.hat == Hat::Bun {
                limb(&mut parts, head((0.0, -0.108)), head((0.0, -0.110)), 0.036, 0.034, w.hair);
            }
        }
        Hat::Cap => {
            limb(&mut parts, head((-0.022, -0.058)), head((0.022, -0.058)), 0.044, 0.044, w.hair);
            if !away {
                limb(&mut parts, head((x * 2.0 - 0.034, -0.030)), head((x * 3.0 + 0.034, -0.028)), 0.013, 0.013, scale(w.hair, 0.72));
            }
        }
        Hat::Beanie => {
            limb(&mut parts, head((-0.012, -0.066)), head((0.012, -0.066)), 0.050, 0.050, w.hair);
            limb(&mut parts, head((-0.054, -0.036)), head((0.054, -0.036)), 0.013, 0.013, scale(w.hair, 0.75));
        }
        Hat::Turban => {
            limb(&mut parts, head((-0.026, -0.060)), head((0.030, -0.066)), 0.062, 0.058, w.hair);
            limb(&mut parts, head((-0.060, -0.036)), head((0.020, -0.092)), 0.022, 0.020, scale(w.hair, 0.82));
            limb(&mut parts, head((0.060, -0.036)), head((-0.010, -0.080)), 0.020, 0.018, mix(w.hair, [1.0; 3], 0.18));
            // A fan of cloth stands up on top.
            let fan = [(0.020, -0.105), (0.012, -0.180), (0.052, -0.196), (0.088, -0.160), (0.050, -0.100)];
            parts.push((Shape::Blob(fan.map(|q| to(head(q))).to_vec()), mix(w.hair, w.trim, 0.55)));
        }
        Hat::Plume => {
            for k in -4..=4 {
                let a = k as f32 * 0.27 + b.sway * 0.06;
                let tip = head((a.sin() * 0.27, -0.05 - a.cos() * 0.25));
                limb(&mut parts, head((a.sin() * 0.05, -0.06)), tip, 0.016, 0.036, if k % 2 == 0 { w.hair } else { mix(w.trim, w.hair, 0.25) });
            }
            limb(&mut parts, head((-0.056, -0.050)), head((0.056, -0.050)), 0.024, 0.024, w.trim);
        }
        Hat::Brim => {
            limb(&mut parts, head((-0.030, -0.075)), head((0.030, -0.075)), 0.044, 0.044, w.hair);
            limb(&mut parts, head((-0.050, -0.046)), head((0.050, -0.046)), 0.014, 0.014, w.trim);
            limb(&mut parts, head((-0.100, -0.036)), head((0.100, -0.036)), 0.014, 0.014, w.hair);
        }
    }
    let fine = p.eye.len(size) > 60.0 && !away;
    if fine {
        for s in [-1.0, 1.0] {
            limb(&mut parts, head((x + s * 0.026, -0.002)), head((x + s * 0.028, 0.002)), 0.0065, 0.0065, scale(w.skin, 0.18));
        }
        limb(&mut parts, head((x - 0.014, 0.034)), head((x + 0.014, 0.034)), 0.005, 0.005, scale(w.skin, 0.45));
        if w.hat == Hat::Turban {
            limb(&mut parts, head((x - 0.034, 0.066)), head((x + 0.034, 0.066)), 0.024, 0.024, scale(w.skin, 0.22));
            limb(&mut parts, head((x - 0.022, 0.026)), head((x + 0.022, 0.026)), 0.007, 0.007, scale(w.skin, 0.22));
        }
    }
    show(p, &parts, lit);
}

fn show(p: &mut Paint, parts: &[(Shape, Rgb)], lit: &Lit) {
    let e = p.eye;
    let edge = e.len(0.006).clamp(0.7, 1.8);
    let ((lx, ly), rim, strength) = lit.rim;
    let k = edge / lx.hypot(ly).max(1e-3);
    let off = (lx * k * if e.mirror { -1.0 } else { 1.0 }, ly * k);
    let mut stroke = |s: &Shape, d: P, grow: f32, c: Rgb, a: f32| match s {
        Shape::Limb(u, v, ru, rv) => p.limb_px(add(e.px(*u), d), add(e.px(*v), d), e.len(*ru) + grow, e.len(*rv) + grow, c, a),
        Shape::Blob(q) => {
            let q: Vec<P> = q.iter().map(|v| add(e.px(*v), d)).collect();
            p.fill_px(&q, a, |_, _| c);
            if grow > 0.0 {
                (0..q.len()).for_each(|i| p.limb_px(q[i], q[(i + 1) % q.len()], grow, grow, c, a));
            }
        }
    };
    parts.iter().for_each(|(s, _)| stroke(s, (0.0, 0.0), edge, lit.edge, 1.0));
    if strength > 0.0 {
        parts.iter().for_each(|(s, _)| stroke(s, off, 0.0, rim, strength));
    }
    parts.iter().for_each(|(s, c)| stroke(s, (0.0, 0.0), 0.0, mix(*c, lit.veil.0, lit.veil.1), 1.0));
}

/// The same pose seen in a mirror.
pub fn flip(b: &Body) -> Body {
    let m = |p: P| (-p.0, p.1);
    Body { hip: m(b.hip), lean: -b.lean, nod: -b.nod, feet: [m(b.feet[1]), m(b.feet[0])], hands: [m(b.hands[1]), m(b.hands[0])], sway: -b.sway, look: -b.look }
}

/// Hands of a player: the pose rocks, the hands stay at the instrument.
pub fn play(beat: f32, hard: f32, left: P, right: P) -> Body {
    let b = rock(beat, hard);
    let off = (b.hip.0 + b.lean * 0.3, b.hip.1 + 2.0 * LEG);
    Body { hands: [add(left, off), add(right, off)], ..b }
}

/// Sitting on something `high`, feet on the ground.
pub fn sit(beat: f32, high: f32, left: P, right: P) -> Body {
    let side = (beat * PI).sin();
    Body { hip: (0.0, -high), lean: 0.03 * side, nod: 0.10 * (beat * TAU).cos(), feet: [(-0.10, 0.0), (0.10, -0.02 * side.max(0.0))], hands: [left, right], sway: side * 0.2, look: side * 0.4 }
}

/// Two hands that strike in turn at height `y`.
pub fn drum(beat: f32, y: f32, wide: f32) -> Body {
    let up = |o: f32| (beat * PI + o).sin().max(0.0).powf(0.7) * 0.17;
    Body { hands: [(-wide, y - up(0.0)), (wide, y - up(PI))], ..rock(beat, 0.9) }
}

/// Quick feet, rolling hips and open arms.
pub fn samba(beat: f32, hard: f32) -> Body {
    let (s, c) = (beat * TAU).sin_cos();
    let slow = (beat * PI * 0.5).sin();
    Body {
        hip: (s * 0.050 * hard, -2.0 * LEG + 0.020 + 0.010 * c),
        lean: -s * 0.09 * hard,
        nod: s * 0.05,
        feet: [(-0.06 - 0.05 * s, -0.045 * c.max(0.0)), (0.06 - 0.05 * s, -0.045 * (-c).max(0.0))],
        hands: [(-0.25, -0.80 - 0.10 * slow - 0.03 * c), (0.25, -0.80 + 0.10 * slow - 0.03 * c)],
        sway: s,
        look: slow * 0.7,
    }
}

/// Both feet off the ground, arms in the air.
pub fn jump(beat: f32, hard: f32) -> Body {
    let hop = (beat * PI).sin().abs();
    let up = 0.10 * hard * hop;
    let wave = 0.05 * (beat * PI).cos();
    Body {
        hip: (0.0, -2.0 * LEG + 0.045 * (1.0 - hop) - up),
        lean: 0.0,
        nod: 0.10 * (1.0 - hop),
        feet: [(-0.08, -up * 0.8), (0.08, -up * 0.8)],
        hands: [(-0.14 + wave, -0.93 - 0.09 * hop - up * 0.4), (0.14 + wave, -0.93 - 0.09 * hop - up * 0.4)],
        sway: wave * 4.0,
        look: wave * 6.0,
    }
}

/// On wheels: long pushes to one side and the other, `go` is the way they travel.
pub fn skate(beat: f32, go: f32) -> Body {
    let push = (beat * PI).sin();
    Body {
        hip: (0.0, -2.0 * LEG + 0.035),
        lean: go * 0.20,
        nod: -go * 0.08,
        feet: [(-0.09 - 0.08 * push.max(0.0), -0.05 * push.max(0.0)), (0.09 + 0.08 * (-push).max(0.0), -0.05 * (-push).max(0.0))],
        hands: [(-0.23, -0.70 + 0.10 * push), (0.23, -0.70 - 0.10 * push)],
        sway: -go,
        look: go,
    }
}

/// Four in a bar, with a baton in the right hand.
pub fn conduct(beat: f32, wide: f32) -> Body {
    let (s, c) = (beat * PI).sin_cos();
    let k = 0.7 + 0.5 * wide;
    Body {
        hands: [(-0.19 - 0.06 * s * k, -0.70 - 0.13 * c * k), (0.19 + 0.09 * s * k, -0.76 - 0.13 * (beat * TAU).cos().abs() * k)],
        nod: 0.06 * c,
        lean: 0.05 * s * k,
        ..standing()
    }
}

/// Ballet, eight beats around: arms rise, a long line, a turn on the toes.
pub fn ballet(beat: f32) -> Body {
    let b = beat.rem_euclid(8.0);
    let s = (beat * PI * 0.5).sin();
    let stand = Body { feet: [(-0.030, 0.0), (0.030, 0.0)], hands: [(-0.17, -0.55 - 0.05 * s), (0.17, -0.55 - 0.05 * s)], look: 0.5, ..standing() };
    let high = Body { hip: (0.0, -2.0 * LEG - 0.01), feet: [(-0.012, -0.03), (0.014, -0.03)], hands: [(-0.055, -1.06), (0.055, -1.06)], look: 0.3, ..standing() };
    let line = Body { hip: (0.02, -2.0 * LEG - 0.01), lean: -0.42, nod: 0.36, feet: [(0.02, -0.03), (0.42, -0.60 - 0.02 * s)], hands: [(-0.36, -0.86), (0.18, -0.72)], sway: 0.6, look: -0.7 };
    let c = (beat * PI * 2.0).cos();
    let turn = Body { hip: (0.0, -2.0 * LEG - 0.01), feet: [(0.0, -0.03), (0.05 * c, -0.25)], hands: [(-0.13 - 0.03 * c, -0.68), (0.13 - 0.03 * c, -0.68)], sway: c, look: c, ..standing() };
    let acts = [stand, high, line, turn];
    let i = (b / 2.0) as usize % 4;
    blend(&acts[i], &acts[(i + 1) % 4], smoothstep(1.2, 2.0, b % 2.0))
}

/// Between two poses, `u` from 0 to 1.
pub fn blend(a: &Body, b: &Body, u: f32) -> Body {
    let v = |x: f32, y: f32| x + (y - x) * u;
    let two = |x: &[P; 2], y: &[P; 2]| [lerp(x[0], y[0], u), lerp(x[1], y[1], u)];
    Body { hip: lerp(a.hip, b.hip, u), lean: v(a.lean, b.lean), nod: v(a.nod, b.nod), feet: two(&a.feet, &b.feet), hands: two(&a.hands, &b.hands), sway: v(a.sway, b.sway), look: v(a.look, b.look) }
}

/// Walking to one side, a step per beat.
pub fn walk(beat: f32, way: f32) -> Body {
    let (s, c) = (beat * PI).sin_cos();
    let foot = |s: f32, c: f32| (s * 0.15 * way, -0.055 * c.max(0.0));
    Body {
        hip: (0.02 * way, -2.0 * LEG + 0.016 + 0.014 * c.abs()),
        lean: 0.10 * way,
        nod: 0.05 * way,
        feet: [foot(s, c), foot(-s, -c)],
        hands: [(-0.10 - 0.09 * s * way, -0.47), (0.10 + 0.09 * s * way, -0.47)],
        sway: s * 0.5,
        look: 0.9 * way,
    }
}

/// The right hand holds a microphone to the mouth; the left one tells the story.
pub fn rap(beat: f32, hard: f32) -> Body {
    let side = (beat * PI).sin();
    let b = rock(beat, hard);
    let chop = (beat * TAU).sin();
    Body { hands: [(-0.21 - 0.06 * side, -0.66 - 0.10 * chop * hard), (0.085 + b.hip.0 + b.lean * 0.4, -0.745 + 0.008 * chop)], look: 0.25, ..b }
}

/// Behind the decks: one hand on each side at `y`, the shoulders keep time.
pub fn decks(beat: f32, reach: f32, y: f32) -> Body {
    let b = rock(beat, 0.8);
    let rub = (beat * TAU * 2.0).sin() * 0.022;
    Body { hands: [(-reach + rub, y), (reach * 0.92, y + 0.012 * (beat * TAU).sin())], nod: b.nod * 1.4, ..b }
}

/// Spraying at `to`, an arm's length away.
pub fn spray(beat: f32, to: P) -> Body {
    let b = rock(beat, 0.5);
    Body { hands: [(-0.15, -0.44), to], lean: to.0.signum() * 0.05, look: to.0.signum(), ..b }
}

/// Breaking, sixteen beats around: top rock, footwork on the floor, a freeze on
/// one hand, a spin on the head.
pub fn breaker(beat: f32) -> Body {
    let b = beat.rem_euclid(16.0);
    let s = (beat * PI).sin();
    let top = Body { feet: [(-0.10 + 0.10 * s.max(0.0), -0.05 * s.max(0.0)), (0.10 + 0.10 * s.min(0.0), 0.05 * s.min(0.0))], hands: [(-0.20 - 0.10 * s, -0.66), (0.20 - 0.10 * s, -0.66)], ..rock(beat, 1.5) };
    // Hands on the floor, legs swing round in front.
    let (sn, cs) = (beat * PI).sin_cos();
    let low = Body { hip: (-0.02, -0.17), lean: -0.75 + 0.12 * sn, nod: 0.3, feet: [(0.20 * cs + 0.12, -0.02 - 0.05 * sn.max(0.0)), (0.12 - 0.22 * cs, -0.02 - 0.05 * (-sn).max(0.0))], hands: [(-0.27, 0.0), (-0.10 - 0.06 * cs, -0.02)], sway: sn, look: 0.4 };
    let pose = 0.02 * (beat * TAU).sin();
    let freeze = Body { hip: (0.05, -0.40 + pose * 0.3), lean: PI * 0.86, nod: 0.95, feet: [(-0.17, -0.63 - pose), (0.27, -0.56 + pose)], hands: [(0.10, 0.0), (-0.10, -0.02)], sway: 0.3, look: -0.4 };
    let (sp, cp) = (beat * PI * 1.5).sin_cos();
    let spin = Body { hip: (0.0, -0.47), lean: PI, nod: PI * 0.5, feet: [(0.25 * cp, -0.70 - 0.05 * sp), (-0.25 * cp, -0.70 + 0.05 * sp)], hands: [(-0.15 * cp - 0.05, -0.02), (0.15 * cp + 0.05, -0.02)], sway: cp, look: cp };
    let acts = [top, low, freeze, spin];
    let i = (b / 4.0) as usize % 4;
    blend(&acts[i], &acts[(i + 1) % 4], smoothstep(3.45, 4.0, b % 4.0))
}
