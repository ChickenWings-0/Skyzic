//! Small moments of a girl and a boy, for style 3. All of them are drawn from
//! shapes, so everything in them can move. The first eight are here, the others
//! in `memories`.

use super::{
    couple::{Cast, Eye, LEG, Light, P, Pen, Pose, Stand, TORSO, Who, add, lerp, stride, turn},
    memories,
};
use crate::{
    beat_detector::SPECTRUM,
    renderer::{fbm, hash2, noise2, smoothstep},
};
use std::f32::consts::{PI, TAU};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Scene {
    /// Side by side on the bank of a river, watching the sun go down.
    River,
    /// Two swings under an old tree.
    Swing,
    /// Riding bicycles together.
    Ride,
    /// One umbrella for two.
    Rain,
    /// A rowing boat among floating lanterns.
    Boat,
    /// Dancing under strings of lights.
    Dance,
    /// Face to face.
    Close,
    /// Running up a hill with a kite.
    Kite,
    /// The moon over the roofs, and a cat.
    Rooftop,
    /// Watching the sky from a hill.
    Fireworks,
    /// A lake at night, with fireflies.
    Pier,
    /// High up in a cabin of the big wheel.
    Ferris,
    /// Two windows, one long call.
    Call,
    /// Letting a lantern go.
    Lantern,
    /// One knee, one ring.
    Proposal,
    /// Through the city on a scooter.
    Scooter,
    /// Over the hills in a balloon.
    Balloon,
    /// Holding hands while the land goes by.
    Train,
    /// Footprints along the water.
    Beach,
    /// Hand in hand over the ice.
    Skate,
    /// One scarf for two.
    Snow,
    /// Two cups by the window.
    Cafe,
    /// Between the shelves, behind one book.
    Library,
    /// A blanket under the blossom.
    Picnic,
    /// A fire, and stars.
    Camp,
    /// A song on a bench.
    Guitar,
    /// Among sunflowers.
    Field,
    /// Above the swans.
    Bridge,
    /// By the lighthouse.
    Cliff,
    /// Wooden horses.
    Carousel,
    /// Lifted off the ground.
    Hug,
    /// A white palace and its mirror.
    Palace,
}

pub const SCENES: [Scene; 32] = {
    use Scene::*;
    [
        River, Swing, Ride, Rain, Boat, Dance, Close, Kite,
        Rooftop, Fireworks, Pier, Ferris, Call, Lantern, Proposal, Scooter,
        Balloon, Train, Beach, Skate, Snow, Cafe, Library, Picnic,
        Camp, Guitar, Field, Bridge, Cliff, Carousel, Hug, Palace,
    ]
};

/// Time of day.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Hour {
    Sunset,
    Dusk,
    Morning,
}

pub struct Moment<'a> {
    /// Seconds, always running, and since this scene began.
    pub t: f32,
    pub age: f32,
    pub hour: Hour,
    pub seed: i32,
    /// Slow bass, and the spectrum.
    pub bass: f32,
    pub bars: &'a [f32; SPECTRUM],
    /// Grows with the tempo: one per beat.
    pub beat: f32,
}

impl Moment<'_> {
    pub(super) fn r(&self, i: i32, k: i32) -> f32 {
        hash2(self.seed * 37 + i * 13, k)
    }
}

pub fn draw(s: Scene, pen: &mut Pen, m: &Moment) {
    match s {
        Scene::River => river(pen, m),
        Scene::Swing => swing(pen, m),
        Scene::Ride => ride(pen, m),
        Scene::Rain => rain(pen, m),
        Scene::Boat => boat(pen, m),
        Scene::Dance => dance(pen, m),
        Scene::Close => close(pen, m),
        Scene::Kite => kite(pen, m),
        Scene::Rooftop => memories::rooftop(pen, m),
        Scene::Fireworks => memories::fireworks(pen, m),
        Scene::Pier => memories::pier(pen, m),
        Scene::Ferris => memories::ferris(pen, m),
        Scene::Call => memories::call(pen, m),
        Scene::Lantern => memories::lantern(pen, m),
        Scene::Proposal => memories::proposal(pen, m),
        Scene::Scooter => memories::scooter(pen, m),
        Scene::Balloon => memories::balloon(pen, m),
        Scene::Train => memories::train(pen, m),
        Scene::Beach => memories::beach(pen, m),
        Scene::Skate => memories::skate(pen, m),
        Scene::Snow => memories::snow(pen, m),
        Scene::Cafe => memories::cafe(pen, m),
        Scene::Library => memories::library(pen, m),
        Scene::Picnic => memories::picnic(pen, m),
        Scene::Camp => memories::camp(pen, m),
        Scene::Guitar => memories::guitar(pen, m),
        Scene::Field => memories::field(pen, m),
        Scene::Bridge => memories::bridge(pen, m),
        Scene::Cliff => memories::cliff(pen, m),
        Scene::Carousel => memories::carousel(pen, m),
        Scene::Hug => memories::hug(pen, m),
        Scene::Palace => memories::palace(pen, m),
    }
}

// ---- what the scenes share

pub(super) fn sky(pen: &mut Pen, m: &Moment, horizon: f32, sun: P, r: f32) {
    let (top, low) = match m.hour {
        Hour::Sunset => (0.20, 0.74),
        Hour::Dusk => (0.07, 0.46),
        Hour::Morning => (0.44, 0.84),
    };
    let (t, seed) = (m.t * 0.012, m.seed as f32 * 3.7);
    let glow = 0.55 + 0.20 * m.bass;
    pen.wash(|x, y, _| {
        let u = (y / horizon).clamp(0.0, 1.0);
        let v = top + (low - top) * u.powf(1.25);
        let d = (x - sun.0).hypot((y - sun.1) * 1.25);
        let warm = glow * (-d * d * 9.0).exp();
        // Long flat clouds, lit from the side of the sun.
        let c = smoothstep(0.52, 0.78, fbm(x * 1.5 + t + seed, y * 6.5 + seed, 3));
        let lit = 0.30 * (-d * 1.6).exp() + 0.08;
        (v + (1.0 - v) * warm + c * (lit - 0.14 * (1.0 - u) * v)).clamp(0.0, 0.96)
    });
    if m.hour == Hour::Dusk {
        let (a, b) = pen.eye.span();
        for i in 0..46 {
            let p = (a + (b - a) * m.r(i, 1), horizon * 0.86 * m.r(i, 2));
            let blink = 0.55 + 0.45 * (m.t * (0.8 + m.r(i, 3)) + i as f32).sin();
            pen.disc(p, 0.0022 + 0.003 * m.r(i, 4), 0.98, blink * 0.85);
        }
    }
    pen.glow(sun, r * 2.6, 0.55);
    pen.disc(sun, r, 0.99, 1.0);
}

/// A far ridge.
pub(super) fn hills(pen: &mut Pen, seed: f32, base: f32, high: f32, rough: f32, tone: f32, haze: f32) {
    pen.land(move |x| base - high * (0.35 + 0.65 * fbm(x * rough + seed, seed * 1.3, 3)), move |_, _, d| tone + haze * (d * 4.0).min(1.0));
}

pub(super) fn birds(pen: &mut Pen, m: &Moment, at: P, n: i32) {
    for i in 0..n {
        let x = at.0 + 0.05 * i as f32 + 0.03 * m.age + 0.02 * m.r(i, 60);
        let y = at.1 - 0.035 * (i as f32 * 1.7).sin().abs() - 0.008 * m.age;
        let flap = 0.012 * (m.t * 6.0 + i as f32 * 1.3).sin();
        let s = 0.014 + 0.007 * m.r(i, 61);
        pen.path(&[(x - s, y - flap - 0.004), (x, y), (x + s, y - flap - 0.004)], 0.0045, 0.12, 0.9);
    }
}

/// Grass blades along a line of ground, leaning in the wind. `go` is how far the
/// ground has moved to the left.
#[allow(clippy::too_many_arguments)]
pub(super) fn grass(pen: &mut Pen, m: &Moment, ground: impl Fn(f32) -> f32, from: f32, to: f32, n: i32, tall: f32, v: f32, go: f32) {
    for i in 0..n {
        let x = from + ((to - from) * (i as f32 + m.r(i, 21)) / n as f32 - go).rem_euclid(to - from);
        let h = tall * (0.45 + 0.8 * m.r(i, 22));
        let lean = 0.35 * h * ((m.t * 1.3 + x * 5.0).sin() * 0.5 + 0.35 + 0.5 * (m.r(i, 23) - 0.5));
        let y = ground(x) + 0.012;
        pen.path(&[(x, y), (x + lean * 0.35, y - h * 0.55), (x + lean, y - h)], 0.005, v, 1.0);
    }
}

pub(super) fn flowers(pen: &mut Pen, m: &Moment, ground: impl Fn(f32) -> f32, from: f32, to: f32, n: i32, go: f32) {
    for i in 0..n {
        let x = from + ((to - from) * m.r(i, 31) - go).rem_euclid(to - from);
        let h = 0.03 + 0.05 * m.r(i, 32);
        let sway = 0.008 * (m.t * 1.4 + x * 6.0).sin();
        let y = ground(x) + 0.02 * m.r(i, 33);
        pen.line((x, y), (x + sway, y - h), 0.004, 0.10, 1.0);
        pen.disc((x + sway, y - h), 0.009 + 0.004 * m.r(i, 34), 0.92, 1.0);
    }
}

/// Leaves or blossom in round clusters.
#[allow(clippy::too_many_arguments)]
pub(super) fn canopy(pen: &mut Pen, m: &Moment, at: P, wide: f32, high: f32, n: i32, dark: f32, light: f32) {
    let place = |i: i32| {
        let a = m.r(i, 41) * TAU;
        let d = m.r(i, 42).sqrt();
        let sway = 0.006 * (m.t * 1.1 + i as f32).sin();
        (at.0 + a.cos() * d * wide + sway, at.1 + a.sin() * d * high)
    };
    for i in 0..n {
        pen.disc(place(i), 0.050 + 0.045 * m.r(i, 43), dark, 1.0);
    }
    for i in 0..n * 2 {
        let p = place(i + 500);
        pen.disc((p.0 - 0.01, p.1 - 0.012), 0.012 + 0.020 * m.r(i, 44), dark + (light - dark) * m.r(i, 45), 0.9);
    }
}

/// Petals on the wind.
pub(super) fn petals(pen: &mut Pen, m: &Moment, n: i32, v: f32) {
    let (a, b) = pen.eye.span();
    for i in 0..n {
        let speed = 0.05 + 0.05 * m.r(i, 51);
        let y = (m.r(i, 52) + m.t * speed).fract() * 1.1 - 0.05;
        let x = a + (b - a) * (m.r(i, 53) + m.t * 0.018 + 0.03 * (m.t * 0.9 + i as f32).sin()).fract();
        let tilt = (m.t * 2.0 + i as f32 * 1.9).sin();
        let d = turn((0.008, 0.0), tilt * 1.4);
        pen.line((x - d.0, y - d.1), (x + d.0, y + d.1), 0.007, v, 0.85);
    }
}

pub(super) fn person(cast: &mut Cast, e: &Eye, who: Who, pose: Pose, at: P, size: f32, face: f32) {
    cast.person(e, who, &pose, Stand { at, size, face, turn: 0.0 });
}

pub(super) fn light(sun: P, at: P, m: &Moment) -> Light {
    let fill = match m.hour {
        Hour::Sunset => 0.88,
        Hour::Dusk => 0.74,
        Hour::Morning => 1.0,
    };
    Light { from: (sun.0 - at.0, sun.1 - at.1), fill, rim: 0.9 }
}

/// The two of them sitting on the ground at `o`, seen from behind: her head comes
/// to rest on his shoulder.
pub(super) fn nestled(pen: &mut Pen, m: &Moment, o: P, s: f32, l: Light) {
    let near = smoothstep(0.1, 1.5, m.age);
    let breath = 0.004 * (m.t * 1.7).sin();
    let e = pen.eye;
    let to = |x: f32, y: f32| (o.0 + x * s, o.1 + (y + breath * (-y)) * s);
    let mut c = Cast::new();
    // Him.
    c.shape(&e, &[to(-0.40, 0.0), to(-0.36, -0.20), to(-0.395, -0.42), to(-0.420, -0.56), to(-0.34, -0.645), to(-0.20, -0.67), to(-0.06, -0.645), to(0.02, -0.56), to(0.00, -0.42), to(-0.03, -0.20), to(0.00, 0.0)], 0.88);
    c.limb(&e, to(-0.375, -0.54), to(-0.420, -0.30), 0.052 * s, 0.044 * s, 0.84);
    c.limb(&e, to(-0.420, -0.30), to(-0.390, -0.05), 0.044 * s, 0.034 * s, 0.74);
    c.mark(&e, to(-0.27, -0.655), to(-0.12, -0.655), 0.012 * s, 0.55);
    c.mark(&e, to(-0.20, -0.56), to(-0.20, -0.08), 0.006 * s, 0.62);
    c.limb(&e, to(-0.20, -0.66), to(-0.19, -0.76), 0.055 * s, 0.050 * s, 0.76);
    let h = (-0.185 + 0.02 * near, -0.86);
    c.limb(&e, to(h.0, h.1), to(h.0, h.1 + 0.03), 0.118 * s, 0.10 * s, 0.76);
    for (x, y, r) in [(-0.09, -0.05, 0.055), (-0.04, -0.105, 0.055), (0.03, -0.11, 0.055), (0.085, -0.05, 0.052), (0.0, -0.01, 0.10), (0.0, 0.05, 0.075)] {
        c.limb(&e, to(h.0 + x, h.1 + y), to(h.0 + x, h.1 + y), r * s, r * s, 0.07);
    }
    // Her.
    let g = (0.215 - 0.115 * near, -0.70 - 0.01 * near);
    let sway = 0.012 * (m.t * 1.5).sin();
    c.shape(&e, &[to(0.02, 0.0), to(0.07, -0.22), to(0.06, -0.44), to(0.14, -0.54), to(0.24, -0.55), to(0.34, -0.46), to(0.33, -0.24), to(0.44, -0.08), to(0.52, 0.01)], 0.60);
    c.limb(&e, to(g.0, g.1), to(g.0 + 0.01, g.1 + 0.03), 0.105 * s, 0.09 * s, 0.86);
    c.shape(&e, &[
        to(g.0 - 0.02, g.1 - 0.125), to(g.0 - 0.105, g.1 - 0.05), to(g.0 - 0.10, g.1 + 0.08), to(g.0 - 0.035, g.1 + 0.24), to(0.12 + sway, -0.24),
        to(0.19 + sway * 2.0, -0.17), to(0.27 + sway, -0.26), to(g.0 + 0.16, g.1 + 0.20), to(g.0 + 0.115, g.1 + 0.02), to(g.0 + 0.075, g.1 - 0.09),
    ], 0.09);
    // His arm around her.
    c.limb(&e, to(-0.05, -0.56), to(0.12, -0.40), 0.050 * s, 0.044 * s, 0.94);
    c.limb(&e, to(0.12, -0.40), to(0.29, -0.40), 0.044 * s, 0.036 * s, 0.94);
    c.limb(&e, to(0.31, -0.40), to(0.335, -0.395), 0.034 * s, 0.028 * s, 0.76);
    for i in 0..3 {
        let x = g.0 - 0.03 + 0.05 * i as f32;
        c.mark(&e, to(x, g.1 - 0.02), to(0.14 + 0.045 * i as f32 + sway, -0.27), 0.006 * s, 0.34);
    }
    c.show(pen, l);
}

pub(super) fn heart(pen: &mut Pen, at: P, size: f32, v: f32, alpha: f32) {
    let k = pen.eye.len(size);
    pen.patch((at.0 - size * 1.4, at.1 - size * 1.4), (at.0 + size * 1.4, at.1 + size * 1.4), |x, y, old| {
        let (a, b) = ((x - at.0) / size, (at.1 - y) / size + 0.15);
        let q = a.hypot(b - a.abs().sqrt() * 0.72) - 1.0;
        old + (v - old) * (0.5 - q * k * 0.7).clamp(0.0, 1.0) * alpha
    });
}

// ---- the scenes

fn river(pen: &mut Pen, m: &Moment) {
    let sun = (-0.10, 0.415);
    sky(pen, m, 0.50, sun, 0.095);
    hills(pen, 3.0 + m.seed as f32, 0.50, 0.17, 1.6, 0.40, 0.10);
    hills(pen, 9.0 + m.seed as f32, 0.51, 0.08, 3.2, 0.24, 0.05);
    birds(pen, m, (0.16, 0.20), 4);
    pen.water(0.50, m.t, 0.7 + 0.5 * m.bass, |x, d| 0.75 * (-((x - sun.0) / (0.06 + d * 0.35)).powi(2)).exp());
    let bank = |x: f32| 0.835 + 0.035 * (x * 1.7 + 0.6).sin() + 0.010 * (x * 7.0).sin();
    pen.land(bank, |x, _, d| 0.09 + 0.10 * noise2(x * 40.0, d * 60.0) * (1.0 - d * 4.0).max(0.0));
    let (a, b) = pen.eye.span();
    grass(pen, m, bank, a, b, 70, 0.05, 0.07, 0.0);
    // Reeds at both sides frame the view.
    grass(pen, m, |x| bank(x) + 0.03, b - 0.32, b, 16, 0.30, 0.05, 0.0);
    grass(pen, m, |x| bank(x) + 0.03, a, a + 0.30, 14, 0.24, 0.05, 0.0);

    nestled(pen, m, (0.0, bank(0.0) + 0.030), 0.44, Light { from: (sun.0 - 0.05, -0.4), fill: 0.80, rim: 0.95 });
    petals(pen, m, 7, 0.95);
}

fn swing(pen: &mut Pen, m: &Moment) {
    let sun = (-0.42, 0.52);
    sky(pen, m, 0.74, sun, 0.085);
    hills(pen, 5.0 + m.seed as f32, 0.76, 0.16, 1.3, 0.46, 0.10);
    hills(pen, 1.0 + m.seed as f32, 0.82, 0.10, 2.4, 0.30, 0.06);
    let ground = |x: f32| 0.885 - 0.025 * (x * 1.3).cos();
    pen.land(ground, |x, _, d| 0.13 + 0.09 * noise2(x * 50.0, d * 70.0));
    // The tree: trunk to the right, one long branch over the swings.
    let trunk = [(0.60, 1.0), (0.635, 0.70), (0.62, 0.40), (0.56, 0.16), (0.60, 0.0), (0.80, 0.0), (0.77, 0.30), (0.79, 0.62), (0.88, 1.0)];
    pen.blob(&trunk, 0.10, 1.0);
    for i in 0..5 {
        let x = 0.65 + 0.03 * i as f32;
        pen.path(&[(x + 0.03, 0.95), (x + 0.005, 0.65), (x, 0.38), (x - 0.01, 0.2)], 0.004, 0.22, 0.7);
    }
    let bough = |x: f32| 0.115 - 0.05 * ((x - 0.1) * 1.4).cos() + 0.05;
    let mut p: Vec<P> = Vec::new();
    for i in 0..=8 {
        let x = 0.66 - i as f32 * 0.16;
        p.push((x, bough(x)));
    }
    for (i, q) in p.windows(2).enumerate() {
        pen.line(q[0], q[1], 0.050 - 0.0045 * i as f32, 0.10, 1.0);
    }
    canopy(pen, m, (0.42, 0.02), 0.56, 0.085, 26, 0.16, 0.86);
    canopy(pen, m, (-0.48, 0.03), 0.34, 0.07, 14, 0.18, 0.92);

    let e = pen.eye;
    let mut c = Cast::new();
    let mut ropes = Vec::new();
    for (who, x, lag) in [(Who::Boy, -0.27, 0.0), (Who::Girl, 0.16, 0.55)] {
        let w = m.t * 2.35 - lag;
        let angle = -0.33 * w.sin();
        let speed = -w.cos();
        let pivot = (x, bough(x));
        let long = 0.545;
        let seat = add(pivot, turn((0.0, long), angle));
        // Legs reach out going forward and fold going back.
        let kick = 0.5 - 0.5 * speed;
        let hip = (-0.030, -0.035);
        let knee_y = 0.035 - 0.05 * kick;
        let feet = [(0.27 + 0.16 * kick - 0.02, 0.235 - 0.16 * kick), (0.25 + 0.16 * kick, 0.255 - 0.17 * kick)].map(|f| add(f, (0.0, knee_y - 0.035)));
        let pose = Pose { hip, lean: -0.22 - 0.16 * kick, nod: 0.12 + 0.16 * kick, feet, hands: [(0.048, -0.245), (0.030, -0.235)], wind: speed * 1.25, flutter: m.t };
        let size = 0.57;
        c.person(&e, who, &pose, Stand { at: seat, size, face: 1.0, turn: angle * 0.85 });
        ropes.push((pivot, seat, angle));
    }
    for (a, b, angle) in &ropes {
        let d = turn((0.042, 0.0), *angle);
        pen.line((a.0 + 0.018, a.1), add(*b, d), 0.005, 0.20, 1.0);
    }
    for (_, b, angle) in &ropes {
        c.limb(&e, add(*b, turn((-0.050, 0.0), *angle)), add(*b, turn((0.055, 0.0), *angle)), 0.009, 0.009, 0.40);
    }
    c.show(pen, light(sun, (0.0, 0.5), m));
    for (a, b, angle) in &ropes {
        pen.line((a.0 + 0.004, a.1), add(*b, turn((0.022, 0.0), *angle)), 0.0055, 0.80, 1.0);
    }
    let (a, b) = pen.eye.span();
    grass(pen, m, ground, a, b, 60, 0.045, 0.08, 0.0);
    flowers(pen, m, |x| ground(x) + 0.035, a, b, 22, 0.0);
    petals(pen, m, 16, 0.94);
}

/// A bicycle with its front to the right. `at` is on the ground between the
/// wheels, `roll` the angle of the wheels.
fn bicycle(pen: &mut Pen, at: P, s: f32, roll: f32, basket: bool) {
    let to = |x: f32, y: f32| (at.0 + x * s, at.1 + y * s);
    const R: f32 = 0.165;
    let (back, front) = (to(-0.27, -R), to(0.27, -R));
    for c in [back, front] {
        pen.ring(c, R * s, 0.026 * s, 0.05, 1.0);
        pen.ring(c, R * s, 0.011 * s, 0.94, 1.0);
        for i in 0..5 {
            let d = turn((R * s, 0.0), roll + i as f32 * PI / 5.0);
            pen.line((c.0 - d.0, c.1 - d.1), add(c, d), 0.003, 0.80, 0.55);
        }
    }
    let (crank, seat, head) = (to(-0.03, -R + 0.005), to(-0.105, -0.40), to(0.205, -0.43));
    let bar = to(0.150, -0.535);
    for (a, b) in [(back, crank), (crank, seat), (back, seat), (seat, head), (crank, head), (head, front), (head, bar)] {
        pen.line(a, b, 0.026 * s, 0.05, 1.0);
    }
    for (a, b) in [(back, crank), (crank, seat), (back, seat), (seat, head), (crank, head), (head, front), (head, bar)] {
        pen.line(a, b, 0.013 * s, 0.72, 1.0);
    }
    pen.line(to(-0.155, -0.435), to(-0.055, -0.435), 0.030 * s, 0.08, 1.0);
    if basket {
        pen.poly(&[to(0.215, -0.52), to(0.375, -0.52), to(0.350, -0.40), to(0.240, -0.40)], 0.05, 1.0);
        pen.poly(&[to(0.228, -0.51), to(0.362, -0.51), to(0.340, -0.41), to(0.250, -0.41)], 0.60, 1.0);
        for i in 0..5 {
            let p = to(0.235 + 0.030 * i as f32, -0.545 - 0.022 * (i % 2) as f32);
            pen.disc(p, 0.028 * s, 0.10, 1.0);
            pen.disc(p, 0.020 * s, 0.96, 1.0);
        }
    }
}

fn ride(pen: &mut Pen, m: &Moment) {
    let sun = (0.34, 0.40);
    sky(pen, m, 0.66, sun, 0.105);
    let go = m.t * 0.34;
    hills(pen, 2.0 + go * 0.10, 0.66, 0.20, 1.2, 0.44, 0.12);
    hills(pen, 7.0 + go * 0.30, 0.72, 0.13, 1.9, 0.30, 0.08);
    birds(pen, m, (-0.18, 0.17), 5);
    let (a, b) = pen.eye.span();
    // Trees pass by behind the road.
    let gap = 0.62;
    let first = ((a + go * 0.75) / gap).floor() as i32;
    for i in first..first + ((b - a) / gap) as i32 + 3 {
        let x = i as f32 * gap - go * 0.75 + 0.2 * hash2(i, 71);
        let h = 0.20 + 0.10 * hash2(i, 72);
        pen.line((x, 0.80), (x, 0.80 - h), 0.018, 0.10, 1.0);
        for k in 0..7 {
            let q = (x + 0.085 * (hash2(i * 9 + k, 73) - 0.5) * 2.0, 0.80 - h - 0.05 + 0.075 * (hash2(i * 9 + k, 74) - 0.5) * 2.0);
            pen.disc(q, 0.058, 0.15, 1.0);
        }
        for k in 0..9 {
            let q = (x + 0.11 * (hash2(i * 9 + k, 75) - 0.5) * 2.0, 0.80 - h - 0.06 + 0.09 * (hash2(i * 9 + k, 76) - 0.5) * 2.0);
            pen.disc(q, 0.020, 0.42 + 0.4 * hash2(k, i), 0.9);
        }
    }
    pen.land(|_| 0.785, |x, _, d| 0.20 + 0.10 * noise2((x + go) * 34.0, d * 80.0));
    // The road, with marks that rush past.
    pen.land(|_| 0.865, |_, _, d| 0.50 - 0.9 * d);
    pen.patch((a, 0.862), (b, 0.872), |_, _, _| 0.70);
    let dash = 0.30;
    let first = ((a + go) / dash).floor() as i32;
    for i in first..first + ((b - a) / dash) as i32 + 2 {
        let x = i as f32 * dash - go;
        pen.line((x, 0.955), (x + 0.13, 0.955), 0.010, 0.86, 0.9);
    }

    let e = pen.eye;
    let size = 0.66;
    let spin = go / (0.165 * size);
    for (who, x, y, lag, basket) in [(Who::Boy, -0.33, 0.905, 0.9, false), (Who::Girl, 0.19, 0.925, 0.0, true)] {
        let x = x + 0.022 * (m.t * 0.9 + lag).sin();
        let bob = 0.004 * (m.t * 5.0 + lag).sin();
        pen.patch((x - 0.30, y - 0.012), (x + 0.30, y + 0.022), |px, py, old| {
            old * (1.0 - 0.6 * (1.0 - ((px - x) / 0.27).powi(2) - ((py - y) / 0.018).powi(2)).max(0.0))
        });
        let phase = spin * 0.42 + lag;
        let at = (x, y + bob);
        // The far leg goes behind the frame, the near one in front.
        let crank = (-0.03, -0.160);
        let pedal = |a: f32| add(crank, (0.070 * a.cos(), 0.070 * a.sin()));
        let feet = [add(pedal(phase + PI), (-0.015, -0.022)), add(pedal(phase), (-0.015, -0.022))];
        let pose = Pose { hip: (-0.105, -0.475), lean: 0.20, nod: -0.16, feet, hands: [(0.150, -0.545), (0.135, -0.550)], wind: 1.15 + 0.2 * (m.t * 1.3 + lag).sin(), flutter: m.t * 1.4 };
        bicycle(pen, at, size, spin, basket);
        let mut c = Cast::new();
        person(&mut c, &e, who, pose, at, size, 1.0);
        c.show(pen, light(sun, (x, 0.5), m));
        let k = |p: P| (at.0 + p.0 * size, at.1 + p.1 * size);
        pen.line(k(crank), k(pedal(phase)), 0.010, 0.75, 1.0);
        let q = k(pedal(phase));
        pen.line((q.0 - 0.02, q.1), (q.0 + 0.02, q.1), 0.009, 0.10, 1.0);
    }
    grass(pen, m, |_| 1.02, a, b, 50, 0.07, 0.07, go);
    petals(pen, m, 10, 0.95);
}

fn rain(pen: &mut Pen, m: &Moment) {
    // An evening street: lights out of focus, a lamp, wet ground.
    let lamp = (0.44, 0.20);
    let go = m.t * 0.045;
    pen.wash(|x, y, _| {
        let house = 0.12 * smoothstep(0.30, 0.70, noise2(x * 1.6 + 9.0, 4.0));
        0.17 + 0.16 * y + house * (1.0 - y)
    });
    let (a, b) = pen.eye.span();
    for i in 0..22 {
        let x = a + (b - a) * ((m.r(i, 81) - go * (0.3 + 0.5 * m.r(i, 84))).rem_euclid(1.0));
        let y = 0.16 + 0.50 * m.r(i, 82);
        let r = 0.022 + 0.045 * m.r(i, 83);
        let level = m.bars[(i as usize * 5) % SPECTRUM];
        pen.disc((x, y), r, 0.62 + 0.3 * m.r(i, 85), 0.20 + 0.30 * level);
        pen.ring((x, y), r, 0.004, 0.90, 0.22);
    }
    pen.glow(lamp, 0.55, 0.62 + 0.12 * m.bass);
    pen.line((lamp.0 + 0.09, 0.90), (lamp.0 + 0.09, 0.15), 0.016, 0.06, 1.0);
    pen.path(&[(lamp.0 + 0.09, 0.16), (lamp.0 + 0.05, 0.125), (lamp.0, 0.135)], 0.012, 0.06, 1.0);
    pen.poly(&[(lamp.0 - 0.035, 0.175), (lamp.0 + 0.035, 0.175), (lamp.0 + 0.015, 0.135), (lamp.0 - 0.015, 0.135)], 0.06, 1.0);
    pen.disc((lamp.0, 0.185), 0.026, 0.99, 1.0);

    let e = pen.eye;
    let size = 0.66;
    let step = m.t * 4.1;
    let hip = |bob: f32| (0.0, -LEG * 2.0 + 0.012 + bob);
    let ground = 0.875;
    let mut c = Cast::new();
    let top = (0.045, ground - 1.115 * size);
    let hand = (0.055, ground - 0.69 * size);
    c.limb(&e, hand, add(top, (0.0, -0.02)), 0.0045, 0.0045, 0.85);
    let (feet, bob) = stride(step, 0.110, 0.060);
    let feet = feet.map(|f| add(f, (0.0, -0.022)));
    let boy = Pose { hip: hip(bob), lean: 0.03, nod: 0.10, feet, hands: [(0.10, -0.52), ((hand.0 + 0.085) / size, (hand.1 - ground) / size)], wind: 0.15, flutter: m.t };
    person(&mut c, &e, Who::Boy, boy, (-0.085, ground), size, 1.0);
    let (feet, bob) = stride(step + 0.5, 0.100, 0.055);
    let feet = feet.map(|f| add(f, (0.0, -0.022)));
    let girl = Pose { hip: hip(bob), lean: 0.0, nod: -0.12, feet, hands: [(-0.10, -0.60), (0.045 + 0.05 * step.sin(), -0.44)], wind: 0.30, flutter: m.t };
    person(&mut c, &e, Who::Girl, girl, (0.115, ground + 0.004), size * 0.93, 1.0);
    // The umbrella: a dome with a scalloped hem.
    let wide = 0.300;
    let rise = 0.150;
    let tilt = 0.05 * (m.t * 0.9).sin();
    let mut dome: Vec<P> = Vec::new();
    for i in 0..=14 {
        let a = PI * (1.0 + i as f32 / 14.0);
        dome.push((wide * a.cos(), rise * a.sin()));
    }
    for i in 0..6 {
        let x = wide * (1.0 - (i as f32 + 0.5) / 3.0);
        dome.push((x, -0.022));
        dome.push((wide * (1.0 - (i as f32 + 1.0) / 3.0), 0.004));
    }
    let put = |p: P| add((top.0, top.1 + 0.125), turn(p, tilt));
    c.show(pen, Light { from: (0.5, -0.7), fill: 0.92, rim: 0.85 });
    let q: Vec<P> = dome.iter().map(|p| put(*p)).collect();
    pen.poly(&q.iter().map(|p| add(*p, (0.004, 0.007))).collect::<Vec<_>>(), 0.05, 1.0);
    pen.poly(&q, 0.86, 1.0);
    for i in 0..3 {
        let x = [-0.68f32, 0.0, 0.68][i] * wide;
        let half = wide / 5.2;
        let foot = |x: f32| put((x, -0.012));
        pen.poly(&[put((0.0, -rise)), foot(x - half), foot(x + half)], 0.60, 0.9);
    }
    pen.line(put((0.0, -rise - 0.025)), put((0.0, -rise)), 0.007, 0.86, 1.0);

    // Everything again in the wet street.
    pen.water(ground + 0.012, m.t * 1.4, 0.55, |_, _| 0.16);
    for i in 0..9 {
        let u = (m.t * 1.1 + m.r(i, 88)).fract();
        let q = (m.t * 1.1 + m.r(i, 88)).floor() as i32;
        let p = (a + (b - a) * hash2(i * 7 + q, 89), 0.91 + 0.075 * hash2(i * 7 + q, 90));
        let r = 0.008 + 0.035 * u;
        pen.patch((p.0 - r * 1.2, p.1 - r * 0.5), (p.0 + r * 1.2, p.1 + r * 0.5), |x, y, old| {
            let d = ((x - p.0) / r).hypot((y - p.1) / (r * 0.32));
            old + (0.95 - old) * (1.0 - u) * 0.8 * (1.0 - ((d - 0.85) * 7.0).abs()).max(0.0)
        });
    }
    // Drops, but none under the umbrella.
    for i in 0..90 {
        let near = m.r(i, 91);
        let y = (m.r(i, 92) + m.t * (1.1 + 0.6 * near)).fract() * 1.1 - 0.05;
        let x = a + (b - a) * m.r(i, 93) - 0.05 * y;
        if (x - top.0).abs() < wide * 0.98 && y > top.1 + 0.02 && y < ground {
            continue;
        }
        let long = 0.022 + 0.030 * near;
        pen.line((x, y), (x - long * 0.10, y + long), 0.003, 0.95, 0.25 + 0.40 * near);
    }
}

fn boat(pen: &mut Pen, m: &Moment) {
    let sun = (0.36, 0.25);
    sky(pen, m, 0.56, sun, 0.085);
    hills(pen, 4.0 + m.seed as f32, 0.56, 0.17, 1.4, 0.34, 0.10);
    hills(pen, 8.0 + m.seed as f32, 0.57, 0.08, 2.9, 0.20, 0.04);
    // Paper lanterns let go into the sky.
    let (a, b) = pen.eye.span();
    for i in 0..15 {
        let near = m.r(i, 101);
        let y = 0.60 - ((m.r(i, 102) + m.t * (0.018 + 0.02 * near)).fract()) * 0.66;
        let x = a + (b - a) * m.r(i, 103) + 0.018 * (m.t * 0.7 + i as f32).sin();
        let s = 0.011 + 0.017 * near;
        let fade = smoothstep(0.60, 0.50, y);
        pen.glow((x, y), s * 4.5, 0.45 * fade);
        pen.poly(&[(x - s * 0.62, y + s), (x - s * 0.9, y - s * 0.5), (x - s * 0.4, y - s * 1.2), (x + s * 0.4, y - s * 1.2), (x + s * 0.9, y - s * 0.5), (x + s * 0.62, y + s)], 0.97, fade);
    }
    pen.water(0.56, m.t, 0.55 + 0.5 * m.bass, |x, d| 0.6 * (-((x - sun.0) / (0.05 + d * 0.30)).powi(2)).exp());

    let bob = 0.008 * (m.t * 1.35).sin();
    let rock = 0.022 * (m.t * 1.05).sin();
    let o = (0.0, 0.800 + bob);
    let to = |x: f32, y: f32| add(o, turn((x, y), rock));
    // Its dark image in the water, broken by ripples.
    pen.patch((-0.55, 0.80), (0.55, 0.985), |x, y, old| {
        let d = y - 0.80;
        let wave = 0.030 * ((d * 90.0 - m.t * 3.0).sin() + (d * 47.0 + m.t * 2.0).sin());
        let body = 1.0 - smoothstep(0.30, 0.46, (x + wave).abs() + d * 0.9);
        old * (1.0 - 0.62 * body * (1.0 - d * 4.6).max(0.0))
    });
    let e = pen.eye;
    let size = 0.60;
    let pull = (m.t * 1.9).sin();
    let mut c = Cast::new();
    let grip = (-0.085 - 0.045 * pull, -0.150 - 0.018 * (m.t * 1.9).cos());
    // He rows with his back to the bow, she faces him.
    let sit = |x: f32| to(x, -0.045);
    let boy = Pose {
        hip: (0.0, -0.030), lean: 0.05 - 0.16 * pull, nod: 0.02, feet: [(0.27, 0.050), (0.25, 0.055)],
        hands: [((grip.0 + 0.215) / size, (grip.1 + 0.055) / size), ((grip.0 + 0.215) / size, (grip.1 + 0.045) / size)], wind: 0.1, flutter: m.t,
    };
    c.person(&e, Who::Boy, &boy, Stand { at: sit(-0.215), size, face: 1.0, turn: rock });
    let girl = Pose {
        hip: (0.0, -0.030), lean: -0.10, nod: 0.12 + 0.05 * (m.t * 1.2).sin(), feet: [(0.24, 0.050), (0.22, 0.055)],
        hands: [(0.19, -0.075), (-0.150, 0.030)], wind: 0.25, flutter: m.t * 0.8,
    };
    c.person(&e, Who::Girl, &girl, Stand { at: sit(0.225), size: size * 0.95, face: -1.0, turn: rock });
    c.show(pen, light(sun, (0.0, 0.6), m));
    // Oar, hull, and a lantern at the bow.
    let blade = to(-0.22 + 0.11 * pull, 0.115 + 0.018 * (m.t * 1.9).cos());
    pen.line(to(grip.0, grip.1), blade, 0.014, 0.05, 1.0);
    pen.line(to(grip.0, grip.1), blade, 0.007, 0.80, 1.0);
    let hull = [(-0.50, -0.085), (-0.43, 0.030), (-0.27, 0.085), (0.0, 0.095), (0.27, 0.085), (0.43, 0.030), (0.50, -0.085), (0.38, -0.040), (0.18, -0.018), (-0.18, -0.018), (-0.38, -0.040)];
    pen.blob(&hull.map(|p| to(p.0 * 1.012, p.1 * 1.05)), 0.05, 1.0);
    pen.blob(&hull.map(|p| to(p.0, p.1)), 0.40, 1.0);
    let rail: Vec<P> = [(-0.49, -0.080), (-0.38, -0.036), (-0.18, -0.012), (0.18, -0.012), (0.38, -0.036), (0.49, -0.080)].iter().map(|p| to(p.0, p.1)).collect();
    pen.path(&rail, 0.013, 0.90, 1.0);
    let plank: Vec<P> = [(-0.40, 0.020), (-0.18, 0.045), (0.18, 0.045), (0.40, 0.020)].iter().map(|p| to(p.0, p.1)).collect();
    pen.path(&plank, 0.005, 0.18, 0.9);
    let l = to(0.475, -0.150);
    pen.glow(l, 0.17, 0.55 + 0.25 * m.bass);
    pen.line(to(0.475, -0.085), (l.0, l.1 - 0.02), 0.006, 0.06, 1.0);
    pen.disc(l, 0.022, 0.99, 1.0);
    pen.patch((-0.52, 0.868), (0.52, 0.900), |x, y, old| {
        let d = ((y - 0.880 - 0.006 * (x * 20.0 + m.t * 3.0).sin()) / 0.007).abs();
        old + (0.92 - old) * (1.0 - d).max(0.0) * 0.8 * (1.0 - (x / 0.5).powi(4)).max(0.0)
    });
}

fn dance(pen: &mut Pen, m: &Moment) {
    let back = (0.0, 0.42);
    pen.wash(|x, y, _| {
        let d = (x - back.0).hypot((y - back.1) * 1.1);
        0.13 + 0.42 * (-d * d * 3.2).exp() + 0.05 * y
    });
    let (a, b) = pen.eye.span();
    // Leaves around the yard, and light in the distance.
    for i in 0..18 {
        let p = (a + (b - a) * m.r(i, 111), 0.30 + 0.34 * m.r(i, 112));
        pen.disc(p, 0.018 + 0.040 * m.r(i, 113), 0.80, 0.10 + 0.10 * (m.t * 0.8 + i as f32).sin().abs());
    }
    let floor = 0.830;
    pen.land(|_| floor, |x, _, d| {
        let pool = (-(x * x) * 5.0 - (d - 0.05).powi(2) * 90.0).exp();
        0.20 + 0.55 * pool
    });
    // Strings of lights: every bulb listens to its own part of the music.
    for (k, (y0, sag, seed)) in [(0.10, 0.15, 0), (0.02, 0.22, 40), (0.20, 0.09, 80)].into_iter().enumerate() {
        let n = 15;
        let at = |u: f32| {
            let x = a + (b - a) * u;
            let v = (u * 2.0 + 0.35 * k as f32).fract();
            (x, y0 + sag * 4.0 * v * (1.0 - v) + 0.006 * (m.t * 0.9 + u * 9.0).sin())
        };
        let line: Vec<P> = (0..=60).map(|i| at(i as f32 / 60.0)).collect();
        for q in line.windows(2).filter(|q| (q[0].1 - q[1].1).abs() < 0.08) {
            pen.line(q[0], q[1], 0.003, 0.08, 0.8);
        }
        for i in 0..n {
            let p = at((i as f32 + 0.5) / n as f32);
            let level = m.bars[(i * 4 + seed / 8) % SPECTRUM].min(1.0);
            pen.glow(p, 0.060 + 0.035 * level, 0.35 + 0.45 * level);
            pen.disc(p, 0.0115, 0.99, 1.0);
        }
    }

    let e = pen.eye;
    let size = 0.70;
    let sway = (m.beat * PI * 0.5).sin();
    // Every now and then she turns under his arm.
    let cycle = (m.age / 2.6 + 0.15).fract();
    let spin = smoothstep(0.35, 0.85, cycle);
    let face = -(spin * TAU).cos();
    let up = (spin * PI).sin();
    pen.patch((-0.34, floor), (0.40, floor + 0.075), |x, y, old| {
        old * (1.0 - 0.6 * (1.0 - ((x - 0.02) / 0.30).powi(2) - ((y - floor - 0.030) / 0.026).powi(2)).max(0.0))
    });
    let ground = floor + 0.030;
    let hold = lerp((0.045 + 0.02 * sway, ground - 0.62 * size), (0.075, ground - 1.06 * size), up);
    let mut c = Cast::new();
    let place = |x: f32| (x + 0.016 * sway, ground);
    let pose = |hands: [P; 2], lean: f32, wind: f32, step: f32| Pose {
        hip: (0.0, -LEG * 2.0 - 0.014 + 0.004 * sway.abs()),
        lean, nod: 0.10, wind, flutter: m.t,
        feet: [(0.055 - 0.02 * step, -0.022 - 0.012 * step.max(0.0)), (-0.045 + 0.02 * step, -0.022 - 0.012 * (-step).max(0.0))],
        hands,
    };
    let (bx, gx) = (-0.125, 0.140);
    let local = |p: P, at: P, face: f32, s: f32| ((p.0 - at.0) / s * face, (p.1 - at.1) / s);
    let (bp, gp) = (place(bx), place(gx));
    let waist = (gx - 0.030 * size + 0.016 * sway, ground - (LEG * 2.0 + 0.10) * size);
    person(&mut c, &e, Who::Girl, pose(
        [local(add(bp, (0.03, -(LEG * 2.0 + TORSO) * size)), gp, face.signum(), size * 0.94), local(hold, gp, face, size * 0.94)].map(|p: P| (p.0.clamp(-0.28, 0.28), p.1)),
        0.02 + 0.04 * sway, 0.25 * sway + 1.1 * up, sway), gp, size * 0.94, if face.abs() < 0.25 { 0.25 * if face < 0.0 { -1.0 } else { 1.0 } } else { face });
    person(&mut c, &e, Who::Boy, pose([local(hold, bp, 1.0, size), local(lerp(waist, add(waist, (-0.05, 0.02)), up), bp, 1.0, size)], 0.03 - 0.04 * sway, 0.1, -sway), bp, size, 1.0);
    c.show(pen, Light { from: (0.1, -1.0), fill: 0.95, rim: 0.85 });
    petals(pen, m, 12, 0.95);
}

fn close(pen: &mut Pen, m: &Moment) {
    let sun = (0.0, 0.47);
    sky(pen, m, 0.86, sun, 0.15 + 0.012 * m.bass);
    hills(pen, 6.0 + m.seed as f32, 0.92, 0.13, 1.5, 0.36, 0.08);
    for i in 0..9 {
        let p = (-0.9 + 1.8 * m.r(i, 121), 0.10 + 0.75 * m.r(i, 122));
        pen.disc(p, 0.020 + 0.045 * m.r(i, 123), 0.95, 0.13);
    }
    let e = pen.eye;
    // Foreheads meet, slowly.
    let near = smoothstep(0.0, 2.2, m.age);
    let breath = 0.004 * (m.t * 1.6).sin();
    let mut c = Cast::new();
    let s = 0.60;
    for girl in [false, true] {
        let side = if girl { -1.0 } else { 1.0 };
        let nod = if girl { -0.10 } else { 0.14 } * (0.6 + 0.4 * near);
        let mid = (-side * (0.305 - 0.028 * near), if girl { 0.525 } else { 0.475 } + breath * side);
        let to = |x: f32, y: f32| {
            let q = turn((x, y), nod);
            (mid.0 + side * q.0 * s, mid.1 + q.1 * s)
        };
        let v = if girl { 0.80 } else { 0.70 };
        let w = |k: f32| 0.022 * (m.t * 1.5 - k).sin();
        // Shoulders.
        if girl {
            c.shape(&e, &[to(0.10, 0.50), to(0.13, 0.66), to(0.20, 0.80), to(0.22, 1.10), to(-0.75, 1.10), to(-0.55, 0.80), to(-0.25, 0.68), to(-0.16, 0.45)], 0.58);
            // Long hair, down the back and into the wind.
            c.shape(&e, &[
                to(0.12, -0.52), to(-0.18, -0.53), to(-0.42, -0.34), to(-0.50, -0.04), to(-0.56 + w(0.0), 0.28), to(-0.72 + w(1.0) * 2.0, 0.60),
                to(-0.60 + w(2.0) * 2.0, 0.90), to(-0.34, 0.72), to(-0.20, 0.42), to(-0.08, 0.10),
            ], 0.08);
        } else {
            c.shape(&e, &[to(0.06, 0.50), to(0.12, 0.66), to(0.30, 0.82), to(0.36, 1.15), to(-0.85, 1.15), to(-0.66, 0.80), to(-0.32, 0.64), to(-0.22, 0.40)], 0.90);
        }
        let (nose, chin) = if girl { (0.0, 0.0) } else { (0.012, 0.018) };
        c.shape(&e, &[
            to(-0.02, 0.70), to(0.06, 0.52), to(0.18, 0.475 + chin), to(0.315 + chin, 0.475 + chin), to(0.365 + chin, 0.415), to(0.350, 0.355), to(0.392, 0.315), to(0.372, 0.280),
            to(0.400, 0.245), to(0.366, 0.195), to(0.416 + nose, 0.150), to(0.430 + nose, 0.112), to(0.398, 0.030), to(0.352, -0.050), to(0.372, -0.120), to(0.352, -0.270), to(0.240, -0.420),
            to(0.0, -0.48), to(-0.24, -0.38), to(-0.32, -0.10), to(-0.24, 0.18), to(-0.20, 0.44), to(-0.24, 0.70),
        ], v);
        // Lashes, brow, a smile and a blush.
        let lid = [to(0.215, 0.020), to(0.262, 0.046), to(0.312, 0.030)];
        c.mark(&e, lid[0], lid[1], 0.0060, 0.06);
        c.mark(&e, lid[1], lid[2], 0.0060, 0.06);
        for k in 0..3 {
            let u = 0.30 + 0.35 * k as f32;
            let p = lerp(lid[0], lid[2], u);
            let q = to(0.235 + 0.048 * k as f32, 0.082);
            c.mark(&e, add(p, (0.0, 0.010)), q, if girl { 0.0036 } else { 0.0018 }, 0.06);
        }
        let thick = if girl { 0.0050 } else { 0.0085 };
        c.mark(&e, to(0.180, -0.080), to(0.262, -0.118), thick, 0.09);
        c.mark(&e, to(0.262, -0.118), to(0.335, -0.098), thick, 0.09);
        c.mark(&e, to(0.268, 0.262), to(0.330, 0.288), 0.0045, 0.14);
        c.mark(&e, to(0.330, 0.288), to(0.372, 0.284), 0.0045, 0.14);
        c.mark(&e, to(0.215, 0.170), to(0.255, 0.165), 0.028, v * 0.80);
        // Ear, then the hair over it.
        c.mark(&e, to(-0.055, 0.050), to(-0.045, 0.120), 0.030, v * 0.80);
        if girl {
            c.shape(&e, &[
                to(0.372, -0.215), to(0.335, -0.390), to(0.200, -0.530), to(-0.03, -0.590), to(-0.31, -0.490), to(-0.46, -0.20), to(-0.44, 0.12), to(-0.30, 0.30),
                to(-0.14, 0.26), to(-0.055, 0.08), to(0.020, -0.090), to(0.150, -0.205), to(0.280, -0.225),
            ], 0.08);
            // A loose strand in front of the ear.
            c.shape(&e, &[to(0.02, -0.12), to(0.055, 0.02), to(0.045 + w(0.5) * 0.4, 0.16), to(0.015 + w(1.0) * 0.6, 0.30), to(0.000, 0.16), to(-0.03, 0.0)], 0.08);
            for k in 0..5 {
                let q = k as f32 * 0.055;
                c.mark(&e, to(0.10 - q * 1.4, -0.50 + q * 0.3), to(-0.16 - q, -0.16), 0.0035, 0.32);
                c.mark(&e, to(-0.16 - q, -0.16), to(-0.24 - q * 1.3 + w(q), 0.26), 0.0035, 0.32);
            }
            // Flowers in her hair.
            for (x, y, r) in [(-0.10, 0.06, 0.036), (-0.17, -0.03, 0.030), (-0.06, -0.05, 0.026)] {
                for i in 0..5 {
                    let a = i as f32 * TAU / 5.0;
                    let p = to(x + r * a.cos(), y + r * a.sin());
                    c.mark(&e, p, p, r * 0.42, 0.98);
                }
                let p = to(x, y);
                c.mark(&e, p, p, r * 0.24, 0.45);
            }
        } else {
            c.shape(&e, &[to(0.10, -0.40), to(-0.02, -0.12), to(-0.08, 0.06), to(-0.13, 0.20), to(-0.24, 0.22), to(-0.34, 0.0), to(-0.36, -0.26), to(-0.18, -0.46)], 0.07);
            for (x, y, r) in [
                (0.320, -0.330, 0.070), (0.250, -0.420, 0.085), (0.140, -0.490, 0.095), (0.010, -0.530, 0.100), (-0.120, -0.500, 0.100), (-0.240, -0.420, 0.100),
                (-0.320, -0.300, 0.095), (-0.355, -0.150, 0.085), (-0.330, -0.010, 0.080), (-0.280, 0.110, 0.070), (0.120, -0.390, 0.095), (0.215, -0.330, 0.060),
            ] {
                let p = to(x, y + 0.004 * (m.t * 1.4 + x * 9.0).sin());
                c.limb(&e, p, p, r * s, r * s, 0.07);
                c.mark(&e, to(x - r * 0.4, y - r * 0.35), to(x + r * 0.3, y - r * 0.55), 0.0035, 0.30);
            }
        }
    }
    c.show(pen, Light { from: (0.0, -0.2), fill: 0.92, rim: 0.0 });
    // The sun shines through between them.
    pen.glow((0.0, 0.50), 0.36, 0.40 + 0.15 * m.bass);
    petals(pen, m, 14, 0.96);
}

fn kite(pen: &mut Pen, m: &Moment) {
    let sun = (0.52, 0.56);
    sky(pen, m, 0.82, sun, 0.090);
    let go = m.t * 0.22;
    hills(pen, 3.0 + go * 0.12, 0.84, 0.20, 1.1, 0.48, 0.10);
    hills(pen, 6.0 + go * 0.30, 0.90, 0.13, 1.8, 0.34, 0.06);
    let hill = |x: f32| 0.865 - 0.055 * (x * 1.15 - 0.25).cos() + 0.004 * ((x + go) * 17.0).sin();
    // Balloons that got away.
    for i in 0..5 {
        let y = 0.78 - (m.r(i, 131) + m.t * 0.035).fract() * 0.95;
        let x = -0.62 + 0.26 * i as f32 + 0.02 * (m.t * 0.8 + i as f32 * 2.0).sin();
        let s = 0.020 + 0.012 * m.r(i, 132);
        pen.path(&[(x, y + s), (x + 0.005, y + s * 2.6), (x - 0.004, y + s * 4.0)], 0.003, 0.15, 0.8);
        pen.blob(&[(x, y - s * 1.15), (x + s, y - s * 0.2), (x, y + s * 1.2), (x - s, y - s * 0.2)], [0.94, 0.26, 0.66][i as usize % 3], 0.95);
        pen.disc((x - s * 0.35, y - s * 0.45), s * 0.20, 0.99, 0.9);
    }
    pen.land(hill, |x, _, d| 0.15 + 0.10 * noise2((x + go) * 46.0, d * 70.0));

    let e = pen.eye;
    let size = 0.56;
    let step = m.t * 6.6;
    let (bx, gx) = (0.215, -0.150);
    let mut c = Cast::new();
    let runner = |phase: f32, hands: [P; 2], wind: f32| {
        let (feet, bob) = stride(phase, 0.175, 0.150);
        Pose { hip: (0.0, -LEG * 1.93 + bob * 1.8), lean: 0.20, nod: -0.22, feet: feet.map(|f| add(f, (-0.02, -0.022))), hands, wind, flutter: m.t * 1.6 }
    };
    let feet_at = |x: f32| (x, hill(x) + 0.012 - 0.012 * (step * 2.0).sin().abs());
    let (bp, gp) = (feet_at(bx), feet_at(gx));
    // Hand in hand; his other hand holds the string.
    let joined = ((bx + gx) * 0.5, lerp(bp, gp, 0.5).1 - 0.60 * size + 0.010 * (step * 2.0).sin());
    let string = (bx - 0.045, bp.1 - 0.985 * size);
    let at = |p: P, o: P, s: f32| ((p.0 - o.0) / s, (p.1 - o.1) / s);
    let g = size * 0.94;
    person(&mut c, &e, Who::Girl, runner(step + 0.7, [at(joined, gp, g), (-0.16 + 0.05 * step.sin(), -0.60)], 1.35), gp, g, 1.0);
    person(&mut c, &e, Who::Boy, runner(step, [at(joined, bp, size), at(string, bp, size)], 0.7), bp, size, 1.0);
    // The kite dances on the end of a slack line.
    let k = (-0.40 + 0.045 * (m.t * 1.1).sin(), 0.185 + 0.030 * (m.t * 1.7).sin());
    let lean = 0.38 + 0.16 * (m.t * 1.3).sin();
    let to = |x: f32, y: f32| add(k, turn((x, y), lean));
    let line: Vec<P> = (0..=14)
        .map(|i| {
            let u = i as f32 / 14.0;
            add(lerp(string, k, u), (0.0, 0.10 * (u * PI).sin()))
        })
        .collect();
    pen.path(&line, 0.003, 0.95, 0.75);
    let tail: Vec<P> = (0..=16)
        .map(|i| {
            let u = i as f32 / 16.0;
            to(0.030 * (u * 9.0 - m.t * 5.0).sin() * u.sqrt() - 0.05 * u, 0.125 + 0.24 * u)
        })
        .collect();
    pen.path(&tail, 0.006, 0.12, 1.0);
    for q in tail.iter().skip(4).step_by(4) {
        pen.poly(&[add(*q, (-0.020, -0.010)), add(*q, (0.020, 0.010)), add(*q, (0.020, -0.010)), add(*q, (-0.020, 0.010))], 0.94, 1.0);
    }
    pen.poly(&[to(0.0, -0.118), to(0.092, 0.0), to(0.0, 0.138), to(-0.092, 0.0)], 0.05, 1.0);
    pen.poly(&[to(0.0, -0.106), to(0.080, 0.0), to(0.0, 0.0)], 0.96, 1.0);
    pen.poly(&[to(0.0, -0.106), to(-0.080, 0.0), to(0.0, 0.0)], 0.62, 1.0);
    pen.poly(&[to(0.0, 0.124), to(0.080, 0.0), to(0.0, 0.0)], 0.62, 1.0);
    pen.poly(&[to(0.0, 0.124), to(-0.080, 0.0), to(0.0, 0.0)], 0.30, 1.0);
    c.show(pen, light(sun, (0.0, 0.6), m));
    let (a, b) = pen.eye.span();
    let low = |x: f32| hill(x) + 0.05;
    grass(pen, m, low, a, b, 60, 0.055, 0.08, go);
    flowers(pen, m, |x| hill(x) + 0.075, a, b, 26, go);
}
