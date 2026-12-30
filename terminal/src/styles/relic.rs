//! Style 1, "Relic": a monochrome collage of carved figures, torn posters and
//! ink, annotated like a museum plate. The camera travels between compositions
//! in time with the lyrics.
//!
//! The annotations are live data: the numerals step round on the beat, the ruler
//! is the spectrum, the plumb line is the waveform and the axis is the song.

use super::{
    BREAK_SECS, Cue, Frame, LEAD, Script, Style, TrackView, ease_out, script, spoken, stamp,
    briar::{Briar, Growth},
    plate::{Place, Plate, PlateWriter, Ramp, Sprite},
    shape::{Type, is_hindi, joins},
    type_setter::{Block, Limits, load},
};
use crate::{
    beat_detector::{KICK, MID, SUB},
    lyrics::Line,
    renderer::{Rgb, TextLayer, hash2, hex, smoothstep},
    ui::{text, truncate, width},
};
use fontdue::Font;
use ratatui::buffer::Buffer;
use std::f32::consts::{PI, TAU};

/// Warm black, dusty mauve grey, bone white.
const RAMP: Ramp = Ramp([hex(0x0B0508), hex(0x736A6F), hex(0xF7F2F3)]);
const BONE: Rgb = hex(0xF7F2F3);
const ASH: Rgb = hex(0xB4AAAF);

/// Titles type themselves at this pace, since nobody sings them.
const KEY_SECS: f64 = 0.065;
/// How long a line that has been sung takes to wither.
const WITHER_SECS: f64 = 0.55;
const TRAVEL_SECS: f32 = 1.15;
const HUD_ROWS: usize = 4;

#[derive(Clone, Copy)]
enum Art {
    Head,
    Herald,
    Mourner,
    Ascent,
    Victory,
}

/// One composition. x is a fraction of the width, y and sizes of the height.
struct Shot {
    hero: Art,
    at: (f32, f32),
    size: f32,
    angle: f32,
    flip: bool,
    /// Numeral ring: centre and radius.
    ring: (f32, f32, f32),
    photo: Option<(f32, f32, f32, Art)>,
    /// Left edge, right edge and middle of the lyrics.
    text: (f32, f32, f32),
    /// Set type against the right edge.
    right: bool,
    /// Spot on the figure that the caption points to.
    mark: (f32, f32),
    /// Where the waveform hangs.
    plumb: f32,
    beam: f32,
    /// Direction the camera travels to get here, in screens.
    way: (f32, f32),
}

const SHOTS: [Shot; 5] = [
    Shot {
        hero: Art::Herald, at: (0.76, 0.53), size: 1.06, angle: 0.03, flip: false,
        ring: (0.76, 0.42, 0.62), photo: None,
        text: (0.07, 0.60, 0.47), right: false, mark: (0.66, 0.26), plumb: 0.56, beam: 0.55, way: (1.2, 0.0),
    },
    Shot {
        hero: Art::Head, at: (0.20, 0.50), size: 1.22, angle: -0.16, flip: true,
        ring: (0.98, 0.98, 0.62), photo: Some((0.88, 0.21, 0.31, Art::Victory)),
        text: (0.40, 0.93, 0.60), right: false, mark: (0.31, 0.30), plumb: 0.72, beam: 0.0, way: (-1.1, 0.9),
    },
    Shot {
        hero: Art::Mourner, at: (0.79, 0.60), size: 1.28, angle: 0.13, flip: false,
        ring: (0.05, 0.04, 0.60), photo: None,
        text: (0.07, 0.64, 0.52), right: false, mark: (0.79, 0.30), plumb: 0.66, beam: 0.35, way: (0.0, 1.3),
    },
    Shot {
        hero: Art::Victory, at: (0.19, 0.56), size: 1.20, angle: -0.12, flip: false,
        ring: (0.22, 0.52, 0.70), photo: None,
        text: (0.38, 0.94, 0.42), right: true, mark: (0.27, 0.24), plumb: 0.35, beam: 0.3, way: (1.2, -0.7),
    },
    Shot {
        hero: Art::Ascent, at: (0.77, 0.60), size: 1.14, angle: 0.10, flip: false,
        ring: (1.0, 0.10, 0.66), photo: Some((0.12, 0.23, 0.33, Art::Mourner)),
        text: (0.08, 0.62, 0.64), right: false, mark: (0.71, 0.22), plumb: 0.55, beam: 0.8, way: (-1.2, -0.6),
    },
];

struct Gone {
    block: Block,
    briar: Briar,
    at: [i32; 2],
    pos: f64,
    since: f64,
}

struct Petal {
    x: f32,
    y: f32,
    /// Seconds left.
    life: f32,
    seed: i32,
}

pub struct Relic {
    art: [Sprite; 5],
    wall: Sprite,
    /// The wall at the current window size.
    paper: Vec<f32>,
    numerals: Vec<Sprite>,
    font: Type,
    /// Condensed, for Hindi in small sizes.
    small: Type,
    plate: Plate,
    layer: TextLayer,
    writer: PlateWriter,

    shot: usize,
    since: f32,
    /// 0 as the camera leaves the last composition, 1 on arrival.
    travel: f32,
    /// How far the wall has moved, in heights.
    pan: (f32, f32),

    kick: f32,
    snare: f32,
    slip: f32,
    clock: f32,
    clock_speed: f32,
    clock_target: f32,

    block: Block,
    /// The block spans the window instead of its column.
    wide: bool,
    briar: Briar,
    /// The line before, withering, and petals on their way down.
    gone: Option<Gone>,
    petals: Vec<Petal>,
    /// Where the block was last drawn, and the song position then.
    shown: ([i32; 2], f64),
    caret: Option<(f32, f32)>,
    struck: (usize, f64),
    key: (String, usize, usize, usize, u64),
    /// When the current words appeared.
    typed: f64,
    line: Option<usize>,
    song: String,
    /// The coming line, when the terminal's own letters would not do it justice.
    coming: (String, usize, Block),
}

impl Relic {
    pub fn new() -> Self {
        macro_rules! art {
            ($($n:literal),*) => { [$(Sprite::from_png(include_bytes!(concat!("../../assets/relic/", $n, ".png")))),*] };
        }
        let serif = load(include_bytes!("../../assets/fonts/OldStandard-Bold.ttf"));
        Self {
            art: art!("head", "herald", "mourner", "ascent", "victory"),
            wall: Sprite::from_png(include_bytes!("../../assets/relic/wall.png")),
            paper: Vec::new(),
            numerals: (1..=12).map(|n| numeral(&serif, n)).collect(),
            font: Type::new(
                include_bytes!("../../assets/fonts/CourierPrime-Bold.ttf"),
                include_bytes!("../../assets/fonts/VesperLibre-Heavy.ttf"),
            ),
            small: Type::new(include_bytes!("../../assets/fonts/Khand-Bold.ttf"), include_bytes!("../../assets/fonts/Khand-Bold.ttf")),
            plate: Plate::default(),
            layer: TextLayer::default(),
            writer: PlateWriter::default(),
            shot: 0,
            since: 0.0,
            travel: 1.0,
            pan: (0.0, 0.0),
            kick: 0.0,
            snare: 0.0,
            slip: 0.0,
            clock: 0.0,
            clock_speed: 0.0,
            clock_target: 0.0,
            block: Block::default(),
            wide: false,
            briar: Briar::default(),
            gone: None,
            petals: Vec::new(),
            shown: ([0; 2], 0.0),
            caret: None,
            struck: (0, 0.0),
            key: Default::default(),
            typed: 0.0,
            line: None,
            song: String::new(),
            coming: Default::default(),
        }
    }

    fn cut(&mut self) {
        // The wall keeps the distance already covered.
        let way = SHOTS[self.shot].way;
        let e = 1.0 - ease(self.travel);
        self.pan = (self.pan.0 + way.0 * e * 0.55, self.pan.1 + way.1 * e * 0.55);
        self.shot = (self.shot + 1) % SHOTS.len();
        (self.travel, self.since) = (0.0, 0.0);
    }

    /// Advance the beat-driven parts and decide when to move on.
    fn step(&mut self, f: &Frame, new_line: bool) {
        let a = f.audio;
        let live = 1.0 - f.idle;
        let bass = a.impulse[SUB].max(a.impulse[KICK]) * live;
        let follow = 1.0 - (-f.dt * 26.0).exp();
        self.kick += (bass - self.kick) * follow;
        self.snare += (a.impulse[MID] * live - self.snare) * follow;

        if f.hit[SUB].max(f.hit[KICK]) > 0.5 {
            self.clock_target += PI / 12.0;
        }
        self.clock_target += f.dt * 0.02;
        // A stiff spring: the ring snaps round and overshoots like a clock hand.
        for _ in 0..12 {
            let dt = f.dt / 12.0;
            self.clock_speed += ((self.clock_target - self.clock) * 420.0 - self.clock_speed * 22.0) * dt;
            self.clock += self.clock_speed * dt;
        }
        if self.clock > TAU {
            (self.clock, self.clock_target) = (self.clock - TAU, self.clock_target - TAU);
        }

        self.slip = (self.slip - f.dt * 5.0).max(a.drop * live).max(if f.hit[MID] > 0.92 { 0.4 } else { 0.0 });
        self.since += f.dt * live;
        self.travel = (self.travel + f.dt / TRAVEL_SECS).min(1.0);
        let song = f.track.as_ref().map_or("", |t| t.title);
        let new_song = song != self.song;
        if new_song {
            self.song = song.to_owned();
        }
        let hit = f.hit[SUB].max(f.hit[KICK]) > 0.5;
        if (new_line && self.since > 8.0)
            || (hit && self.since > 17.0)
            || (a.drop > 0.5 && self.since > 4.0)
            || (new_song && self.since > 1.5)
        {
            self.cut();
        }
    }

    fn backdrop(&mut self, f: &Frame, shift: (f32, f32)) {
        let fh = self.plate.h as f32;
        // The wall repeats every 2.1 heights. Scale it once per window size.
        let n = ((fh * 2.1) as usize).max(1);
        if self.paper.len() != n * n {
            let k = self.wall.w as f32 / n as f32;
            let level = k.log2().max(0.0);
            self.paper = (0..n * n).map(|i| self.wall.tile(((i % n) as f32 + 0.5) * k, ((i / n) as f32 + 0.5) * k, level)).collect();
        }
        // Whole pixels keep the texture crisp and give it a stop-motion step.
        let drift = f.t as f32 * 0.012;
        let ox = ((self.pan.0 + shift.0 * 0.55 + drift) * fh).round() as i64;
        let oy = ((self.pan.1 + shift.1 * 0.55 + drift * 0.35) * fh).round() as i64;
        let gain = 0.98 + 0.30 * self.kick;
        let paper = &self.paper;
        let (ox, oy) = (ox.rem_euclid(n as i64) as usize, oy.rem_euclid(n as i64) as usize);
        self.plate.map(|x, y, _| {
            let v = paper[(y + oy) % n * n + (x + ox) % n];
            (v * 1.12 - 0.02).max(0.0) * gain
        });
    }

    fn beam(&mut self, x: f32, strength: f32) {
        if strength <= 0.01 {
            return;
        }
        let fh = self.plate.h as f32;
        self.plate.map_rect((0.0, 0.0), (self.plate.w as f32, fh * 0.75), |i, j, old| {
            let v = (j as f32 + 0.5) / fh;
            let d = (i as f32 + 0.5 - x).abs() / fh;
            let edge = 0.26 + v * 0.62;
            let body = (1.0 - smoothstep(edge * 0.35, edge, d)) * (1.0 - smoothstep(0.0, 0.72, v));
            let lamp = (-(d / 0.42).powi(2) - (v / 0.085).powi(2)).exp();
            let glow = (body * 0.34 + lamp * 0.8) * strength;
            old + (1.0 - old) * glow.min(0.96)
        });
    }

    fn ring(&mut self, x: f32, y: f32, r: f32, progress: Option<f32>) {
        let p = &mut self.plate;
        p.ring(x, y, r * 0.78, 1.5, 0.86, 0.55);
        p.ring(x, y, r * 1.24, 1.5, 0.86, 0.40);
        for i in 0..60 {
            let (s, c) = (i as f32 / 60.0 * TAU + self.clock).sin_cos();
            let len = if i % 5 == 0 { 0.055 } else { 0.022 };
            let (a, b) = (r * 1.24, r * (1.24 - len));
            p.line((x + s * a, y - c * a), (x + s * b, y - c * b), 1.3, 0.86, 0.42);
        }
        for (i, s) in self.numerals.iter().enumerate() {
            let angle = (i + 1) as f32 / 12.0 * TAU + self.clock;
            let (sin, cos) = angle.sin_cos();
            let place = Place { x: x + sin * r, y: y - cos * r, size: r * 0.36, angle, flip: false };
            p.shadow(s, Place { x: place.x + 2.0, y: place.y + 2.0, ..place }, 1.5, 0.7);
            p.sprite(s, place, 0.94, |v| v * 0.88);
        }
        // The hand goes round once per song.
        if let Some(k) = progress {
            let (s, c) = (k * TAU).sin_cos();
            p.line((x, y), (x + s * r * 0.80, y - c * r * 0.80), 1.8, 0.95, 0.8);
            p.disc(x + s * r * 0.80, y - c * r * 0.80, 2.4, 0.97, 0.95);
        }
    }

    /// A hung photograph of a figure burnt out by light.
    fn photo(&mut self, x: f32, y: f32, h: f32, art: Art, f: &Frame) {
        let fh = self.plate.h as f32;
        let (hw, hh) = (h * 0.34, h * 0.5);
        let s = &self.art[art as usize];
        let p = &mut self.plate;
        p.line((x, y - hh - fh * 0.10), (x, y - hh), 1.8, 0.96, 0.95);
        p.line((x, y + hh), (x, y + hh + fh * 0.10), 1.8, 0.96, 0.95);
        let tick = (f.t * 12.0) as i32;
        let negative = f.audio.drop > 0.35;
        let burn = 0.80 + 0.40 * self.kick;
        let k = s.h as f32 / (h * 0.94);
        let soft = (k * h * 0.06).log2().max(0.0);
        let sharp = k.log2().max(0.0);
        p.map_rect((x - hw - 3.0, y - hh * 1.1 - 3.0), (x + hw + 3.0, y + hh * 1.1 + 3.0), |i, j, old| {
            let u = i as f32 + 0.5 - x;
            // The far side is slightly shorter, as if turned from the viewer.
            let v = (j as f32 + 0.5 - y) / (1.0 + 0.05 * u / hw);
            let d = (u.abs() - hw).max(v.abs() - hh);
            if d > 0.5 {
                return old;
            }
            if d > -1.6 {
                return 0.97;
            }
            let (sx, sy) = (u * k + s.w as f32 * 0.5, v * k + s.h as f32 * 0.5);
            let halo = s.sample(sx, sy, soft)[1];
            let [lum, body] = s.sample(sx, sy, sharp);
            let grain = hash2(i as i32 + tick * 17, j as i32 - tick * 31) - 0.5;
            let sky = 0.05 + 0.24 * smoothstep(-0.2, 1.0, v / hh) + 0.10 * grain;
            let v = sky + halo * burn * 0.30 + body * (0.10 + 0.95 * lum) * burn;
            if negative { 1.0 - v } else { v }
        });
    }

    fn figure(&mut self, s: &Shot, off: (f32, f32), f: &Frame) {
        let (fw, fh) = (self.plate.w as f32, self.plate.h as f32);
        let t = f.t as f32;
        let sway = ((t * 0.31).sin() * 0.010, (t * 0.43).cos() * 0.012);
        let place = Place {
            x: s.at.0 * fw + (off.0 + sway.0) * fh,
            y: (s.at.1 + off.1 + sway.1) * fh,
            size: s.size * fh * (1.0 + 0.030 * self.kick),
            angle: s.angle + 0.012 * (t * 0.27).sin(),
            flip: s.flip,
        };
        let art = &self.art[s.hero as usize];
        let light = 1.0 + 0.16 * self.kick;
        self.plate.shadow(art, Place { x: place.x - fh * 0.035, y: place.y + fh * 0.045, ..place }, fh * 0.035, 0.85);
        // Lifted midtones and hard whites, like plaster under a lamp.
        self.plate.sprite(art, place, 1.0, |v| (0.02 + 0.40 * v + 0.60 * smoothstep(0.02, 0.88, v)) * light);
    }

    /// Everything of one composition except its type, displaced by `off`
    /// heights. Nearer layers move further, which gives the travel its depth.
    fn compose(&mut self, i: usize, off: (f32, f32), f: &Frame, progress: Option<f32>) {
        let (fw, fh) = (self.plate.w as f32, self.plate.h as f32);
        let s = &SHOTS[i];
        let by = |k: f32| (off.0 * k * fh, off.1 * k * fh);
        let far = by(0.75);
        self.beam(s.at.0 * fw + far.0, s.beam * (0.75 + 0.45 * self.kick) * (1.0 - off.1.abs().min(1.0)));
        self.ring(s.ring.0 * fw + far.0, s.ring.1 * fh + far.1, s.ring.2 * fh, progress);
        self.plumb(s.plumb * fw + far.0, far.1, f);
        if let Some((x, y, h, art)) = s.photo {
            let o = by(0.95);
            self.photo((x * fw + o.0).round(), (y * fh + o.1).round(), h * fh, art, f);
        }
        self.figure(s, (off.0 * 1.35, off.1 * 1.35), f);
    }

    /// The waveform, wound round a plumb line.
    fn plumb(&mut self, x: f32, dy: f32, f: &Frame) {
        let fh = self.plate.h as f32;
        let (top, end) = (dy - 2.0, dy + fh * 0.30);
        let x = x.round() + 0.5;
        self.plate.line((x, top), (x, end), 1.0, 0.92, 0.95);
        self.plate.disc(x, end, 2.6, 0.96, 0.95);
        let wave = &f.audio.wave;
        if wave.len() < 2 {
            return;
        }
        let peak = wave.iter().fold(0.05f32, |m, v| m.max(v.abs()));
        let point = |i: usize| {
            let u = i as f32 / 40.0;
            let w = wave[i * (wave.len() / 2 - 1) / 40];
            (x + w / peak * fh * 0.05 * (u * PI).sin() * (1.0 - f.idle), top + (end - top) * u)
        };
        for i in 0..40 {
            self.plate.line(point(i), point(i + 1), 1.5, 0.92, 0.75);
        }
    }

    /// Spectrum as the ticks of a ruler down the right edge.
    fn ruler(&mut self, f: &Frame) {
        let (fw, fh) = (self.plate.w as f32, self.plate.h as f32);
        let x = fw - 4.5;
        let (y0, y1) = ((fh * 0.02).floor() * 4.0 + 3.5, fh * 0.84);
        self.plate.line((x, y0), (x, y1), 1.0, 0.94, 0.95);
        let n = ((y1 - y0) / 4.0) as usize;
        for i in 0..n {
            let v = f.audio.spectrum[(n - 1 - i) * f.audio.spectrum.len() / n.max(1)] * (1.0 - f.idle);
            let len = if i % 5 == 0 { 5.0 } else { 2.5 } + v * fw * 0.045;
            let y = y0 + i as f32 * 4.0;
            self.plate.line((x - len, y), (x, y), 1.0, 0.94, 0.45 + 0.55 * v.min(1.0));
        }
    }

    fn dust(&mut self, f: &Frame) {
        let (fw, fh) = (self.plate.w as f32, self.plate.h as f32);
        let t = f.t as f32;
        for i in 0..70 {
            let r = |k| hash2(i, k);
            let depth = 0.4 + r(3);
            let x = (r(1) + t * 0.006 * depth + 0.01 * (t * 0.5 + i as f32).sin()).fract() * fw;
            let y = (r(2) - t * 0.010 * depth).rem_euclid(1.0) * fh;
            let glow = 0.25 + 0.5 * (t * (0.5 + r(4)) + i as f32).sin().abs();
            self.plate.disc(x, y, 0.5 + 0.8 * r(5).powi(3), 0.95, glow * depth.min(1.0) * 0.8);
        }
        // Film scratches, a few frames long.
        let tick = (f.t * 10.0) as i32;
        if hash2(tick, 91) > 0.86 {
            let x = hash2(tick, 92) * fw;
            self.plate.line((x, hash2(tick, 93) * fh * 0.5), (x + 2.0, fh * (0.5 + 0.5 * hash2(tick, 94))), 1.0, 0.9, 0.35);
        }
    }

    fn grade(&mut self, idle: f32) {
        let (w, h) = (self.plate.w as f32, self.plate.h as f32);
        let light = 1.0 - 0.45 * idle;
        self.plate.map(|x, y, v| {
            let (dx, dy) = ((x as f32 / w - 0.5) * 2.0, (y as f32 / h - 0.5) * 2.0);
            let edge = 1.0 - 0.42 * smoothstep(0.55, 1.45, dx.hypot(dy));
            v * edge * light
        });
    }

    fn slips(&mut self, f: &Frame) {
        if self.slip < 0.12 {
            return;
        }
        let tick = (f.t * 18.0) as i32;
        let h = self.plate.h;
        for i in 0..4 {
            let r = |k: i32| hash2(tick * 7 + i, k);
            if r(1) < self.slip {
                let y = (r(2) * h as f32) as usize / 4 * 4;
                let tall = (4.0 + r(3) * h as f32 * 0.10) as usize / 4 * 4;
                let by = (r(4) - 0.5) * self.plate.w as f32 * 0.16 * self.slip;
                self.plate.slip(y, y + tall, by as i32 / 2 * 2);
            }
        }
    }

    /// Lay out `line` unless it is already set.
    fn set(&mut self, line: &Line, shot: usize, height: f32, t: f64) {
        let key = (line.text.clone(), self.plate.cols, self.plate.rows, shot, line.start.to_bits());
        if key == self.key {
            return;
        }
        if (&key.0, key.4) != (&self.key.0, self.key.4) {
            self.retire(t);
            self.typed = t;
        }
        self.key = key;
        let s = &SHOTS[shot];
        let limits = Limits {
            width: (s.text.1 - s.text.0) * self.plate.w as f32,
            height,
            max: self.plate.h as f32 * 0.30,
            min: 15.0,
            lead: if self.plate.rows < 40 { 0.95 } else { 1.14 },
            right: s.right,
        };
        // Hindi signs need more pixels than small windows give the serif.
        let hindi = line.text.chars().any(is_hindi);
        self.block = Block::set(if hindi && self.plate.rows < 40 { &self.small } else { &self.font }, line, &limits);
        if hindi && self.block.cells {
            self.block = Block::set(&self.small, line, &limits);
        }
        // A long line in a small window takes the whole width, over the picture,
        // and so does Hindi, for its signs.
        self.wide = false;
        if (self.block.cells || hindi && self.plate.rows < 40) && self.plate.rows >= 20 {
            let rows = self.plate.rows;
            let height = ((rows - HUD_ROWS - 4) * 4).saturating_sub(caption_row(rows) as usize * 4 + 14) as f32;
            let min = if hindi { 9.0 } else { 14.0 };
            let wide = Limits { width: 0.88 * self.plate.w as f32, height, max: limits.max, min, lead: 0.95, right: s.right };
            let block = Block::set(if hindi { &self.small } else { &self.font }, line, &wide);
            if !block.cells && (self.block.cells || block.em > self.block.em * 1.1) {
                (self.block, self.wide) = (block, true);
            }
        }
        if line.start < 0.0 {
            for (i, l) in self.block.letters.iter_mut().enumerate() {
                l.start = i as f64 * KEY_SECS;
            }
        }
        let seed = line.text.bytes().fold(line.start as i32, |h, b| h.wrapping_mul(31).wrapping_add(b as i32));
        self.briar = Briar::plant(&self.block, seed);
    }

    /// Let the current line wither where it stands.
    fn retire(&mut self, t: f64) {
        self.key = Default::default();
        self.caret = None;
        let block = std::mem::take(&mut self.block);
        let briar = std::mem::take(&mut self.briar);
        if block.letters.is_empty() {
            return;
        }
        let (at, pos) = self.shown;
        for (i, (x, y)) in briar.blooms(&block, pos).enumerate() {
            for k in 0..2 {
                let r = |n| hash2(i as i32 * 5 + k, n) - 0.5;
                self.petals.push(Petal {
                    x: at[0] as f32 + x + r(1) * block.em * 0.3,
                    y: at[1] as f32 + y + r(2) * block.em * 0.3,
                    life: 1.6 + 1.4 * r(3),
                    seed: i as i32 * 5 + k + t as i32,
                });
            }
        }
        let extra = self.petals.len().saturating_sub(48);
        self.petals.drain(..extra);
        self.gone = Some(Gone { block, briar, at, pos, since: t });
    }

    /// The previous line, shrinking back into its letters, and falling petals.
    fn remains(&mut self, f: &Frame, alpha: f32) {
        if let Some(g) = &self.gone {
            let k = ((f.t - g.since) / WITHER_SECS) as f32;
            if (0.0..1.0).contains(&k) {
                let growth = Growth { ox: g.at[0] as f32, oy: g.at[1] as f32, pos: g.pos, t: f.t as f32, gust: self.kick, life: 1.0 - ease_out(k), alpha };
                g.briar.draw(&mut self.plate, &g.block, &growth, false);
                for (i, l) in g.block.letters.iter().enumerate().filter(|(_, l)| l.start <= g.pos) {
                    // Letters drop out one by one, as if rubbed off.
                    let a = 1.0 - smoothstep(0.0, 0.14, k - 0.28 * hash2(i as i32, 77));
                    if g.block.cells {
                        self.layer.put((g.at[0] + l.x) / 2, (g.at[1] + l.y) / 4, l.sym.clone(), l.w / 2, BONE, a * alpha, true);
                    } else {
                        l.print(&mut self.plate, g.at[0], g.at[1], 0.99, a * alpha);
                    }
                }
                g.briar.draw(&mut self.plate, &g.block, &growth, true);
            } else {
                self.gone = None;
            }
        }
        let (dt, t) = (f.dt, f.t as f32);
        for p in &mut self.petals {
            p.life -= dt;
            let r = hash2(p.seed, 61);
            p.y += dt * (16.0 + 14.0 * r);
            p.x += dt * 14.0 * (t * (2.0 + r) + p.seed as f32).sin();
            let turn = (t * (3.0 + 2.0 * r) + p.seed as f32).sin();
            let a = (p.life * 1.5).clamp(0.0, 1.0) * alpha;
            self.plate.line((p.x - 1.6, p.y - turn), (p.x + 1.6, p.y + turn), 1.9, 0.90, a);
        }
        self.petals.retain(|p| p.life > 0.0);
    }

    /// Draw the current block; returns its rectangle in pixels.
    fn print(&mut self, shot: usize, mid: f32, off: (f32, f32), pos: f64, f: &Frame, alpha: f32) -> [i32; 4] {
        let (t, dt) = (f.t, f.dt);
        let (fw, fh) = (self.plate.w as f32, self.plate.h as f32);
        let s = &SHOTS[shot];
        let b = &self.block;
        let (from, to) = if self.wide { (0.06, 0.94) } else { (s.text.0, s.text.1) };
        let left = if s.right { to * fw - b.w as f32 } else { from * fw };
        let ox = (left + off.0 * fh) as i32 / 2 * 2;
        // Keep clear of the caption above and leave room for the small print.
        let rows = self.plate.rows as i32;
        let (top, end) = (caption_row(rows as usize) * 4 + 14, (rows - HUD_ROWS as i32 - 4) * 4 - b.h);
        let mut y = (mid - b.h as f32 * 0.5) as i32;
        if rows >= 24 {
            y = y.min(end).max(top);
        }
        let oy = (y + (off.1 * fh) as i32).div_euclid(4) * 4;
        let rect = [ox, oy, ox + b.w, oy + b.h];
        if b.letters.is_empty() || alpha <= 0.01 {
            return rect;
        }
        let pad = fh * 0.02;
        self.plate.scrim(
            (ox as f32 - pad, oy as f32 - pad), ((ox + b.w) as f32 + pad, (oy + b.h) as f32 + pad), 0.66 * alpha, fh * 0.12,
        );
        self.shown = ([ox, oy], pos);
        self.remains(f, alpha);
        let b = &self.block;
        let growth = Growth { ox: ox as f32, oy: oy as f32, pos, t: t as f32, gust: self.kick, life: 1.0, alpha };
        self.briar.draw(&mut self.plate, b, &growth, false);
        let drop = b.h / 60 + 1;
        for (i, l) in b.letters.iter().enumerate() {
            let since = (pos - l.start) as f32;
            let sung = smoothstep(-0.02, 0.03, since);
            // Words to come wait as faint ghosts, struck in a scattered order.
            let ghost = 0.20 * smoothstep(0.0, 0.10, (t - self.typed) as f32 - 0.18 - hash2(i as i32, 401) * 0.30);
            let a = (ghost + (1.0 - ghost) * sung) * alpha;
            if a <= 0.01 {
                continue;
            }
            if b.cells {
                self.layer.put((ox + l.x) / 2, (oy + l.y) / 4, l.sym.clone(), l.w / 2, BONE, a, true);
                continue;
            }
            // The hammer: a letter lands from slightly above.
            let lift = if sung > 0.0 { (b.em * 0.14 * (1.0 - smoothstep(0.0, 0.075, since))) as i32 / 2 * 2 } else { 0 };
            l.print(&mut self.plate, ox + drop, oy + drop - lift, 0.02, 0.85 * a.sqrt() * alpha);
            l.print(&mut self.plate, ox, oy - lift, 0.99, a);
        }
        self.briar.draw(&mut self.plate, b, &growth, true);

        // A typewriter caret follows the voice, and blinks while it rests.
        let sung = b.letters.iter().take_while(|l| l.start <= pos).count();
        if sung != self.struck.0 {
            self.struck = (sung, t);
        }
        if !b.cells && sung > 0 {
            let l = &b.letters[sung - 1];
            let goal = ((ox + l.end) as f32, (oy + l.base) as f32);
            let (x, y) = self.caret.filter(|c| c.1 == goal.1).unwrap_or(goal);
            let x = x + (goal.0 - x) * (1.0 - (-dt * 22.0).exp());
            self.caret = Some((x, goal.1));
            let rest = t - self.struck.1;
            if rest < 0.5 || (rest / 0.53) as i64 % 2 == 0 {
                let x = x.floor() + 0.5;
                self.plate.line((x, y + 1.0), (x, y - b.em * 0.68), (b.em * 0.05).max(1.0), 0.99, alpha);
            }
        }
        rect
    }

    /// Terminal text on a darkened patch, held inside the screen.
    fn note(&mut self, x: i32, y: i32, s: &str, color: Rgb, alpha: f32, bold: bool) -> i32 {
        if alpha <= 0.02 || s.is_empty() || y < 0 || y as usize >= self.plate.rows {
            return x;
        }
        let end = x + width(s) as i32;
        self.plate.scrim((x as f32 * 2.0 - 1.0, y as f32 * 4.0), (end as f32 * 2.0 + 1.0, y as f32 * 4.0 + 4.0), 0.62 * alpha, 5.0);
        text(&mut self.layer, x, y, s, color, alpha, bold)
    }

    /// Caption at the top of the type column, tied to the figure by a hairline.
    fn caption(&mut self, shot: usize, off: (f32, f32), label: &str, alpha: f32) {
        let s = &SHOTS[shot];
        let (cols, rows) = (self.plate.cols, self.plate.rows);
        if label.is_empty() || rows < 16 || cols < 60 || alpha <= 0.02 {
            return;
        }
        let (fw, fh) = (self.plate.w as f32, self.plate.h as f32);
        let room = ((s.text.1 - s.text.0) * cols as f32 * 0.72) as usize;
        let mut label = label.to_uppercase();
        let spaced = spaced(&label);
        label = if width(&spaced) <= room { spaced } else { truncate(&label, room) };
        let row = caption_row(rows);
        let len = width(&label) as i32;
        // On the side away from the figure.
        let figure_right = s.at.0 > 0.5;
        let x = if figure_right { (s.text.0 * cols as f32) as i32 } else { (s.text.1 * cols as f32) as i32 - len };
        // A photo in that corner pushes the caption clear of it.
        let x = match s.photo {
            Some((px, py, h, _)) if py - h * 0.7 < 0.15 && !figure_right => x.min(((px * fw - h * fh * 0.40) / 2.0) as i32 - len),
            Some((px, py, h, _)) if py - h * 0.7 < 0.15 => x.max(((px * fw + h * fh * 0.40) / 2.0) as i32),
            _ => x,
        };
        let (dx, dy) = (off.0 * fh, off.1 * fh);
        let x = x + (dx / 2.0) as i32;
        let y = (row * 4 + 7) as f32 + (dy / 4.0).round() * 4.0 + 0.5;
        let (near, start) = if figure_right { ((x + len) as f32 * 2.0, x as f32 * 2.0) } else { (x as f32 * 2.0, (x + len) as f32 * 2.0) };
        let mark = (s.mark.0 * fw + dx, ((s.mark.1 * fh + dy) / 4.0).floor() * 4.0 + 3.5);
        // Horizontal, then a slope down to the figure, as on a technical plate.
        let run = (mark.1 - y).abs().min((mark.0 - near).abs() * 0.8) * (mark.0 - near).signum();
        let bend = mark.0 - run - (mark.0 - near) * 0.12;
        self.note(x, row + (dy / 4.0) as i32, &label, BONE, alpha, true);
        for (a, b) in [((start, y), (bend, y)), ((bend, y), (bend + run, mark.1)), ((bend + run, mark.1), mark)] {
            self.plate.line(a, b, if a.1 == b.1 { 1.0 } else { 1.7 }, 0.97, alpha);
        }
        self.plate.disc(start, y - 0.5, 2.0, 0.97, alpha);
        self.plate.disc(mark.0, mark.1, 3.0, 0.97, alpha);
    }

    /// The artist's name down the left edge, letters flickering like a tube sign.
    fn spine(&mut self, name: &str, t: f64, alpha: f32) {
        let rows = self.plate.rows;
        if rows < 24 || self.plate.cols < 80 {
            return;
        }
        if name.chars().any(joins) {
            // Such words cannot be stacked letter by letter.
            return;
        }
        for (i, c) in name.to_uppercase().chars().take((rows - HUD_ROWS - 2) / 2).enumerate() {
            let s = c.to_string();
            if width(&s) == 1 && c != ' ' {
                let tick = (t * 1.6 + hash2(i as i32, 7) as f64 * 5.0) as i32;
                let a = 0.30 + 0.70 * hash2(i as i32 * 13 + tick, 8).sqrt();
                self.note(2, 1 + i as i32 * 2, &s, BONE, a * alpha, true);
            }
        }
    }

    fn lyrics(&mut self, tr: &TrackView, f: &Frame, off: (f32, f32), alpha: f32) {
        let (cols, rows, fh) = (self.plate.cols, self.plate.rows, self.plate.h as f32);
        let shot = self.shot;
        let s = &SHOTS[shot];
        let mid = s.text.2 * fh;
        // Small windows need the room more than the picture does.
        let space = fh * if rows < 40 { 0.56 } else { 0.46 };
        let pos = tr.lyric_position;
        let Script { cue, next } = script(tr);
        let card = matches!(cue, Cue::Card);
        let typing = !matches!(cue, Cue::Line(_));
        let words = match cue {
            Cue::Card => Some(spoken(tr.title)),
            // Count the last seconds of a break down in numerals.
            Cue::Count(n) => Some(spoken(ROMAN[(n - 1).min(3)])),
            Cue::Line(l) => Some(l.clone()),
            Cue::Nothing => None,
        };
        let rect = match &words {
            Some(l) => {
                self.set(l, shot, space, f.t);
                let pos = if typing { f.t - self.typed } else { pos };
                self.print(shot, mid, off, pos, f, alpha)
            }
            None => {
                self.retire(f.t);
                self.remains(f, alpha);
                let x = if s.right { s.text.1 } else { s.text.0 } * self.plate.w as f32;
                [x as i32, mid as i32, x as i32, mid as i32]
            }
        };

        // Small print under the line: what comes next, and its source.
        if rows < 14 || alpha <= 0.02 {
            return;
        }
        let room = ((s.text.1 - s.text.0) * cols as f32) as usize;
        let mut y = (rect[3] + 3).div_euclid(4) + if rows < 40 { 2 } else { 3 };
        let floor = (rows - HUD_ROWS) as i32;
        let put = |me: &mut Self, y: &mut i32, s2: &str, color, a: f32, bold| {
            if *y < floor {
                let s2 = truncate(s2, room);
                let x = if s.right { rect[2] / 2 - width(&s2) as i32 } else { rect[0] / 2 };
                me.note(x, *y, &s2, color, a * alpha, bold);
            }
            *y += 2;
        };
        if card {
            let cite = if tr.artist.is_empty() { tr.source } else { tr.artist }.to_uppercase();
            put(self, &mut y, &spaced(&cite), BONE, 0.95, true);
        } else if let Some(n) = next {
            if n.text.chars().any(is_hindi) {
                self.coming(n, room);
                let b = std::mem::take(&mut self.coming.2);
                let oy = (y * 4 - 2).min(floor * 4 - b.h);
                if b.cells || oy < rect[3] + 4 {
                    // No room to set it properly, so leave it out.
                    self.coming.2 = b;
                    return;
                }
                let ox = if s.right { rect[2] - b.w } else { rect[0] };
                self.plate.scrim((ox as f32, oy as f32), ((ox + b.w) as f32, (oy + b.h) as f32), 0.62 * alpha, 5.0);
                for l in &b.letters {
                    l.print(&mut self.plate, ox, oy, 0.80, 0.90 * alpha);
                }
                y = (oy + b.h + 3).div_euclid(4) + 1;
                self.coming.2 = b;
            } else {
                put(self, &mut y, &n.text.to_uppercase(), ASH, 0.85, false);
            }
            let who = if tr.artist.is_empty() { tr.title } else { tr.artist };
            put(self, &mut y, &format!("- {} {}", who.to_uppercase(), stamp(n.start)), ASH, 0.60, false);
        }
    }

    /// Set the next line in small drawn letters. Terminals space Hindi badly.
    fn coming(&mut self, next: &Line, room: usize) {
        let key = room * SHOTS.len() + self.shot;
        if self.coming.0 != next.text || self.coming.1 != key {
            let limits = Limits { width: room as f32 * 2.0, height: 28.0, max: 24.0, min: 14.0, lead: 1.2, right: SHOTS[self.shot].right };
            self.coming = (next.text.clone(), key, Block::set(&self.small, &spoken(&next.text), &limits));
        }
    }

    /// The song as a dated axis, with a line of facts below it.
    fn axis(&mut self, f: &Frame, alpha: f32) {
        let (cols, rows) = (self.plate.cols, self.plate.rows);
        if rows < 10 || cols < 30 || alpha <= 0.02 {
            return;
        }
        let (fw, fh) = (self.plate.w as f32, self.plate.h as f32);
        self.plate.scrim((0.0, fh - 11.0), (fw, fh), 0.80 * alpha, fh * 0.10);
        let y = ((rows - 3) * 4) as f32 + 3.5;
        let (x0, x1) = (fw * 0.07, fw * 0.93);
        let track = f.track.as_ref();
        if let Some((tr, d)) = track.and_then(|t| Some((t, t.duration.filter(|d| *d > 1.0)?))) {
            let at = |s: f64| x0 + (x1 - x0) * (s / d).clamp(0.0, 1.0) as f32;
            let now = at(tr.position);
            self.plate.line((x0, y), (x1, y), 1.0, 0.9, 0.45 * alpha);
            self.plate.line((x0, y), (now, y), 1.0, 0.97, 0.95 * alpha);
            let now = now.floor() + 0.5;
            self.plate.line((now, y - 7.5 - 6.0 * self.kick), (now, y + 0.5), 1.0, 0.99, alpha);
            self.plate.disc(now, y - 1.5, 1.6 + 1.2 * self.kick, 0.99, alpha);
            let mut free = 0;
            for s in dates(tr, d) {
                let label = stamp(s);
                let x = at(s).floor() + 0.5;
                self.plate.line((x, y - 3.0), (x, y), 1.0, 0.97, alpha * if s <= tr.position { 0.9 } else { 0.45 });
                let cx = ((x / 2.0) as i32 - width(&label) as i32 / 2).clamp(0, cols as i32 - width(&label) as i32);
                if cx >= free {
                    let a = if s <= tr.position { 1.0 } else { 0.55 };
                    free = text(&mut self.layer, cx, rows as i32 - 2, &label, BONE, a * alpha, s <= tr.position) + 3;
                }
            }
        }

        let y = rows as i32 - 1;
        let mut facts = Vec::new();
        facts.extend(f.warning.map(str::to_uppercase));
        facts.extend(f.audio.bpm.map(|b| format!("{b:.0} BPM")));
        if let Some(t) = track {
            if t.offset != 0.0 {
                facts.push(format!("SYNC {:+.2}S", t.offset));
            }
            facts.extend(Some(t.lyrics_note.to_uppercase()).filter(|s| !s.is_empty()));
        }
        let keys = "1-9 STYLE   A AUTO   [ ] SYNC   L LYRICS   H HIDE   Q QUIT";
        if cols >= 150 {
            facts.push(keys.into());
        }
        while facts.len() > 1 && width(&facts.join("  /  ")) > cols * 60 / 100 {
            facts.pop();
        }
        let right = truncate(&facts.join("  /  "), cols * 60 / 100);
        let x = cols as i32 - 3 - width(&right) as i32;
        text(&mut self.layer, x, y, &right, ASH, 0.85 * alpha, false);
        let room = (x - 6).max(0) as usize;
        if let Some(t) = track {
            let dash = if t.artist.is_empty() { "" } else { " - " };
            let s = truncate(&format!("{}  /  {}{dash}{}", t.source, t.title, t.artist).to_uppercase(), room);
            text(&mut self.layer, 3, y, &s, BONE, 0.95 * alpha, true);
        } else if f.idle < 0.5 {
            text(&mut self.layer, 3, y, &truncate("UNKNOWN TRACK  /  PRESS I", room), BONE, 0.95 * alpha, true);
        }
    }

    fn standby(&mut self, f: &Frame, off: (f32, f32)) {
        let paused = f.track.as_ref();
        self.set(&spoken(if paused.is_some() { "Paused" } else { "Listening" }), self.shot, self.plate.h as f32 * 0.4, f.t);
        let s = &SHOTS[self.shot];
        let breath = 0.88 + 0.12 * (f.t as f32 * 1.4).sin();
        let r = self.print(self.shot, s.text.2 * self.plate.h as f32, off, f.t - self.typed, f, f.idle * breath);
        let note = paused.map_or("Play something in any app".into(), |t| {
            if t.artist.is_empty() { t.title.to_owned() } else { format!("{} - {}", t.title, t.artist) }
        });
        let note = truncate(&note.to_uppercase(), ((s.text.1 - s.text.0) * self.plate.cols as f32) as usize);
        let x = if s.right { r[2] / 2 - width(&note) as i32 } else { r[0] / 2 };
        self.note(x, (r[3] + 3).div_euclid(4) + 2, &note, ASH, 0.9 * f.idle, false);
    }
}

impl Style for Relic {
    fn draw(&mut self, f: &Frame, buf: &mut Buffer) {
        let (cols, rows) = (buf.area.width as usize, buf.area.height as usize);
        self.plate.resize(cols, rows);
        self.layer.reset(cols, rows);
        if cols == 0 || rows == 0 {
            return;
        }
        let line = f.track.as_ref().and_then(|t| t.lyrics?.index_at(t.lyric_position + LEAD));
        let new_line = line != self.line;
        self.line = line;
        self.step(f, new_line);

        let e = ease(self.travel);
        let way = SHOTS[self.shot].way;
        let progress = f.track.as_ref().and_then(|t| Some((t.position / t.duration?).clamp(0.0, 1.0) as f32));
        self.backdrop(f, (way.0 * e, way.1 * e));
        // Distances are in heights, so wide windows need to travel further.
        let wide = (self.plate.w as f32 / self.plate.h as f32).max(1.0);
        let way = (way.0 * wide, way.1);
        let arriving = (way.0 * (1.0 - e), way.1 * (1.0 - e));
        if self.travel < 1.0 {
            let old = (self.shot + SHOTS.len() - 1) % SHOTS.len();
            self.compose(old, (-way.0 * e, -way.1 * e), f, progress);
        }
        self.compose(self.shot, arriving, f, progress);
        self.dust(f);
        if self.travel < 1.0 {
            let fh = self.plate.h as f32;
            let speed = (ease((self.travel + 0.02).min(1.0)) - ease((self.travel - 0.02).max(0.0))) * 0.45;
            self.plate.smear(way.0 * fh * speed, way.1 * fh * speed);
        }
        self.ruler(f);
        self.grade(f.idle);
        self.slips(f);

        let live = 1.0 - f.idle;
        let settled = smoothstep(0.45, 0.85, self.travel);
        if let Some(t) = &f.track {
            let a = live * settled;
            self.spine(t.artist, f.t, a * f.hud_alpha);
            if f.idle < 0.5 {
                self.lyrics(t, f, arriving, a * f.lyrics_alpha);
            }
            self.caption(self.shot, arriving, t.title, a * f.hud_alpha);
        }
        if f.idle >= 0.5 {
            self.standby(f, arriving);
        }
        self.axis(f, live * f.hud_alpha);
        if let Some((msg, a)) = f.toast {
            let s = truncate(&format!("[ {} ]", msg.to_uppercase()), cols.saturating_sub(8));
            self.note(cols as i32 - width(&s) as i32 - 6, 1, &s, BONE, a, true);
        }
        self.writer.write(&self.plate, &self.layer, &RAMP, f.mode, f.tolerance, buf);
    }
}

fn caption_row(rows: usize) -> i32 {
    (rows as f32 * 0.09).round() as i32
}

const ROMAN: [&str; 12] = ["I", "II", "III", "IV", "V", "VI", "VII", "VIII", "IX", "X", "XI", "XII"];

/// A numeral as a cut-out, set tight and narrow.
fn numeral(font: &Font, n: usize) -> Sprite {
    const EM: f32 = 190.0;
    const SQUEEZE: f32 = 0.72;
    let glyphs: Vec<_> = ROMAN[n - 1].chars().map(|c| font.rasterize(c, EM)).collect();
    let h = glyphs.iter().map(|(m, _)| m.height).max().unwrap() + 4;
    let wide: usize = glyphs.iter().map(|(m, _)| m.width + 5).sum::<usize>() + 5;
    let mut full = vec![0u8; wide * h];
    let mut x = 5;
    for (m, ink) in &glyphs {
        for (i, a) in ink.iter().enumerate() {
            full[(2 + i / m.width) * wide + x + i % m.width] = *a;
        }
        x += m.width + 5;
    }
    let w = (wide as f32 * SQUEEZE) as usize;
    let px = (0..w * h).map(|i| {
        let sx = (i % w) as f32 / SQUEEZE;
        let (a, b) = (full[i / w * wide + sx as usize], full[i / w * wide + (sx as usize + 1).min(wide - 1)]);
        [255, (a as f32 + (b as f32 - a as f32) * sx.fract()) as u8]
    });
    Sprite::new(w, h, px)
}

/// Points worth a date: the start, each return of the singing, and the end.
fn dates(t: &TrackView, d: f64) -> Vec<f64> {
    let mut out = vec![0.0];
    let mut end = 0.0;
    for l in t.lyrics.iter().flat_map(|l| &l.lines).filter(|l| !l.text.is_empty()) {
        if l.start - end > BREAK_SECS && l.start - out.last().unwrap() > d * 0.05 && d - l.start > d * 0.05 {
            out.push(l.start);
        }
        end = l.end;
    }
    if out.len() < 3 {
        out = (0..4).map(|i| d * i as f64 / 4.0).collect();
    }
    out.push(d);
    out
}

fn spaced(s: &str) -> String {
    use unicode_segmentation::UnicodeSegmentation;
    if s.chars().any(joins) {
        return s.into();
    }
    s.graphemes(true).collect::<Vec<_>>().join(" ")
}

/// Slow away, fast across, slow in.
fn ease(t: f32) -> f32 {
    if t < 0.5 { 16.0 * t.powi(5) } else { 1.0 - (2.0 - 2.0 * t).powi(5) / 2.0 }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn long_hindi_is_drawn_in_small_windows() {
        for (cols, rows) in [(80, 24), (100, 30), (120, 30), (200, 50)] {
            for (shot, s) in SHOTS.iter().enumerate() {
                let mut r = Relic::new();
                r.plate.resize(cols, rows);
                r.set(&spoken("वो ओ देखे CROWD में औ चाहती जाना ALL IN (AAH)"), shot, 0.5 * rows as f32 * 4.0, 0.0);
                assert!(!r.block.cells && !r.block.letters.is_empty(), "{cols}x{rows}, right: {}", s.right);
                assert!(r.block.w <= r.plate.w as i32);
            }
        }
    }
}
