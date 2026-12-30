//! A small puppet theatre: soft shapes on a plate, and a girl and a boy built
//! from them who can walk, ride, sit and dance.

use super::plate::Plate;
use std::f32::consts::{PI, TAU};

pub type P = (f32, f32);

pub fn add(a: P, b: P) -> P {
    (a.0 + b.0, a.1 + b.1)
}

pub fn lerp(a: P, b: P, t: f32) -> P {
    (a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t)
}

pub fn turn(p: P, angle: f32) -> P {
    let (s, c) = angle.sin_cos();
    (p.0 * c - p.1 * s, p.0 * s + p.1 * c)
}

/// Where the viewer stands. Scenes are measured in heights of the window: x is 0
/// at their subject, y runs from 0 at the top to 1 at the bottom.
#[derive(Clone, Copy, Default)]
pub struct Eye {
    pub w: f32,
    pub h: f32,
    pub zoom: f32,
    pub pan: P,
    /// Place of the subject across the window, 0 to 1.
    pub at: f32,
    /// Seen in a mirror.
    pub mirror: bool,
}

impl Eye {
    pub fn px(&self, (x, y): P) -> P {
        let k = self.len(1.0);
        let x = self.at * self.w + (x - self.pan.0) * k;
        (if self.mirror { self.w - x } else { x }, (y - 0.5 - self.pan.1) * k + self.h * 0.5)
    }

    pub fn back(&self, x: f32, y: f32) -> P {
        let k = self.len(1.0);
        let x = if self.mirror { self.w - x } else { x };
        ((x - self.at * self.w) / k + self.pan.0, (y - self.h * 0.5) / k + 0.5 + self.pan.1)
    }

    pub fn len(&self, v: f32) -> f32 {
        v * self.h * self.zoom
    }

    /// Left and right end of what is visible.
    pub fn span(&self) -> P {
        let (a, b) = (self.back(0.0, 0.0).0, self.back(self.w, 0.0).0);
        (a.min(b), a.max(b))
    }
}

/// Part of a figure, in pixels.
enum Part {
    Limb(P, P, f32, f32),
    Shape(Vec<P>),
}

pub struct Pen<'a> {
    pub plate: &'a mut Plate,
    pub eye: Eye,
}

impl Pen<'_> {
    /// Shade every pixel: `f(x, y, old)` in scene units.
    pub fn wash(&mut self, f: impl Fn(f32, f32, f32) -> f32 + Sync) {
        let e = self.eye;
        self.plate.map(|x, y, old| {
            let p = e.back(x as f32 + 0.5, y as f32 + 0.5);
            f(p.0, p.1, old)
        });
    }

    /// `wash` limited to a box.
    pub fn patch(&mut self, a: P, b: P, f: impl Fn(f32, f32, f32) -> f32 + Sync) {
        let e = self.eye;
        let (a, b) = (e.px(a), e.px(b));
        self.plate.map_rect((a.0.min(b.0), a.1.min(b.1)), (a.0.max(b.0), a.1.max(b.1)), |x, y, old| {
            let p = e.back(x as f32 + 0.5, y as f32 + 0.5);
            f(p.0, p.1, old)
        });
    }

    /// Everything below the line `top(x)`. `tone(x, y, depth)` shades it.
    pub fn land(&mut self, top: impl Fn(f32) -> f32 + Sync, tone: impl Fn(f32, f32, f32) -> f32 + Sync) {
        let k = self.eye.len(1.0);
        self.wash(|x, y, old| {
            let d = y - top(x);
            let a = (d * k + 0.5).clamp(0.0, 1.0);
            if a > 0.0 { old + (tone(x, y, d.max(0.0)) - old) * a } else { old }
        });
    }

    pub fn line(&mut self, a: P, b: P, width: f32, v: f32, alpha: f32) {
        let (a, b, w) = (self.eye.px(a), self.eye.px(b), self.eye.len(width).max(1.0));
        self.plate.line(a, b, w, v, alpha);
    }

    pub fn path(&mut self, p: &[P], width: f32, v: f32, alpha: f32) {
        for q in p.windows(2) {
            self.line(q[0], q[1], width, v, alpha);
        }
    }

    pub fn disc(&mut self, at: P, r: f32, v: f32, alpha: f32) {
        let p = self.eye.px(at);
        self.plate.disc(p.0, p.1, self.eye.len(r).max(0.6), v, alpha);
    }

    pub fn ring(&mut self, at: P, r: f32, width: f32, v: f32, alpha: f32) {
        let p = self.eye.px(at);
        self.plate.ring(p.0, p.1, self.eye.len(r), self.eye.len(width).max(1.0), v, alpha);
    }

    /// Light that fades out over `r`.
    pub fn glow(&mut self, at: P, r: f32, strength: f32) {
        self.patch((at.0 - r, at.1 - r), (at.0 + r, at.1 + r), |x, y, old| {
            let d = ((x - at.0).hypot(y - at.1) / r).min(1.0);
            old + (1.0 - old) * strength * (1.0 - d) * (1.0 - d)
        });
    }

    /// Smooth closed outline through the points, filled.
    pub fn blob(&mut self, p: &[P], v: f32, alpha: f32) {
        let q: Vec<P> = smooth(p).into_iter().map(|p| self.eye.px(p)).collect();
        fill(self.plate, &q, v, alpha);
    }

    pub fn poly(&mut self, p: &[P], v: f32, alpha: f32) {
        let q: Vec<P> = p.iter().map(|p| self.eye.px(*p)).collect();
        fill(self.plate, &q, v, alpha);
    }

    /// The picture above `line`, upside down in the water below it. `swell` is
    /// the size of the waves; `light` lifts their crests.
    pub fn water(&mut self, line: f32, t: f32, swell: f32, light: impl Fn(f32, f32) -> f32 + Sync) {
        let (e, w, h) = (self.eye, self.plate.w, self.plate.h);
        let edge = e.px((0.0, line)).1.max(0.0);
        if edge as usize >= h || w == 0 {
            return;
        }
        let above = self.plate.v[..(edge.ceil() as usize).max(1) * w].to_vec();
        let rows = above.len() / w;
        self.plate.map_rect((0.0, edge), (w as f32, h as f32), |x, y, _| {
            let d = (y as f32 + 0.5 - edge) / e.len(1.0);
            let (sx, _) = e.back(x as f32 + 0.5, 0.0);
            // Waves look longer and slower the closer they are.
            let far = 1.0 / (d + 0.035);
            let wave = (far * 1.9 + t * 2.1 + sx * 2.0).sin() * 0.6 + (far * 3.7 - t * 1.6 - sx * 5.0).sin() * 0.4;
            let dx = wave * swell * (0.012 + d * 0.16) * e.len(1.0);
            let up = edge - (d * 0.92 + wave * swell * 0.03 * d) * e.len(1.0) - 1.0;
            let ix = (x as f32 + dx).clamp(0.0, w as f32 - 1.0) as usize;
            let iy = (up.max(0.0) as usize).min(rows - 1);
            let crest = wave.max(0.0).powi(3);
            let v = above[iy * w + ix] * (0.80 - 0.45 * d.min(1.0));
            v + (1.0 - v) * crest * light(sx, d)
        });
    }
}

/// Closed curve through the points.
pub fn smooth(p: &[P]) -> Vec<P> {
    let n = p.len();
    let mut out = Vec::with_capacity(n * 6);
    for i in 0..n {
        let (a, b, c, d) = (p[(i + n - 1) % n], p[i], p[(i + 1) % n], p[(i + 2) % n]);
        for k in 0..6 {
            let t = k as f32 / 6.0;
            let f = |a: f32, b: f32, c: f32, d: f32| {
                0.5 * (2.0 * b + (c - a) * t + (2.0 * a - 5.0 * b + 4.0 * c - d) * t * t + (3.0 * b - a - 3.0 * c + d) * t * t * t)
            };
            out.push((f(a.0, b.0, c.0, d.0), f(a.1, b.1, c.1, d.1)));
        }
    }
    out
}

/// Fill an outline with smooth edges. Overlapping parts stay solid.
fn fill(plate: &mut Plate, p: &[P], v: f32, alpha: f32) {
    const SUB: i32 = 4;
    let (w, h) = (plate.w as f32, plate.h as f32);
    let bound = |f: fn(f32, f32) -> f32, k: fn(&P) -> f32, z: f32| p.iter().map(k).fold(z, f);
    let (x0, x1) = (bound(f32::min, |p| p.0, f32::MAX).max(0.0), bound(f32::max, |p| p.0, f32::MIN).min(w));
    let (y0, y1) = (bound(f32::min, |p| p.1, f32::MAX).max(0.0), bound(f32::max, |p| p.1, f32::MIN).min(h));
    if p.len() < 3 || x0 >= x1 || y0 >= y1 {
        return;
    }
    let left = x0.floor() as i32;
    let mut cover = vec![0.0f32; (x1.ceil() as i32 - left) as usize + 1];
    let mut cuts: Vec<(f32, i32)> = Vec::new();
    for y in y0.floor() as i32..y1.ceil() as i32 {
        cover.fill(0.0);
        for s in 0..SUB {
            let sy = y as f32 + (s as f32 + 0.5) / SUB as f32;
            cuts.clear();
            for i in 0..p.len() {
                let (a, b) = (p[i], p[(i + 1) % p.len()]);
                if (a.1 <= sy) != (b.1 <= sy) {
                    cuts.push((a.0 + (sy - a.1) / (b.1 - a.1) * (b.0 - a.0), if a.1 < b.1 { 1 } else { -1 }));
                }
            }
            cuts.sort_by(|a, b| a.0.total_cmp(&b.0));
            let mut wind = 0;
            for k in 0..cuts.len().saturating_sub(1) {
                wind += cuts[k].1;
                if wind == 0 {
                    continue;
                }
                let (a, b) = (cuts[k].0.max(x0) - left as f32, cuts[k + 1].0.min(x1) - left as f32);
                for (x, c) in cover.iter_mut().enumerate().take(b.max(0.0).ceil() as usize).skip(a.max(0.0) as usize) {
                    *c += (b.min(x as f32 + 1.0) - a.max(x as f32)).max(0.0) / SUB as f32;
                }
            }
        }
        for (x, c) in cover.iter().enumerate().filter(|(_, c)| **c > 0.0) {
            plate.blend(left + x as i32, y, v, c.min(1.0) * alpha);
        }
    }
}

/// Smooth limb that tapers from `ra` to `rb`.
fn limb(plate: &mut Plate, a: P, b: P, ra: f32, rb: f32, v: f32, alpha: f32) {
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let len2 = (dx * dx + dy * dy).max(1e-6);
    let pad = ra.max(rb) + 1.0;
    plate.map_rect((a.0.min(b.0) - pad, a.1.min(b.1) - pad), (a.0.max(b.0) + pad, a.1.max(b.1) + pad), |x, y, old| {
        let (px, py) = (x as f32 + 0.5 - a.0, y as f32 + 0.5 - a.1);
        let t = ((px * dx + py * dy) / len2).clamp(0.0, 1.0);
        let d = (px - dx * t).hypot(py - dy * t) - (ra + (rb - ra) * t);
        old + (v - old) * (0.5 - d).clamp(0.0, 1.0) * alpha
    });
}

#[derive(Clone, Copy, PartialEq)]
pub enum Who {
    Girl,
    Boy,
}

/// A pose, seen from the side and facing right. A standing figure is 1 high;
/// y runs downwards.
#[derive(Clone, Copy)]
pub struct Pose {
    pub hip: P,
    /// Tilt of the back, forwards.
    pub lean: f32,
    /// Extra tilt of the head.
    pub nod: f32,
    /// Far foot, near foot.
    pub feet: [P; 2],
    pub hands: [P; 2],
    /// How hard hair and dress stream backwards, -1 to 1 and beyond.
    pub wind: f32,
    /// Phase of their flutter.
    pub flutter: f32,
}

pub const LEG: f32 = 0.235;
const ARM: f32 = 0.150;
pub const TORSO: f32 = 0.275;

/// Middle joint of a limb with two parts of `l` each.
pub fn joint(a: P, b: P, l: f32, side: f32) -> P {
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let d = dx.hypot(dy).max(1e-4);
    let out = (l * l - (d * 0.5).min(l) * (d * 0.5).min(l)).sqrt() * side;
    (a.0 + dx * 0.5 - dy / d * out, a.1 + dy * 0.5 + dx / d * out)
}

/// How a figure stands in the scene.
#[derive(Clone, Copy)]
pub struct Stand {
    /// Place of the pose's origin.
    pub at: P,
    pub size: f32,
    /// 1 faces right, -1 left. In between, the figure turns round.
    pub face: f32,
    /// Rotation of the whole figure about its origin.
    pub turn: f32,
}

/// Light on the figures.
#[derive(Clone, Copy)]
pub struct Light {
    /// Where it comes from, as a direction.
    pub from: P,
    /// 0 keeps them as shadows, 1 shows them in full.
    pub fill: f32,
    pub rim: f32,
}

pub struct Cast {
    parts: Vec<(Part, f32)>,
    marks: Vec<(P, P, f32, f32)>,
}

impl Cast {
    pub fn new() -> Self {
        Self { parts: Vec::new(), marks: Vec::new() }
    }

    /// Free limb in scene units.
    pub fn limb(&mut self, e: &Eye, a: P, b: P, ra: f32, rb: f32, v: f32) {
        self.parts.push((Part::Limb(e.px(a), e.px(b), e.len(ra), e.len(rb)), v));
    }

    pub fn shape(&mut self, e: &Eye, p: &[P], v: f32) {
        self.parts.push((Part::Shape(smooth(p).into_iter().map(|p| e.px(p)).collect()), v));
    }

    pub fn mark(&mut self, e: &Eye, a: P, b: P, r: f32, v: f32) {
        self.marks.push((e.px(a), e.px(b), e.len(r), v));
    }

    /// Draw everything collected: a dark edge, a rim of light, then the parts.
    pub fn show(self, pen: &mut Pen, l: Light) {
        let edge = pen.eye.len(0.0055).clamp(0.7, 1.7);
        let norm = l.from.0.hypot(l.from.1).max(1e-3);
        let side = if pen.eye.mirror { -1.0 } else { 1.0 };
        let rim = (l.from.0 / norm * side * edge * 0.9, l.from.1 / norm * edge * 0.9);
        let stroke = |plate: &mut Plate, part: &Part, off: P, grow: f32, v: f32, alpha: f32| match part {
            Part::Limb(a, b, ra, rb) => limb(plate, add(*a, off), add(*b, off), ra + grow, rb + grow, v, alpha),
            Part::Shape(p) => {
                let q: Vec<P> = p.iter().map(|p| add(*p, off)).collect();
                fill(plate, &q, v, alpha);
                if grow > 0.0 {
                    for i in 0..q.len() {
                        limb(plate, q[i], q[(i + 1) % q.len()], grow, grow, v, alpha);
                    }
                }
            }
        };
        for (p, _) in &self.parts {
            stroke(pen.plate, p, (0.0, 0.0), edge, 0.05, 1.0);
        }
        if l.rim > 0.0 {
            for (p, _) in &self.parts {
                stroke(pen.plate, p, rim, 0.0, 0.97, l.rim);
            }
        }
        for (p, v) in &self.parts {
            stroke(pen.plate, p, (0.0, 0.0), 0.0, 0.05 + (v - 0.05) * l.fill, 1.0);
        }
        for (a, b, r, v) in &self.marks {
            limb(pen.plate, *a, *b, r.max(0.5), r.max(0.5), 0.05 + (v - 0.05) * l.fill, (r / 0.5).min(1.0));
        }
    }

    /// Add the girl or the boy.
    pub fn person(&mut self, e: &Eye, who: Who, b: &Pose, s: Stand) {
        let girl = who == Who::Girl;
        let to = |p: P| {
            let q = turn((p.0 * s.face, p.1), s.turn);
            (s.at.0 + q.0 * s.size, s.at.1 + q.1 * s.size)
        };
        let k = s.size;
        let up = |d: P| add(b.hip, turn(d, b.lean));
        let shoulder = up((0.0, -TORSO));
        let neck = up((0.004, -TORSO - 0.035));
        let tilt = b.lean * 0.45 + b.nod;
        let head = |d: P| add(neck, turn(add(d, (0.018, -0.088)), tilt));
        let wave = |k: f32| (b.flutter * 5.0 - k).sin() * 0.020 * (0.35 + b.wind.abs().min(1.6));

        let (skin, hair) = (if girl { 0.86 } else { 0.78 }, 0.07);
        let (top, legs) = if girl { (0.62, skin) } else { (0.90, 0.22) };
        let knees = [joint(b.hip, b.feet[0], LEG, -1.0), joint(b.hip, b.feet[1], LEG, -1.0)];
        let elbows = [joint(shoulder, b.hands[0], ARM, 1.0), joint(shoulder, b.hands[1], ARM, 1.0)];

        let arm = |c: &mut Self, i: usize, shade: f32| {
            let r = if girl { 0.021 } else { 0.028 };
            let sleeve = if girl { lerp(shoulder, elbows[i], 0.55) } else { elbows[i] };
            c.limb(e, to(shoulder), to(elbows[i]), r * k, r * 0.9 * k, skin * shade);
            c.limb(e, to(elbows[i]), to(b.hands[i]), r * 0.88 * k, r * 0.72 * k, skin * shade);
            c.limb(e, to(shoulder), to(sleeve), r * 1.28 * k, r * 1.18 * k, top * shade);
        };
        let leg = |c: &mut Self, i: usize, shade: f32| {
            let (r0, r1, r2) = if girl { (0.040, 0.027, 0.018) } else { (0.050, 0.038, 0.029) };
            c.limb(e, to(b.hip), to(knees[i]), r0 * k, r1 * k, legs * shade);
            c.limb(e, to(knees[i]), to(b.feet[i]), r1 * k, r2 * k, legs * shade);
            let toe = add(b.feet[i], (0.052, 0.012));
            c.limb(e, to(add(b.feet[i], (-0.006, 0.008))), to(toe), 0.023 * k, 0.017 * k, if girl { 0.95 } else { 0.97 } * shade);
        };
        arm(self, 0, 0.74);
        leg(self, 0, 0.72);
        leg(self, 1, 1.0);
        if girl {
            // Hair behind the back.
            let w = b.wind;
            let lock = [
                head((0.010, -0.092)), head((-0.066, -0.070)), head((-0.100 - 0.01 * w, 0.0)),
                head((-0.108 - 0.05 * w, 0.10 - 0.02 * w)), head((-0.120 - 0.13 * w + wave(1.0), 0.20 - 0.07 * w)),
                head((-0.100 - 0.20 * w + wave(2.0), 0.285 - 0.13 * w + wave(1.4))), head((-0.052 - 0.12 * w + wave(1.5), 0.225 - 0.07 * w)),
                head((-0.030 - 0.05 * w, 0.12)), head((-0.010, 0.040)),
            ];
            let skirt = {
                let (front, back) = if knees[0].0 > knees[1].0 { (knees[0], knees[1]) } else { (knees[1], knees[0]) };
                let sit = (front.1 - b.hip.1).min(back.1 - b.hip.1) < LEG * 0.55;
                let fall = if sit { 0.12 } else { 0.095 };
                let mut p = vec![up((0.044, -0.085)), add(front, (0.050, -0.035))];
                p.push(add(front, (0.062 - 0.03 * b.wind + wave(0.0), fall)));
                p.push(add(lerp(front, back, 0.5), (-0.01 - 0.04 * b.wind + wave(0.8), fall + 0.012)));
                p.push(add(back, (-0.070 - 0.10 * b.wind + wave(1.6), fall - 0.045 * b.wind.max(0.0))));
                p.push(add(lerp(b.hip, back, 0.4), (-0.074 - 0.04 * b.wind, 0.0)));
                p.push(up((-0.050, -0.080)));
                p
            };
            self.shape(e, &skirt.iter().map(|p| to(*p)).collect::<Vec<_>>(), top);
            // Folds.
            for q in [0.30, 0.62] {
                let hem = lerp(skirt[2], skirt[4], q);
                self.mark(e, to(lerp(skirt[0], skirt[6], q)), to(add(hem, (0.0, -0.02))), 0.0045 * k, top * 0.66);
            }
            self.limb(e, to(up((0.0, -0.075))), to(up((0.0, -TORSO + 0.025))), 0.046 * k, 0.050 * k, top);
            self.limb(e, to(shoulder), to(head((-0.012, 0.03))), 0.021 * k, 0.021 * k, skin * 0.88);
            self.shape(e, &lock.map(to), hair);
            for (i, x) in [-0.085f32, -0.06].iter().enumerate() {
                let q = i as f32;
                self.mark(e, to(head((*x, -0.02))), to(head((x - 0.02 - (0.10 + 0.03 * q) * w + wave(1.6), 0.20 - 0.07 * w))), 0.0045 * k, 0.34);
            }
        } else {
            self.limb(e, to(b.hip), to(up((0.0, -TORSO + 0.03))), 0.058 * k, 0.064 * k, top);
            let tail = [up((0.055, -0.02)), add(b.hip, (0.060 + wave(0.0) * 0.4, 0.075)), add(b.hip, (-0.060 - 0.05 * b.wind + wave(1.0) * 0.6, 0.075)), up((-0.058, -0.02))];
            self.shape(e, &tail.map(to), top);
            self.mark(e, to(up((0.030, -0.03))), to(up((0.034, -TORSO + 0.03))), 0.005 * k, 0.55);
            self.limb(e, to(shoulder), to(head((-0.010, 0.03))), 0.027 * k, 0.027 * k, skin * 0.88);
        }

        // Head: a round face with a little nose.
        self.limb(e, to(head((0.0, 0.0))), to(head((0.018, 0.026))), 0.080 * k, 0.064 * k, skin);
        self.limb(e, to(head((0.066, 0.008))), to(head((0.085, 0.015))), 0.013 * k, 0.009 * k, skin);
        if girl {
            let cap = [(0.074, -0.040), (0.050, -0.090), (-0.010, -0.108), (-0.070, -0.086), (-0.100, -0.020), (-0.086, 0.060), (-0.044, 0.060), (-0.034, 0.0), (0.004, -0.046)];
            self.shape(e, &cap.map(|p| to(head(p))), hair);
            // A flower behind the ear.
            for i in 0..5 {
                let a = i as f32 * TAU / 5.0;
                let c = (-0.034 + 0.017 * a.cos(), -0.012 + 0.017 * a.sin());
                self.mark(e, to(head(c)), to(head(c)), 0.011 * k, 0.98);
            }
        } else {
            let curls = [(0.066, -0.066, 0.030), (0.030, -0.092, 0.036), (-0.016, -0.100, 0.038), (-0.058, -0.078, 0.038), (-0.084, -0.036, 0.034), (-0.086, 0.012, 0.028)];
            for (x, y, r) in curls {
                let p = to(head((x, y)));
                self.limb(e, p, p, r * k, r * k, hair);
            }
            self.limb(e, to(head((-0.045, -0.045))), to(head((0.030, -0.062))), 0.045 * k, 0.034 * k, hair);
            self.limb(e, to(head((-0.062, 0.018))), to(head((-0.060, 0.044))), 0.022 * k, 0.012 * k, hair);
        }
        // Eyes closed in a smile, and a blush.
        let eye = [(0.030, -0.004), (0.042, -0.013), (0.055, -0.006)];
        self.mark(e, to(head(eye[0])), to(head(eye[1])), 0.0055 * k, 0.05);
        self.mark(e, to(head(eye[1])), to(head(eye[2])), 0.0055 * k, 0.05);
        self.mark(e, to(head((0.030, 0.027))), to(head((0.040, 0.027))), 0.014 * k, skin * 0.74);
        self.mark(e, to(head((0.052, 0.050))), to(head((0.068, 0.043))), 0.0055 * k, 0.12);
        arm(self, 1, 1.0);
    }
}

/// Feet of someone walking: a full step per turn of `phase`. Returns the far and
/// near foot around the hip's ground point, and how high the body bobs.
pub fn stride(phase: f32, long: f32, high: f32) -> ([P; 2], f32) {
    let foot = |a: f32| {
        let (s, c) = a.sin_cos();
        (c * long, -s.max(0.0) * high)
    };
    ([foot(phase + PI), foot(phase)], (phase * 2.0).cos() * 0.008)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn outlines_fill_evenly() {
        let mut p = Plate::default();
        p.resize(20, 10);
        fill(&mut p, &[(5.0, 5.0), (25.0, 5.0), (25.0, 25.0), (5.0, 25.0)], 1.0, 1.0);
        let sum: f32 = p.v.iter().sum();
        assert!((sum - 400.0).abs() < 1.0, "{sum}");
        fill(&mut p, &[(-50.0, -50.0), (90.0, -50.0), (90.0, 90.0), (-50.0, 90.0)], 0.5, 1.0);
        assert!(p.v.iter().all(|v| (v - 0.5).abs() < 1e-3), "clipped to the plate");
    }

    #[test]
    fn mirrors_and_back() {
        for mirror in [false, true] {
            let e = Eye { w: 300.0, h: 160.0, zoom: 1.2, pan: (0.1, -0.05), at: 0.7, mirror };
            let (x, y) = e.px((0.3, 0.6));
            let p = e.back(x, y);
            assert!((p.0 - 0.3).abs() < 1e-4 && (p.1 - 0.6).abs() < 1e-4);
        }
    }
}
